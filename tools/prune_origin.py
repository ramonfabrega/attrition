#!/usr/bin/env python3
"""prune_origin.py — delete the branches on origin that `origin/main` already holds.

    python3 tools/prune_origin.py          # dry run: what would go, and why the rest stay
    python3 tools/prune_origin.py --yes    # delete them, in one push

Every lane pushes its branch so a landing survives a reaped tree, and the
merged branch then stands on origin for good: 221 stood at the pass of
2026-11-30, second (DECISIONS 167 §11), each a ref nothing reads. A session's
`git push --delete` is refused by the classifier as destructive, one branch at
a time; this is the one command a narrow allow rule can name.

A branch goes only when all of these hold, so a delete loses no commit:

- its tip is an ancestor of `origin/main` (fetched first) — merged, every
  commit of it on the trunk;
- it is not `main`, `HEAD` or the driver's `worktree-replan-pdb`;
- no worktree of this repository has it checked out (a live lane's branch,
  which a fresh lane pushes at its base and is an ancestor until it builds).

The delete is leased on the tip the dry run read
(`--force-with-lease=<ref>:<sha>`), so a branch pushed to in between stays.
A branch that is not merged is listed and never touched: those are a person's
to read (`git log origin/main..origin/<branch>`).
"""
import argparse
import subprocess
import sys

KEEP = {'main', 'HEAD', 'worktree-replan-pdb'}


def git(*args, cwd=None, check=True):
    return subprocess.run(['git', *args], cwd=cwd, capture_output=True, text=True, check=check).stdout


def origin_branches(cwd=None):
    """`{name: sha}` for every branch on origin, as the last fetch read it."""
    out = git('for-each-ref', '--format=%(refname:strip=3) %(objectname)', 'refs/remotes/origin', cwd=cwd)
    return dict(line.split() for line in out.splitlines() if line and not line.startswith('HEAD '))


def checked_out(cwd=None):
    """The branches a worktree of this repository has checked out."""
    out = git('worktree', 'list', '--porcelain', cwd=cwd)
    return {line.removeprefix('branch refs/heads/') for line in out.splitlines() if line.startswith('branch ')}


def is_ancestor(sha, tip, cwd=None):
    return subprocess.run(['git', 'merge-base', '--is-ancestor', sha, tip], cwd=cwd).returncode == 0


def plan(branches, trunk, live, ancestor):
    """`(gone, kept)`: `gone` the `(name, sha)` a delete takes, `kept` the
    `(name, why)` it leaves. `ancestor(sha, trunk)` says whether the trunk holds a tip."""
    gone, kept = [], []
    for name, sha in sorted(branches.items()):
        if name in KEEP:
            kept.append((name, 'the trunk or the driver'))
        elif name in live:
            kept.append((name, 'checked out in a worktree'))
        elif not ancestor(sha, trunk):
            kept.append((name, 'not merged into origin/main'))
        else:
            gone.append((name, sha))
    return gone, kept


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--yes', action='store_true', help='delete; without it, a dry run')
    ap.add_argument('--repo', default=None, help='the checkout git runs in (default: here)')
    args = ap.parse_args(argv)
    git('fetch', '--prune', '--quiet', 'origin', cwd=args.repo)
    trunk = git('rev-parse', 'origin/main', cwd=args.repo).strip()
    gone, kept = plan(origin_branches(args.repo), trunk, checked_out(args.repo),
                      lambda sha, tip: is_ancestor(sha, tip, args.repo))
    for name, why in kept:
        if why != 'the trunk or the driver':
            print(f'keep  {name}: {why}')
    print(f'prune_origin: {len(gone)} merged branch(es) to delete, {len(kept)} kept')
    if not gone or not args.yes:
        if gone:
            print('prune_origin: dry run; --yes deletes them')
        return 0
    leases = [f'--force-with-lease=refs/heads/{n}:{s}' for n, s in gone]
    refspecs = [f':refs/heads/{n}' for n, _ in gone]
    done = subprocess.run(['git', 'push', '--quiet', '--atomic', *leases, 'origin', *refspecs], cwd=args.repo)
    if done.returncode:
        print(f'prune_origin: the push exited {done.returncode}; nothing was deleted (--atomic)', file=sys.stderr)
        return done.returncode
    print(f'prune_origin: deleted {len(gone)} branch(es) on origin')
    return 0


if __name__ == '__main__':
    sys.exit(main())
