"""`tools/disk.py`: the booking gate's two disk steps (the steering pass of
2026-11-12, after the disk filled to 0 GB during a builder's test run).

The builders step reaps a merged builder's tree and branch after a green
gate, or only its `target/` when the tree is dirty; it is tested on a
fixture repository made with real `git`, never on this one. The oracle step
is tested by its command line only, against a fake `cargo` that records its
arguments: no real cache is deleted by a test.

Red first: there was no `disk.py`; with the first-parent test left out of
the rule, (b) the fresh builder and (e) the builder cut from an earlier tip
are reaped; with the ancestor test left out, (c) the builder in flight is;
with a rule that asks whether the tip forks straight off the line, (d) the
builder that merged its base is kept; with the dirt test left out, a dirty
merged tree is reaped; with `git branch -D`, a branch `-d` refuses is
deleted.
"""
import atexit
import fcntl
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import disk  # noqa: E402


def git(d, *args):
    return subprocess.run(['git', '-C', str(d), *args], check=True, capture_output=True, text=True).stdout.strip()


def commit(d, name, text):
    (Path(d) / f'{name}.txt').write_text(text)
    git(d, 'add', f'{name}.txt')
    git(d, 'commit', '-q', '-m', name)
    return git(d, 'rev-parse', 'HEAD')


def built(tree):
    """A `target/` holding a file, as a cargo build leaves one."""
    (tree / 'target' / 'release').mkdir(parents=True)
    (tree / 'target' / 'release' / 'rondata').write_bytes(b'\0' * 65536)
    return tree / 'target'


