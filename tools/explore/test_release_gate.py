#!/usr/bin/env python3
"""The gate refuses absent installs and never launches a child without RON_INSTALL."""
import hashlib
import importlib.util
import json
import io
import contextlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('release_gate', Path(__file__).resolve().parents[1]/'release_gate.py')
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
import offline_tests
from explore.gate_fixtures import CLOCK_LOG, MockGateCase, host_read_once, merge_pins_log, offline_log, write_check_log


def setUpModule():
    host_read_once(gate)


def write_request(directory, present=True, name='fixture', test='test'):
    with (Path(directory)/'123.tsv').open('a') as stream:
        stream.write(f"{int(present)}\t{name.encode().hex()}\t{test.encode().hex()}\n")


# A release log in cargo's own shape: `Running` on stderr and the results on
# stdout, both in one stream. rondata red on the two queue tests by design,
# the sim suite green behind it — the run 339 says the gate never showed.
RELEASE_LOG = """\
     Running unittests src/lib.rs (target/release/deps/fixed-0a1b2c)

running 13 tests
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/main.rs (target/release/deps/rondata-3d4e5f)

running 305 tests
test diff::endpoint::the_handoff_s_endpoint_is_the_pinned_counts ... FAILED
test diff::floors::the_handoff_s_scoreboard_is_the_floors ... FAILED
test diff::floors::the_gate_has_a_bounded_test_width ... ok

failures:

---- diff::floors::the_handoff_s_scoreboard_is_the_floors stdout ----
docs/QUEUE.md's Scoreboard line is stale

failures:
    diff::endpoint::the_handoff_s_endpoint_is_the_pinned_counts
    diff::floors::the_handoff_s_scoreboard_is_the_floors

test result: FAILED. 303 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 101.20s

     Running unittests src/lib.rs (target/release/deps/sim-6a7b8c)

running 831 tests
test result: ok. 831 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.87s

   Doc-tests sim

running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

error: 1 target failed:
    `-p rondata --bin rondata`
"""


# A successful child prints no failed names, counts or binary verdicts.
# Keep the same binary headings and filter names as the failing child.
# Item 5480's lane gate during the host outage of 2026-12-21
# (`~/Library/Caches/attrition/gates/item-5480/gate-20261221T110301-53152/`):
# its `release-tests.log` cut to each binary's heading, count and result, the
# failed test with its failures block, the supervisors' enumeration failures
# and the lanes line, paths made relative; its `isolated/targets.json` as
# (file, kind). Its `exit-codes.json` read [0, 0, 0, 0, 0, 0, 0, 125, 0, 125].
OUTAGE_RELEASE_LOG = """\
     Running unittests crates/rondata/src/lib.rs (target/release/deps/rondata-584e20e9b6354029)
test result: ok. 221 passed; 0 failed; 19 ignored; 0 measured; 3114 filtered out; finished in 23.42s
     Running unittests crates/render/tests/camera_packet.rs (target/release/deps/camera_packet-7d4cef101badae0c)
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
     Running unittests crates/render/tests/camera_sweep.rs (target/release/deps/camera_sweep-807ab415bdd30d34)
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s
     Running unittests crates/render/src/lib.rs (target/release/deps/render-20aba46475e869b6)
running 69 tests
test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests crates/fixed/src/lib.rs (target/release/deps/fixed-a56a4f7271458a31)
running 13 tests
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests crates/client/tests/app.rs (target/release/deps/app-f88e3316fe29d199)
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.29s
     Running unittests crates/rondata/src/bin/rondata.rs (target/release/deps/rondata-9dacf10d8985b7a3)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests crates/client/tests/clock.rs (target/release/deps/clock-88d490d5a8c688a7)
running 5 tests
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
     Running unittests crates/client/src/main.rs (target/release/deps/client-b6904411fca651ed)
running 540 tests
test play::fidelity::fidelity_inventory_matches_the_queue ... FAILED
failures:

---- play::fidelity::fidelity_inventory_matches_the_queue stdout ----

thread 'play::fidelity::fidelity_inventory_matches_the_queue' (3259213071) panicked at crates/client/src/play/fidelity.rs:52:5:
assertion `left == right` failed
  left: ["6 verified, 11 provisional, 9 divergent, 13 unverified, 3 missing"]
 right: ["6 verified, 12 provisional, 8 divergent, 13 unverified, 3 missing"]


failures:
    play::fidelity::fidelity_inventory_matches_the_queue

test result: FAILED. 538 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 581.47s
resource budget: cannot enumerate owned process group
Release lanes: library 23.9 s; beside it 608.7 s over 8 binaries, the first 0.6 s after it; both done at 609.3 s
   Doc-tests fixed
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests render
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests rondata
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
resource budget: cannot enumerate owned process group
"""
def cargo_targets(*files):
    """`targets.json` of `(file, kind)`, a file being the crate's name and Cargo's hash."""
    return [[f'target/release/deps/{file}', {'name': file.rsplit('-', 1)[0], 'kind': [kind]}] for file, kind in files]


OUTAGE_TARGETS = cargo_targets(
    ('camera_packet-7d4cef101badae0c', 'test'), ('camera_sweep-807ab415bdd30d34', 'test'), ('render-20aba46475e869b6', 'lib'),
    ('fixed-a56a4f7271458a31', 'lib'), ('app-f88e3316fe29d199', 'test'), ('rondata-9dacf10d8985b7a3', 'bin'),
    ('clock-88d490d5a8c688a7', 'test'), ('client-b6904411fca651ed', 'bin'), ('rondata-584e20e9b6354029', 'lib'))
# The third gate of the drain of 2026-12-31 (`~/Library/Caches/attrition/gates/trial-5789/G3.log`), a client
# landing with the library kept: its `isolated/targets.json` in Cargo's order, and what each binary passed.
CLIENT_LANDING = (
    ('walk-aefe6b55c0920dc8', 'test', 1), ('app-00f99460e2b5b29a', 'test', 2), ('client-20ce6ba078b25cb9', 'bin', 918),
    ('clock-cf1f50b529dc5daa', 'test', 5), ('rondata-8f412f2a6e075a6f', 'bin', 0), ('rondata-1a2ba9c827954319', 'lib', 3617),
    ('sweep_p_t-823c774ca623e927', 'test', 254), ('sweep_a_f-7f5e726a2a31c776', 'test', 293), ('sim-75fc2a31ba20ddda', 'lib', 3394),
    ('sweep_g_o-0cd05c5a3debee2a', 'test', 388), ('sweep_u_z-28f4f9e18dc03c90', 'test', 414),
    ('camera_packet-7d4cef101badae0c', 'test', 1), ('camera_sweep-807ab415bdd30d34', 'test', 1),
    ('render-20aba46475e869b6', 'lib', 69), ('fixed-a56a4f7271458a31', 'lib', 13))
GREEN_LOG = (RELEASE_LOG.partition('failures:')[0].replace(' ... FAILED', ' ... ok')
             + 'test result: ok. 305 passed; 0 failed;'
             + RELEASE_LOG.partition('303 passed; 2 failed;')[2].partition('error: 1 target failed:')[0])


# A word filter RELEASE_LOG's rondata ran: what a lane gate names (1567).
WORD = ['the_gate_has_a_bounded_test_width']


def git_fixture(commits=(), theirs=(), ours=(), theirs_diff=None, conflicts=None, shows=None, heads=()):
    """A `git` runner for the gate's own reads (`branch_paths`,
    `base_moved`), so no case reads the real tree. Item 3366: 3360's lane
    gate refused for a moved base, and seven of these cases failed above
    the refusal because they read the tree the gate ran in. `theirs_diff`
    (Loop 3694) is the base side's `-U0` hunk text by path; `conflicts`
    (item 4598) the paths `git merge-tree` names conflicted; `shows` a file's
    text by `<rev>:<path>`; `heads` what HEAD reads each time it is asked,
    the last one from then on."""
    heads = list(heads) or ['9a7edbeef']
    def run(args, **kwargs):
        if args[:2] == ['git', 'rev-parse']:
            return SimpleNamespace(stdout=(heads.pop(0) if len(heads) > 1 else heads[0]) + '\n', returncode=0)
        if args[:2] == ['git', 'merge-tree']:
            if conflicts is None:
                raise AssertionError(f'the gate ran an unexpected git: {args}')
            return SimpleNamespace(stdout='7ree\n' + ''.join(p + '\n' for p in conflicts),
                                   returncode=1 if conflicts else 0)
        if args[:2] == ['git', 'merge-base']:
            out = 'f0rk\n'
        elif args[:2] == ['git', 'log']:
            out = ''.join(c + '\n' for c in commits)
        elif args[:3] == ['git', 'diff', '--name-only']:
            out = ''.join(p + '\n' for p in (ours if args[-1] == 'HEAD' else theirs))
        elif args[:3] == ['git', 'diff', '-U0'] and args[4] != 'HEAD':
            out = (theirs_diff or {}).get(args[-1], '')  # the base's side (Loop 3694)
        elif args[:3] in (['git', 'diff', '--name-status'], ['git', 'diff', '-U0']):
            out = ''  # `row_only_edits` (Loop 3608): no row-list edit in these cases
        elif args[:2] == ['git', 'show']:
            # `closed_rows_moved` (item 5375): a battery module with no row entries
            out = (shows or {}).get(args[-1], '')
        else:
            raise AssertionError(f'the gate ran an unexpected git: {args}')
        return SimpleNamespace(stdout=out, returncode=0)
    return run


# The base has not moved and the branch touched nothing.
UNMOVED = git_fixture()
# 3360's shape: the base gained two landings and both sides touched a table.
MOVED = git_fixture(commits=['c2729a5 Book 3337', '4a8c010 Book 3338'],
                    theirs=['crates/rondata/src/diff/battery.rs', 'docs/QUEUE.md'],
                    ours=['crates/rondata/src/diff/battery.rs', 'crates/sim/src/city.rs'])


def release_ran(kwargs, log=GREEN_LOG, present=True):
    """What a release child leaves behind: the fixture audit and the log."""
    write_request(kwargs['env']['RON_FIXTURE_AUDIT_DIR'], present)
    Path(kwargs['log']).write_text(log)


class FixtureOutput(unittest.TestCase):
    def test_mock_receipts_remain_visible_but_cannot_be_read_as_outer_steps(self):
        for name, count in [('test_every_child_has_explicit_install', 10),
                            ('test_clippy_and_fmt_run_before_the_release_suite', 9)]:
            with self.subTest(name=name), contextlib.redirect_stdout(io.StringIO()) as output:
                result = GateTests(name).run()
                self.assertTrue(result.wasSuccessful(), result.errors + result.failures)
                lines = output.getvalue().splitlines()
                self.assertTrue(any(line.startswith(f'[mock gate] Gate steps: {count} of 10') for line in lines))
                self.assertTrue(all(line.startswith('[mock gate] ') for line in lines), lines)
                if count == 9:
                    self.assertTrue(any(line.startswith('[mock gate]   failed: ') for line in lines))

    def test_fragmented_output_and_failure_restore_the_stream(self):
        class Interrupted(GateTests):
            def runTest(self):
                print('Gate ', end='')
                print('steps: partial\n  failed: sample')
                self.fail('sentinel')

        with contextlib.redirect_stdout(io.StringIO()) as output:
            result = Interrupted('runTest').run()
            self.assertIs(sys.stdout, output)
            print('outer')
        self.assertEqual(len(result.failures), 1)
        self.assertIn('sentinel', result.failures[0][1])
        self.assertEqual(output.getvalue(), '[mock gate] Gate steps: partial\n[mock gate]   failed: sample\nouter\n')


class IsolatedGate(MockGateCase):
    def test_shadow_is_explicit_and_confined_to_the_scoped_release(self):
        with tempfile.TemporaryDirectory() as tmp:
            install = Path(tmp) / 'install'
            (install / 'Data').mkdir(parents=True)
            (install / 'Data/rules.xml').touch()
            prior = Path(tmp) / 'previous'
            for options in ({}, {'scope': 'HEAD', 'isolated': False}, {'scope': 'HEAD', 'require_fixtures': False}):
                with self.assertRaisesRegex(ValueError, '--shadow-from requires'):
                    gate.gate(install, shadow_from=prior, **options)
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if 'tools/isolated_tests.py' in command:
                    self.assertEqual(kwargs['env']['RON_GATE_SHADOW_FROM'], str(prior.resolve()))
                    release_ran(kwargs)
                else:
                    self.assertNotIn('RON_GATE_SHADOW_FROM', kwargs['env'])
            with patch.object(gate, 'branch_paths', return_value=[]):
                gate.gate(install, report_dir=Path(tmp)/'report', require_fixtures=True,
                          scope='HEAD', shadow_from=prior, run=run, git=UNMOVED)

    def test_a_variable_of_ours_the_caller_had_is_named(self):
        """Reader e's E9 (pass 1256): an exported `RON_LOBBY_ONLY` narrows a test to one lobby, and it is `ok` with no line of the log."""
        with tempfile.TemporaryDirectory() as tmp:
            install = Path(tmp) / 'install'
            (install / 'Data').mkdir(parents=True)
            (install / 'Data/rules.xml').touch()

            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if 'tools/isolated_tests.py' in command:
                    release_ran(kwargs)
            bare = {name: value for name, value in os.environ.items() if not name.startswith(('RON_', 'ATTRITION_'))}
            for n, (had, scope, named) in enumerate((
                    ({}, 'HEAD', None),
                    # What the gate writes itself, or takes out.
                    ({'RON_INSTALL': 'x', 'RON_WALK_STRIDE': '3', 'RON_BUDGET_CPU': '4', 'ATTRITION_GATE_RUN': '1', 'HOME': bare['HOME']}, 'HEAD', None),
                    ({'RON_LOBBY_ONLY': 'one', 'ATTRITION_X': '', 'RON_VERIFY_EMU': '1'}, 'HEAD',
                     'ATTRITION_X=, RON_LOBBY_ONLY=one, RON_VERIFY_EMU=1, and the tests are given them'),
                    ({'RON_LOBBY_ONLY': 'one', 'RON_VERIFY_EMU': '1'}, None, 'RON_LOBBY_ONLY=one, and the tests are given it'))):
                said = io.StringIO()
                with self.subTest(had=had, scope=scope), patch.dict(os.environ, {**bare, **had}, clear=True), \
                        patch.object(gate, 'branch_paths', return_value=[]), contextlib.redirect_stdout(said):
                    gate.gate(install, report_dir=Path(tmp) / f'report-{n}', require_fixtures=True, scope=scope, run=run, git=UNMOVED)
                    lines = [line for line in said.getvalue().splitlines() if line.startswith('Shell: ')]
                    self.assertEqual([line.partition(': no gate')[0] for line in lines], [f'Shell: the caller had {named}'] if named else [])

    def test_all_six_phases_and_fixture_reporting_survive_isolation(self):
        with tempfile.TemporaryDirectory() as d:
            install = Path(d)/'install'
            (install/'Data').mkdir(parents=True)
            (install/'Data/rules.xml').write_text('authored fixture')
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                self.assertEqual(kwargs['env']['RON_GATE_RESOURCE_POLICY'], '1')
                if '--release' in command:
                    release_ran(kwargs)
            with contextlib.redirect_stdout(io.StringIO()) as output:
                report = gate.gate(install, report_dir=Path(d)/'report', require_fixtures=True,
                                   test_threads=4, isolated=True, run=run)
            raw = (report / 'fixture-coverage.json').read_bytes()
            self.assertIn('Fixture SHA-256: ' + hashlib.sha256(raw).hexdigest(), output.getvalue().splitlines())
            # The booking gate's ten: the seven, the sim's debug library (item 5788), and `merge pins` and `clock`
            # around its release step (the pass of 2026-11-15).
            self.assertEqual(len(calls), 10)
            self.assertIn('tools/isolated_tests.py', release_of(calls))
            self.assertEqual(json.loads((report/'fixture-coverage.json').read_text())['missing_fixtures'], 0)
            self.assertEqual(json.loads((report/'gate-policy.json').read_text())['memory_cap_gib'], 32)
            release = release_of(calls)
            self.assertEqual(release[release.index('--slots') + 1], '8')
            # Item 5779: unsaid, the width is asked of the host; `8` pins it.
            self.assertEqual(release[release.index('--lend') + 1], '4')
            self.assertIn('--booking', release)  # Where a verdict may be kept (item 5786).
            self.assertEqual(json.loads((report/'gate-policy.json').read_text())['isolated']['lend'], 4)
            for slots in (8, 12):
                calls.clear()
                pinned = gate.gate(install, report_dir=Path(d)/f'pinned-{slots}', require_fixtures=True,
                                   library_slots=slots, run=run)
                release = release_of(calls)
                self.assertEqual(release[release.index('--slots') + 1], str(slots))
                self.assertEqual(release[release.index('--lend') + 1], '0')
                self.assertEqual(json.loads((pinned/'gate-policy.json').read_text())['isolated']['lend'], 0)

            calls.clear()
            wide = gate.gate(install, report_dir=Path(d)/'wide', require_fixtures=True,
                             test_threads=4, library_slots=12, run=run)
            release = release_of(calls)
            self.assertEqual(release[release.index('--slots') + 1], '12')
            self.assertEqual(release[release.index('--test-threads') + 1], '4')
            self.assertEqual(json.loads((wide/'gate-policy.json').read_text())['isolated']['slots'], 12)
            with self.assertRaisesRegex(ValueError, 'requires the isolated runner'):
                gate.gate(install, isolated=False, library_slots=12)

    def test_small_checks_share_capacity_and_scoped_gate_cannot_silently_widen(self):
        self.assertEqual(gate.phase_budget(['python3', 'tools/offline_tests.py']), (4, 1024))
        # gate-5696 stopped at 1,048 MiB of a ceiling that was the reservation; the suite passes at 1,055.
        self.assertEqual(gate.phase_limit(['python3', 'tools/offline_tests.py']), 3072)
        self.assertEqual(gate.phase_budget(['cargo', 'fmt', '--check']), (2, 1024))
        self.assertEqual(gate.phase_budget(['cargo', 'clippy']), (8, 8192))
        self.assertEqual(gate.phase_limit(['cargo', 'clippy']), 32768)
        self.assertEqual(gate.phase_budget(['sh', 'tools/source_pins.sh']), (2, 1024))
        self.assertEqual(gate.phase_budget(['cargo', 'run', '-p', 'rondata', '--', '/game']), (2, 2048))
        self.assertEqual(gate.phase_limit(['cargo', 'run', '-p', 'rondata', '--', '/game']), 16384)
        # `--combined` runs under `memcap.sh <cap_gib>` and reserves its full cap.
        self.assertEqual(gate.phase_budget(['zsh', 'tools/memcap.sh', '20', 'cargo', 'test', '--release']), (8, 20480))
        self.assertEqual(gate.phase_budget(['zsh', 'tools/memcap.sh', '32', 'cargo', 'test', '--release']), (8, 32768))
        self.assertIsNone(gate.phase_limit(['zsh', 'tools/memcap.sh', '20', 'cargo', 'test', '--release']))
        # Builds reserve measured peaks (8 GiB) while keeping their 32 GiB ceiling;
        # a guard that is not `--built` keeps the reflex's reservation and 16 GiB ceiling.
        self.assertEqual(gate.phase_budget(['zsh', 'tools/guard.sh', '--built']), (8, 8192))
        self.assertEqual(gate.phase_limit(['zsh', 'tools/guard.sh', '--built']), 32768)
        self.assertEqual(gate.phase_budget(['zsh', 'tools/guard.sh']), (2, 4096))
        self.assertEqual(gate.phase_limit(['zsh', 'tools/guard.sh']), 16384)
        self.assertIsNone(gate.phase_limit(['cargo', 'clippy'], drain=True))
        # Selection and mode are checked separately from the admission wrapper.


