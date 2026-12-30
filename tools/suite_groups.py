#!/usr/bin/env python3
"""suite_groups.py — the release suite's groups, from a gate's own fixture audit.

    python3 tools/suite_groups.py --from <report dir> --out docs/audit/2026-11-13-suite-groups.json
    python3 tools/suite_groups.py --peaks <report dir> --out docs/audit/2026-11-13-suite-groups.json
    python3 tools/suite_groups.py --audit <report dir A> <report dir B> [--exact]
    python3 tools/suite_groups.py --stand-ups <report dir>

Item 4216 (DECISIONS 132 §11): the isolated runner (`tools/isolated_tests.py`)
runs a group's tests in one process, and this writes the groups. Nothing here
is a guess about a test's name: a gate's fixture audit says which test asked
for which kept file, and

  * the tests of **one game** are those joined by a draw-site trace they both
    ask for (`rontrace-*.log`: the long capture's trace is the walk's base,
    and a window test asks for its window's trace beside it), among the
    tests that ask for at most `GAME_FIXTURES` files and `GAME_TRACES`
    traces (a test that reads the traces of many games would join them all:
    one endpoint test asks for eleven, and with it 157 tests of six modules
    were one group);
  * the tests of **one corpus sweep** are a module's tests that each ask for
    more than `SWEEP_FIXTURES` files — map generation's, which read every
    kept preamble through one in-process cache.

A test the audit never saw (a new one) is in no group and runs alone, as
every test did; a stale file costs seconds, never a verdict. A test the
runner's profile runs wider than one slot is left out.

`--peaks` reads a grouped run's `measurements.jsonl` and writes each
group's peak resident set into the groups file's `memory_mib`: the runner
reserves from it (`isolated_tests.group_memory`), and a group no run has
measured reserves as an unknown test does. It writes the same of each test
that ran alone and has no profile row, to `alone_mib` (item 5779). A group whose process was
stopped has no peak and keeps none. `--from` keeps the peaks of the file
it rewrites for every group whose members did not change.

`--audit` compares two audits test for test, as multisets: the fixtures each
test asked for and how many times. It is the group unit's guard — a cache
that one test fills and another reads must credit the reader
(`testenv::Shared`), or the reader's rows are gone — and it exits 1 on any
test whose rows differ. Tests only one side ran are listed and are not a
difference. Add `--exact` for two raw audits of the same suite. This also
counts missing and present requests separately and fails on readers only
one audit names. Two identical audits may both have missing fixtures.

`--stand-ups` counts the audit's games and the tests that walk them: the
`Suite:` score's first number is the processes that stand a kept game up.
"""
import argparse
import collections
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / 'tools'))

GAME_FIXTURES = 20
GAME_TRACES = 2
SWEEP_FIXTURES = 100
TRACE = 'rontrace-'


def read_audit(source, *, exact=False):
    """`{test: Counter(fixture)}` from a gate's report directory (its
    `fixture-requests/*.tsv`), a directory of such files, or a JSON file
    this tool or a baseline wrote (`{test: {fixture: count}}`). Exact mode
    keys counts by (fixture, present) and needs the original TSV files."""
    source = Path(source)
    if source.is_file():
        if exact:
            raise ValueError(f'--exact needs a raw audit directory, not a saved file: {source}')
        return {test: collections.Counter(rows) for test, rows in json.loads(source.read_text()).items()}
    directory = source / 'fixture-requests' if (source / 'fixture-requests').is_dir() else source
    by = collections.defaultdict(collections.Counter)
    for path in sorted(directory.glob('*.tsv')):
        with path.open() as stream:
            for number, line in enumerate(stream, 1):
                columns = line.rstrip('\n').split('\t')
                if len(columns) != 3 or columns[0] not in ('0', '1') or (exact and not line.endswith('\n')):
                    raise ValueError(f'malformed fixture audit: {path}:{number}')
                try:
                    name, test = (bytes.fromhex(value).decode('utf-8') for value in columns[1:])
                except ValueError as exc:
                    raise ValueError(f'malformed fixture audit: {path}:{number}') from exc
                if exact and not (name and test):
                    raise ValueError(f'empty fixture or reader: {path}:{number}')
                key = (name, columns[0] == '1') if exact else name
                by[test][key] += 1
    if exact and not by:
        raise ValueError(f'no fixture requests found in {directory}')
    return dict(by)