class Fixture:
    """An integration branch `main` and its worktrees under
    `.claude/worktrees`, each on a branch `worktree-<name>`:

    (a) `agent-merged`: one commit, merged with `--no-ff`;
    (b) `agent-fresh`: cut on the booked tip, no commit of its own;
    (c) `agent-flight`: one commit, unmerged;
    (d) `agent-based`: one commit, then the base merged into it, then
        merged with `--no-ff`;
    (e) `agent-older`: cut on an earlier booked tip, no commit;
    and two trees that are not builders, both on merged commits: `gate`
    (detached at the tip) and `att-1` (a lane's, merged with `--no-ff`).

    Built once a process and copied for each test: 35 git commands a test were
    most of this suite's seconds (item 5783)."""

    first = None

    def __init__(self):
        if Fixture.first is None:
            Fixture.first = Fixture.__new__(Fixture)
            Fixture.first.build()
            atexit.register(Fixture.first.tmp.cleanup)
        first = Fixture.first
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name) / 'repo'
        shutil.copytree(first.root, self.root, symlinks=True)
        # A worktree and its repository name each other by their absolute paths.
        for name in [*self.root.glob('.git/worktrees/*/gitdir'), *self.root.glob('.claude/worktrees/*/.git')]:
            name.write_text(re.sub(r'.*/repo/', lambda _: ('gitdir: ' if name.name == '.git' else '')
                                   + f'{os.path.realpath(self.root)}/', name.read_text()))
        self.wt = self.root / '.claude' / 'worktrees'
        self.base, self.tip = first.base, first.tip
        self.trees = {name: self.wt / name for name in first.trees}
        self.targets = {name: self.root / path.relative_to(first.root) for name, path in first.targets.items()}

    def build(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = self.root = Path(self.tmp.name) / 'repo'
        d.mkdir()
        git(d, 'init', '-q', '-b', 'main')
        git(d, 'config', 'user.email', 't@t')
        git(d, 'config', 'user.name', 't')
        (d / '.gitignore').write_text('target/\n.claude/\n')
        git(d, 'add', '.gitignore')
        self.base = commit(d, 'base', 'base\n')
        self.wt = d / '.claude' / 'worktrees'
        self.wt.mkdir(parents=True)
        self.trees = {}
        flight = self.tree('agent-flight')
        commit(flight, 'flight', 'in flight\n')
        based = self.tree('agent-based')
        commit(based, 'based', 'before the base moved\n')
        lane = self.tree('att-1')
        commit(lane, 'lane', 'a lane\n')
        git(d, 'merge', '-q', '--no-ff', '-m', 'merge att-1', 'worktree-att-1')
        self.tree('agent-older')
        merged = self.tree('agent-merged')
        commit(merged, 'merged', 'merged\n')
        git(d, 'merge', '-q', '--no-ff', '-m', 'merge agent-merged', 'worktree-agent-merged')
        git(based, 'merge', '-q', '--no-ff', '-m', 'merge the base into the builder', 'main')
        git(d, 'merge', '-q', '--no-ff', '-m', 'merge agent-based', 'worktree-agent-based')
        self.tip = git(d, 'rev-parse', 'HEAD')
        self.tree('agent-fresh')
        gate = self.wt / 'gate'
        git(d, 'worktree', 'add', '-q', '--detach', str(gate), self.tip)
        self.trees['gate'] = gate
        self.targets = {name: built(path) for name, path in self.trees.items()}

    def tree(self, name):
        path = self.wt / name
        git(self.root, 'worktree', 'add', '-q', '-b', f'worktree-{name}', str(path), 'main')
        self.trees[name] = path
        return path

    def run(self, *extra):
        out = StringIO()
        with redirect_stdout(out):
            code = disk.main(['--sha', self.tip, '--repo', str(self.root), '--worktrees', str(self.wt), *extra])
        return code, out.getvalue()

    def standing(self):
        return {name: target.is_dir() for name, target in self.targets.items()}

    def branches(self):
        return set(git(self.root, 'branch', '--format=%(refname:short)').split())

    def registered(self):
        return {Path(l[9:]).name for l in git(self.root, 'worktree', 'list', '--porcelain').splitlines()
                if l.startswith('worktree ')}


def verdicts(out):
    """`{tree: its line}` for the builders step's per-tree lines."""
    rows = {}
    for l in out.splitlines():
        parts = l.split()
        for p in parts:
            if p.startswith(('agent-', 'att-')):
                rows.setdefault(p, l)
                break
    return rows


class Lanes(unittest.TestCase):
    """The lanes step (the pass of 2026-11-29, DECISIONS 164 §6): before a
    gate, a merged, clean `att-*` tree loses its `target/` and nothing else.
    Red first: with the `att-` test turned to `agent-`, (a) keeps its
    `target/` and the builders lose theirs; with the dirt test left out, (c)
    a lane at work loses its build; with the first-parent test left out of
    `verdict`, (b) the freshly cut lane does."""

    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.tmp.cleanup)
        # (b) a lane cut on the booked tip, and (d) one in flight.
        self.f.tree('att-2')
        flight = self.f.tree('att-3')
        commit(flight, 'lane3', 'in flight\n')
        for name in ('att-2', 'att-3'):
            self.f.targets[name] = built(self.f.trees[name])

    def run_lanes(self, *extra):
        out = StringIO()
        with redirect_stdout(out):
            code = disk.main(['--lanes', self.f.tip, '--repo', str(self.f.root),
                              '--worktrees', str(self.f.wt), *extra])
        return code, out.getvalue()

    def test_a_merged_clean_lane_loses_its_target_and_keeps_its_tree(self):
        before = (self.f.registered(), self.f.branches())
        code, out = self.run_lanes()
        self.assertEqual(code, 0, out)
        standing = self.f.standing()
        self.assertFalse(standing.pop('att-1'))       # (a) merged and clean
        self.assertTrue(all(standing.values()), standing)  # every builder, the gate, (b) and (d)
        self.assertTrue((self.f.trees['att-1'] / 'lane.txt').is_file())
        self.assertEqual((self.f.registered(), self.f.branches()), before)
        rows = verdicts(out)
        self.assertEqual(sorted(rows), ['att-1', 'att-2', 'att-3'])
        self.assertRegex(rows['att-1'], r'^cleaned .*target/ .*freed; the tree and its branch stay')
        self.assertIn('first-parent', rows['att-2'])
        self.assertIn('not merged', rows['att-3'])
        self.assertRegex(out, r'(?m)^Lanes: 1 cleaned, \d+\.\d\d GiB$')
        self.assertRegex(out, r'(?m)^Disk: \d+ GB free$')

    def test_a_dirty_merged_lane_is_at_work_and_keeps_its_target(self):
        (self.f.trees['att-1'] / 'scratch.txt').write_text('uncommitted\n')
        code, out = self.run_lanes()
        self.assertEqual(code, 0, out)
        self.assertTrue(self.f.targets['att-1'].is_dir())
        self.assertIn('merged and dirty', verdicts(out)['att-1'])
        self.assertRegex(out, r'(?m)^Lanes: 0 cleaned, 0\.00 GiB$')

    def test_a_dry_run_cleans_nothing(self):
        code, out = self.run_lanes('--dry-run')
        self.assertEqual(code, 0, out)
        self.assertTrue(all(self.f.standing().values()))
        self.assertRegex(verdicts(out)['att-1'], r'^would clean .*to free')
        self.assertRegex(out, r'(?m)^Lanes: 1 would be cleaned, ')

    def test_a_target_that_is_a_symlink_is_refused(self):
        target = self.f.targets['att-1']
        elsewhere = Path(self.f.tmp.name) / 'elsewhere'
        target.rename(elsewhere)
        target.symlink_to(elsewhere)
        code, out = self.run_lanes()
        self.assertEqual(code, 0, out)
        self.assertTrue((elsewhere / 'release' / 'rondata').is_file())
        self.assertIn('symlink', verdicts(out)['att-1'])