class SharedEntryPoints(MockGateCase):
    def test_default_complete_is_isolated_but_scoped_and_lane_keep_selection(self):
        for options, isolated in [({}, True), ({'isolated': False}, False),
                                  ({'scope': 'HEAD'}, True), ({'lane': True, 'tests': WORD}, True)]:
            with self.subTest(options=options), tempfile.TemporaryDirectory() as d:
                install = Path(d)/'install'
                (install/'Data').mkdir(parents=True)
                (install/'Data/rules.xml').touch()
                calls = []
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    calls.append(command)
                    self.assertEqual(kwargs['env']['RON_GATE_RESOURCE_POLICY'], '1')
                    self.assertEqual(kwargs['env']['CARGO_BUILD_JOBS'], '8')
                    if '--release' in command:
                        release_ran(kwargs)
                with patch.object(gate, 'branch_paths', return_value=[]):
                    gate.gate(install, report_dir=Path(d)/'report', run=run, git=UNMOVED, **options)
                self.assertEqual('tools/isolated_tests.py' in release_of(calls), isolated)
                self.assertEqual(len(calls), 7 if options.get('lane') else 10)

    def test_isolated_and_combined_receive_identical_exact_exclusions(self):
        for options in [{}, {'scope': 'HEAD'}, {'lane': True, 'tests': WORD}]:
            commands = []
            for isolated in [False, True]:
                with tempfile.TemporaryDirectory() as d:
                    install = Path(d)
                    (install/'Data').mkdir()
                    (install/'Data/rules.xml').touch()
                    def run(command, **kwargs):
                        write_check_log(gate, command, kwargs)
                        if '--release' in command:
                            commands.append(command)
                            release_ran(kwargs)
                    with patch.object(gate, 'branch_paths', return_value=[]):
                        gate.gate(install, report_dir=install/'report', run=run, isolated=isolated,
                                  git=UNMOVED, **options)
            selections = [[c[i+1] for i, arg in enumerate(c) if arg == '--skip'] for c in commands]
            self.assertEqual(selections[0], selections[1])
            # The booking gate skips the clock (it runs alone after the
            # release step, the pass of 2026-11-15), and the whole one
            # nothing else; a lane skips its timed rows and keeps the clock.
            self.assertEqual(gate.CLOCK_TEST in selections[1], not options.get('lane'))
            self.assertEqual(selections[1] == [gate.CLOCK_TEST], not options)

    def test_standalone_guard_enters_once_and_preserves_filters_and_lane(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            tools = root/'tools'
            (tools/'explore').mkdir(parents=True)
            (root/'bin').mkdir()
            (tools/'guard.sh').write_text((gate.ROOT/'tools/guard.sh').read_text())
            (tools/'source_pins.sh').write_text((gate.ROOT/'tools/source_pins.sh').read_text())
            # A recording admission shim avoids process monitoring in this authored test.
            (tools/'resource_budget.py').write_text(
                'import sys,subprocess,json\nfrom pathlib import Path\n'
                'with Path("admissions").open("a") as f: f.write(json.dumps(sys.argv[1:])+"\\n")\n'
                'raise SystemExit(subprocess.run(sys.argv[sys.argv.index("--")+1:]).returncode)\n')
            for name in ['test_brief', 'test_queueledger', 'test_guard_reflex', 'test_corpus_pins']:
                (tools/'explore'/f'{name}.py').write_text('import unittest\nclass Authored(unittest.TestCase):\n def test_ok(self): self.assertTrue(True)\n')
            (tools/'explore'/'test_sweep_gen.py').write_text('import unittest\nclass FamilyRegistrations(unittest.TestCase):\n def test_ok(self): self.assertTrue(True)\n')
            (tools/'queueledger.py').write_text('')
            (tools/'nations_census.py').write_text('')  # the guard's --check (Loop 3972); a stub answers 0
            (tools/'shape.py').write_text('')  # the guard's --check (Loop 4070); a stub answers 0
            cargo = root/'bin/cargo'
            # A filter that ran no test is named (Loop 4040): the stub answers one passed.
            cargo.write_text('#!/bin/sh\nprintf "%s|%s|%s|%s\\n" "$*" "$CARGO_BUILD_JOBS" "$RUST_TEST_THREADS" "$RON_LANE" >> cargo-calls\n'
                             'echo "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"\n')
            cargo.chmod(0o700)
            for lane in ['', '1']:
                env = dict(os.environ, PATH=str(root/'bin')+os.pathsep+os.environ['PATH'], RON_LANE=lane)
                env.pop('RON_GUARD_ADMITTED', None)
                done = subprocess.run(['zsh', str(tools/'guard.sh'), '--built', 'authored_filter'],
                                      env=env, capture_output=True, text=True, timeout=10)
                self.assertEqual(done.returncode, 0, done.stderr)
            self.assertEqual(len((root/'admissions').read_text().splitlines()), 2)
            calls = (root/'cargo-calls').read_text().splitlines()
            self.assertEqual(sum('authored_filter' in line for line in calls), 2)
            self.assertEqual(sum('the_handoff' in line for line in calls), 1)
            self.assertTrue(all('|8|2|' in line for line in calls))
            debug = '-q -p sim --lib -- --test-threads='
            self.assertEqual(sum(debug in line for line in calls), 2)
            # `--sim-left` (DECISIONS 197 §2, item 5363): the debug library
            # is left, and the filter after it is still the item's.
            env.pop('RON_GUARD_ADMITTED', None)
            done = subprocess.run(['zsh', str(tools/'guard.sh'), '--built', '--sim-left', 'authored_filter'],
                                  env=env, capture_output=True, text=True, timeout=10)
            self.assertEqual(done.returncode, 0, done.stderr)
            after = (root/'cargo-calls').read_text().splitlines()[len(calls):]
            self.assertEqual(sum(debug in line for line in after), 0)
            self.assertEqual(sum('authored_filter' in line for line in after), 1)
            self.assertTrue(any('--release -p sim --lib no_float' in line for line in after))
            (root/'admissions').write_text('\n'.join((root/'admissions').read_text().splitlines()[:2]) + '\n')
            (tools/'check.sh').write_text((gate.ROOT/'tools/check.sh').read_text())
            env.pop('RON_GUARD_ADMITTED', None)
            done = subprocess.run(['zsh', str(tools/'check.sh'), 'test', '-p', 'sim', 'authored_filter'],
                                  env=env, capture_output=True, text=True, timeout=10)
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertEqual(len((root/'admissions').read_text().splitlines()), 3)
            self.assertIn('test --jobs 8 -p sim authored_filter|8|2|', (root/'cargo-calls').read_text())
            done = subprocess.run(['zsh', str(tools/'check.sh'), 'invalid'],
                                  env=env, capture_output=True, text=True, timeout=10)
            self.assertEqual(done.returncode, 2)
            self.assertEqual(len((root/'admissions').read_text().splitlines()), 3)
            # Replaced by a rename, never rewritten in place: since 2026-11-16
            # this host SIGKILLs an executable rewritten in place and run again
            # (27 of 30 here, exit 247 through the budget's wrapper; a rename
            # gives a new inode, 0 of 30).
            fresh = cargo.with_name('cargo.new')
            fresh.write_text('#!/bin/sh\nexit 7\n')
            fresh.chmod(0o700)
            os.replace(fresh, cargo)
            done = subprocess.run(['zsh', str(tools/'check.sh'), 'test'], env=env,
                                  capture_output=True, text=True, timeout=10)
            self.assertEqual(done.returncode, 7)

    def test_a_guard_filter_runs_on_both_crates_and_one_that_matches_nothing_is_named(self):
        # Loop 4040 (the seventy-sixth pass): `guard.sh <filter>` ran each
        # filter as `cargo test -p sim <filter>`, so a filter whose tests
        # live in `rondata` — every render and diff item's — ran nothing and
        # the reflex exited green. A filter runs against both crates, and one
        # that no test in either matched (an ignored test is no match, as in
        # `release_gate.unmatched_filters`) is named and the reflex exits 1.
        result = 'test result: ok. {n} passed; 0 failed; {i} ignored; 0 measured; 9 filtered out; finished in 0.00s'
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            tools = root/'tools'
            (tools/'explore').mkdir(parents=True)
            (root/'bin').mkdir()
            (tools/'guard.sh').write_text((gate.ROOT/'tools/guard.sh').read_text())
            (tools/'source_pins.sh').write_text((gate.ROOT/'tools/source_pins.sh').read_text())
            (tools/'resource_budget.py').write_text(
                'import sys,subprocess\n'
                'raise SystemExit(subprocess.run(sys.argv[sys.argv.index("--")+1:]).returncode)\n')
            for name in ['test_brief', 'test_queueledger', 'test_guard_reflex', 'test_corpus_pins']:
                (tools/'explore'/f'{name}.py').write_text('import unittest\nclass Authored(unittest.TestCase):\n def test_ok(self): self.assertTrue(True)\n')
            (tools/'explore'/'test_sweep_gen.py').write_text('import unittest\nclass FamilyRegistrations(unittest.TestCase):\n def test_ok(self): self.assertTrue(True)\n')
            (tools/'queueledger.py').write_text('')
            (tools/'nations_census.py').write_text('')
            (tools/'shape.py').write_text('')
            cargo = root/'bin/cargo'
            cargo.write_text(
                '#!/bin/sh\nprintf "%s\\n" "$*" >> cargo-calls\n'
                'case "$*" in\n'
                f'  *rondata_only*-p\\ rondata*|*-p\\ rondata*rondata_only*) echo "{result.format(n=1, i=0)}" ;;\n'
                f'  *rondata_only*) echo "{result.format(n=0, i=0)}" ;;\n'
                f'  *ignored_only*) echo "{result.format(n=0, i=1)}" ;;\n'
                f'  *matches_nothing*) echo "{result.format(n=0, i=0)}" ;;\n'
                f'  *) echo "{result.format(n=3, i=0)}" ;;\n'
                'esac\n')
            cargo.chmod(0o700)
            env = dict(os.environ, PATH=str(root/'bin')+os.pathsep+os.environ['PATH'], RON_LANE='1')
            env.pop('RON_GUARD_ADMITTED', None)

            def guard(*filters):
                (root/'cargo-calls').unlink(missing_ok=True)
                done = subprocess.run(['zsh', str(tools/'guard.sh'), *filters], cwd=root,
                                      env=env, capture_output=True, text=True, timeout=10)
                return done, (root/'cargo-calls').read_text().splitlines()

            done, calls = guard('rondata_only')
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            ran = [c for c in calls if 'rondata_only' in c]
            self.assertEqual(len(ran), 1, calls)
            self.assertIn('-p sim', ran[0])
            self.assertIn('-p rondata', ran[0])
            for filt in ['matches_nothing', 'ignored_only']:
                with self.subTest(filt=filt):
                    done, calls = guard('rondata_only', filt)
                    self.assertNotEqual(done.returncode, 0, done.stdout + done.stderr)
                    self.assertIn(f'matched no test in sim or rondata: {filt}', done.stdout + done.stderr)
                    self.assertNotIn('matched no test in sim or rondata: rondata_only', done.stdout + done.stderr)

    def test_combined_release_is_admitted_and_isolated_dispatcher_is_not_double_admitted(self):
        env = {'RON_GATE_RESOURCE_POLICY': '1'}
        for command, admitted in [(['cargo', 'test', '--release'], True),
                                  ([sys.executable, 'tools/isolated_tests.py', '--release'], False),
                                  (['zsh', 'tools/guard.sh', '--built'], True)]:
            with self.subTest(command=command), patch.object(gate.subprocess, 'run') as run:
                gate.run_logged(command, cwd='.', env=env, check=True)
                actual = run.call_args.args[0]
                self.assertEqual(any(str(v).endswith('resource_budget.py') for v in actual), admitted)
                if 'tools/guard.sh' in command:
                    self.assertEqual(run.call_args.kwargs['env']['RON_GUARD_ADMITTED'], '1')
        self.assertNotIn('RON_GUARD_ADMITTED', env)


class StaleAgentWorktrees(unittest.TestCase):
    # Loop 2724: three `agent-*` subagent worktrees of the thirty-fifth
    # tranche stood a day under the main checkout, two with unmerged tips,
    # and nothing named them. The booking gate refuses one older than the
    # limit; a lane gate never looks (the directory is shared by every lane).
    PORCELAIN = """\
worktree /Users/x/code/fun/attrition
HEAD 054d603c12000898e95165608c837e90ffac2580
branch refs/heads/main

worktree /Users/x/code/fun/attrition/.claude/worktrees/agent-a0651062ff871c606
HEAD b4e0ac06aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
branch refs/heads/worktree-agent-a0651062ff871c606

worktree /Users/x/code/fun/attrition/.claude/worktrees/agent-a0bec46101a67bd2c
HEAD e4d4aaa6aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
branch refs/heads/worktree-agent-a0bec46101a67bd2c

worktree /Users/x/code/fun/attrition/.claude/worktrees/replan-pdb
HEAD 2e78ba2eaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
branch refs/heads/worktree-replan-pdb
"""

    def test_a_tree_past_the_limit_is_named_and_a_young_one_is_not(self):
        ages = {'agent-a0651062ff871c606': 21.5, 'agent-a0bec46101a67bd2c': 1.2}
        stale = gate.stale_agent_worktrees(self.PORCELAIN, lambda p: ages[Path(p).name])
        self.assertEqual([(Path(p).name, round(h, 1), head[:8]) for p, h, head in stale],
                         [('agent-a0651062ff871c606', 21.5, 'b4e0ac06')])

    def test_a_tree_whose_age_is_unknown_is_not_named(self):
        stale = gate.stale_agent_worktrees(self.PORCELAIN, lambda p: None)
        self.assertEqual(stale, [])

    def test_the_booking_gate_refuses_and_the_lane_gate_does_not(self):
        stale = [('/x/.claude/worktrees/agent-a0651062ff871c606', 21.5, 'b4e0ac06')]
        with self.assertRaises(ValueError) as cm:
            gate.refuse_stale_agent_worktrees(stale, lane=False, merged=lambda head: False)
        self.assertIn('agent-a0651062ff871c606', str(cm.exception))
        self.assertIn('21.5 h', str(cm.exception))
        gate.refuse_stale_agent_worktrees(stale, lane=True, merged=lambda head: False)
        gate.refuse_stale_agent_worktrees([], lane=False, merged=lambda head: False)

    def test_a_merged_tree_past_the_limit_is_named_and_does_not_refuse(self):
        # Loop 4090: a builder's merged tree is clutter, not unnamed work.
        # The driver cannot remove one (the classifier refuses the reap, the
        # harness holds a lock), so a refusal on it stops every booking gate
        # on something the gate was never written for. It is printed; only
        # an unmerged tip past the limit refuses.
        stale = [('/x/.claude/worktrees/agent-a0651062ff871c606', 21.5, 'b4e0ac06'),
                 ('/x/.claude/worktrees/agent-a0bec46101a67bd2c', 9.0, 'e4d4aaa6')]
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            gate.refuse_stale_agent_worktrees(stale, lane=False, merged=lambda head: True)
        self.assertIn('agent-a0651062ff871c606 (21.5 h)', out.getvalue())
        self.assertIn('merged', out.getvalue())
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(ValueError) as cm:
            gate.refuse_stale_agent_worktrees(stale, lane=False, merged=lambda head: head == 'b4e0ac06')
        self.assertIn('agent-a0bec46101a67bd2c (9.0 h)', str(cm.exception))
        self.assertNotIn('agent-a0651062ff871c606', str(cm.exception))
        self.assertIn('agent-a0651062ff871c606 (21.5 h)', out.getvalue())


class ReleaseEvidence(unittest.TestCase):
    """The child exit, raw requests and test output are independent observations."""

    def release(self, *, code=0, lane=False, log=RELEASE_LOG, raw='1\t78\t61\n', block_summary=False,
                isolated=None, clock=True):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.report = Path(tmp.name)
        self.audit = self.report / 'fixture-requests'
        self.audit.mkdir()
        self.output, self.verdicts = io.StringIO(), []
        if block_summary:
            (self.report / 'test-summary.json').mkdir()
        if isolated:
            (self.report / 'isolated').mkdir()
            for name, data in isolated.items():
                (self.report / 'isolated' / name).write_text(json.dumps(data))

        def run(command, **kwargs):
            self.assertEqual(gate.step_name(command), 'release', 'unexpected clock after failure')
            if log is not None:
                Path(kwargs['log']).write_text(log)
            if raw is not None:
                (self.audit / 'one.tsv').write_text(raw)
            if code:
                raise subprocess.CalledProcessError(code, command)

        with contextlib.redirect_stdout(self.output), contextlib.redirect_stderr(self.output):
            commands = [['cargo', 'test', '--release']]
            if clock:
                commands.append(gate.clock_command())
            gate._run_steps(commands, run=run, env={},
                            audit_dir=self.audit, report_dir=self.report, require_fixtures=True,
                            reached=[], lane=lane, verdicts=self.verdicts)

    def test_truncated_request_cannot_mask_a_child_exit_or_lose_test_results(self):
        for code, lane in ((137, False), (101, True), (1, False)):
            with self.subTest(code=code, lane=lane):
                with self.assertRaises(subprocess.CalledProcessError) as caught:
                    self.release(code=code, lane=lane, raw='1\t78\t61\n0\t78')
                self.assertEqual(caught.exception.returncode, code)
                self.assertIn('one.tsv:2', self.output.getvalue())
                self.assertNotIn('Lane verdict:', self.output.getvalue())
                self.assertFalse((self.report / 'fixture-coverage.json').exists())
                tests = json.loads((self.report / 'test-summary.json').read_text())
                self.assertFalse(tests['release_completed'])
                self.assertEqual(len(tests['failed_tests']), 2)
                self.assertEqual(len(tests['binaries']), 4)

    def test_bad_audit_still_fails_a_successful_child_and_retains_its_summary(self):
        for raw in ('1\tzz\t61\n', '1\t78\tff\n', '1\t\t61\n', '1\t78\t\n'):
            with self.subTest(raw=raw):
                with self.assertRaisesRegex(ValueError, 'one.tsv:1'):
                    self.release(raw=raw, log='test result: ok. 1 passed; 0 failed;\n')
                self.assertTrue((self.report / 'test-summary.json').is_file())
                self.assertFalse((self.report / 'fixture-coverage.json').exists())

    def test_unwritable_summary_keeps_the_fixture_audit_and_the_child_failure(self):
        with self.assertRaises(subprocess.CalledProcessError) as caught:
            self.release(code=137, block_summary=True)
        self.assertEqual(caught.exception.returncode, 137)
        self.assertIn('test-summary.json', self.output.getvalue())
        audit = json.loads((self.report / 'fixture-coverage.json').read_text())
        self.assertEqual(audit['observed_requests'], 1)
        self.assertFalse(audit['release_completed'])

    def test_a_child_that_never_wrote_either_report_is_unobserved(self):
        with self.assertRaises(subprocess.CalledProcessError) as caught:
            self.release(code=137, raw=None, log=None)
        self.assertEqual(caught.exception.returncode, 137)
        self.assertIn('coverage is unobserved', self.output.getvalue())
        self.assertIn('no test result observed', self.output.getvalue())
        self.assertFalse(json.loads((self.report / 'fixture-coverage.json').read_text())['coverage_observed'])

    def test_zero_exit_never_overrides_failures_in_the_release_log(self):
        for log in (RELEASE_LOG, 'test result: FAILED. 1 passed; 0 failed;\n',
                    'test result: ok. 1 passed; 1 failed;\n',
                    'test one ... FAILED\ntest result: ok. 1 passed; 0 failed;\n'):
            with self.subTest(log=log[:30]), self.assertRaisesRegex(ValueError, 'reported failures'):
                self.release(log=log)

    def test_paperwork_cannot_hide_an_unaccounted_failure(self):
        # Both the lib and bin may print the same crate name. Even balanced
        # totals across those headings do not account for either binary.
        same = RELEASE_LOG.replace('sim-6a7b8c', 'rondata-6a7b8c')
        second = same.replace('ok. 831 passed; 0 failed;', 'FAILED. 830 passed; 1 failed;')
        cases = {
            'unnamed': second,
            'balanced': second.replace('303 passed; 2 failed;', '304 passed; 1 failed;'),
            'zero': RELEASE_LOG.replace('ok. 831', 'FAILED. 831'),
            'wrong status': RELEASE_LOG.replace('FAILED. 303', 'ok. 303'),
            'extra failure': RELEASE_LOG.replace('303 passed; 2 failed;', '302 passed; 3 failed;'),
            'repeated name': RELEASE_LOG.replace('floors::the_handoff_s_scoreboard_is_the_floors',
                                                  'endpoint::the_handoff_s_endpoint_is_the_pinned_counts'),
            'missing result': RELEASE_LOG.replace('test result: ok. 831', 'truncated'),
            'missing heading': RELEASE_LOG.replace('Running unittests src/main.rs', 'unreadable'),
            'extra target': RELEASE_LOG.replace('1 target failed:', '2 targets failed:'),
            'unfinished': RELEASE_LOG + '   Doc-tests more\n',
        }
        for case, log in cases.items():
            with self.subTest(case=case):
                with self.assertRaises(subprocess.CalledProcessError) as caught:
                    self.release(log=log, code=101, lane=True)
                self.assertEqual(caught.exception.returncode, 101)
                tests = json.loads((self.report / 'test-summary.json').read_text())
                self.assertTrue(tests['inconsistencies'])
                self.assertIn('Lane verdict: incomplete', self.output.getvalue())
                self.assertNotIn('red only', self.output.getvalue() + ''.join(self.verdicts))

    def test_a_lane_release_that_exits_other_than_its_tests_still_prints_a_verdict(self):
        # Item 5480's lane gate `gate-20261221T110301-53152` (2026-12-21):
        # its release step ran every test and wrote both reports, one client
        # test red, then exited 125 — two supervisors' `stop_group` raised
        # when `pgrep` failed under the host outage, over the client's own
        # 101 and the doctests' 0 — and the gate ended in a traceback with no
        # `Lane verdict:`. The same red one merge earlier, exiting 101,
        # printed one. Red first: nothing was printed before the raise.
        exits = [0, 0, 0, 0, 0, 0, 0, 125, 0, 125]
        with self.assertRaises(subprocess.CalledProcessError) as caught:
            self.release(code=125, log=OUTAGE_RELEASE_LOG, lane=True, clock=False,
                         isolated={'targets.json': OUTAGE_TARGETS, 'exit-codes.json': exits})
        self.assertEqual(caught.exception.returncode, 125)
        said = [l for l in self.output.getvalue().splitlines() if l.startswith('Lane verdict:')]
        self.assertEqual(len(said), 1, said)
        verdict = said[0]
        self.assertTrue(verdict.startswith("Lane verdict: red on an exit not the tests' (125): "), verdict)
        self.assertIn("the worker's own (1): client::play::fidelity::fidelity_inventory_matches_the_queue", verdict)
        self.assertIn('client exited 125 where its tests say 101', verdict)
        self.assertIn('the doctests exited 125 where theirs say 0', verdict)
        self.assertIn('resource budget:', verdict)
        self.assertNotIn('red only', verdict)
        # A kill (memcap's 137) with every test green says so, and is never green.
        with self.assertRaises(subprocess.CalledProcessError):
            self.release(code=137, log=GREEN_LOG, lane=True, clock=False)
        said = [l for l in self.output.getvalue().splitlines() if l.startswith('Lane verdict:')]
        self.assertEqual(len(said), 1, said)
        self.assertIn("red on an exit not the tests' (137)", said[0])
        self.assertIn('none failed', said[0])
        # The same log exiting 101, as the earlier gate did: the verdict it printed.
        with self.assertRaises(subprocess.CalledProcessError) as caught:
            self.release(code=101, log=OUTAGE_RELEASE_LOG, lane=True, clock=False,
                         isolated={'targets.json': OUTAGE_TARGETS,
                                   'exit-codes.json': [0, 0, 0, 0, 0, 0, 0, 101, 0, 0]})
        self.assertIn("Lane verdict: red on the worker's own (1): "
                      'client::play::fidelity::fidelity_inventory_matches_the_queue', self.output.getvalue())
        # A step that ran no test prints no verdict, as before.
        with self.assertRaises(subprocess.CalledProcessError):
            self.release(code=125, log='error: could not compile `sim`\n', lane=True, clock=False)
        self.assertNotIn('Lane verdict:', self.output.getvalue())

    def test_incomplete_success_cannot_advance_to_the_clock(self):
        for suffix in ('   Doc-tests more\n', 'test result: ok. 1 passed; 0 failed;\n'):
            with self.subTest(suffix=suffix), self.assertRaisesRegex(ValueError, 'inconsistent'):
                self.release(log=GREEN_LOG + suffix)

    def test_exit_101_must_be_explained_by_the_binary_that_returned_it(self):
        # As printed by the isolated runner, library first, then side
        # binaries. exit-codes.json instead has Cargo order, then doctests.
        log = RELEASE_LOG.replace('fixed-0a1b2c', 'rondata-0a1b2c')

        def evidence(library, binary, sim, doc):
            return {'targets.json': [['rondata-3d4e5f', {'name': 'rondata', 'kind': ['bin']}],
                                     ['sim-6a7b8c', {'name': 'sim', 'kind': ['lib']}],
                                     ['rondata-0a1b2c', {'name': 'rondata', 'kind': ['lib']}]],
                    'exit-codes.json': [binary, sim, library, doc]}

        good = evidence(0, 101, 0, 0)
        self.release(code=101, log=log, lane=True, isolated=good, clock=False)
        # Held for the gate to print once its other steps have ended.
        self.assertIn('red only', self.verdicts[0])
        self.assertNotIn('Lane verdict:', self.output.getvalue())
        for case, receipts in {
            'extra': evidence(0, 101, 101, 0),
            'swapped': evidence(101, 0, 0, 0),
            'doctests': evidence(0, 101, 0, 101),
            'missing': {'targets.json': good['targets.json']},
            'invalid': {**good, 'exit-codes.json': []},
        }.items():
            with self.subTest(case=case):
                with self.assertRaises(subprocess.CalledProcessError) as caught:
                    self.release(code=101, log=log, lane=True, isolated=receipts, clock=False)
                self.assertEqual(caught.exception.returncode, 101)
                self.assertIn('Lane verdict: incomplete', self.output.getvalue())
                self.assertIn('isolated', self.output.getvalue())

    def client_landing(self, *, exits=None, docs=0, red=(), targets=lambda targets: targets, log=lambda order: order, code=0, lane=False):
        """The gate's reading of that landing's release step: the exits `exits` ({file: exit}) of its
        binaries for 0, `red` those a test of which failed, and what the case makes of the targets
        and of the order the blocks were printed in, the library first and the client last."""
        listed, exits = targets(list(CLIENT_LANDING)), exits or {}
        order = log(sorted(CLIENT_LANDING, key=lambda one: one[0].startswith('client') - one[0].startswith('rondata-1a2b')))
        said = ''.join(
            f'     Running unittests crates/{file}.rs (target/release/deps/{file})\nrunning {passed} tests\n'
            + (f'test one ... FAILED\ntest result: FAILED. {passed} passed; 1 failed;\n' if file in red
               else f'test result: ok. {passed} passed; 0 failed;\n') for file, _, passed in order)
        return self.release(
            code=code, lane=lane, log=said + '   Doc-tests rondata\nrunning 3 tests\ntest result: ok. 3 passed; 0 failed;\n', clock=False,
            isolated={'targets.json': cargo_targets(*((file, kind) for file, kind, _ in listed)),
                      'exit-codes.json': [exits.get(file, 0) for file, *_ in listed] + [docs]})

    def test_the_order_the_binaries_were_printed_in_is_no_evidence_against_their_exits(self):
        # Red first: item 5789 runs a kept library's client last, and the drain's third gate was `Gate red: release,
        # ValueError: inconsistent release results: isolated exits [… client third …] disagree`, with every test green.
        self.client_landing()
        self.assertIn('Test summary: rondata ok 3617 passed; walk ok 1 passed;', self.output.getvalue())
        self.assertNotIn('inconsistencies', json.loads((self.report / 'test-summary.json').read_text()))

    def test_what_the_exits_and_the_log_do_not_both_hold_is_red_in_any_order(self):
        client, library, binary, sim = (CLIENT_LANDING[at][0] for at in (2, 5, 4, 8))
        def without(file):
            return lambda order: [one for one in order if one[0] != file]
        def twice(file):
            return lambda order: [one for one in order if one[0] == file] + order
        for case, (how, said) in {
            'no block of it in the log': (dict(log=without(client)), f'{client} has an exit and no result in the log'),
            'no exit of it': (dict(targets=without(client)), f'{client} has a result in the log and no exit'),
            'printed twice': (dict(log=twice(sim)), f'{sim} is there twice by the log'),
            'listed twice': (dict(targets=twice(sim)), f'{sim} is there twice by targets.json'),
            'an exit its tests do not give': (dict(exits={client: 101}), f'{client} exited 101 where its tests say 0'),
            "another's red": (dict(exits={sim: 101}, red=(client,)), f'{sim} exited 101 where its tests say 0'),
            "the red of the library's namesake": (dict(exits={library: 101}, red=(binary,)), f'{binary} exited 0 where its tests say 101'),
            'the doctests': (dict(docs=101), 'isolated doctest exit 101 disagrees with test results'),
        }.items():
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    self.client_landing(**how)
                self.assertIn(said, str(json.loads((self.report / 'test-summary.json').read_text()).get('inconsistencies')))

    def test_a_lane_s_verdict_names_the_binary_whose_exit_it_was_in_any_order(self):
        # Laid one over the other by place, the client's own 125 was the clock's, and the red client no one's.
        client, app = CLIENT_LANDING[2][0], CLIENT_LANDING[1][0]
        with self.assertRaises(subprocess.CalledProcessError):
            self.client_landing(code=125, lane=True, exits={client: 125, app: 137}, red=(client,))
        said, = (line for line in self.output.getvalue().splitlines() if line.startswith('Lane verdict:'))
        self.assertIn("not the tests' exit: app exited 137 where its tests say 0, client exited 125 where its tests say 101;", said)


class GateTests(MockGateCase):
    def setUp(self):
        super().setUp()
        # A mock gate reads a quiet host. Since the pass of 2026-12-20, second,
        # a red offline step beside a host over its cores runs once more
        # (`_run_offline`), and `host_load()` is the real host's: the booking
        # gate of 5446 and 5443 (`gate-5446-5443.log`) ran this suite at a
        # load of 51 on 16 cores, and the mock offline red was called twice.
        # A test that wants a load patches `host_load` itself, inside this one.
        self.enterContext(patch.object(gate, 'host_load', return_value=0.0))
        # Nor does it spawn a child to read the host's creation counter.
        self.enterContext(patch.object(gate.host_creations, 'read', return_value=None))

    def test_missing_install_never_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                gate.gate(tmp, run=lambda *a, **k: self.fail('ran without install'))

    def test_source_pins_propagate_the_live_ledgers_failure_before_building(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            tools = root/'tools'
            tools.mkdir()
            (tools/'queueledger.py').write_text("print('unbooked 4406')\nraise SystemExit(1)\n")
            (tools/'shape.py').write_text("print('shape reached')\n")
            result = subprocess.run(['sh', str(gate.ROOT/'tools/source_pins.sh')],
                                    cwd=root, capture_output=True, text=True)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(result.stdout.splitlines(), ['unbooked 4406'])

    def test_every_child_has_explicit_install(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').write_text('authored placeholder')
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                self.assertEqual(kwargs['env']['RON_INSTALL'], str(path.resolve()))
                self.assertTrue(kwargs['check'])
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs)
            gate.gate(path, report_dir=path/'report', run=run)
            self.assertEqual(len(calls), 10)
            self.assertEqual(calls[0], ['sh', 'tools/source_pins.sh'])
            self.assertEqual(calls[2], [sys.executable, 'tools/offline_tests.py', '--jobs', '6'])
            self.assertEqual(calls[4][:4], ['cargo','run','-p','rondata'])
            self.assertIn('--release', release_of(calls))

    def test_clippy_and_fmt_run_before_the_release_suite(self):
        # 639: a worker whose suite was red only on the queue's lines stopped
        # there, and clippy — after it in the list — never ran; the commander's
        # gate then failed on that worker's own `collapsible_if`. The cheap
        # checks go first, and a suite that fails still leaves them said.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs, RELEASE_LOG)
                    raise subprocess.CalledProcessError(101, command)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run)
            names=[gate.step_name(c) for c in calls]
            self.assertEqual(names, ['pins','fmt','offline','clippy','survey','debug','guard','merge pins','release'])
            self.assertLess(names.index('clippy'), names.index('release'))
            self.assertLess(names.index('fmt'), names.index('release'))

    def test_the_steps_line_names_what_a_red_gate_never_reached(self):
        # The other half of 639: "red only on my lines" is read off the gate's
        # last line, never inferred from what a worker remembers running.
        commands=[[sys.executable,'tools/offline_tests.py'],['cargo','clippy'],['cargo','fmt','--check'],
                  ['cargo','run','-p','rondata','--','x'],['zsh','tools/memcap.sh','20','cargo','test','--release'],
                  ['zsh','tools/guard.sh','--built']]
        self.assertEqual(gate.steps_line(commands, commands),
                         'Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)')
        self.assertEqual(gate.steps_line(commands, commands[:2]),
                         'Gate steps: 2 of 6 ran (offline, clippy); not reached: fmt, survey, release, guard')
        self.assertEqual(gate.steps_line(commands, []),
                         'Gate steps: 0 of 6 ran (none); not reached: offline, clippy, fmt, survey, release, guard')

    def test_the_receipt_carries_the_step_minutes(self):
        # The forty-second pass: the lane gate is 21.6 of the 33.6 minutes a
        # landing waits and ran 11 to 51 minutes on a box at a load of ten,
        # and nothing in the receipt says which step took them. Red first:
        # no `Gate minutes:` line, and `_run_steps` kept no clock.
        self.assertEqual(gate.minutes_line(['offline', 'clippy', 'release'], [12.0, 114.0, 744.6]),
                         'Gate minutes: offline 0.2, clippy 1.9, release 12.4')
        self.assertEqual(gate.minutes_line(['offline', 'clippy'], [12.0]),
                         'Gate minutes: offline 0.2; not reached: clippy')
        self.assertEqual(gate.minutes_line(['offline'], []), 'Gate minutes: none ran; not reached: offline')
        with tempfile.TemporaryDirectory() as d:
            install = Path(d)/'install'
            (install/'Data').mkdir(parents=True)
            (install/'Data/rules.xml').write_text('authored fixture')
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                gate.gate(install, report_dir=Path(d)/'report', test_threads=4, isolated=True, run=run)
            lines = out.getvalue().splitlines()
            self.assertTrue(lines[-5].startswith('Gate minutes: pins '), lines[-5:])
            self.assertTrue(lines[-4].startswith('Gate steps: 10 of 10 ran'), lines[-5:])

    def test_the_receipt_carries_the_host_load(self):
        # Loop 3091: the admission receipt reads seconds while the lane gates
        # ran at half speed; the load at start and end, beside the cores, is
        # what a pass reads for contention. Red first: no such line was printed.
        self.assertEqual(gate.load_line(21.3, 32.04, 16), 'Host load: 21.3 at start, 32.0 at end, on 16 cores')
        self.assertEqual(gate.load_line(None, None, 0), 'Host load: n/a at start, n/a at end, on 0 cores')
        with tempfile.TemporaryDirectory() as d:
            install = Path(d)/'install'
            (install/'Data').mkdir(parents=True)
            (install/'Data/rules.xml').write_text('authored fixture')
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                gate.gate(install, report_dir=Path(d)/'report', test_threads=4, isolated=True, run=run)
            lines = out.getvalue().splitlines()
            self.assertTrue(lines[-2].startswith('Host load: '), lines[-4:])
            self.assertTrue(lines[-3].startswith('Admission wait: '), lines[-4:])
            self.assertTrue(lines[-1].startswith('Host top: '), lines[-4:])
            self.assertTrue(lines[-6].startswith('Host lease: '), lines[-6:])

    def test_the_receipt_carries_the_host_s_process_creations(self):
        # The host outage of 2026-12-21: a per-boot 32-bit counter of process
        # creations neared 2^31 and launchd refused every new process; a test
        # binary had created 8,000 a second for days and no receipt showed a
        # rate. Red first: no such line was printed. It stands above the
        # positional tail (`Gate steps:` fourth from last, `Host top:` last),
        # and a reader that fails or raises prints n/a and changes no exit.
        start = gate.host_creations.Reading(processes=10, versions=1_000, at=100.0)
        end = gate.host_creations.Reading(processes=1_010, versions=2_000_000, at=1100.0)
        for readings, expected in (([start, end], 'Host creations: 1,999,000 over 1,000 s, 1,999/s '
                                                  '(1,000 processes); counter 2,000,000 of 2,147,483,648 '
                                                  '(0.1 %); STORM'),
                                   ([None, end], 'Host creations: n/a (the counter could not be read at start)'),
                                   (RuntimeError('sysmond service not found'),
                                    'Host creations: n/a (the counter could not be read at start and end)')):
            with self.subTest(expected=expected), tempfile.TemporaryDirectory() as d:
                install = Path(d)/'install'
                (install/'Data').mkdir(parents=True)
                (install/'Data/rules.xml').write_text('authored fixture')
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    if '--release' in command:
                        release_ran(kwargs)
                out = io.StringIO()
                with contextlib.redirect_stdout(out), \
                        patch.object(gate.host_creations, 'read', side_effect=readings):
                    gate.gate(install, report_dir=Path(d)/'report', test_threads=4, isolated=True, run=run)
                lines = out.getvalue().splitlines()
                said = [l for l in lines if l.startswith('Host creations: ')]
                self.assertEqual(len(said), 1, said)
                self.assertTrue(said[0].startswith(expected), said[0])
                self.assertTrue(lines[-4].startswith('Gate steps: 10 of 10 ran'), lines[-8:])
                self.assertTrue(lines[-6].startswith('Host lease: '), lines[-8:])
                self.assertLess(lines.index(said[0]), len(lines) - 7)

    # The pass of 2026-11-12: two timing tests went red at load 46-51 on 16
    # cores and the receipt said only the number; `Host top:` names what the
    # load was made of. Red first: no such function or line existed.
    PS = '''  0.0 /sbin/launchd
 98.2 /Users/x/.cargo/bin/cargo
 45.5 /opt/rust/bin/rustc
 40.1 /opt/rust/bin/rustc
  3.0 /Applications/Google Chrome.app/Contents/MacOS/Google Chrome Helper (Renderer)
  2.5 python3
 12.0 /usr/local/bin/wineloader
  0.4 zsh
  0.4 /bin/zsh

garbage line
'''

    def test_the_top_commands_sum_cpu_by_basename(self):
        self.assertEqual(gate.host_top_summary(self.PS),
                         [('cargo', 98.2), ('rustc', 85.6), ('wineloader', 12.0),
                          ('Google Chrome Helper (Renderer)', 3.0), ('python3', 2.5)])
        self.assertEqual(gate.host_top_summary(self.PS, n=2), [('cargo', 98.2), ('rustc', 85.6)])
        self.assertEqual(gate.host_top_summary(''), [])

    def test_the_top_line_reads_end_then_start(self):
        end = [('cargo', 98.2), ('rustc', 85.6)]
        self.assertEqual(gate.top_line(end, [('zsh', 0.84)]),
                         'Host top: cargo 98.2, rustc 85.6 at end; zsh 0.8 at start')
        self.assertEqual(gate.top_line(None, None), 'Host top: n/a at end; n/a at start')

    # Item 5353 (parked 5348a): `Host top:` names commands, not whose lease
    # they run under, so a load of 80.4 could not say whether the lanes'
    # builds were outside the budget. `Host lease:` splits the same `ps`
    # CPU into the processes under a held slot's supervisor or child (its
    # process group and descendants) and the rest. Red first: no such
    # function or line existed.
    LEASE_PS = '''  1     0     1   0.0 /sbin/launchd
  100   1   100   2.0 /opt/python/Python
  101   100 101 580.0 /opt/rust/bin/rustc
  102   101 101  40.0 /opt/rust/bin/rustc
  200   1   200   1.5 /opt/python/Python
  201   200 201  90.0 /x/target/release/deps/rondata-584e
  300   1   300 120.0 /opt/rust/bin/rustc
  301   1   301  60.0 /Applications/Skydive.app/Contents/MacOS/Skydive
  302   1   302  30.5 /opt/python/Python
garbage
'''
    LEASE_HELD = [
        dict(slot=0, owner=dict(lease='a', supervisor_pid=100, child_pid=101, cpu=8)),
        dict(slot=1, owner=dict(lease='a', supervisor_pid=100, child_pid=101, cpu=8)),
        dict(slot=2, owner=dict(lease='b', supervisor_pid=200, child_pid=None, cpu=1)),
        dict(slot=3, owner=None),
    ]

    def test_the_lease_split_sums_cpu_under_held_slots_and_the_rest(self):
        leased, slots, unleased, top = gate.host_lease_summary(self.LEASE_PS, self.LEASE_HELD)
        # lease a: 2.0 + 580.0 + 40.0; lease b, admitted with no child yet:
        # its supervisor, and 201 as its descendant.
        self.assertEqual((round(leased, 1), slots, round(unleased, 1)), (7.1, 4, 2.1))
        self.assertEqual(top, [('rustc', 1.2), ('Skydive', 0.6), ('Python', 0.3)])
        self.assertEqual(gate.host_lease_summary('', []), (0.0, 0, 0.0, []))

    def test_the_lease_line_reads_end_then_start(self):
        end = (7.135, 4, 2.105, [('rustc', 1.2), ('Skydive', 0.6)])
        self.assertEqual(gate.lease_line(end, (0.0, 0, 0.04, [])),
                         'Host lease: leased 7.1 cores over 4 slots, unleased 2.1 (rustc 1.2, Skydive 0.6) at end; '
                         'leased 0.0 cores over 0 slots, unleased 0.0 at start')
        self.assertEqual(gate.lease_line(None, None), 'Host lease: n/a at end; n/a at start')

    def test_wider_release_is_capped_and_other_children_stay_conservative(self):
        for width in (2, 3, 4, 6, 8):
            with self.subTest(width=width), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                calls=[]
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    calls.append(command)
                    self.assertEqual(kwargs['env']['RUST_TEST_THREADS'], '2')
                    self.assertNotIn('RON_TEST_MEMCAP_GIB', kwargs['env'])
                    if '--release' in command:
                        # The thirty-fifth steer: 20 GiB for a lane's width, 40 for the booking gate's.
                        self.assertEqual(command[:3], ['zsh','tools/memcap.sh','20' if width <= 4 else '32'])
                        self.assertEqual(command[-5:], ['--', f'--test-threads={width}', '--exact', '--skip',
                                                        gate.CLOCK_TEST])
                        release_ran(kwargs)
                with patch.dict('os.environ', RUST_TEST_THREADS='16', RON_TEST_MEMCAP_GIB='999'):
                    gate.gate(path, report_dir=path/'report', test_threads=width, run=run, isolated=False)
                self.assertEqual(len(calls), 10)
                policy=json.loads((path/'report/gate-policy.json').read_text())
                self.assertEqual(policy['release_test_threads'], width)
                self.assertEqual(policy['memory_cap_gib'], 20 if width <= 4 else 32)

    def test_unmeasured_width_never_runs(self):
        for width in (0, 1, 5, 7, 16, '4', 4.0, True):
            with self.subTest(width=width), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                with self.assertRaises(ValueError):
                    gate.gate(path, test_threads=width, run=lambda *a, **k: self.fail('ran invalid width'))

    def test_offline_failure_stops_before_install_survey_and_release(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                calls.append(command)
                if command == [sys.executable, 'tools/offline_tests.py', '--jobs', '6']:
                    raise subprocess.CalledProcessError(1, command)
                if '--release' in command:
                    release_ran(kwargs)
            # The host's own load would send a red beside it to the second
            # run (`_run_offline`); this test is the quiet host's path
            # (item 5445: red at load 147 and 37, green at 11).
            quiet, gate.host_load = gate.host_load, lambda: 0.0
            try:
                with self.assertRaises(subprocess.CalledProcessError):
                    gate.gate(path, report_dir=path/'report', run=run)
            finally:
                gate.host_load = quiet
            self.assertEqual(calls, [['sh', 'tools/source_pins.sh'], ['cargo', 'fmt', '--check'],
                                     [sys.executable, 'tools/offline_tests.py', '--jobs', '6']])

    def test_a_pin_that_reads_the_tree_is_red_in_the_first_step_and_the_guard_before_release(self):
        # Loop 4070: 4063's inline test tail was red on the structure pin
        # at minute 49.5 of a whole gate, and the blind list and the
        # paperwork guards sat in the release step and the guard step behind
        # it. Red first: the gate's first step was the offline suites and
        # its last the guard. The pins step (`shape.py --check`, nothing
        # built) is first and stops the gate; the guard step precedes the
        # release step, so its reds stop the gate before the suite.
        for failing, ran in [('pins', ['pins']),
                             ('guard', ['pins', 'fmt', 'offline', 'clippy', 'survey', 'debug', 'guard'])]:
            with self.subTest(failing=failing), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                calls=[]
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    calls.append(command)
                    if gate.step_name(command) == failing:
                        raise subprocess.CalledProcessError(1, command)
                    if '--release' in command:
                        release_ran(kwargs)
                out = io.StringIO()
                with contextlib.redirect_stdout(out), self.assertRaises(subprocess.CalledProcessError):
                    gate.gate(path, report_dir=path/'report', run=run)
                self.assertEqual([gate.step_name(c) for c in calls], ran)
                steps = out.getvalue().splitlines()[-4]
                self.assertTrue(steps.startswith('Gate steps: ') and 'not reached: ' in steps, steps)
                self.assertTrue(steps.endswith(' merge pins, release, clock'), steps)

    def test_failed_survey_stops_before_tests(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def fail(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if command[:2] == ['cargo', 'run']:
                    raise subprocess.CalledProcessError(1, command)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=fail)
            self.assertEqual([gate.step_name(c) for c in calls], ['pins','fmt','offline','clippy','survey'])

    def test_summary_reports_requests_not_skipped_tests(self):
        with tempfile.TemporaryDirectory() as tmp:
            write_request(tmp, False, 'absent', 'test_a')
            write_request(tmp, False, 'absent', 'test_b')
            write_request(tmp, True, 'present', 'test_a')
            summary=gate.summarize_requests(tmp, release_completed=True)
            self.assertEqual(summary['observed_requests'], 3)
            self.assertEqual(summary['missing_fixtures'], 1)
            self.assertEqual(summary['fixtures'][0]['tests'], ['test_a','test_b'])
            self.assertFalse(summary['complete_corpus_claim'])

    def test_malformed_audit_is_not_a_clean_report(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp)/'123.tsv').write_text('0\t00')
            with self.assertRaises(ValueError):
                gate.summarize_requests(tmp, release_completed=True)

    def test_absence_policy_and_unobserved_coverage(self):
        for emit, strict, succeeds in [(True,False,True),(True,True,False),(False,False,False)]:
            with self.subTest(emit=emit, strict=strict), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    if '--release' in command and emit:
                        release_ran(kwargs, present=False)
                if succeeds:
                    gate.gate(path, report_dir=path/'report', run=run, require_fixtures=strict)
                else:
                    with self.assertRaises(ValueError):
                        gate.gate(path, report_dir=path/'report', run=run, require_fixtures=strict)
                report=json.loads((path/'report/fixture-coverage.json').read_text())
                self.assertEqual(report['observed_requests'], int(emit))

    def test_failed_release_retains_incomplete_audit(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs, RELEASE_LOG)
                    raise subprocess.CalledProcessError(1, command)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run)
            report=json.loads((path/'report/fixture-coverage.json').read_text())
            self.assertFalse(report['release_completed'])
            # 339: the red binary does not hide the ones behind it.
            tests=json.loads((path/'report/test-summary.json').read_text())
            self.assertFalse(tests['release_completed'])
            self.assertEqual([row['name'] for row in tests['binaries']], ['fixed','rondata','sim','doc-tests sim'])
            self.assertEqual(tests['failed_tests'], [
                'rondata::diff::endpoint::the_handoff_s_endpoint_is_the_pinned_counts',
                'rondata::diff::floors::the_handoff_s_scoreboard_is_the_floors'])
            self.assertEqual(tests['binaries_failed'], 1)
            self.assertEqual(tests['binaries'][2], {'name':'sim','result':'ok','passed':831,'failed':0})

    def test_release_runs_every_binary_past_a_red_one(self):
        # 339: cargo's default stops at the first failing binary, and on a
        # word-moving item rondata is red by design — so the sim suite,
        # no_float, soak and docs_guard included, never ran in a worker's gate.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    self.assertIn('--no-fail-fast', command)
                    self.assertLess(command.index('--no-fail-fast'), command.index('--'))
                    release_ran(kwargs, RELEASE_LOG)
                    raise subprocess.CalledProcessError(101, command)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run, isolated=False)
            self.assertIn('--no-fail-fast', release_of(calls))

    def test_release_without_a_test_result_is_unobserved(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs, log='     Running unittests src/lib.rs (target/release/deps/sim-6a7b8c)\n')
            with self.assertRaises(ValueError):
                gate.gate(path, report_dir=path/'report', run=run)

    def test_the_default_runner_keeps_the_exit_code_and_the_log(self):
        with tempfile.TemporaryDirectory() as tmp:
            log=Path(tmp)/'release-tests.log'
            script='import sys; print("test result: ok. 1 passed; 0 failed; 0 ignored"); print("boom", file=sys.stderr); sys.exit(137)'
            # The runner echoes bytes directly. Check the raw copy before
            # sending the diagnostic through the fixture's text stream.
            with io.TextIOWrapper(io.BytesIO()) as echoed:
                with contextlib.redirect_stdout(echoed), self.assertRaises(subprocess.CalledProcessError) as caught:
                    gate.run_logged([sys.executable,'-c',script], cwd=tmp, env={}, check=True, log=str(log))
                self.assertEqual(echoed.buffer.getvalue(), log.read_bytes())
            self.assertEqual(caught.exception.returncode, 137)
            text=log.read_text()
            print(text, end='', flush=True)
            self.assertIn('test result: ok. 1 passed', text)
            self.assertIn('boom', text)
            self.assertEqual(gate.summarize_tests(log, release_completed=False)['binaries'][0]['passed'], 1)

    # The lane gate (parked 969, the seventeenth pass). Twenty of twenty
    # worker gates in one tranche exited 1 by design — a worker re-pins a
    # word and may not write the queue's line for it — so none reached
    # `guard`, and four had a red of their own among the expected ones.
    def lane_run(self, log, returncode=101):
        calls=[]
        def run(command, **kwargs):
            write_check_log(gate, command, kwargs)
            calls.append((command, kwargs['env']))
            if '--release' in command:
                release_ran(kwargs, log=log)
                raise subprocess.CalledProcessError(returncode, command)
        return calls, run

    def test_a_lane_gate_red_only_on_the_commander_s_lines_reaches_the_guard(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual([gate.step_name(c) for c, _ in calls],
                             ['pins','fmt','offline','clippy','survey','guard','release'])
            self.assertEqual(calls[5][1].get('RON_LANE'), '1')
            self.assertIn("Lane verdict: red only on the commander's lines (2)", said)
            self.assertIn('Gate steps: 7 of 7 ran', said)

    def test_a_wholly_green_lane_gate_prints_its_verdict_before_its_minutes(self):
        # Loop 3761: 3758's lane gate ran six of six with nothing red and
        # printed no `Lane verdict:`, and docs_guard asks every journal to
        # quote one.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append((command, kwargs['env']))
                if '--release' in command:
                    release_ran(kwargs)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            lines=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertEqual(len(calls), 7)
            verdicts=[l for l in lines if l.startswith('Lane verdict:')]
            self.assertEqual(verdicts, ['Lane verdict: green, nothing red'])
            minutes=next(i for i, l in enumerate(lines) if l.startswith('Gate minutes:'))
            self.assertLess(lines.index(verdicts[0]), minutes)
            # A forgiven red prints its own verdict and never a green one.
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report2', run=run, lane=True, tests=WORD, git=UNMOVED)
            said=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertEqual(len([l for l in said if l.startswith('Lane verdict:')]), 1)
            self.assertNotIn('Lane verdict: green, nothing red', said)

    def test_a_lane_gate_red_at_the_guard_says_it_has_no_verdict_and_what_to_do(self):
        # The pass of 2026-11-25 (DECISIONS 157 §4): item 4650's lane was cut
        # off a booking commit whose queue was red at the guard, so its gate
        # stopped there twice, the lane ran its filters by hand and landed,
        # and the booking gate went red on two client pins no gate had run.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append((command, kwargs['env']))
                if gate.step_name(command) == 'guard':
                    raise subprocess.CalledProcessError(101, command)
            with patch('builtins.print') as printed, self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            said=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertEqual(gate.step_name(calls[-1][0]), 'guard')
            self.assertIn(gate.LANE_GUARD_RED, said)
            self.assertFalse([l for l in said if l.startswith('Lane verdict:')])
            self.assertIn('ccc update', gate.LANE_GUARD_RED)
            # The commander's gate takes no advice: its guard's red is its own.
            calls.clear()
            with patch('builtins.print') as printed, self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report2', run=run, git=UNMOVED)
            said=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertNotIn(gate.LANE_GUARD_RED, said)

    def test_a_lane_gate_red_on_the_worker_s_own_test_stops_and_names_it(self):
        own=RELEASE_LOG.replace(
            'test diff::floors::the_gate_has_a_bounded_test_width ... ok',
            'test diff::floors::the_gate_has_a_bounded_test_width ... FAILED')
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(own)
            with patch('builtins.print') as printed, self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual(gate.step_name(calls[-1][0]), 'release')
            self.assertIn("Lane verdict: red on the worker's own (1)", said)
            self.assertIn('rondata::diff::floors::the_gate_has_a_bounded_test_width', said)

    def test_a_lane_gate_never_forgives_a_kill(self):
        # memcap's 137 with the commander's tests red before it died: the
        # suite did not finish, so "only" is not something the log can say.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG, returncode=137)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            self.assertEqual(gate.step_name(calls[-1][0]), 'release')

    def test_a_lane_gate_refuses_a_tree_with_no_journal(self):
        # Parked 1699: 1639's chain died on a `sed`, the journal was never
        # written, and the gate ran green without it.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, item=999999,
                          git=UNMOVED)
            self.assertIn('item-999999.md', str(refused.exception))
            self.assertEqual(calls, [])
            # An item whose journal is in the tree gates (1735's is).
            self.assertTrue(gate.journal_of(1735))
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report2', run=run, lane=True, tests=WORD, item=1735,
                          git=UNMOVED)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertIn('Gate pid: ', said)
            self.assertEqual(len(calls), 7)
            with self.assertRaises(ValueError):
                gate.gate(path, report_dir=path/'report3', run=run, item=1735)

    def test_the_commander_s_gate_forgives_nothing(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with self.assertRaises(subprocess.CalledProcessError):
                gate.gate(path, report_dir=path/'report', run=run)
            self.assertEqual(gate.step_name(calls[-1][0]), 'release')
            self.assertNotIn('RON_LANE', calls[-1][1])

    def test_the_commander_s_lines_are_tests_that_exist(self):
        # A renamed test would leave the list forgiving nothing, in silence.
        root=Path(__file__).resolve().parents[2]
        source='\n'.join(p.read_text() for p in [
            root/'crates/rondata/src/diff/floors.rs',
            root/'crates/rondata/src/diff/endpoint.rs',
            root/'crates/rondata/src/diff/game_end.rs',
            root/'crates/rondata/src/diff/held_out.rs',
            root/'crates/rondata/src/diff/held_sixteenth.rs',
            root/'crates/rondata/src/diff/held_thirty_fourth.rs',
            root/'crates/rondata/src/diff/sample.rs',
            root/'crates/rondata/src/census.rs',
            root/'crates/sim/src/docs_guard.rs',
            root/'crates/client/src/play.rs'])
        for name in gate.COMMANDERS_LINES:
            self.assertIn(f'fn {name}()', source, name)
        guard=(root/'tools/guard.sh').read_text()
        self.assertIn('RON_LANE', guard)

    def guard_over(self, lane, said, code):
        """`guard.sh --built` over a cargo whose areas test says `said` and exits `code`:
        `(exit, output, the cargo calls)`. A run of `docs_guard` that does not skip that test is red with it."""
        name = 'the_areas_sentence_is_the_table_s'
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root/'tools').mkdir()
            (root/'bin').mkdir()
            (root/'tools/guard.sh').write_text((gate.ROOT/'tools/guard.sh').read_text())
            (root/'tools/nations_census.py').write_text('')
            (root/'said').write_text(said)
            cargo = root/'bin/cargo'
            cargo.write_text(f"""#!/bin/sh
echo "$*" >> calls
case "$*" in
  *"--skip {name}"*) ;;
  *"--lib docs_guard"*) cat said; exit {code} ;;
esac
echo "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"
""")
            cargo.chmod(0o700)
            env = dict(os.environ, PATH=str(root/'bin')+os.pathsep+os.environ['PATH'], RON_LANE=lane,
                       RON_GUARD_ADMITTED='1', RON_GUARD_PRIOR_STEPS_DONE='1')
            done = subprocess.run(['zsh', str(root/'tools/guard.sh'), '--built'], env=env, capture_output=True,
                                  text=True, timeout=20)
            return done.returncode, done.stdout + done.stderr, (root/'calls').read_text().splitlines()

    def test_a_lane_that_moves_the_areas_table_is_forgiven_the_two_sentences_at_the_guard(self):
        # Lane 5676 (2026-12-27): its landing drew an area, the queue's and
        # the tracks' sentence was the driver's to write, and its gate
        # stopped at the guard step with no `Lane verdict:`.
        name = 'the_areas_sentence_is_the_table_s'
        rust = (gate.ROOT/'crates/sim/src/docs_guard.rs').read_text()
        body = rust.split(f'fn {name}()')[1].split('\n}\n')[0]
        self.assertIn('section 145.5 counts {want:?}', body)
        self.assertIn('`{drawn} of {live} live areas', body)
        owed = '31 of 32 live areas of the strip and the bar are drawn; 0 takes the mouse unseen and 1 act unseen'
        parsed = ('panicked at crates/sim/src/docs_guard.rs:903:5:\ndocs/CLIENT_INPUT.md section 145.5 counts '
                  '[31, 32, 0, 1] (drawn, live, takes the mouse unseen, acts unseen), and each of the two says once: '
                  f'`{owed}`: ["docs/QUEUE.md says [[30, 32, 1, 1]]"]\n')
        code, said, calls = self.guard_over('1', parsed, 101)
        self.assertEqual(code, 0, said)
        self.assertIn('Lane guard: forgiven', said)
        self.assertIn(owed, said)
        self.assertTrue(any('no_float' in c for c in calls), 'and the guard goes on')
        # A table that does not parse is the lane's own; so is a count under the guard's floor, or a build error.
        for own in ('called `Result::unwrap()` on an `Err` value: "expected area 3 in four cells: | 4 |"',
                    "section 145.5's table reads 31 areas", 'error[E0425]: cannot find value'):
            code, said, calls = self.guard_over('1', own, 101)
            self.assertNotEqual(code, 0, own)
            self.assertIn(own, said)
            self.assertNotIn('forgiven', said)
        # The driver's gate holds it as it did.
        code, said, _ = self.guard_over('', parsed, 101)
        self.assertNotEqual(code, 0)
        self.assertNotIn('forgiven', said)
        # A lane whose sentences agree says nothing, and the release step forgives what the guard did.
        code, said, _ = self.guard_over('1', '', 0)
        self.assertEqual(code, 0, said)
        self.assertNotIn('Lane guard', said)
        self.assertTrue(gate.lane_verdict([f'sim::docs_guard::{name}'])[0])

    def test_the_census_s_pin_is_one_of_the_commander_s_lines(self):
        # Loop 2367 (the thirty-fourth pass): two sweep lanes re-pinned
        # `census::SIMULATION_BACKED` in the same landing and seven of the
        # thirteen merges of one commander session backed out on it. The
        # shared pin is the commander's at booking, so its red is forgiven on
        # a lane, like the queue's lines.
        self.assertIn('the_census_s_simulation_share_is_pinned', gate.COMMANDERS_LINES)

    def test_the_game_end_line_is_one_of_the_commander_s_lines(self):
        # Item 5484: a worker re-pins `GAME_END` and the driver writes the
        # line, so its red alone lets a lane's gate through; a red of
        # `GAME_END` itself is the worker's own.
        self.assertIn('the_handoff_s_game_end_line_is_the_pin', gate.COMMANDERS_LINES)
        line = 'rondata::diff::game_end::tests::the_handoff_s_game_end_line_is_the_pin'
        own = 'rondata::diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours'
        self.assertTrue(gate.lane_verdict([line])[0])
        self.assertFalse(gate.lane_verdict([line, own])[0])

    def test_the_next_battery_s_queue_guards_are_the_commander_s_lines(self):
        # The pass of 2026-12-08 (DECISIONS 180 §6): both read `docs/QUEUE.md`
        # for an item a worker may not mint, and a landing that closes a row
        # is what trips them. Item 5114's lane gate read `red on the worker's
        # own (1)` on the first, and item 5127's on the second.
        root=Path(__file__).resolve().parents[2]
        held=(root/'crates/rondata/src/diff/held_out.rs').read_text()
        for name in ('a_battery_past_its_trigger_has_its_successor_in_the_queue',
                     'a_free_seat_takes_the_successor'):
            self.assertIn(name, gate.COMMANDERS_LINES)
            body=held[held.index(f'fn {name}()'):][:6000]
            self.assertIn('QUEUE.md', body, f'{name} reads the queue')
        ok, line = gate.lane_verdict([
            'rondata::diff::held_out::tests::a_battery_past_its_trigger_has_its_successor_in_the_queue',
            'rondata::diff::held_out::tests::a_free_seat_takes_the_successor'])
        self.assertTrue(ok, line)
        self.assertIn("red only on the commander's lines (2)", line)

    # Loop 4030 (the seventy-fifth pass): 3995 wired a port-backed function,
    # its lane gate ran the census pin (0.72 s, under the lane budget) and
    # forgave its red as the commander's line, and the verdict named the
    # test and never the count — so the pin stood at 588 against a measured
    # 589 until the booking gate went red on it, the tranche's one red gate.
    # The forgiven verdict carries the measured triple against the pin's,
    # so the journal's quoted verdict hands the commander the re-pin.
    CENSUS_PIN = 'rondata::census::tests::the_census_s_simulation_share_is_pinned'
    CENSUS_PANIC = (
        "thread 'census::tests::the_census_s_simulation_share_is_pinned' panicked at "
        "crates/rondata/src/census.rs:762:9:\n"
        "assertion `left == right` failed: the census moved: re-pin `census::SIMULATION_BACKED`, "
        "`SIMULATION_PORT_BACKED` and `SIMULATION_FUNCTIONS` to (backed, port, functions) as measured, "
        "and the handoff's `Census:` line with them\n"
        "  left: (1448, 589, 3611)\n"
        " right: (1448, 588, 3611)\n")

    def test_the_census_s_move_is_read_off_its_panic(self):
        self.assertEqual(gate.census_moved(self.CENSUS_PANIC), ((1448, 589, 3611), (1448, 588, 3611)))
        self.assertIsNone(gate.census_moved(RELEASE_LOG))
        # Another assertion's left/right is not the census's.
        self.assertIsNone(gate.census_moved('assertion `left == right` failed\n  left: (1, 2, 3)\n right: (1, 2, 4)\n'))

    def test_a_forgiven_census_red_names_the_measured_count_and_whose_re_pin_it_is(self):
        forgiven, line = gate.lane_verdict([self.CENSUS_PIN], census=((1448, 589, 3611), (1448, 588, 3611)))
        self.assertTrue(forgiven, line)
        self.assertIn('(1448, 589, 3611)', line)
        self.assertIn('(1448, 588, 3611)', line)
        self.assertIn('port 588 → 589', line)
        self.assertIn('Loop 4030', line)
        # Its measure lost from the log: the verdict says how to take it.
        forgiven, line = gate.lane_verdict([self.CENSUS_PIN])
        self.assertTrue(forgiven, line)
        self.assertIn('tools/census.py --layers --json', line)
        self.assertIn('Loop 4030', line)
        # A green census says nothing of it.
        forgiven, line = gate.lane_verdict(['rondata::diff::floors::the_handoff_s_scoreboard_is_the_floors'])
        self.assertNotIn('Loop 4030', line)

    def census_red_log(self):
        return RELEASE_LOG.replace('303 passed; 2 failed;', '302 passed; 3 failed;').replace(
            'test diff::floors::the_gate_has_a_bounded_test_width ... ok',
            'test diff::floors::the_gate_has_a_bounded_test_width ... ok\n'
            'test census::tests::the_census_s_simulation_share_is_pinned ... FAILED')

    def test_3995_s_lane_gate_prints_the_census_it_measured(self):
        # 3995's shape: a chapter lane touching a sim path, its word's
        # filters, `--no-widen`; the census pin red and forgiven. Combined
        # (one cargo log, the panic in it) and isolated (the panic in the
        # failed test's own log, which `measurements.jsonl` names).
        touched = git_fixture(ours=['crates/sim/src/ai/transport/carry_idle.rs', 'docs/GOLDEN.md'])
        word = WORD  # the fixture log's; 3995's were golden, transport, caravan, first_parting …
        for isolated in (False, True):
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                def run(command, **kwargs):
                    write_check_log(gate, command, kwargs)
                    if '--release' in command:
                        log = self.census_red_log()
                        if isolated:
                            out = Path(command[command.index('--output') + 1])
                            (out/'tests').mkdir(parents=True)
                            (out/'targets.json').write_text(json.dumps([
                                ['fixed-0a1b2c', {'name': 'fixed', 'kind': ['lib']}],
                                ['rondata-3d4e5f', {'name': 'rondata', 'kind': ['bin']}],
                                ['sim-6a7b8c', {'name': 'sim', 'kind': ['lib']}]]))
                            (out/'exit-codes.json').write_text('[0, 101, 0, 0]')
                            (out/'tests'/'0007.log').write_text(self.CENSUS_PANIC)
                            (out/'measurements.jsonl').write_text(json.dumps(
                                {'name': 'census::tests::the_census_s_simulation_share_is_pinned',
                                 'success': False, 'log': str(out/'tests'/'0007.log')}) + '\n')
                        else:
                            log = log.replace('failures:\n\n', 'failures:\n\n---- census::tests::'
                                              'the_census_s_simulation_share_is_pinned stdout ----\n'
                                              + self.CENSUS_PANIC + '\n', 1)
                        release_ran(kwargs, log=log)
                        raise subprocess.CalledProcessError(101, command)
                with patch('builtins.print') as printed, \
                        patch.object(gate, 'crate_tests', return_value={}):
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=word,
                              no_widen=True, isolated=isolated, git=touched)
                said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
                verdict=next(l for l in said.splitlines() if l.startswith('Lane verdict:'))
                self.assertIn("red only on the commander's lines (3)", verdict)
                self.assertIn('port 588 → 589', verdict, isolated)
                self.assertIn('(1448, 589, 3611)', verdict)

    def test_the_journal_quote_guard_is_forgiven_on_a_lane_and_the_verdict_names_the_remedy(self):
        # Loop 3277 (the forty-fourth pass): the journal guard asks a lane's
        # journal to quote `Lane verdict:` and `Gate minutes:` — lines that
        # exist only once the lane gate has run — so fourteen of twenty
        # first lane gates were red on it alone, and the lane that added the
        # lines did not re-run. The guard is a line the worker cannot write
        # before the gate: forgiven on a lane, held at the booking gate, and
        # the verdict says what to add.
        name = 'a_journal_quotes_its_lane_verdict_and_gate_minutes'
        self.assertIn(name, gate.COMMANDERS_LINES)
        forgiven, line = gate.lane_verdict([f'sim::docs_guard::{name}'])
        self.assertTrue(forgiven, line)
        self.assertIn("red only on the commander's lines", line)
        self.assertIn('quote this gate', line)
        forgiven, line = gate.lane_verdict([f'sim::docs_guard::{name}', 'sim::x::a_red_of_the_worker_s_own'])
        self.assertFalse(forgiven)
        self.assertNotIn('quote this gate', line)
        guard = (Path(__file__).resolve().parents[2] / 'tools/guard.sh').read_text()
        self.assertIn(f'--skip {name}', guard)

    def test_a_lane_gate_on_a_moved_base_names_the_paths_both_sides_touched_and_refuses_the_done_line(self):
        # Loop 3341 (the forty-fifth pass): 3335 announced its landing on a
        # base four landings behind and 3338 on one two behind; both merges
        # backed out at `ccc merge` on the battery tables every promotion
        # edits, and each cost the lane an update, a resolve and a second
        # gate after it had said landed. The lane gate reads how far the
        # base has moved since the branch left it and which paths both
        # sides touched; with any such path it refuses the done line and
        # names `ccc update`. Made to fail first on 3338's shape.
        def git(args):
            if args[:2] == ['git', 'merge-base']:
                return 'f0rk\n'
            if args[:2] == ['git', 'log']:
                return 'c2729a5 Book 3337\n4a8c010 Book 3338\n'
            if args[:3] == ['git', 'diff', '--name-only'] and args[-1] == 'worktree-replan-pdb':
                return 'crates/rondata/src/diff/battery.rs\ncrates/rondata/src/diff/testkit.rs\ndocs/QUEUE.md\n'
            return 'crates/rondata/src/diff/battery.rs\ncrates/sim/src/city.rs\n'
        def run(command, **kwargs):
            return SimpleNamespace(stdout=git(command), returncode=0)
        commits, overlap = gate.base_moved('worktree-replan-pdb', run=run)
        self.assertEqual(len(commits), 2)
        self.assertEqual(overlap, ['crates/rondata/src/diff/battery.rs'])
        line = gate.base_line('worktree-replan-pdb', commits, overlap)
        self.assertIn('Base moved: 2 commit(s)', line)
        self.assertIn('battery.rs', line)
        self.assertIn('ccc update', line)
        # No overlap: the line says land on this verdict after the update.
        line = gate.base_line('worktree-replan-pdb', commits, [])
        self.assertIn('no path both sides touched', line)
        self.assertIn('ccc update', line)
        # Not moved at all.
        self.assertIn('has not moved', gate.base_line('worktree-replan-pdb', [], []))
        # Through the gate: green steps, a base that moved with an overlap
        # while the gate ran (item 3366 reads it before the first step too,
        # where it had not), and the gate exits red on the line alone.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, \
                 patch.object(gate, 'base_moved', side_effect=[([], []), (commits, overlap)]), \
                 self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertIn('Base moved: 2 commit(s)', said)
            self.assertIn('Gate steps: 7 of 7 ran', said)
            self.assertIn('battery.rs', str(refused.exception))

    def test_a_lane_gate_names_the_tree_it_ran_on_beside_the_base_s_commits(self):
        # The pass of 2026-12-24: two lanes of the tranche read the SHA on
        # `Base moved:`, the base's new tip, as the tree they had gated. The
        # gate prints its own HEAD beside that line, says when HEAD moved
        # while it ran, and `Base moved:` says its commits were not gated.
        commits = ['c2729a5 Book 3337', '4a8c010 Book 3338']
        for overlap in ([], ['docs/PARKED.md'], ['crates/rondata/src/diff/battery.rs']):
            self.assertIn('c2729a5..4a8c010, NOT in the tree this gate read)',
                          gate.base_line('worktree-replan-pdb', commits, overlap))
        self.assertIn('NOT in the tree', gate.base_line('worktree-replan-pdb', ['c2729a5 x'], ['docs/AI.md'],
                                                        row_lists=['docs/AI.md']))
        def said(heads):
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                _, run = self.lane_run(RELEASE_LOG)
                with patch('builtins.print') as printed:
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                              git=git_fixture(commits=commits, theirs=['docs/QUEUE.md'],
                                              ours=['crates/sim/src/city.rs'], heads=heads))
                policy = json.loads((path/'report'/'gate-policy.json').read_text())
                self.assertEqual(policy['lane']['head'], heads[0])
            lines = [str(c.args[0]) for c in printed.call_args_list if c.args]
            at = next(i for i, line in enumerate(lines) if line.startswith('Base moved:'))
            self.assertTrue(lines[at + 1].startswith('Gated tree:'), lines[at:])
            return lines[at + 1]
        line = said(['0urs1'])
        self.assertIn('Gated tree: 0urs1,', line)
        self.assertNotIn('moved', line)
        self.assertNotIn('4a8c010', line)
        line = said(['0urs1', '0urs2'])
        self.assertIn('Gated tree: 0urs1,', line)
        self.assertIn('HEAD moved during the gate, to 0urs2', line)
        # A HEAD git cannot read is said, never guessed.
        def broken(args, **kwargs):
            raise subprocess.CalledProcessError(128, args)
        self.assertIsNone(gate.head_now(run=broken))
        self.assertIn('could not be read', gate.gated_line(None, None))
        self.assertIn('could not be read', gate.gated_line('0urs1', None))

    def test_every_test_that_reads_the_handoff_is_one_of_the_commander_s_lines(self):
        # The other direction (the nineteenth pass): a handoff guard added
        # and left off the list turns every lane's gate red on a line the
        # worker may not write.
        import re
        root=Path(__file__).resolve().parents[2]
        source='\n'.join(p.read_text() for p in [
            root/'crates/rondata/src/diff/floors.rs',
            root/'crates/rondata/src/diff/endpoint.rs',
            root/'crates/rondata/src/diff/held_out.rs'])
        reads=set(re.findall(r'fn (the_handoff_s_\w+)\(\)', source))
        self.assertGreaterEqual(len(reads), 5)
        self.assertEqual(reads - set(gate.COMMANDERS_LINES), set())

    # The lane gate's suite (1567, DECISIONS 63 amended): every landing ran
    # the whole release suite three times on one box, and a third lane
    # bought no wall clock. The lane gate leaves the slow timed tests — the
    # two coverage pins first — to the booking gate, and runs the word's.
    TIMINGS = ('# a comment\n'
               '118.13\tdiff::coverage::every_key_the_dump_prints_is_read_or_pinned\n'
               '79.70\tdiff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned\n'
               '50.40\tdiff::harness::tests::run218_s_word_frame_is_widened_whole\n'
               '19.58\tdiff::second::tests::run589_s_word_frame_is_widened_whole\n'
               '1.00\tdiff::golden::at_the_budget\n'
               '0.02\tdiff::floors::tests::the_gate_has_a_bounded_test_width\n')

    def release_command(self, touched=(), row_only=(), **kw):
        kw.setdefault('isolated', False)  # Retain reference-runner selection assertions.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            # A `whole=True` call takes the whole-lane flock; on the host's
            # own file it waits forever inside a real `--lane --whole` gate,
            # which holds that file while its offline step runs this test
            # (item 4198's gate, twice at the 30-minute cap).
            kw.setdefault('whole_lock', path/'whole-lane.lock')
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs)
            with patch('builtins.print'), patch.object(gate, 'branch_paths', return_value=list(touched)), \
                    patch.object(gate, 'row_only_edits', return_value=set(row_only)):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED, **kw)
            policy=json.loads((path/'report/gate-policy.json').read_text())
        return next(c for c in calls if '--release' in c), policy

    def test_a_lane_gate_leaves_the_slow_timed_tests_to_the_booking_gate(self):
        command, policy = self.release_command(lane=True, tests=WORD)
        skipped=[command[i+1] for i, a in enumerate(command) if a == '--skip']
        self.assertIn('--exact', command)
        self.assertIn('diff::coverage::every_key_the_dump_prints_is_read_or_pinned', skipped)
        self.assertIn('diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned', skipped)
        self.assertNotIn('diff::floors::tests::the_gate_has_a_bounded_test_width', skipped)
        # The tests that read a walk's rows are left too, counted apart (item 5769).
        self.assertIn('diff::held_all::first::the_rows_score_as_pinned', skipped)
        self.assertEqual(len(skipped), policy['lane']['skipped'] + policy['lane']['readers_left'])
        self.assertGreater(policy['lane']['skipped'], 400)
        self.assertEqual(command[:7], ['zsh','tools/memcap.sh','20','cargo','test','--release','--no-fail-fast'])
        self.assertEqual(command[command.index('--'):command.index('--') + 3],
                         ['--', '--test-threads=4', '--exact'])

    def test_a_lane_that_touches_no_sim_path_leaves_the_sim_crate_to_the_booking_gate(self):
        # Loop 3653 (the fifty-seventh pass): every stand-up's lane gate of
        # the fifty-seventh tranche fired Loop 3608's rule — 758 timed tests
        # left to the booking gate, the receipts say — and still ran 16–19
        # release minutes, because the timings file times the data crate
        # alone and the sim crate's five test binaries (the four emulator
        # sweep targets and the lib) ran whole: 682 s at four threads in the
        # pass's replay of 3626's gate, against the data crate's kept set. A
        # branch that touches no path under `crates/sim/` cannot change
        # those binaries, so its lane gate leaves them to the booking gate,
        # which always runs them; the paperwork guards in `sim` run in the
        # guard step (`guard.sh --built`) on every lane as before.
        rows = ['crates/rondata/src/diff.rs', 'crates/rondata/src/diff/battery.rs',
                'crates/rondata/src/diff/greek_gunpowder_pair.rs', 'docs/AI.md', 'docs/ROADS.md']
        command, policy = self.release_command(touched=rows, row_only=rows[:3], lane=True, tests=WORD)
        self.assertEqual(command[command.index('--no-fail-fast'):command.index('--')],
                         ['--no-fail-fast', '--workspace', '--exclude', 'sim', '--exclude', 'client'])
        self.assertIn('--skip', command)
        self.assertEqual(policy['lane']['sim_crate'], 'left to the booking gate')
        # A sweep lane touches `sweep/`, which never widens: the timed set is
        # still left, and its own sweeps run.
        command, policy = self.release_command(touched=['crates/sim/src/sweep/x.rs'], lane=True, tests=WORD)
        self.assertNotIn('sim', left_packages(command))
        self.assertIn('--skip', command)
        self.assertEqual(policy['lane']['sim_crate'], 'run')
        # A sim edit widens, and runs everything.
        command, policy = self.release_command(touched=['crates/sim/src/fight.rs'], lane=True, tests=WORD)
        self.assertNotIn('sim', left_packages(command))
        self.assertEqual(beyond_the_old(command), [])
        self.assertEqual(policy['lane']['sim_crate'], 'run')
        # `--lane --whole` runs every test; the booking gate is never cut.
        command, policy = self.release_command(touched=rows, row_only=rows[:3], lane=True, whole=True)
        self.assertNotIn('--exclude', command)
        self.assertEqual(policy['lane']['sim_crate'], 'run')
        command, policy = self.release_command(touched=rows, scope='abc1234')
        self.assertNotIn('--exclude', command)
        self.assertNotIn('lane', policy)
        # The default runner is the per-binary dispatcher (`isolated_tests.py`):
        # the second replay of 3626's gate ran every sweep with the receipt
        # saying `left to the booking gate`, because only the combined
        # command carried the exclusion. Both paths carry it.
        command, policy = self.release_command(touched=rows, row_only=rows[:3], lane=True, tests=WORD, isolated=True)
        self.assertIn('tools/isolated_tests.py', command)
        self.assertEqual(command[command.index('--exclude-package') + 1], 'sim')
        self.assertEqual(policy['lane']['sim_crate'], 'left to the booking gate')
        command, policy = self.release_command(touched=['crates/sim/src/sweep/x.rs'], lane=True, tests=WORD, isolated=True)
        self.assertNotIn('sim', left_packages(command))
        command, policy = self.release_command(touched=rows, scope='abc1234', isolated=True)
        self.assertNotIn('--exclude-package', command)

    def test_a_widened_lane_that_touches_no_sim_path_still_leaves_the_sim_crate(self):
        # Loop 3653's sequel (the fifty-eighth pass): the cut was tied to a
        # lane that keeps the fast suite, and two of the tranche's nine
        # stand-ups widened on one data-crate file each — 3629 on a comment
        # moved in `battery.rs`, 3665 on a debug print in `harness.rs` —
        # and ran the sim crate's five binaries for eleven minutes apiece
        # (release 18.0 and 18.3 against the seven cut stand-ups' 5.6–6.9).
        # The sim crate depends on nothing in the workspace, so a data-crate
        # edit that widens the timed set cannot move its binaries: the cut
        # reads the branch's paths alone, widened or not.
        command, policy = self.release_command(touched=['crates/rondata/src/diff/harness.rs'],
                                               lane=True, tests=WORD)
        self.assertEqual(beyond_the_old(command), [])
        self.assertEqual(command[command.index('--no-fail-fast'):command.index('--')],
                         ['--no-fail-fast', '--workspace', '--exclude', 'sim', '--exclude', 'client'])
        self.assertEqual(policy['lane']['sim_crate'], 'left to the booking gate')
        command, policy = self.release_command(touched=['crates/rondata/src/diff/harness.rs'],
                                               lane=True, tests=WORD, isolated=True)
        self.assertEqual(command[command.index('--exclude-package') + 1], 'sim')
        # What the binaries are built from besides the crate: the workspace
        # manifest, the lock, the toolchain pin and cargo's config keep them.
        for path in ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml'):
            command, policy = self.release_command(touched=[path, 'docs/AI.md'], lane=True, tests=WORD)
            self.assertNotIn('sim', left_packages(command), path)
            self.assertEqual(policy['lane']['sim_crate'], 'run', path)

    def test_a_branch_that_touches_only_the_emulator_keeps_the_sim_crate(self):
        # Loop 3777 (the sixty-third pass): the sweeps' rows are decided by
        # `tools/emu/` — the scripts, the shared modules, `sweep_obj.tsv` —
        # as much as by the crate, and the emu cache keys on them, so a
        # lane that edits only an emulator module or a table row moves
        # those binaries' verdicts. It keeps the sim crate.
        for path in ('tools/emu/x.py', 'tools/emu/sweep_obj.tsv'):
            command, policy = self.release_command(touched=[path], lane=True, tests=WORD)
            self.assertNotIn('sim', left_packages(command), path)
            self.assertEqual(policy['lane']['sim_crate'], 'run', path)
            command, policy = self.release_command(touched=[path], lane=True, tests=WORD, isolated=True)
            self.assertNotIn('sim', left_packages(command), path)
        # Another tool is not an input: the cut stands.
        command, policy = self.release_command(touched=['tools/emu_receipts.py'], lane=True, tests=WORD)
        self.assertEqual(policy['lane']['sim_crate'], 'left to the booking gate')

    # Loop 3823 (the sixty-fifth pass): `map_lakes` and `terrain_groups` —
    # tests in `crates/sim` alone — passed 3819's brief (3818 lists the
    # workspace's tests), and its first lane gate exited 2 on them before
    # its guard step: the branch touched no sim path, so `sim_crate_left`
    # left the crate's binaries to the booking gate and the filters matched
    # no test that ran. Seven of the tranche's twenty briefs named a
    # sim-only filter for a lane that touched no sim path (3819, 3826, 3830,
    # 3831, 3832, 3840, 3844); three journals quote the exit 2.
    CRATES = {'sim': {'map_lakes::tests::the_lakes_agree': False, 'mapgen::the_mask_is_cut': False,
                      'map_heights::tests::slow_walk': False, 'sweep::only_ignored_here': True},
              'rondata': {'diff::mapgen::tests::the_mapgen_walk': False,
                          'diff::floors::tests::the_gate_has_a_bounded_test_width': False,
                          'map_heights_measure': True},
              'fixed': {}}

    def test_a_filter_whose_every_match_is_in_the_sim_crate_is_sim_only(self):
        only = gate.sim_only_filters(
            ['map_lakes', 'mapgen', 'the_gate_has_a_bounded_test_width', 'coverage::',
             'no_such_test_3823', 'map_heights', 'only_ignored_here'], self.CRATES)
        # `mapgen` matches both crates and stays; a filter that matches
        # nothing anywhere stays (its exit 2 is a typo's); one whose live
        # matches are sim's alone (an ignored data-crate test runs nothing)
        # is sim-only; one whose sim matches are all ignored stays.
        self.assertEqual(only, ['map_lakes', 'map_heights'])

    def test_the_lister_is_brief_s_and_knows_each_test_s_crate(self):
        crates = gate.crate_tests()
        self.assertEqual(set(crates), {'client', 'fixed', 'rondata', 'render', 'sim'})
        self.assertEqual(gate.sim_only_filters(['map_lakes', 'terrain_groups', 'mapgen', WORD[0]], crates),
                         ['map_lakes', 'terrain_groups'])

    def lane_with(self, touched, tests, log=GREEN_LOG):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs, log=log)
            out = io.StringIO()
            with contextlib.redirect_stdout(out), patch.object(gate, 'branch_paths', return_value=list(touched)), \
                    patch.object(gate, 'row_only_edits', return_value=set()), \
                    patch.object(gate, 'crate_tests', return_value=self.CRATES):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED,
                          lane=True, tests=tests, isolated=False)
            policy=json.loads((path/'report/gate-policy.json').read_text())
        return calls, policy, out.getvalue()

    def test_a_lane_that_left_the_sim_crate_drops_its_sim_only_filters_and_names_them(self):
        green = GREEN_LOG + 'test diff::mapgen::tests::the_mapgen_walk ... ok\n'
        calls, policy, out = self.lane_with(['crates/rondata/src/diff/mapgen.rs', 'docs/MAPGEN.md'],
                                            ['mapgen', 'map_lakes'] + WORD, log=green)
        self.assertEqual(gate.step_name(calls[-1]), 'release')  # the last step since Loop 4070
        self.assertEqual(policy['lane']['sim_crate'], 'left to the booking gate')
        self.assertEqual(policy['lane']['tests'], ['mapgen'] + WORD)
        self.assertEqual(policy['lane']['dropped'], ['map_lakes'])
        self.assertIn('Lane filter dropped: map_lakes — every match is in crates/sim, which this lane '
                      'left to the booking gate (Loop 3823)\n', out)
        self.assertNotIn('Lane filter dropped: mapgen', out)
        self.assertIn("the word's: mapgen, " + WORD[0], out)
        # A lane that keeps the sim crate keeps the filter, and runs it.
        calls, policy, out = self.lane_with(['crates/sim/src/mapgen/map_lakes.rs'], ['map_lakes'] + WORD,
                                            log=green + 'test map_lakes::tests::the_lakes_agree ... ok\n')
        self.assertEqual(policy['lane']['tests'], ['map_lakes'] + WORD)
        self.assertEqual(policy['lane']['dropped'], [])
        self.assertNotIn('Lane filter dropped', out)

    def test_a_filter_that_matches_nothing_anywhere_is_still_red_on_a_lane_that_left_the_sim_crate(self):
        with self.assertRaises(ValueError) as caught:
            self.lane_with(['docs/MAPGEN.md'], ['map_lakes', 'no_such_test_3823'] + WORD,
                           log=GREEN_LOG)
        self.assertIn('no_such_test_3823', str(caught.exception))
        self.assertNotIn('map_lakes', str(caught.exception))

    def test_a_leaf_of_the_data_crate_does_not_widen_a_gate(self):
        # The pass of 2026-11-12 (DECISIONS 127): all twelve green booking
        # gates of the tranche ran every timed test — 262 gate minutes,
        # 3.7 hours of admission summed — and eight were render bookings,
        # widened by `crates/client/…` and `crates/render/src/silhouette.rs`.
        # The timed tests are the data crate's (`TIMINGS`), and neither path
        # can move one: nothing depends on the client, and no file of
        # `rondata`, `sim` or `render` but `lib.rs`'s `pub mod` names the
        # painter. The two facts are asserted here, so the exemption fails
        # the day either stops being true. Dry run on the tranche's merges:
        # one of eight spared (4160); items 4171 and 4172 sit on these paths.
        self.assertEqual(gate.lane_widens(['crates/client/src/gpu.rs', 'crates/client/tests/clock.rs',
                                           'crates/render/src/silhouette.rs', 'docs/RENDERER.md']), [])
        self.assertEqual(gate.lane_widens(['crates/client/src/gpu.rs', 'crates/render/src/draw.rs']),
                         ['crates/render/src/draw.rs'])
        root = Path(gate.ROOT)
        for manifest in sorted((root / 'crates').glob('*/Cargo.toml')):
            if manifest.parent.name == 'client':
                continue
            deps = [l for l in manifest.read_text().splitlines()
                    if l.split('=')[0].strip() == 'client' or 'path = "../client"' in l]
            self.assertEqual(deps, [], f'{manifest} depends on the client: it is no leaf')
        named = []
        for crate in ('rondata', 'sim', 'render'):
            for f in sorted((root / 'crates' / crate).rglob('*.rs')):
                rel = f.relative_to(root).as_posix()
                if rel == 'crates/render/src/silhouette.rs':
                    continue
                for line in f.read_text().splitlines():
                    code = line.split('//')[0]
                    if 'silhouette' in code and code.strip() != 'pub mod silhouette;':
                        named.append(f'{rel}: {line.strip()}')
        self.assertEqual(named, [], 'the painter is read outside the client: its file is no leaf')

    def test_a_branch_that_can_move_the_diff_pins_widens_the_lane_gate(self):
        # Loop 2415 (the thirty-fifth pass; DECISIONS 71 amended): both kill
        # rules of the thirty-fifth tranche tripped by one route — 2384's
        # 144 `aggression` pins and 2400's floor 17379 → 14461 were red only
        # at the booking gate, because the lane gate leaves the timed
        # `diff::` tests to it. A branch that touches sim code outside
        # `sweep/` or a `rondata::diff` row list can move those pins, so its
        # lane gate skips nothing; and the whole-suite run before the gate
        # (Loop 2409) is then the gate itself.
        self.assertEqual(gate.lane_widens(['crates/sim/src/sweep/x.rs', 'docs/AI.md', 'tools/x.py',
                                           'crates/rondata/src/census.rs']), [])
        self.assertEqual(gate.lane_widens(['crates/sim/tests/sweep/x.rs', 'crates/sim/tests/sweep_a_f.rs']), [])
        # Loop 3087 (the fortieth pass): `blind::NEVER` is the residue of
        # functions the documents cite and no trace enters — a sweep that
        # cites one moves it, and no timed `diff::` pin reads it. Seven of
        # the fortieth tranche's eleven scoped booking gates ran every
        # timed test, three of them widened by `blind.rs` alone (441d4f8a,
        # 45b67af5, 88071064): six minutes a gate the chain waited on.
        self.assertEqual(gate.lane_widens(['crates/rondata/src/blind.rs']), [])
        self.assertEqual(gate.lane_widens(['crates/rondata/src/blind.rs', 'crates/sim/src/x.rs']),
                         ['crates/sim/src/x.rs'])
        self.assertEqual(gate.lane_widens(['crates/sim/src/diplomacy.rs', 'crates/rondata/src/diff/leader.rs',
                                           'crates/rondata/src/gamelog.rs', 'Cargo.lock']),
                         ['Cargo.lock', 'crates/rondata/src/diff/leader.rs', 'crates/rondata/src/gamelog.rs',
                          'crates/sim/src/diplomacy.rs'])
        command, policy = self.release_command(touched=['crates/sim/src/diplomacy.rs', 'docs/AI.md'],
                                               lane=True, tests=WORD)
        self.assertEqual(beyond_the_old(command), [])
        self.assertEqual(policy['lane']['skipped'], 0)
        self.assertEqual(policy['lane']['widened'], ['crates/sim/src/diplomacy.rs'])
        command, policy = self.release_command(touched=['crates/sim/src/sweep/x.rs'], lane=True, tests=WORD)
        self.assertIn('--skip', command)
        self.assertEqual(policy['lane']['widened'], [])

    def test_a_pair_stand_up_s_row_list_edits_do_not_widen_the_lane_gate(self):
        # Loop 3608 (the fifty-fifth pass): eight of the fifty-fifth tranche's
        # twenty landings stood an early-age pair up and touched no sim path,
        # and each lane gate ran the whole timed suite (release 16.0–17.7
        # minutes) for a `mod` line in `diff.rs`, a scored triple in
        # `battery.rs`, a ledger row in `ledger.rs` and the new module itself.
        # None of those can move another test's pin; the lane gate reads the
        # hunks and a row-only edit does not widen it. The booking gate's
        # `--scope` keeps the path rule.
        fork = 'f0f0f0f0'
        hunks = {
            'crates/rondata/src/diff.rs': '+mod german_ancient_pair;\n+#[cfg(test)]\n',
            'crates/rondata/src/diff/battery.rs': ("+    // The German Ancient pair's (item 3596): the Germans from an Ancient\n"
                                                   "+    // start, Difficulty 5, Great Sahara.\n+    (7, 12, 5),\n"),
            'crates/rondata/src/ledger.rs': ('+    (\n+        "diff/german_ancient_pair.rs",\n'
                                             '+        "the Ancient-start German pair\'s walks: it compares no field itself (item 3596)",\n'
                                             '+    ),\n'),
            'crates/rondata/src/gamelog.rs': '+    pub fn hits(&self) -> u32 { 0 }\n',
        }
        status = ('A\tcrates/rondata/src/diff/german_ancient_pair.rs\nM\tcrates/rondata/src/diff.rs\n'
                  'M\tcrates/rondata/src/diff/battery.rs\nM\tcrates/rondata/src/ledger.rs\n'
                  'M\tcrates/rondata/src/gamelog.rs\nA\tdocs/journal/2026-10-24-item-3596.md\n')
        def run(command, **kwargs):
            if command[:2] == ['git', 'merge-base']:
                return SimpleNamespace(stdout=fork + '\n')
            if command[:3] == ['git', 'diff', '--name-status']:
                return SimpleNamespace(stdout=status)
            if command[:3] == ['git', 'diff', '-U0']:
                path = command[-1]
                head = f'diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1,0 +2,3 @@\n'
                return SimpleNamespace(stdout=head + hunks.get(path, ''))
            raise AssertionError(command)
        self.assertEqual(gate.row_only_edits('worktree-replan-pdb', run=run),
                         {'crates/rondata/src/diff/german_ancient_pair.rs', 'crates/rondata/src/diff.rs',
                          'crates/rondata/src/diff/battery.rs', 'crates/rondata/src/ledger.rs'})
        # A removed line, a `pub use`, or a row of another shape is an edit, not a row.
        hunks['crates/rondata/src/diff.rs'] = '-mod old_pair;\n+mod german_ancient_pair;\n'
        hunks['crates/rondata/src/diff/battery.rs'] = '+    (7, 12, 5),\n+    pub const HELD: usize = 3;\n'
        self.assertEqual(gate.row_only_edits('worktree-replan-pdb', run=run),
                         {'crates/rondata/src/diff/german_ancient_pair.rs', 'crates/rondata/src/ledger.rs'})
        hunks['crates/rondata/src/diff.rs'] = '+pub use german_ancient_pair::walk;\n'
        self.assertNotIn('crates/rondata/src/diff.rs', gate.row_only_edits('worktree-replan-pdb', run=run))
        touched = ['crates/rondata/src/diff/german_ancient_pair.rs', 'crates/rondata/src/diff.rs',
                   'crates/rondata/src/diff/battery.rs', 'crates/rondata/src/ledger.rs',
                   'crates/rondata/src/census.rs', 'docs/AI.md']
        rows = touched[:4]
        self.assertEqual(gate.lane_widens(touched), sorted(rows))
        self.assertEqual(gate.lane_widens(touched, row_only=rows), [])
        self.assertEqual(gate.lane_widens(touched + ['crates/sim/src/fight.rs'], row_only=rows),
                         ['crates/sim/src/fight.rs'])
        command, policy = self.release_command(touched=touched, row_only=rows, lane=True, tests=WORD)
        self.assertIn('--skip', command)
        self.assertEqual(policy['lane']['widened'], [])
        self.assertEqual(policy['lane']['row_only'], sorted(rows))
        command, policy = self.release_command(touched=touched, row_only=rows, scope='abc1234')
        self.assertEqual(beyond_the_old(command), [gate.CLOCK_TEST])
        self.assertEqual(policy['scope']['widened'], sorted(rows))

    def test_the_window_line_s_pattern_is_the_one_the_list_is_written_in(self):
        # Item 5780a: the pattern asked for `|| super::<pair>::<window>(),`, which no
        # line had been since item 4072 wrote the list as `w!(<pair>::<window>),`; the
        # test beside it was fed the old shape from a string and stayed green while a
        # stand-up's one line widened its lane. So the lines are the file's.
        lines = windows_listed()
        self.assertGreater(len(lines), 400)
        self.assertEqual(len(set(lines)), len(lines))
        row = gate.ROW_LISTS[COVERAGE_RS]
        self.assertEqual([line for line in lines if not row.match(line)], [])
        text = (gate.ROOT / COVERAGE_RS).read_text().splitlines()
        matched = [line for line in text if row.match(line) and not line.lstrip().startswith('//')]
        self.assertEqual(matched, lines, 'the pattern is for the list, and matches nothing else of the file')

    def test_every_row_list_s_pattern_matches_its_file(self):
        for path, row in gate.ROW_LISTS.items():
            with self.subTest(path):
                text = (gate.ROOT / path).read_text().splitlines()
                self.assertGreater(sum(bool(line.strip() and row.match(line) and not line.lstrip().startswith('//'))
                                       for line in text), 50)

    def test_a_pair_stand_up_s_window_line_and_test_kit_rows_do_not_widen_the_lane_gate(self):
        # The fifty-sixth pass (Loop 3608's sequel): every stand-up of the
        # fifty-sixth tranche also added one window's line
        # to the coverage driver and two literal rows to the test kit
        # — its `WIDENINGS` tuple and its `AiWord` — so `row_only_edits`
        # left those two paths and zero of twenty lane gates skipped the
        # timed suite (release 16–24 minutes in every journal). Both are
        # row lists: the window line is read by the `coverage::` pins the
        # lane's `--tests` names, the test-kit rows by the fast floors
        # guards every lane gate runs. Eight of the tranche's twenty gates
        # would have kept the fast suite under this reading.
        fork = 'f0f0f0f0'
        hunks = {
            COVERAGE_RS: f'+{windows_listed()[-1]}\n',
            'crates/rondata/src/diff/testkit.rs': (
                "+    // **The French at a held Classical age** (item 3607): Great Sahara —\n"
                "+    // whole on its first try, 6106 of 6106, the closing state compared.\n"
                "+    (\n"
                '+        "FRENCH_CLASSICAL_PAIR_WORD",\n'
                "+        crate::diff::french_classical_pair::FRENCH_CLASSICAL_PAIR_WORD,\n"
                '+        Some("french_classical_pair_run1262_s_closing_frame_is_widened_whole"),\n'
                "+        3607,\n"
                "+        Some(crate::diff::french_classical_pair::WIDENING_FRENCH_CLASSICAL_CLOSING),\n"
                "+    ),\n"
                "+    AiWord {\n"
                '+        line: "Late ages",\n'
                '+        map: "GreatSaharaFrenchClassical",\n'
                '+        named: "Great Sahara (French, Classical)",\n'
                "+        word: crate::diff::french_classical_pair::FRENCH_CLASSICAL_PAIR_WORD,\n"
                "+        length: 6_106,\n"
                '+        endpoint: Some("french_classical_pair_run1262_s_closing_state"),\n'
                '+        window: Some("french_classical_closing_window"),\n'
                "+    },\n"
                '+    ("run1262_french_classical_pair_closing_state", 2),\n'),
        }
        status = ('A\tcrates/rondata/src/diff/french_classical_pair.rs\nM\tcrates/rondata/src/diff/coverage.rs\n'
                  'M\tcrates/rondata/src/diff/testkit.rs\n')
        def run(command, **kwargs):
            if command[:2] == ['git', 'merge-base']:
                return SimpleNamespace(stdout=fork + '\n')
            if command[:3] == ['git', 'diff', '--name-status']:
                return SimpleNamespace(stdout=status)
            if command[:3] == ['git', 'diff', '-U0']:
                path = command[-1]
                head = f'diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1,0 +2,3 @@\n'
                return SimpleNamespace(stdout=head + hunks.get(path, ''))
            raise AssertionError(command)
        rows = {'crates/rondata/src/diff/french_classical_pair.rs', 'crates/rondata/src/diff/coverage.rs',
                'crates/rondata/src/diff/testkit.rs'}
        self.assertEqual(gate.row_only_edits('worktree-replan-pdb', run=run), rows)
        self.assertEqual(gate.lane_widens(sorted(rows) + ['docs/AI.md'], row_only=sorted(rows)), [])
        # A window swapped, a helper, a `use`, or a field of another name is an edit.
        hunks[COVERAGE_RS] = f'-{windows_listed()[0]}\n+{windows_listed()[1]}\n'
        self.assertNotIn('crates/rondata/src/diff/coverage.rs', gate.row_only_edits('worktree-replan-pdb', run=run))
        for edit in ('+pub(crate) fn frame(&self) -> u32 { self.frame }\n', '+use super::french_classical_pair::walk;\n',
                     '+        length: LENGTH + 1,\n', '+        stride: 100,\n'):
            hunks['crates/rondata/src/diff/testkit.rs'] = edit
            self.assertNotIn('crates/rondata/src/diff/testkit.rs', gate.row_only_edits('worktree-replan-pdb', run=run), edit)

    def test_a_lane_gate_told_not_to_widen_leaves_the_timed_tests_to_the_booking_gate(self):
        # DECISIONS 83 (the forty-fourth steer, Ramon's word): every lane of
        # the forty-fourth tranche touched a sim path, so every lane gate ran
        # the whole timed suite at four threads — 6 to 26 minutes, median
        # 18.9 — and fifteen of the twenty moved no pin. The AI lane widens;
        # a sweep or chapter lane takes `--no-widen` from its brief and the
        # booking gate holds the pins.
        command, policy = self.release_command(touched=['crates/sim/src/diplomacy.rs'],
                                               lane=True, tests=WORD, no_widen=True)
        self.assertIn('--skip', command)
        self.assertNotIn('--booking', command)  # No verdict is kept at a lane's gate (item 5786).
        self.assertEqual(policy['lane']['widened'], ['crates/sim/src/diplomacy.rs'])
        self.assertTrue(policy['lane']['no_widen'])
        with self.assertRaises(ValueError):
            self.release_command(touched=[], scope='abc1234', no_widen=True)

    def test_a_session_s_booking_gate_runs_through_gate_run(self):
        # The pass of 2026-11-15. The driver of that day's tranche ran its 34
        # booking gates as `python3 tools/release_gate.py … --scope …` in
        # the integration tree, the command the queue's own maintenance line
        # still gave: no row check, no gate tree, and no disk step after a
        # green gate, so the free disk fell from 228 GB to 120 in the day.
        # `tools/gate_run.sh` exports GATE_RUN; a session (the harness sets
        # CLAUDE_CODE_SESSION_ID in its shells) that asks for a gate that is
        # not a lane's without it is refused. A person's shell is not.
        session = {'CLAUDE_CODE_SESSION_ID': 'abc'}
        with self.assertRaises(ValueError) as refused:
            gate.refuse_a_bare_booking_gate(lane=False, env=session)
        self.assertIn('tools/gate_run.sh', str(refused.exception))
        gate.refuse_a_bare_booking_gate(lane=False, env={**session, gate.GATE_RUN: '1'})
        gate.refuse_a_bare_booking_gate(lane=True, env=session)
        gate.refuse_a_bare_booking_gate(lane=False, env={})
        self.assertIn(f'export {gate.GATE_RUN}=1', (Path(gate.__file__).parent / 'gate_run.sh').read_text())

    def test_a_no_widen_lane_that_moves_the_sim_s_source_keeps_every_widening_family(self):
        # The pass of 2026-11-15. The guard above kept two families by name
        # (`_word_frame_is_widened_whole`, `_gap_is_walked_whole`: 405 tests).
        # Item 4253's lane moved the sim's source, ran those, and its booking
        # gate was red on 47 widenings of other families (gate-4253:
        # `run609_s_closing_frame_is_widened_whole`,
        # `run611_s_contact_window_is_widened_whole`). The timings file holds
        # 613 tests ending `_widened_whole` or `_walked_whole`, 1,363 s one at
        # a time, so the kept set is the suffix and not a list of families.
        timed = [name for _, name in gate._timed_rows(gate.TIMINGS.read_text())]
        families = ('_closing_frame_is_widened_whole', '_contact_window_is_widened_whole',
                    '_closing_window_is_widened_whole', '_goods_are_widened_whole',
                    '_word_frame_is_widened_whole', '_gap_is_walked_whole')
        names = [next(n for n in timed if n.endswith(f)) for f in families]
        command, _ = self.release_command(touched=['crates/sim/src/groups/group/actions.rs'],
                                          lane=True, tests=WORD, no_widen=True)
        skips = [command[i+1] for i, a in enumerate(command) if a == '--skip']
        for name in names:
            with self.subTest(name=name):
                self.assertNotIn(name, skips)
        command, _ = self.release_command(touched=['docs/GROUPS.md'], lane=True, tests=WORD, no_widen=True)
        skips = [command[i+1] for i, a in enumerate(command) if a == '--skip']
        for name in names:
            with self.subTest(name=name, touched='docs'):
                self.assertIn(name, skips)

    def test_a_no_widen_lane_that_moves_the_sim_s_source_keeps_the_widenings(self):
        # The pass of 2026-11-14, second. Item 4231's one call in
        # `crates/sim/src/groups/group/actions.rs` moved four widening pins
        # its `--no-widen` lane gate never ran: the booking gate was red on
        # them (gate-4231, 15.8 minutes) and green 14.7 minutes later. The
        # driver wrote the widening run into every later brief by hand, and
        # 4242's lane found its four there. The timings file prices the 405
        # widenings at 919 s one at a time, so a lane whose branch moves the
        # sim's own source keeps them under `--no-widen`; its tests, a
        # document and another crate's source do not.
        widening = 'diff::second::tests::run420_s_word_frame_is_widened_whole'
        gap = 'diff::second::tests::run421_s_gap_is_walked_whole'
        census = 'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned'
        def skipped(touched):
            command, policy = self.release_command(touched=touched, lane=True, tests=WORD, no_widen=True)
            return [command[i+1] for i, a in enumerate(command) if a == '--skip'], policy
        skips, policy = skipped(['crates/sim/src/groups/group/actions.rs', 'docs/GROUPS.md'])
        self.assertNotIn(widening, skips)
        self.assertNotIn(gap, skips)
        self.assertIn(census, skips)
        self.assertEqual(policy['lane']['sim_source'], ['crates/sim/src/groups/group/actions.rs'])
        self.assertEqual(policy['lane']['tests'], WORD)
        for touched in (['crates/sim/src/groups/group/tests.rs'], ['crates/sim/src/harness_tests.rs'],
                        ['crates/sim/tests/soak.rs'], ['crates/rondata/src/diff/checksum_frames.rs'],
                        ['docs/GROUPS.md']):
            with self.subTest(touched=touched):
                skips, policy = skipped(touched)
                self.assertIn(widening, skips)
                self.assertIn(gap, skips)
                self.assertEqual(policy['lane']['sim_source'], [])
                self.assertEqual(policy['lane']['tests'], WORD)
        self.assertEqual(gate.sim_source_moved(None), [])

    def test_a_lane_that_moves_the_sim_s_source_keeps_the_harness_lobby_s_start(self):
        # DECISIONS 198 §2. Item 5371's setup rule flagged six water regions
        # the original leaves 0; its row's lane was green, and the booking
        # gate went red 28 minutes on, on a test that runs 0.85 s. The start
        # is state 0 of every game and the sim builds it, so a lane whose
        # branch moves the sim's source keeps the harness lobby's two.
        start = ('diff::start_walk::the_harness_lobby_s_start_is_the_installed_one_wide',
                 'diff::start_walk::the_harness_lobby_s_map_tallies_are_the_installed_start_s')
        walk = 'diff::start_walk::the_lobby_walked_from_the_built_start'
        def skipped(touched):
            command, policy = self.release_command(touched=touched, lane=True, tests=WORD, no_widen=True)
            return [command[i+1] for i, a in enumerate(command) if a == '--skip']
        skips = skipped(['crates/sim/src/ai/ai_census.rs'])
        for name in start:
            self.assertNotIn(name, skips)
        self.assertIn(walk, skips)
        skips = skipped(['crates/client/src/input.rs', 'crates/sim/src/ai/ai_census/tests.rs'])
        for name in start:
            self.assertIn(name, skips)

    def test_a_gate_removes_the_report_directories_past_their_keep(self):
        # Loop 4156, and lore's canon audit of 2026-11-13: every gate made
        # an `attrition-gate-*` directory under the temp dir and nothing
        # removed one; 2,318 were swept by hand on 2026-11-11 (about 20 GiB)
        # and 295 stood again three days later. They are also the only
        # record of a lane's gate, which a pass reads for its tranche, so a
        # gate keeps `REPORT_KEEP_DAYS` of them and removes the rest.
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            now = 1_000_000_000.0
            for name, age_days in (('attrition-gate-old', 9), ('attrition-gate-edge', 0.9),
                                   ('attrition-gate-new', 0.1), ('other-old', 9)):
                (tmp/name/'isolated').mkdir(parents=True)
                (tmp/name/'isolated/x.log').write_text('x')
                os.utime(tmp/name, (now - age_days * 86400,) * 2)
            (tmp/'attrition-gate-file').write_text('not a directory')
            os.utime(tmp/'attrition-gate-file', (now - 9 * 86400,) * 2)
            self.assertEqual(gate.sweep_reports(tmp, now=now), 1)
            self.assertEqual(sorted(p.name for p in tmp.iterdir()),
                             ['attrition-gate-edge', 'attrition-gate-file', 'attrition-gate-new', 'other-old'])
            self.assertEqual(gate.sweep_reports(tmp, now=now), 0)

    def test_the_sweep_takes_the_diff_viewer_s_old_exports_and_keeps_two_days(self):
        # The pass of 2026-11-23, second (DECISIONS 155 §6): 440 report
        # directories stood at four days, 21.3 GiB, and beside them 851
        # exports of the diff viewer's own acceptance test, 11 MB a release
        # run, 8.9 GiB, which nothing removed. Two days, and the exports go
        # by the same age.
        # One day since the pass of 2026-12-01 (DECISIONS 168 §6).
        self.assertEqual(gate.REPORT_KEEP_DAYS, 1)
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            now = 1_000_000_000.0
            exports = tmp/gate.FAILURES_DIR
            exports.mkdir()
            for name, age_days in (('old.html', 3), ('new.html', 0.5), ('old.txt', 3)):
                (exports/name).write_text('x')
                os.utime(exports/name, (now - age_days * 86400,) * 2)
            (exports/'kept-dir').mkdir()
            os.utime(exports/'kept-dir', (now - 9 * 86400,) * 2)
            self.assertEqual(gate.sweep_reports(tmp, now=now), 1)
            self.assertEqual(sorted(p.name for p in exports.iterdir()), ['kept-dir', 'new.html', 'old.txt'])

    def test_a_scoped_booking_gate_runs_the_timed_tests_only_when_a_merge_can_move_a_pin(self):
        # The thirty-fifth steer, Ramon's word: the booking gate after every
        # merge was 22 whole suites a tranche; scoped to the merges since the
        # last whole gate it runs the timed tests when one of them can move a
        # pin, and every third landing takes the whole gate. It forgives
        # nothing and needs no journal.
        command, policy = self.release_command(touched=['docs/AI.md', 'crates/sim/src/sweep/x.rs'],
                                               scope='abc1234')
        self.assertIn('--skip', command)
        self.assertIn('--exact', command)
        self.assertEqual(policy['scope']['widened'], [])
        self.assertGreater(policy['scope']['skipped'], 400)
        self.assertNotIn('lane', policy)
        command, policy = self.release_command(touched=['crates/rondata/src/gamelog.rs'], scope='abc1234')
        self.assertEqual(beyond_the_old(command), [gate.CLOCK_TEST])
        self.assertEqual(policy['scope']['widened'], ['crates/rondata/src/gamelog.rs'])
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            with self.assertRaises(ValueError):
                gate.gate(path, lane=True, tests=WORD, scope='abc1234', run=lambda *a, **k: self.fail('ran'))

    def test_the_booking_gate_skips_nothing_but_the_clock(self):
        # The clock runs alone after the release step (the pass of 2026-11-15).
        command, policy = self.release_command()
        self.assertEqual(command[-5:], ['--', '--test-threads=4', '--exact', '--skip', gate.CLOCK_TEST])
        self.assertNotIn('lane', policy)
        self.assertEqual(policy['booking']['quiet_clock'], gate.CLOCK_TEST)

    def test_the_skips_are_the_over_budget_rows_the_word_does_not_name(self):
        self.assertEqual(gate.lane_skips(self.TIMINGS, ['run589_s_word']), [
            'diff::coverage::every_key_the_dump_prints_is_read_or_pinned',
            'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned',
            'diff::harness::tests::run218_s_word_frame_is_widened_whole'])
        # A word that reads a new key runs the coverage pins itself.
        self.assertEqual(gate.lane_skips(self.TIMINGS, ['coverage::', 'run218']),
                         ['diff::second::tests::run589_s_word_frame_is_widened_whole'])

    def test_a_lane_gate_names_its_word_and_the_booking_gate_takes_none(self):
        for kw in ({'lane': True}, {'lane': True, 'tests': []}, {'lane': True, 'tests': ['']},
                   {'tests': WORD}):
            with self.subTest(**kw), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                with self.assertRaises(ValueError):
                    gate.gate(path, report_dir=path/'report', run=lambda *a, **k: self.fail('ran'), **kw)

    def test_a_word_filter_that_matched_no_test_is_red(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls=[]
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs)
            with patch('builtins.print'), self.assertRaises(ValueError) as caught:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, git=UNMOVED,
                          tests=WORD + ['run683_s_wrod'])
            self.assertIn('run683_s_wrod', str(caught.exception))
            self.assertNotIn('the_gate_has', str(caught.exception))
            self.assertEqual(gate.step_name(calls[-1]), 'release')

    def test_a_lane_gate_refused_for_a_moved_base_says_so_before_the_offline_step(self):
        # Item 3366: 3360's lane gate printed its `Base moved:` refusal as
        # the log's last line, under seven offline cases that failed for
        # reading the same moved tree; it read as a broken tool. A lane gate
        # reads the base before its first step, and when both sides touched
        # a path it says so first and runs nothing.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=MOVED)
            lines=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertEqual(calls, [])
            moved=[line for line in lines if line.startswith('Base moved:')]
            self.assertEqual(len(moved), 1)
            self.assertIn('battery.rs', moved[0])
            self.assertIn('ccc update', moved[0])
            # Nothing but the pid line comes before it.
            self.assertEqual([l for l in lines[:lines.index(moved[0])] if not l.startswith('Gate pid:')], [])
            self.assertIn('battery.rs', str(refused.exception))
            self.assertIn('before the offline step', str(refused.exception))
        # A base that moved with no path both sides touched still gates.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=['c2729a5 Book 3337'], theirs=['docs/QUEUE.md'],
                                          ours=['crates/sim/src/city.rs']))
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual(len(calls), 8)
            self.assertIn('no path both sides touched', said)

    def test_a_moved_base_whose_only_overlap_is_the_commander_s_paperwork_gates_and_lands(self):
        # Loop 3401 (the forty-seventh pass): 3393's second to fourth lane
        # gates ended on `Base moved:`, each forced a `ccc update` and
        # another full lane gate (~55 minutes), and every update merged
        # clean: the third's and fourth's overlap was docs/PARKED.md alone,
        # whose tail the commander's bookings append to while the lane
        # renames its own reserved slot. The commander's paperwork does not
        # refuse; any other path still does. Made to fail first.
        commits = ['c2729a5 Book 3337', '4a8c010 Book 3338']
        line = gate.base_line('worktree-replan-pdb', commits, ['docs/PARKED.md'])
        self.assertIn("commander's paperwork (docs/PARKED.md)", line)
        self.assertIn('land on this verdict', line)
        self.assertNotIn('gate again', line)
        # (a) Before the offline step: PARKED.md alone, the gate runs all six.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits,
                                          theirs=['docs/PARKED.md', 'docs/QUEUE.md'],
                                          ours=['docs/PARKED.md', 'crates/sim/src/city.rs']))
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual(len(calls), 8)
            self.assertIn("commander's paperwork (docs/PARKED.md)", said)
            self.assertIn('land on this verdict', said)
        # The re-read after the steps follows the same rule.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, \
                 patch.object(gate, 'base_moved', side_effect=[([], []), (commits, ['docs/PARKED.md'])]):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertIn('Gate steps: 7 of 7 ran', said)
            self.assertIn('land on this verdict', said)
        # (b) PARKED.md beside a real path still refuses, for the real path.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits,
                                          theirs=['docs/PARKED.md', 'crates/rondata/src/diff/battery.rs'],
                                          ours=['docs/PARKED.md', 'crates/rondata/src/diff/battery.rs']))
            lines=[str(c.args[0]) for c in printed.call_args_list if c.args]
            self.assertEqual(calls, [])
            moved=[line for line in lines if line.startswith('Base moved:')]
            self.assertEqual(len(moved), 1)
            self.assertIn('1 path(s) both sides touched (crates/rondata/src/diff/battery.rs)', moved[0])
            self.assertIn('gate again', moved[0])
            self.assertIn('battery.rs', str(refused.exception))
            self.assertNotIn('PARKED', str(refused.exception))
            self.assertIn('before the offline step', str(refused.exception))

    def test_a_moved_base_whose_overlap_is_row_lists_on_the_base_s_side_gates_and_lands(self):
        # Loop 3694 (the fifty-ninth pass's finding, built by the sixtieth):
        # the residue lanes of the fifty-ninth ran their lane gate three to
        # five times each on `Base moved:`, because every landing touches
        # the rubric pin, `docs/AI.md`, the test-kit rows and the coverage
        # driver's window line, and the sixtieth's two lanes still took a
        # `--keep-conflicts` update and a second gate on the same paths
        # (3704 three gates, 3706 four). A path whose hunks on the base's
        # side are rows a merge keeps both of — a row list's added rows,
        # a document, the census pin and its comment — is no reason to gate
        # again: the lane updates, keeps both sides, re-pins, runs the
        # guards and lands on this verdict; the booking gate is the check on
        # every merge. A removed row, or any other path, still refuses.
        commits = ['c2729a5 Book 3702 and 3709', '4a8c010 Merge worktree-att-3702 (2 commits)']
        rows = {'crates/rondata/src/diff/coverage.rs':
                    f'@@ -40,0 +41 @@\n+{windows_listed()[-1]}\n',
                'crates/rondata/src/diff/testkit.rs':
                    '@@ -7519,0 +7520,2 @@\n+    ("mongol_medieval_pair_first_parting", 131),\n'
                    '+    ("run1378_s_closing_state", 131),\n',
                'crates/rondata/src/census.rs':
                    '@@ -544,2 +544,3 @@\n-/// Item 3701: 226 -> 227.\n-pub const RUBRIC_UNIT_TYPES_SEEN: usize = 227;\n'
                    '+/// Item 3701: 226 -> 227.\n+/// Item 3702: 227 -> 228, the Steppe Nomad.\n'
                    '+pub const RUBRIC_UNIT_TYPES_SEEN: usize = 228;\n',
                'docs/AI.md': '@@ -34467 +34467,40 @@\n-## 362. Reserved\n+## 362. The Mongols at Medieval\n+\n+Prose.\n'}
        overlap = sorted(rows)
        line = gate.base_line('worktree-replan-pdb', commits, overlap, row_lists=overlap)
        self.assertIn("row lists on the base's side", line)
        self.assertIn('--keep-conflicts', line)
        self.assertIn('land on this verdict', line)
        self.assertNotIn('gate again', line)
        # (a) Before the offline step: the four alone, the gate runs all six
        # and the receipt names the classes.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=overlap + ['docs/QUEUE.md'],
                                          ours=overlap + ['crates/sim/src/data/launch.rs'], theirs_diff=rows))
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual(len(calls), 8)
            self.assertIn("row lists on the base's side", said)
            self.assertIn('land on this verdict', said)
            policy = json.loads((path/'report'/'gate-policy.json').read_text())
            self.assertEqual(policy['lane']['base_overlap'],
                             {'blocking': [], 'row_lists': overlap, 'paperwork': []})
        # (b) A removed row on the base's side is an edit: refused, for that path.
        removed = dict(rows)
        removed['crates/rondata/src/diff/coverage.rs'] = f'@@ -41 +40,0 @@\n-{windows_listed()[-1]}\n'
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=overlap, ours=overlap, theirs_diff=removed))
            self.assertEqual(calls, [])
            self.assertIn('coverage.rs', str(refused.exception))
            self.assertNotIn('testkit.rs', str(refused.exception))
            moved=[str(c.args[0]) for c in printed.call_args_list if c.args and str(c.args[0]).startswith('Base moved:')]
            self.assertEqual(len(moved), 1)
            self.assertIn('gate again', moved[0])
        # (c) A sim path beside them still refuses, for the sim path alone.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed, self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=overlap + ['crates/sim/src/data/launch.rs'],
                                          ours=overlap + ['crates/sim/src/data/launch.rs'], theirs_diff=rows))
            self.assertEqual(calls, [])
            self.assertIn('launch.rs', str(refused.exception))
            self.assertNotIn('coverage.rs', str(refused.exception))

    def test_a_moved_base_whose_overlap_is_the_held_out_pins_merged_clean_gates_and_lands(self):
        # Item 4598 (DECISIONS 154 §5): eight of eleven sim lanes were
        # refused twelve times on a moved base whose shared path was
        # `held_out.rs`, each because another landing had re-pinned a row.
        # Its tests now hold a row's whole lines and first parting alone,
        # so a clean merge of it lands on the verdict as a row list does;
        # a conflict in it, or any other path beside it, still refuses.
        held = 'crates/rondata/src/diff/held_out.rs'
        commits = ['c2729a5 Book 4594 and 4595', '4a8c010 Merge worktree-att-4595 (11 commits)']
        # (a) Merged clean: the gate runs all its steps and lands.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=[held, 'docs/QUEUE.md'],
                                          ours=[held, 'crates/sim/src/data/launch.rs'], conflicts=[]))
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertEqual(len(calls), 8)
            self.assertIn('land on this verdict', said)
            self.assertNotIn('gate again', said)
            policy = json.loads((path/'report'/'gate-policy.json').read_text())
            self.assertEqual(policy['lane']['base_overlap'],
                             {'blocking': [], 'row_lists': [held], 'paperwork': []})
        # (b) A conflict in it refuses, before the offline step.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print'), self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=[held], ours=[held], conflicts=[held]))
            self.assertEqual(calls, [])
            self.assertIn('held_out.rs', str(refused.exception))
            self.assertIn('before the offline step', str(refused.exception))
        # (c) A sim path beside it still refuses, for the sim path alone.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            with patch('builtins.print'), self.assertRaises(ValueError) as refused:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=git_fixture(commits=commits, theirs=[held, 'crates/sim/src/data/launch.rs'],
                                          ours=[held, 'crates/sim/src/data/launch.rs'], conflicts=[]))
            self.assertEqual(calls, [])
            self.assertIn('launch.rs', str(refused.exception))
            self.assertNotIn('held_out.rs', str(refused.exception))

    def test_a_battery_s_own_pin_module_merged_clean_lands_as_the_first_table_s_does(self):
        # The pass of 2026-12-08 (DECISIONS 180 §2): the rule above named
        # `held_out.rs` alone, the batteries from the sixteenth on pin their
        # rows in `held_<ordinal>.rs`, and ten of twenty-one landings of one
        # tranche name a gate refused or voided on `held_eighteenth.rs`.
        commits = ['ed8184dda Book 5131', 'c9d2b6589 Merge worktree-att-5131 (11 commits)']
        for name in ('held_sixteenth', 'held_eighteenth', 'held_nineteenth', 'held_twenty_first',
                     'held_twenty_second', 'held_twenty_third'):
            held = f'crates/rondata/src/diff/{name}.rs'
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                calls, run = self.lane_run(RELEASE_LOG)
                with patch('builtins.print') as printed:
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                              git=git_fixture(commits=commits, theirs=[held, 'docs/QUEUE.md'],
                                              ours=[held, 'crates/sim/src/data/launch.rs'], conflicts=[]))
                said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
                self.assertEqual(len(calls), 8, name)
                self.assertIn('land on this verdict', said)
                policy = json.loads((path/'report'/'gate-policy.json').read_text())
                self.assertEqual(policy['lane']['base_overlap'],
                                 {'blocking': [], 'row_lists': [held], 'paperwork': []})
            # A conflict in it still refuses, before the offline step.
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                calls, run = self.lane_run(RELEASE_LOG)
                with patch('builtins.print'), self.assertRaises(ValueError) as refused:
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                              git=git_fixture(commits=commits, theirs=[held], ours=[held], conflicts=[held]))
                self.assertEqual(calls, [])
                self.assertIn(f'{name}.rs', str(refused.exception))
        # The probe, the seam walk and the game-end count beside them are not
        # row pins: a clean merge of one still refuses.
        for other in ('held_probe', 'held_seams', 'game_end'):
            path_ = f'crates/rondata/src/diff/{other}.rs'
            with tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                calls, run = self.lane_run(RELEASE_LOG)
                with patch('builtins.print'), self.assertRaises(ValueError) as refused:
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                              git=git_fixture(commits=commits, theirs=[path_], ours=[path_], conflicts=[]))
                self.assertEqual(calls, [])
                self.assertIn(f'{other}.rs', str(refused.exception))

    BLIND = 'crates/rondata/src/blind.rs'
    BLIND_RS = ('pub const TRACES: &[&str] = &[\n    "rontrace-run29.log",\n];\n'
                '/// **372 → 373** with item 5493.\n#[rustfmt::skip]\npub const NEVER: &[u32] = &[\n'
                '    0x0045_2730, 0x007a_a560, 0x007c_d1d0,\n    0x0084_2050,\n];\n\n'
                'pub const RESIDUE: &[(u32, &str)] = &[\n    (0x0045_2730, "crossplay"),\n];\n')

    def blind_gate(self, theirs_text, beside=()):
        """A lane gate whose base moved under the blind list: the calls the
        gate made, what it printed, and its refusal or None."""
        base = 'worktree-replan-pdb'
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, run = self.lane_run(RELEASE_LOG)
            refused = None
            with patch('builtins.print') as printed:
                try:
                    gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                              git=git_fixture(commits=['e83982b23 Book 5495', '66a270109 Merge worktree-att-5495'],
                                              theirs=[self.BLIND, *beside], ours=[self.BLIND, *beside],
                                              shows={f'f0rk:{self.BLIND}': self.BLIND_RS,
                                                     f'{base}:{self.BLIND}': theirs_text}))
                except ValueError as e:
                    refused = str(e)
            return calls, '\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args), refused

    def test_a_moved_base_that_only_added_to_the_blind_list_gates_and_lands(self):
        # Item 5509's lane gated three times: 5495 and 5520 each added a row
        # to `blind::NEVER` while it was out. The rows are packed many to a
        # line, so an added one is a removed line and an added line, and no
        # `ROW_LISTS` regex can read it: the two lists are compared instead.
        added = (self.BLIND_RS.replace('0x007a_a560, ', '0x007a_a560, 0x007c_b6e0, ')
                 .replace('#[rustfmt', '/// **373 → 374** with item 5520.\n#[rustfmt'))
        calls, said, refused = self.blind_gate(added)
        self.assertIsNone(refused)
        self.assertEqual(len(calls), 7)
        self.assertIn('land on this verdict', said)
        self.assertIn('blind::NEVER', said)

    def test_a_blind_list_edit_that_is_no_added_row_still_refuses(self):
        for name, text in {
                'a row removed': self.BLIND_RS.replace('0x007a_a560, ', ''),
                'a row swapped': self.BLIND_RS.replace('0x007a_a560', '0x007a_a570'),
                'a trace joined': self.BLIND_RS.replace('log",\n]', 'log",\n    "rontrace-run2848.log",\n]'),
                'a residue row': self.BLIND_RS.replace('"crossplay"', '"multiplayer"'),
                'a list it cannot read': self.BLIND_RS.replace('0x0084_2050', 'OTHER'),
                'no list': 'pub const TRACES: &[&str] = &[];\n'}.items():
            calls, said, refused = self.blind_gate(text)
            self.assertEqual(calls, [], name)
            self.assertIn('blind.rs', refused or '', name)
        # A sim path beside an added row refuses for the sim path alone.
        added = self.BLIND_RS.replace('0x007a_a560, ', '0x007a_a560, 0x007c_b6e0, ')
        calls, said, refused = self.blind_gate(added, beside=['crates/sim/src/data/launch.rs'])
        self.assertEqual(calls, [])
        self.assertIn('launch.rs', refused)
        self.assertNotIn('blind.rs', refused)

    def test_the_reflex_a_lane_runs_after_the_update_measures_the_merged_blind_list(self):
        # What makes the landing sound: `guard.sh`, which the `Base moved:`
        # line asks for after the update, runs the list's own measurement on
        # the merged tree. Without it the class above has no proof.
        guard = (gate.ROOT / 'tools/guard.sh').read_text()
        code = [l for l in guard.split('\n') if not l.lstrip().startswith('#')]
        self.assertTrue(any('blind::tests::the_blind_list_is_the_pinned_residue' in l and 'RON_DIFF_DEBUG=1' in l
                            for l in code))

    # Item 3373: `writers::a_field_the_sim_writes_is_read_by_something` timed
    # at 1.08 s, over the lane budget, so `--lane --no-widen` left it to the
    # booking gate, and 3362's booking gate went red on it after a green
    # lane gate. A paperwork guard runs in every lane gate whatever its time.
    PAPERWORK_TIMINGS = ('1.08\twriters::a_field_the_sim_writes_is_read_by_something\n'
                         '1.20\tledger::tests::the_widening_ledger_counts_what_nothing_compares\n'
                         '3.00\tdiff::floors::tests::the_handoff_s_scoreboard_is_the_floors\n'
                         '0.12\twriters::compared_fields_have_writers\n'
                         '2.00\tdiff::harness::tests::run97_s_build_queues_are_the_original_s\n')

    def test_the_paperwork_guards_run_in_every_lane_gate_whatever_their_timing(self):
        skips=gate.lane_skips(self.PAPERWORK_TIMINGS, ['run589'])
        self.assertEqual(skips, ['diff::harness::tests::run97_s_build_queues_are_the_original_s'])
        self.assertEqual(gate.lane_paperwork(self.PAPERWORK_TIMINGS), [
            'diff::floors::tests::the_handoff_s_scoreboard_is_the_floors',
            'ledger::tests::the_widening_ledger_counts_what_nothing_compares',
            'writers::a_field_the_sim_writes_is_read_by_something'])
        for pattern in ('writers::', 'docs_guard', 'ledger::', 'the_handoff_s_'):
            self.assertIn(pattern, gate.PAPERWORK_GUARDS)
        # The suite's own file: the writers guard is over budget there and
        # is kept.
        text=gate.TIMINGS.read_text()
        self.assertNotIn('writers::a_field_the_sim_writes_is_read_by_something', gate.lane_skips(text, []))
        # The lane gate's line counts what the budget kept for the paperwork.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            (path/'timings.txt').write_text(self.PAPERWORK_TIMINGS)
            with patch('builtins.print') as printed, patch.object(gate, 'TIMINGS', path/'timings.txt'), \
                 patch.object(gate, 'ROOT', path):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED,
                          isolated=False)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            policy=json.loads((path/'report/gate-policy.json').read_text())
        suite=next(l for l in said.splitlines() if l.startswith('Lane suite:'))
        # Under the lane's own zero budget (DECISIONS 132) the 0.12 s writer
        # guard is over it too, and kept with the three.
        self.assertIn('4 over budget kept as paperwork', suite)
        self.assertEqual(policy['lane']['paperwork_kept'], 4)

    # The pass of 2026-11-13 (second), DECISIONS 132: an unwidened lane
    # gate's release step was 11.0–12.6 minutes, its filters 645–740
    # test-seconds and its paperwork 11–18; the rest was ~920 rows the
    # timings file has under a second, 1.6–2.0 s each on a loaded host, which
    # the booking gate runs again on the merged tree. A lane's own budget is
    # zero; the scoped booking gate keeps its second. Red first: the old
    # `lane_skips` took no budget and skipped no row under a second.
    BUDGET_TIMINGS = ('3.00\tdiff::harness::tests::a_slow_walk_no_filter_names\n'
                      '0.40\tdiff::golden::a_fast_walk_no_filter_names\n'
                      '0.00\tdiff::audit::a_row_timed_at_nothing\n'
                      '0.40\tdiff::second::tests::run589_s_word_frame_is_widened_whole\n'
                      '0.12\twriters::compared_fields_have_writers\n'
                      '0.01\tdiff::floors::tests::a_golden_widening_holds_its_word\n'
                      '0.72\tcensus::tests::the_census_s_simulation_share_is_pinned\n')

    def test_a_lane_s_own_budget_leaves_every_timed_row_and_the_scope_keeps_its_second(self):
        lane = gate.lane_skips(self.BUDGET_TIMINGS, ['run589'], gate.LANE_OWN_BUDGET_SECONDS, gate.LANE_KEPT)
        self.assertEqual(gate.LANE_OWN_BUDGET_SECONDS, 0.0)
        self.assertEqual(gate.LANE_BUDGET_SECONDS, 1.0)
        self.assertEqual(lane, ['diff::audit::a_row_timed_at_nothing',
                                'diff::golden::a_fast_walk_no_filter_names',
                                'diff::harness::tests::a_slow_walk_no_filter_names'])
        # The scope's budget: only the row over a second.
        self.assertEqual(gate.lane_skips(self.BUDGET_TIMINGS, [], gate.LANE_BUDGET_SECONDS),
                         ['diff::harness::tests::a_slow_walk_no_filter_names'])
        # End to end on the suite's own file: the lane gate leaves the rows
        # under a second too, the scoped booking gate does not, and each
        # receipt says the budget it used.
        text = gate.TIMINGS.read_text()
        fast = sorted(name for seconds, name in gate._timed_rows(text)
                      if seconds <= 1.0 and not gate.is_kept(name, gate.LANE_KEPT))
        self.assertGreater(len(fast), 300)
        command, policy = self.release_command(touched=['docs/AI.md'], lane=True, tests=WORD)
        skipped = [command[i + 1] for i, a in enumerate(command) if a == '--skip']
        self.assertIn(fast[0], skipped)
        self.assertEqual(policy['lane']['budget_seconds'], 0.0)
        scoped, scope_policy = self.release_command(touched=['docs/AI.md'], scope='abc1234')
        self.assertNotIn(fast[0], [scoped[i + 1] for i, a in enumerate(scoped) if a == '--skip'])
        self.assertEqual(scope_policy['scope']['budget_seconds'], 1.0)
        self.assertGreater(policy['lane']['skipped'], scope_policy['scope']['skipped'] + 300)

    # The pass of 2026-11-17 (second), DECISIONS 140 §3: gate-1117p went red
    # on `every_packet_is_wired_to_its_game_or_named` after a green lane
    # gate, 4343's two packets filed and unwired. The pin reads the tree's
    # own ledger (`rondata::corpus`), is timed at 1.12 s, and its red is the
    # worker's: a lane that files a packet wires it or names it. Red first:
    # the lane's zero budget skipped it.
    PACKETS_PIN = 'diff::checksum_lines::packets::every_packet_is_wired_to_its_game_or_named'

    def test_a_lane_gate_keeps_the_packets_wiring_pin(self):
        timings = f'1.12\t{self.PACKETS_PIN}\n'
        self.assertEqual(gate.lane_skips(timings, [], gate.LANE_OWN_BUDGET_SECONDS, gate.LANE_KEPT), [])
        self.assertIn(self.PACKETS_PIN, gate.MERGE_PINS)
        self.assertFalse(any(line in self.PACKETS_PIN for line in gate.COMMANDERS_LINES))
        row = [n for _, n in gate._timed_rows(gate.TIMINGS.read_text()) if n == self.PACKETS_PIN]
        self.assertEqual(row, [self.PACKETS_PIN], 'the pin is a test the suite still has')

    # The pass of 2026-12-07, DECISIONS 178 §2: gate-book-1206p and -1206q
    # went red on pins that count the shared corpus after item 5099's green
    # lane gates; the lane's zero budget left each to the booking gate. Red
    # first: with `CORPUS_PINS` off `LANE_KEPT` both timed rows are skipped.
    def test_a_lane_gate_keeps_the_pins_that_count_the_corpus(self):
        transfer = 'diff::transfer::the_held_leaves_transfer_on_the_original_s_printed_inputs'
        lobbies = 'lobby::tests::the_page_sets_every_lobby_on_disk'
        timings = f'1.62\t{transfer}\n0.66\t{lobbies}\n91.51\tlobby::tests::the_page_starts_every_lobby_on_disk\n'
        self.assertEqual(gate.lane_skips(timings, [], gate.LANE_OWN_BUDGET_SECONDS, gate.LANE_KEPT),
                         ['lobby::tests::the_page_starts_every_lobby_on_disk'])
        without = tuple(k for k in gate.LANE_KEPT if k not in gate.CORPUS_PINS)
        self.assertEqual(len(gate.lane_skips(timings, [], gate.LANE_OWN_BUDGET_SECONDS, without)), 3)
        self.assertTrue(any(pin in transfer for pin in gate.MERGE_PINS))
        for name in (transfer, lobbies):
            self.assertFalse(any(line in name for line in gate.COMMANDERS_LINES), 'the worker\'s red')
            row = [n for _, n in gate._timed_rows(gate.TIMINGS.read_text()) if n == name]
            self.assertEqual(row, [name], 'the pin is a test the suite still has')

    # The pass of 2026-12-07, DECISIONS 178 §8: gate-pass-1207 went red on the
    # lister for one open the pass's own test added. Both sides.
    def test_a_lane_gate_keeps_the_lister_of_raw_opens(self):
        name = 'capture::readers::every_reader_of_a_path_opens_a_dump_through_the_door_or_names_its_reason'
        timings = f'0.07\t{name}\n'
        self.assertEqual(gate.lane_skips(timings, [], gate.LANE_OWN_BUDGET_SECONDS, gate.LANE_KEPT), [])
        without = tuple(k for k in gate.LANE_KEPT if k not in gate.READERS_PIN)
        self.assertEqual(gate.lane_skips(timings, [], gate.LANE_OWN_BUDGET_SECONDS, without), [name])
        row = [n for _, n in gate._timed_rows(gate.TIMINGS.read_text()) if n == name]
        self.assertEqual(row, [name], 'the pin is a test the suite still has')

    def test_a_lane_s_own_budget_keeps_the_paperwork_its_filters_and_the_pins_its_rows_answer_to(self):
        kept = [n for _, n in gate._timed_rows(self.BUDGET_TIMINGS)
                if n not in gate.lane_skips(self.BUDGET_TIMINGS, ['run589'], gate.LANE_OWN_BUDGET_SECONDS,
                                            gate.LANE_KEPT)]
        self.assertEqual(sorted(kept), ['census::tests::the_census_s_simulation_share_is_pinned',
                                        'diff::floors::tests::a_golden_widening_holds_its_word',
                                        'diff::second::tests::run589_s_word_frame_is_widened_whole',
                                        'writers::compared_fields_have_writers'])
        # The `Lane suite:` line counts what the lane's budget kept for the
        # paperwork and the pins, and the filter's row is no paperwork.
        self.assertEqual(gate.lane_paperwork(self.BUDGET_TIMINGS, gate.LANE_OWN_BUDGET_SECONDS, gate.LANE_KEPT),
                         ['census::tests::the_census_s_simulation_share_is_pinned',
                          'diff::floors::tests::a_golden_widening_holds_its_word',
                          'writers::compared_fields_have_writers'])
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            (path/'timings.txt').write_text(self.BUDGET_TIMINGS)
            with patch('builtins.print') as printed, patch.object(gate, 'TIMINGS', path/'timings.txt'), \
                 patch.object(gate, 'ROOT', path):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD,
                          git=UNMOVED, isolated=False)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            policy=json.loads((path/'report/gate-policy.json').read_text())
        suite=next(l for l in said.splitlines() if l.startswith('Lane suite:'))
        # The fixture's release log ran no `run589` test, so the gate names
        # no such filter, and that row is left with the three.
        self.assertIn('4 timed tests', suite)
        self.assertIn('budget 0 s', suite)
        self.assertIn('3 over budget kept as paperwork', suite)
        self.assertIn('DECISIONS 132', suite)
        self.assertEqual((policy['lane']['skipped'], policy['lane']['paperwork_kept']), (4, 3))
        self.assertEqual(policy['lane']['budget_seconds'], 0.0)

    def test_the_timings_file_is_the_suite_s(self):
        # The constant names a file that exists, holds the two coverage pins
        # over budget, and parses whole.
        text=gate.TIMINGS.read_text()
        skips=gate.lane_skips(text, [])
        self.assertIn('diff::coverage::every_key_the_dump_prints_is_read_or_pinned', skips)
        self.assertGreater(len(skips), 400)


