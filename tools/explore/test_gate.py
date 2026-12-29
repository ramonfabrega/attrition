"""Tests for `tools/gate.py`: `reflex`, `landing <sha>`, and `pass`.

Every test stubs the walker binary (item 5767, not yet built) and exercises
real content hashing, fixture-audit parsing, cache hit/refusal on a one-byte
fixture change, deterministic 8-row spot-checks keyed on commit SHA, cache
drift as its own red (`EXIT_CACHE_DRIFT = 3`), sparse-red dense re-walk,
walker panic/incomplete-row refusal, and fail-fast `reflex` with no receipt.
"""
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import gate  # noqa: E402


def _make_fake_install(root: Path) -> Path:
    inst = root / 'game'
    (inst / 'Data').mkdir(parents=True)
    (inst / 'tribes').mkdir(parents=True)
    (inst / 'ai' / 'scripts').mkdir(parents=True)
    (inst / 'art').mkdir(parents=True)
    (inst / 'Data' / 'rules.xml').write_text('<RULES><CONSTANTS/></RULES>\n')
    (inst / 'tribes' / 'romans.xml').write_text('<TRIBE name="Romans"/>\n')
    (inst / 'ai' / 'scripts' / 'economic.bhs').write_text('// econ\n')
    (inst / 'art' / 'tower.bh3').write_bytes(b'BH3')
    (inst / 'masks.txt').write_text('0\n')
    return inst


def _make_fake_binary(path: Path, payload: bytes = b'fake-bin-v1') -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(payload)
    path.chmod(0o755)
    return path


def _make_games(root: Path, count: int) -> tuple[Path, list[dict]]:
    games_dir = root / 'games'
    games_dir.mkdir(parents=True, exist_ok=True)
    entries = []
    for i in range(count):
        name = f'row{2000 + i}'
        rec = games_dir / f'{name}.rcx'
        take_dir = games_dir / f'run{3000 + i}' / 'map-0'
        take_dir.mkdir(parents=True)
        take = take_dir / 'rontrace.log.sums'
        receipt = games_dir / f'run{3000 + i}' / 'receipt.json'
        rec.write_bytes(f'REC-{name}'.encode())
        take.write_bytes(f'SUMS-{name}'.encode())
        receipt.write_text(json.dumps([{'ended_early': False, 'last_frame': 24000}]))
        entries.append({
            'game': name,
            'recording': str(rec),
            'take': str(take),
            'receipt': str(receipt),
        })
    manifest = root / 'manifest.json'
    manifest.write_text(json.dumps({'games': entries}, indent=2))
    return manifest, entries


def _stub_row(game: str, *, stride: int = 16, verdict: str = 'ok', first=None, over=None, status: str = 'ok') -> dict:
    return {
        'game': game,
        'stride': stride,
        'status': status,
        'verdict': verdict,
        'states': 24001,
        'sampled_states': 1501 if stride == 16 else 24001,
        'agreed': [1501 if stride == 16 else 24001] * 12,
        'first': [None] * 12 if first is None else first,
        'over': over,
        'won': 0,
        'defeated': 0,
        'victory_type': -1,
        'defeat_type': -1,
        'fell': [],
        'arms': {},
        'gates': {},
        'orders_held': {},
        'handlers': [],
        'standups': 1,
        'wall_ms': 42,
    }


def _parse_walker_cmd(cmd: list[str]) -> tuple[list[str], int]:
    stride = int(cmd[cmd.index('--stride') + 1])
    if '--games' in cmd:
        games = cmd[cmd.index('--games') + 1].split(',')
    else:
        games = Path(cmd[cmd.index('--games-file') + 1]).read_text().splitlines()
    return [g for g in games if g], stride