class Landed(unittest.TestCase):
    """`--lanes --landed` (the pass of 2026-12-25, evening): a lane that has
    pushed its branch and is clean loses its `target/` before its merge; the
    driver cleared each by hand, about 10 GB a lane."""

    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.tmp.cleanup)
        origin = Path(self.f.tmp.name) / 'origin.git'
        git(self.f.root, 'init', '-q', '--bare', str(origin))
        git(self.f.root, 'remote', 'add', 'origin', str(origin))
        for name in ('att-2', 'att-3', 'att-4', 'att-5'):
            tree = self.f.tree(name)
            commit(tree, name, 'its work\n')
            self.journal(tree, name[4:], self.QUOTE)
            if name != 'att-3':  # never pushed
                git(tree, 'push', '-q', 'origin', f'worktree-{name}')
            self.f.targets[name] = built(tree)
        commit(self.f.trees['att-4'], 'more', 'past its push\n')
        (self.f.trees['att-5'] / 'scratch.txt').write_text('uncommitted\n')

    QUOTE = '> Lane verdict: green, nothing red\n'

    def journal(self, tree, item, words, head='built'):
        path = tree / 'docs' / 'journal' / f'2026-12-29-item-{item}.md'
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f'# Item {item}: {head}\n\n{words}')
        git(tree, 'add', '-A')
        git(tree, 'commit', '-q', '-m', f'Item {item}: the journal')

    def lane(self, name, *steps):
        """A lane pushed after `steps`, each a word: `work`, `quote` or `note`."""
        tree, words = self.f.tree(name), ''
        for k, step in enumerate(steps):
            if step == 'work':
                commit(tree, f'{name}-{k}', 'its work\n')
            else:
                words += self.QUOTE if step == 'quote' else f'A line, {k}.\n'
                self.journal(tree, name[4:], words, head='draft' if step == 'draft' else 'built')
        git(tree, 'push', '-q', 'origin', f'worktree-{name}')
        self.f.targets[name] = built(tree)

    def test_a_bank_pushed_mid_item_keeps_its_target(self):
        # lane-5726, 2026-12-28: a commit pushed with its journal headed draft, and the lane built cold.
        self.lane('att-6', 'work', 'draft')
        self.lane('att-7', 'work')                   # no journal yet
        self.lane('att-8', 'work', 'quote', 'work')  # a second round after a gate
        rows = verdicts(self.run_landed()[1])
        for name in ('att-6', 'att-7', 'att-8'):
            self.assertIn('quotes no lane gate', rows[name])
            self.assertTrue(self.f.targets[name].is_dir(), name)

    def test_a_journal_s_line_after_its_quote_is_landed_still(self):
        # 8 of the 56 landings before 2026-12-29 pushed one: `the merged tree's tests in the journal`.
        self.lane('att-6', 'work', 'quote', 'note')
        self.run_landed()
        self.assertFalse(self.f.targets['att-6'].is_dir())

    def run_landed(self, *extra):
        out = StringIO()
        with redirect_stdout(out):
            code = disk.main(['--lanes', '--landed', '--repo', str(self.f.root), '--worktrees', str(self.f.wt), *extra])
        return code, out.getvalue()

    def test_a_pushed_clean_lane_loses_its_target_and_no_other_does(self):
        before = (self.f.registered(), self.f.branches())
        code, out = self.run_landed()
        self.assertEqual(code, 0, out)
        standing = self.f.standing()
        self.assertFalse(standing.pop('att-2'))
        self.assertTrue(all(standing.values()), standing)
        self.assertTrue((self.f.trees['att-2'] / 'att-2.txt').is_file())
        self.assertEqual((self.f.registered(), self.f.branches()), before)
        rows = verdicts(out)
        self.assertRegex(rows['att-2'], r'^cleaned .*target/ .*pushed')
        self.assertIn('no branch of that name on origin', rows['att-3'])
        self.assertIn("is not origin's tip", rows['att-4'])
        self.assertIn('dirty', rows['att-5'])
        self.assertRegex(out, r'(?m)^Lanes: 1 cleaned, \d+\.\d\d GiB$')

    def test_a_dry_run_and_a_build_at_work_clean_nothing(self):
        self.assertRegex(verdicts(self.run_landed('--dry-run')[1])['att-2'], r'^would clean ')
        self.assertTrue(self.f.targets['att-2'].is_dir())
        with holding(self.f.targets['att-2'] / 'release'):
            code, out = self.run_landed()
        self.assertEqual(code, 0, out)
        self.assertIn('at work', verdicts(out)['att-2'])
        self.assertTrue(self.f.targets['att-2'].is_dir())

    def test_landed_goes_with_the_lanes_step_alone(self):
        for argv in (['--sha', 'HEAD', '--landed'], ['--lanes'], ['--incremental', '--landed']):
            with self.assertRaises(SystemExit), redirect_stderr(StringIO()):
                disk.main([*argv, '--repo', str(self.f.root), '--worktrees', str(self.f.wt)])


