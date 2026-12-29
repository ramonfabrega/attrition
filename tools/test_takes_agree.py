"""`tools/takes_agree.py` (the pass of 2026-12-11; DECISIONS 183 §2): the
original's own takes of one game file, compared on the twelve state lines.

(a) two takes whose sets are equal agree on every shared frame, and only
    the frames both hold are compared;
(b) one changed word parts them on its frame and names its line and both
    values; a line that is not state parts nothing;
(c) a part out of order drops the set it began, as the Rust reader does;
(d) the census pairs takes by the recording their receipts name, skips a
    take with no sums file and says so, and counts a parted pair;
(e) `--of` reads one take against every other take of its recording, from
    the run's directory or a map directory under it, and says a take that
    stands alone.
"""
import io
import json
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import takes_agree  # noqa: E402

HEAD = struct.pack("<8I", 0x544E4F52, 2, 0x400000, 0x1000, 0x6C4000, 0xBC69, 0x44414548, 0x534D5553)


def a_set(frame, words, ordinal=0):
    """Four records as `tracer.c` writes a set: fifteen lines over parts 0
    to 2, the total in part 3."""
    w = list(words) + [7, 8, 9]
    tag = ordinal << 8
    return b"".join((
        struct.pack("<8I", 13, tag | 0, 0x5000, *w[0:4], frame & 0xffffffff),
        struct.pack("<8I", 13, tag | 1, *w[4:9], 0),
        struct.pack("<8I", 13, tag | 2, *w[9:14], 0),
        struct.pack("<8I", 13, tag | 3, w[14], 99, 1, 0, 0, 0),
    ))


def game(frames, change=None):
    """A sums file's bytes: one set a frame, each line `frame * 100 + i`,
    with `change` a `(frame, line index, value)` laid over it."""
    out = bytearray(HEAD)
    for f in frames:
        out += struct.pack("<8I", 2, 0, 0, 0, 0, 0, 0, f & 0xffffffff)
        words = [(f + 2) * 100 + i for i in range(12)]
        if change and change[0] == f:
            words[change[1]] = change[2]
        out += a_set(f, words)
    return bytes(out)


def take(root, run, sha, data, rcx="row.rcx", with_sums=True):
    d = Path(root, run, "map-7")
    d.mkdir(parents=True)
    receipt = json.dumps([{"recording": {"path": f"/r/{rcx}", "sha256": sha}}])
    Path(root, run, "receipt.json").write_text(receipt)
    (d / "receipt.json").write_text(receipt)
    if with_sums:
        (d / "rontrace.log.sums").write_bytes(data)
    return Path(root, run)


class TwoTakes(unittest.TestCase):
    def test_equal_sets_agree_over_the_frames_both_hold(self):
        a = takes_agree.sets_of_bytes(game(range(-1, 50)))
        b = takes_agree.sets_of_bytes(game(range(10, 80)))
        c = takes_agree.compare(a, b)
        self.assertEqual((c["shared"], c["last"], c["differing"], c["first"]), (40, 49, 0, None))

    def test_one_changed_word_parts_on_its_frame_and_names_its_line(self):
        a = takes_agree.sets_of_bytes(game(range(0, 50)))
        b = takes_agree.sets_of_bytes(game(range(0, 50), change=(31, 0, 5)))
        c = takes_agree.compare(a, b)
        self.assertEqual(c["differing"], 1)
        self.assertEqual(c["first"][:2], (31, [("units", 3300, 5)]))
        self.assertIn("PART on frame 31 (units 3300 against 5)", takes_agree.describe("x", "y", c))

    def test_a_line_that_is_not_state_parts_nothing(self):
        plain = bytearray(HEAD) + a_set(4, range(100, 112))
        other = bytearray(HEAD) + a_set(4, range(100, 112)).replace(struct.pack("<I", 7), struct.pack("<I", 70), 1)
        self.assertNotEqual(bytes(plain), bytes(other))
        c = takes_agree.compare(takes_agree.sets_of_bytes(bytes(plain)), takes_agree.sets_of_bytes(bytes(other)))
        self.assertEqual((c["shared"], c["differing"]), (1, 0))

    def test_a_part_out_of_order_drops_the_set_it_began(self):
        whole = a_set(3, range(12))
        broken = whole[:64] + whole[96:]  # part 2 lost
        s = takes_agree.sets_of_bytes(bytes(HEAD) + broken + a_set(4, range(12)))
        self.assertEqual(sorted(s), [4])