def left_packages(command):
    """The packages a release command leaves out: `--exclude P` (cargo) or
    `--exclude-package P` (the isolated runner)."""
    return [command[i + 1] for i, a in enumerate(command) if a in ('--exclude', '--exclude-package')]


class ClientCrateLeft(unittest.TestCase):
    """The pass of 2026-11-13 (second), DECISIONS 132 §6: the client's clock
    test (`crates/client/tests/clock.rs`) is a wall-clock ceiling test that
    ran 218–362 s beside the rondata lib on lanes 4200 and 4203 and is behind
    2 of the 7 red gate logs on disk, both under load. A lane whose branch
    touches no path under `crates/client/` or `crates/render/` leaves the
    client crate's targets to the booking gate, which runs them on the
    merged tree. Red first: the client ran in every lane gate."""

    release_command = GateTests.release_command

    def test_a_lane_that_touches_only_the_data_crate_leaves_the_client_targets(self):
        touched = ['crates/rondata/src/diff/start.rs', 'docs/START.md']
        command, policy = self.release_command(touched=touched, lane=True, tests=WORD)
        self.assertIn('client', left_packages(command))
        self.assertEqual(command[command.index('--no-fail-fast') + 1], '--workspace')
        self.assertEqual(policy['lane']['client_crate'], 'left to the booking gate')
        # The isolated runner, the default, carries it too.
        command, policy = self.release_command(touched=touched, lane=True, tests=WORD, isolated=True)
        self.assertIn('tools/isolated_tests.py', command)
        self.assertIn('client', left_packages(command))
        # Widened or not: a sim edit widens a residue lane and leaves the
        # client, as a data-crate edit leaves the sim crate.
        command, policy = self.release_command(touched=['crates/sim/src/fight.rs'], lane=True, tests=WORD)
        self.assertEqual(left_packages(command), ['client'])
        self.assertEqual(policy['lane']['client_crate'], 'left to the booking gate')
        # The line says so, and why.
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            with patch('builtins.print') as printed, patch.object(gate, 'branch_paths', return_value=touched):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD, git=UNMOVED,
                          isolated=False)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
        suite=next(l for l in said.splitlines() if l.startswith('Lane suite:'))
        for words in ("the client crate's test targets left to the booking gate", 'crates/client/',
                      'crates/render/', 'clock', 'DECISIONS 132'):
            self.assertIn(words, suite)

    def test_a_lane_that_touches_the_client_or_the_render_crate_keeps_the_client_targets(self):
        for path in ('crates/client/src/x.rs', 'crates/render/src/y.rs', 'crates/client/tests/clock.rs',
                     'Cargo.lock'):
            for isolated in (False, True):
                command, policy = self.release_command(touched=['crates/rondata/src/lobby.rs', path], lane=True,
                                                       tests=WORD, isolated=isolated)
                self.assertNotIn('client', left_packages(command), (path, isolated))
                self.assertEqual(policy['lane']['client_crate'], 'run', path)

    def test_a_lane_that_left_the_client_drops_its_client_only_filters_and_names_them(self):
        # As Loop 3823 for the sim crate: a filter whose every live match is
        # a client test matches nothing that ran, and would turn the gate
        # red for it; it is dropped and named. One with a data-crate match
        # (`lobby::`) stays.
        crates = {'client': {'clock::the_great_lakes_lobby_plays': False, 'lobby::tests::a': False},
                  'rondata': {'lobby::tests::b': False, WORD[0]: False}, 'sim': {}}
        self.assertEqual(gate.client_only_filters(['clock::', 'lobby::', WORD[0]], crates), ['clock::'])
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if '--release' in command:
                    release_ran(kwargs)
            with patch('builtins.print') as printed, \
                    patch.object(gate, 'branch_paths', return_value=['crates/rondata/src/lobby.rs']), \
                    patch.object(gate, 'crate_tests', return_value=crates):
                gate.gate(path, report_dir=path/'report', run=run, lane=True, tests=WORD + ['clock::'],
                          git=UNMOVED, isolated=False)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            policy=json.loads((path/'report/gate-policy.json').read_text())
        self.assertIn('Lane filter dropped: clock:: — every match is in crates/client', said)
        self.assertEqual(policy['lane']['dropped'], ['clock::'])

    def test_whole_and_the_booking_gate_keep_the_client_targets(self):
        touched = ['crates/rondata/src/diff/start.rs']
        for kw in ({'lane': True, 'whole': True}, {}, {'scope': 'abc1234'}):
            for isolated in (False, True):
                command, policy = self.release_command(touched=touched, isolated=isolated, **kw)
                self.assertNotIn('client', left_packages(command), (kw, isolated))
                if kw.get('lane'):
                    self.assertEqual(policy['lane']['client_crate'], 'run')