@contextmanager
def holding(profile):
    """Cargo's own lock on a profile's directory, as a build holds it."""
    with (profile / '.cargo-lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


class Incremental(unittest.TestCase):
    """The prune of `incremental` (the same pass): the gate tree's release
    held 11 GB of old sessions and the integration tree's 10. A crate has a
    folder `<crate>-<hash>` a configuration and each a session `s-*` a
    build; nothing removed a folder whose configuration went."""

    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.tmp.cleanup)
        self.gate = self.f.trees['gate']

    def folder(self, tree, profile, name, age, sessions=1):
        d = tree / 'target' / profile / 'incremental' / name
        for k in range(sessions):
            s = d / f's-{name}{k}-0abc-svh'
            s.mkdir(parents=True)
            (s / 'dep-graph.bin').write_bytes(b'\0' * 65536)
            (d / f's-{name}{k}-0abc.lock').touch()
            when = time.time() - age - 60 * (sessions - k)
            os.utime(s, (when, when))
        os.utime(d, (time.time() - age,) * 2)
        return d

    def prune(self, *extra):
        out = StringIO()
        with redirect_stdout(out):
            code = disk.main(['--incremental', '--repo', str(self.f.root), '--worktrees', str(self.f.wt), *extra])
        return code, out.getvalue()

    def names(self, tree, profile):
        return sorted(p.name for p in (tree / 'target' / profile / 'incremental').iterdir())

    def test_each_crate_keeps_its_two_newest_in_every_profile_of_every_tree(self):
        for tree, profile in ((self.gate, 'release'), (self.gate, 'debug'), (self.f.trees['agent-fresh'], 'release')):
            for k, h in enumerate(('0a', '0b', '0c', '0d')):
                self.folder(tree, profile, f'sim-{h}', 1000 * k)
            self.folder(tree, profile, 'sim_probe-0a', 90000)
            self.folder(tree, profile, 'sim_probe-0b', 80000)
        code, out = self.prune()
        self.assertEqual(code, 0, out)
        for tree, profile in ((self.gate, 'release'), (self.gate, 'debug'), (self.f.trees['agent-fresh'], 'release')):
            self.assertEqual(self.names(tree, profile), ['sim-0a', 'sim-0b', 'sim_probe-0a', 'sim_probe-0b'])
        self.assertTrue((self.gate / 'target/release/rondata').is_file())
        self.assertRegex(out, r'(?m)^pruned +gate  release/incremental: 2 of 6 folders and 0 sessions, ')
        self.assertRegex(out, r'(?m)^Incremental: 6 folders and 0 sessions pruned, \d+\.\d\d GiB$')

    def test_what_was_built_since_the_hours_given_is_spared(self):
        # One gate writes six `rondata` folders in one profile, each a live configuration.
        for k in range(5):
            self.folder(self.gate, 'debug', f'rondata-0{k}', 60 * k if k < 4 else 7 * 3600)
        code, out = self.prune('--older-than', '6')
        self.assertEqual((code, self.names(self.gate, 'debug')), (0, [f'rondata-0{k}' for k in range(4)]), out)
        self.assertEqual((self.prune()[0], self.names(self.gate, 'debug')), (0, ['rondata-00', 'rondata-01']))

    def test_a_folder_keeps_its_two_newest_sessions(self):
        d = self.folder(self.gate, 'release', 'sim-0a', 0, sessions=4)
        code, out = self.prune()
        self.assertEqual(code, 0, out)
        self.assertEqual(sorted(p.name for p in d.iterdir()),
                         ['s-sim-0a2-0abc-svh', 's-sim-0a2-0abc.lock', 's-sim-0a3-0abc-svh', 's-sim-0a3-0abc.lock'])

    def old(self):
        for k, h in enumerate(('0a', '0b', '0c')):
            self.folder(self.gate, 'release', f'sim-{h}', 1000 * k)

    def test_a_build_at_work_in_the_tree_keeps_it_whole(self):
        self.old()
        with holding(self.gate / 'target/release'):
            code, out = self.prune()
        self.assertEqual((code, len(self.names(self.gate, 'release'))), (0, 3), out)
        self.assertRegex(out, r'(?m)^kept +gate .*at work')
        # A `cargo test` whose build is over holds no lock and is still alive in the tree.
        named = Path(self.f.tmp.name) / 'cargo'
        # The kernel's name for a process is its file's: a link is the target's, and macOS kills a copied `sleep`.
        subprocess.run(['cc', '-x', 'c', '-', '-o', str(named)], check=True, text=True,
                       input='#include <unistd.h>\nint main(void) { sleep(60); return 0; }\n')
        cargo = subprocess.Popen([str(named)], cwd=self.gate)
        self.addCleanup(cargo.wait)
        self.addCleanup(cargo.kill)
        time.sleep(0.3)
        code, out = self.prune()
        self.assertEqual((code, len(self.names(self.gate, 'release'))), (0, 3), out)
        self.assertIn('a cargo or rustc is at work in it', out)

    def test_an_unreadable_process_list_is_a_build_at_work(self):
        self.old()
        with mock.patch.object(disk, 'LSOF', '/nowhere/lsof'):
            code, out = self.prune()
        self.assertEqual((code, len(self.names(self.gate, 'release'))), (0, 3), out)

    def test_a_dry_run_and_a_symlink_remove_nothing(self):
        self.old()
        code, out = self.prune('--dry-run')
        self.assertEqual((code, len(self.names(self.gate, 'release'))), (0, 3), out)
        self.assertRegex(out, r'(?m)^would prune +gate ')
        held, elsewhere = self.gate / 'target/release/incremental', Path(self.f.tmp.name) / 'elsewhere'
        held.rename(elsewhere)
        held.symlink_to(elsewhere)
        self.assertEqual(self.prune()[0], 0)
        self.assertEqual(len(list(elsewhere.iterdir())), 3)


