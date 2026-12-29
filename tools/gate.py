#!/usr/bin/env python3
"""Next-generation three-mode gate (`reflex`, `landing <sha>`, `pass`).

Built beside `tools/release_gate.py` (DECISIONS 223 §6, `docs/TEST_PERFORMANCE.md`
"One walk a game") and replacing nothing yet:

- `reflex`: build requested packages, run named tests, then walk named games
  (sparse by default), stopping immediately at the first red. Bounded admission
  (<= 4 CPU slots, 8 GiB, short timeout), no receipt, no cache writes.
- `landing <sha>`: in the gate's tree, alone on the gate tree (`gate-run.lock`)
  and under shared host admission; each ordinary test binary is keyed by the
  sha256 of its executable, selection args, scrubbed env, and fixtures (audit
  + install + discovered external fixtures), printing `KEPT <step> key=<...>`
  on a hit and refusing on any changed byte; each walker game is keyed by
  `(walker, stride, recording, take, receipt, install, spec)` and eight kept
  rows chosen deterministically by `<sha>` are walked again to detect cache
  drift. A sparse-red game is re-walked dense for its exact first parting.
- `pass`: everything runs fresh and dense (`stride=1`), nothing kept; any
  disagreement between a fresh row or test verdict and an existing kept entry
  under the same key is a red of its own kind (`EXIT_CACHE_DRIFT = 3`).

Exit codes:
  0  green
  1  test or game regression (red)
  2  infrastructure failure (build error, missing fixture, walker crash/panic,
     incomplete rows, binary mutated mid-run, lock/checkout failure)
  3  cache drift (fresh run disagreed with a kept row or verdict)
"""
from __future__ import annotations

import argparse
import contextlib
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / 'tools') not in sys.path:
    sys.path.insert(0, str(ROOT / 'tools'))

import resource_budget

EXIT_OK = 0
EXIT_RED = 1
EXIT_INFRA = 2
EXIT_CACHE_DRIFT = 3

CACHE_SCHEMA = 1
DEFAULT_CACHE_DIR = Path.home() / 'Library/Caches/attrition/gate-cache-v1'
DEFAULT_GATE_TREE = ROOT / '.claude/worktrees/gate'
GATE_RUN_LOCK_ENV = 'GATE_RUN_LOCKED'
DEFAULT_SPOT_CHECK = 8
DEFAULT_LANDING_STRIDE = 16

REFLEX_CPU_CAP = 4
REFLEX_MEMORY_MIB = 8192
REFLEX_LIMIT_MIB = 16384
REFLEX_TIMEOUT_S = 180

LANDING_CPU_SLOTS = 12
LANDING_MEMORY_MIB = 16384
LANDING_LIMIT_MIB = 32768
LANDING_TIMEOUT_S = 1800