class WholeLaneGate(unittest.TestCase):
    """Loop 3489 (the fifty-first pass): a lane whose item moves no test —
    a retirement, a tooling item — had no lane gate that ran as briefed:
    `--lane` without `--tests` is refused, so it ran the unflagged booking
    gate, which forgives nothing. `--lane --whole` runs every test, the
    timed ones included, and keeps the lane's forgiveness and verdict."""

    release_command = GateTests.release_command
    lane_run = GateTests.lane_run

    def test_a_whole_lane_gate_runs_every_timed_test(self):
        # Not widened (a tools/ path), and still nothing skipped but the
        # clock, which runs as its own step after (the pass of 2026-11-23).
        command, policy = self.release_command(touched=['tools/retire.py'], lane=True, whole=True)
        self.assertEqual(beyond_the_old(command), [gate.CLOCK_TEST])
        self.assertEqual(policy['lane']['skipped'], 0)
        self.assertTrue(policy['lane']['whole'])
        self.assertEqual(policy['lane']['tests'], [])
        self.assertFalse(policy['verify_caches'])
        # The worded lane gate is unchanged: it skips.
        command, policy = self.release_command(touched=['tools/retire.py'], lane=True, tests=WORD)
        self.assertIn('--skip', command)
        self.assertFalse(policy['lane']['whole'])

    def test_a_whole_lane_gate_forgives_the_commander_s_lines_and_prints_its_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            calls, lane_run = self.lane_run(RELEASE_LOG)
            lock = path/'whole-lane.lock'
            named = []
            def run(command, **kwargs):
                named.append(lock.read_text())  # while the gate holds it
                return lane_run(command, **kwargs)
            with patch('builtins.print') as printed:
                gate.gate(path, report_dir=path/'report', run=run, lane=True, whole=True, git=UNMOVED,
                          whole_lock=lock)
            said='\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            self.assertTrue(named[0].startswith(f'pid {os.getpid()} '), named)
            self.assertEqual(lock.read_text(), '')  # emptied when let go (Neon's B2, item 5344)
            self.assertNotIn('Whole lane: waiting', said)
            self.assertEqual([gate.step_name(c) for c, _ in calls],
                             ['pins','fmt','offline','clippy','survey','debug','guard','release','clock'])
            self.assertIn("Lane verdict: red only on the commander's lines (2)", said)
            self.assertIn(f'Lane suite: every test but {len(gate.WHOLE_GATES_ALONE)} old ones left to the whole gates, the timed '
                          'ones included (--whole', said)
            release = next(c for c, _ in calls if '--release' in c)
            self.assertEqual(beyond_the_old(release), [gate.CLOCK_TEST])  # the pass of 2026-11-23

    def test_whole_refuses_with_tests_with_no_widen_and_without_lane(self):
        for kw, says in (({'whole': True}, '--whole is a lane gate'),
                         ({'lane': True, 'whole': True, 'tests': WORD}, '--whole runs every test'),
                         ({'lane': True, 'whole': True, 'no_widen': True}, '--whole runs every test'),
                         ({'lane': True}, '--whole')):
            with self.subTest(**kw), tempfile.TemporaryDirectory() as tmp:
                path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
                with patch('builtins.print'), self.assertRaises(ValueError) as caught:
                    gate.gate(path, report_dir=path/'report', run=lambda *a, **k: self.fail('ran'),
                              git=UNMOVED, **kw)
                self.assertIn(says, str(caught.exception))
                self.assertIn('Loop 3489', str(caught.exception))

    def test_the_command_line_refuses_whole_before_anything_runs(self):
        script = Path(gate.__file__)
        for argv, says in ((['--whole'], '--whole is a lane gate'),
                           (['--lane', '--whole', '--tests', 'x'], '--whole runs every test')):
            with self.subTest(argv=argv), tempfile.TemporaryDirectory() as tmp:
                done = subprocess.run([sys.executable, str(script), tmp, *argv],
                                      capture_output=True, text=True, timeout=60)
                self.assertEqual(done.returncode, 2, done.stderr)
                self.assertIn(says, done.stderr)
                self.assertNotIn('Gate pid', done.stdout)