def components(tests, links):
    """The connected components of `tests` under `links(test)` — the
    fixtures that join it to another — as sorted lists, largest link
    first in none: the order is the tests' own."""
    parent = {}

    def find(node):
        while parent.setdefault(node, node) != node:
            parent[node] = parent[parent[node]]
            node = parent[node]
        return node

    for test in tests:
        for fixture in links(test):
            parent[find(('test', test))] = find(('fixture', fixture))
    found = collections.defaultdict(list)
    for test in tests:
        if ('test', test) in parent:
            found[find(('test', test))].append(test)
    return sorted(sorted(group) for group in found.values())


def game_key(tests, audit):
    """A game group's name: its smallest trace, without the file's dress."""
    traces = sorted(f for test in tests for f in audit[test] if f.startswith(TRACE))
    return 'game:' + traces[0][len(TRACE):].removesuffix('.log')


def walks_a_game(rows):
    """Whether a test's requests are those of a walk of one game: few
    files, and one trace or two (the base's and a window's)."""
    traces = sum(f.startswith(TRACE) for f in rows)
    return 1 <= len(rows) <= GAME_FIXTURES and 1 <= traces <= GAME_TRACES


def groups_of(audit, wide=()):
    """`{key: [test, ...]}`: the corpus sweeps by module, then the games."""
    out = {}
    sweeps = collections.defaultdict(list)
    for test, rows in audit.items():
        if len(rows) > SWEEP_FIXTURES and test not in wide:
            sweeps[test.split('::')[0]].append(test)
    for module, tests in sorted(sweeps.items()):
        if len(tests) > 1:
            out[f'sweep:{module}'] = sorted(tests)
    games = [test for test, rows in audit.items() if walks_a_game(rows) and test not in wide]
    for tests in components(games, lambda test: [f for f in audit[test] if f.startswith(TRACE)]):
        if len(tests) > 1:
            key = game_key(tests, audit)
            assert key not in out, key
            out[key] = tests
    return out


def stand_ups(audit):
    """`(games, walkers)`: the games the audit's tests walk — the
    components of the tests that ask for a trace and at most
    `GAME_FIXTURES` files — and how many such tests there are. One process
    a test, every walker stands its game up from frame 0."""
    games = [test for test, rows in audit.items() if walks_a_game(rows)]
    return len(components(games, lambda test: [f for f in audit[test] if f.startswith(TRACE)])), len(games)


def audit_differences(a, b):
    """`(differing, only_a, only_b)`: for each test both audits name, the
    fixtures whose request counts differ as `{fixture: (count a, count
    b)}`; and the tests one side alone names. The thread named `unnamed`
    is no test and is compared like one."""
    differing = {}
    for test in sorted(set(a) & set(b)):
        delta = {fixture: (a[test].get(fixture, 0), b[test].get(fixture, 0))
                 for fixture in sorted(set(a[test]) | set(b[test]))
                 if a[test].get(fixture, 0) != b[test].get(fixture, 0)}
        if delta:
            differing[test] = delta
    return differing, sorted(set(a) - set(b)), sorted(set(b) - set(a))


