#!/usr/bin/env python3
"""slice.py — a step R record cut to the sets its tests read (item 5036,
`docs/CHECKSUM.md` §25.3; DECISIONS 173 §5).

    python3 tools/trace/slice.py --audit DIR [--audit DIR …] [--record R …] [--write] [--max-share F]
    python3 tools/trace/slice.py --check R [R …] [--audit DIR …]

Under test, `rondata::trace::ranges::Record` writes the lister's rows to
`<RON_FIXTURE_AUDIT_DIR>/<pid>.sets`: `first` (a set `first_of` found),
`body` (a set whose ranges `ranges` read) and `headers` (`sets()` handed out
every header). This reads those rows from one or more audit directories —
a gate's `fixture-requests/`, or any run with the variable set — and writes,
beside each record they name, `rontrace.ranges.slice`: the record's own
format with **every set's header** and **the ranges of every set a `body`
row names**, and of every set the slice there already keeps. Header word 4
is `SLCE`, word 5 is 1 when the record ended inside a set; a set whose
ranges stayed in the record carries flag 2 and none, and the reader refuses
to read it, so a test that asks a new set fails loud.

**A wide reader's record stays whole**: when the sets to keep are more than
`--max-share` of the record's bytes (half, by default) no slice is written —
the slice would be the record again — and the record is not one to freeze.
A slice is written with the archive's own compression (`afsctool -c -T
LZFSE`, as `tools/archive_compress.py` runs it), since the records stand
about ten to one under it and a raw slice would cost ten times its share; a
slice past two billion bytes is kept in gigabyte pieces first
(`tools/trace/split.py`, `rontrace.ranges.slice.1`, …), since the compressor
takes no file of 2^31 bytes, and both readers open the pieces as one.

Every header is kept because it is cheap (96 bytes a set) and it makes
`first_of` and `sets()` the record's answers on any frame, asked or not.

A row naming a slice counts for its record (the index of a set is the same
in both). Without `--write` it prints the plan and writes nothing. A record
whose new sets are needed and that is not on disk (frozen by
`tools/trace/freeze.py`) is refused by name: thaw it first.

`--check` reads a slice back against its record: every header the same but
for the header-only sets' flag and counts, every kept set byte for byte;
with `--audit`, **every set a `body` row asks is one the slice keeps** — a
short slice fails here by name, as the reader would fail the test. A frozen
record's slice is checked against the rows alone. `--write` runs both checks
on what it wrote before it renames it in.

The bytes are the original's memory: a slice, like its record, stays
outside git, under the archive.
"""
import argparse
import hashlib
import os
import struct
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import split as splitter  # noqa: E402
from ranges import MAGIC, SET, SET_MAGIC, VERSION, Pieces  # noqa: E402

SLICE = 0x45434C53
HEADER_ONLY = 2
SUFFIX = ".slice"
ENTRY_BYTES = 16


def slice_of(record):
    return Path(str(record) + SUFFIX)


def record_of(path):
    """The record a row's path names: a slice counts for its record."""
    p = str(path)
    return Path(p[:-len(SUFFIX)]) if p.endswith(SUFFIX) else Path(p)


def lister_rows(dirs):
    """`{record: {"body": {index}, "first": {index}, "headers": bool, "tests": {name}}}`."""
    out = {}
    for d in dirs:
        for f in sorted(Path(d).glob("*.sets")):
            with f.open() as stream:
                for line in stream:
                    cells = line.rstrip("\n").split("\t")
                    if not line.endswith("\n") or len(cells) != 4 or cells[0] not in ("first", "body", "headers"):
                        raise SystemExit(f"{f}: a malformed lister row: {line!r}")
                    kind, path, index, test = cells
                    record = record_of(bytes.fromhex(path).decode())
                    row = out.setdefault(record, {"body": set(), "first": set(), "headers": False, "tests": set()})
                    row["tests"].add(bytes.fromhex(test).decode())
                    if kind == "headers":
                        row["headers"] = True
                    elif index != "-":
                        row[kind].add(int(index))
    return out


def present(record):
    return Path(record).is_file()