# A process that takes the whole-lane lock at a path, says `held`, and holds
# it until its stdin closes.
HOLDER = """import importlib.util, sys
spec = importlib.util.spec_from_file_location('release_gate', sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
fd = gate.whole_lane_lock(lane=True, whole=True, item=int(sys.argv[3]), path=sys.argv[2], off=False)
print('held', fd is not None, flush=True)
sys.stdin.read()
"""


class WholeLaneLock(unittest.TestCase):
    """The tranche of 2026-11-12: two lanes ran `--lane --whole` gates beside a
    builder's whole diff:: runs and the booking gate, the budget's slots
    interleaved them test by test, and the host's load reached 50.9 on 16.
    A whole lane gate holds a host-wide lock, one at a time; a booking gate
    and a worded lane gate take none. Red first: there was no lock."""

    def holder(self, lock, item):
        p = subprocess.Popen([sys.executable, '-c', HOLDER, str(Path(gate.__file__)), str(lock), str(item)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(lambda: (p.kill(), p.wait(), p.stdout.close(), p.stdin.close()))
        return p

    def readable(self, p, seconds):
        import select
        return bool(select.select([p.stdout], [], [], seconds)[0])

    def test_a_second_whole_lane_gate_names_the_holder_and_waits_for_it(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d)/'whole-lane.lock'
            first = self.holder(lock, 4186)
            self.assertEqual(first.stdout.readline(), 'held True\n')
            self.assertTrue(lock.read_text().startswith(f'pid {first.pid} item 4186 started '), lock.read_text())
            second = self.holder(lock, 4187)
            waiting = second.stdout.readline()
            self.assertTrue(waiting.startswith(f'Whole lane: waiting on pid {first.pid} item 4186 started '),
                            waiting)
            # Blocked while the first holds it.
            self.assertFalse(self.readable(second, 1.5), 'the second took the lock while the first held it')
            self.assertIsNone(second.poll())
            first.stdin.close()
            first.wait(timeout=30)
            waited = second.stdout.readline()
            self.assertRegex(waited, r'^Whole lane: waited \d+ s\n$')
            self.assertEqual(second.stdout.readline(), 'held True\n')
            self.assertTrue(lock.read_text().startswith(f'pid {second.pid} item 4187 started '), lock.read_text())
            second.stdin.close()
            second.wait(timeout=30)
            self.assertTrue(lock.exists(), 'the lock file is never unlinked')

    def test_a_booking_gate_and_a_worded_lane_take_no_lock(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d)/'whole-lane.lock'
            for kw in ({'lane': False, 'whole': False}, {'lane': True, 'whole': False}):
                with self.subTest(**kw):
                    self.assertIsNone(gate.whole_lane_lock(**kw, item=1, path=lock, off=False))
                    self.assertFalse(lock.exists())
            # The kill switch skips it too.
            self.assertIsNone(gate.whole_lane_lock(lane=True, whole=True, item=1, path=lock, off=True))
            self.assertFalse(lock.exists())


BARE_HOLDER = """import importlib.util, sys
spec = importlib.util.spec_from_file_location('release_gate', sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
fd = gate.bare_gate_lock(lane=False, env={}, path=sys.argv[2])
print('held', fd is not None, flush=True)
sys.stdin.read()
"""

MOCK_MAIN_UNDER_HELD_LOCK = """import importlib.util, subprocess, sys
from pathlib import Path
from unittest.mock import patch
spec = importlib.util.spec_from_file_location('release_gate', sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
from explore.gate_fixtures import CLOCK_LOG, merge_pins_log, write_check_log
install, report, lock = Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4])

def fake_run(command, *, cwd, env, check, log=None, drain=False):
    name = gate.step_name(command)
    if name == 'offline':
        write_check_log(gate, command, {'log': log})
    elif name == 'merge pins' and log is not None:
        Path(log).write_text(merge_pins_log(gate.MERGE_PINS))
    elif name == 'clock' and log is not None:
        Path(log).write_text(CLOCK_LOG)
    elif log is not None:
        if name == 'release' and env.get('RON_FIXTURE_AUDIT_DIR'):
            (Path(env['RON_FIXTURE_AUDIT_DIR']) / '1.tsv').write_text(
                f"1\\t{'fixture'.encode().hex()}\\t{'test'.encode().hex()}\\n"
            )
        Path(log).write_text(
            'Running unittests src/lib.rs (target/release/deps/sim-1)\\n'
            'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\\n'
        )
    return subprocess.CompletedProcess(command, 0)

# Every flock this process asks of the lock file, by inode: a mock main
# that never takes or waits on the lock asks none.
import fcntl, os
lock_id = (os.stat(lock).st_dev, os.stat(lock).st_ino)
asked = []
real_flock = fcntl.flock

def flock(fd, operation):
    try:
        st = os.fstat(fd if isinstance(fd, int) else fd.fileno())
        if (st.st_dev, st.st_ino) == lock_id:
            asked.append(operation)
    except (OSError, ValueError):
        pass
    return real_flock(fd, operation)

with patch.object(gate, 'gate_run_lock_path', return_value=lock), \\
     patch.object(gate, 'run_logged', side_effect=fake_run), \\
     patch.object(gate, 'stale_agent_worktrees_now', return_value=[]), \\
     patch.object(fcntl, 'flock', flock), \\
     patch.object(sys, 'argv', ['release_gate.py', str(install), '--report-dir', str(report)]):
    gate.main()
print(f'mock_main_done lock_flocks {len(asked)}', flush=True)
"""


# A fresh interpreter's import of the gate under a loaded host: item 5368's
# first lane gate ran out of 5 s at load 34 (parked 5368b).
MOCK_MAIN_PROCESS_SECONDS = 60


class BareGateLock(unittest.TestCase):
    """Tranche 1217 collision (2026-12-16/17): a bare whole gate bypassed
    `tools/gate_run.sh`'s `gate-run.lock` and overlapped `gate-drain-1217.log`
    for 33m17s (`trace-records/gate.log` pid 11756 vs `gate-drain-1217.log` pid
    14402). A non-lane gate not handed `GATE_RUN_LOCKED` takes the same lock
    file inside `release_gate.py`, while mock gates through `gate()` or `main()`
    never wait on it."""

    def holder(self, lock):
        p = subprocess.Popen([sys.executable, '-c', BARE_HOLDER, str(Path(gate.__file__)), str(lock)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(lambda: (p.kill(), p.wait(), p.stdout.close(), p.stdin.close()))
        return p

    def readable(self, p, seconds):
        import select
        return bool(select.select([p.stdout], [], [], seconds)[0])

    def test_a_bare_gate_waits_on_gate_run_lock_and_interoperates_with_lockf(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d) / 'gate-run.lock'
            # Interop with macOS `/usr/bin/lockf -k` used by `tools/gate_run.sh`.
            lockf_holder = subprocess.Popen(
                ['/usr/bin/lockf', '-k', str(lock), sys.executable, '-c',
                 'import sys; print("lockf_ready", flush=True); sys.stdin.read()'],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            self.addCleanup(lambda: (lockf_holder.kill(), lockf_holder.wait(),
                                     lockf_holder.stdout.close(), lockf_holder.stdin.close()))
            self.assertEqual(lockf_holder.stdout.readline(), 'lockf_ready\n')
            second = self.holder(lock)
            waiting = second.stdout.readline()
            self.assertTrue(waiting.startswith('Gate lock: waiting on '), waiting)
            self.assertFalse(self.readable(second, 1.0), 'bare gate took the lock while lockf held it')
            self.assertIsNone(second.poll())
            lockf_holder.stdin.close()
            lockf_holder.wait(timeout=15)
            waited = second.stdout.readline()
            self.assertRegex(waited, r'^Gate lock: waited \d+ s\n$')
            self.assertEqual(second.stdout.readline(), 'held True\n')
            self.assertTrue(lock.read_text().startswith(f'pid {second.pid} started '), lock.read_text())
            second.stdin.close()
            second.wait(timeout=15)
            self.assertTrue(lock.exists(), 'the lock file is never unlinked')
        self.assertIn('lockf -k', (Path(gate.__file__).parent / 'gate_run.sh').read_text())

    def test_lane_and_gate_run_locked_skip_the_bare_gate_lock(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d) / 'gate-run.lock'
            first = self.holder(lock)
            self.assertEqual(first.stdout.readline(), 'held True\n')
            self.assertIsNone(gate.bare_gate_lock(lane=True, env={}, path=lock))
            self.assertIsNone(gate.bare_gate_lock(lane=False, env={gate.GATE_RUN_LOCKED: '1'}, path=lock))
            first.stdin.close()
            first.wait(timeout=15)

    def test_a_mock_gate_through_main_returns_at_once_while_the_lock_is_held(self):
        with tempfile.TemporaryDirectory() as d:
            tmp = Path(d)
            lock = tmp / 'gate-run.lock'
            install = tmp / 'install'
            (install / 'Data').mkdir(parents=True)
            (install / 'Data' / 'rules.xml').touch()
            first = self.holder(lock)
            self.assertEqual(first.stdout.readline(), 'held True\n')
            env = {k: v for k, v in os.environ.items()
                   if k not in (gate.GATE_RUN_LOCKED, gate.GATE_RUN, 'CLAUDE_CODE_SESSION_ID')}
            done = subprocess.run(
                [sys.executable, '-c', MOCK_MAIN_UNDER_HELD_LOCK,
                 str(Path(gate.__file__)), str(install), str(tmp / 'report'), str(lock)],
                env=env, capture_output=True, text=True, timeout=MOCK_MAIN_PROCESS_SECONDS)
            self.assertEqual(done.returncode, 0, done.stderr + done.stdout)
            self.assertNotIn('Gate lock: waiting on', done.stdout)
            # "At once" is an order of events, not seconds (the pass of
            # 2026-12-20): main returned while the holder still held the
            # lock, and asked the lock file for no flock at all, so it
            # neither waited on it nor tried it. It was `main`'s own run
            # under 5 s (item 5374), and that went red at 5.3 to 6.9 s on
            # four gates beside a loaded host (gate-book-5434, items 5377,
            # 5436, 5447) with nothing wrong in the gate.
            self.assertIn('mock_main_done lock_flocks 0\n', done.stdout)
            self.assertIsNone(first.poll(), 'the holder let go: the lock was not held throughout')
            first.stdin.close()
            first.wait(timeout=15)


# A process that takes a lane release slot among the paths it is given, says
# `held`, and holds it until its stdin closes.
SLOT_HOLDER = """import importlib.util, sys
spec = importlib.util.spec_from_file_location('release_gate', sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
fd = gate.lane_release_slot(lane=True, item=int(sys.argv[3]), paths=sys.argv[2].split(','), off=False, poll=0.05)
print('held', fd is not None, flush=True)
sys.stdin.read()
"""


class LaneReleaseSlots(unittest.TestCase):
    """Item 5344, item 5343's lever 1(a): a full lane gate took 12.1 minutes
    beside fewer than 1.5 other gates and 30.1 beside two or more
    (`tools/lane_gates.py --base f6bbf114a`). At most two lane gates hold the
    release step at once; a third queues before it, names both holders, and
    takes the first slot freed. The steps, their order and the verdict are
    unchanged. Red first: a third gate did not queue."""

    def holder(self, paths, item):
        p = subprocess.Popen([sys.executable, '-c', SLOT_HOLDER, str(Path(gate.__file__)),
                              ','.join(map(str, paths)), str(item)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(lambda: (p.kill(), p.wait(), p.stdout.close(), p.stdin.close()))
        return p

    def readable(self, p, seconds):
        import select
        return bool(select.select([p.stdout], [], [], seconds)[0])

    def test_a_third_lane_gate_names_both_holders_and_waits_for_a_slot(self):
        with tempfile.TemporaryDirectory() as d:
            paths = [Path(d)/'lane-release-0.lock', Path(d)/'lane-release-1.lock']
            first = self.holder(paths, 5330)
            self.assertEqual(first.stdout.readline(), 'Lane release: slot 1 of 2, taken at once\n')
            self.assertEqual(first.stdout.readline(), 'held True\n')
            second = self.holder(paths, 5331)
            self.assertEqual(second.stdout.readline(), 'Lane release: slot 2 of 2, taken at once\n')
            self.assertEqual(second.stdout.readline(), 'held True\n')
            names = [p.read_text() for p in paths]
            self.assertTrue(names[0].startswith(f'pid {first.pid} item 5330 started '), names)
            self.assertTrue(names[1].startswith(f'pid {second.pid} item 5331 started '), names)
            third = self.holder(paths, 5332)
            waiting = third.stdout.readline()
            self.assertTrue(waiting.startswith('Lane release: waiting, 2 of 2 lane gates hold the release '
                                               f'step: pid {first.pid} item 5330 started '), waiting)
            self.assertIn(f'; pid {second.pid} item 5331 started ', waiting)
            # Blocked while both hold a slot.
            self.assertFalse(self.readable(third, 1.0), 'a third lane gate took the release step beside two')
            self.assertIsNone(third.poll())
            second.stdin.close()
            second.wait(timeout=30)
            self.assertRegex(third.stdout.readline(), r'^Lane release: waited \d+ s for slot 2 of 2\n$')
            self.assertEqual(third.stdout.readline(), 'held True\n')
            self.assertTrue(paths[1].read_text().startswith(f'pid {third.pid} item 5332 started '))
            self.assertTrue(paths[0].read_text().startswith(f'pid {first.pid} item 5330 started '))
            for p in (first, third):
                p.stdin.close()
                p.wait(timeout=30)
            self.assertTrue(all(p.exists() for p in paths), 'a slot file is never unlinked')

    def test_a_freed_slot_names_no_holder(self):
        # Neon's fix-after B2 on the gate lock, kept here from the start: a
        # waiting line never names a gate that has let its slot go.
        with tempfile.TemporaryDirectory() as d:
            paths = [Path(d)/'lane-release-0.lock', Path(d)/'lane-release-1.lock']
            with patch('builtins.print'):
                fd = gate.lane_release_slot(lane=True, item=5344, paths=paths, off=False)
            self.assertTrue(paths[0].read_text().startswith(f'pid {os.getpid()} item 5344 '))
            gate.free_slot(fd)
            self.assertEqual(paths[0].read_text(), '')

    def test_a_booking_gate_and_the_kill_switch_take_no_slot(self):
        with tempfile.TemporaryDirectory() as d:
            paths = [Path(d)/'lane-release-0.lock', Path(d)/'lane-release-1.lock']
            self.assertIsNone(gate.lane_release_slot(lane=False, item=None, paths=paths, off=False))
            self.assertIsNone(gate.lane_release_slot(lane=True, item=1, paths=paths, off=True))
            self.assertFalse(any(p.exists() for p in paths))

    def gate_steps(self, release_slots, **kw):
        """The steps a mock lane gate had run when it asked for a slot."""
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
            names, asked = [], []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                names.append(gate.step_name(command))
                if '--release' in command:
                    release_ran(kwargs)
            real = gate.lane_release_slot
            def slot(**k):
                asked.append((list(names), k['item']))
                return real(**k)
            if release_slots is not None:
                release_slots = [path/p for p in release_slots]
            with patch('builtins.print') as printed, patch.object(gate, 'lane_release_slot', side_effect=slot):
                gate.gate(path, report_dir=path/'report', run=run, git=UNMOVED, whole_lock=path/'whole-lane.lock',
                          release_slots=release_slots, **kw)
            said = '\n'.join(str(c.args[0]) for c in printed.call_args_list if c.args)
            freed = [p.read_text() for p in release_slots or ()]
        return names, asked, said, freed

    def test_a_lane_gate_takes_its_slot_after_the_guard_and_frees_it_after_the_release_step(self):
        slots = ['lane-release-0.lock', 'lane-release-1.lock']
        for kw in ({'lane': True, 'tests': WORD, 'item': None}, {'lane': True, 'whole': True}):
            with self.subTest(**kw):
                names, asked, said, freed = self.gate_steps(slots, **kw)
                ahead = ['pins', 'fmt', 'offline', 'clippy', 'survey'] + ['debug'] * ('whole' in kw) + ['guard']
                self.assertEqual(asked, [(ahead, None)])
                self.assertEqual(names[:len(ahead) + 1], ahead + ['release'])
                self.assertEqual(freed, ['', ''])
                self.assertIn('Lane release: slot 1 of 2', said)
                self.assertIn('Lane verdict: green', said)

    def test_a_mock_gate_takes_no_real_slot_and_a_booking_gate_none(self):
        # A mock lane gate runs inside a real gate's offline step; on the
        # host's own slot files it would queue behind that gate.
        for kw in ({'lane': True, 'tests': WORD}, {}):
            with self.subTest(**kw):
                names, asked, said, _ = self.gate_steps(None, **kw)
                self.assertIn('release', names)
                self.assertEqual(asked, [])
                self.assertNotIn('Lane release:', said)


# `main()` with `gate()` replaced by a probe: what it was handed, whether the
# gate lock was held when it was called, and lines on stdout, through
# `sys.stdout.buffer` (as `run_logged` writes a step's) and on stderr.
MAIN_PROBE = """import fcntl, importlib.util, os, subprocess, sys
from pathlib import Path
from unittest.mock import patch
spec = importlib.util.spec_from_file_location('release_gate', sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
logs, lock = Path(sys.argv[2]), Path(sys.argv[3])

def probe(install, **kw):
    fd = os.open(lock, os.O_RDWR | os.O_CREAT, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        locked = False
    except BlockingIOError:
        locked = True
    os.close(fd)
    print('probe report_dir', kw['report_dir'], flush=True)
    print('probe locked', locked, os.environ.get(gate.GATE_RUN_LOCKED), flush=True)
    sys.stdout.buffer.write(b'a step line through the buffer\\n')
    sys.stdout.buffer.flush()
    print('a line on stderr', file=sys.stderr, flush=True)

with patch.object(gate, 'gate', side_effect=probe), patch.object(gate, 'GATE_LOGS', logs), \\
     patch.object(gate, 'gate_run_lock_path', return_value=lock), \\
     patch.object(gate, 'stale_agent_worktrees_now', return_value=[]), \\
     patch.object(sys, 'argv', ['release_gate.py', '/nowhere'] + sys.argv[4:]):
    gate.main()
"""


class KeptGateLog(unittest.TestCase):
    """Item 5344, parked 5343b: 23 of a tranche's 36 lane-gate logs were gone
    a day later; a lane gate with `--item` keeps its report and its own
    output under `gates/item-<N>/` by default. And Neon's B3 (DECISIONS 193
    §2): a bare gate holds the gate lock before `gate()` plans anything."""

    def main(self, d, *argv):
        env = {k: v for k, v in os.environ.items()
               if k not in (gate.GATE_RUN_LOCKED, gate.GATE_RUN, 'CLAUDE_CODE_SESSION_ID')}
        done = subprocess.run([sys.executable, '-c', MAIN_PROBE, str(Path(gate.__file__)), str(Path(d)/'gates'),
                               str(Path(d)/'gate-run.lock'), *argv],
                              env=env, capture_output=True, text=True, timeout=60)
        self.assertEqual(done.returncode, 0, done.stderr + done.stdout)
        return done

    def test_a_lane_gate_with_an_item_keeps_its_report_and_its_log(self):
        with tempfile.TemporaryDirectory() as d:
            done = self.main(d, '--lane', '--item', '5344', '--tests', 'x')
            logs = sorted((Path(d)/'gates/item-5344').glob('gate-*.log'))
            self.assertEqual(len(logs), 1, done.stdout)
            report = logs[0].with_suffix('')
            self.assertIn(f'probe report_dir {report}\n', done.stdout)
            kept = logs[0].read_text()
            for line in (f'Gate log: kept at {logs[0]}', f'probe report_dir {report}',
                         'a step line through the buffer', 'a line on stderr'):
                self.assertIn(line, kept)
            self.assertIn('a step line through the buffer', done.stdout)  # the caller's copy unchanged
            self.assertIn('a line on stderr', done.stderr)
            self.assertIn('probe locked False None', kept)  # a lane takes no gate lock

    def test_a_named_report_dir_and_a_gate_without_an_item_keep_nothing(self):
        for argv in (('--lane', '--tests', 'x'), ('--lane', '--item', '5344', '--tests', 'x', '--report-dir', 'r')):
            with self.subTest(argv=argv), tempfile.TemporaryDirectory() as d:
                done = self.main(d, *argv)
                self.assertFalse((Path(d)/'gates').exists())
                self.assertNotIn('Gate log:', done.stdout)

    def test_a_bare_gate_holds_the_gate_lock_before_it_plans_and_empties_it_after(self):
        with tempfile.TemporaryDirectory() as d:
            done = self.main(d)
            self.assertIn('probe locked True 1\n', done.stdout)
            self.assertEqual((Path(d)/'gate-run.lock').read_text(), '')


class StaleHolder(unittest.TestCase):
    """Neon's B2 (DECISIONS 193 §2): a bare gate waiting behind `gate_run.sh`
    named the last bare gate to hold the lock, a dead pid, because nothing
    emptied the file and `lockf -k` writes no name."""

    def test_a_waiter_behind_lockf_names_no_dead_bare_gate(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d)/'gate-run.lock'
            with patch('builtins.print'):
                fd = gate.bare_gate_lock(lane=False, env={}, path=lock)
            self.assertTrue(lock.read_text().startswith(f'pid {os.getpid()} '))
            gate.free_slot(fd)
            lockf = subprocess.Popen(['/usr/bin/lockf', '-k', str(lock), sys.executable, '-c',
                                      'import sys; print("ready", flush=True); sys.stdin.read()'],
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            self.addCleanup(lambda: (lockf.kill(), lockf.wait(), lockf.stdout.close(), lockf.stdin.close()))
            self.assertEqual(lockf.stdout.readline(), 'ready\n')
            waiter = subprocess.Popen([sys.executable, '-c', BARE_HOLDER, str(Path(gate.__file__)), str(lock)],
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            self.addCleanup(lambda: (waiter.kill(), waiter.wait(), waiter.stdout.close(), waiter.stdin.close()))
            waiting = waiter.stdout.readline()
            self.assertEqual(waiting, f'Gate lock: waiting on {gate.unnamed_holder(lock)}\n')
            self.assertNotIn(f'pid {os.getpid()}', waiting)


def booking_calls(touched=(), *, release_log=None, fail=None, seen=None, clock_exits=None,
                  clock_log=CLOCK_LOG, clock_red_log=CLOCK_LOG, merge_log=merge_pins_log(gate.MERGE_PINS), **kw):
    """Every command a gate ran, with what it printed; `fail` names a step
    whose command exits 101 (a red test) after leaving `release_log`.
    `seen`, a list, gets each call's `(command, kwargs)`; `clock_exits`, a
    list, is each clock attempt's exit in turn (the pass of 2026-11-16)."""
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp);(path/'Data').mkdir();(path/'Data/rules.xml').touch()
        kw.setdefault('whole_lock', path/'whole-lane.lock')
        calls=[]
        exits = iter(clock_exits or ())
        def run(command, **kwargs):
            calls.append(command)
            if seen is not None:
                seen.append((command, kwargs))
            name = gate.step_name(command)
            if name == 'offline' and name != fail:
                write_check_log(gate, command, kwargs)
                return
            if name == 'merge pins' and name != fail:
                if merge_log is not None:
                    Path(kwargs['log']).write_text(merge_log)
                return
            if name == 'clock' and name != fail:
                if clock_exits is not None and (code := next(exits)):
                    # A previous attempt's output cannot prove the retry ran.
                    Path(kwargs['log']).write_text(clock_red_log)
                    raise subprocess.CalledProcessError(code, command)
                if clock_log is not None:
                    Path(kwargs['log']).write_text(clock_log)
                return
            if name == 'release':
                release_ran(kwargs, log=release_log or GREEN_LOG)
            elif name == fail:
                Path(kwargs['log']).write_text(release_log or '')
            if name == fail:
                raise subprocess.CalledProcessError(101, command)
        out = io.StringIO()
        error = None
        with contextlib.redirect_stdout(out), patch.object(gate, 'branch_paths', return_value=list(touched)), \
                patch.object(gate, 'row_only_edits', return_value=set()):
            try:
                gate.gate(path, report_dir=path/'report', run=run, test_threads=8, git=UNMOVED, **kw)
            except (subprocess.CalledProcessError, ValueError) as caught:
                error = caught
    return calls, out.getvalue(), error


COVERAGE_RS = 'crates/rondata/src/diff/coverage.rs'


def windows_listed():
    """The lines of `coverage`'s list of windows as the file has them, by the
    brackets around it and by no pattern of the gate's."""
    text = (gate.ROOT / COVERAGE_RS).read_text()
    body = text[text.index('const WINDOWS: &[Named] = '):]
    body = body[body.index('\n    [\n') + 7:body.index('\n    ]\n')]
    return [line for line in body.splitlines() if not line.lstrip().startswith('//')]


def skips_of(command):
    return [command[i + 1] for i, a in enumerate(command) if a == '--skip']


def beyond_the_old(command):
    """What a landing's gate skips beside the old tests of the whole gates
    (`WHOLE_GATES_ALONE`, DECISIONS 226), all of which it does skip."""
    skipped = skips_of(command)
    assert set(gate.WHOLE_GATES_ALONE) <= set(skipped), 'an old test is not left'
    return [name for name in skipped if name not in gate.WHOLE_GATES_ALONE]


def release_of(calls):
    """The release step among a gate's commands, by its name: a booking gate
    runs `merge pins` before it and `clock` after (the pass of 2026-11-15)."""
    return next(c for c in calls if gate.step_name(c) == 'release')


class OfflineBesideLoad(unittest.TestCase):
    """The pass of 2026-12-20, second: the offline step's wall-clock tests
    (a cancelled lease reaped in 5 s, a drain's 0.4 s patience, a mock gate
    back in 5 s, a hung mutant's grandchild in 12) went red at host loads of
    185 to 263 on 16 cores at three booking gates, and at 49 to 103 at three
    of item 5440's lane gates, which could print no `Lane verdict:`. Each
    passed alone. So a red beside a host over its cores is run once more
    after the host falls (the clock's rule); a red on a quiet host is a red
    at once; and a lane whose branch touches nothing under `tools/` leaves a
    second red on a host still loaded to the booking gate."""

    def setUp(self):
        self.enterContext(patch.object(offline_tests, 'SUITES', ('alpha', 'beta', 'gamma')))
        self.enterContext(patch.object(offline_tests, 'HEAVY_SUITES', {'alpha'}))
        self.log, self.logs_say = offline_log(), iter(())

    def steps(self, exits, loads, *, lane=False, offline_left=False, commands=None):
        logs, slept, reached = [], [], []
        codes = iter(exits)
        self.guard_told, self.guard_suites = [], 0

        def run(command, **kwargs):
            if gate.step_name(command) == 'guard':
                self.guard_told.append(kwargs['env'].get('RON_GUARD_PRIOR_STEPS_DONE'))
            self.guard_suites += command == gate.guard_suites_command()
            if gate.step_name(command) == 'offline':
                logs.append(kwargs['log'])
                Path(kwargs['log']).write_text(next(self.logs_say, self.log))
                if code := next(codes):
                    raise subprocess.CalledProcessError(code, command)

        out, error = io.StringIO(), None
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(out), \
                patch.object(gate, 'host_load', side_effect=list(loads)), \
                patch.object(gate, 'quiet_sleep', side_effect=slept.append), \
                patch.object(gate.os, 'cpu_count', return_value=16):
            try:
                gate._run_steps(commands or [[sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
                                             ['cargo', 'clippy']],
                                run=run, env={}, audit_dir=None, report_dir=Path(tmp), require_fixtures=False,
                                reached=reached, lane=lane, offline_left=offline_left)
            except subprocess.CalledProcessError as caught:
                error = caught
        return logs, out.getvalue(), error, slept, [gate.step_name(c) for c in reached]

    def test_a_green_runs_once_and_reads_no_load(self):
        logs, out, error, slept, reached = self.steps([0], [])
        self.assertIsNone(error)
        self.assertEqual((len(logs), slept, out), (1, [], ''))
        self.assertEqual(reached, ['offline', 'clippy'])

    def test_a_red_on_a_quiet_host_is_a_red_at_once(self):
        for load in (4.0, 16.0, None):
            with self.subTest(load=load):
                logs, out, error, slept, reached = self.steps([1], [load])
                self.assertIsInstance(error, subprocess.CalledProcessError)
                self.assertEqual((len(logs), slept, out), (1, [], ''))
                self.assertEqual(reached, ['offline'])

    def test_a_red_beside_load_runs_once_more_when_the_host_falls(self):
        logs, out, error, slept, reached = self.steps([1, 0], [262.7, 40.0, 15.5])
        self.assertIsNone(error, out)
        self.assertEqual(len(logs), 2)
        self.assertNotEqual(logs[0], logs[1], 'each attempt keeps its own log')
        self.assertEqual(slept, [gate.QUIET_POLL] * 2)
        self.assertIn('Offline: red beside load 262.7 on 16 cores (exit 1); running once more', out)
        self.assertIn('Offline: red beside load 262.7 on 16 cores, then green (load 15.5 after 10 s); red the first time: no test named, '
                      f'see {logs[0]}\n', out)
        self.assertEqual(reached, ['offline', 'clippy'])

    def test_a_second_red_is_the_step_s(self):
        # A booking gate waits its 600 s and is red on a second red, loaded or not.
        for loads, said in (([185.3, 15.0], 'load 15.0 after 5 s'),
                            ([185.3] + [100.9] * (gate.OFFLINE_QUIET_BOOKING // gate.QUIET_POLL),
                             f'load 100.9 after {gate.OFFLINE_QUIET_BOOKING} s')):
            with self.subTest(said=said):
                logs, out, error, slept, reached = self.steps([1, 1], loads)
                self.assertIsInstance(error, subprocess.CalledProcessError)
                self.assertEqual(len(logs), 2)
                self.assertIn(f'Offline: red beside load 185.3 on 16 cores, then red again ({said}); red the first time: no test named, '
                              f'see {logs[0]}\n', out)
                self.assertNotIn('left to the booking gate', out)
                self.assertEqual(reached, ['offline'])

    def test_a_red_that_is_run_again_is_named(self):
        """DECISIONS 230 §3: the line that forgives a red said no test, and the name stood in `offline.log` alone."""
        green = self.log
        red = ('test_b (alpha.Sample.test_b) ... FAIL\n' + '=' * 70 + '\nFAIL: test_b (alpha.Sample.test_b) (of=1)\nA line of its own.\n'
               + 'FAIL: test_b (alpha.Sample.test_b) (of=2)\n' + '=' * 70 + '\nERROR: setUpClass (beta.Other)\n'
               'UNEXPECTED SUCCESS: test_c (beta.Other.test_c)\nFAIL: no test of these\n')
        named = 'red the first time: alpha.Sample.test_b, setUpClass of beta.Other, beta.Other.test_c\n'
        for logs_say, exits, loads, said in (
                ((red, green), [1, 0], [50.0, 10.0], 'then green (load 10.0 after 5 s); ' + named),
                ((red, red), [1, 1], [50.0, 10.0], 'then red again (load 10.0 after 5 s); ' + named),
                (('Offline worker for alpha, beta exited -9\n', green), [1, 0], [50.0, 10.0],
                 'then green (load 10.0 after 5 s); red the first time: worker for alpha, beta exited -9\n')):
            with self.subTest(said=said):
                self.logs_say = iter(logs_say)
                self.assertIn(f'Offline: red beside load 50.0 on 16 cores, {said}', self.steps(exits, loads)[1])

    def test_a_second_run_s_log_is_checked_like_the_first(self):
        self.log = self.log.replace('3 ran', '4 ran')
        with self.assertRaisesRegex(ValueError, 'offline'):
            self.steps([1, 0], [50.0, 10.0])

    def test_a_red_left_to_the_booking_gate_runs_the_guard_s_own_suites(self):
        # Reader E's E2 (2026-12-22, second): a red left to the booking gate
        # is a step begun, not passed, and the guard's own five suites are
        # then the lane's only reading of them. The guard step no longer waits
        # for the offline one (item 5788), so that step runs them itself.
        commands = [['sh', 'tools/source_pins.sh'], [sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
                    ['cargo', 'fmt', '--check'], ['zsh', 'tools/guard.sh', '--built']]
        probe = gate.OFFLINE_QUIET_LANE // gate.QUIET_POLL
        for exits, loads, left in (([0], [], False),
                                   ([1, 0], [50.0, 10.0], False),
                                   ([1, 1], [99.0] + [99.0] * probe, True)):
            with self.subTest(exits=exits):
                _, out, error, _, reached = self.steps(exits, loads, lane=True, offline_left=True, commands=commands)
                self.assertIsNone(error, out)
                self.assertEqual(reached, ['pins', 'offline', 'fmt', 'guard'])
                self.assertEqual('left to the booking gate' in out, left)
                self.assertEqual(self.guard_told, ['1'])
                self.assertEqual(self.guard_suites, int(left))

    def test_a_lane_that_leaves_tools_leaves_a_second_red_on_a_loaded_host_to_the_booking_gate(self):
        probe = gate.OFFLINE_QUIET_LANE // gate.QUIET_POLL
        logs, out, error, slept, reached = self.steps([1, 1], [103.0] + [49.0] * probe, lane=True, offline_left=True)
        self.assertIsNone(error, out)
        self.assertEqual(len(slept), probe, 'a lane waits the probe, never the booking gate\'s ten minutes')
        self.assertIn(f'Offline: red beside load 103.0 on 16 cores, then red again (load 49.0 after '
                      f'{gate.OFFLINE_QUIET_LANE} s) — left to the booking gate', out)
        self.assertEqual(reached, ['offline', 'clippy'])
        # The host fell and the second run is red still: the lane's own red.
        logs, out, error, slept, reached = self.steps([1, 1], [103.0, 12.0], lane=True, offline_left=True)
        self.assertIsInstance(error, subprocess.CalledProcessError)
        self.assertNotIn('left to the booking gate', out)
        # A lane that touches `tools/` keeps its red, loaded or not.
        logs, out, error, slept, reached = self.steps([1, 1], [103.0] + [49.0] * probe, lane=True, offline_left=False)
        self.assertIsInstance(error, subprocess.CalledProcessError)
        self.assertNotIn('left to the booking gate', out)

    def test_a_lane_leaves_the_offline_step_only_when_its_branch_leaves_tools(self):
        self.assertTrue(gate.offline_left(['crates/sim/src/world/danger.rs', 'docs/DANGER.md'], lane=True))
        self.assertFalse(gate.offline_left(['crates/sim/src/world/danger.rs', 'tools/recomp/step4.py'], lane=True))
        self.assertFalse(gate.offline_left(None, lane=True), 'an unread branch leaves nothing')
        self.assertFalse(gate.offline_left(['crates/sim/src/world/danger.rs'], lane=False))


class HostThreads(unittest.TestCase):
    """The pass of 2026-12-20, second: three receipts read a host load of
    187.9 to 278.1 on 16 cores beside a `Host top:` whose five commands
    summed under nine cores. The load is runnable threads, which a CPU share
    does not count; the receipt names them."""

    PS = ("USER               PID   TT   %CPU STAT PRI     STIME     UTIME COMMAND \n"
          "root                 1   ??    0.0 S    31T   0:03.56   0:00.60 /sbin/l /sbin/launchd\n"
          "                     1         0.9 S    37T   0:00.78   0:00.27         \n"
          "rf-studio         7007   ??   99.0 R    31T   0:00.00   0:09.00 /Users/ /w/target/release/deps/client-33eff550af4fe4c7\n"
          "                  7007        98.0 R    31T   0:00.00   0:09.00         \n"
          "                  7007         0.0 S    31T   0:00.00   0:00.00         \n"
          "rf-studio         7008   ??   50.0 R    31T   0:00.00   0:01.00 /Users/ /x/target/release/deps/client-33eff550af4fe4c7\n"
          "rf-studio         7009   ??   10.0 R    31T   0:00.00   0:01.00 rustc   rustc\n"
          "junk\n")

    def test_runnable_threads_are_summed_by_command(self):
        self.assertEqual(gate.host_threads_summary(self.PS), (4, [('client-33eff550af4fe4c7', 3), ('rustc', 1)]))
        self.assertEqual(gate.host_threads_summary(''), (0, []))

    def test_the_line_names_both_ends(self):
        self.assertEqual(gate.threads_line((4, [('client-33eff550af4fe4c7', 3), ('rustc', 1)]), None),
                         'Host threads: 4 runnable (client-33eff550af4fe4c7 3, rustc 1) at end; n/a at start')

    def test_the_receipt_prints_it_above_its_tail(self):
        calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], clock_exits=[0])
        self.assertIsNone(error, out)
        lines = out.splitlines()
        at = next(i for i, l in enumerate(lines) if l.startswith('Host threads: '))
        self.assertLess(at, next(i for i, l in enumerate(lines) if l.startswith('Gate minutes:')))
        self.assertTrue(lines[-1].startswith('Host top:') or any(l.startswith('Host top:') for l in lines[at:]))


class OfflineEvidence(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(offline_tests, 'SUITES', ('alpha', 'beta', 'gamma')))
        self.enterContext(patch.object(offline_tests, 'HEAVY_SUITES', {'alpha'}))
        # Isolate from live host load: loaded-host retry is OfflineBesideLoad's.
        self.enterContext(patch.object(gate, 'host_load', return_value=1.0))
        self.log = offline_log()

    def check_steps(self, log, code=0):
        self.reached = []

        def run(command, **kwargs):
            if gate.step_name(command) == 'offline':
                if log is not None:
                    Path(kwargs['log']).write_text(log)
                if code:
                    raise subprocess.CalledProcessError(code, command)

        with tempfile.TemporaryDirectory() as tmp:
            gate._run_steps([[sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
                             ['cargo', 'clippy']], run=run, env={}, audit_dir=None,
                            report_dir=Path(tmp), require_fixtures=False, reached=self.reached)

    def test_bad_results_stop_before_clippy(self):
        log = self.log
        first, _, second = log.partition('OK\n')
        body, _, footer = log.partition('Offline tests:')
        for case, bad in {
            'absent': None,
            'empty': '',
            'zero': 'Offline tests:' + footer.replace('3 ran', '0 ran'),
            'wrong width': log.replace('6 workers', '4 workers'),
            'wrong total': log.replace('3 ran', '4 ran'),
            'wrong skips': log.replace('0 skipped', '1 skipped'),
            'invented skip': log.replace('OK', 'OK (skipped=1)', 1).replace('0 skipped', '1 skipped'),
            'hidden skip': log.replace(' ... ok', " ... skipped 'unavailable'", 1),
            'no footer': body,
            'two footers': log + 'Offline tests:' + footer,
            'early footer': 'Offline tests:' + footer + body,
            'missing batch': second.replace('3 ran', '2 ran'),
            'extra batch': first + 'OK\n' + log.replace('3 ran', '4 ran'),
            'wrong module': log.replace('beta.', 'delta.'),
            'duplicate': log.replace('gamma.', 'beta.'),
            'missing row': log.split('\n', 1)[1],
            'wrong batch count': log.replace('Ran 2', 'Ran 1'),
            'missing result': log.replace('OK\n', '', 1),
            'failed batch': log.replace('OK', 'FAILED (failures=1)', 1),
            'failed case': log.replace(' ... ok', ' ... FAIL', 1),
        }.items():
            with self.subTest(case=case):
                with self.assertRaisesRegex(ValueError, 'offline.log'):
                    self.check_steps(bad)
                self.assertEqual(list(map(gate.step_name, self.reached)), ['offline'])

    def test_log_preserves_skips_durations_and_child_output(self):
        log = (self.log.replace(' ... ok', " ... skipped 'unavailable'", 1)
               .replace('OK', 'OK (skipped=1)', 1).replace('0 skipped', '1 skipped')
               .replace(' ... ok', '\nA docstring ... child output\nok', 1)
               .replace('Ran 2', '0.01s  test_case (beta.Sample.test_case)\nRan 2')
               .replace(' ... ok', ' ... expected failure')
               .replace('\nOK\n', '\nOK (expected failures=1)\n'))
        self.check_steps(log + 'resource budget: sampled peak 371 MiB\n')
        self.assertEqual(list(map(gate.step_name, self.reached)), ['offline', 'clippy'])

    def test_nonzero_child_remains_primary(self):
        with self.assertRaises(subprocess.CalledProcessError) as error:
            self.check_steps(None, 137)
        self.assertEqual(error.exception.returncode, 137)

    def test_sharded_batches_verify_and_reject_cross_shard_duplicates(self):
        with patch.object(offline_tests, 'SHARDED_SUITES', {'alpha': 2}):
            good = offline_log()
            self.check_steps(good)
            self.assertEqual(list(map(gate.step_name, self.reached)), ['offline', 'clippy'])
            # Duplicate test row across the two shards of `alpha` must fail.
            dup = good.replace('test_case_2_2', 'test_case_1_2')
            with self.assertRaisesRegex(ValueError, 'unexpected offline test'):
                self.check_steps(dup)


class ClockEvidence(unittest.TestCase):
    def test_success_requires_one_exact_clock_pass(self):
        empty = (CLOCK_LOG.replace('running 1 test', 'running 0 tests')
                 .replace(f'test {gate.CLOCK_TEST} ... ok\n', '')
                 .replace('1 passed', '0 passed').replace('4 filtered', '5 filtered'))
        for case, log in {
            'absent': None,
            'empty': '',
            'filtered': empty,
            'other target': CLOCK_LOG.replace('clock-abc123', 'other-abc123'),
            'other test': CLOCK_LOG.replace(gate.CLOCK_TEST, gate.CLOCK_TEST + '_extra'),
            'ignored': CLOCK_LOG.replace(' ... ok', ' ... ignored'),
            'failed': CLOCK_LOG.replace(' ... ok', ' ... FAILED'),
            'wrong count': CLOCK_LOG.replace('1 passed', '2 passed'),
            'failed total': CLOCK_LOG.replace('0 failed', '1 failed'),
            'truncated': CLOCK_LOG.partition('test result:')[0],
            'duplicate': CLOCK_LOG + CLOCK_LOG,
            'contradiction': CLOCK_LOG + 'test other ... FAILED\n',
        }.items():
            with self.subTest(case=case):
                calls, out, error = booking_calls(clock_log=log)
                self.assertIsInstance(error, ValueError, out)
                self.assertIn('clock.log', str(error))
                self.assertIn(gate.CLOCK_TEST, str(error))
                self.assertNotIn('Clock: green', out)
                self.assertEqual(sum(map(gate.is_clock, calls)), 1)

    def test_retry_must_prove_its_own_pass(self):
        calls, out, error = booking_calls(clock_exits=[101, 0], clock_log='')
        self.assertIsInstance(error, ValueError, out)
        self.assertIn('clock-drained.log', str(error))
        self.assertNotIn('then green', out)
        self.assertEqual(sum(map(gate.is_clock, calls)), 2)

    def test_lane_does_not_claim_a_missing_measurement(self):
        calls, out, error = booking_calls(['crates/client/src/x.rs'], lane=True, tests=WORD,
                                          clock_log=None)
        self.assertIsInstance(error, ValueError, out)
        self.assertIn('clock.log', str(error))
        self.assertNotIn('Clock: green', out)
        self.assertEqual(sum(map(gate.is_clock, calls)), 1)


class QuietClock(unittest.TestCase):
    """The pass of 2026-11-15: the client's clock test (a wall-clock ceiling,
    p99 frame 20 ms) broke booking gates 4255 and 4263 this tranche and 4171,
    4179 and 4219 before, each at host load 13.5 to 20.5 on 16 cores — its
    own rule waits only above the cores — and reads p99 14 ms alone at load
    7.5. It ran inside the release step beside the gate's eight test
    threads and beside lanes' gates. A booking gate leaves it out of the
    parallel run and measures it alone, after the release step, under a
    lease of the whole host budget that drains the other leases first.
    Red first: the release step ran it, and nothing came after it."""

    def test_a_booking_gate_runs_the_clock_alone_after_the_release_step(self):
        for kw in ({}, {'scope': 'abc1234'}):
            for isolated in (True, False):
                with self.subTest(kw=kw, isolated=isolated):
                    calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], isolated=isolated, **kw)
                    self.assertIsNone(error, out)
                    names = [gate.step_name(c) for c in calls]
                    self.assertEqual(names[-2:], ['release', 'clock'])
                    release = calls[names.index('release')]
                    self.assertIn(gate.CLOCK_TEST, skips_of(release))
                    if not isolated:
                        self.assertIn('--exact', release[release.index('--'):])
                    clock = calls[-1]
                    self.assertEqual(clock[:2], ['cargo', 'test'])
                    self.assertEqual(clock[clock.index('--test') + 1], 'clock')
                    self.assertEqual(clock[clock.index('--'):], ['--', '--exact', gate.CLOCK_TEST, '--test-threads=1'])
                    # The release step's own readers key on `--release`; the
                    # clock's build is the release profile all the same.
                    self.assertNotIn('--release', clock)
                    self.assertEqual(clock[clock.index('--profile') + 1], 'release')
                    self.assertTrue(out.splitlines()[-4].startswith(f'Gate steps: {len(names)} of {len(names)} ran'))

    def test_the_clock_holds_the_whole_host_budget_and_drains_it(self):
        # Its second attempt, after a red beside load (the pass of 2026-11-16,
        # `ClockBesideLoad`).
        clock = gate.clock_command()
        self.assertEqual(gate.phase_budget(clock, drain=True), (gate.HOST_CPU_SLOTS, gate.HOST_MEMORY_MIB))
        with patch.object(gate.subprocess, 'run') as run:
            gate.run_logged(clock, cwd='.', env={'RON_GATE_RESOURCE_POLICY': '1'}, check=True, drain=True)
        wrapped = run.call_args.args[0]
        self.assertTrue(str(wrapped[1]).endswith('resource_budget.py'), wrapped)
        self.assertEqual(wrapped[wrapped.index('--cpu') + 1], str(gate.HOST_CPU_SLOTS))
        self.assertEqual(wrapped[wrapped.index('--memory-mib') + 1], str(gate.HOST_MEMORY_MIB))
        self.assertIn('--drain', wrapped[:wrapped.index('--', 2)])
        # No other step drains.
        for command in (['cargo', 'clippy'], ['zsh', 'tools/guard.sh', '--built'],
                        ['cargo', 'test', '--release'], gate.merge_pins_command()):
            with patch.object(gate.subprocess, 'run') as run:
                gate.run_logged(command, cwd='.', env={'RON_GATE_RESOURCE_POLICY': '1'}, check=True)
            self.assertNotIn('--drain', run.call_args.args[0], command)

    def test_a_red_clock_fails_the_booking_gate_after_the_release_step(self):
        calls, out, error = booking_calls(fail='clock')
        self.assertIsInstance(error, subprocess.CalledProcessError)
        # Red beside load, then red alone: two attempts, one step (the pass
        # of 2026-11-16).
        self.assertEqual([gate.step_name(c) for c in calls][-3:], ['release', 'clock', 'clock'])
        self.assertIn('Gate steps: 10 of 10 ran', out)

    def test_a_lane_that_leaves_the_client_runs_no_clock(self):
        # A lane that does not touch the client leaves the whole client crate,
        # the clock with it.
        calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], lane=True, tests=WORD, isolated=False)
        self.assertIsNone(error, out)
        names = [gate.step_name(c) for c in calls]
        self.assertNotIn('clock', names)
        self.assertEqual(names[-1], 'release')
        self.assertNotIn(gate.CLOCK_TEST, skips_of(calls[-1]))


class LaneClock(unittest.TestCase):
    """The pass of 2026-11-23: a lane that touches the client ran the clock
    inside its release step, beside its own four test threads and beside the
    other lanes. Two of the tranche's five client lanes landed on a gate that
    exited 1 on it (4581: p99 28.41 ms at host load 24.6, then 27.30 at 15.7;
    4582: 25.84 at 47.1, then 20.68 at 15.4) and argued the red away in
    prose, while the thirteen booking gates of the same tranche, which run it
    after their release step under a two-slot lease, read `Clock: green
    beside load` thirteen times. So a lane runs it the booking gate's way,
    after its release step and under the same small lease; it never drains
    the host, which would stall the booking gate and the other lanes; and a
    red beside load is printed and left to the booking gate, which measures
    the merged tree alone. Red first: the release step ran it, nothing came
    after, and the red was the lane's own.

    Item 5348: a lane's attempt waits for a quiet host as the booking gate's
    first attempt does (30 s, `RON_CLOCK_BOOKING_PROBE=1`), not the 600 s of
    a hand run. Its red is left to the booking gate either way, so the ten
    minutes bought no verdict: item 5344's lane gate waited all 600 s beside
    load 41, read red again and left it (`gates/item-5344/gate-2.log`). Red
    first: the lane passed `0`."""

    def test_a_lane_that_touches_the_client_runs_the_clock_after_its_release_step(self):
        for isolated in (True, False):
            for kw in ({'tests': WORD}, {'whole': True}):
                with self.subTest(isolated=isolated, kw=kw):
                    seen = []
                    calls, out, error = booking_calls(['crates/client/src/x.rs'], lane=True, isolated=isolated,
                                                      seen=seen, clock_exits=[0], **kw)
                    self.assertIsNone(error, out)
                    names = [gate.step_name(c) for c in calls]
                    self.assertEqual(names[-2:], ['release', 'clock'])
                    self.assertIn(gate.CLOCK_TEST, skips_of(release_of(calls)))
                    self.assertEqual(calls[-1], gate.clock_command())
                    self.assertFalse(seen[-1][1].get('drain'))
                    self.assertEqual(seen[-1][1]['env']['RON_CLOCK_BOOKING_PROBE'], '1')
                    self.assertIn('Clock: green beside load\n', out)
                    self.assertIn(f'Gate steps: {len(names)} of {len(names)} ran', out)
                    self.assertTrue(next(l for l in out.splitlines() if l.startswith('Gate steps:'))
                                    .endswith('release, clock)'), out)

    def test_a_lane_s_red_clock_is_printed_and_left_to_the_booking_gate(self):
        seen = []
        calls, out, error = booking_calls(['crates/client/src/x.rs'], lane=True, tests=WORD, seen=seen,
                                          clock_exits=[101])
        # Not the lane's red: the gate goes on and exits as its other steps say.
        self.assertIsNone(error, out)
        clocks = [(c, k) for c, k in seen if gate.step_name(c) == 'clock']
        # One attempt, and it never drains the host from a lane.
        self.assertEqual(len(clocks), 1)
        self.assertFalse(clocks[0][1].get('drain'))
        # The booking probe's short wait: a lane's red has the booking gate's measure as its remedy.
        self.assertEqual(clocks[0][1]['env']['RON_CLOCK_BOOKING_PROBE'], '1')
        self.assertIn('Clock: red beside load (exit 101) — left to the booking gate, which measures it alone',
                      out)
        self.assertNotIn('drained lease', out)

    def test_the_lane_s_policy_says_where_its_clock_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp); (path/'Data').mkdir(); (path/'Data/rules.xml').touch()
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                if gate.step_name(command) == 'release':
                    release_ran(kwargs)
            for touched, said in ((['crates/client/src/x.rs'], 'after the release step'),
                                  (['crates/rondata/src/lobby.rs'], 'left to the booking gate')):
                with self.subTest(touched=touched), contextlib.redirect_stdout(io.StringIO()), \
                        patch.object(gate, 'branch_paths', return_value=touched), \
                        patch.object(gate, 'row_only_edits', return_value=set()):
                    report = path/f'report-{len(touched[0])}'
                    gate.gate(path, report_dir=report, run=run, lane=True, tests=WORD, git=UNMOVED,
                              whole_lock=path/'whole-lane.lock')
                    policy = json.loads((report/'gate-policy.json').read_text())
                    self.assertIn(said, policy['lane']['clock'])

    def test_the_clock_test_is_the_one_its_file_names(self):
        source = (gate.ROOT/'crates/client/tests/clock.rs').read_text()
        self.assertIn(f'fn {gate.CLOCK_TEST}()', source)


class ClockBesideLoad(unittest.TestCase):
    """The pass of 2026-11-16: the drained lease of the whole host waited
    157, 0, 50, 774, 80, 1494, 0 and 1082 s on the eight scoped booking
    gates after 2026-11-15 (4284 to 4159r12c) — 60.6 of their 193.3
    minutes — for a clock that ran about 8 s, and while it waited no lane
    was admitted. Foreign load can only slow a frame, so a green beside
    load is a green: the clock runs first under a small ordinary lease, and
    drains the host only to re-measure a red. Red first: the one attempt
    drained."""

    def test_the_first_attempt_is_a_small_lease_that_does_not_drain(self):
        clock = gate.clock_command()
        self.assertEqual(gate.phase_budget(clock), gate.CLOCK_BESIDE_LOAD)
        self.assertLess(gate.CLOCK_BESIDE_LOAD[0], gate.HOST_CPU_SLOTS)
        self.assertLess(gate.CLOCK_BESIDE_LOAD[1], gate.HOST_MEMORY_MIB)
        with patch.object(gate.subprocess, 'run') as run:
            gate.run_logged(clock, cwd='.', env={'RON_GATE_RESOURCE_POLICY': '1'}, check=True)
        wrapped = run.call_args.args[0]
        head = wrapped[:wrapped.index('--', 2)]
        self.assertNotIn('--drain', head)
        self.assertEqual(head[head.index('--cpu') + 1], str(gate.CLOCK_BESIDE_LOAD[0]))
        self.assertEqual(head[head.index('--memory-mib') + 1], str(gate.CLOCK_BESIDE_LOAD[1]))
        self.assertEqual(wrapped[wrapped.index('--', 2) + 1:], clock)

    def test_the_second_attempt_drains_the_whole_host(self):
        clock = gate.clock_command()
        self.assertEqual(gate.phase_budget(clock, drain=True), (gate.HOST_CPU_SLOTS, gate.HOST_MEMORY_MIB))
        with patch.object(gate.subprocess, 'run') as run:
            gate.run_logged(clock, cwd='.', env={'RON_GATE_RESOURCE_POLICY': '1'}, check=True, drain=True)
        wrapped = run.call_args.args[0]
        head = wrapped[:wrapped.index('--', 2)]
        self.assertIn('--drain', head)
        self.assertEqual(head[head.index('--cpu') + 1], str(gate.HOST_CPU_SLOTS))
        self.assertEqual(head[head.index('--memory-mib') + 1], str(gate.HOST_MEMORY_MIB))

    def test_a_green_beside_load_runs_no_second_attempt(self):
        seen = []
        calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], seen=seen, clock_exits=[0])
        self.assertIsNone(error, out)
        clocks = [(c, k) for c, k in seen if gate.step_name(c) == 'clock']
        self.assertEqual(len(clocks), 1)
        self.assertFalse(clocks[0][1].get('drain'))
        self.assertIn('Clock: green beside load\n', out)
        self.assertEqual(clocks[0][1]['env']['RON_CLOCK_BOOKING_PROBE'], '1')
        self.assertNotIn('drained lease', out)
        # One step, one minute entry, however many attempts.
        self.assertIn(', clock ', next(l for l in out.splitlines() if l.startswith('Gate minutes:')))
        self.assertIn('Gate steps: 10 of 10 ran', out)

    def test_a_red_beside_load_is_measured_once_more_under_the_drained_lease(self):
        for second, verdict in ((0, 'green'), (101, 'red')):
            with self.subTest(second=second):
                seen = []
                calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], seen=seen,
                                                  clock_exits=[101, second])
                clocks = [(c, k) for c, k in seen if gate.step_name(c) == 'clock']
                self.assertEqual(len(clocks), 2)
                self.assertEqual([c for c, _ in clocks], [gate.clock_command()] * 2)
                self.assertFalse(clocks[0][1].get('drain'))
                self.assertIs(clocks[1][1].get('drain'), True)
                self.assertEqual([k['env']['RON_CLOCK_BOOKING_PROBE'] for _, k in clocks], ['1', '0'])
                # Each attempt keeps its own log.
                self.assertNotEqual(clocks[0][1]['log'], clocks[1][1]['log'])
                self.assertIn(f'Clock: red beside load (exit 101), then {verdict} alone under the drained '
                              'lease\n', out)
                # The second exit is the step's.
                if second:
                    self.assertIsInstance(error, subprocess.CalledProcessError)
                    self.assertEqual(error.returncode, 101)
                else:
                    self.assertIsNone(error, out)
                self.assertIn('Gate steps: 10 of 10 ran', out)
                minutes = next(l for l in out.splitlines() if l.startswith('Gate minutes:'))
                self.assertEqual(minutes.count('clock'), 1, minutes)

    def test_a_scoped_booking_gate_leaves_an_unmeasured_drained_clock_to_the_whole_gate(self):
        # The pass of 2026-12-20, second: `gate-book-5403` read p99 24.36 ms
        # at load 48.79, drained, waited 225 s for 15.95 on 16 cores and read
        # 25.17 ms as the session ended at 16.52, over its cores by the
        # test's own predicate; the gate went red on the host and the
        # tranche went on past it on the driver's reading. The test now
        # says `unmeasured` there, a scoped gate leaves it to the next whole
        # gate in one line, and a whole gate stays red.
        unmeasured = ("the host was over its cores as the second session ended: 16.52 on 16 cores; "
                      "unmeasured, re-run (which says nothing about the client)\n")
        twice = 'the clock breaks its ceilings twice running (render::clock::CLOCK): first …; then …\n'
        for scope, red_log, left in (('HEAD', unmeasured, True), ('HEAD', twice, False), (None, unmeasured, False),
                                     ('HEAD', twice + unmeasured, False)):
            with self.subTest(scope=scope, red_log=red_log):
                kw = {'scope': scope} if scope else {}
                calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], clock_exits=[101, 101],
                                                  clock_red_log=red_log, **kw)
                if left:
                    self.assertIsNone(error, out)
                    self.assertIn('Clock: red beside load (exit 101), then unmeasured under the drained lease', out)
                    self.assertIn('left to the next whole gate', out)
                    self.assertNotIn('then red alone', out)
                else:
                    self.assertIsInstance(error, subprocess.CalledProcessError, out)
                    self.assertIn('Clock: red beside load (exit 101), then red alone under the drained lease\n', out)
                    self.assertNotIn('left to the next whole gate', out)
                self.assertIn('Gate steps: 10 of 10 ran', out)

    def test_the_policy_names_both_leases_in_order(self):
        # The policy file is written before the first step; the clock reads
        # it from beside its own log.
        policies = []
        class Seen(list):
            def append(self, call):
                if gate.step_name(call[0]) == 'clock':
                    policies.append(json.loads((Path(call[1]['log']).parent/'gate-policy.json').read_text()))
                super().append(call)
        calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], seen=Seen(), clock_exits=[0])
        self.assertIsNone(error, out)
        booking = policies[0]['booking']
        self.assertEqual(booking['quiet_clock'], gate.CLOCK_TEST)
        self.assertEqual(booking['clock_beside_load_lease'],
                         {'cpu': gate.CLOCK_BESIDE_LOAD[0], 'memory_mib': gate.CLOCK_BESIDE_LOAD[1], 'drain': False})
        self.assertEqual(booking['quiet_clock_lease'],
                         {'cpu': gate.HOST_CPU_SLOTS, 'memory_mib': gate.HOST_MEMORY_MIB, 'drain': True,
                          'when': 'only after a red beside load'})