class OnDisk(unittest.TestCase):
    def test_the_census_pairs_by_recording_and_counts_a_parting(self):
        with tempfile.TemporaryDirectory() as root:
            take(root, "run1", "aa", game(range(0, 40)))
            take(root, "run2", "aa", game(range(0, 40)))
            take(root, "run3", "aa", game(range(0, 40), change=(12, 7, 1)))
            take(root, "run4", "aa", b"", with_sums=False)
            take(root, "run5", "bb", game(range(0, 40)))
            out = io.StringIO()
            rows = takes_agree.census([root], out=out)
            self.assertEqual([(r[1], r[2], r[3]["differing"]) for r in rows], [("run1", "run2", 0), ("run1", "run3", 1)])
            said = out.getvalue()
            self.assertIn("2 pairs over 1 game files", said)
            self.assertIn("1 agree on every shared frame, 1 part", said)
            self.assertIn("1 takes with no sums file skipped", said)
            self.assertIn("PART on frame 12 (leaders 1407 against 1)", said)

    def test_of_reads_a_take_against_its_recording_s_other_takes(self):
        with tempfile.TemporaryDirectory() as root:
            one = take(root, "run1", "aa", game(range(0, 40)))
            take(root, "run2", "aa", game(range(0, 40)))
            odd = take(root, "run3", "aa", game(range(0, 40), change=(12, 7, 1)))
            alone = take(root, "run5", "bb", game(range(0, 40)))
            out = io.StringIO()
            self.assertEqual(takes_agree.of(one / "map-7", [root], out=out), 1)
            self.assertIn("run1 against run2: 40 frames shared, to 39: agree on every one", out.getvalue())
            self.assertIn("run1 against run3", out.getvalue())
            out = io.StringIO()
            self.assertEqual(takes_agree.of(odd, [root], out=out), 1)
            self.assertEqual(out.getvalue().count("PART on frame 12"), 2)
            out = io.StringIO()
            self.assertEqual(takes_agree.of(alone, [root], out=out), 0)
            self.assertIn("run5: the only take on disk of row.rcx", out.getvalue())

    def test_of_takes_a_bare_run_name_under_a_root_and_refuses_one_that_is_nowhere(self):
        # Item 5271: `--of run2480` from a tree that holds no such directory
        # climbed to `/` and handed `glob` the pattern `/receipt.json`.
        with tempfile.TemporaryDirectory() as root:
            take(root, "run1", "aa", game(range(0, 40)))
            take(root, "run2", "aa", game(range(0, 40)))
            out = io.StringIO()
            self.assertEqual(takes_agree.of("run1", [root], out=out), 0)
            self.assertIn("run1 against run2: 40 frames shared, to 39: agree on every one", out.getvalue())
            err = io.StringIO()
            with redirect_stderr(err):
                self.assertEqual(takes_agree.of("run9", [root], out=io.StringIO()), 2)
            self.assertIn("run9: no receipt", err.getvalue())

    def test_through_a_state_reads_a_window_beside_a_whole_take(self):
        # State N is frame N - 1: state 0 is the start's frame, -1. A window's sums run from the start too.
        with tempfile.TemporaryDirectory() as root:
            take(root, "run1", "aa", game(range(-1, 60)))
            take(root, "run2", "aa", game(range(-1, 40)))
            take(root, "run3", "aa", game(range(-1, 60), change=(12, 7, 1)))
            ask = lambda other, state: takes_agree.through("run1", other, state, [root])
            self.assertEqual(ask("run2", 40), ("agree", 40))
            self.assertEqual(ask("run2", 41), ("short", 40))
            self.assertEqual(ask("run3", 12), ("agree", 12))
            self.assertEqual(ask("run3", 13), ("part", 13))
            self.assertEqual(ask("run3", 50), ("part", 13))
            self.assertEqual(ask("run9", 5), ("missing", None))
            for argv, code, words in ((["run1", "run2", "--through", "40"], 0, "agree through state 40"),
                                      (["run1", "run2", "--through", "50"], 2, "hold no shared state past 40"),
                                      (["run1", "run3", "--through", "50"], 1, "PART on state 13")):
                out = io.StringIO()
                with redirect_stdout(out):
                    self.assertEqual(takes_agree.main([*argv, "--root", root]), code, argv)
                self.assertIn(words, out.getvalue())

    def test_a_take_with_no_sums_is_said_and_not_read(self):
        with tempfile.TemporaryDirectory() as root:
            bare = take(root, "run4", "aa", b"", with_sums=False)
            err = io.StringIO()
            with redirect_stderr(err), redirect_stdout(io.StringIO()):
                self.assertEqual(takes_agree.main([str(bare), str(bare)]), 2)
            self.assertIn("no sums file", err.getvalue())


if __name__ == "__main__":
    unittest.main()
