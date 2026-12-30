#!/usr/bin/env python3
"""archive_reap.py — the archive's dead ranges records: found by a whole gate's
fixture audit, moved aside, proved unread by a second whole gate, deleted.

    archive_reap.py plan <whole gate log> [--keep runN …]    # what would move, and why the rest stay
    archive_reap.py quarantine <whole gate log> [--keep …]   # move them aside, with a manifest
    archive_reap.py delete <whole gate log>                  # delete what stood aside through that gate
    archive_reap.py undo                                     # move every standing quarantine back

`docs/DECISIONS.md` entry 187 §2 (Ramon, 2026-12-14: "delete it if they are
unused; no need to keep them quarantined"). A row's ranges take is 1 to 3
GiB allocated and is read by its lane alone; once the row is whole no test
opens it. Two passes wrote this as a script in a job directory (2026-12-04,
14.1 GiB; 2026-12-13, 50.0 GiB) and each stopped at a quarantine for Ramon's
word. The word is now the rule's, and the proof is the gate's:

- **A candidate** is a `rontrace.ranges` record (a piece, its `.zst`, its
  `.frozen` stub; never a `.slice`, which a test reads) in a run's tree under
  `~/ron-golden`, where the audit of a whole green gate named no file of that
  tree. A scoped gate's audit overstates and is refused (entry 185 §2).
  For plan and quarantine the coverage file must match the logged request
  total and, where recorded, its SHA-256. A queue read failure stops both.
- **It stays** when the queue names its run (an open row's own take, which
  its lane reads and no test does), when `--keep` names it, when a file of
  it was written inside `MIN_AGE_H` hours (a take in flight), when its
  receipt names no recording still on disk (it could not be retaken), and
  when the file has a second name (removing one frees nothing; entry 186 §3).
- **The proof** is a whole gate that *began after the move* and ends `gate
  exit 0`, green, its audit reading `0 missing fixtures`: every test ran with
  the records gone and none asked for one. `delete` takes that gate's log and
  removes exactly the files the manifest lists, then the emptied directories.
  A gate that began before the move, a scoped one, a red one, or one whose
  audit is absent or names a missing fixture deletes nothing; `undo` is the
  way back from a red gate, and the reap is tried again at the next pass.

Each deleted record comes back by one take of its recording, which is never
a candidate. `~/ron-quarantine/deleted.tsv` is the ledger: the day, the
files, the bytes allocated, the gate and its commit.
"""
import argparse
import hashlib
import json
import os
import re
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

HOME = os.path.expanduser('~')
GOLDEN = os.environ.get('RON_GOLDEN_DIR') or os.path.join(HOME, 'ron-golden')
QUARANTINE = os.path.join(HOME, 'ron-quarantine')
QUEUE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'QUEUE.md')
NAME = re.compile(r'^rontrace\.ranges(\.\d+|\.zst|\.frozen)?$')
RUN = re.compile(r'\brun\d+[a-z]?\b')
TREE = re.compile(r'^run\d+[a-z]?$')
# A take in flight writes its record for half an hour; a pass off a drain
# freezes a log at two hours (entry 186 §2) and this keeps the same age.
MIN_AGE_H = 2
MANIFEST = 'manifest.tsv'


def gate(log):
    """`(info, why)`: a whole, green gate log with a clean fixture audit, as
    `{sha, begun, name, coverage, requests, sha256}`, or `None` and why it is not one."""
    import gates
    try:
        row = gates.row(log)
    except OSError as e:
        return None, f'{log}: {e.strerror}'
    name = row['name']
    if row['scope'] == 'unknown':
        return None, f'{name} says no scope of its own, so nothing says it was whole'
    if row['scope'] != 'whole':
        return None, f"{name} is {row['scope']}: a scoped gate skips readers, and its audit overstates what is unread"
    if row['exit'] != '0' or row['verdict'] != 'green':
        return None, f"{name} is not green (exit {row['exit']}; receipt: {row['verdict']})"
    # The table estimates times for historical logs. Only a recorded
    # start proves that the quarantine preceded this gate.
    if not row['sha'] or not row['recorded_start']:
        return None, f'{name} has no recorded commit or start time'
    if not row['fixture_requests']:
        return None, f'{name} carries no `Fixture audit:` line with unambiguous, positive requests'
    if missing := row['missing_fixtures']:
        return None, f'{name} read {missing} missing fixtures'
    if not row['fixture_coverage']:
        return None, f'{name} has a malformed or ambiguous fixture digest'
    return dict(sha=row['sha'], begun=row['recorded_start'], name=name,
                coverage=row['fixture_coverage'], requests=row['fixture_requests'],
                sha256=row['fixture_sha256']), ''