class Builders(unittest.TestCase):
    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.tmp.cleanup)

    def test_merged_clean_builders_are_reaped_tree_and_branch(self):
        code, out = self.f.run()
        self.assertEqual(code, 0, out)
        self.assertEqual(self.f.standing(), {
            'agent-merged': False,   # (a) reaped
            'agent-fresh': True,     # (b) on the first-parent line
            'agent-flight': True,    # (c) no ancestor
            'agent-based': False,    # (d) reaped, its base merged into it first
            'agent-older': True,     # (e) on the line, an earlier tip
            'att-1': True,           # not a builder, though merged
            'gate': True,            # not a builder, though on the tip
        })
        self.assertFalse(self.f.trees['agent-merged'].exists())
        self.assertFalse(self.f.trees['agent-based'].exists())
        self.assertEqual(self.f.registered(),
                         {'repo', 'agent-fresh', 'agent-flight', 'agent-older', 'att-1', 'gate'})
        self.assertEqual(self.f.branches(),
                         {'main', 'worktree-agent-fresh', 'worktree-agent-flight', 'worktree-agent-older',
                          'worktree-att-1'})
        rows = verdicts(out)
        self.assertEqual(sorted(rows), ['agent-based', 'agent-flight', 'agent-fresh', 'agent-merged', 'agent-older'])
        self.assertRegex(rows['agent-merged'], r'^reaped ')
        self.assertIn('freed', rows['agent-merged'])
        self.assertIn('first-parent', rows['agent-fresh'])
        self.assertIn('first-parent', rows['agent-older'])
        self.assertIn('not merged', rows['agent-flight'])
        self.assertRegex(out, r'(?m)^Disk: \d+ GB free$')
        self.assertNotIn('step failed', out)

    def test_a_dirty_merged_tree_keeps_its_tree_and_loses_its_target(self):
        (self.f.trees['agent-merged'] / 'scratch.txt').write_text('uncommitted\n')
        code, out = self.f.run()
        self.assertEqual(code, 0, out)
        self.assertTrue((self.f.trees['agent-merged'] / 'scratch.txt').is_file())
        self.assertFalse(self.f.targets['agent-merged'].exists())
        self.assertIn('worktree-agent-merged', self.f.branches())
        self.assertIn('agent-merged', self.f.registered())
        self.assertRegex(verdicts(out)['agent-merged'], r'^kept dirty .*target/ .*freed.*scratch\.txt')

    def test_a_branch_git_will_not_delete_is_a_failed_line_and_the_rest_go_on(self):
        # `git branch -d` refuses a branch not merged into its upstream:
        # here an upstream left at the base. The tree goes; the branch stays.
        git(self.f.root, 'branch', 'stale', self.f.base)
        git(self.f.root, 'branch', '--set-upstream-to=stale', 'worktree-agent-based')
        code, out = self.f.run()
        self.assertEqual(code, 1, out)
        self.assertIn('worktree-agent-based', self.f.branches())
        self.assertNotIn('worktree-agent-merged', self.f.branches())
        self.assertFalse(self.f.trees['agent-merged'].exists())
        self.assertRegex(verdicts(out)['agent-based'], r'^FAILED .*branch -d')
        self.assertIn('Disk: step failed:', out)
        self.assertRegex(out, r'(?m)^Disk: \d+ GB free$')

    def test_the_freed_bytes_are_the_allocated_blocks(self):
        target = self.f.targets['agent-merged']
        blocks = sum(p.lstat().st_blocks * 512 for p in target.rglob('*'))
        self.assertEqual(disk.allocated(target), blocks + target.lstat().st_blocks * 512)
        self.assertGreater(disk.allocated(target), 0)

    def test_a_dry_run_removes_nothing_and_says_what_it_would(self):
        (self.f.trees['agent-based'] / 'scratch.txt').write_text('uncommitted\n')
        before = (self.f.registered(), self.f.branches())
        code, out = self.f.run('--dry-run')
        self.assertEqual(code, 0, out)
        self.assertTrue(all(self.f.standing().values()))
        self.assertEqual((self.f.registered(), self.f.branches()), before)
        rows = verdicts(out)
        self.assertRegex(rows['agent-merged'], r'^would reap ')
        self.assertRegex(rows['agent-based'], r'^would clean .*dirty')
        self.assertNotRegex(out, r'(?m)^(reaped|kept dirty)')

    def test_a_target_that_is_a_symlink_is_refused(self):
        outside = Path(self.f.tmp.name) / 'outside'
        (outside / 'keep').mkdir(parents=True)
        (outside / 'keep' / 'file').write_text('not the tree\'s\n')
        target = self.f.targets['agent-merged']
        disk_rm(target)
        target.symlink_to(outside, target_is_directory=True)
        code, out = self.f.run()
        self.assertEqual(code, 0, out)
        self.assertTrue((outside / 'keep' / 'file').is_file())
        self.assertTrue(target.is_symlink())
        self.assertIn('worktree-agent-merged', self.f.branches())
        self.assertRegex(verdicts(out)['agent-merged'], r'^kept .*symlink')

    def test_a_symlink_inside_target_is_removed_not_followed(self):
        outside = Path(self.f.tmp.name) / 'outside'
        outside.mkdir()
        (outside / 'file').write_text('not the tree\'s\n')
        for name in ('agent-merged', 'agent-based'):
            (self.f.targets[name] / 'link').symlink_to(outside, target_is_directory=True)
        (self.f.trees['agent-based'] / 'scratch.txt').write_text('dirty: only its target/ goes\n')
        code, out = self.f.run()
        self.assertEqual(code, 0, out)
        self.assertFalse(self.f.trees['agent-merged'].exists())
        self.assertFalse(self.f.targets['agent-based'].exists())
        self.assertTrue((outside / 'file').is_file())

    def test_a_tree_without_a_target_is_still_reaped(self):
        disk_rm(self.f.targets['agent-merged'])
        code, out = self.f.run()
        self.assertEqual(code, 0, out)
        self.assertFalse(self.f.trees['agent-merged'].exists())
        self.assertRegex(verdicts(out)['agent-merged'], r'^reaped ')


