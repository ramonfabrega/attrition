#!/usr/bin/env python3
"""make_list.py — a computer leader's `make_list`, its writers and its entries.

Item 5301 (DECISIONS 165 §4, 190 §3): rows 31 of the thirtieth and 21 of the
twenty-ninth part on one field, `LeaderData::make_list` (`+0x6ec8`, a
`MakeList` whose `Array<MakeObject>` data pointer is `+0x6ed8`; a
`MakeObject` is ten ints, `0x28` bytes: t, val, escrow, city, up, o, num,
cat, wx, wy). Two verbs:

    python3 tools/make_list.py writers [--export DIR]

every writer of the list on both sides, each with the entry it writes: ours'
`make_me` calls, `clear`s and field stores under `crates/sim/src` (tests
left out), and the original's `MakeList::make_me` / `MakeList::clear` calls
and stores through `+0x6ed8` in the decompile export (`ghidra-workbench`;
`~/ghidra-projects/decomp` by default). A store is a line whose left of a
lone `=` (or `op=`) names the field; every other reference is a read and is
counted, not printed.

    python3 tools/make_list.py entries RECORDING TAKE LO HI WHO [--install DIR]

leader WHO's eleven slots on both sides on every state LO..=HI, decoded from
`print_ranges --rec leaders:WHO` (built once:
`zsh tools/check.sh build --release -p rondata --example print_ranges`). A
slot that differs is marked `*`; `city` is the owner's city slot as the
dump prints it. Exit 0 when every slot agrees, 1 when one differs, 2 on an
error.
"""

from __future__ import annotations

import argparse
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIELDS = ("t", "val", "escrow", "city", "up", "o", "num", "cat", "wx", "wy")
SLOTS = 11

# ---------------------------------------------------------------------------
# writers
# ---------------------------------------------------------------------------

OURS_CALL = re.compile(r"\bmake_me\s*\(|make_list\s*\.\s*clear\s*\(")
OURS_STORE = re.compile(r"make_list\s*\.\s*list\s*\[[^\]]*\]\s*(\.\s*\w+)?\s*([-+*/%|&^]?=)(?!=)")
THEIRS_CALL = re.compile(r"MakeList::(make_me|clear)\s*\(")
THEIRS_FIELD = re.compile(r"field_0x6e(c8|d8)|0x6e(c8|d8)\b")


def joined_call(lines: list[str], i: int) -> str:
    """The call that starts on line `i`, joined up to its closing `;`."""
    out = []
    for j in range(i, min(i + 8, len(lines))):
        out.append(lines[j].strip())
        if lines[j].rstrip().endswith(";"):
            break
    return " ".join(out)


def is_store(line: str, field: re.Pattern[str]) -> bool:
    """Whether `field` sits left of an assignment on `line`."""
    m = re.search(r"(?<![=!<>])([-+*/%|&^]?=)(?!=)", line)
    return bool(m) and bool(field.search(line[: m.start()]))


def our_writers(root: Path) -> list[str]:
    rows = []
    for p in sorted((root / "crates/sim/src").rglob("*.rs")):
        if p.name == "tests.rs" or p.name.endswith("_tests.rs"):
            continue
        lines = p.read_text().splitlines()
        in_tests = False
        for i, line in enumerate(lines):
            s = line.strip()
            # A test module ends the scan; a `#[cfg(test)]` on one item
            # does not.
            if s.startswith("#[cfg(test)]") and i + 1 < len(lines):
                in_tests = in_tests or lines[i + 1].strip().startswith("mod ")
            if in_tests or s.startswith("//"):
                continue
            rel = p.relative_to(root)
            if "fn make_me" in s:
                continue
            # A chained `.make_list\n.make_me(` call: the receiver sits on
            # the line above.
            if OURS_CALL.search(s) or (
                s.startswith(".make_me(") and i and "make_list" in lines[i - 1]
            ):
                rows.append(f"ours  {rel}:{i + 1}  {joined_call(lines, i)}")
            elif OURS_STORE.search(s):
                rows.append(f"ours  {rel}:{i + 1}  {joined_call(lines, i)}")
    return rows