VERDICT_RE = re.compile(
    r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', re.M
)
FAILED_TEST_RE = re.compile(r'^test (\S+) \.\.\. FAILED$', re.M)
TIME_CPU_RE = re.compile(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys')
TIME_RSS_RE = re.compile(r'(\d+)\s+maximum resident set size')
TIME_INS_RE = re.compile(r'(\d+)\s+instructions retired')

HOME_FIXTURE_RE = re.compile(r'"((?:ron-data|ron-golden)/[^"{\n]+)"')
REPO_FIXTURE_RE = re.compile(r'"(\.\./\.\./(?:docs|tools)/[^"{\n]+)"')

ENV_ALLOWLIST = (
    'PATH', 'HOME', 'USER', 'LOGNAME', 'TMPDIR', 'TERM', 'LANG', 'SHELL',
    'RUSTUP_HOME', 'CARGO_HOME', 'SDKROOT', 'DEVELOPER_DIR',
)

# Non-semantic diagnostic keys stripped when comparing walker rows.
ROW_DIAGNOSTIC_KEYS = frozenset({'wall_ms', 'cpu_ms', 'host', 'pid', 'timestamp', 'rss_bytes'})

# Every-tick rider fields that must agree between a sparse and a dense walk.
RIDER_KEYS = (
    'states', 'over', 'won', 'defeated', 'victory_type', 'defeat_type',
    'fell', 'arms', 'gates', 'orders_held', 'handlers',
)

INSTALL_HASH_SUBDIRS = ('Data', 'tribes', 'ai/scripts')
INSTALL_MANIFEST_SUBDIRS = ('art',)
INSTALL_OPTIONAL_FILES = ('masks.txt',)


def sha256_file(path: Path) -> str:
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def canonical_json(obj) -> str:
    return json.dumps(obj, sort_keys=True, separators=(',', ':'))


def canonical_sha256(obj) -> str:
    return hashlib.sha256(canonical_json(obj).encode('utf-8')).hexdigest()


def binary_stamp(path: Path) -> tuple[int, int, int, int]:
    st = Path(path).stat()
    return (st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns)


def slug(text: str) -> str:
    return re.sub(r'[^A-Za-z0-9._-]+', '_', text).strip('_') or 'unnamed'


def scrub_env(
    base_env: dict[str, str] | None = None,
    *,
    install: Path | None = None,
    audit_dir: Path | None = None,
    walker: bool = False,
    gamelog_dir: Path | None = None,
    extra_fingerprint: dict[str, str] | None = None,
) -> tuple[dict[str, str], dict[str, str]]:
    """Build a canonical scrubbed environment so stray RON_* / ATTRITION_* /
    DYLD_* variables cannot silently alter a cached step or walk."""
    src = os.environ if base_env is None else base_env
    clean: dict[str, str] = {}
    for key in ENV_ALLOWLIST:
        if key in src:
            clean[key] = src[key]
    for key, val in src.items():
        if key.startswith('LC_'):
            clean[key] = val
    fingerprint: dict[str, str] = {'profile': 'release', 'platform': sys.platform}
    if install is not None:
        clean['RON_INSTALL'] = str(Path(install).resolve())
        fingerprint['has_install'] = '1'
    if audit_dir is not None:
        clean['RON_FIXTURE_AUDIT_DIR'] = str(audit_dir)
        fingerprint['audited'] = '1'
    if gamelog_dir is not None:
        clean['RON_GAMELOG_DIR'] = str(Path(gamelog_dir).resolve())
    if walker and sys.platform == 'darwin':
        # Prevent macOS allocator retention across 368 sequential games in one process.
        clean['MallocLargeCache'] = '0'
        fingerprint['MallocLargeCache'] = '0'
    if extra_fingerprint:
        fingerprint.update(extra_fingerprint)
    return clean, fingerprint


def hash_install(install: Path) -> tuple[str, list[list[str]]]:
    """Hash every game-rule/data/tribe/script file under `install`, plus a
    sorted relative listing of `art/` (covering `BuildLook::new`'s existence
    checks without hashing gigabytes of textures)."""
    root = Path(install).resolve()
    entries: list[list[str]] = []
    for rel_file in INSTALL_OPTIONAL_FILES:
        p = root / rel_file
        if p.is_file():
            entries.append([str(p), sha256_file(p)])
        else:
            entries.append([str(p), 'MISSING'])
    for sub in INSTALL_HASH_SUBDIRS:
        base = root / sub
        if not base.is_dir():
            entries.append([str(base), 'MISSING_DIR'])
            continue
        for p in sorted(base.rglob('*')):
            if p.is_file():
                entries.append([str(p), sha256_file(p)])
    for sub in INSTALL_MANIFEST_SUBDIRS:
        base = root / sub
        if not base.is_dir():
            continue
        names = sorted(
            str(p.relative_to(root))
            for p in base.rglob('*')
            if p.is_file()
        )
        entries.append([f'manifest:{base}', canonical_sha256(names)])
    entries.sort(key=lambda pair: pair[0])
    return canonical_sha256(entries), entries


def parse_fixture_audit(audit_dir: Path, *, gamelog_dir: Path | None = None) -> dict:
    """Read `*.tsv`, `*.logs`, and `*.sets` emitted into `RON_FIXTURE_AUDIT_DIR`."""
    directory = Path(audit_dir)
    if not directory.is_dir():
        return {
            'observed_requests': 0,
            'missing_fixtures': 0,
            'present_paths': [],
            'missing_names': [],
            'log_paths': [],
            'set_paths': [],
        }
    present: set[Path] = set()
    missing: set[str] = set()
    requests = 0
    default_logs = gamelog_dir or (
        Path.home() / 'ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs'
    )
    for path in sorted(directory.glob('*.tsv')):
        with path.open() as stream:
            for lineno, line in enumerate(stream, 1):
                cols = line.rstrip('\n').split('\t')
                if not line.endswith('\n') or len(cols) != 3 or cols[0] not in ('0', '1'):
                    raise ValueError(f'malformed fixture audit: {path}:{lineno}')
                try:
                    name = bytes.fromhex(cols[1]).decode('utf-8')
                    test = bytes.fromhex(cols[2]).decode('utf-8')
                except ValueError as exc:
                    raise ValueError(f'malformed fixture audit hex: {path}:{lineno}') from exc
                if not name or not test:
                    raise ValueError(f'empty fixture audit field: {path}:{lineno}')
                requests += 1
                if cols[0] == '1':
                    p = Path(name)
                    if not p.is_absolute():
                        p = default_logs / name
                    present.add(p)
                else:
                    missing.add(name)
    log_paths: set[Path] = set()
    for path in sorted(directory.glob('*.logs')):
        with path.open() as stream:
            for line in stream:
                cols = line.rstrip('\n').split('\t')
                if len(cols) == 3:
                    try:
                        log_paths.add(Path(bytes.fromhex(cols[1]).decode('utf-8')))
                    except ValueError:
                        pass
    set_paths: set[Path] = set()
    for path in sorted(directory.glob('*.sets')):
        with path.open() as stream:
            for line in stream:
                cols = line.rstrip('\n').split('\t')
                if len(cols) == 4:
                    try:
                        set_paths.add(Path(bytes.fromhex(cols[1]).decode('utf-8')))
                    except ValueError:
                        pass
    all_present = sorted(present | log_paths | set_paths)
    return {
        'observed_requests': requests,
        'missing_fixtures': len(missing),
        'present_paths': all_present,
        'missing_names': sorted(missing),
        'log_paths': sorted(log_paths),
        'set_paths': sorted(set_paths),
    }


def discover_crate_fixtures(package: str, root: Path, home: Path | None = None) -> list[Path]:
    """Discover literal external fixture files referenced by a crate's sources.

    `rondata::testenv::fixture_audit` is `#[cfg(test)] pub(crate)` inside
    `crates/rondata`, so non-`rondata` test binaries (`client`, `sim`, `render`,
    `app`) emit zero `.tsv` rows into `RON_FIXTURE_AUDIT_DIR`. This scans only
    literal file paths (never recursing into archive roots) so those binaries
    still key on the fixtures they actually read.
    """
    crate_dir = Path(root) / 'crates' / package
    if not crate_dir.is_dir():
        return []
    home_dir = Path.home() if home is None else Path(home)
    found: set[Path] = set()
    for src in sorted(crate_dir.rglob('*.rs')):
        text = src.read_text(errors='replace')
        for match in HOME_FIXTURE_RE.finditer(text):
            cand = home_dir / match.group(1)
            if cand.is_file():
                found.add(cand.resolve())
        for match in REPO_FIXTURE_RE.finditer(text):
            cand = (crate_dir / match.group(1)).resolve()
            if cand.is_file():
                found.add(cand)
    return sorted(found)


def hash_fixture_paths(paths: list[Path]) -> list[list[str]]:
    out: list[list[str]] = []
    seen: set[str] = set()
    for p in sorted({Path(x) for x in paths}, key=lambda x: str(x)):
        key = str(p)
        if key in seen:
            continue
        seen.add(key)
        if p.is_file():
            out.append([key, sha256_file(p)])
        else:
            out.append([key, 'MISSING'])
    return out


def compute_step_key(
    *,
    step_name: str,
    binary_sha256: str,
    args: list[str],
    env_fingerprint: dict[str, str],
    fixtures: list[list[str]],
) -> str:
    return canonical_sha256({
        'schema': CACHE_SCHEMA,
        'kind': 'step',
        'step': step_name,
        'binary_sha256': binary_sha256,
        'args': list(args),
        'env': env_fingerprint,
        'fixtures': sorted(fixtures, key=lambda pair: pair[0]),
    })


def compute_row_key(
    *,
    walker_sha256: str,
    stride: int,
    game: str,
    recording_sha256: str,
    take_sha256: str | None,
    receipt_sha256: str | None,
    install_sha256: str,
    spec_sha256: str | None = None,
) -> str:
    return canonical_sha256({
        'schema': CACHE_SCHEMA,
        'kind': 'row',
        'walker_sha256': walker_sha256,
        'stride': int(stride),
        'game': game,
        'recording_sha256': recording_sha256,
        'take_sha256': take_sha256,
        'receipt_sha256': receipt_sha256,
        'install_sha256': install_sha256,
        'spec_sha256': spec_sha256,
    })


def rehash_fixture_entry(entry_pair: list[str]) -> list[str]:
    """Recompute the hash for a single `[path_or_manifest, old_hash]` pair."""
    target = entry_pair[0]
    if target.startswith('manifest:'):
        base = Path(target.removeprefix('manifest:'))
        if not base.is_dir():
            return [target, 'MISSING_DIR']
        root = base.parent
        names = sorted(str(p.relative_to(root)) for p in base.rglob('*') if p.is_file())
        return [target, canonical_sha256(names)]
    p = Path(target)
    if p.is_file():
        return [target, sha256_file(p)]
    if p.is_dir():
        return [target, 'IS_DIR']
    return [target, 'MISSING_DIR' if entry_pair[1] == 'MISSING_DIR' else 'MISSING']


def atomic_write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.parent / f'.{path.name}.{os.getpid()}.{time.monotonic_ns()}.tmp'
    tmp.write_text(json.dumps(data, indent=2, sort_keys=True) + '\n')
    os.replace(tmp, path)


class CacheStore:
    """Content-addressed verdict and walk-row cache on disk."""

    def __init__(self, directory: Path):
        self.root = Path(directory)
        self.steps_dir = self.root / 'steps'
        self.rows_dir = self.root / 'rows'
        self.receipts_dir = self.root / 'receipts'

    def step_path(self, step_name: str) -> Path:
        return self.steps_dir / f'{slug(step_name)}.json'

    def row_path(self, game: str, stride: int) -> Path:
        return self.rows_dir / f'{slug(game)}-s{int(stride)}.json'

    def load_step(self, step_name: str) -> dict | None:
        path = self.step_path(step_name)
        if not path.is_file():
            return None
        try:
            data = json.loads(path.read_text())
        except (OSError, ValueError):
            return None
        return data if isinstance(data, dict) and data.get('schema') == CACHE_SCHEMA else None

    def check_step(
        self,
        *,
        step_name: str,
        binary_path: Path,
        args: list[str],
        env_fingerprint: dict[str, str],
        required_fixtures: list[list[str]] | None = None,
    ) -> tuple[bool, str | None, str, dict | None]:
        """Verify whether the kept verdict for `step_name` still matches every
        recorded input byte-for-byte. Returns `(hit, key, reason, entry)`."""
        entry = self.load_step(step_name)
        if entry is None:
            return False, None, 'no kept verdict', None
        if entry.get('verdict') != 'ok':
            return False, None, f"kept verdict is {entry.get('verdict')!r}", entry
        if entry.get('missing_fixtures', 0) != 0:
            return False, None, 'kept verdict had missing fixtures', entry
        bin_sha = sha256_file(binary_path)
        if bin_sha != entry.get('binary_sha256'):
            return (
                False, None,
                f"binary changed ({str(entry.get('binary_sha256'))[:12]} -> {bin_sha[:12]})",
                entry,
            )
        if list(args) != entry.get('args'):
            return False, None, 'selection args changed', entry
        if env_fingerprint != entry.get('env'):
            return False, None, 'environment fingerprint changed', entry
        old_fixtures = entry.get('fixtures', [])
        rehashed: list[list[str]] = []
        for pair in old_fixtures:
            now = rehash_fixture_entry(pair)
            if now[1] != pair[1]:
                return (
                    False, None,
                    f"fixture changed: {pair[0]} ({pair[1][:12]} -> {now[1][:12]})",
                    entry,
                )
            rehashed.append(now)
        if required_fixtures is not None:
            recorded_map = {p: h for p, h in rehashed}
            for req_p, req_h in required_fixtures:
                if req_p not in recorded_map:
                    return False, None, f'new fixture not in kept key: {req_p}', entry
                if recorded_map[req_p] != req_h:
                    return (
                        False, None,
                        f'fixture changed: {req_p} ({recorded_map[req_p][:12]} -> {req_h[:12]})',
                        entry,
                    )
        key = compute_step_key(
            step_name=step_name,
            binary_sha256=bin_sha,
            args=args,
            env_fingerprint=env_fingerprint,
            fixtures=rehashed,
        )
        if key != entry.get('key'):
            return False, key, 'recomputed step key mismatch', entry
        return True, key, 'kept', entry

    def save_step(self, record: dict) -> Path:
        path = self.step_path(record['step'])
        atomic_write_json(path, record)
        return path

    def load_row(self, game: str, stride: int) -> dict | None:
        path = self.row_path(game, stride)
        if not path.is_file():
            return None
        try:
            data = json.loads(path.read_text())
        except (OSError, ValueError):
            return None
        return data if isinstance(data, dict) and data.get('schema') == CACHE_SCHEMA else None

    def check_row(self, game: str, stride: int, expected_key: str) -> tuple[bool, dict | None]:
        entry = self.load_row(game, stride)
        if entry is None:
            return False, None
        if entry.get('key') != expected_key:
            return False, entry
        if entry.get('row', {}).get('status') != 'ok':
            return False, entry
        if entry.get('row', {}).get('verdict', 'ok') != 'ok':
            return False, entry
        return True, entry

    def save_row(self, *, game: str, stride: int, key: str, row: dict, inputs: dict) -> Path:
        path = self.row_path(game, stride)
        atomic_write_json(path, {
            'schema': CACHE_SCHEMA,
            'kind': 'row',
            'game': game,
            'stride': int(stride),
            'key': key,
            'inputs': inputs,
            'row': row,
            'saved_at': round(time.time(), 3),
        })
        return path


def select_spot_checks(commit_sha: str, kept_games: list[str], count: int = DEFAULT_SPOT_CHECK) -> list[str]:
    """Choose up to `count` kept games deterministically from `commit_sha`."""
    if count <= 0 or not kept_games:
        return []
    ranked = sorted(
        kept_games,
        key=lambda g: (hashlib.sha256(f'{commit_sha}:{g}'.encode('utf-8')).hexdigest(), g),
    )
    return ranked[: min(count, len(ranked))]


def normalize_row(row: dict) -> dict:
    return {k: v for k, v in row.items() if k not in ROW_DIAGNOSTIC_KEYS}


def diff_dicts(kept: dict, fresh: dict) -> list[str]:
    diffs: list[str] = []
    for k in sorted(set(kept) | set(fresh)):
        if kept.get(k) != fresh.get(k):
            diffs.append(f'{k}: kept={kept.get(k)!r} fresh={fresh.get(k)!r}')
    return diffs


def check_dense_vs_kept_sparse(dense_row: dict, sparse_row: dict) -> list[str]:
    """Check whether a fresh dense walk contradicts a kept sparse row.

    Every-tick rider fields must match identically. A checksum parting found
    only on an unsampled state (`frame % stride != 0` and not `0` or `last`)
    is a sparse blind spot, not cache drift; a parting on a sampled state that
    the sparse row missed IS cache drift.
    """
    diffs: list[str] = []
    for k in RIDER_KEYS:
        if k in sparse_row and sparse_row.get(k) != dense_row.get(k):
            diffs.append(f'{k}: kept_sparse={sparse_row.get(k)!r} fresh_dense={dense_row.get(k)!r}')
    stride = int(sparse_row.get('stride') or DEFAULT_LANDING_STRIDE)
    states = dense_row.get('states')
    last = (states - 1) if isinstance(states, int) and states > 0 else None
    dense_first = dense_row.get('first') or []
    sparse_first = sparse_row.get('first') or []
    if isinstance(dense_first, list) and isinstance(sparse_first, list) and len(dense_first) == len(sparse_first):
        for idx, (df, sf) in enumerate(zip(dense_first, sparse_first)):
            if df is None and sf is not None:
                diffs.append(f'first[{idx}]: kept_sparse={sf!r} fresh_dense=None')
            elif df is not None and sf is None:
                frame = df[0] if isinstance(df, (list, tuple)) and df else df
                if isinstance(frame, int) and (frame == 0 or frame == last or frame % stride == 0):
                    diffs.append(f'first[{idx}]: kept_sparse=None fresh_dense={df!r} (sampled frame)')
    return diffs


def parse_libtest_output(text: str) -> dict:
    matches = list(VERDICT_RE.finditer(text))
    failed_tests = FAILED_TEST_RE.findall(text)
    cpu_match = TIME_CPU_RE.search(text)
    rss_match = TIME_RSS_RE.search(text)
    ins_match = TIME_INS_RE.search(text)
    passed = sum(int(m.group(2)) for m in matches)
    failed = sum(int(m.group(3)) for m in matches)
    ignored = sum(int(m.group(4)) for m in matches)
    status = None
    if len(matches) == 1:
        status = matches[0].group(1)
    elif len(matches) > 1:
        status = 'FAILED' if any(m.group(1) == 'FAILED' for m in matches) else 'ok'
    return {
        'verdicts': len(matches),
        'status': status,
        'passed': passed,
        'failed': failed,
        'ignored': ignored,
        'failed_tests': failed_tests,
        'user_s': float(cpu_match.group(2)) if cpu_match else None,
        'sys_s': float(cpu_match.group(3)) if cpu_match else None,
        'rss_bytes': int(rss_match.group(1)) if rss_match else None,
        'instructions': int(ins_match.group(1)) if ins_match else None,
    }


def wrap_budget(
    command: list[str],
    *,
    use_admission: bool,
    cpu: int,
    memory_mib: int,
    limit_mib: int | None = None,
    timeout: int | None = None,
    drain: bool = False,
) -> list[str]:
    if not use_admission or resource_budget.admission_off():
        return command
    prefix = [
        sys.executable,
        str(ROOT / 'tools/resource_budget.py'),
        '--cpu', str(cpu),
        '--memory-mib', str(memory_mib),
    ]
    if limit_mib is not None:
        prefix += ['--limit-mib', str(limit_mib)]
    if timeout is not None:
        prefix += ['--timeout', str(timeout)]
    if drain:
        prefix.append('--drain')
    return prefix + ['--'] + command


def default_run(command: list[str], *, cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess:
    return subprocess.run(
        command,
        cwd=cwd,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors='replace',
    )


def discover_cargo_binaries(
    *,
    cwd: Path,
    env: dict[str, str],
    packages: list[str] = (),
    use_admission: bool = True,
    cpu: int = 8,
    memory_mib: int = 8192,
    limit_mib: int = 32768,
    timeout: int = 1800,
    run_fn=default_run,
) -> tuple[int, list[dict], str]:
    """Run `cargo test --release --no-run --message-format=json` and return
    `(exit_code, targets, stderr_and_stdout)`."""
    cmd = ['cargo', 'test', '--release', '--no-run', '--message-format=json']
    if packages:
        for pkg in packages:
            cmd += ['-p', pkg]
    else:
        cmd.append('--workspace')
    wrapped = wrap_budget(
        cmd,
        use_admission=use_admission,
        cpu=cpu,
        memory_mib=memory_mib,
        limit_mib=limit_mib,
        timeout=timeout,
    )
    proc = run_fn(wrapped, cwd=cwd, env=env)
    if proc.returncode != 0:
        return proc.returncode, [], proc.stdout or ''
    targets: list[dict] = []
    seen: set[str] = set()
    for line in (proc.stdout or '').splitlines():
        if not line.startswith('{'):
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if (
            row.get('reason') == 'compiler-artifact'
            and row.get('executable')
            and row.get('profile', {}).get('test')
        ):
            exe = row['executable']
            if exe in seen:
                continue
            seen.add(exe)
            target = row['target']
            kind = target['kind'][0] if target.get('kind') else 'test'
            name = target['name']
            pkg = Path(row['manifest_path']).parent.name if row.get('manifest_path') else name
            targets.append({
                'step': f'{kind}:{name}',
                'package': pkg,
                'name': name,
                'kind': kind,
                'executable': Path(exe),
                'src_path': target.get('src_path', ''),
            })
    return 0, targets, proc.stdout or ''


def run_test_binary(
    *,
    step_name: str,
    package: str,
    binary_path: Path,
    selection_args: list[str],
    test_threads: int,
    cwd: Path,
    install: Path | None,
    cache: CacheStore | None,
    mode: str,
    require_fixtures: bool = True,
    extra_fixtures: list[Path] = (),
    use_admission: bool = True,
    cpu: int = 4,
    memory_mib: int = 6144,
    limit_mib: int = 16384,
    timeout: int = 1800,
    drain: bool = False,
    home: Path | None = None,
    run_fn=default_run,
    out=sys.stdout,
) -> dict:
    """Execute or reuse one compiled Rust test binary under its content key."""
    binary_path = Path(binary_path)
    t0 = time.monotonic()
    install_entries: list[list[str]] = []
    if install is not None:
        _, install_entries = hash_install(install)
    discovered = discover_crate_fixtures(package, cwd, home=home)
    discovered_entries = hash_fixture_paths(discovered + [Path(p) for p in extra_fixtures])
    pre_required = sorted(
        {p: h for p, h in (install_entries + discovered_entries)}.items(),
        key=lambda kv: kv[0],
    )
    pre_required_list = [[p, h] for p, h in pre_required]

    _, env_fp = scrub_env(
        install=install,
        audit_dir=Path('/audit-placeholder'),
        extra_fingerprint={'require_fixtures': '1' if require_fixtures else '0'},
    )

    kept_entry = None
    if cache is not None and mode == 'landing':
        hit, key, reason, kept_entry = cache.check_step(
            step_name=step_name,
            binary_path=binary_path,
            args=selection_args,
            env_fingerprint=env_fp,
            required_fixtures=pre_required_list,
        )
        if hit and key is not None and kept_entry is not None:
            print(
                f"KEPT {step_name} key={key[:16]} "
                f"(binary={kept_entry['binary_sha256'][:12]}, "
                f"fixtures={len(kept_entry.get('fixtures', []))})",
                file=out, flush=True,
            )
            return {
                'step': step_name,
                'kept': True,
                'exit': EXIT_OK,
                'verdict': 'ok',
                'key': key,
                'binary_sha256': kept_entry['binary_sha256'],
                'fixtures_count': len(kept_entry.get('fixtures', [])),
                'wall_s': round(time.monotonic() - t0, 3),
                'passed': kept_entry.get('passed'),
                'failed': 0,
            }
        print(f'RUN {step_name}: refused kept verdict ({reason})', file=out, flush=True)
    elif cache is not None and mode == 'pass':
        _, _, _, kept_entry = cache.check_step(
            step_name=step_name,
            binary_path=binary_path,
            args=selection_args,
            env_fingerprint=env_fp,
            required_fixtures=pre_required_list,
        )

    before_sha = sha256_file(binary_path)
    before_stamp = binary_stamp(binary_path)

    with tempfile.TemporaryDirectory(prefix=f'gate-audit-{slug(step_name)}-') as tmp_audit:
        audit_dir = Path(tmp_audit)
        clean_env, env_fp = scrub_env(
            install=install,
            audit_dir=audit_dir,
            extra_fingerprint={'require_fixtures': '1' if require_fixtures else '0'},
        )
        raw_cmd = [
            '/usr/bin/time', '-l', str(binary_path),
            f'--test-threads={test_threads}', *selection_args,
        ]
        cmd = wrap_budget(
            raw_cmd,
            use_admission=use_admission,
            cpu=cpu,
            memory_mib=memory_mib,
            limit_mib=limit_mib,
            timeout=timeout,
            drain=drain,
        )
        proc = run_fn(cmd, cwd=cwd, env=clean_env)
        audit = parse_fixture_audit(audit_dir)

    after_sha = sha256_file(binary_path)
    after_stamp = binary_stamp(binary_path)
    parsed = parse_libtest_output(proc.stdout or '')
    wall_s = round(time.monotonic() - t0, 3)

    audit_entries = hash_fixture_paths(audit['present_paths'])
    combined_map = {p: h for p, h in pre_required_list}
    for p, h in audit_entries:
        combined_map[p] = h
    fixtures = [[p, h] for p, h in sorted(combined_map.items())]

    key = compute_step_key(
        step_name=step_name,
        binary_sha256=before_sha,
        args=selection_args,
        env_fingerprint=env_fp,
        fixtures=fixtures,
    )

    infra_error = None
    if before_sha != after_sha or before_stamp != after_stamp:
        infra_error = f'{step_name}: test executable changed during run'
    elif proc.returncode == 0 and parsed['verdicts'] != 1:
        infra_error = f'{step_name}: exited 0 with {parsed["verdicts"]} libtest verdicts (expected 1)'
    elif require_fixtures and audit['missing_fixtures'] > 0:
        infra_error = (
            f"{step_name}: {audit['missing_fixtures']} missing fixture(s): "
            f"{', '.join(audit['missing_names'][:5])}"
        )

    if infra_error is not None:
        exit_code = EXIT_INFRA
        verdict = 'infra'
    elif proc.returncode == 0 and parsed['status'] == 'ok' and parsed['failed'] == 0:
        exit_code = EXIT_OK
        verdict = 'ok'
    elif proc.returncode in (1, 101) or parsed['failed'] > 0:
        exit_code = EXIT_RED
        verdict = 'FAILED'
    else:
        exit_code = EXIT_INFRA
        verdict = 'infra'

    cache_drift = None
    if mode == 'pass' and kept_entry is not None and kept_entry.get('key') == key:
        if kept_entry.get('verdict') != verdict:
            cache_drift = (
                f"CACHE DRIFT {step_name} key={key[:16]}: "
                f"kept={kept_entry.get('verdict')!r} fresh={verdict!r}"
            )
            exit_code = EXIT_CACHE_DRIFT
            print(cache_drift, file=out, flush=True)

    record = {
        'schema': CACHE_SCHEMA,
        'kind': 'step',
        'step': step_name,
        'key': key,
        'binary': str(binary_path),
        'binary_sha256': before_sha,
        'args': list(selection_args),
        'env': env_fp,
        'fixtures': fixtures,
        'audit_requests': audit['observed_requests'],
        'missing_fixtures': audit['missing_fixtures'],
        'verdict': verdict,
        'passed': parsed['passed'],
        'failed': parsed['failed'],
        'ignored': parsed['ignored'],
        'failed_tests': parsed['failed_tests'],
        'wall_s': wall_s,
        'user_s': parsed['user_s'],
        'sys_s': parsed['sys_s'],
        'rss_bytes': parsed['rss_bytes'],
        'instructions': parsed['instructions'],
        'saved_at': round(time.time(), 3),
    }

    if cache is not None and mode == 'landing' and exit_code == EXIT_OK:
        cache.save_step(record)

    status_tag = verdict.upper() if cache_drift is None else 'CACHE_DRIFT'
    print(
        f'{status_tag} {step_name} key={key[:16]} '
        f'({parsed["passed"]} passed, {parsed["failed"]} failed, '
        f'{len(fixtures)} fixtures, {wall_s:.2f}s)',
        file=out, flush=True,
    )
    if infra_error:
        print(f'  infra: {infra_error}', file=out, flush=True)
    for ft in parsed['failed_tests'][:10]:
        print(f'  failed: {ft}', file=out, flush=True)

    return {
        'step': step_name,
        'kept': False,
        'exit': exit_code,
        'verdict': verdict,
        'key': key,
        'binary_sha256': before_sha,
        'fixtures_count': len(fixtures),
        'audit_requests': audit['observed_requests'],
        'missing_fixtures': audit['missing_fixtures'],
        'wall_s': wall_s,
        'user_s': parsed['user_s'],
        'sys_s': parsed['sys_s'],
        'rss_bytes': parsed['rss_bytes'],
        'instructions': parsed['instructions'],
        'passed': parsed['passed'],
        'failed': parsed['failed'],
        'failed_tests': parsed['failed_tests'],
        'infra_error': infra_error,
        'cache_drift': cache_drift,
    }


def load_game_manifest(manifest_path: Path) -> list[dict]:
    """Load game descriptors from a JSON manifest:
    `[{"game": "row2072", "recording": "...", "take": "...", "receipt": "..."}]`."""
    raw = json.loads(Path(manifest_path).read_text())
    games = raw['games'] if isinstance(raw, dict) and 'games' in raw else raw
    if not isinstance(games, list):
        raise ValueError('game manifest must be a list or {"games": [...]}')
    seen: set[str] = set()
    out: list[dict] = []
    for entry in games:
        name = entry['game']
        if name in seen:
            raise ValueError(f'duplicate game in manifest: {name}')
        seen.add(name)
        out.append(entry)
    return out


def hash_game_inputs(entry: dict, *, walker_sha256: str, stride: int, install_sha256: str, spec_sha256: str | None) -> tuple[str, dict]:
    rec_path = Path(entry['recording'])
    if not rec_path.is_file():
        raise FileNotFoundError(f"missing recording for {entry['game']}: {rec_path}")
    rec_sha = sha256_file(rec_path)

    take_sha = None
    take_val = entry.get('take')
    if take_val:
        tp = Path(take_val)
        if tp.is_file():
            take_sha = sha256_file(tp)
        else:
            sums = Path(str(tp) + '.sums')
            if sums.is_file():
                take_sha = sha256_file(sums)
            else:
                raise FileNotFoundError(f"missing take for {entry['game']}: {tp}")

    receipt_sha = None
    receipt_val = entry.get('receipt')
    if receipt_val:
        rp = Path(receipt_val)
        if rp.is_file():
            receipt_sha = sha256_file(rp)
        else:
            receipt_sha = 'MISSING'
    elif take_val:
        cand = Path(take_val).parent.parent / 'receipt.json'
        if cand.is_file():
            receipt_sha = sha256_file(cand)

    key = compute_row_key(
        walker_sha256=walker_sha256,
        stride=stride,
        game=entry['game'],
        recording_sha256=rec_sha,
        take_sha256=take_sha,
        receipt_sha256=receipt_sha,
        install_sha256=install_sha256,
        spec_sha256=spec_sha256,
    )
    inputs = {
        'recording': str(rec_path),
        'recording_sha256': rec_sha,
        'take': str(take_val) if take_val else None,
        'take_sha256': take_sha,
        'receipt_sha256': receipt_sha,
        'install_sha256': install_sha256,
        'spec_sha256': spec_sha256,
    }
    return key, inputs


def invoke_walker(
    *,
    walker_path: Path,
    install: Path,
    games: list[str],
    stride: int,
    threads: int,
    cwd: Path,
    spec_path: Path | None = None,
    use_admission: bool = True,
    cpu: int = LANDING_CPU_SLOTS,
    memory_mib: int = LANDING_MEMORY_MIB,
    limit_mib: int = LANDING_LIMIT_MIB,
    timeout: int = LANDING_TIMEOUT_S,
    drain: bool = False,
    run_fn=default_run,
) -> dict:
    """Invoke the item-5767 walker binary on `games` and enforce strict 1:1
    JSONL row completeness and binary-hash stability."""
    if not games:
        return {'exit': EXIT_OK, 'rows': {}, 'errors': [], 'wall_s': 0.0}
    walker_path = Path(walker_path)
    before_sha = sha256_file(walker_path)
    before_stamp = binary_stamp(walker_path)
    t0 = time.monotonic()

    clean_env, _ = scrub_env(install=install, walker=True)
    with tempfile.TemporaryDirectory(prefix='gate-walk-') as tmp:
        cmd = [
            str(walker_path),
            '--install', str(Path(install).resolve()),
            '--stride', str(stride),
            '--threads', str(threads),
        ]
        if spec_path is not None:
            cmd += ['--spec', str(Path(spec_path).resolve())]
        if len(games) > 64:
            gfile = Path(tmp) / 'games.txt'
            gfile.write_text('\n'.join(games) + '\n')
            cmd += ['--games-file', str(gfile)]
        else:
            cmd += ['--games', ','.join(games)]
        wrapped = wrap_budget(
            cmd,
            use_admission=use_admission,
            cpu=cpu,
            memory_mib=memory_mib,
            limit_mib=limit_mib,
            timeout=timeout,
            drain=drain,
        )
        proc = run_fn(wrapped, cwd=cwd, env=clean_env)

    after_sha = sha256_file(walker_path)
    after_stamp = binary_stamp(walker_path)
    wall_s = round(time.monotonic() - t0, 3)

    rows: dict[str, dict] = {}
    errors: list[str] = []
    if before_sha != after_sha or before_stamp != after_stamp:
        errors.append('walker executable changed during run')

    for lineno, line in enumerate((proc.stdout or '').splitlines(), 1):
        stripped = line.strip()
        if not stripped:
            continue
        if not stripped.startswith('{'):
            continue
        try:
            row = json.loads(stripped)
        except ValueError as exc:
            errors.append(f'malformed walker JSONL line {lineno}: {exc}')
            continue
        if not isinstance(row, dict) or 'game' not in row:
            errors.append(f'walker JSONL line {lineno} missing "game"')
            continue
        name = row['game']
        if name in rows:
            errors.append(f'duplicate walker row for game {name}')
            continue
        rows[name] = row

    expected = set(games)
    missing = sorted(expected - set(rows))
    unexpected = sorted(set(rows) - expected)
    if missing:
        errors.append(f'missing walker rows ({len(missing)}): {", ".join(missing[:10])}')
    if unexpected:
        errors.append(f'unexpected walker rows ({len(unexpected)}): {", ".join(unexpected[:10])}')

    panics = [g for g, r in rows.items() if r.get('status') not in (None, 'ok')]
    if panics:
        errors.append(f'walker error/panic in {len(panics)} game(s): {", ".join(sorted(panics)[:10])}')

    reds = [g for g, r in rows.items() if r.get('status', 'ok') == 'ok' and r.get('verdict', 'ok') != 'ok']

    if errors or (proc.returncode != 0 and not reds):
        exit_code = EXIT_INFRA
    elif reds or proc.returncode != 0:
        exit_code = EXIT_RED
    else:
        exit_code = EXIT_OK

    return {
        'exit': exit_code,
        'returncode': proc.returncode,
        'rows': rows,
        'reds': sorted(reds),
        'panics': sorted(panics),
        'errors': errors,
        'wall_s': wall_s,
    }


def git_common_dir(cwd: Path) -> Path:
    out = subprocess.check_output(
        ['git', 'rev-parse', '--git-common-dir'], cwd=cwd, text=True
    ).strip()
    p = Path(out)
    return p if p.is_absolute() else (cwd / p).resolve()


def resolve_commit(sha: str, cwd: Path) -> str:
    return subprocess.check_output(
        ['git', 'rev-parse', '--verify', f'{sha}^{{commit}}'], cwd=cwd, text=True
    ).strip()


@contextlib.contextmanager
def gate_tree_lock(lock_path: Path, env: dict[str, str] | None = None):
    """Exclusive flock on `<git-common-dir>/gate-run.lock` (alone on gate tree)."""
    environ = os.environ if env is None else env
    if environ.get(GATE_RUN_LOCK_ENV) == '1':
        yield
        return
    lock_path.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(lock_path, os.O_RDWR | os.O_CREAT, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        yield
    finally:
        os.close(fd)


def checkout_gate_tree(gate_tree: Path, sha: str) -> None:
    if not gate_tree.is_dir():
        raise FileNotFoundError(f'gate tree does not exist: {gate_tree}')
    subprocess.run(
        ['git', 'checkout', '-q', '--detach', sha],
        cwd=gate_tree, check=True,
    )
    actual = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=gate_tree, text=True).strip()
    if actual != sha:
        raise RuntimeError(f'gate tree HEAD {actual} != requested {sha}')


def run_games_for_mode(
    *,
    mode: str,
    commit_sha: str,
    walker_path: Path,
    install: Path,
    manifest: list[dict],
    stride: int,
    spot_check: int,
    threads: int,
    cwd: Path,
    cache: CacheStore | None,
    spec_path: Path | None = None,
    use_admission: bool = True,
    cpu: int = LANDING_CPU_SLOTS,
    memory_mib: int = LANDING_MEMORY_MIB,
    limit_mib: int = LANDING_LIMIT_MIB,
    timeout: int = LANDING_TIMEOUT_S,
    drain: bool = False,
    run_fn=default_run,
    out=sys.stdout,
) -> dict:
    """Execute the walker stage for `reflex`, `landing`, or `pass`."""
    walker_sha = sha256_file(walker_path)
    install_sha, _ = hash_install(install)
    spec_sha = sha256_file(spec_path) if spec_path is not None else None

    keys: dict[str, str] = {}
    inputs_by: dict[str, dict] = {}
    kept_games: list[str] = []
    miss_games: list[str] = []
    kept_rows: dict[str, dict] = {}

    for entry in manifest:
        game = entry['game']
        try:
            k, inp = hash_game_inputs(
                entry,
                walker_sha256=walker_sha,
                stride=stride,
                install_sha256=install_sha,
                spec_sha256=spec_sha,
            )
        except FileNotFoundError as exc:
            print(f'INFRA game {game}: {exc}', file=out, flush=True)
            return {
                'exit': EXIT_INFRA,
                'kept_games': [],
                'ran_games': [],
                'spot_checked': [],
                'cache_drift': [],
                'reds': [],
                'errors': [str(exc)],
            }
        keys[game] = k
        inputs_by[game] = inp
        if mode == 'landing' and cache is not None:
            hit, cached = cache.check_row(game, stride, k)
            if hit and cached is not None:
                kept_games.append(game)
                kept_rows[game] = cached['row']
                print(f'KEPT game {game} key={k[:16]}', file=out, flush=True)
                continue
        miss_games.append(game)

    spot_checked = select_spot_checks(commit_sha, kept_games, spot_check) if mode == 'landing' else []
    to_walk = miss_games + spot_checked
    if spot_checked:
        print(
            f'SPOT-CHECK ({len(spot_checked)} of {len(kept_games)} kept, sha={commit_sha[:12]}): '
            + ', '.join(spot_checked),
            file=out, flush=True,
        )

    walk_res = invoke_walker(
        walker_path=walker_path,
        install=install,
        games=to_walk,
        stride=stride,
        threads=threads,
        cwd=cwd,
        spec_path=spec_path,
        use_admission=use_admission,
        cpu=cpu,
        memory_mib=memory_mib,
        limit_mib=limit_mib,
        timeout=timeout,
        drain=drain,
        run_fn=run_fn,
    )

    if walk_res['errors']:
        for err in walk_res['errors']:
            print(f'INFRA walker: {err}', file=out, flush=True)
        return {
            'exit': EXIT_INFRA,
            'kept_games': kept_games,
            'ran_games': to_walk,
            'spot_checked': spot_checked,
            'cache_drift': [],
            'reds': walk_res['reds'],
            'errors': walk_res['errors'],
        }

    drift_reports: list[str] = []
    sparse_gaps: list[str] = []
    dense_rewalks: dict[str, dict] = {}

    # 1. Landing spot-check comparison against kept rows.
    for game in spot_checked:
        fresh = normalize_row(walk_res['rows'][game])
        kept = normalize_row(kept_rows[game])
        diffs = diff_dicts(kept, fresh)
        if diffs:
            msg = f"CACHE DRIFT game {game} key={keys[game][:16]}: {'; '.join(diffs)}"
            drift_reports.append(msg)
            print(msg, file=out, flush=True)

    # 2. Pass mode: compare every fresh dense row against any previously kept
    #    dense row (same key) and any previously kept sparse row (same inputs).
    if mode == 'pass' and cache is not None:
        for game in to_walk:
            fresh_raw = walk_res['rows'][game]
            fresh = normalize_row(fresh_raw)
            kept_dense = cache.load_row(game, 1)
            if kept_dense is not None and kept_dense.get('key') == keys[game]:
                diffs = diff_dicts(normalize_row(kept_dense['row']), fresh)
                if diffs:
                    msg = f"CACHE DRIFT game {game} key={keys[game][:16]}: {'; '.join(diffs)}"
                    drift_reports.append(msg)
                    print(msg, file=out, flush=True)
            kept_sparse = cache.load_row(game, DEFAULT_LANDING_STRIDE)
            if kept_sparse is not None:
                expected_sparse_key = compute_row_key(
                    walker_sha256=walker_sha,
                    stride=DEFAULT_LANDING_STRIDE,
                    game=game,
                    recording_sha256=inputs_by[game]['recording_sha256'],
                    take_sha256=inputs_by[game]['take_sha256'],
                    receipt_sha256=inputs_by[game]['receipt_sha256'],
                    install_sha256=inputs_by[game]['install_sha256'],
                    spec_sha256=inputs_by[game]['spec_sha256'],
                )
                if kept_sparse.get('key') == expected_sparse_key:
                    diffs = check_dense_vs_kept_sparse(fresh, normalize_row(kept_sparse['row']))
                    if diffs:
                        msg = (
                            f"CACHE DRIFT (dense vs kept sparse) game {game} "
                            f"key={expected_sparse_key[:16]}: {'; '.join(diffs)}"
                        )
                        drift_reports.append(msg)
                        print(msg, file=out, flush=True)
                    elif fresh_raw.get('verdict', 'ok') != 'ok' and kept_sparse['row'].get('verdict', 'ok') == 'ok':
                        gap = f'SPARSE GAP game {game}: part-and-heal missed by stride-{DEFAULT_LANDING_STRIDE}'
                        sparse_gaps.append(gap)
                        print(gap, file=out, flush=True)

    # 3. Sparse-red games in landing mode: re-walk dense for exact first parting.
    reds = list(walk_res['reds'])
    if mode == 'landing' and stride > 1 and reds:
        print(f'RE-WALK DENSE ({len(reds)} sparse-red game(s)): {", ".join(reds)}', file=out, flush=True)
        dense_res = invoke_walker(
            walker_path=walker_path,
            install=install,
            games=reds,
            stride=1,
            threads=min(threads, len(reds)),
            cwd=cwd,
            spec_path=spec_path,
            use_admission=use_admission,
            cpu=cpu,
            memory_mib=memory_mib,
            limit_mib=limit_mib,
            timeout=timeout,
            drain=drain,
            run_fn=run_fn,
        )
        dense_rewalks = dense_res['rows']
        for game in reds:
            row = dense_rewalks.get(game)
            if row:
                print(f'  DENSE {game}: first={row.get("first")}', file=out, flush=True)

    # 4. Cache green miss rows in landing mode (never cache on drift or red).
    if mode == 'landing' and cache is not None and not drift_reports:
        for game in miss_games:
            row = walk_res['rows'][game]
            if row.get('status', 'ok') == 'ok' and row.get('verdict', 'ok') == 'ok':
                cache.save_row(
                    game=game,
                    stride=stride,
                    key=keys[game],
                    row=row,
                    inputs=inputs_by[game],
                )

    if drift_reports:
        exit_code = EXIT_CACHE_DRIFT
    elif reds:
        exit_code = EXIT_RED
    else:
        exit_code = EXIT_OK

    return {
        'exit': exit_code,
        'kept_games': kept_games,
        'ran_games': to_walk,
        'spot_checked': spot_checked,
        'cache_drift': drift_reports,
        'sparse_gaps': sparse_gaps,
        'reds': reds,
        'dense_rewalks': dense_rewalks,
        'errors': [],
        'wall_s': walk_res['wall_s'],
    }


def cmd_reflex(
    *,
    cwd: Path,
    install: Path | None,
    packages: list[str] = (),
    tests: list[str] = (),
    binaries: list[tuple[str, str, Path]] = (),
    walker: Path | None = None,
    games_manifest: Path | None = None,
    games: list[str] = (),
    stride: int = DEFAULT_LANDING_STRIDE,
    test_threads: int = REFLEX_CPU_CAP,
    use_admission: bool = True,
    run_fn=default_run,
    out=sys.stdout,
) -> dict:
    """`reflex`: build, named tests, then named games, stopping at the first red.
    No receipt, no cache writes, bounded admission."""
    t0 = time.monotonic()
    cpu = min(max(1, test_threads), REFLEX_CPU_CAP)
    steps: list[dict] = []

    if binaries:
        targets = [
            {'step': step, 'package': pkg, 'executable': Path(exe)}
            for step, pkg, exe in binaries
        ]
    else:
        clean_env, _ = scrub_env(install=install)
        code, targets, build_out = discover_cargo_binaries(
            cwd=cwd,
            env=clean_env,
            packages=list(packages),
            use_admission=use_admission,
            cpu=cpu,
            memory_mib=REFLEX_MEMORY_MIB,
            limit_mib=REFLEX_LIMIT_MIB,
            timeout=REFLEX_TIMEOUT_S,
            run_fn=run_fn,
        )
        if code != 0:
            print(f'BUILD FAILED (exit {code})', file=out, flush=True)
            if build_out:
                print(build_out[-2000:], file=out, flush=True)
            return {'mode': 'reflex', 'exit': EXIT_INFRA, 'stopped_at': 'build', 'steps': steps}

    if tests:
        for target in targets:
            res = run_test_binary(
                step_name=target['step'],
                package=target['package'],
                binary_path=target['executable'],
                selection_args=list(tests),
                test_threads=cpu,
                cwd=cwd,
                install=install,
                cache=None,
                mode='reflex',
                require_fixtures=False,
                use_admission=use_admission,
                cpu=cpu,
                memory_mib=REFLEX_MEMORY_MIB,
                limit_mib=REFLEX_LIMIT_MIB,
                timeout=REFLEX_TIMEOUT_S,
                run_fn=run_fn,
                out=out,
            )
            steps.append(res)
            if res['exit'] != EXIT_OK:
                return {
                    'mode': 'reflex',
                    'exit': res['exit'],
                    'stopped_at': target['step'],
                    'steps': steps,
                    'wall_s': round(time.monotonic() - t0, 3),
                }

    if walker is not None and games_manifest is not None:
        manifest = load_game_manifest(games_manifest)
        if games:
            wanted = set(games)
            manifest = [g for g in manifest if g['game'] in wanted]
        for entry in manifest:
            res = run_games_for_mode(
                mode='reflex',
                commit_sha='reflex',
                walker_path=walker,
                install=install or (cwd / 'game'),
                manifest=[entry],
                stride=stride,
                spot_check=0,
                threads=cpu,
                cwd=cwd,
                cache=None,
                use_admission=use_admission,
                cpu=cpu,
                memory_mib=REFLEX_MEMORY_MIB,
                limit_mib=REFLEX_LIMIT_MIB,
                timeout=REFLEX_TIMEOUT_S,
                run_fn=run_fn,
                out=out,
            )
            steps.append({'step': f"game:{entry['game']}", **res})
            if res['exit'] != EXIT_OK:
                return {
                    'mode': 'reflex',
                    'exit': res['exit'],
                    'stopped_at': f"game:{entry['game']}",
                    'steps': steps,
                    'wall_s': round(time.monotonic() - t0, 3),
                }

    return {
        'mode': 'reflex',
        'exit': EXIT_OK,
        'stopped_at': None,
        'steps': steps,
        'wall_s': round(time.monotonic() - t0, 3),
    }


def cmd_landing(
    *,
    sha: str,
    caller_cwd: Path,
    gate_tree: Path | None,
    in_place: bool = False,
    install: Path,
    cache_dir: Path = DEFAULT_CACHE_DIR,
    binaries: list[tuple[str, str, Path]] = (),
    packages: list[str] = (),
    skips: list[str] = (),
    extra_fixtures: list[Path] = (),
    walker: Path | None = None,
    games_manifest: Path | None = None,
    spec_path: Path | None = None,
    stride: int = DEFAULT_LANDING_STRIDE,
    spot_check: int = DEFAULT_SPOT_CHECK,
    test_threads: int = LANDING_CPU_SLOTS,
    require_fixtures: bool = True,
    use_admission: bool = True,
    drain: bool = False,
    receipt_path: Path | None = None,
    lock_path: Path | None = None,
    home: Path | None = None,
    run_fn=default_run,
    out=sys.stdout,
) -> dict:
    """`landing <sha>`: alone on the gate tree and host; steps keyed by sha256;
    kept steps printed with key; `spot_check` kept rows walked again by `<sha>`."""
    t0 = time.monotonic()
    resolved_sha = sha if in_place and len(sha) >= 7 and not (caller_cwd / '.git').exists() else resolve_commit(sha, caller_cwd)
    work_cwd = caller_cwd if in_place else (gate_tree or DEFAULT_GATE_TREE)
    lock_file = lock_path or (git_common_dir(caller_cwd) / 'gate-run.lock')
    cache = CacheStore(cache_dir)
    selection = (['--exact'] + [arg for s in skips for arg in ('--skip', s)]) if skips else []

    with gate_tree_lock(lock_file):
        if not in_place:
            checkout_gate_tree(work_cwd, resolved_sha)

        print(f'Landing gate: sha={resolved_sha} tree={work_cwd} stride={stride}', file=out, flush=True)
        step_results: list[dict] = []
        exit_code = EXIT_OK

        if binaries:
            targets = [
                {'step': step, 'package': pkg, 'executable': Path(exe)}
                for step, pkg, exe in binaries
            ]
        else:
            clean_env, _ = scrub_env(install=install)
            code, targets, build_out = discover_cargo_binaries(
                cwd=work_cwd,
                env=clean_env,
                packages=list(packages),
                use_admission=use_admission,
                cpu=min(test_threads, 8),
                memory_mib=8192,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                run_fn=run_fn,
            )
            if code != 0:
                print(f'BUILD FAILED (exit {code})', file=out, flush=True)
                if build_out:
                    print(build_out[-2000:], file=out, flush=True)
                exit_code = EXIT_INFRA
                targets = []

        for target in targets:
            res = run_test_binary(
                step_name=target['step'],
                package=target['package'],
                binary_path=target['executable'],
                selection_args=selection,
                test_threads=test_threads,
                cwd=work_cwd,
                install=install,
                cache=cache,
                mode='landing',
                require_fixtures=require_fixtures,
                extra_fixtures=list(extra_fixtures),
                use_admission=use_admission,
                cpu=min(test_threads, LANDING_CPU_SLOTS),
                memory_mib=LANDING_MEMORY_MIB,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                drain=drain,
                home=home,
                run_fn=run_fn,
                out=out,
            )
            step_results.append(res)
            exit_code = _merge_exit(exit_code, res['exit'])

        walk_summary = None
        if walker is not None and games_manifest is not None and exit_code != EXIT_INFRA:
            manifest = load_game_manifest(games_manifest)
            walk_summary = run_games_for_mode(
                mode='landing',
                commit_sha=resolved_sha,
                walker_path=walker,
                install=install,
                manifest=manifest,
                stride=stride,
                spot_check=spot_check,
                threads=test_threads,
                cwd=work_cwd,
                cache=cache,
                spec_path=spec_path,
                use_admission=use_admission,
                cpu=min(test_threads, LANDING_CPU_SLOTS),
                memory_mib=LANDING_MEMORY_MIB,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                drain=drain,
                run_fn=run_fn,
                out=out,
            )
            exit_code = _merge_exit(exit_code, walk_summary['exit'])

        receipt = {
            'schema': CACHE_SCHEMA,
            'mode': 'landing',
            'sha': resolved_sha,
            'tree': str(work_cwd),
            'stride': stride,
            'spot_check': spot_check,
            'exit': exit_code,
            'wall_s': round(time.monotonic() - t0, 3),
            'steps': step_results,
            'walk': walk_summary,
        }
        dest = receipt_path or (cache.receipts_dir / f'landing-{resolved_sha[:12]}-{int(time.time())}.json')
        atomic_write_json(dest, receipt)
        print(f'Landing verdict: exit {exit_code} ({receipt["wall_s"]:.2f}s) receipt={dest}', file=out, flush=True)
        receipt['receipt_path'] = str(dest)
        return receipt


def cmd_pass(
    *,
    sha: str | None,
    caller_cwd: Path,
    gate_tree: Path | None,
    in_place: bool = False,
    install: Path,
    cache_dir: Path = DEFAULT_CACHE_DIR,
    binaries: list[tuple[str, str, Path]] = (),
    packages: list[str] = (),
    skips: list[str] = (),
    extra_fixtures: list[Path] = (),
    walker: Path | None = None,
    games_manifest: Path | None = None,
    spec_path: Path | None = None,
    test_threads: int = LANDING_CPU_SLOTS,
    require_fixtures: bool = True,
    use_admission: bool = True,
    drain: bool = False,
    receipt_path: Path | None = None,
    lock_path: Path | None = None,
    home: Path | None = None,
    run_fn=default_run,
    out=sys.stdout,
) -> dict:
    """`pass`: everything dense (`stride=1`), nothing kept; a differing kept
    row or verdict is a red of its own kind (`EXIT_CACHE_DRIFT = 3`)."""
    t0 = time.monotonic()
    resolved_sha = (
        sha if (in_place and sha and not (caller_cwd / '.git').exists())
        else resolve_commit(sha or 'HEAD', caller_cwd)
    )
    work_cwd = caller_cwd if in_place else (gate_tree or DEFAULT_GATE_TREE)
    lock_file = lock_path or (git_common_dir(caller_cwd) / 'gate-run.lock')
    cache = CacheStore(cache_dir)
    selection = (['--exact'] + [arg for s in skips for arg in ('--skip', s)]) if skips else []

    with gate_tree_lock(lock_file):
        if not in_place and sha is not None:
            checkout_gate_tree(work_cwd, resolved_sha)

        print(f'Pass gate: sha={resolved_sha} tree={work_cwd} stride=1 (nothing kept)', file=out, flush=True)
        step_results: list[dict] = []
        exit_code = EXIT_OK

        if binaries:
            targets = [
                {'step': step, 'package': pkg, 'executable': Path(exe)}
                for step, pkg, exe in binaries
            ]
        else:
            clean_env, _ = scrub_env(install=install)
            code, targets, build_out = discover_cargo_binaries(
                cwd=work_cwd,
                env=clean_env,
                packages=list(packages),
                use_admission=use_admission,
                cpu=min(test_threads, 8),
                memory_mib=8192,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                run_fn=run_fn,
            )
            if code != 0:
                print(f'BUILD FAILED (exit {code})', file=out, flush=True)
                if build_out:
                    print(build_out[-2000:], file=out, flush=True)
                exit_code = EXIT_INFRA
                targets = []

        for target in targets:
            res = run_test_binary(
                step_name=target['step'],
                package=target['package'],
                binary_path=target['executable'],
                selection_args=selection,
                test_threads=test_threads,
                cwd=work_cwd,
                install=install,
                cache=cache,
                mode='pass',
                require_fixtures=require_fixtures,
                extra_fixtures=list(extra_fixtures),
                use_admission=use_admission,
                cpu=min(test_threads, LANDING_CPU_SLOTS),
                memory_mib=LANDING_MEMORY_MIB,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                drain=drain,
                home=home,
                run_fn=run_fn,
                out=out,
            )
            step_results.append(res)
            exit_code = _merge_exit(exit_code, res['exit'])

        walk_summary = None
        if walker is not None and games_manifest is not None and exit_code != EXIT_INFRA:
            manifest = load_game_manifest(games_manifest)
            walk_summary = run_games_for_mode(
                mode='pass',
                commit_sha=resolved_sha,
                walker_path=walker,
                install=install,
                manifest=manifest,
                stride=1,
                spot_check=0,
                threads=test_threads,
                cwd=work_cwd,
                cache=cache,
                spec_path=spec_path,
                use_admission=use_admission,
                cpu=min(test_threads, LANDING_CPU_SLOTS),
                memory_mib=LANDING_MEMORY_MIB,
                limit_mib=LANDING_LIMIT_MIB,
                timeout=LANDING_TIMEOUT_S,
                drain=drain,
                run_fn=run_fn,
                out=out,
            )
            exit_code = _merge_exit(exit_code, walk_summary['exit'])

        receipt = {
            'schema': CACHE_SCHEMA,
            'mode': 'pass',
            'sha': resolved_sha,
            'tree': str(work_cwd),
            'stride': 1,
            'exit': exit_code,
            'wall_s': round(time.monotonic() - t0, 3),
            'steps': step_results,
            'walk': walk_summary,
        }
        dest = receipt_path or (cache.receipts_dir / f'pass-{resolved_sha[:12]}-{int(time.time())}.json')
        atomic_write_json(dest, receipt)
        print(f'Pass verdict: exit {exit_code} ({receipt["wall_s"]:.2f}s) receipt={dest}', file=out, flush=True)
        receipt['receipt_path'] = str(dest)
        return receipt


def _merge_exit(current: int, new: int) -> int:
    """Precedence: CACHE_DRIFT (3) > INFRA (2) > RED (1) > OK (0)."""
    order = {EXIT_OK: 0, EXIT_RED: 1, EXIT_INFRA: 2, EXIT_CACHE_DRIFT: 3}
    return new if order.get(new, 2) > order.get(current, 0) else current


def _parse_binary_arg(spec: str) -> tuple[str, str, Path]:
    """Parse `step=pkg=path` or `step=path`."""
    parts = spec.split('=')
    if len(parts) == 2:
        step, path = parts
        pkg = step.split(':', 1)[-1]
        return step, pkg, Path(path)
    if len(parts) == 3:
        return parts[0], parts[1], Path(parts[2])
    raise argparse.ArgumentTypeError(f'expected STEP=[PKG=]PATH, got {spec!r}')


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='mode', required=True)

    def add_common(p: argparse.ArgumentParser) -> None:
        p.add_argument('--install', type=Path, default=ROOT / 'game')
        p.add_argument('--package', action='append', default=[], help='Cargo package(s) to build/run')
        p.add_argument('--binary', action='append', type=_parse_binary_arg, default=[],
                       help='pre-built binary STEP=[PKG=]PATH (skips cargo build)')
        p.add_argument('--walker', type=Path, help='path to item-5767 walk binary')
        p.add_argument('--games-manifest', type=Path, help='JSON manifest of games to walk')
        p.add_argument('--spec', type=Path, help='optional external battery/rider spec hashed into row keys')
        p.add_argument('--no-admission', action='store_true', help='skip resource_budget.py wrapper')

    p_ref = sub.add_parser('reflex', help='build, named tests, then named games; stop at first red; no receipt')
    add_common(p_ref)
    p_ref.add_argument('--tests', nargs='*', default=[], help='test filters to run')
    p_ref.add_argument('--games', nargs='*', default=[], help='game names to walk')
    p_ref.add_argument('--stride', type=int, default=DEFAULT_LANDING_STRIDE)
    p_ref.add_argument('--test-threads', type=int, default=REFLEX_CPU_CAP)

    p_land = sub.add_parser('landing', help='single merge gate with content-addressed step/row caching')
    add_common(p_land)
    p_land.add_argument('sha', help='commit SHA to gate')
    p_land.add_argument('--gate-tree', type=Path, default=DEFAULT_GATE_TREE)
    p_land.add_argument('--in-place', action='store_true', help='run in caller tree without git checkout')
    p_land.add_argument('--cache-dir', type=Path, default=DEFAULT_CACHE_DIR)
    p_land.add_argument('--skip', action='append', default=[], help='exact test names to skip')
    p_land.add_argument('--fixture', action='append', type=Path, default=[], help='extra fixture path(s) to hash')
    p_land.add_argument('--stride', type=int, default=DEFAULT_LANDING_STRIDE)
    p_land.add_argument('--spot-check', type=int, default=DEFAULT_SPOT_CHECK)
    p_land.add_argument('--test-threads', type=int, default=LANDING_CPU_SLOTS)
    p_land.add_argument('--no-require-fixtures', action='store_true')
    p_land.add_argument('--drain', action='store_true', help='drain host budget via resource_budget.py --drain')
    p_land.add_argument('--receipt', type=Path)

    p_pass = sub.add_parser('pass', help='dense full run, nothing kept; cache drift is exit 3')
    add_common(p_pass)
    p_pass.add_argument('sha', nargs='?', default=None, help='optional commit SHA (defaults to HEAD)')
    p_pass.add_argument('--gate-tree', type=Path, default=DEFAULT_GATE_TREE)
    p_pass.add_argument('--in-place', action='store_true')
    p_pass.add_argument('--cache-dir', type=Path, default=DEFAULT_CACHE_DIR)
    p_pass.add_argument('--skip', action='append', default=[])
    p_pass.add_argument('--fixture', action='append', type=Path, default=[])
    p_pass.add_argument('--test-threads', type=int, default=LANDING_CPU_SLOTS)
    p_pass.add_argument('--no-require-fixtures', action='store_true')
    p_pass.add_argument('--drain', action='store_true')
    p_pass.add_argument('--receipt', type=Path)

    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    cwd = Path.cwd()
    if args.mode == 'reflex':
        res = cmd_reflex(
            cwd=cwd,
            install=args.install,
            packages=args.package,
            tests=args.tests,
            binaries=args.binary,
            walker=args.walker,
            games_manifest=args.games_manifest,
            games=args.games,
            stride=args.stride,
            test_threads=args.test_threads,
            use_admission=not args.no_admission,
        )
        return res['exit']
    if args.mode == 'landing':
        res = cmd_landing(
            sha=args.sha,
            caller_cwd=cwd,
            gate_tree=args.gate_tree,
            in_place=args.in_place,
            install=args.install,
            cache_dir=args.cache_dir,
            binaries=args.binary,
            packages=args.package,
            skips=args.skip,
            extra_fixtures=args.fixture,
            walker=args.walker,
            games_manifest=args.games_manifest,
            spec_path=args.spec,
            stride=args.stride,
            spot_check=args.spot_check,
            test_threads=args.test_threads,
            require_fixtures=not args.no_require_fixtures,
            use_admission=not args.no_admission,
            drain=args.drain,
            receipt_path=args.receipt,
        )
        return res['exit']
    res = cmd_pass(
        sha=args.sha,
        caller_cwd=cwd,
        gate_tree=args.gate_tree,
        in_place=args.in_place,
        install=args.install,
        cache_dir=args.cache_dir,
        binaries=args.binary,
        packages=args.package,
        skips=args.skip,
        extra_fixtures=args.fixture,
        walker=args.walker,
        games_manifest=args.games_manifest,
        spec_path=args.spec,
        test_threads=args.test_threads,
        require_fixtures=not args.no_require_fixtures,
        use_admission=not args.no_admission,
        drain=args.drain,
        receipt_path=args.receipt,
    )
    return res['exit']


if __name__ == '__main__':
    sys.exit(main())