class MergePinsHoldTheOpenRows(unittest.TestCase):
    """The pass of 2026-12-20, second: item 5434 pinned row 29's parting at
    14,346 on its tree and item 5431 scored the rows as pinned on a tree
    before it; the two merged read 14,401, and `gate-book-5431` found the pin
    red 24.5 minutes into its release step. No path both lanes touched says
    so: a row's parting moves on any sim path. Each open row's score test is
    a merge pin (23.9 and 12.6 s by `TIMINGS`), and the queue's row items
    name which rows are open."""

    def test_a_row_item_s_title_names_its_score_test(self):
        queue = ("5444. **Parity held out, thirty-third: row 29 from 14,573, units past the ranges** (a rules\n"
                 "5424. **Parity held out, thirty-fourth: row 42 from 5,349, a group** (a rules item\n"
                 "5425. **Parity held out, thirty-fifth: eight swept values to 24,000** (a rules item, whole\n"
                 "5443. **Value sweep: `STARTING_TOWN` 0** (a rules item\n")
        self.assertEqual(gate.open_row_pins(queue),
                         ['the_thirty_third_held_out_games_score_as_pinned_row_29',
                          'the_thirty_fourth_held_out_games_score_as_pinned_row_42'])

    def test_every_open_row_in_the_queue_is_a_merge_pin(self):
        queue = (Path(gate.__file__).resolve().parent.parent / 'docs' / 'QUEUE.md').read_text()
        self.assertEqual(gate.unpinned_rows(queue), [],
                         'an open row item whose score test is no merge pin: add it to MERGE_PINS')

    def test_every_row_s_merge_pin_is_an_open_row_in_the_queue(self):
        # Row 1169 closed at item 5464 and row 1059 at 5469, and both stood
        # as merge pins at the tip: the guard above reads one way only.
        queue = (Path(gate.__file__).resolve().parent.parent / 'docs' / 'QUEUE.md').read_text()
        self.assertEqual(gate.closed_row_pins(queue), [],
                         'a row no queue item holds open: its score test leaves MERGE_PINS with its item')

    def test_a_closed_row_s_pin_is_named_and_an_open_one_s_and_a_family_s_are_not(self):
        pins = ('diff::floors::', 'held_out_line_reads_as_pinned',
                'the_thirty_third_held_out_games_score_as_pinned_row_29',
                'the_thirty_fourth_held_out_games_score_as_pinned_row_42')
        queue = "5444. **Parity held out, thirty-third: row 29 from 14,573, units past the ranges** (a rules\n"
        self.assertEqual(gate.closed_row_pins(queue, pins),
                         ['the_thirty_fourth_held_out_games_score_as_pinned_row_42'])

    def test_a_row_is_its_pin_s_whole_name_and_never_a_part_of_it(self):
        # Row 1059's name begins with row 10's, so while each side asked
        # `row in pin` the closed pin hid behind the open row, and the open
        # row read as pinned (the pass of 2026-12-21, third).
        queue = "5444. **Parity held out, thirty-third: row 10 from 14,573** (a rules item\n"
        ten = 'the_thirty_third_held_out_games_score_as_pinned_row_10'
        long = 'the_thirty_third_held_out_games_score_as_pinned_row_1059'
        self.assertEqual(gate.closed_row_pins(queue, (long,)), [long])
        self.assertEqual(gate.unpinned_rows(queue, (long,)), [ten])
        # A pin is a libtest filter: the bare name, or its module's path before it.
        for pin in (ten, f'diff::held_out::tests::{ten}'):
            self.assertEqual(gate.closed_row_pins(queue, (pin,)), [])
            self.assertEqual(gate.unpinned_rows(queue, (pin, long)), [])


