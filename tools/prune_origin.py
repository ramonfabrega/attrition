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

    python3 tools/prune_origin.py --lanes --yes    # the lanes' branches alone

**`tools/handover.py push` runs the `--lanes` form after every push**
(DECISIONS 187 §3; Ramon, 2026-12-14: "can delete; figure out the proper way
so they don't pile up"). 535 stood that day, and a driver deleting by hand
took one whose commits `origin/main` did not hold yet. `--lanes` takes only
the names a lane's spawn gives its branch (`LANES`); a `codex/*` branch is
Astra's and a person's to settle (DECISIONS 60), merged or not.
"""
import argparse
import subprocess
import sys

KEEP = {'main', 'HEAD', 'worktree-replan-pdb'}
# What a lane's spawn names its branch (`ccc spawn att-<N>` cuts
# `worktree-att-<N>`; `lane-<N>` and `item-<N>` are November's).
LANES = ('worktree-att-', 'lane-', 'item-')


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


def plan(branches, trunk, live, ancestor, only=None):
    """`(gone, kept)`: `gone` the `(name, sha)` a delete takes, `kept` the
    `(name, why)` it leaves. `ancestor(sha, trunk)` says whether the trunk holds a tip.
    `only` is a tuple of name prefixes: a branch outside them is kept, merged or not."""
    gone, kept = [], []
    for name, sha in sorted(branches.items()):
        if name in KEEP:
            kept.append((name, 'the trunk or the driver'))
        elif only is not None and not name.startswith(tuple(only)):
            kept.append((name, "not a lane's branch"))
        elif name in live:
            kept.append((name, 'checked out in a worktree'))
        elif not ancestor(sha, trunk):
            kept.append((name, 'not merged into origin/main'))
        else:
            gone.append((name, sha))
    return gone, kept


def prune(cwd=None, yes=False, only=None):
    """`(exit, gone, kept)`: the plan read off a fresh fetch and, with `yes`,
    carried out in one atomic, leased push. Nothing is deleted on a failed push."""
    git('fetch', '--prune', '--quiet', 'origin', cwd=cwd)
    trunk = git('rev-parse', 'origin/main', cwd=cwd).strip()
    gone, kept = plan(origin_branches(cwd), trunk, checked_out(cwd),
                      lambda sha, tip: is_ancestor(sha, tip, cwd), only=only)
    if not gone or not yes:
        return 0, gone, kept
    leases = [f'--force-with-lease=refs/heads/{n}:{s}' for n, s in gone]
    refspecs = [f':refs/heads/{n}' for n, _ in gone]
    done = subprocess.run(['git', 'push', '--quiet', '--atomic', *leases, 'origin', *refspecs], cwd=cwd,
                          capture_output=True, text=True)
    if done.returncode == 0:
        git('fetch', '--prune', '--quiet', 'origin', cwd=cwd)
    return done.returncode, gone, kept


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--yes', action='store_true', help='delete; without it, a dry run')
    ap.add_argument('--lanes', action='store_true', help=f"only a lane's branch: {', '.join(n + '*' for n in LANES)}")
    ap.add_argument('--repo', default=None, help='the checkout git runs in (default: here)')
    args = ap.parse_args(argv)
    code, gone, kept = prune(args.repo, args.yes, LANES if args.lanes else None)
    for name, why in kept:
        if why not in ('the trunk or the driver', "not a lane's branch"):
            print(f'keep  {name}: {why}')
    print(f'prune_origin: {len(gone)} merged branch(es) to delete, {len(kept)} kept')
    if not gone or not args.yes:
        if gone:
            print('prune_origin: dry run; --yes deletes them')
        return 0
    if code:
        print(f'prune_origin: the push exited {code}; nothing was deleted (--atomic)', file=sys.stderr)
        return code
    print(f'prune_origin: deleted {len(gone)} branch(es) on origin')
    return 0


if __name__ == '__main__':
    sys.exit(main())
