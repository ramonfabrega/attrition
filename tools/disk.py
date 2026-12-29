#!/usr/bin/env python3
"""disk.py — the booking gate's disk steps: after a green gate, the merged
builders' trees and the decoded-oracle caches no build reads any more; before
any gate, the merged lanes' build output.

    python3 tools/disk.py --sha <sha> [--repo DIR] [--worktrees DIR] [--dry-run]   # the builders step
    python3 tools/disk.py --lanes <sha> [--repo DIR] [--worktrees DIR] [--dry-run] # the lanes step
    python3 tools/disk.py --lanes --landed [--dry-run]                             # the lanes step, before a merge
    python3 tools/disk.py --incremental [--dry-run]                                # the incremental step
    python3 tools/disk.py --gc <install> [--dir DIR …]                              # the oracle step

On 2026-11-12 the disk filled to 0 GB during a builder's test run. Two
leaks, both regenerable, neither removed by anything: seven merged
builders' `target/` directories held 40.4 GiB, and 94 stale oracle
generations stood over 133 caches. The owner's word that day: both are
cleared as a standing step, and merged builder trees do not pile up at all
(23 stood, reaped by hand). `tools/gate_run.sh` runs both steps after a
green booking gate, so nobody has to remember. Nothing runs before the
gate and a red gate runs neither: a just-merged builder may still be sent
its failing test to fix in its own tree, so the tree outlives its gate;
once the gate is green its work is in gated history.

**The builders step.** For each worktree (`git worktree list --porcelain`)
under `--worktrees` (default the repository's `.claude/worktrees`) whose
directory name starts with `agent-`, it acts iff the tree's HEAD

* is an ancestor of `<sha>` — a builder in flight with commits of its own
  is no ancestor, and is untouched; and
* is not on `<sha>`'s first-parent line (`git rev-list --first-parent`).

A merged builder's tip is reachable from the booked commit, but only
through a merge's second parent (the driver merges with `--no-ff`; a
builder that merged its base into its branch first is still off the
line). A freshly cut builder that has not committed yet sits exactly on a
booked tip — this one, or an earlier one — which is on the first-parent
line, and must not lose its tree mid-run.

A merged tree whose `git status --porcelain` is empty is reaped: `git
worktree remove -f -f` (twice, because every agent tree carries the
harness's lock), then `git branch -d` on its branch — lower-case, which
refuses a branch not merged into `--repo`'s HEAD (the gate tree, at
`<sha>`) or into its upstream: the second safety, and never `-D` — then
`git worktree prune`. A dirty merged tree keeps its tree and branch and
loses only its `target/` (`kept dirty`, with the first lines of the
status). A removal git refuses is a `FAILED` line; the other trees go on,
and the step ends `Disk: step failed`. A tree that is not `agent-*` (the
integration tree, the `gate` tree, a ccc lane's `att-*`) is never touched,
merged or not. What the rule cannot see: a builder that keeps working
after its gate is green without a new commit, and with nothing
uncommitted, loses its tree.

A `target` that is itself a symlink, or not a directory, or resolves
outside its tree, is refused, and the tree is left whole. Nothing inside a
tree is followed: the sizes are summed with `lstat`, `shutil.rmtree` and
`git worktree remove` unlink a symlink rather than entering it. The freed
figure is allocated blocks (`st_blocks * 512`), not apparent size.

**The lanes step** (the pass of 2026-11-29, DECISIONS 164 §6). A ccc
lane's tree, `att-<item>`, is ccc's to remove (`ccc rm`, the chain's last
act), and it stands through its booking gate: the tranche of 2026-11-29
read under 30 GB twice with merged lanes' build output on the disk beside
the gate's and the refilled lanes', and the driver cleared it by hand both
times. `tools/gate_run.sh` runs this step **before** the gate, whatever
the gate then says. For each `att-*` worktree under `--worktrees` that the
builders' rule would act on (HEAD an ancestor of `<sha>`, off its
first-parent line) and whose `git status --porcelain` is empty, `target/`
goes and nothing else does: the tree and its branch stay, so a lane sent
its failing test after a red gate rebuilds and loses no work. A dirty
merged lane is somebody working, and keeps its `target/`. The same refusals
hold for a `target` that is a symlink or resolves outside its tree. It
ends `Lanes: N cleaned, X GiB`.

**`--lanes --landed`** (the pass of 2026-12-25, evening) asks no merge: an
`att-*` tree whose HEAD is its branch's tip on `origin` (the tracking ref the
lane's own push moved), whose status is clean, whose item's journal quotes
its lane gate there and in which nothing builds or runs loses its `target/`,
about 10 GB, and keeps its tree. The quote is the waiter's own test of a
landing (`lanewait.gate_quote_of`): lane 5726 pushed a bank mid-item, its
journal headed draft, and built cold after this step took its `target/`
(2026-12-28).

**The incremental step** (the same pass). With four lanes out the disk fell
132 to 109 GB in fifty minutes: the gate tree's `target/release/incremental`
held 11 GB of old sessions and the integration tree's 10. rustc keeps a
folder `<crate>-<hash>` a configuration, with a session `s-*` a build
inside, and removes no folder whose configuration went (a new flag, feature
or toolchain). For every profile of every tree under `--worktrees`, each
crate keeps its two newest folders and each folder its two newest sessions,
as the driver kept them by hand. What goes costs a crate's next build its
incremental state and nothing else. A tree is left whole while a `cargo` or
`rustc` stands in it, a program of its `target/` runs, or cargo holds a
profile's lock; the locks are held here while the step deletes, and a
process list that cannot be read counts as a build at work.
**`--older-than <hours>`** spares what was built since: one gate writes six
`rondata` folders and four `sim` in the debug profile alone, a
configuration each, and pruned to two every gate would build the rest
again. `tools/gate_run.sh` runs the step after a green gate at 6 hours; by
hand, for the disk, it runs without. It ends `Incremental: N
folders and M sessions pruned, X GiB`.

**The oracle step.** `cargo run -q -p rondata -- <install> --gc-oracle
<dir> …` from this checkout (`rondata::diff::oracle::gc_tree`): every
generation of every `.ron-oracle-v1` cache under each directory but the
running build's own two and any another process marked in use within
`rondata::diff::oracle::IN_USE` (a lane on its own parser fingerprint is
working in it). Each directory prints `gc-oracle <dir>: N cache(s), M stale
generation(s) removed, K in use kept, F failed; kept <g> and <g>`; a
removal that fails (a writer racing it) is a `gc-oracle <dir>: failed: …`
line, the rest of the sweep stands, and cargo exits 1, so the step ends
`Disk: step failed`. The debug profile is the binary the gate's survey
step already built (`cargo run -p rondata`), so the step compiles nothing;
a generation is a hash of the parser sources' text, the same in either
profile. The directories default to the golden archive and the data root
as `tools/archive_census.py` resolves them (`$RON_GOLDEN_DIR` or
`~/ron-golden`, and `~/ron-data`), plus the queue lane's logs
(`$RON_GAMELOG_DIR`) when they are under neither. A generation removed
loses nothing it cannot rebuild: its next read misses and re-decodes from
the dump.

Both steps end with `Disk: <N> GB free` for the volume holding `$HOME`, and
a `Disk: LOW` line naming the remedy under 30 GB. A failure prints `Disk:
step failed: …` and exits 1; the gate's verdict never depends on it.
"""
import argparse
import contextlib
import fcntl
import os
import re
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
LOW_GB = 30  # the steering pass of 2026-11-12: a gate's test run fills ~10-20 GB