class StepKeyAndCacheTests(unittest.TestCase):
    def test_step_kept_then_refused_when_one_fixture_byte_changes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            binary = _make_fake_binary(root / 'bin' / 'client-test')
            fixture = root / 'extra.tsv'
            fixture.write_text('row1\t100\n')
            cache = gate.CacheStore(root / 'cache')
            calls = []

            def fake_run(cmd, *, cwd, env):
                calls.append((cmd, env))
                audit_dir = Path(env['RON_FIXTURE_AUDIT_DIR'])
                line = f"1\t{str(fixture).encode().hex()}\t{'test_one'.encode().hex()}\n"
                (audit_dir / '1.tsv').write_text(line)
                return subprocess.CompletedProcess(
                    cmd, 0,
                    stdout='test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
                           '        1.20 real         2.10 user         0.10 sys\n'
                           '   104857600  maximum resident set size\n',
                )

            # 1. Cold landing: runs fresh and caches verdict.
            buf1 = io.StringIO()
            r1 = gate.run_test_binary(
                step_name='bin:client', package='client', binary_path=binary,
                selection_args=['--exact'], test_threads=4, cwd=root,
                install=install, cache=cache, mode='landing',
                extra_fixtures=[fixture], use_admission=False, run_fn=fake_run, out=buf1,
            )
            self.assertEqual(r1['exit'], gate.EXIT_OK)
            self.assertFalse(r1['kept'])
            self.assertEqual(len(calls), 1)
            self.assertIn('OK bin:client', buf1.getvalue())

            # 2. Warm landing (unchanged): KEPT with key, binary NOT re-run.
            buf2 = io.StringIO()
            r2 = gate.run_test_binary(
                step_name='bin:client', package='client', binary_path=binary,
                selection_args=['--exact'], test_threads=4, cwd=root,
                install=install, cache=cache, mode='landing',
                extra_fixtures=[fixture], use_admission=False, run_fn=fake_run, out=buf2,
            )
            self.assertEqual(r2['exit'], gate.EXIT_OK)
            self.assertTrue(r2['kept'])
            self.assertEqual(r2['key'], r1['key'])
            self.assertEqual(len(calls), 1)
            self.assertIn(f"KEPT bin:client key={r1['key'][:16]}", buf2.getvalue())

            # 3. Mutate ONE byte in `extra.tsv`: kept verdict MUST be refused.
            fixture.write_text('row1\t101\n')
            buf3 = io.StringIO()
            r3 = gate.run_test_binary(
                step_name='bin:client', package='client', binary_path=binary,
                selection_args=['--exact'], test_threads=4, cwd=root,
                install=install, cache=cache, mode='landing',
                extra_fixtures=[fixture], use_admission=False, run_fn=fake_run, out=buf3,
            )
            self.assertEqual(r3['exit'], gate.EXIT_OK)
            self.assertFalse(r3['kept'])
            self.assertNotEqual(r3['key'], r1['key'])
            self.assertEqual(len(calls), 2)
            self.assertIn('refused kept verdict (fixture changed:', buf3.getvalue())

            # 4. Mutate ONE byte in an install file (`rules.xml`): refused too.
            (install / 'Data' / 'rules.xml').write_text('<RULES><CONSTANTS x="1"/></RULES>\n')
            buf4 = io.StringIO()
            r4 = gate.run_test_binary(
                step_name='bin:client', package='client', binary_path=binary,
                selection_args=['--exact'], test_threads=4, cwd=root,
                install=install, cache=cache, mode='landing',
                extra_fixtures=[fixture], use_admission=False, run_fn=fake_run, out=buf4,
            )
            self.assertFalse(r4['kept'])
            self.assertEqual(len(calls), 3)
            self.assertIn('rules.xml', buf4.getvalue())

            # 5. Mutate binary bytes: refused as binary changed.
            binary.write_bytes(b'fake-bin-v2')
            buf5 = io.StringIO()
            r5 = gate.run_test_binary(
                step_name='bin:client', package='client', binary_path=binary,
                selection_args=['--exact'], test_threads=4, cwd=root,
                install=install, cache=cache, mode='landing',
                extra_fixtures=[fixture], use_admission=False, run_fn=fake_run, out=buf5,
            )
            self.assertFalse(r5['kept'])
            self.assertEqual(len(calls), 4)
            self.assertIn('binary changed', buf5.getvalue())

    def test_missing_fixture_in_audit_refuses_pass_and_never_caches(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            binary = _make_fake_binary(root / 'bin' / 'rondata-test')
            cache = gate.CacheStore(root / 'cache')

            def fake_run(cmd, *, cwd, env):
                audit_dir = Path(env['RON_FIXTURE_AUDIT_DIR'])
                line = f"0\t{'missing.rcx'.encode().hex()}\t{'test_missing'.encode().hex()}\n"
                (audit_dir / '1.tsv').write_text(line)
                return subprocess.CompletedProcess(
                    cmd, 0,
                    stdout='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n',
                )

            res = gate.run_test_binary(
                step_name='lib:rondata', package='rondata', binary_path=binary,
                selection_args=[], test_threads=4, cwd=root, install=install,
                cache=cache, mode='landing', require_fixtures=True,
                use_admission=False, run_fn=fake_run, out=io.StringIO(),
            )
            self.assertEqual(res['exit'], gate.EXIT_INFRA)
            self.assertIsNone(cache.load_step('lib:rondata'))

    def test_scrub_env_strips_stray_ron_and_dyld_vars(self):
        dirty = {
            'PATH': '/usr/bin',
            'HOME': '/tmp/h',
            'RON_LOG_SUMS': '1',
            'RON_LOAD_MEMO': 'off',
            'RON_DEBUG_MAKE': 'all',
            'DYLD_INSERT_LIBRARIES': '/evil.dylib',
            'ATTRITION_P7_MODE': '1',
        }
        clean, fp = gate.scrub_env(dirty, install=Path('/tmp/game'), walker=True)
        self.assertNotIn('RON_LOG_SUMS', clean)
        self.assertNotIn('RON_LOAD_MEMO', clean)
        self.assertNotIn('RON_DEBUG_MAKE', clean)
        self.assertNotIn('DYLD_INSERT_LIBRARIES', clean)
        self.assertNotIn('ATTRITION_P7_MODE', clean)
        self.assertEqual(clean['RON_INSTALL'], str(Path('/tmp/game').resolve()))
        if sys.platform == 'darwin':
            self.assertEqual(clean['MallocLargeCache'], '0')
            self.assertEqual(fp['MallocLargeCache'], '0')


class LandingSpotCheckAndPassDriftTests(unittest.TestCase):
    def test_spot_checks_are_deterministic_and_depend_on_commit_sha(self):
        games = [f'row{2000 + i}' for i in range(40)]
        a1 = gate.select_spot_checks('aaaa1111', games, 8)
        a2 = gate.select_spot_checks('aaaa1111', games, 8)
        b1 = gate.select_spot_checks('bbbb2222', games, 8)
        self.assertEqual(len(a1), 8)
        self.assertEqual(a1, a2)
        self.assertNotEqual(a1, b1)

    def test_landing_caches_games_spot_checks_eight_and_flags_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            walker = _make_fake_binary(root / 'bin' / 'walk')
            manifest, _ = _make_games(root, 12)
            cache_dir = root / 'cache'
            lock_path = root / 'gate.lock'

            walk_calls = []
            drift_target = None

            def fake_run(cmd, *, cwd, env):
                games, stride = _parse_walker_cmd(cmd)
                walk_calls.append((games, stride))
                lines = []
                for g in games:
                    over = 9999 if g == drift_target else None
                    lines.append(json.dumps(_stub_row(g, stride=stride, over=over)))
                return subprocess.CompletedProcess(cmd, 0, stdout='\n'.join(lines) + '\n')

            # 1. Cold landing: walks all 12 games, 0 spot-checks.
            r1 = gate.cmd_landing(
                sha='1111111', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:stub', 'stub', _make_fake_binary(root / 'bin' / 's'))],
                walker=walker, games_manifest=manifest, stride=16, spot_check=8,
                use_admission=False, lock_path=lock_path,
                run_fn=lambda cmd, cwd, env: (
                    fake_run(cmd, cwd=cwd, env=env) if str(walker) in cmd[0]
                    else subprocess.CompletedProcess(
                        cmd, 0, stdout='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
                    )
                ),
                out=io.StringIO(),
            )
            self.assertEqual(r1['exit'], gate.EXIT_OK)
            self.assertEqual(len(r1['walk']['kept_games']), 0)
            self.assertEqual(len(r1['walk']['ran_games']), 12)
            self.assertEqual(len(r1['walk']['spot_checked']), 0)
            self.assertTrue(Path(r1['receipt_path']).is_file())

            # 2. Warm landing with new SHA: all 12 kept, 8 spot-checked by SHA.
            walk_calls.clear()
            buf2 = io.StringIO()
            r2 = gate.cmd_landing(
                sha='2222222', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:stub', 'stub', root / 'bin' / 's')],
                walker=walker, games_manifest=manifest, stride=16, spot_check=8,
                use_admission=False, lock_path=lock_path,
                run_fn=lambda cmd, cwd, env: fake_run(cmd, cwd=cwd, env=env),
                out=buf2,
            )
            self.assertEqual(r2['exit'], gate.EXIT_OK)
            self.assertTrue(r2['steps'][0]['kept'])
            self.assertEqual(len(r2['walk']['kept_games']), 12)
            self.assertEqual(len(r2['walk']['spot_checked']), 8)
            self.assertEqual(walk_calls, [(r2['walk']['spot_checked'], 16)])
            self.assertIn('KEPT game row2000', buf2.getvalue())

            # 3. Inject drift on one of the 8 spot-checked rows -> EXIT_CACHE_DRIFT (3).
            drift_target = r2['walk']['spot_checked'][0]
            buf3 = io.StringIO()
            r3 = gate.cmd_landing(
                sha='2222222', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:stub', 'stub', root / 'bin' / 's')],
                walker=walker, games_manifest=manifest, stride=16, spot_check=8,
                use_admission=False, lock_path=lock_path,
                run_fn=lambda cmd, cwd, env: fake_run(cmd, cwd=cwd, env=env),
                out=buf3,
            )
            self.assertEqual(r3['exit'], gate.EXIT_CACHE_DRIFT)
            self.assertIn(f'CACHE DRIFT game {drift_target}', buf3.getvalue())

    def test_landing_rewalks_sparse_red_game_dense(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            walker = _make_fake_binary(root / 'bin' / 'walk')
            manifest, _ = _make_games(root, 2)
            cache_dir = root / 'cache'
            calls = []

            def fake_run(cmd, *, cwd, env):
                games, stride = _parse_walker_cmd(cmd)
                calls.append((games, stride))
                lines = []
                for g in games:
                    if g == 'row2001':
                        first = [[1008 if stride == 16 else 1005, 1, 2]] + [None] * 11
                        lines.append(json.dumps(_stub_row(g, stride=stride, verdict='fail', first=first)))
                    else:
                        lines.append(json.dumps(_stub_row(g, stride=stride)))
                return subprocess.CompletedProcess(cmd, 1 if 'row2001' in games else 0, stdout='\n'.join(lines) + '\n')

            res = gate.cmd_landing(
                sha='3333333', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[], walker=walker, games_manifest=manifest, stride=16,
                use_admission=False, lock_path=root / 'gate.lock',
                run_fn=lambda cmd, cwd, env: (
                    fake_run(cmd, cwd=cwd, env=env) if str(walker) in cmd[0]
                    else subprocess.CompletedProcess(cmd, 0, stdout='')
                ),
                out=io.StringIO(),
            )
            self.assertEqual(res['exit'], gate.EXIT_RED)
            self.assertEqual(calls, [(['row2000', 'row2001'], 16), (['row2001'], 1)])
            self.assertEqual(res['walk']['dense_rewalks']['row2001']['first'][0][0], 1005)
            # Green row2000 cached; red row2001 NOT cached.
            cache = gate.CacheStore(cache_dir)
            self.assertIsNotNone(cache.load_row('row2000', 16))
            self.assertIsNone(cache.load_row('row2001', 16))

    def test_pass_runs_everything_fresh_dense_and_flags_cache_drift_as_own_red(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            walker = _make_fake_binary(root / 'bin' / 'walk')
            binary = _make_fake_binary(root / 'bin' / 'client-test')
            manifest, _ = _make_games(root, 4)
            cache_dir = root / 'cache'
            lock_path = root / 'gate.lock'

            def run_clean(cmd, *, cwd, env):
                if str(walker) in cmd[0]:
                    games, stride = _parse_walker_cmd(cmd)
                    return subprocess.CompletedProcess(
                        cmd, 0, stdout='\n'.join(json.dumps(_stub_row(g, stride=stride)) for g in games) + '\n'
                    )
                return subprocess.CompletedProcess(
                    cmd, 0, stdout='test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
                )

            # Seed cache via landing (stride=16).
            land = gate.cmd_landing(
                sha='4444444', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:client', 'client', binary)],
                walker=walker, games_manifest=manifest, stride=16,
                use_admission=False, lock_path=lock_path, run_fn=run_clean, out=io.StringIO(),
            )
            self.assertEqual(land['exit'], gate.EXIT_OK)

            # Pass with matching fresh dense rows -> OK, nothing kept (all 4 walked at stride=1).
            pass_calls = []

            def run_pass_ok(cmd, *, cwd, env):
                pass_calls.append(cmd)
                return run_clean(cmd, cwd=cwd, env=env)

            p_ok = gate.cmd_pass(
                sha='4444444', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:client', 'client', binary)],
                walker=walker, games_manifest=manifest,
                use_admission=False, lock_path=lock_path, run_fn=run_pass_ok, out=io.StringIO(),
            )
            self.assertEqual(p_ok['exit'], gate.EXIT_OK)
            self.assertFalse(p_ok['steps'][0]['kept'])
            self.assertEqual(len(p_ok['walk']['kept_games']), 0)
            self.assertEqual(len(p_ok['walk']['ran_games']), 4)

            # Pass where fresh dense row disagrees with kept sparse row on a sampled frame (or rider) -> EXIT_CACHE_DRIFT (3).
            def run_pass_drift(cmd, *, cwd, env):
                if str(walker) in cmd[0]:
                    games, stride = _parse_walker_cmd(cmd)
                    lines = []
                    for g in games:
                        if g == 'row2002':
                            lines.append(json.dumps(_stub_row(g, stride=stride, over=5555)))
                        else:
                            lines.append(json.dumps(_stub_row(g, stride=stride)))
                    return subprocess.CompletedProcess(cmd, 0, stdout='\n'.join(lines) + '\n')
                return run_clean(cmd, cwd=cwd, env=env)

            buf_drift = io.StringIO()
            p_drift = gate.cmd_pass(
                sha='4444444', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:client', 'client', binary)],
                walker=walker, games_manifest=manifest,
                use_admission=False, lock_path=lock_path, run_fn=run_pass_drift, out=buf_drift,
            )
            self.assertEqual(p_drift['exit'], gate.EXIT_CACHE_DRIFT)
            self.assertIn('CACHE DRIFT (dense vs kept sparse) game row2002', buf_drift.getvalue())

            # Pass where a test binary's kept green verdict flips red under the exact same key -> EXIT_CACHE_DRIFT (3).
            def run_pass_bin_drift(cmd, *, cwd, env):
                if str(walker) in cmd[0]:
                    return run_clean(cmd, cwd=cwd, env=env)
                return subprocess.CompletedProcess(
                    cmd, 101,
                    stdout='test flaky ... FAILED\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n',
                )

            p_bdrift = gate.cmd_pass(
                sha='4444444', caller_cwd=root, gate_tree=root, in_place=True,
                install=install, cache_dir=cache_dir,
                binaries=[('bin:client', 'client', binary)],
                walker=walker, games_manifest=manifest,
                use_admission=False, lock_path=lock_path, run_fn=run_pass_bin_drift, out=io.StringIO(),
            )
            self.assertEqual(p_bdrift['exit'], gate.EXIT_CACHE_DRIFT)


class WalkerSafetyAndReflexTests(unittest.TestCase):
    def test_walker_panic_and_missing_row_are_infra_red_and_uncached(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            walker = _make_fake_binary(root / 'bin' / 'walk')
            manifest, _ = _make_games(root, 3)

            # Panic in row2001, missing row2002.
            def fake_crash(cmd, *, cwd, env):
                out = '\n'.join([
                    json.dumps(_stub_row('row2000', stride=16)),
                    json.dumps(_stub_row('row2001', stride=16, status='panic')),
                ]) + '\n'
                return subprocess.CompletedProcess(cmd, 101, stdout=out)

            res = gate.invoke_walker(
                walker_path=walker, install=install,
                games=['row2000', 'row2001', 'row2002'], stride=16, threads=4,
                cwd=root, use_admission=False, run_fn=fake_crash,
            )
            self.assertEqual(res['exit'], gate.EXIT_INFRA)
            self.assertEqual(res['panics'], ['row2001'])
            self.assertTrue(any('missing walker rows (1): row2002' in e for e in res['errors']))

    def test_reflex_stops_at_first_red_and_writes_no_receipt(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            b1 = _make_fake_binary(root / 'bin' / 'b1')
            b2 = _make_fake_binary(root / 'bin' / 'b2')
            walker = _make_fake_binary(root / 'bin' / 'walk')
            manifest, _ = _make_games(root, 2)
            ran = []

            def fail_first_bin(cmd, *, cwd, env):
                ran.append(cmd)
                return subprocess.CompletedProcess(
                    cmd, 101,
                    stdout='test bad ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n',
                )

            res = gate.cmd_reflex(
                cwd=root, install=install,
                binaries=[('bin:first', 'first', b1), ('bin:second', 'second', b2)],
                tests=['bad'], walker=walker, games_manifest=manifest, games=['row2000', 'row2001'],
                use_admission=False, run_fn=fail_first_bin, out=io.StringIO(),
            )
            self.assertEqual(res['exit'], gate.EXIT_RED)
            self.assertEqual(res['stopped_at'], 'bin:first')
            self.assertEqual(len(ran), 1)  # b2 and walker never ran!
            self.assertNotIn('receipt_path', res)

            # Passing tests then failing game stops before second game.
            ran.clear()

            def fail_first_game(cmd, *, cwd, env):
                ran.append(cmd)
                if str(walker) in cmd[0]:
                    games, stride = _parse_walker_cmd(cmd)
                    return subprocess.CompletedProcess(
                        cmd, 1,
                        stdout=json.dumps(_stub_row(games[0], stride=stride, verdict='fail')) + '\n',
                    )
                return subprocess.CompletedProcess(
                    cmd, 0,
                    stdout='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n',
                )

            res2 = gate.cmd_reflex(
                cwd=root, install=install,
                binaries=[('bin:first', 'first', b1)],
                tests=['ok'], walker=walker, games_manifest=manifest, games=['row2000', 'row2001'],
                use_admission=False, run_fn=fail_first_game, out=io.StringIO(),
            )
            self.assertEqual(res2['exit'], gate.EXIT_RED)
            self.assertEqual(res2['stopped_at'], 'game:row2000')
            self.assertEqual(len(ran), 2)  # b1 + row2000 only; row2001 never ran!

    def test_binary_mutated_mid_run_is_infra_red_and_uncached(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            install = _make_fake_install(root)
            binary = _make_fake_binary(root / 'bin' / 'mutating')
            cache = gate.CacheStore(root / 'cache')

            def mutate_mid_run(cmd, *, cwd, env):
                binary.write_bytes(b'mutated-during-execution')
                return subprocess.CompletedProcess(
                    cmd, 0,
                    stdout='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n',
                )

            res = gate.run_test_binary(
                step_name='bin:mutating', package='client', binary_path=binary,
                selection_args=[], test_threads=2, cwd=root, install=install,
                cache=cache, mode='landing', use_admission=False,
                run_fn=mutate_mid_run, out=io.StringIO(),
            )
            self.assertEqual(res['exit'], gate.EXIT_INFRA)
            self.assertIn('changed during run', res['infra_error'])
            self.assertIsNone(cache.load_step('bin:mutating'))

    def test_parse_fixture_audit_reads_tsv_logs_sets_and_rejects_malformed(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            good_path = d / 'a.rcx'
            log_path = d / 'b.log'
            set_path = d / 'c.ranges'
            (d / '1.tsv').write_text(f"1\t{str(good_path).encode().hex()}\t{'t1'.encode().hex()}\n")
            (d / '1.logs').write_text(f"sums\t{str(log_path).encode().hex()}\t{'t1'.encode().hex()}\n")
            (d / '1.sets').write_text(f"body\t{str(set_path).encode().hex()}\t0\t{'t1'.encode().hex()}\n")
            parsed = gate.parse_fixture_audit(d)
            self.assertEqual(parsed['observed_requests'], 1)
            self.assertEqual(parsed['missing_fixtures'], 0)
            self.assertEqual(set(parsed['present_paths']), {good_path, log_path, set_path})

            (d / '2.tsv').write_text('bad-line\n')
            with self.assertRaises(ValueError):
                gate.parse_fixture_audit(d)

    def test_landing_checks_out_commit_in_gate_tree_under_lock(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = root / 'repo'
            gate_tree = root / 'gate_tree'
            repo.mkdir()
            env = {
                **os.environ,
                'GIT_AUTHOR_NAME': 't', 'GIT_AUTHOR_EMAIL': 't@t',
                'GIT_COMMITTER_NAME': 't', 'GIT_COMMITTER_EMAIL': 't@t',
            }
            subprocess.run(['git', 'init', '-q', str(repo)], check=True, env=env)
            (repo / 'f.txt').write_text('v1\n')
            subprocess.run(['git', '-C', str(repo), 'add', 'f.txt'], check=True, env=env)
            subprocess.run(['git', '-C', str(repo), 'commit', '-q', '-m', 'c1'], check=True, env=env)
            sha1 = subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD'], text=True).strip()
            (repo / 'f.txt').write_text('v2\n')
            subprocess.run(['git', '-C', str(repo), 'commit', '-q', '-am', 'c2'], check=True, env=env)
            sha2 = subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD'], text=True).strip()
            subprocess.run(['git', '-C', str(repo), 'worktree', 'add', '-q', '--detach', str(gate_tree), sha1], check=True, env=env)

            install = _make_fake_install(root)
            binary = _make_fake_binary(root / 'bin' / 't')
            res = gate.cmd_landing(
                sha=sha2, caller_cwd=repo, gate_tree=gate_tree, in_place=False,
                install=install, cache_dir=root / 'cache',
                binaries=[('bin:t', 't', binary)], use_admission=False,
                lock_path=root / 'gate-run.lock',
                run_fn=lambda cmd, cwd, env: subprocess.CompletedProcess(
                    cmd, 0, stdout='test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
                ),
                out=io.StringIO(),
            )
            self.assertEqual(res['exit'], gate.EXIT_OK)
            self.assertEqual(res['sha'], sha2)
            head = subprocess.check_output(['git', '-C', str(gate_tree), 'rev-parse', 'HEAD'], text=True).strip()
            self.assertEqual(head, sha2)


if __name__ == '__main__':
    unittest.main()