def read_trees(info, golden, coverage=None):
    """Check the audit against the log before using its list of read trees."""
    coverage = coverage or info['coverage']
    with open(coverage, 'rb') as f:
        raw = f.read()
    if info['sha256'] and hashlib.sha256(raw).hexdigest() != info['sha256']:
        raise ValueError(f"{coverage} does not match the SHA-256 in {info['name']}")
    doc = json.loads(raw)
    if (not isinstance(doc, dict) or any(type(doc.get(k)) is not int for k in
                                        ('schema', 'missing_fixtures', 'observed_requests', 'unique_fixtures'))
            or doc['schema'] != 1 or doc.get('release_completed') is not True
            or doc.get('coverage_observed') is not True or doc.get('missing_fixtures') != 0):
        raise ValueError(f'{coverage} is not a completed, observed audit with no missing fixture')
    fixtures = doc.get('fixtures')
    if not isinstance(fixtures, list) or len(fixtures) != doc.get('unique_fixtures'):
        raise ValueError(f'{coverage} has an inconsistent fixture count')
    names = set()
    requests = 0
    for row in fixtures:
        if not isinstance(row, dict):
            raise ValueError(f'{coverage} has a malformed fixture entry')
        name, count = row.get('name'), row.get('present_requests')
        if (not isinstance(name, str) or not name or name in names or type(count) is not int
                or count <= 0 or type(row.get('missing_requests')) is not int or row['missing_requests'] != 0):
            raise ValueError(f'{coverage} has an invalid or duplicate fixture entry for {name!r}')
        names.add(name)
        requests += count
    if requests != doc.get('observed_requests') or requests != info['requests']:
        raise ValueError(f"{coverage} has {requests} requests in its rows, "
                         f"{doc.get('observed_requests')} reported, {info['requests']} in {info['name']}")
    root = golden.rstrip('/') + '/'
    read = {name[len(root):].split('/')[0] for name in names if name.startswith(root)}
    if not any(TREE.fullmatch(tree) for tree in read):
        raise ValueError(f'{coverage} names no run under {root}')
    if not info['sha256'] and os.fspath(coverage) != info['coverage']:
        # An old gate may have been moved out of the temporary directory.
        # Compare the original too while it is still available.
        try:
            with open(info['coverage'], 'rb') as original:
                if original.read() != raw:
                    raise ValueError(f"{coverage} differs from the audit in {info['name']}")
        except FileNotFoundError:
            print(f"archive_reap: {info['name']} predates SHA-256 and its original audit is gone. "
                  "Only the request count links this copy to the gate.", file=sys.stderr)
    return read


def recording(tree):
    """The recording a run's receipt names, or `None`."""
    try:
        with open(os.path.join(tree, 'receipt.json')) as f:
            doc = json.load(f)
    except (OSError, ValueError):
        return None
    for entry in doc if isinstance(doc, list) else [doc]:
        path = ((entry or {}).get('recording') or {}).get('path') if isinstance(entry, dict) else None
        if path:
            return path
    return None


def plan(golden, read, keep, now=None, min_age_h=MIN_AGE_H):
    """`(rows, kept)`: `rows` the `(path, bytes allocated, tree)` a quarantine
    moves; `kept` the `(tree, why, bytes)` it leaves, a tree the audit read
    not among them."""
    now = time.time() if now is None else now
    rows, kept = [], []
    for entry in sorted(os.listdir(golden)):
        tree = os.path.join(golden, entry)
        if not TREE.match(entry) or os.path.islink(tree) or not os.path.isdir(tree) or entry in read:
            continue
        files = []
        for d, _, names in os.walk(tree):
            for n in names:
                if NAME.match(n):
                    path = os.path.join(d, n)
                    st = os.lstat(path)
                    files.append((path, st.st_blocks * 512, st.st_nlink, st.st_mtime))
        if not files:
            continue
        size = sum(f[1] for f in files)
        rec = recording(tree)
        if entry in keep:
            kept.append((entry, 'named in the queue or by --keep', size))
        elif max(f[3] for f in files) > now - min_age_h * 3600:
            kept.append((entry, f'written inside {min_age_h} hours', size))
        elif rec is None or not os.path.exists(rec):
            kept.append((entry, 'its receipt names no recording on disk', size))
        else:
            twice = [f for f in files if f[2] > 1]
            if twice:
                kept.append((entry, f'{len(twice)} file(s) with a second name', sum(f[1] for f in twice)))
            rows.extend((f[0], f[1], entry) for f in files if f[2] == 1)
    return rows, kept


def queue_runs(path=QUEUE):
    with open(path) as f:
        text = f.read()
    if not text.strip():
        raise ValueError(f'{path} is empty')
    return set(RUN.findall(text))


