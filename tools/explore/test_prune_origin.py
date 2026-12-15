"""prune_origin.plan: only a merged branch nobody has checked out goes."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prune_origin  # noqa: E402


class Plan(unittest.TestCase):
    def test_only_a_merged_branch_no_worktree_holds_goes(self):
        branches = {'main': 'm', 'worktree-replan-pdb': 'd', 'worktree-att-1': 'a',
                    'worktree-att-2': 'b', 'worktree-att-3': 'c', 'rescue-234': 'r'}
        merged = {'a', 'b', 'd', 'm'}
        gone, kept = prune_origin.plan(branches, 'tip', live={'worktree-att-2'},
                                       ancestor=lambda sha, tip: sha in merged)
        self.assertEqual(gone, [('worktree-att-1', 'a')])
        why = dict(kept)
        self.assertEqual(why['worktree-att-2'], 'checked out in a worktree')
        self.assertEqual(why['worktree-att-3'], 'not merged into origin/main')
        self.assertEqual(why['rescue-234'], 'not merged into origin/main')
        self.assertEqual(why['main'], 'the trunk or the driver')
        self.assertEqual(why['worktree-replan-pdb'], 'the trunk or the driver')

    def test_the_lanes_form_leaves_every_other_merged_branch(self):
        """DECISIONS 187 §3: the push's own prune takes a lane's branch and
        never Astra's, merged or not."""
        branches = {'worktree-att-1': 'a', 'lane-7': 'b', 'item-9-remeasure': 'c',
                    'codex/scoped-gates': 'e', 'rescue-234': 'f', 'worktree-att-2': 'g'}
        gone, kept = prune_origin.plan(branches, 'tip', live=set(), only=prune_origin.LANES,
                                       ancestor=lambda sha, tip: sha != 'g')
        self.assertEqual([n for n, _ in gone], ['item-9-remeasure', 'lane-7', 'worktree-att-1'])
        why = dict(kept)
        self.assertEqual(why['codex/scoped-gates'], "not a lane's branch")
        self.assertEqual(why['rescue-234'], "not a lane's branch")
        self.assertEqual(why['worktree-att-2'], 'not merged into origin/main')

    def test_the_trunk_is_kept_even_if_an_ancestor_says_go(self):
        gone, _ = prune_origin.plan({'main': 'm', 'worktree-replan-pdb': 'd'}, 'tip', live=set(),
                                    ancestor=lambda sha, tip: True)
        self.assertEqual(gone, [])


if __name__ == '__main__':
    unittest.main()