class MergePinEvidence(unittest.TestCase):
    def test_each_filter_needs_a_passing_name_even_when_the_other_filters_ran(self):
        for missing in gate.MERGE_PINS:
            others = [name for name in gate.MERGE_PINS if name != missing]
            with self.subTest(missing=missing):
                calls, out, error = booking_calls(merge_log=merge_pins_log(others))
                self.assertIsInstance(error, ValueError)
                self.assertIn(missing, str(error))
                self.assertEqual(gate.step_name(calls[-1]), 'merge pins')
                self.assertIn('not reached: release, clock', out)

    def test_incomplete_or_contradictory_results_stop_before_release(self):
        pins = gate.MERGE_PINS
        good = merge_pins_log(pins)
        for case, log in {
            'missing': None,
            'empty selection': merge_pins_log([]),
            'only ignored': merge_pins_log(pins[1:], pins[:1]),
            'duplicate': merge_pins_log(pins + pins[:1]),
            'unexpected': merge_pins_log(pins + ('unselected',)),
            'wrong target': good.replace('rondata-', 'sim-'),
            'same crate binary': good.replace('src/lib.rs', 'src/bin/rondata.rs'),
            'unfinished': good.replace('test result:', 'test diff::floors::late has been running '
                                                         'for over 60 seconds\n\ntest result:'),
            'wrong count': good.replace(f'{len(pins)} passed', '1 passed'),
            'wrong selection': good.replace(f'running {len(pins)} tests', 'running 0 tests'),
            'wrong verdict': good.replace('result: ok', 'result: FAILED'),
            'failure': good.replace(' ... ok', ' ... FAILED', 1),
            'truncated': good.partition('test result:')[0],
            'two results': good + good,
        }.items():
            with self.subTest(case=case):
                calls, _, error = booking_calls(merge_log=log)
                self.assertIsInstance(error, ValueError)
                self.assertIn('merge-pins.log', str(error))
                self.assertEqual(gate.step_name(calls[-1]), 'merge pins')

    def test_one_test_can_answer_two_substrings_and_a_group_can_have_ignored_tests(self):
        pins = ('alpha::', 'first', 'beta::')
        log = merge_pins_log(['beta::second', 'alpha::first', 'alpha::third'], ['beta::manual'])
        log = log.replace('test beta::second ... ok', 'test beta::second has been running for over 60 seconds\n'
                                                     'test beta::second ... ok')
        with patch.object(gate, 'MERGE_PINS', pins):
            calls, out, error = booking_calls(merge_log=log)
        self.assertIsNone(error, out)
        self.assertEqual(gate.step_name(calls[-1]), 'clock')

    def test_a_broken_log_cannot_mask_a_killed_child(self):
        with tempfile.TemporaryDirectory() as tmp:
            def run(command, **kwargs):
                Path(kwargs['log']).write_text('running 1 test\n')
                raise subprocess.CalledProcessError(137, command)
            with patch.object(gate, 'summarize_tests', side_effect=OSError('unreadable')), \
                    self.assertRaises(subprocess.CalledProcessError) as caught:
                gate._run_steps([gate.merge_pins_command()], run=run, env={}, report_dir=Path(tmp),
                                audit_dir=Path(tmp), require_fixtures=True, reached=[])
            self.assertEqual(caught.exception.returncode, 137)


class MergePins(unittest.TestCase):
    """The pass of 2026-11-15: docs/LOOP.md told the driver to run the pins a
    merge moves before the gate, in prose, and two booking gates of the
    tranche went red after 10.2 and 10.9 release minutes on the census pin
    (gate-4159r12) and the packet census (gate-4272) — as gate-4205 (19.8
    minutes, a floors literal), 4205b (the packet census and the transfer
    pin) and 4208 (the ages pin) had before. A booking gate runs those pins
    as the first act of its release step and stops there, naming the test.
    Red first: no such step."""

    def test_a_booking_gate_runs_the_merge_pins_right_before_the_release_step(self):
        for kw in ({}, {'scope': 'abc1234'}):
            with self.subTest(kw=kw):
                calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], **kw)
                self.assertIsNone(error, out)
                names = [gate.step_name(c) for c in calls]
                self.assertEqual(names[names.index('guard'):], ['guard', 'merge pins', 'release', 'clock'])
                pins = calls[names.index('merge pins')]
                self.assertEqual(pins, gate.merge_pins_command())
                self.assertEqual(pins[pins.index('--') + 1:-1], list(gate.MERGE_PINS))
                self.assertNotIn('--exact', pins)
                self.assertNotIn('--release', pins)
                # They run again in the release step: nothing skips a pin.
                release = calls[names.index('release')]
                for pin in gate.MERGE_PINS:
                    self.assertFalse(any(pin in s for s in skips_of(release)), pin)
        # An unwidened scope keeps its selection (the timed pins over its
        # second are skipped there, as before) and runs the merge pins first.
        calls, out, error = booking_calls(['docs/AI.md'], scope='abc1234')
        self.assertIsNone(error, out)
        names = [gate.step_name(c) for c in calls]
        self.assertEqual(names[names.index('guard'):], ['guard', 'merge pins', 'release', 'clock'])
        self.assertIn('census::tests::the_census_s_simulation_share_is_pinned', skips_of(calls[names.index('release')]))

    def test_a_red_merge_pin_stops_the_gate_before_the_release_step_and_names_it(self):
        red = ('     Running unittests src/lib.rs (target/release/deps/rondata-3d4e5f)\n\nrunning 52 tests\n'
               'test census::tests::the_census_s_simulation_share_is_pinned ... FAILED\n'
               'test diff::floors::tests::the_pinned_shape_is_the_tree_s ... ok\n\n'
               'test result: FAILED. 51 passed; 1 failed; 0 ignored; 0 measured; 2400 filtered out\n')
        calls, out, error = booking_calls(release_log=red, fail='merge pins')
        self.assertIsInstance(error, subprocess.CalledProcessError)
        self.assertEqual([gate.step_name(c) for c in calls][-1], 'merge pins')
        self.assertIn('\nMerge pins: red on rondata::census::tests::the_census_s_simulation_share_is_pinned: the release step '
                      'beside them is stopped for it, or never began\n', '\n' + out)
        for log, said in ('/no/such/log', 'exit 137, no test named'), (Path(__file__).parent, 'exit 137, no test named'):
            self.assertEqual(gate.merge_pins_line(log, 137),
                             f'Merge pins: {said}: the release step beside them is stopped for it, or never began')
        with patch.object(gate, 'summarize_tests', side_effect=OSError('unreadable')):
            self.assertEqual(gate.merge_pins_line(__file__, 137), f'Merge pins: exit 137, cannot read {__file__}: unreadable: '
                             'the release step beside them is stopped for it, or never began')
        self.assertIn('not reached: release, clock', out)

    def test_a_lane_gate_runs_no_merge_pins(self):
        calls, out, error = booking_calls(['crates/rondata/src/lobby.rs'], lane=True, tests=WORD, isolated=False)
        self.assertIsNone(error, out)
        self.assertNotIn('merge pins', [gate.step_name(c) for c in calls])

    def test_each_pin_matches_a_live_rondata_test_and_the_list_costs_under_two_minutes(self):
        rondata = gate.crate_tests()['rondata']
        timed = dict((name, seconds) for seconds, name in gate._timed_rows(gate.TIMINGS.read_text()))
        total = 0.0
        for pin in gate.MERGE_PINS:
            live = [n for n, ignored in rondata.items() if pin in n and not ignored]
            self.assertTrue(live, pin)
            total += sum(timed.get(n, 0.0) for n in live)
        self.assertLess(total, 120.0)
        self.assertIn('census::tests::the_census_s_simulation_share_is_pinned', gate.MERGE_PINS)
        self.assertIn('diff::checksum_lines::packets::every_packet_is_wired_to_its_game_or_named', gate.MERGE_PINS)


class SplitFilter(unittest.TestCase):
    """Item 4281: a docs-only lane left both the sim and the client crates to
    the booking gate, and its filters `ground::` and `roads::` matched tests
    in both and nowhere else; the gate dropped a filter whose every match lay
    in ONE left crate, so it refused these as unmatched and exited 2. Red
    first: a filter split across two left crates was kept."""

    CRATES = {'sim': {'ground::tests::a': False, 'roads::tests::a': False, 'lobby::tests::s': False},
              'client': {'ground::tests::b': False, 'roads::tests::b': False, 'lobby::tests::c': False},
              'rondata': {'lobby::tests::r': False, WORD[0]: False}, 'fixed': {}}

    GREEN = GREEN_LOG + 'test lobby::tests::r ... ok\n'

    def lane(self, touched, tests):
        with patch.object(gate, 'crate_tests', return_value=self.CRATES):
            calls, out, error = booking_calls(touched, lane=True, tests=tests, isolated=False,
                                              release_log=self.GREEN)
        return calls, out, error

    def test_a_filter_split_across_two_left_crates_is_dropped_and_named(self):
        calls, out, error = self.lane(['docs/ROADS.md'], ['ground::', 'roads::', 'lobby::'] + WORD)
        self.assertIsNone(error, out)
        for t in ('ground::', 'roads::'):
            self.assertIn(f'Lane filter dropped: {t} — every match is in crates/sim and crates/client, which '
                          'this lane left to the booking gate (Loop 3823, DECISIONS 132 §6)\n', out)
        # `lobby::` matches the data crate too, which runs: kept.
        self.assertNotIn('Lane filter dropped: lobby::', out)
        self.assertIn("the word's: lobby::, " + WORD[0], out)

    def test_a_filter_with_a_match_in_a_crate_that_runs_is_kept(self):
        # The lane touches the client: only the sim crate is left, and a
        # filter with client matches is kept (and is red here, for the
        # fixture's log runs no client test).
        calls, out, error = self.lane(['crates/client/src/x.rs'], ['ground::'] + WORD)
        self.assertNotIn('Lane filter dropped: ground::', out)
        self.assertIsInstance(error, ValueError)
        self.assertIn('ground::', str(error))

    def test_the_one_crate_clauses_are_unchanged(self):
        crates = {'sim': {'map_lakes::a': False}, 'client': {'clock::b': False}, 'rondata': {WORD[0]: False}}
        with patch.object(gate, 'crate_tests', return_value=crates):
            calls, out, error = booking_calls(['docs/X.md'], lane=True, tests=['map_lakes', 'clock::'] + WORD,
                                              isolated=False)
        self.assertIsNone(error, out)
        self.assertIn('Lane filter dropped: map_lakes — every match is in crates/sim, which this lane left to '
                      'the booking gate (Loop 3823)\n', out)
        self.assertIn('Lane filter dropped: clock:: — every match is in crates/client, which this lane left to '
                      'the booking gate (DECISIONS 132 §6)\n', out)


class DiffOwesOnALane(unittest.TestCase):
    """The tranche of 2026-12-23: item 5530 reworded one string of
    `crates/rondata/src/input.rs`, the client's `driven::effects` pins it,
    and the lane's gate left the client crate whole. `gate-5530-5555-5558`
    was red on it after 24 minutes."""

    INPUT = 'crates/rondata/src/input.rs'
    CRATES = {'client': {'driven::effects::every_minted_kind_is_asked_for_its_effect': False,
                         'driven::grid::the_strip': False, gate.CLOCK_TEST: False, 'shared::a': False},
              'rondata': {WORD[0]: False, 'shared::a': False}, 'sim': {'ai::a': False}}
    LOG = 'test driven::effects::every_minted_kind_is_asked_for_its_effect ... ok\n' + GREEN_LOG

    def lane(self, touched, tests=tuple(WORD), log=None, **kw):
        kw.setdefault('isolated', False)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp); (path/'Data').mkdir(); (path/'Data/rules.xml').touch()
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs, log=log or self.LOG)
            out = io.StringIO()
            with contextlib.redirect_stdout(out), \
                    patch.object(gate, 'branch_paths', return_value=touched), \
                    patch.object(gate, 'row_only_edits', return_value=set()), \
                    patch.object(gate, 'game_end_moves', return_value=[]), \
                    patch.object(gate, 'crate_tests', return_value=self.CRATES):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED, lane=True,
                          tests=list(tests), whole_lock=path/'whole-lane.lock', **kw)
            policy = json.loads((path/'report/gate-policy.json').read_text())
        return calls, policy, out.getvalue()

    def test_a_path_s_owed_filter_joins_the_word_and_its_crate_runs_that_alone(self):
        for isolated in (False, True):
            with self.subTest(isolated=isolated):
                calls, policy, out = self.lane([self.INPUT, 'docs/RECGAME.md'], isolated=isolated)
                command = release_of(calls)
                self.assertIn('Diff owes: driven::effects (crates/rondata/src/input.rs)\n', out)
                self.assertEqual(policy['lane']['tests'], [*WORD, 'driven::effects'])
                self.assertEqual(policy['lane']['owes'], {'driven::effects': [self.INPUT]})
                self.assertEqual(left_packages(command), ['sim'])
                skipped = skips_of(command)
                self.assertNotIn('driven::effects::every_minted_kind_is_asked_for_its_effect', skipped)
                self.assertIn('driven::grid::the_strip', skipped)
                self.assertIn(gate.CLOCK_TEST, skipped)
                # A name another crate's tests bear too is skipped in neither.
                self.assertNotIn('shared::a', skipped)
                self.assertFalse(any(gate.is_clock(c) for c in calls), 'the clock stays the booking gate\'s')
                self.assertEqual(policy['lane']['client_crate'], 'driven::effects alone, the rest left to the booking gate')
                self.assertNotIn('Lane filter dropped', out)

    def test_an_owed_filter_that_is_red_or_never_ran_is_the_lane_s_red(self):
        with self.assertRaises(Exception) as raised:
            self.lane([self.INPUT], log=GREEN_LOG)
        self.assertIn('driven::effects', str(raised.exception))

    def test_a_branch_that_touches_no_such_path_owes_nothing(self):
        for touched in (['crates/rondata/src/lobby.rs'], None):
            calls, policy, out = self.lane(touched, log=GREEN_LOG)
            self.assertNotIn('Diff owes:', out)
            self.assertEqual(policy['lane']['owes'], {})
            self.assertEqual(policy['lane']['tests'], WORD)
        self.assertEqual(gate.diff_owes([self.INPUT], ['driven::effects']), {}, 'the word names it already')

    def test_a_lane_that_keeps_the_client_runs_it_whole(self):
        calls, policy, out = self.lane([self.INPUT, 'crates/client/src/driven.rs'])
        self.assertIn('Diff owes: driven::effects', out)
        self.assertNotIn('driven::grid::the_strip', skips_of(release_of(calls)))
        self.assertEqual(policy['lane']['client_crate'], 'run')

    def test_a_filed_trace_owes_the_map_generation(self):
        # gate-5568: a held-out take's trace filed under a map's word turned
        # six `mapgen::tests::great_lakes_s_*` red, named by no lane's brief.
        self.assertEqual(gate.diff_owes(['docs/RUNS.md', 'docs/RECGAME.md'], WORD),
                         {'mapgen::tests': ['docs/RUNS.md']})

    def test_a_row_of_the_marked_tests_owes_each_library_that_is_held_to_them(self):
        # gate-5782: `harness_tests::…` for `tests::…`, exit 102, in a binary its lane never started.
        owed = gate.diff_owes(['docs/audit/reads/always.tsv'], WORD)
        live = gate.crate_tests()
        ran = {crate for crate, names in live.items() for f in owed if any(f in n for n in names)}
        self.assertLessEqual({'sim', 'client'}, ran)

    # A list no row of a table can hold a lane to, and why.
    NO_LANE = {'lib-rondata': 'its timed tests are the whole suite: 3,669 of 3,896 are left by a lane\'s budget',
               'bin-walk': 'judged where the gate walks ahead of the tests, and only by the games whose rows do not stand'}

    def binary_of(self, name):
        """`(crate, the names of the binary's tests or None where all are its crate's)` of a list's file name."""
        import brief
        kind, target = name.split('-', 1)
        for source in gate.ROOT.glob(f"crates/*/{dict(test='tests', bin='src/bin').get(kind, 'none')}/{target}.rs"):
            return source.relative_to(gate.ROOT).parts[1], set(brief.file_tests(source.read_text(), []))
        return target, None

    def test_a_branch_that_moves_a_binary_s_list_runs_that_binary_s_tests(self):
        # `reads.settle` asks a list of what the tests that ran did read, so a line taken out of one is judged by
        # those tests or by none. One short test is the wrong debt here, as it is not for `always.tsv`: `gone` asks
        # that list of every test the binary has (the pass of 2026-12-30, fifty-sixth, D6).
        timed = {line.split('\t')[1] for line in gate.TIMINGS.read_text().splitlines() if '\t' in line and line[0] != '#'}
        live, lists = gate.crate_tests(), sorted((gate.ROOT / 'docs/audit/reads').glob('*.tsv'))
        self.assertGreater(len(lists), 15)
        unheld = set()
        for path in lists:
            name, touched = path.stem, [str(path.relative_to(gate.ROOT))]
            if name == 'always':
                continue
            with self.subTest(name):
                crate, own = self.binary_of(name)
                self.assertIn(crate, live)
                left = {'sim': gate.sim_crate_left, 'client': gate.client_crate_left}
                for other, is_left in left.items():
                    self.assertEqual(is_left(touched, lane=True, whole=False), other != crate, f'{other} left')
                owed = gate.diff_owes(touched, WORD)
                skipped = [n for n, ignored in live[crate].items() if not ignored and n in timed
                           and (own is None or n in own) and not any(f in n for f in owed)]
                if skipped or name == 'bin-walk':
                    unheld.add(name)
        self.assertEqual(unheld, set(self.NO_LANE))

    def test_a_lane_on_a_list_alone_keeps_its_crate_and_leaves_the_other(self):
        for name, left in (('lib-sim', ['client']), ('test-sweep_a_f', ['client']), ('bin-client', ['sim']),
                           ('test-app', ['sim']), ('test-clock', ['sim']), ('lib-render', ['client', 'sim'])):
            with self.subTest(name):
                calls, policy, out = self.lane([f'docs/audit/reads/{name}.tsv'], log=GREEN_LOG)
                self.assertEqual(sorted(left_packages(release_of(calls))), left)
                self.assertNotIn('Diff owes:', out)
                self.assertNotIn('ai::a', skips_of(release_of(calls)))
                self.assertNotIn('driven::grid::the_strip', skips_of(release_of(calls)))
                self.assertIn("the branch moves the gate's own", out)

    def test_every_row_names_a_path_and_a_test_that_stand(self):
        live = gate.crate_tests()
        for path, filters in gate.DIFF_OWES.items():
            self.assertTrue((gate.ROOT / path).exists(), path)
            for f in filters:
                self.assertTrue(any(f in n and not ignored for names in live.values()
                                    for n, ignored in names.items()), f)