def disk_rm(path):
    """The fixture's own `target/`, removed by the test that made it."""
    for p in sorted(path.rglob('*'), reverse=True):
        p.rmdir() if p.is_dir() and not p.is_symlink() else p.unlink()
    path.rmdir()


class Free(unittest.TestCase):
    def test_under_thirty_gb_is_low_and_names_the_remedy(self):
        self.assertEqual(disk.free_lines(100 * 10**9), ['Disk: 100 GB free'])
        low = disk.free_lines(12 * 10**9)
        self.assertEqual(low[0], 'Disk: 12 GB free')
        self.assertTrue(low[1].startswith('Disk: LOW'))
        self.assertIn('archive_census.py', low[1])


FAKE_CARGO = """#!/bin/sh
{ pwd; for a in "$@"; do echo "$a"; done; } > "$FAKE_CARGO_LOG"
n=0; [ -n "$FAKE_CARGO_FAILED" ] && n=1 && echo "gc-oracle fake: failed: $FAKE_CARGO_FAILED" >&2
echo "gc-oracle fake: 2 cache(s), 1 stale generation(s) removed, 3 in use kept, $n failed; kept g1 and g2"
[ -n "$FAKE_CARGO_FAILED" ] && echo "gc-oracle: 1 failure(s); every other generation was swept" >&2
exit ${FAKE_CARGO_EXIT:-0}
"""


class Oracle(unittest.TestCase):
    """The oracle step's command line, against a fake `cargo`: the debug
    profile, the binary the gate's survey step already built."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        bin_ = self.tmp / 'bin'
        bin_.mkdir()
        (bin_ / 'cargo').write_text(FAKE_CARGO)
        (bin_ / 'cargo').chmod(0o755)
        self.home = self.tmp / 'home'
        (self.home / 'ron-data' / 'Logs').mkdir(parents=True)
        self.golden = self.tmp / 'golden'
        self.golden.mkdir()
        self.log = self.tmp / 'cargo.log'
        self.env = dict(os.environ, PATH=f'{bin_}:{os.environ["PATH"]}', HOME=str(self.home),
                        RON_GOLDEN_DIR=str(self.golden), RON_GAMELOG_DIR=str(self.home / 'ron-data' / 'Logs'),
                        FAKE_CARGO_LOG=str(self.log),
                        ATTRITION_DISK_FREE_BYTES=str(100 * 10**9))  # not the host's disk (item 4968)

    def run_disk(self, *args, **env):
        return subprocess.run([sys.executable, str(ROOT / 'tools' / 'disk.py'), '--gc', '/the/install', *args],
                              env=dict(self.env, **env), capture_output=True, text=True, cwd=self.tmp)

    def recorded(self):
        cwd, *argv = self.log.read_text().splitlines()
        return cwd, argv

    def test_the_default_roots_are_the_golden_archive_and_the_data_root(self):
        p = self.run_disk()
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        cwd, argv = self.recorded()
        self.assertEqual(Path(cwd).resolve(), ROOT.resolve())
        self.assertEqual(argv, ['run', '-q', '-p', 'rondata', '--', '/the/install',
                                '--gc-oracle', str(self.golden), '--gc-oracle', str(self.home / 'ron-data')])
        self.assertIn('gc-oracle fake: 2 cache(s)', p.stdout)
        self.assertRegex(p.stdout, r'(?m)^Disk: \d+ GB free$')

    def test_a_logs_directory_outside_the_data_root_is_its_own_root(self):
        logs = self.tmp / 'elsewhere-logs'
        logs.mkdir()
        p = self.run_disk(RON_GAMELOG_DIR=str(logs))
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        _, argv = self.recorded()
        self.assertEqual(argv[argv.index('--') + 2:], ['--gc-oracle', str(self.golden),
                                                        '--gc-oracle', str(self.home / 'ron-data'),
                                                        '--gc-oracle', str(logs)])

    def test_dir_replaces_the_defaults_and_a_missing_one_is_skipped(self):
        one = self.tmp / 'one'
        one.mkdir()
        p = self.run_disk('--dir', str(one), '--dir', str(self.tmp / 'missing'))
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        _, argv = self.recorded()
        self.assertEqual(argv[argv.index('--'):], ['--', '/the/install', '--gc-oracle', str(one)])
        self.assertIn('missing: not a directory; skipped', p.stdout)

    def test_a_failed_removal_is_named_and_fails_the_step_with_the_sweep_reported(self):
        p = self.run_disk(FAKE_CARGO_EXIT='1', FAKE_CARGO_FAILED='/g/.ron-oracle-v1/ab: Directory not empty')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('gc-oracle fake: failed: /g/.ron-oracle-v1/ab: Directory not empty', p.stdout)
        self.assertIn('gc-oracle fake: 2 cache(s), 1 stale generation(s) removed, 3 in use kept, 1 failed;',
                      p.stdout)
        self.assertIn('Disk: step failed: cargo exited 1: gc-oracle: 1 failure(s); every other generation '
                      'was swept', p.stdout)

    def test_a_failing_cargo_is_a_failed_step(self):
        p = self.run_disk(FAKE_CARGO_EXIT='3')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('Disk: step failed:', p.stdout)
        self.assertRegex(p.stdout, r'(?m)^Disk: \d+ GB free$')


class GateLog(unittest.TestCase):
    """`tools/gate_run.sh` appends the disk steps' lines to a green gate's
    log, above its last line; `tools/gates.py`'s table of that log is the
    table without them."""

    GATE = """Gate tree: /x/.claude/worktrees/gate at abc