def their_writers(export: Path) -> tuple[list[str], dict[str, int]]:
    rows, reads = [], {}
    for p in sorted((export / "funcs").rglob("*.c")):
        if p.parent.name == "MakeList" or p.parent.name == "_global":
            continue
        lines = p.read_text(errors="replace").splitlines()
        name = f"{p.parent.name}::{p.stem}"
        for i, line in enumerate(lines):
            if THEIRS_CALL.search(line):
                rows.append(f"orig  {name}:{i + 1}  {joined_call(lines, i)}")
            elif THEIRS_FIELD.search(line):
                if is_store(line, THEIRS_FIELD):
                    rows.append(f"orig  {name}:{i + 1}  {joined_call(lines, i)}")
                else:
                    reads[name] = reads.get(name, 0) + 1
    return rows, reads


def writers(args: argparse.Namespace) -> int:
    for row in our_writers(ROOT):
        print(row)
    export = Path(args.export).expanduser()
    if not (export / "funcs").is_dir():
        print(f"orig  (no export at {export}; the original's side is not listed)")
        return 2
    rows, reads = their_writers(export)
    for row in rows:
        print(row)
    print(
        "orig  reads through +0x6ec8/+0x6ed8, not stores: "
        + ", ".join(f"{k} {v}" for k, v in sorted(reads.items()))
    )
    return 0


# ---------------------------------------------------------------------------
# entries
# ---------------------------------------------------------------------------

LINE = re.compile(r"^(\d+) leaders record (\d+), make_list\[k\], (ours|original): \[(.*)\]$")


def decode(lines: list[str]) -> dict[tuple[int, str], list[tuple[int, ...]]]:
    """`print_ranges --rec leaders:W` lines → (state, side) → slots."""
    out: dict[tuple[int, str], list[tuple[int, ...]]] = {}
    for line in lines:
        m = LINE.match(line.strip())
        if not m:
            continue
        b = bytes(int(x) for x in m.group(4).split(","))
        if len(b) != 0x28:
            continue
        out.setdefault((int(m.group(1)), m.group(3)), []).append(struct.unpack("<10i", b))
    return out


def render(slots: dict[tuple[int, str], list[tuple[int, ...]]]) -> tuple[list[str], bool]:
    rows, differ = [], False
    for state in sorted({s for s, _ in slots}):
        ours = slots.get((state, "ours"), [])
        orig = slots.get((state, "original"), [])
        rows.append(f"{state}")
        for k in range(max(len(ours), len(orig))):
            a = ours[k] if k < len(ours) else None
            b = orig[k] if k < len(orig) else None
            mark = " " if a == b else "*"
            differ |= a != b
            for side, e in (("ours", a), ("orig", b)):
                if e is None:
                    text = "(absent)"
                else:
                    text = " ".join(f"{f}={v}" for f, v in zip(FIELDS, e))
                rows.append(f" {mark}{k:2} {side:4} {text}")
                if a == b:
                    break
    return rows, differ


def entries(args: argparse.Namespace) -> int:
    cmd = [
        "zsh",
        str(ROOT / "tools/check.sh"),
        "probe",
        "print_ranges",
        str(Path(args.install).expanduser()),
        args.recording,
        args.take,
        str(args.lo),
        str(args.hi),
        "--rec",
        f"leaders:{args.who}",
    ]
    run = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if run.returncode == 2 or "older than" in run.stderr or "no target" in run.stderr:
        sys.stderr.write(run.stdout + run.stderr)
        return 2
    rows, differ = render(decode(run.stdout.splitlines()))
    if not rows:
        sys.stderr.write("no make_list lines in print_ranges' print\n" + run.stderr)
        return 2
    for row in rows:
        print(row)
    return 1 if differ else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="verb", required=True)
    w = sub.add_parser("writers")
    w.add_argument("--export", default=os.path.expanduser("~/ghidra-projects/decomp"))
    e = sub.add_parser("entries")
    e.add_argument("recording")
    e.add_argument("take")
    e.add_argument("lo", type=int)
    e.add_argument("hi", type=int)
    e.add_argument("who", type=int)
    e.add_argument("--install", default=str(ROOT.parents[2] / "game") if ".claude" in str(ROOT) else str(ROOT / "game"))
    args = ap.parse_args(argv)
    return writers(args) if args.verb == "writers" else entries(args)


if __name__ == "__main__":
    sys.exit(main())