def git(cwd, *args, check=True):
    p = subprocess.run(['git', *args], cwd=cwd, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise RuntimeError(f'git {" ".join(args)}: {p.stderr.strip() or p.stdout.strip()}')
    return p


def worktrees(cwd):
    """`(path, head, branch)` for every worktree of the repository holding
    `cwd`; `branch` is the short name, or `None` for a detached tree."""
    out, path, head, branch = [], None, None, None
    for line in git(cwd, 'worktree', 'list', '--porcelain').stdout.splitlines() + ['']:
        if line.startswith('worktree '):
            path, head, branch = Path(line[9:]), None, None
        elif line.startswith('HEAD '):
            head = line[5:]
        elif line.startswith('branch '):
            branch = line[7:].removeprefix('refs/heads/')
        elif line == '' and path is not None:
            out.append((path, head, branch))
            path = None
    return out


def allocated(path):
    """Allocated bytes under `path`, itself included, never through a symlink."""
    total = os.lstat(path).st_blocks * 512
    for dirpath, dirnames, filenames in os.walk(path, followlinks=False):
        for name in dirnames + filenames:
            try:
                total += os.lstat(os.path.join(dirpath, name)).st_blocks * 512
            except FileNotFoundError:
                pass
    return total


def gib(n):
    return f'{n / (1 << 30):.2f} GiB'


LSOF = '/usr/sbin/lsof'
CARGO_LOCKS = ('.cargo-lock', '.cargo-build-lock', '.cargo-artifact-lock')


def profiles(target):
    """`target/<profile>` and `target/<triple>/<profile>`, by the lock cargo
    leaves in each or the `incremental` it holds; no symlink is one."""
    found = []
    for d in [*Path(target).glob('*'), *Path(target).glob('*/*')]:
        if (d.is_dir() and not d.is_symlink() and not d.parent.is_symlink() and d.parent.name != 'incremental'
                and ((d / CARGO_LOCKS[0]).exists() or (d / 'incremental').is_dir())):
            found.append(d)
    return sorted(found)


@contextlib.contextmanager
def quiet(tree):
    """Yields None with cargo's locks on `tree`'s profiles held here, so no
    build starts under a removal, or why the tree is not quiet."""
    held = []
    try:
        yield _at_work(tree, held)
    finally:
        for lock in held:
            lock.close()


def _at_work(tree, held):
    root = os.path.realpath(tree)
    for profile in profiles(Path(tree) / 'target'):
        for name in CARGO_LOCKS:
            if (profile / name).is_file():
                lock = (profile / name).open('a')
                held.append(lock)
                try:
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    return f'a build at work holds {profile.name}/{name}'
    try:
        # `-c` matches a name's start: cargo-clippy and clippy-driver with them. Exit 1 is no match.
        cwds = subprocess.run([LSOF, '-w', '-a', '-d', 'cwd', '-c', 'cargo', '-c', 'rustc', '-c', 'rustdoc', '-c', 'clippy',
                               '-Fn'], capture_output=True, text=True, timeout=30)
        runs = subprocess.run(['ps', '-axww', '-o', 'args='], capture_output=True, text=True, timeout=30)
        if cwds.returncode not in (0, 1) or runs.returncode != 0:
            raise OSError(f'lsof exit {cwds.returncode}, ps exit {runs.returncode}')
    except (OSError, subprocess.SubprocessError) as e:
        return f'whether a build is at work cannot be read ({e})'
    if any(l[1:] == root or l[1:].startswith(root + os.sep) for l in cwds.stdout.splitlines() if l.startswith('n')):
        return 'a cargo or rustc is at work in it'
    if any(f'{r}{os.sep}target{os.sep}' in l for l in runs.stdout.splitlines() for r in {root, str(tree)}):
        return 'a program of its target/ is at work'
    return None


def target_refusal(tree):
    """Why `tree`'s `target` is not one to remove, or None (none at all is None)."""
    target = tree / 'target'
    try:
        st = os.lstat(target)
    except FileNotFoundError:
        return None
    if stat.S_ISLNK(st.st_mode):
        return 'target is a symlink: refused'
    if not stat.S_ISDIR(st.st_mode):
        return 'target is not a directory: refused'
    if Path(os.path.realpath(target)).parent != Path(os.path.realpath(tree)):
        return 'target resolves outside the tree: refused'
    return None


def verdict(tree, head, sha, line, repo):
    """`None` when `tree` is a merged builder this step may act on, else why
    it stays untouched."""
    if head is None:
        return 'no HEAD'
    if head in line:
        return f"on {sha[:10]}'s first-parent line (fresh, or cut from a booked tip)"
    if git(repo, 'merge-base', '--is-ancestor', head, sha, check=False).returncode != 0:
        return f'not merged into {sha[:10]} (in flight)'
    if not tree.is_dir():
        return 'no tree on disk'
    return target_refusal(tree)


def builders(sha, wt_dir, repo, dry_run=False, out=None):
    """Reap every merged, clean `agent-*` tree under `wt_dir` (tree and
    branch), and clean a merged dirty one's `target/`. `repo` is the checkout
    git runs in, whose HEAD `git branch -d` measures a branch against. Raises
    after the last tree when any removal failed."""
    out = out or sys.stdout
    wt_dir = Path(wt_dir).resolve()
    sha = git(repo, 'rev-parse', '--verify', f'{sha}^{{commit}}').stdout.strip()
    line = set(git(repo, 'rev-list', '--first-parent', sha).stdout.split())
    freed = reaped = dirty_cleaned = 0
    failed = []
    for tree, head, branch in worktrees(repo):
        if not tree.name.startswith('agent-'):
            continue
        try:
            Path(os.path.realpath(tree)).relative_to(wt_dir)
        except ValueError:
            continue
        h = (head or '-')[:10]
        why = verdict(tree, head, sha, line, repo)
        if why is not None:
            print(f'kept          {tree.name}  {h}  {why}', file=out)
            continue
        status = git(tree, 'status', '--porcelain').stdout.splitlines()
        target = tree / 'target'
        if status:
            shown = ', '.join(l.strip() for l in status[:3]) + (f', ... {len(status)} in all' if len(status) > 3 else '')
            size = allocated(target) if os.path.isdir(target) else 0
            if size and not dry_run:
                shutil.rmtree(target)
            freed += size
            dirty_cleaned += bool(size)
            what = f'target/ {gib(size)} {"to free" if dry_run else "freed"}' if size else 'no target/'
            print(f'{"would clean " if dry_run else "kept dirty  "}  {tree.name}  {h}  {what}; '
                  f'dirty, the tree stays; status: {shown}', file=out)
            continue
        size = allocated(tree)
        named = f'branch {branch}' if branch else 'no branch (detached)'
        if dry_run:
            freed += size
            reaped += 1
            print(f'would reap    {tree.name}  {h}  tree and {named}, {gib(size)} to free '
                  f'(merged into {sha[:10]})', file=out)
            continue
        removed = git(repo, 'worktree', 'remove', '-f', '-f', str(tree), check=False)
        if removed.returncode != 0:
            failed.append(tree.name)
            print(f'FAILED        {tree.name}  {h}  git worktree remove: '
                  f'{(removed.stderr or removed.stdout).strip()}', file=out)
            continue
        freed += size
        reaped += 1
        if branch:
            gone = git(repo, 'branch', '-d', branch, check=False)
            if gone.returncode != 0:
                failed.append(tree.name)
                why = ((gone.stderr or gone.stdout).strip().splitlines() or ['(no output)'])[0]
                print(f'FAILED        {tree.name}  {h}  tree removed, {gib(size)} freed; '
                      f'git branch -d {branch}: {why}', file=out)
                continue
        print(f'reaped        {tree.name}  {h}  tree and {named} removed, {gib(size)} freed '
              f'(merged into {sha[:10]})', file=out)
    if not dry_run:
        git(repo, 'worktree', 'prune')
    w = 'would be ' if dry_run else ''
    print(f'Builders: {reaped} {w}reaped, {dirty_cleaned} dirty {w}cleaned, {gib(freed)}', file=out)
    if failed:
        raise RuntimeError(f'{len(failed)} FAILED: {", ".join(failed)}')


def lanes(sha, wt_dir, repo, dry_run=False, out=None):
    """Clean the `target/` of every merged, clean `att-*` tree under
    `wt_dir`; the tree and its branch stay for `ccc rm`."""
    out = out or sys.stdout
    wt_dir = Path(wt_dir).resolve()
    sha = git(repo, 'rev-parse', '--verify', f'{sha}^{{commit}}').stdout.strip()
    line = set(git(repo, 'rev-list', '--first-parent', sha).stdout.split())
    freed = cleaned = 0
    for tree, head, _branch in worktrees(repo):
        if not tree.name.startswith('att-'):
            continue
        try:
            Path(os.path.realpath(tree)).relative_to(wt_dir)
        except ValueError:
            continue
        h = (head or '-')[:10]
        why = verdict(tree, head, sha, line, repo)
        if why is not None:
            print(f'kept          {tree.name}  {h}  {why}', file=out)
            continue
        status = git(tree, 'status', '--porcelain').stdout.splitlines()
        if status:
            print(f'kept          {tree.name}  {h}  merged and dirty ({len(status)} path(s)): '
                  'a lane at work keeps its target/', file=out)
            continue
        target = tree / 'target'
        size = allocated(target) if os.path.isdir(target) else 0
        if not size:
            print(f'kept          {tree.name}  {h}  no target/', file=out)
            continue
        if not dry_run:
            shutil.rmtree(target)
        freed += size
        cleaned += 1
        print(f'{"would clean " if dry_run else "cleaned     "}  {tree.name}  {h}  target/ {gib(size)} '
              f'{"to free" if dry_run else "freed"}; the tree and its branch stay (merged into {sha[:10]})',
              file=out)
    w = 'would be ' if dry_run else ''
    print(f'Lanes: {cleaned} {w}cleaned, {gib(freed)}', file=out)


def under(tree, wt_dir):
    try:
        Path(os.path.realpath(tree)).relative_to(wt_dir)
        return True
    except ValueError:
        return False


def quotes_its_gate(tree, head):
    """Whether the lane landed as the waiter reads it (`lanewait.gate_quote_of`,
    Loop 3853): its newest commit quotes the lane gate in the item's journal,
    a later line of the journals alone stepped over (8 of 56 landings)."""
    sys.path.insert(0, str(HERE))
    import lanewait
    item = re.match(r'att-(\d+)', tree.name)
    own = git(tree, 'rev-list', '-6', '--first-parent', '--no-merges', head, check=False).stdout.split()
    for sha in own if item else ():
        if lanewait.gate_quote_of(str(tree), sha, item[1]):
            return True
        paths = git(tree, 'show', '--format=', '--name-only', sha, check=False).stdout.split()
        if not paths or any(not p.startswith('docs/journal/') for p in paths):
            return False
    return False


def not_landed(tree, head, branch):
    """Why a lane's tree is not one that has landed on origin, or None."""
    if not tree.is_dir():
        return 'no tree on disk'
    if branch is None:
        return 'no branch (detached)'
    tip = git(tree, 'rev-parse', '--verify', '--quiet', f'refs/remotes/origin/{branch}', check=False).stdout.strip()
    if not tip:
        return 'no branch of that name on origin: not landed'
    if tip != head:
        return f"its HEAD is not origin's tip ({tip[:10]}): not landed"
    status = git(tree, 'status', '--porcelain').stdout.splitlines()
    if status:
        return f'pushed and dirty ({len(status)} path(s)): a lane at work keeps its target/'
    if not quotes_its_gate(tree, head):
        return 'pushed, and its journal quotes no lane gate yet: progress, not a landing (Loop 3853)'
    return target_refusal(tree)


def landed(wt_dir, repo, dry_run=False, out=None):
    """Clean the `target/` of every `att-*` tree under `wt_dir` that landed on
    origin's branch of the same name; the tree and branch stay."""
    out = out or sys.stdout
    wt_dir = Path(wt_dir).resolve()
    freed = cleaned = 0
    for tree, head, branch in worktrees(repo):
        if not tree.name.startswith('att-') or not under(tree, wt_dir):
            continue
        h = (head or '-')[:10]
        why = not_landed(tree, head, branch)
        target = tree / 'target'
        if why is None and not target.is_dir():
            why = 'no target/'
        if why is None:
            with quiet(tree) as why:
                if why is None:
                    size = allocated(target)
                    if not dry_run:
                        shutil.rmtree(target)
        if why is not None:
            print(f'kept          {tree.name}  {h}  {why}', file=out)
            continue
        freed += size
        cleaned += 1
        print(f'{"would clean " if dry_run else "cleaned     "}  {tree.name}  {h}  target/ {gib(size)} '
              f'{"to free" if dry_run else "freed"}; pushed, not merged by this step; the tree and its branch stay', file=out)
    print(f'Lanes: {cleaned} {"would be " if dry_run else ""}cleaned, {gib(freed)}', file=out)


KEPT = 2  # the newest folders of a crate, and the newest sessions of a folder


def stale(incremental, older_than=0):
    """`([folders], [sessions])` past the `KEPT` newest of `incremental`,
    none built within `older_than` hours."""
    def built(p):
        return max(q.lstat().st_mtime for q in (p, *(q for q in p.glob('s-*') if q.is_dir())))

    def past(paths):
        rest = sorted(((built(p), p) for p in paths), reverse=True)[KEPT:]
        return [p for when, p in rest if when < time.time() - older_than * 3600]
    crates, sessions = {}, []
    for d in incremental.iterdir():
        if d.is_dir() and not d.is_symlink() and '-' in d.name:
            crates.setdefault(d.name.rsplit('-', 1)[0], []).append(d)
    folders = [d for held in crates.values() for d in past(held)]
    for d in (d for held in crates.values() for d in held if d not in folders):
        sessions += past(s for s in d.glob('s-*') if s.is_dir() and not s.is_symlink())
    return folders, sessions


def incremental(wt_dir, repo, dry_run=False, out=None, older_than=0):
    """Prune every profile's `incremental` of every tree under `wt_dir`."""
    out = out or sys.stdout
    wt_dir = Path(wt_dir).resolve()
    folders_gone = sessions_gone = freed = 0
    for tree, _head, _branch in worktrees(repo):
        if not under(tree, wt_dir) or not tree.is_dir():
            continue
        why = target_refusal(tree)
        held = [] if why else [p / 'incremental' for p in profiles(tree / 'target')
                               if (p / 'incremental').is_dir() and not (p / 'incremental').is_symlink()]
        if why:
            print(f'kept          {tree.name}  {why}', file=out)
        if not any(any(stale(d, older_than)) for d in held):
            continue
        with quiet(tree) as why:
            if why:
                print(f'kept          {tree.name}  {why}', file=out)
                continue
            for d in held:
                count = sum(1 for x in d.iterdir() if x.is_dir())
                folders, sessions = stale(d, older_than)
                if not folders and not sessions:
                    continue
                size = sum(allocated(p) for p in (*folders, *sessions))
                if not dry_run:
                    for p in (*folders, *sessions):
                        shutil.rmtree(p)
                    for s in sessions:  # `s-<time>-<random>-<svh>` beside its `s-<time>-<random>.lock`
                        (s.parent / f'{s.name.rsplit("-", 1)[0]}.lock').unlink(missing_ok=True)
                folders_gone += len(folders)
                sessions_gone += len(sessions)
                freed += size
                print(f'{"would prune " if dry_run else "pruned      "}  {tree.name}  '
                      f'{d.relative_to(tree / "target")}: {len(folders)} of {count} folders and {len(sessions)} sessions, '
                      f'{gib(size)}', file=out)
    print(f'Incremental: {folders_gone} folders and {sessions_gone} sessions {"would be " if dry_run else ""}pruned, '
          f'{gib(freed)}', file=out)


def oracle_dirs():
    """The golden archive, the data root, and the lane's logs where they are under neither."""
    sys.path.insert(0, str(HERE))
    import archive_census
    roots = [archive_census.golden_root(), archive_census.data_root()]
    logs = os.path.realpath(archive_census.census_mod.ARCHIVE)
    if not any(logs == os.path.realpath(r) or logs.startswith(os.path.realpath(r) + os.sep) for r in roots):
        roots.append(archive_census.census_mod.ARCHIVE)
    return roots


def oracle(install, dirs, out=None):
    out = out or sys.stdout
    present = []
    for d in dirs:
        if os.path.isdir(d):
            present.append(d)
        else:
            print(f'gc-oracle {d}: not a directory; skipped', file=out)
    if not present:
        return
    cmd = ['cargo', 'run', '-q', '-p', 'rondata', '--', install]
    for d in present:
        cmd += ['--gc-oracle', d]
    p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    for l in p.stdout.splitlines() + p.stderr.splitlines():
        if l.startswith('gc-oracle '):
            print(l, file=out)
    if p.returncode != 0:
        tail = (p.stderr.strip().splitlines() or ['(no output)'])[-1]
        raise RuntimeError(f'cargo exited {p.returncode}: {tail}')


def free_lines(free):
    gb = free // 10**9
    lines = [f'Disk: {gb} GB free']
    if gb < LOW_GB:
        lines.append(f'Disk: LOW — under {LOW_GB} GB: `cargo clean --profile dev` in the integration worktree, '
                     '`python3 tools/archive_census.py` for the archive\'s candidates, '
                     'and `python3 tools/disk.py --sha <tip> --dry-run` for builders kept')
    return lines


def free_bytes():
    # ATTRITION_DISK_FREE_BYTES is the test fixture's seam (item 4968): a
    # fixture's HOME sits on the host's own disk, so without it the printed
    # lines follow whatever the machine has free. Nothing else sets it.
    pinned = os.environ.get('ATTRITION_DISK_FREE_BYTES')
    if pinned is not None:
        return int(pinned)
    return shutil.disk_usage(Path.home()).free


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    step = ap.add_mutually_exclusive_group(required=True)
    step.add_argument('--sha', help='the builders step: the gated commit')
    step.add_argument('--lanes', metavar='SHA', nargs='?', const='',
                      help='the lanes step: the commit a gate is about to run on, or --landed')
    step.add_argument('--incremental', action='store_true', help='the incremental step')
    step.add_argument('--gc', metavar='INSTALL', help='the oracle step: the install rondata reads')
    ap.add_argument('--older-than', type=float, default=0, metavar='HOURS',
                    help='with --incremental: spare what was built within this many hours')
    ap.add_argument('--landed', action='store_true', help='with --lanes: the clean lanes whose pushed journal quotes a gate, merged or not')
    ap.add_argument('--repo', default='.', help='the builders step: the checkout git runs in, at <sha> '
                    '(`git branch -d` measures against its HEAD; default the current directory)')
    ap.add_argument('--worktrees', help="the builders' directory (default the repository's .claude/worktrees)")
    ap.add_argument('--dry-run', action='store_true', help='the builders step prints and removes nothing')
    ap.add_argument('--dir', action='append', help='the oracle step: a directory to collect (repeatable; '
                    'default the golden archive and the data root)')
    a = ap.parse_args(argv)
    if a.landed != (a.lanes == ''):
        ap.error('--lanes takes the gated commit, or --landed and no commit')
    code = 0
    try:
        if not a.gc:
            wt = a.worktrees
            if wt is None:
                common = git(a.repo, 'rev-parse', '--path-format=absolute', '--git-common-dir').stdout.strip()
                wt = Path(common).parent / '.claude' / 'worktrees'
            if a.sha:
                builders(a.sha, wt, a.repo, a.dry_run)
            elif a.incremental:
                incremental(wt, a.repo, a.dry_run, older_than=a.older_than)
            elif a.landed:
                landed(wt, a.repo, a.dry_run)
            else:
                lanes(a.lanes, wt, a.repo, a.dry_run)
        else:
            oracle(a.gc, a.dir or oracle_dirs())
    except Exception as e:  # noqa: BLE001 — a disk step never takes the gate down with it
        print(f'Disk: step failed: {e}')
        code = 1
    sys.stdout.flush()
    for l in free_lines(free_bytes()):
        print(l)
    return code


if __name__ == '__main__':
    sys.exit(main())