def scan(path):
    """`(head words, [(offset, length, header words)], truncated)` of a record or a slice."""
    f = Pieces(str(path))
    head = f.read(32)
    if len(head) < 32:
        raise SystemExit(f"{path}: no header")
    h = struct.unpack("<8I", head)
    if h[0] != MAGIC or h[1] != VERSION:
        raise SystemExit(f"{path}: not a step R record (magic {h[0]:#x}, version {h[1]})")
    sets, at = [], 32
    while at + SET.size <= f.size:
        f.seek(at)
        w = SET.unpack(f.read(SET.size))
        if w[0] != SET_MAGIC:
            raise SystemExit(f"{path}: no set at offset {at}")
        n = SET.size + w[6] * ENTRY_BYTES + w[7] + ((4 - (w[7] & 3)) & 3)
        if at + n > f.size:
            break
        sets.append((at, n, w))
        at += n
    truncated = at < f.size or (h[4] == SLICE and h[5] != 0)
    return f, h, sets, truncated


def kept_in(slice_path):
    """The set indices a slice keeps whole."""
    f, h, sets, _ = scan(slice_path)
    f.close()
    if h[4] != SLICE:
        raise SystemExit(f"{slice_path}: not a slice")
    return {i for i, (_, _, w) in enumerate(sets) if not w[5] & HEADER_ONLY}


def write_slice(record, bodies, out):
    """Write `record`'s slice keeping `bodies` to `out`; its SHA-256."""
    f, h, sets, truncated = scan(record)
    if h[4] == SLICE:
        raise SystemExit(f"{record}: is itself a slice")
    over = sorted(i for i in bodies if i >= len(sets))
    if over:
        raise SystemExit(f"{record}: {len(sets)} sets, and the rows name {over[:5]}")
    digest = hashlib.sha256()
    with open(out, "wb") as o:
        def put(b):
            o.write(b)
            digest.update(b)
        put(struct.pack("<8I", h[0], h[1], h[2], h[3], SLICE, int(truncated), 0, 0))
        for i, (at, n, w) in enumerate(sets):
            if i in bodies:
                f.seek(at)
                put(f.read(n))
            else:
                w = list(w)
                w[5] |= HEADER_ONLY
                w[6] = w[7] = 0
                put(SET.pack(*w))
    f.close()
    return digest.hexdigest()


def check(record, slice_path):
    """Problems of `slice_path` read against `record`: [] when it is the record's slice."""
    rf, rh, rsets, rtrunc = scan(record)
    sf, sh, ssets, strunc = scan(slice_path)
    problems = []
    if sh[4] != SLICE:
        problems.append("header word 4 is not SLCE")
    if tuple(rh[:4]) != tuple(sh[:4]):
        problems.append(f"header {rh[:4]} against {sh[:4]}")
    if bool(sh[5]) != rtrunc:
        problems.append(f"truncated {bool(sh[5])} against the record's {rtrunc}")
    if len(rsets) != len(ssets):
        problems.append(f"{len(ssets)} sets against the record's {len(rsets)}")
    for i, ((ra, rn, rw), (sa, sn, sw)) in enumerate(zip(rsets, ssets)):
        if sw[5] & HEADER_ONLY:
            want = list(rw)
            want[5] |= HEADER_ONLY
            want[6] = want[7] = 0
            if list(sw) != want or sn != SET.size:
                problems.append(f"set {i}: the header-only header is not the record's")
        else:
            rf.seek(ra)
            sf.seek(sa)
            if rn != sn or rf.read(rn) != sf.read(sn):
                problems.append(f"set {i}: not the record's bytes")
        if len(problems) > 10:
            break
    rf.close()
    sf.close()
    return problems


def short(slice_path, asked):
    """The sets `asked` that `slice_path` keeps as headers only, or does not hold."""
    return sorted(set(asked) - kept_in(slice_path))


def share(record, keep):
    """The part of `record`'s bytes a slice keeping `keep` would hold."""
    f, _, sets, _ = scan(record)
    f.close()
    whole = 32 + sum(n for _, n, _ in sets)
    return (32 + sum(n if i in keep else SET.size for i, (_, n, _) in enumerate(sets))) / whole


