"""`tools/make_list.py` (item 5301): a leader's `make_list`, its writers and
its entries.

(a) `print_ranges --rec leaders:W` lines decode to ten ints a slot, by state
    and side, and a line of another record or another length is skipped;
(b) a slot that differs is marked and printed on both sides, an agreeing
    one once, and the verdict says which;
(c) a store is a field left of a lone `=` or `op=`, never a comparison or a
    right-hand read;
(d) ours' side lists `make_me` calls, `clear`s and field stores, a chained
    `.make_me(` on the line under `.make_list` included, and stops only at
    a test module, not at a `#[cfg(test)]` on one item.
"""
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_list  # noqa: E402

EMPTY = (-1, -1, 0, -1, 0, -1, 1, 0, 0, 0)


def line(state, side, entry, who=1):
    b = struct.pack("<10i", *entry)
    return f"{state} leaders record {who}, make_list[k], {side}: [{', '.join(str(x) for x in b)}]"


class Decode(unittest.TestCase):
    def test_a_decodes_by_state_and_side(self):
        smelter = (425, 38400, 1, 4, 0, -1, 1, 4, 0, 0)
        lines = [
            line(5785, "ours", smelter),
            line(5785, "original", smelter),
            "5785 leaders record 1, make_list, ours: [11, 0, 0, 0]",
            "5785 leaders record 1, make_list[k], ours: [1, 2, 3]",
        ]
        got = make_list.decode(lines)
        self.assertEqual(got[(5785, "ours")], [smelter])
        self.assertEqual(got[(5785, "original")], [smelter])

    def test_b_marks_a_parted_slot_on_both_sides(self):
        smelter = (425, 38400, 1, 4, 0, -1, 1, 4, 0, 0)
        stale = (-1, 23809, 0, 1, 0, -1, 1, 8, 0, 0)
        slots = make_list.decode(
            [
                line(5785, "ours", EMPTY),
                line(5785, "original", EMPTY),
                line(5785, "ours", stale),
                line(5785, "original", smelter),
            ]
        )
        rows, differ = make_list.render(slots)
        self.assertTrue(differ)
        self.assertEqual(rows[0], "5785")
        self.assertTrue(rows[1].startswith("   0 ours t=-1"))
        self.assertTrue(rows[2].startswith(" * 1 ours t=-1 val=23809"))
        self.assertTrue(rows[3].startswith(" * 1 orig t=425 val=38400"))
        _, same = make_list.render(make_list.decode([line(1, "ours", EMPTY), line(1, "original", EMPTY)]))
        self.assertFalse(same)


class Writers(unittest.TestCase):
    def test_c_a_store_is_left_of_an_assignment(self):
        f = make_list.THEIRS_FIELD
        self.assertTrue(make_list.is_store("*(int *)(iVar9 + *(int *)&this->field_0x6ed8) = -1;", f))
        self.assertTrue(make_list.is_store("*(int *)(*(int *)&this->field_0x6ed8 + 4) /= 100;", f))
        self.assertFalse(make_list.is_store("if (iVar9 == *(int *)(iVar10 + *(int *)&this->field_0x6ed8)) {", f))
        self.assertFalse(make_list.is_store("iVar4 = *(int *)(*(int *)&this->field_0x6ed8 + 4);", f))

    def test_d_ours_lists_calls_clears_and_stores(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / "crates/sim/src/ai"
            src.mkdir(parents=True)
            (src / "a.rs").write_text(
                "\n".join(
                    [
                        "#[cfg(test)]",
                        "fn only_in_tests() {}",
                        "fn f(&mut self) {",
                        "    self.ai.ai[w].make_list.clear();",
                        "    self.ai.ai[w]",
                        "        .make_list",
                        "        .make_me(t, val, 1, 4, c, 0, 1, 0, 0);",
                        "    self.ai.ai[w].make_list.list[k].t = -1;",
                        "    if self.ai.ai[w].make_list.list[0].t == -1 {}",
                        "}",
                        "#[cfg(test)]",
                        "mod tests {",
                        "    fn g() { s.make_list.clear(); }",
                        "}",
                    ]
                )
            )
            rows = make_list.our_writers(Path(d))
        self.assertEqual(
            [r.split("  ")[1] for r in rows],
            ["crates/sim/src/ai/a.rs:4", "crates/sim/src/ai/a.rs:7", "crates/sim/src/ai/a.rs:8"],
        )


if __name__ == "__main__":
    unittest.main()