class GameEndOnALane(unittest.TestCase):
    """DECISIONS 197 §2 (item 5363): a lane's gate runs `game_end::` only
    where its branch can move the pins; the booking gate runs it always."""

    WHOLE_ROW = ('@@ -1534,24 +1534,17 @@\n'
                 '-            agreed: [\n'
                 '+            agreed: [17788; 12],\n'
                 '+            first: &[],\n')
    MOVED_ROW = ('@@ -1534,4 +1534,4 @@\n'
                 '-            agreed: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],\n'
                 '+            agreed: [2, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],\n'
                 '+            first: &[("units", (16311, Some(1), 2))],\n'
                 '+            over: None,\n')
    # A row taken whole as live modules write it (item 5367, the review of
    # 5363): rustfmt's multi-line `agreed`, so `first: &[],` alone matches.
    WHOLE_ROW_WRAPPED = ('@@ -1429,4 +1429,4 @@\n'
                         '-                17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788,\n'
                         '-                17788, 16311,\n'
                         '+                17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788, 17788,\n'
                         '+                17788, 17788,\n'
                         '-            first: &[("units", (16311, Some(1), 2))],\n'
                         '+            first: &[],\n')
    # A row whose game no longer ends on the tick in ours.
    OVER_GONE = ('@@ -1497,1 +1497,1 @@\n'
                 '-            over: Some(6061),\n'
                 '+            over: None,\n')

    @staticmethod
    def git(diffs, fail=False, shows=None):
        def run(args, **kwargs):
            if args[:2] == ['git', 'merge-base']:
                if fail:
                    raise subprocess.CalledProcessError(128, args)
                return SimpleNamespace(stdout='f0rk\n', returncode=0)
            if args[:3] == ['git', 'diff', '-U0']:
                return SimpleNamespace(stdout=diffs.get(args[-1], ''), returncode=0)
            if args[:2] == ['git', 'show']:
                text = (shows or {}).get(args[2])
                if text is None:
                    raise subprocess.CalledProcessError(128, args)
                return SimpleNamespace(stdout=text, returncode=0)
            raise AssertionError(f'unexpected git: {args}')
        return run

    # Two row entries as a battery's scores array writes them (item 5375):
    # row 19 is a game the original closes (`last: Some`), row 14 is not.
    @staticmethod
    def module(row19_first, row14_first='&[]'):
        return ('pub(crate) const SCORES: [Option<FirstScore>; 2] = [\n'
                '    // run2527: row 14\n'
                '    Some(FirstScore {\n'
                '        last: None,\n'
                f'        found: Score {{ first: {row14_first}, over: None }},\n'
                '    }),\n'
                '    // run2528: row 19\n'
                '    Some(FirstScore {\n'
                '        last: Some(23759),\n'
                f'        found: Score {{ first: {row19_first}, over: None }},\n'
                '    }),\n'
                '];\n'
                '// run9999: row 1 is prose after the array, not an entry\n')

    def test_a_moved_row_the_original_closes_keeps_it(self):
        # `gate-book-5360`: row 19's lane moved its first parting 0 -> 1 and its
        # game no longer ended in ours, with no line `ROW_ENDS` matches.
        held = 'crates/rondata/src/diff/held_thirty_second.rs'
        before = self.module('&[("units", (0, Some(1), 2))]')
        after = self.module('&[("units", (1, Some(1), 2))]')
        shows = {f'f0rk:{held}': before, f'HEAD:{held}': after}
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: self.MOVED_ROW}, shows=shows)), [held])
        self.assertEqual(gate.closed_rows_moved('f0rk', held, run=self.git({}, shows=shows)), ['2528'])
        # The same move on row 14, whose game the original never closes: left.
        moved_14 = {f'f0rk:{held}': before, f'HEAD:{held}': self.module('&[("units", (0, Some(1), 2))]', '&[("x", (5, None, 1))]')}
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: self.MOVED_ROW}, shows=moved_14)), [])
        # A new module (no fork side) declaring a closed row keeps it; one that
        # cannot be shown on either side moves no entry.
        self.assertEqual(gate.closed_rows_moved('f0rk', held, run=self.git({}, shows={f'HEAD:{held}': after})), ['2528'])
        self.assertEqual(gate.closed_rows_moved('f0rk', held, run=self.git({})), [])
        self.assertEqual(list(gate.row_entries(after)), ['2527', '2528'])

    # `held_out.rs`'s shape (the review of item 5375): the marker on two lines,
    # a bare `// runNNNN` then `// row R, …`, over the first battery's rows.
    @staticmethod
    def held_out_module(units_first):
        return ('pub(crate) const SCORES: [Option<FirstScore>; 2] = [\n'
                '    // run1701\n'
                '    // row 20, New World (seed 12345), as found 2026-11-19: ten lines whole;\n'
                '    // units 5,073 of 6,001, first parting state 3694.\n'
                '    Some(FirstScore {\n'
                '        last: None,\n'
                '        found: Score { first: &[("units", (3694, Some(1), 2))], over: None },\n'
                '    }),\n'
                '    // run1702\n'
                '    // row 40, East Indies at Medieval (seed 12345), as found 2026-11-19: the\n'
                '    // original ended the game itself on 4973.\n'
                '    Some(FirstScore {\n'
                '        last: Some(4973),\n'
                f'        found: Score {{ first: &[("units", ({units_first}, Some(2347968956), 4143655355))], over: None }},\n'
                '    }),\n'
                '];\n'
                '// run1703\n'
                'const NOT_A_ROW: usize = 0; // a bare run line with no `// row` under it\n')

    def test_held_out_s_two_line_marker_is_read(self):
        # The reader's probe: run1702's units first parting 1858 -> 1859, a row
        # the original closes on 4973, must keep `game_end::` as 5360's did.
        held = 'crates/rondata/src/diff/held_out.rs'
        shows = {f'f0rk:{held}': self.held_out_module(1858), f'HEAD:{held}': self.held_out_module(1859)}
        self.assertEqual(list(gate.row_entries(self.held_out_module(1858))), ['1701', '1702'])
        self.assertEqual(gate.closed_rows_moved('f0rk', held, run=self.git({}, shows=shows)), ['1702'])
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: self.MOVED_ROW}, shows=shows)), [held])

    def test_a_row_taken_whole_or_game_end_rs_keeps_it_and_a_moved_row_does_not(self):
        held = 'crates/rondata/src/diff/held_thirtieth.rs'
        sim = 'crates/sim/src/combat/fight/delivery.rs'
        self.assertEqual(gate.game_end_moves('base', [held, sim], run=self.git({held: self.WHOLE_ROW})), [held])
        self.assertEqual(gate.game_end_moves('base', [held, sim], run=self.git({held: self.MOVED_ROW})), [])
        self.assertEqual(gate.game_end_moves('base', [gate.GAME_END_SOURCE, sim], run=self.git({})),
                         [gate.GAME_END_SOURCE])
        over = '+        over: Some(11514),\n'
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: over})), [held])
        # Item 5367 (the review of 5363): the wrapped whole row, an `over` gone,
        # and a `last` added or gone (the closed rows' denominator) keep it.
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: self.WHOLE_ROW_WRAPPED})),
                         [held])
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: self.OVER_GONE})), [held])
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: '+        last: Some(12135),\n'})),
                         [held])
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: '-        last: Some(12135),\n'})),
                         [held])
        # A removed `first: &[]` is a row that parts again: the pins it moves
        # are the battery's, and its score test is the lane's own filter.
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({held: '-            first: &[],\n'})), [])
        # The safe side: a fork that cannot be read keeps it.
        self.assertEqual(gate.game_end_moves('base', [held], run=self.git({}, fail=True)), [held])
        # A branch that cannot be read keeps it too (item 5367).
        self.assertEqual(gate.game_end_moves('base', None, run=self.git({})), [gate.UNREAD_BRANCH])
        self.assertIn('kept — the branch cannot be read', gate.game_end_line([gate.UNREAD_BRANCH]))
        self.assertEqual(gate.game_end_moves('base', ['tools/brief.py'], run=self.git({})), [])

    PINS = 'diff::game_end::tests::the_ends_pins_are_the_closed_rows'
    LOG = ('test diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours ... ok\n'
           'test diff::held_all::thirtieth::the_rows_end_as_the_original_s_games_do ... ok\n'
           + GREEN_LOG)

    def lane(self, game_end, tests=tuple(WORD), **kw):
        kw.setdefault('isolated', False)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp); (path/'Data').mkdir(); (path/'Data/rules.xml').touch()
            kw.setdefault('whole_lock', path/'whole-lane.lock')
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs, log=self.LOG)
            out = io.StringIO()
            with contextlib.redirect_stdout(out), \
                    patch.object(gate, 'branch_paths', return_value=['crates/rondata/src/diff/held_thirtieth.rs']), \
                    patch.object(gate, 'row_only_edits', return_value=set()), \
                    patch.object(gate, 'game_end_moves', return_value=game_end):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED, lane=True,
                          tests=list(tests), no_widen=True, **kw)
            policy = json.loads((path/'report/gate-policy.json').read_text())
        return skips_of(release_of(calls)), policy, out.getvalue()

    def test_a_lane_keeps_game_end_only_where_its_branch_can_move_it(self):
        name = 'diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours'
        skipped, policy, out = self.lane([])
        self.assertIn(name, skipped)
        self.assertNotIn('game_end::', policy['lane']['tests'])
        self.assertEqual(policy['lane']['game_end'], [])
        self.assertIn('Lane game end: game_end:: left to the booking gate', out)
        held = ['crates/rondata/src/diff/held_thirtieth.rs']
        skipped, policy, out = self.lane(held)
        # The filter the gate keeps runs the pins and the readers; the old walk of
        # every closed game is the whole gates' (DECISIONS 226).
        self.assertIn(name, skipped)
        self.assertNotIn(self.PINS, skipped)
        self.assertIn('game_end::', policy['lane']['tests'])
        # The battery's ends are read from its rows too (item 5768), and no other's.
        self.assertIn('diff::held_all::thirtieth::', policy['lane']['tests'])
        self.assertNotIn('diff::held_all::thirtieth::the_rows_end_as_the_original_s_games_do', skipped)
        self.assertIn('diff::held_all::first::the_rows_end_as_the_original_s_games_do', skipped)
        self.assertIn('Lane game end: game_end:: kept — the branch can move its pins '
                      '(crates/rondata/src/diff/held_thirtieth.rs; DECISIONS 197 §2)', out)
        # A brief that still names it (a lane briefed before item 5363) is not asked,
        # and its word runs the old one too.
        skipped, policy, out = self.lane([], tests=(*WORD, 'game_end::'))
        self.assertNotIn(name, skipped)
        self.assertIsNone(policy['lane']['game_end'])
        self.assertNotIn('Lane game end:', out)

    COVERAGE = 'diff::coverage::every_key_the_dump_prints_is_read_or_pinned'

    def coverage_lane(self, touched, tests):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp); (path/'Data').mkdir(); (path/'Data/rules.xml').touch()
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command:
                    release_ran(kwargs, log=f'test {self.COVERAGE} ... ok\n' + GREEN_LOG)
            out = io.StringIO()
            with contextlib.redirect_stdout(out), \
                    patch.object(gate, 'branch_paths', return_value=touched), \
                    patch.object(gate, 'row_only_edits', return_value=set()), \
                    patch.object(gate, 'game_end_moves', return_value=[]):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED, lane=True,
                          tests=list(tests), no_widen=True, isolated=False, whole_lock=path/'whole-lane.lock')
            policy = json.loads((path/'report/gate-policy.json').read_text())
        return skips_of(release_of(calls)), policy, out.getvalue()

    def test_a_lane_keeps_coverage_only_where_its_branch_can_move_it(self):
        # DECISIONS 198 §2 (parked 5363a): `coverage::` reads the dump's keys
        # against `rondata`'s readers and the sim's own fields. A branch that
        # touches nothing `rondata` is built from cannot move it.
        word = (*WORD, 'coverage::')
        self.assertEqual(gate.coverage_moves(['crates/client/src/input.rs', 'docs/CLIENT_INPUT.md']), [])
        self.assertEqual(gate.coverage_moves(['crates/client/src/input.rs', 'crates/rondata/src/recgame.rs']),
                         ['crates/rondata/src/recgame.rs'])
        for path in ('crates/sim/src/unit.rs', 'crates/render/src/bh3.rs', 'crates/fixed/src/lib.rs', 'Cargo.lock',
                     'Cargo.toml'):
            self.assertEqual(gate.coverage_moves(['crates/client/src/main.rs', path]), [path])
        self.assertEqual(gate.coverage_moves(None), [gate.UNREAD_BRANCH])
        skipped, policy, out = self.coverage_lane(['crates/client/src/input.rs'], word)
        self.assertIn(self.COVERAGE, skipped)
        self.assertNotIn('coverage::', policy['lane']['tests'])
        self.assertEqual(policy['lane']['coverage'], [])
        self.assertIn('Lane coverage: coverage:: left to the booking gate', out)
        skipped, policy, out = self.coverage_lane(['crates/client/src/input.rs', 'crates/rondata/src/recgame.rs'], word)
        self.assertNotIn(self.COVERAGE, skipped)
        self.assertIn('coverage::', policy['lane']['tests'])
        self.assertEqual(policy['lane']['coverage'], ['crates/rondata/src/recgame.rs'])
        self.assertIn('Lane coverage: coverage:: kept — the branch can move its pins '
                      '(crates/rondata/src/recgame.rs; DECISIONS 198 §2)', out)
        # A branch that cannot be read keeps it, and a word that names no
        # `coverage::` is not asked.
        skipped, policy, out = self.coverage_lane(None, word)
        self.assertNotIn(self.COVERAGE, skipped)
        self.assertIn('kept — the branch cannot be read', out)
        skipped, policy, out = self.coverage_lane(['crates/client/src/input.rs'], WORD)
        self.assertIsNone(policy['lane']['coverage'])
        self.assertNotIn('Lane coverage:', out)

    def test_every_booking_gate_runs_game_end_and_coverage(self):
        # Item 5363's first act: what a lane leaves is caught at the booking
        # gate. Whole, scoped (widened on a row's battery module or on
        # `game_end.rs`) and tier 1 alike, the release step skips neither: their
        # pins and their readers, and the old walks at the whole one.
        old = ('diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours',
               'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned')
        slow = (self.PINS, 'diff::held_all::thirtieth::the_rows_end_as_the_original_s_games_do',
                'diff::coverage::every_key_the_dump_prints_is_read_or_pinned',
                'diff::coverage_rows::every_parsed_field_is_compared_by_a_widening_or_pinned')
        for touched, kw in ((['crates/rondata/src/diff/held_thirtieth.rs'], {}),
                            (['crates/rondata/src/diff/held_thirtieth.rs'], {'scope': 'abc1234'}),
                            ([gate.GAME_END_SOURCE], {'scope': 'abc1234'}),
                            (['crates/sim/src/ai/army.rs'], {'scope': 'abc1234', 'tier': 1}),
                            ([gate.GAME_END_SOURCE], {'scope': 'abc1234', 'tier': 1})):
            calls, out, error = booking_calls(touched, **kw)
            self.assertIsNone(error, out)
            skipped = set(skips_of(release_of(calls)))
            for name in slow:
                self.assertNotIn(name, skipped, (touched, kw))
            for name in old:
                self.assertEqual(name in skipped, 'scope' in kw, name)
            self.assertIn(gate.CLOCK_TEST, skipped)


class TheGuardStepOnALane(unittest.TestCase):
    """DECISIONS 197 §2 (item 5363): the guard step's debug sim library is
    left to the booking gate where the release binaries are (`sim_crate_left`)."""

    def debug(self, touched, **kw):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp); (path/'Data').mkdir(); (path/'Data/rules.xml').touch()
            kw.setdefault('whole_lock', path/'whole-lane.lock')
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                if '--release' in command or 'tools/isolated_tests.py' in command:
                    release_ran(kwargs)
            with patch('builtins.print'), patch.object(gate, 'branch_paths', return_value=list(touched)), \
                    patch.object(gate, 'row_only_edits', return_value=set()), \
                    patch.object(gate, 'game_end_moves', return_value=[]):
                gate.gate(path, report_dir=path/'report', run=run, test_threads=4, git=UNMOVED, **kw)
        self.assertEqual([c for c in calls if gate.step_name(c) == 'guard'], [['zsh', 'tools/guard.sh', '--built', '--sim-left']])
        return gate.debug_command() in calls

    def test_a_lane_off_the_sim_leaves_its_debug_library(self):
        self.assertFalse(self.debug(['tools/brief.py'], lane=True, tests=WORD))
        self.assertTrue(self.debug(['crates/sim/src/ai/army.rs'], lane=True, tests=WORD))
        self.assertTrue(self.debug(['Cargo.lock'], lane=True, tests=WORD))
        # The two files the sim's library tests read outside the crate (item 5367).
        for path in ('docs/NATIONS.md', 'tools/memcap.sh', 'crates/rondata/src/load.rs'):
            self.assertTrue(self.debug([path], lane=True, tests=WORD), path)
        # A sibling of `load.rs` is a row lane's leaf: it leaves the sim (item 5368).
        self.assertFalse(self.debug(['crates/rondata/src/loader.rs'], lane=True, tests=WORD))
        # `--whole` keeps it, as it keeps the release binaries; the booking gate always.
        self.assertTrue(self.debug(['tools/brief.py'], lane=True, whole=True))
        self.assertTrue(self.debug(['tools/brief.py'], scope='abc1234'))
        self.assertEqual(gate.step_name(['zsh', 'tools/guard.sh', '--built', '--sim-left']), 'guard')
        self.assertEqual(gate.step_name(gate.debug_command()), 'debug')

    def test_every_file_a_nations_row_says_it_is_loaded_at_keeps_the_sim(self):
        # Item 5368, the review of 5367: `cities::nations`' audit reads
        # `crates/rondata/src/<f>` for every row whose status is `loaded at <f>`,
        # so a lane that edits only that file moves a sim library test. Read off
        # the table itself, so a row naming a new file is red here until the
        # list holds it.
        table = (gate.ROOT / 'docs/NATIONS.md').read_text()
        files = {f'crates/rondata/src/{f}' for f in re.findall(r'\|\s*loaded at ([A-Za-z0-9_/]+\.rs)\s*\|', table)}
        # A status cell, not the legend's backticked `loaded at F.rs`.
        self.assertEqual(files, {'crates/rondata/src/load.rs'})
        for path in sorted(files):
            self.assertTrue(path.startswith(gate.SIM_BUILD_INPUTS), path)
            self.assertFalse(gate.sim_crate_left([path], lane=True, whole=False), path)

    def test_the_debug_library_s_step_and_the_guard_s_suites_are_guard_sh_s_own_lines(self):
        script = (gate.ROOT / 'tools/guard.sh').read_text()
        line = next(l for l in script.splitlines() if l.startswith('if [ -n "$BUILT" ] && [ -z "$SIM_LEFT" ]'))
        ran = [w for w in gate.debug_command() if not w.startswith('--test-threads=')]
        self.assertIn(' '.join(ran[:7]), line)
        self.assertIn(' '.join(ran[7:]), line)
        self.assertEqual(gate.phase_budget(gate.debug_command())[0], gate.DEBUG_THREADS)
        self.assertIn(f"python3 -m unittest -q {' '.join(gate.GUARD_SUITES)})", script)

    def test_the_release_step_s_build_has_its_seats_beside_what_runs_then(self):
        """Item 5792: with eight each for the pins and the debug library it asked 28 of the host's 20, and
        would have stood in line behind the pins as before."""
        beside = [gate.phase_budget(c) for c in (['python3', 'tools/offline_tests.py'], gate.debug_command(), gate.merge_pins_command())]
        build = (8, 8192)  # `isolated_tests.release`'s own, and the walk's and the pool's seats after it.
        source = (gate.ROOT / 'tools/isolated_tests.py').read_text()
        self.assertIn('wrapper(directory, 8192, 8, limit=32768)', source)
        cpu, memory = (sum(of) for of in zip(build, *beside))
        self.assertLessEqual(cpu, gate.HOST_CPU_SLOTS)
        self.assertLessEqual(memory, gate.HOST_MEMORY_MIB)
        for command, seats in ((gate.debug_command(), '4'), (gate.merge_pins_command(), '4'), (['cargo', 'clippy'], '8')):
            with patch.object(gate.subprocess, 'run') as ran:
                gate.run_logged(command, cwd=gate.ROOT, env={'RON_GATE_RESOURCE_POLICY': '1', 'CARGO_BUILD_JOBS': '8'}, check=True)
            asked = ran.call_args.args[0]
            self.assertEqual((asked[asked.index('--cpu') + 1], ran.call_args.kwargs['env']['CARGO_BUILD_JOBS']), (seats, seats))

    def test_guard_receives_prior_steps_done_only_after_pins_and_fmt(self):
        seen = []

        def run(command, **kwargs):
            seen.append((gate.step_name(command), kwargs['env'].get('RON_GUARD_PRIOR_STEPS_DONE')))
            if gate.step_name(command) == 'offline':
                Path(kwargs['log']).write_text(offline_log())

        with tempfile.TemporaryDirectory() as tmp, \
                patch.object(offline_tests, 'SUITES', ('alpha',)), \
                patch.object(offline_tests, 'HEAVY_SUITES', set()), \
                patch.object(gate, 'host_load', return_value=1.0):
            gate._run_steps([
                ['sh', 'tools/source_pins.sh'],
                [sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
                ['cargo', 'fmt', '--check'],
                ['zsh', 'tools/guard.sh', '--built'],
            ], run=run, env={}, audit_dir=None, report_dir=Path(tmp), require_fixtures=False, reached=[])
            self.assertEqual(seen[-1], ('guard', '1'))
            seen.clear()
            gate._run_steps([
                ['sh', 'tools/source_pins.sh'],
                [sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
                ['zsh', 'tools/guard.sh', '--built'],
            ], run=run, env={}, audit_dir=None, report_dir=Path(tmp), require_fixtures=False, reached=[])
            self.assertEqual(seen[-1], ('guard', None))


class Tier1Gate(unittest.TestCase):
    """Opt-in `--tier 1` scoped booking gate: defers closed historical held-out
    score tests to Tier 2 (whole / drain / pass) while keeping core held-out
    anchors, open batteries (e.g., 28th/29th+), and all non-held-out tests."""

    def test_the_core_is_kept_by_its_whole_names_and_no_closed_row_beyond_it(self):
        # Neon's fix-after on DECISIONS 193 §2, mended by DECISIONS 197 §2
        # (item 5363): `tier1_skips` matched a core name by substring, so
        # `..._row_6` also kept `..._row_66` in every tier-1 booking gate.
        # A core anchor is kept by its exact name now, and row 66 waits for
        # tier 2 with its battery's other rows. A substring match is red here.
        timings = gate.TIMINGS.read_text()
        closed = {name for name in {n for _, n in gate._timed_rows(timings)} | gate.held_out_score_tests_in_source()
                  if 'held_out_games_score_as_pinned' in name
                  and any(name.startswith(p) for p in gate.TIER1_CLOSED_HELD_OUT_PREFIXES)}
        skipped = set(gate.tier1_skips(timings))
        kept = closed - skipped
        self.assertEqual(kept, set(gate.TIER1_CORE_HELD_OUT) & closed)
        self.assertTrue(set(gate.TIER1_CORE_HELD_OUT) <= kept)
        self.assertIn('diff::held_twenty_seventh::tests::the_twenty_seventh_held_out_games_score_as_pinned_row_66',
                      skipped)

    def test_a_battery_the_gated_tree_closes_is_still_run_by_its_own_gate(self):
        # The pass of 2026-12-20, third (DECISIONS 203 §4; reader B's F1):
        # Book 5452 (`499a04286`) moved the thirty-third onto the closed
        # list and took row 29's pin out of `MERGE_PINS` in the commit that
        # closed it, so `gate-book-5452.log` ran neither: the row was green
        # on the lane's gates and on the drain alone. A prefix is skipped
        # only once the pushed tree lists it.
        timings = ('23.9\tdiff::held_thirty_third::tests::the_thirty_third_held_out_games_score_as_pinned_row_29\n'
                   '412.8\tdiff::held_twenty_second::tests::the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35\n')
        row = 'diff::held_thirty_third::tests::the_thirty_third_held_out_games_score_as_pinned_row_29'
        old = 'diff::held_twenty_second::tests::the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35'
        pushed = tuple(p for p in gate.TIER1_CLOSED_HELD_OUT_PREFIXES if 'held_thirty_third' not in p)
        settled = gate.settled_closed_prefixes(pushed=pushed)
        self.assertNotIn('diff::held_thirty_third::tests::', settled)
        skipped = gate.tier1_skips(timings, closed_prefixes=settled)
        self.assertNotIn(row, skipped)
        self.assertIn(old, skipped)
        # Once the pushed tree lists it, it is left to tier 2 as the rest.
        self.assertIn(row, gate.tier1_skips(
            timings, closed_prefixes=gate.settled_closed_prefixes(pushed=gate.TIER1_CLOSED_HELD_OUT_PREFIXES)))
        # A pushed tree that cannot be read skips nothing: the safe side.
        self.assertEqual(gate.settled_closed_prefixes(pushed=None), ())
        # The parser reads this file's own tuple, so the two cannot drift.
        self.assertEqual(gate.closed_prefixes_in(Path(gate.__file__).read_text()),
                         gate.TIER1_CLOSED_HELD_OUT_PREFIXES)
        self.assertIsNone(gate.closed_prefixes_in('no tuple here'))

    def test_tier1_skips_closed_historical_batteries_but_keeps_core_open_and_non_held(self):
        timings = (
            '412.8\tdiff::held_twenty_second::tests::the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35\n'
            '236.7\tdiff::held_out::tests::the_fifteenth_held_out_games_score_as_pinned\n'
            '512.2\tdiff::sample::tests::the_sample_scores_as_pinned\n'
            '265.8\tdiff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned\n'
        )
        skipped = gate.tier1_skips(timings)
        # Closed historical tests (both timed and newly split in source) are deferred.
        self.assertIn('diff::held_twenty_second::tests::the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35', skipped)
        self.assertIn('diff::held_twenty_first::tests::the_twenty_first_held_out_games_score_as_pinned_row_45', skipped)
        # Core anchors, twenty-eighth fighting-human battery, and all non-held-out tests are kept.
        self.assertNotIn('diff::held_out::tests::the_fifteenth_held_out_games_score_as_pinned', skipped)
        self.assertNotIn('diff::held_twenty_seventh::tests::the_twenty_seventh_held_out_games_score_as_pinned_row_6', skipped)
        self.assertNotIn('diff::held_twenty_eighth::tests::the_twenty_eighth_held_out_games_score_as_pinned_row_16', skipped)
        self.assertNotIn('diff::sample::tests::the_sample_scores_as_pinned', skipped)
        self.assertNotIn('diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned', skipped)
        self.assertTrue(all('held_out_games_score_as_pinned' in n for n in skipped))

    def test_tier1_widened_scoped_booking_gate_applies_skips_and_emits_receipt(self):
        calls, out, error = booking_calls(['crates/sim/src/ai/army.rs'], scope='abc1234', tier=1)
        self.assertIsNone(error, out)
        names = [gate.step_name(c) for c in calls]
        release = calls[names.index('release')]
        skipped = skips_of(release)
        self.assertIn('diff::held_twenty_first::tests::the_twenty_first_held_out_games_score_as_pinned_row_45', skipped)
        self.assertNotIn('diff::held_twenty_eighth::tests::the_twenty_eighth_held_out_games_score_as_pinned_row_16', skipped)
        self.assertIn('Booking gate scoped to abc1234 (tier 1):', out)

    def test_default_tier2_widened_scoped_booking_gate_runs_full_timed_suite(self):
        calls, out, error = booking_calls(['crates/sim/src/ai/army.rs'], scope='abc1234')
        self.assertIsNone(error, out)
        names = [gate.step_name(c) for c in calls]
        release = calls[names.index('release')]
        self.assertEqual(beyond_the_old(release), [gate.CLOCK_TEST])
        self.assertNotIn('(tier 1)', out)

    def test_every_battery_module_is_closed_or_kept_by_name(self):
        self.assertEqual(gate.tier1_unclassified(), [])
        closed = {p.split('::')[1] for p in gate.TIER1_CLOSED_HELD_OUT_PREFIXES}
        self.assertEqual(closed & set(gate.TIER1_KEPT_HELD_OUT_MODULES), set())
        # A module on neither list is named: the forty-seventh's, the day it is declared
        # (the forty-sixth's is kept since item 5726's declaration).
        with tempfile.TemporaryDirectory() as tmp:
            diff = Path(tmp) / 'crates/rondata/src/diff'
            diff.mkdir(parents=True)
            (diff / 'held_forty_seventh.rs').write_text(
                'fn the_forty_seventh_held_out_games_score_as_pinned_row_0() {}\n')
            (diff / 'held_twentieth.rs').write_text(
                'fn the_twentieth_held_out_games_score_as_pinned_row_4() {}\n')
            self.assertEqual(gate.tier1_unclassified(tmp), ['held_forty_seventh'])

    def test_every_core_anchor_names_a_test_in_source(self):
        declared = gate.held_out_score_tests_in_source()
        for anchor in gate.TIER1_CORE_HELD_OUT:
            self.assertIn(anchor, declared)

    def test_tier1_refuses_whole_and_lane_gates(self):
        for kw in ({'tier': 1}, {'lane': True, 'tests': WORD, 'tier': 1}, {'lane': True, 'whole': True, 'tier': 1}):
            with self.subTest(kw=kw):
                _, _, error = booking_calls(['crates/sim/src/ai/army.rs'], **kw)
                self.assertIsInstance(error, ValueError)
                self.assertIn('--tier 1', str(error))


# The guard step of `gate-book-5464-5465b.log`, lines 3282 to 3899 cut to
# their shape (180 undefined symbols there, every one `.llvm.<n>`; the `cc`
# line's 257 objects elided). The gate before it, `gate-book-5464-5465.log`,
# was killed at its guard step's 1,800 s timeout while cargo built `rondata`'s
# release test library under load 346; this is the next gate in that tree,
# red until `cargo clean --release -p rondata` was run there by hand.
STALE_LINK_LOG = """\
running 7 tests
.......
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 3180 filtered out; finished in 0.32s

error: linking with `cc` failed: exit status: 1
  |
  = note:  "cc" "/Users/rf-studio/code/fun/attrition/.claude/worktrees/gate/target/release/deps/rustc5BGm7W/symbols.o" "<257 object files omitted>" … "-o" "/Users/rf-studio/code/fun/attrition/.claude/worktrees/gate/target/release/deps/rondata-46a644a2616a1bbe" "-Wl,-dead_strip" "-nodefaultlibs"
  = note: some arguments are omitted. use `--verbose` to show all linker arguments
  = note: Undefined symbols for architecture arm64:
            "__RINvNtCs3bJEMBXHbwl_4core3ptr9drop_glueINtNtNtCs8Hh7wWMBHrQ_5alloc3vec13in_place_drop11InPlaceDropINtNtNtNtBI_11collections5btree3map8BTreeMapNtNtBI_6string6StringB2g_EEECsbbcjweXQFBc_7rondata.llvm.17532079683138544645", referenced from:
                __RINvNtNtCs8Hh7wWMBHrQ_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs3bJEMBXHbwl_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterINtB4_3VecReEENCNvNtNtNtCsbbcjweXQFBc_7rondata4diff18held_thirty_second5tests12read_on_disk0EINtNtNtNtB6_11collections5btree3map8BTreeMapNtNtB6_6string6StringB4y_EEB2J_ in rondata-46a644a2616a1bbe.0a2w72lt5xskuaku5lpzivrpu.0ws02j3.rcgu.o
            "__RINvNtCs3bJEMBXHbwl_4core3ptr9drop_glueINtNtNtCsdnanKjkF2cC_3std6thread9lifecycle9JoinInneruEECsbbcjweXQFBc_7rondata.llvm.14507610450614911676", referenced from:
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtCsbbcjweXQFBc_7rondata4diff8transfer11read_corpus0uEBQ_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtCsbbcjweXQFBc_7rondata4diff8transfer11read_corpus0uEBQ_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtCsbbcjweXQFBc_7rondata4diff8transfer11read_corpus0uEBQ_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtCsbbcjweXQFBc_7rondata4diff8transfer11read_corpus0uEBQ_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtCsbbcjweXQFBc_7rondata5lobby5testss_35the_page_starts_every_lobby_on_disks3_0uEBQ_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtNtCsbbcjweXQFBc_7rondata4diff10start_walk9recordings_45sweep_4382_the_demand_over_style_zero_lobbiess0_0uEBS_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                __RINvNtNtCsdnanKjkF2cC_3std6thread6scoped5scopeNCNvNtNtNtCsbbcjweXQFBc_7rondata4diff8game_end5tests4endss1_0uEBS_ in rondata-46a644a2616a1bbe.3sofa1txrz1qv5miri9u4rugy.0ws02j3.rcgu.o
                ...
            "_anon.ef2fee0ec2b6f9b4baaecf027782c5e3.96.llvm.1194746988893790955", referenced from:
                __RNvNtNtNtCsbbcjweXQFBc_7rondata4diff5third5testss_36run458_s_word_frame_is_widened_whole in rondata-46a644a2616a1bbe.5ac1unu7y0twfow5x1aalc5an.0ws02j3.rcgu.o
            "_anon.ef2fee0ec2b6f9b4baaecf027782c5e3.98.llvm.1194746988893790955", referenced from:
                __RNvNtNtNtCsbbcjweXQFBc_7rondata4diff5third5testss_29run457_s_gap_is_widened_whole in rondata-46a644a2616a1bbe.5ac1unu7y0twfow5x1aalc5an.0ws02j3.rcgu.o
            "_anon.ef2fee0ec2b6f9b4baaecf027782c5e3.99.llvm.1194746988893790955", referenced from:
                __RNvNtNtNtCsbbcjweXQFBc_7rondata4diff5third5testss_29run457_s_gap_is_widened_whole in rondata-46a644a2616a1bbe.5ac1unu7y0twfow5x1aalc5an.0ws02j3.rcgu.o
          ld: symbol(s) not found for architecture arm64
          clang: error: linker command failed with exit code 1 (use -v to see invocation)
          

error: could not compile `rondata` (lib test) due to 1 previous error
resource budget timing: {"wait_seconds": 0.009995750151574612, "run_seconds": 66.71309887501411, "admitted": true, "cpu_slots": 8, "reservation_mib": 8192, "admission": "on"}
"""

REAL_COMPILE_ERROR_LOG = """\
   Compiling rondata v0.1.0 (/tmp/gate/crates/rondata)
error[E0425]: cannot find value `walk` in this scope
  --> crates/rondata/src/diff/box_walk.rs:12:5
   |
12 |     walk
   |     ^^^^ not found in this scope

error: could not compile `rondata` (lib test) due to 1 previous error
"""

# A link that fails on a symbol the source asks for: no `.llvm.` suffix.
REAL_LINK_ERROR_LOG = """\
error: linking with `cc` failed: exit status: 1
  |
  = note:  "cc" "/tmp/gate/target/release/deps/rustcX/symbols.o" … "-o" "/tmp/gate/target/release/deps/rondata-0a1b"
  = note: Undefined symbols for architecture arm64:
            "_ZSTD_compress", referenced from:
                __RNvNtCs1_7rondata4pack8compress in rondata-0a1b.rcgu.o
          ld: symbol(s) not found for architecture arm64

error: could not compile `rondata` (lib test) due to 1 previous error
"""


class StaleBuildCache(unittest.TestCase):
    """The pass of 2026-12-21 (T2): a step killed while cargo built leaves
    a half-written release cache in the gate's tree, and the next gate there
    failed to link `rondata` until someone cleaned it. A step that fails with
    that signature alone is cleaned and run once more, the log saying so."""

    GUARD = ['zsh', 'tools/guard.sh', '--built']

    def test_the_real_log_s_signature_is_read(self):
        self.assertEqual(gate.stale_link(STALE_LINK_LOG), ('rondata', 'release'))
        debug = STALE_LINK_LOG.replace('/target/release/', '/target/debug/')
        self.assertEqual(gate.stale_link(debug), ('rondata', 'debug'))

    def test_a_real_error_is_never_the_signature(self):
        self.assertIsNone(gate.stale_link(REAL_COMPILE_ERROR_LOG))
        self.assertIsNone(gate.stale_link(REAL_LINK_ERROR_LOG))
        # One symbol the source asks for among the stale ones: a real error.
        mixed = STALE_LINK_LOG.replace('            "_anon.ef2fee0ec2b6f9b4baaecf027782c5e3.99.llvm.1194746988893790955"',
                                       '            "_ZSTD_compress"')
        self.assertIsNone(gate.stale_link(mixed))
        # A compile error beside the link: a real error.
        self.assertIsNone(gate.stale_link(REAL_COMPILE_ERROR_LOG.replace(
            "error: could not compile `rondata` (lib test) due to 1 previous error\n", '') + STALE_LINK_LOG))
        # Two packages failed: not the one-package cache this cleans.
        self.assertIsNone(gate.stale_link(STALE_LINK_LOG + "error: could not compile `sim` (lib test) due to 1 previous error\n"))
        self.assertIsNone(gate.stale_link(''))

    def step(self, attempts, *, is_release=False, requests=False):
        """`_run_step` on the guard (or release) step, each attempt's log
        from `attempts`: a log text and an exit."""
        calls, out = [], io.StringIO()
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp)
            audit = report / 'fixture-requests'
            audit.mkdir()
            queue = list(attempts)

            def run(command, *, cwd, env, check, log=None):
                calls.append(list(command))
                if command[:2] == ['cargo', 'clean']:
                    Path(log).write_text('     Removed 812 files, 3.1GiB total\n')
                    return subprocess.CompletedProcess(command, 0)
                text, code = queue.pop(0)
                Path(log).write_text(text)
                if requests:
                    write_request(audit)
                if code:
                    raise subprocess.CalledProcessError(code, command)
                return subprocess.CompletedProcess(command, 0)

            command = ['zsh', 'tools/isolated_tests.py'] if is_release else self.GUARD
            raised = None
            with contextlib.redirect_stdout(out), \
                    patch.object(gate, '_release_reports', return_value=({'observed_requests': 1}, {
                        'failed_tests': [], 'binaries': [{'result': 'ok'}], 'binaries_failed': []})):
                try:
                    gate._run_step(command, run=run, env={'RON_GATE_RESOURCE_POLICY': '1'}, audit_dir=audit,
                                   report_dir=report, require_fixtures=False, reached=[], lane=False,
                                   word=(), seconds=None, verdicts=None, is_release=is_release)
                except subprocess.CalledProcessError as error:
                    raised = error
            kept = sorted(p.name for p in report.iterdir() if p.suffix == '.log')
        return calls, out.getvalue(), raised, kept

    def test_the_signature_is_cleaned_and_run_once_more_and_the_log_says_so(self):
        calls, out, raised, kept = self.step([(STALE_LINK_LOG, 101), ('test result: ok. 7 passed; 0 failed;\n', 0)])
        self.assertIsNone(raised)
        self.assertEqual(calls, [self.GUARD, ['cargo', 'clean', '--release', '-p', 'rondata'], self.GUARD])
        self.assertIn('Stale build cache: the guard step failed to link `rondata` (release)', out)
        self.assertIn('every one LLVM-local', out)
        self.assertIn('cargo clean --release -p rondata', out)
        self.assertIn('running the step once more', out)
        # The first attempt's log is kept beside the second's.
        self.assertEqual(kept, ['guard-stale-cache.log', 'guard.log', 'stale-cache-clean.log'])

    def test_a_second_failure_is_the_step_s_verdict_with_no_third_run(self):
        calls, out, raised, _ = self.step([(STALE_LINK_LOG, 101), (STALE_LINK_LOG, 101)])
        self.assertIsInstance(raised, subprocess.CalledProcessError)
        self.assertEqual(calls, [self.GUARD, ['cargo', 'clean', '--release', '-p', 'rondata'], self.GUARD])
        self.assertIn('failed again after the clean', out)

    def test_a_real_compile_error_is_never_retried(self):
        for text in (REAL_COMPILE_ERROR_LOG, REAL_LINK_ERROR_LOG):
            calls, out, raised, _ = self.step([(text, 101)])
            self.assertIsInstance(raised, subprocess.CalledProcessError)
            self.assertEqual(calls, [self.GUARD])
            self.assertNotIn('Stale build cache', out)

    def test_a_release_step_that_already_ran_tests_is_not_run_again(self):
        calls, out, raised, _ = self.step([(STALE_LINK_LOG, 101)], is_release=True, requests=True)
        self.assertIsInstance(raised, subprocess.CalledProcessError)
        self.assertEqual(len(calls), 1)
        self.assertIn('ran tests before it failed', out)


if __name__ == '__main__':
    unittest.main()