AFSCTOOL = ("/opt/homebrew/bin/afsctool", "/usr/local/bin/afsctool")


def compress(path):
    """The archive's in-place compression on one new file; False with no afsctool."""
    tool = next((t for t in AFSCTOOL if os.path.exists(t)), None)
    if tool is None:
        return False
    subprocess.run([tool, "-c", "-T", "LZFSE", str(path)], check=True)
    return True


def store(sl, whole=None):
    """Pieces past two billion bytes, then the archive's compression; False with no afsctool."""
    done = splitter.split(sl, min_age=0, whole=whole,
                          compress=lambda parts: all(compress(p) for p in parts))
    return done["compressed"] if done else compress(sl)


def plan(rows, only):
    out = []
    for record, row in sorted(rows.items()):
        if only and record not in only:
            continue
        sl = slice_of(record)
        had = kept_in(sl) if sl.is_file() else set()
        want = row["body"] | had
        out.append((record, row, sl, had, want))
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--audit", action="append", default=[], help="an audit directory holding *.sets rows")
    ap.add_argument("--record", action="append", default=[], help="slice only this record")
    ap.add_argument("--write", action="store_true", help="write the slices (else print the plan)")
    ap.add_argument("--check", nargs="+", metavar="RECORD", help="read each record's slice back against it")
    ap.add_argument("--max-share", type=float, default=0.5,
                    help="leave a record whole when its slice would keep more of it than this")
    a = ap.parse_args(argv)
    if a.check:
        rows = lister_rows(a.audit) if a.audit else {}
        bad = 0
        for r in a.check:
            sl = slice_of(r)
            problems = check(Path(r), sl) if present(r) else []
            missing = short(sl, rows.get(Path(r), {}).get("body", ()))
            if missing:
                problems.append(f"{len(missing)} sets the tests ask are not kept: {missing[:10]}")
            print(f"{r}: {'the slice is the record' if not problems else '; '.join(problems)}"
                  + ("" if present(r) else " (the record is frozen: checked against the rows alone)"))
            bad += bool(problems)
        return int(bool(bad))
    if not a.audit:
        ap.error("--audit or --check")
    rows = lister_rows(a.audit)
    failed = 0
    for record, row, sl, had, want in plan(rows, {Path(r) for r in a.record}):
        new = want - had
        tests = len(row["tests"])
        line = (f"{record}: {len(row['body'])} sets read by {tests} tests, {len(row['first'])} found by first_of"
                f"{', every header' if row['headers'] else ''}; the slice keeps {len(had)}, would keep {len(want)}")
        if sl.is_file() and not new:
            print(line + ": nothing new")
            continue
        if not present(record):
            print(line + f": {len(new)} new sets and the record is not on disk — thaw it "
                         "(tools/trace/freeze.py --thaw) and slice again")
            failed += 1
            continue
        part = share(record, want)
        if part > a.max_share and not sl.is_file():
            print(line + f": a wide reader, {part:.0%} of the record: stays whole")
            continue
        if not a.write:
            print(line + f": would write, {part:.1%} of the record")
            continue
        tmp = Path(str(sl) + ".tmp")
        sha = write_slice(record, want, tmp)
        problems = check(record, tmp)
        missing = short(tmp, row["body"])
        if missing:
            problems.append(f"{len(missing)} asked sets not kept: {missing[:10]}")
        if problems:
            tmp.unlink()
            print(line + f": the slice does not read back: {'; '.join(problems)}")
            failed += 1
            continue
        for old in reversed(splitter.pieces(sl) if sl.is_file() else []):
            old.unlink()
        os.replace(tmp, sl)
        packed = store(sl)
        parts = splitter.pieces(sl)
        print(line + f": wrote {sl}, {sum(p.stat().st_size for p in parts)} bytes in {len(parts)} pieces, "
              f"{splitter.allocated(parts)} allocated" + ("" if packed else " (no afsctool: raw)")
              + f", sha256 {sha}")
    return int(bool(failed))


if __name__ == "__main__":
    sys.exit(main())
