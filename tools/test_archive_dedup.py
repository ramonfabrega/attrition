"""archive_dedup.py: a second copy becomes a link, and nothing else moves."""
import os
import tempfile
import time
import unittest

import archive_dedup as dedup

OLD = time.time() - 3 * 86400


def put(path, data, age=OLD):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    os.utime(path, (age, age))


def run(root, *flags):
    return dedup.main(["--root", root, "--min-age-hours", "0"] + list(flags))


class Dedup(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = os.path.join(self.tmp.name, "tree")
        self.manifest = os.path.join(self.tmp.name, "manifest.tsv")
        self.exe = os.urandom(200_000)

    def tearDown(self):
        self.tmp.cleanup()

    def path(self, *parts):
        return os.path.join(self.root, *parts)

    def inode(self, *parts):
        return os.stat(self.path(*parts)).st_ino

    def test_the_dry_run_changes_nothing(self):
        put(self.path("run1", "game.exe"), self.exe)
        put(self.path("run2", "game.exe"), self.exe)
        self.assertEqual(run(self.root), 0)
        self.assertNotEqual(self.inode("run1", "game.exe"), self.inode("run2", "game.exe"))

    def test_a_second_copy_becomes_a_link_and_reads_as_it_did(self):
        put(self.path("run1", "game.exe"), self.exe)
        put(self.path("run2", "game.exe"), self.exe)
        put(self.path("run3", "game.exe"), self.exe)
        self.assertEqual(run(self.root, "--link", "--manifest", self.manifest), 0)
        self.assertEqual(self.inode("run1", "game.exe"), self.inode("run2", "game.exe"))
        self.assertEqual(self.inode("run1", "game.exe"), self.inode("run3", "game.exe"))
        for run_dir in ("run1", "run2", "run3"):
            with open(self.path(run_dir, "game.exe"), "rb") as f:
                self.assertEqual(f.read(), self.exe)
        with open(self.manifest) as f:
            self.assertEqual(len(f.read().splitlines()), 2)
        self.assertFalse([n for _, _, names in os.walk(self.root) for n in names if n.endswith(dedup.SUFFIX)])

    def test_the_copy_the_tests_ask_for_keeps_its_inode(self):
        put(self.path("golden", "run9", "gamelog.txt"), self.exe)
        put(self.path("data", "Logs", "gamelog-run9.txt"), self.exe)
        asked = self.inode("data", "Logs", "gamelog-run9.txt")
        self.assertEqual(run(self.root, "--link", "--manifest", self.manifest), 0)
        self.assertEqual(self.inode("data", "Logs", "gamelog-run9.txt"), asked)
        self.assertEqual(self.inode("golden", "run9", "gamelog.txt"), asked)

    def test_every_name_of_a_duplicate_follows(self):
        put(self.path("run1", "trace.log"), self.exe)
        put(self.path("run2", "trace.log"), self.exe)
        os.link(self.path("run2", "trace.log"), self.path("run2", "filed.log"))
        put(self.path("Logs", "trace-run1.log"), self.exe)
        self.assertEqual(run(self.root, "--link", "--manifest", self.manifest), 0)
        inodes = {self.inode("run1", "trace.log"), self.inode("run2", "trace.log"),
                  self.inode("run2", "filed.log"), self.inode("Logs", "trace-run1.log")}
        self.assertEqual(len(inodes), 1)

    def test_files_alike_at_the_sample_and_different_between_are_left(self):
        # The digest reads the first, middle and last megabyte. Two files
        # of five megabytes that differ at 1.5 MB are candidates, and the
        # byte compare leaves them.
        a = bytearray(os.urandom(1 << 16) * 80)
        b = bytearray(a)
        b[(1 << 20) + (1 << 19)] ^= 1
        put(self.path("run1", "big.bin"), bytes(a))
        put(self.path("run2", "big.bin"), bytes(b))
        self.assertEqual(run(self.root, "--link", "--manifest", self.manifest), 0)
        self.assertNotEqual(self.inode("run1", "big.bin"), self.inode("run2", "big.bin"))
        with open(self.path("run2", "big.bin"), "rb") as f:
            self.assertEqual(f.read(), bytes(b))

    def test_a_fresh_file_a_small_one_and_the_decoded_cache_are_never_candidates(self):
        put(self.path("run1", "game.exe"), self.exe)
        put(self.path("run2", "game.exe"), self.exe, age=time.time())
        put(self.path("run1", "small.txt"), b"x" * 100)
        put(self.path("run2", "small.txt"), b"x" * 100)
        put(self.path("run1", ".ron-oracle-v1", "a.oracle"), self.exe)
        put(self.path("run2", ".ron-oracle-v1", "a.oracle"), self.exe)
        put(self.path("run1", "debug", "deps", "a.o"), self.exe)
        put(self.path("run2", "debug", "deps", "a.o"), self.exe)
        code = dedup.main(["--root", self.root, "--link", "--manifest", self.manifest])
        self.assertEqual(code, 0)
        for name in (("game.exe",), ("small.txt",), (".ron-oracle-v1", "a.oracle"), ("debug", "deps", "a.o")):
            self.assertNotEqual(self.inode("run1", *name), self.inode("run2", *name), name)

    def test_the_links_want_a_manifest_outside_the_tree(self):
        with self.assertRaises(SystemExit):
            run(self.root, "--link")
        with self.assertRaises(SystemExit):
            run(self.root, "--link", "--manifest", self.path("manifest.tsv"))


if __name__ == "__main__":
    unittest.main()
