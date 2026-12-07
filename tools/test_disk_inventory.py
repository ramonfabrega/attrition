"""disk_inventory.py: a file's class, a walk that counts a twin once, and
the budget's rows (DECISIONS 173 §3)."""
import os
import tempfile
import unittest

import disk_inventory as inv

GIB = inv.GIB


class Classes(unittest.TestCase):
    def test_an_archive_file_lands_in_the_class_that_wrote_it(self):
        for rel, want in (
            ("run2003/map-14/rontrace.ranges", "ranges records"),
            ("run2003/map-14/rontrace.ranges.2", "ranges records"),
            ("run2003/map-14/rontrace.log", "trace, other"),
            ("run1992/map-18/frame-snapshot.bin", "packets"),
            ("run1018/map-14/gamelog.txt", "gamelog dumps"),
            ("AppData/Logs/gamelog-run178-greatlakes-copyword.txt", "gamelog dumps"),
            ("AppData/Logs/.ron-oracle-v1/abc/1.oracle", "decoded oracle cache"),
            ("run2000/map-7/riseofnations.exe", "executables"),
            ("recordings/item5019-row091-24000.rcx", "recordings"),
            ("run2000/map-7/session.json", "text, other"),
            ("run2000/map-7/post-08.raw", "other"),
        ):
            self.assertEqual(inv.archive_class(rel), want, rel)

    def test_a_tree_s_build_output_is_split_by_profile_and_incremental(self):
        for rel, want in (
            ("target/release/incremental/rondata-1/s-x/a.o", "target release incremental"),
            ("target/release/deps/rondata-46a.d", "target release"),
            ("target/debug/incremental/sim-1/s-x/a.o", "target debug incremental"),
            ("target/debug/deps/sim-1.rlib", "target debug"),
            ("game/riseofnations.exe", "the install"),
            (".git/objects/ab/cd", ".git"),
            ("crates/sim/src/lib.rs", "source"),
        ):
            self.assertEqual(inv.tree_class(rel), want, rel)


class TheWalk(unittest.TestCase):
    def test_a_file_with_two_names_is_counted_once_and_a_pruned_tree_not_at_all(self):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "a", "nested"))
            os.makedirs(os.path.join(tmp, "b"))
            with open(os.path.join(tmp, "a", "one.bin"), "wb") as f:
                f.write(b"x" * 100_000)
            os.link(os.path.join(tmp, "a", "one.bin"), os.path.join(tmp, "b", "twin.bin"))
            with open(os.path.join(tmp, "a", "nested", "other.bin"), "wb") as f:
                f.write(b"y" * 50_000)
            w = inv.Walk()
            w.prune = {os.path.join(tmp, "a", "nested")}
            w.walk("first", os.path.join(tmp, "a"), inv.one_class)
            w.walk("second", os.path.join(tmp, "b"), inv.one_class)
            self.assertEqual(w.rows[("first", "all")][:2], [1, 100_000])
            self.assertNotIn(("second", "all"), w.rows)
            self.assertEqual(w.twins[0], 1)


class TheBudget(unittest.TestCase):
    def test_a_row_sums_its_groups_and_a_lane_is_capped_on_its_own(self):
        sums = {
            "archive: ron-golden": 110 * GIB, "archive: ron-data": 23 * GIB,
            "tree: the root checkout": 5 * GIB, "tree: replan-pdb": 13 * GIB, "tree: gate": 14 * GIB,
            "tree: att-5029": 11 * GIB, "tree: att-5030": 8 * GIB,
            "caches (~/Library/Caches/attrition)": 18 * GIB,
            "transcripts (~/.claude/projects/*attrition*)": 9 * GIB,
        }
        rows = {label: (held, cap, over) for label, held, cap, over in inv.budget_rows(sums)}
        self.assertEqual(rows["the archives"], (133 * GIB, 140, False))
        self.assertEqual(rows["the standing build trees"], (32 * GIB, 40, False))
        self.assertEqual(rows["a lane's tree, each (att-5029)"], (11 * GIB, 10, True))
        self.assertEqual(rows["a lane's tree, each (att-5030)"], (8 * GIB, 10, False))
        self.assertFalse(any("transcripts" in label for label in rows))

    def test_an_archive_past_its_cap_reads_over(self):
        sums = {"archive: ron-golden": 120 * GIB, "archive: ron-data": 23 * GIB}
        self.assertTrue(dict((r[0], r[3]) for r in inv.budget_rows(sums))["the archives"])


if __name__ == "__main__":
    unittest.main()