def quarantine(rows, golden, dest, info, now=None):
    """Move `rows` under `dest`, each written to the manifest before it moves."""
    now = time.time() if now is None else now
    os.makedirs(dest, exist_ok=True)
    root = golden.rstrip('/')
    with open(os.path.join(dest, MANIFEST), 'a') as m:
        m.write(f"# moved {now:.0f} off {info['name']} {info['sha']}\n")
        for src, size, _ in rows:
            dst = dest + src[len(root):]
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            m.write(f'{src}\t{dst}\t{size}\n')
            m.flush()
            os.rename(src, dst)
    return len(rows)


def standing(root=QUARANTINE):
    """`[(dir, moved, rows)]` for every quarantine with a manifest: `moved`
    the latest move's time, `rows` the `(src, dst, bytes)` still aside."""
    out = []
    for entry in sorted(os.listdir(root)) if os.path.isdir(root) else []:
        man = os.path.join(root, entry, MANIFEST)
        if not os.path.isfile(man):
            continue
        moved, rows = 0.0, []
        with open(man) as f:
            lines = f.read().splitlines()
        for line in lines:
            if line.startswith('# moved '):
                moved = max(moved, float(line.split()[2]))
            elif line.strip():
                src, dst, size = line.split('\t')[:3]
                if os.path.lexists(dst):
                    rows.append((src, dst, int(size)))
        out.append((os.path.join(root, entry), moved, rows))
    return out


def delete(info, root=QUARANTINE, today=None):
    """Delete each quarantine that stood aside through the gate `info` names.
    `(lines, files, bytes)`; a quarantine moved after the gate began is left."""
    lines, files, total = [], 0, 0
    for path, moved, rows in standing(root):
        if not rows:
            continue
        if not moved or moved >= info['begun']:
            lines.append(f"left  {path}: moved after {info['name']} began; its proof is the next whole gate")
            continue
        size = sum(r[2] for r in rows)
        for _, dst, _ in rows:
            os.remove(dst)
        for d, _, _ in os.walk(path, topdown=False):  # children first
            if d != path and not os.listdir(d):
                os.rmdir(d)
        with open(os.path.join(root, 'deleted.tsv'), 'a') as f:
            f.write(f"{today or time.strftime('%Y-%m-%d')}\t{os.path.basename(path)}\t{len(rows)}\t{size}\t"
                    f"{info['name']}\t{info['sha']}\n")
        lines.append(f"gone  {path}: {len(rows)} files, {size / 2**30:.1f} GiB allocated, "
                     f"unread through {info['name']} ({info['requests']} requests, 0 missing)")
        files, total = files + len(rows), total + size
    return lines, files, total


def undo(root=QUARANTINE):
    n = 0
    for _, _, rows in standing(root):
        for src, dst, _ in rows:
            if not os.path.lexists(src):
                os.makedirs(os.path.dirname(src), exist_ok=True)
                os.rename(dst, src)
                n += 1
    return n


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    sub = ap.add_subparsers(dest='verb', required=True)
    for verb in ('plan', 'quarantine'):
        p = sub.add_parser(verb)
        p.add_argument('log')
        p.add_argument('--keep', nargs='*', default=[])
        p.add_argument('--coverage', help="the audit's file, where the log's own has left the temp dir")
    sub.add_parser('delete').add_argument('log')
    sub.add_parser('undo')
    args = ap.parse_args(argv)
    if args.verb == 'undo':
        print(f'archive_reap: moved back {undo()} file(s)')
        return 0
    info, why = gate(args.log)
    if info is None:
        print(f'archive_reap: nothing done: {why}', file=sys.stderr)
        return 1
    if args.verb == 'delete':
        lines, files, total = delete(info)
        print('\n'.join(lines + [f'archive_reap: deleted {files} file(s), {total / 2**30:.1f} GiB allocated']))
        return 0
    try:
        read = read_trees(info, GOLDEN, args.coverage)
        keep = queue_runs() | set(args.keep)
    except (OSError, ValueError) as e:
        print(f'archive_reap: nothing done: {e}', file=sys.stderr)
        return 1
    rows, kept = plan(GOLDEN, read, keep)
    for tree, why, size in kept:
        print(f'keep  {tree}: {why} ({size / 2**30:.1f} GiB)')
    trees = sorted({r[2] for r in rows})
    total = sum(r[1] for r in rows)
    print(f"archive_reap: {len(rows)} file(s) of {len(trees)} tree(s), {total / 2**30:.1f} GiB allocated, "
          f"unread by {info['name']}: {' '.join(trees)}")
    if args.verb == 'plan' or not rows:
        return 0
    dest = os.path.join(QUARANTINE, time.strftime('%Y-%m-%d'))
    print(f'archive_reap: moved {quarantine(rows, GOLDEN, dest, info)} file(s) to {dest}; '
          'the next whole gate is the proof, and `delete <its log>` the end')
    return 0


if __name__ == '__main__':
    sys.exit(main())