def peaks_of(report):
    """`{group: MiB}` from a grouped run's `measurements.jsonl`: the peak
    resident set of each group's process that exited by itself (zero, or
    101 for a failing test), in whole MiB, rounded up."""
    report = Path(report)
    path = report / 'measurements.jsonl' if report.is_dir() else report
    peaks = {}
    for line in path.read_text().splitlines():
        row = json.loads(line)
        if row.get('group') and row.get('rss_bytes') and row.get('group_exit') in (0, 101):
            peaks[row['group']] = max(peaks.get(row['group'], 0), -(-row['rss_bytes'] // 2**20))
    return peaks


def larger(kept, measured):
    """`measured` into `kept`, each the larger of the two: a run that took less says
    nothing of the most its tests take."""
    for key, mib in measured.items():
        kept[key] = max(mib, kept.get(key, 0))


def alone_peaks_of(report, known=()):
    """`{test: MiB}` as `peaks_of`, of each test that ran in a process of its own
    and is not among `known`, the profile's."""
    report = Path(report)
    path = report / 'measurements.jsonl' if report.is_dir() else report
    peaks = {}
    for line in path.read_text().splitlines():
        row = json.loads(line)
        if not row.get('group') and row['name'] not in known and row.get('rss_bytes') and row.get('exit') in (0, 101):
            peaks[row['name']] = max(peaks.get(row['name'], 0), -(-row['rss_bytes'] // 2**20))
    return peaks


def wide_tests():
    """The tests the runner's profile runs wider than one slot."""
    import isolated_tests
    profile = json.loads(isolated_tests.PROFILE.read_text())['tests']
    return {name for name, row in profile.items() if int(row.get('cpu', 1)) > 1}


def batch_solo(groups, measurements, wide=(), *, max_solo_seconds=15.0, target_seconds=25.0, max_size=24):
    """Chunk fast ungrouped 1-slot tests by module into `batch:<mod>[:nn]`
    groups so they share `load::memo` and amortize process/budget startup
    without creating long tail stragglers. Tests slower than `max_solo_seconds`
    stay solo for longest-first packing. Returns `(groups, memory_mib)`: each
    batch's estimated peak, twice its largest member's measured RSS, so a
    batch reserves from a number and not the unknown test's 8 GiB (other
    lanes share the host budget)."""
    import scoped_shadow
    grouped = {name for tests in groups.values() for name in tests}
    skip = grouped | set(wide) | {scoped_shadow.AGES}
    report = Path(measurements)
    path = report / 'measurements.jsonl' if report.is_dir() else report
    by_mod = collections.defaultdict(list)
    rss = {}
    seen = set()
    for line in path.read_text().splitlines():
        row = json.loads(line)
        name = row.get('name')
        elapsed = row.get('elapsed')
        if not name or name in skip or name in seen or elapsed is None or elapsed > max_solo_seconds:
            continue
        seen.add(name)
        rss[name] = row.get('rss_bytes') or 0
        parts = name.split('::')
        mod = '::'.join(parts[:2]) if len(parts) >= 2 else parts[0]
        by_mod[mod].append((name, float(elapsed)))
    out = dict(groups)
    memory = {}
    for mod, items in sorted(by_mod.items()):
        if len(items) < 2:
            continue
        items.sort(key=lambda item: item[0])
        chunks, cur, cur_s = [], [], 0.0
        for name, elapsed in items:
            cap = 32 if elapsed < 0.5 else max_size
            if cur and (len(cur) >= cap or cur_s + elapsed > target_seconds):
                chunks.append(cur)
                cur, cur_s = [], 0.0
            cur.append(name)
            cur_s += elapsed
        if cur:
            if len(cur) == 1 and chunks and len(chunks[-1]) > 1 and cur_s <= target_seconds / 2:
                chunks[-1].extend(cur)
            else:
                chunks.append(cur)
        # A chunk of one is no batch: that test stays alone.
        chunks = [c for c in chunks if len(c) > 1]
        for idx, chunk in enumerate(chunks):
            chunk = sorted(chunk)
            key = f'batch:{mod}' if len(chunks) == 1 else f'batch:{mod}:{idx:02d}'
            assert key not in out, key
            out[key] = chunk
            peak = max(rss[n] for n in chunk)
            if peak > 0:
                memory[key] = max(1, -(-2 * peak // 2**20))
    return out, memory


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--from', dest='source', type=Path, help="a gate's report directory, or a saved audit")
    ap.add_argument('--out', type=Path, help='the groups file to write (default: stdout)')
    ap.add_argument('--audit', nargs=2, type=Path, metavar=('A', 'B'),
                    help='compare two audits test for test, as multisets; exit 1 on a difference')
    ap.add_argument('--exact', action='store_true',
                    help='with --audit, compare raw requests including presence and readers unique to either side')
    ap.add_argument('--stand-ups', type=Path, metavar='REPORT', help="count an audit's games and their walkers")
    ap.add_argument('--peaks', type=Path, metavar='REPORT',
                    help="write each group's measured peak from a grouped run into --out's memory_mib")
    ap.add_argument('--batch-solo', type=Path, metavar='REPORT',
                    help='also chunk fast ungrouped solo tests from measurements.jsonl into module batches')
    args = ap.parse_args(argv)
    if args.exact and not args.audit:
        ap.error('--exact requires --audit A B')
    if args.audit:
        try:
            a, b = (read_audit(path, exact=args.exact) for path in args.audit)
        except (OSError, ValueError) as error:
            ap.error(str(error))
        if args.exact:
            for label, audit in (('A', a), ('B', b)):
                requests = sum(sum(rows.values()) for rows in audit.values())
                missing = sum(n for rows in audit.values() for (_, present), n in rows.items() if not present)
                print(f'{label}: {requests} requests, {missing} missing')
        differing, only_a, only_b = audit_differences(a, b)
        print(f'{len(set(a) & set(b))} tests in both audits; {len(differing)} differ; '
              f'{len(only_a)} only in A, {len(only_b)} only in B')
        for test, delta in list(differing.items())[:40]:
            shown = []
            for key, (x, y) in list(delta.items())[:3]:
                if args.exact:
                    name, present = key
                    key = ('present ' if present else 'missing ') + name
                shown.append(f'{key} {x}→{y}')
            unit = 'request counts' if args.exact else 'fixtures'
            print(f"  differs  {test}: {len(delta)} {unit} ({', '.join(shown)})")
        for label, names in (('only in A', only_a), ('only in B', only_b)):
            for test in names[:20]:
                print(f'  {label}  {test}')
        return 1 if differing or (args.exact and (only_a or only_b)) else 0
    if args.stand_ups:
        games, walkers = stand_ups(read_audit(args.stand_ups))
        print(f'{walkers} tests walk {games} games')
        return 0
    if args.peaks and not args.source:
        if not args.out or not args.out.is_file():
            ap.error('--peaks rewrites an existing groups file: name it with --out')
        doc = json.loads(args.out.read_text())
        measured = peaks_of(args.peaks)
        memory = dict(doc.get('memory_mib', {}))
        larger(memory, {key: mib for key, mib in measured.items() if key in doc['groups']})
        doc['memory_mib'] = dict(sorted(memory.items()))
        import isolated_tests
        known = json.loads(isolated_tests.PROFILE.read_text())['tests']
        alone = dict(doc.get('alone_mib', {}))
        larger(alone, alone_peaks_of(args.peaks, known))
        held = {name for tests in doc['groups'].values() for name in tests}
        doc['alone_mib'] = {name: mib for name, mib in sorted(alone.items()) if name not in held and name not in known}
        doc['memory_source'] = f'tools/suite_groups.py --peaks {args.peaks.name}'
        args.out.write_text(json.dumps(doc, indent=1) + '\n')
        print(f"wrote {args.out}: {len(doc['alone_mib'])} tests alone, and {len(memory)} of {len(doc['groups'])} groups have a measured peak; "
              f"largest {max(memory.values(), default=0)} MiB")
        return 0
    if not args.source:
        ap.error('one of --from, --peaks, --audit and --stand-ups is needed')
    audit = read_audit(args.source)
    wide = wide_tests()
    groups = groups_of(audit, wide=wide)
    batch_memory = {}
    if args.batch_solo:
        groups, batch_memory = batch_solo(groups, args.batch_solo, wide=wide)
    memory = {}
    if args.out and args.out.is_file():
        before = json.loads(args.out.read_text())
        memory = {key: mib for key, mib in before.get('memory_mib', {}).items()
                  if groups.get(key) == before['groups'].get(key)}
    for key, mib in batch_memory.items():
        memory.setdefault(key, mib)
    if args.peaks:
        larger(memory, {key: mib for key, mib in peaks_of(args.peaks).items() if key in groups})
    tree = subprocess.run(['git', 'rev-parse', '--short=8', 'HEAD'], cwd=ROOT,
                          capture_output=True, text=True, check=True).stdout.strip()
    doc = {'schema': 1, 'tree': tree,
           'source': f"tools/suite_groups.py --from {args.source.name}: {len(audit)} tests' fixture requests",
           'groups': groups}
    if memory:
        doc['memory_mib'] = dict(sorted(memory.items()))
    if args.out and args.out.is_file() and before.get('alone_mib'):
        held = {name for tests in groups.values() for name in tests}
        doc['alone_mib'] = {name: mib for name, mib in before['alone_mib'].items() if name not in held}
    text = json.dumps(doc, indent=1) + '\n'
    if args.out:
        args.out.write_text(text)
        held = sum(len(tests) for tests in groups.values())
        print(f'wrote {args.out}: {len(groups)} groups hold {held} tests; '
              f'largest {max(map(len, groups.values()), default=0)}')
    else:
        sys.stdout.write(text)
    return 0


if __name__ == '__main__':
    sys.exit(main())