Gate pid: 1 — kill this gate by its pid
Booking gate scoped to abc: 12 timed tests left to the next whole gate
Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)
Admission wait: 4.0 s over 975 leases, longest 0.0 s
Host load: 5.5 at start, 8.2 at end, on 16 cores
Test summary: sim ok 3 passed
"""
    DISK = """reaped        agent-a1  0123456789  tree and branch worktree-agent-a1 removed, 4.20 GiB freed
kept dirty    agent-a3  0123456789  target/ 1.00 GiB freed; status: ?? scratch.txt
kept          agent-a2  0123456789  on abc's first-parent line (fresh, or cut from a booked tip)
FAILED        agent-a4  0123456789  git branch -d worktree-agent-a4: error: not fully merged
Builders: 1 reaped, 1 dirty cleaned, 5.20 GiB freed
Disk: step failed: 1 FAILED
Disk: 41 GB free
gc-oracle /h/ron-golden: 133 cache(s), 94 stale generation(s) removed; kept g1 and g2
Disk: step failed: cargo exited 1
Disk: 12 GB free
Disk: LOW — under 30 GB
"""

    def test_the_disk_lines_leave_the_table_unchanged(self):
        import gates
        with tempfile.TemporaryDirectory() as d:
            plain, with_disk = Path(d) / 'gate-plain.log', Path(d) / 'gate-disk.log'
            plain.write_text(self.GATE + 'gate exit 0\n')
            with_disk.write_text(self.GATE + self.DISK + 'gate exit 0\n')
            for f in (plain, with_disk):
                os.utime(f, (1_000_000, 1_000_000))
            a, b = gates.row(plain), gates.row(with_disk)
            for r in (a, b):
                r.pop('name'), r.pop('path')
            self.assertEqual(a, b)
            self.assertEqual(b['verdict'], 'green')
            self.assertEqual(b['scope'], 'scoped, 12 left')
            self.assertTrue(with_disk.read_text().endswith('gate exit 0\n'))


STUB_GATE = """import os, sys
print('Gate pid: 1 — kill this gate by its pid')
print('Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)')
sys.exit(int(os.environ.get('STUB_GATE_EXIT', '0')))
"""


class GateRun(unittest.TestCase):
    """`tools/gate_run.sh` itself, on a fixture repository with its own `gate`
    tree, a stub `release_gate.py` and a fake `cargo`: before the gate the
    lanes step alone (a merged lane's `target/`, DECISIONS 164 §6); after a
    green one the builders step and the oracle step; after a red one neither,
    so a just-merged builder keeps its tree to be sent the failing test; no
    step moves the exit code or the log's last line."""

    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.tmp.cleanup)
        d, tmp = self.f.root, Path(self.f.tmp.name)
        (d / 'tools').mkdir()
        for name in ('gate_run.sh', 'disk.py', 'archive_census.py', 'census.py'):
            (d / 'tools' / name).write_bytes((ROOT / 'tools' / name).read_bytes())
        (d / 'tools' / 'release_gate.py').write_text(STUB_GATE)
        # The row check asks ccc's roster; the fixture answers for it.
        (d / 'tools' / 'handover.py').write_text(
            "import os, sys\n"
            "two = os.environ.get('FAKE_TWO_ROWS')\n"
            "print('Rows: 2 driver rows hold this tree' if two else 'Rows: one driver row at most: none listed')\n"
            "sys.exit(1 if two else 0)\n")
        git(d, 'add', 'tools')
        git(d, 'commit', '-q', '-m', 'the tools')
        self.sha = git(d, 'rev-parse', 'HEAD')
        bin_ = tmp / 'bin'
        bin_.mkdir()
        (bin_ / 'cargo').write_text(FAKE_CARGO)
        (bin_ / 'cargo').chmod(0o755)
        home = tmp / 'home'
        (home / 'ron-data').mkdir(parents=True)
        self.cargo_log = tmp / 'cargo.log'
        self.env = dict(os.environ, PATH=f'{bin_}:{os.environ["PATH"]}', HOME=str(home),
                        RON_GOLDEN_DIR=str(home / 'ron-data'), RON_GAMELOG_DIR=str(home / 'ron-data'),
                        RON_INSTALL='/the/install', FAKE_CARGO_LOG=str(self.cargo_log),
                        ATTRITION_DISK_FREE_BYTES=str(100 * 10**9))  # not the host's disk (item 4968)
        self.log = tmp / 'gate-x.log'

    def gate(self, **env):
        # gate_run.sh puts $HOME/.cargo/bin first on PATH; HOME is the
        # fixture's, which has none, so the fake is the cargo it finds.
        p = subprocess.run(['zsh', str(self.f.root / 'tools' / 'gate_run.sh'), self.sha, str(self.log)],
                           env=dict(self.env, **env), capture_output=True, text=True, cwd=self.f.root)
        return p.returncode, self.log.read_text()

    def test_a_green_gate_runs_both_steps_after_it_and_ends_on_its_exit(self):
        code, log = self.gate()
        self.assertEqual(code, 0, log)
        lines = log.splitlines()
        self.assertEqual(lines[-1], 'gate exit 0')
        self.assertTrue(lines[0].startswith('Gate tree: '))
        self.assertRegex(lines[1], r'^Gate start: \d+ \d{4}-\d\d-\d\d \d\d:\d\d:\d\d [+-]\d{4}$')
        # The lanes step, between the start line and the gate's own first.
        self.assertRegex(lines[2], r'^cleaned +att-1 ')
        self.assertEqual(lines[3:5], ['Lanes: 1 cleaned, 0.00 GiB', lines[4]])
        self.assertRegex(lines[4], r'^Disk: \d+ GB free$')
        self.assertEqual(lines[5], 'Gate pid: 1 — kill this gate by its pid')
        self.assertFalse(self.f.targets['att-1'].exists())
        self.assertTrue((self.f.trees['att-1'] / 'lane.txt').is_file())
        self.assertRegex(log, r'(?m)^reaped +agent-merged ')
        self.assertGreater(log.index('reaped '), log.index('Gate steps: '))
        self.assertIn('gc-oracle fake: 2 cache(s)', log)
        self.assertGreater(log.index('gc-oracle fake'), log.index('reaped '))
        self.assertRegex(log, r'(?m)^Incremental: 0 folders and 0 sessions pruned, ')
        self.assertFalse(self.f.trees['agent-merged'].exists())
        self.assertNotIn('worktree-agent-merged', self.f.branches())
        self.assertTrue(self.f.targets['agent-fresh'].exists())

    def test_two_driver_rows_refuse_the_gate_before_it_starts(self):
        code, log = self.gate(FAKE_TWO_ROWS='1')
        self.assertEqual(code, 95, log)
        lines = log.splitlines()
        self.assertEqual(lines[0], 'Rows: 2 driver rows hold this tree')
        self.assertEqual(lines[-1], 'gate exit 95 (two driver rows)')
        self.assertNotIn('Gate pid', log)
        self.assertTrue(self.f.trees['agent-merged'].exists())

    def test_the_rows_line_is_in_a_gate_s_log(self):
        code, log = self.gate()
        self.assertEqual(code, 0, log)
        self.assertIn('Rows: one driver row at most', log)
        self.assertEqual(log.splitlines()[-1], 'gate exit 0')

    def test_a_red_gate_runs_neither_step(self):
        code, log = self.gate(STUB_GATE_EXIT='3')
        self.assertEqual(code, 3, log)
        self.assertEqual(log.splitlines()[-1], 'gate exit 3')
        self.assertNotIn('gc-oracle', log)
        self.assertNotIn('Builders:', log)
        # The lanes step ran before the gate and is the log's only disk line.
        self.assertEqual(log.count('Disk:'), 1)
        self.assertLess(log.index('Lanes: 1 cleaned'), log.index('Gate pid'))
        self.assertFalse(self.f.targets['att-1'].exists())
        self.assertTrue(self.f.trees['att-1'].is_dir())
        self.assertFalse(self.cargo_log.exists())
        self.assertTrue(self.f.targets['agent-merged'].is_dir())
        self.assertIn('worktree-agent-merged', self.f.branches())

    def test_a_low_disk_is_two_lines_in_the_log(self):
        # The low arm through the gate itself, at a pinned 12 GB (item 4968).
        code, log = self.gate(ATTRITION_DISK_FREE_BYTES=str(12 * 10**9))
        self.assertEqual(code, 0, log)
        self.assertEqual(log.splitlines()[-1], 'gate exit 0')
        self.assertRegex(log, r'(?m)^Disk: 12 GB free$')
        self.assertRegex(log, r'(?m)^Disk: LOW')

    def test_a_failed_disk_step_leaves_the_verdict(self):
        code, log = self.gate(FAKE_CARGO_EXIT='1')
        self.assertEqual(code, 0, log)
        self.assertEqual(log.splitlines()[-1], 'gate exit 0')
        self.assertIn('Disk: step failed:', log)
        import gates
        self.assertEqual(gates.row(self.log)['verdict'], 'green')


if __name__ == '__main__':
    unittest.main()
