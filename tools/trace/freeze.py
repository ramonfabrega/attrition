#!/usr/bin/env python3
"""freeze.py — a step R record goes cold under `zstd --long`, and comes back
(item 5036, `docs/CHECKSUM.md` §25.3; DECISIONS 173 §5).

    python3 tools/trace/freeze.py <record> [<record> …] [--level N] [--unsliced]
    python3 tools/trace/freeze.py --thaw <record> [<record> …]
    python3 tools/trace/freeze.py --status <dir> [<dir> …]

`<record>` is a take's `rontrace.ranges`, in one file or in pieces (`.1`,
`.2`, …; `tools/trace/split.py`). Freezing streams the pieces in order, the
record, through `zstd -T0 --long=31 -<level>` (19 by default) to
`rontrace.ranges.zst`, hashing them as they go; **reads the compressed file
back** through `zstd -d` and holds its SHA-256 against the record's; writes
`rontrace.ranges.frozen` (the SHA-256, the bytes, each piece's length and the
zstd line); and only then removes the pieces. A read-back that differs
removes the `.zst` and leaves the record as it stood.

It refuses, before anything is written:

  * a path not named `rontrace.ranges`, or whose header is not a record's
    (nothing but the ranges records leaves the archive by this door);
  * a record already frozen, or a `.zst` standing;
  * a piece with a second name (`st_nlink > 1`): the bytes would stay under
    the other name while this one goes, so fold or free it first;
  * a record with no slice beside it (`rontrace.ranges.slice`,
    `tools/trace/slice.py`), unless `--unsliced` says no test reads it; and
    a slice that does not read back as the record's (`slice.py --check`).

`--thaw` is the undo: the pieces come back at their own lengths, their
SHA-256 is held against the `.frozen` file's, and only then do the `.zst`
and the `.frozen` go. A thaw that differs removes what it wrote.

The tests read the slice (`testenv::experiment` hands it out), so a frozen
record costs a test nothing; a test that needs a set the slice does not
keep thaws the record and re-slices it.
"""
import argparse
import hashlib
import json
import os
import struct
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import slice as slicer  # noqa: E402
from ranges import MAGIC, VERSION  # noqa: E402

NAME = "rontrace.ranges"
CHUNK = 1 << 24
LONG = "--long=31"


def pieces(record):
    """`[record, record.1, …]` that stand."""
    out = [Path(record)]
    k = 1
    while Path(f"{record}.{k}").is_file():
        out.append(Path(f"{record}.{k}"))
        k += 1
    return out


def zst(record):
    return Path(f"{record}.zst")


def frozen(record):
    return Path(f"{record}.frozen")


def allocated(paths):
    return sum(p.stat().st_blocks * 512 for p in paths if p.exists())


def refusal(record, unsliced):
    """Why `record` may not be frozen, or None."""
    record = Path(record)
    if record.name != NAME:
        return f"{record}: not a ranges record by name ({NAME})"
    if frozen(record).exists() or zst(record).exists():
        return f"{record}: already frozen ({zst(record).name} or {frozen(record).name} stands)"
    if not record.is_file():
        return f"{record}: not on disk"
    with open(record, "rb") as f:
        head = f.read(32)
    if len(head) < 32 or struct.unpack("<2I", head[:8]) != (MAGIC, VERSION):
        return f"{record}: not a step R record by its header"
    if struct.unpack("<I", head[16:20])[0] == slicer.SLICE:
        return f"{record}: is a slice"
    linked = [str(p) for p in pieces(record) if p.stat().st_nlink > 1]
    if linked:
        return f"{record}: a piece has a second name, so its bytes would stay: {', '.join(linked)}"
    sl = slicer.slice_of(record)
    if not sl.is_file():
        if not unsliced:
            return f"{record}: no slice beside it (tools/trace/slice.py); --unsliced if no test reads it"
    else:
        problems = slicer.check(record, sl)
        if problems:
            return f"{record}: its slice does not read back as the record's: {'; '.join(problems[:3])}"
    return None


def read_back(path):
    """SHA-256 and length of `path` decompressed."""
    digest, n = hashlib.sha256(), 0
    with subprocess.Popen(["zstd", "-dcq", LONG, str(path)], stdout=subprocess.PIPE) as p:
        while chunk := p.stdout.read(CHUNK):
            digest.update(chunk)
            n += len(chunk)
    if p.returncode != 0:
        raise RuntimeError(f"zstd -d exited {p.returncode} on {path}")
    return digest.hexdigest(), n


def freeze(record, level):
    record = Path(record)
    parts = pieces(record)
    before = allocated(parts)
    out = zst(record)
    tmp = Path(f"{out}.tmp")
    line = ["zstd", "-q", "-T0", f"-{level}", LONG, "-o", str(tmp)]
    if level > 19:
        line.insert(1, "--ultra")
    digest, n, lengths = hashlib.sha256(), 0, []
    began = time.monotonic()
    with subprocess.Popen(line, stdin=subprocess.PIPE) as p:
        for part in parts:
            length = 0
            with open(part, "rb") as f:
                while chunk := f.read(CHUNK):
                    digest.update(chunk)
                    p.stdin.write(chunk)
                    length += len(chunk)
            lengths.append(length)
            n += length
        p.stdin.close()
    if p.returncode != 0:
        tmp.unlink(missing_ok=True)
        raise SystemExit(f"{record}: zstd exited {p.returncode}; nothing removed")
    sha = digest.hexdigest()
    back, m = read_back(tmp)
    if (back, m) != (sha, n):
        tmp.unlink()
        raise SystemExit(f"{record}: the read-back is {back} ({m} bytes) against {sha} ({n}); nothing removed")
    note = {"record": NAME, "sha256": sha, "bytes": n, "pieces": lengths, "zstd": line[:-2],
            "frozen": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "seconds": round(time.monotonic() - began, 1)}
    ftmp = Path(f"{frozen(record)}.tmp")
    ftmp.write_text(json.dumps(note, indent=1) + "\n")
    os.replace(tmp, out)
    os.replace(ftmp, frozen(record))
    for part in parts:
        part.unlink()
    after = allocated([out, frozen(record)])
    print(f"{record}: frozen, {n} bytes in {len(parts)} pieces, sha256 {sha}; "
          f"{before / 2**30:.3f} GiB allocated → {after / 2**30:.3f} ({note['seconds']} s)")
    return before - after


def thaw(record):
    record = Path(record)
    out, note_path = zst(record), frozen(record)
    if not out.is_file() or not note_path.is_file():
        raise SystemExit(f"{record}: not frozen (no {out.name} and {note_path.name})")
    note = json.loads(note_path.read_text())
    names = [record] + [Path(f"{record}.{k}") for k in range(1, len(note["pieces"]))]
    standing = [str(p) for p in names if p.exists()]
    if standing:
        raise SystemExit(f"{record}: refusing to write over {', '.join(standing)}")
    tmps = [Path(f"{p}.thaw") for p in names]
    digest, n = hashlib.sha256(), 0
    try:
        with subprocess.Popen(["zstd", "-dcq", LONG, str(out)], stdout=subprocess.PIPE) as p:
            for tmp, length in zip(tmps, note["pieces"]):
                with open(tmp, "wb") as f:
                    left = length
                    while left:
                        chunk = p.stdout.read(min(CHUNK, left))
                        if not chunk:
                            break
                        f.write(chunk)
                        digest.update(chunk)
                        left -= len(chunk)
                        n += len(chunk)
            extra = p.stdout.read(1)
        if p.returncode != 0 or extra or (digest.hexdigest(), n) != (note["sha256"], note["bytes"]):
            raise SystemExit(f"{record}: the thaw reads {digest.hexdigest()} ({n} bytes) against "
                             f"{note['sha256']} ({note['bytes']}); the frozen record stands")
    except BaseException:
        for tmp in tmps:
            tmp.unlink(missing_ok=True)
        raise
    for tmp, name in zip(tmps, names):
        os.replace(tmp, name)
    out.unlink()
    note_path.unlink()
    print(f"{record}: thawed, {n} bytes in {len(names)} pieces, sha256 {note['sha256']}")


def status(dirs):
    rows = []
    for d in dirs:
        for path in sorted(Path(d).rglob(NAME + "*")):
            if path.name in (NAME, NAME + ".zst"):
                record = path if path.name == NAME else path.with_name(NAME)
                if path.name == NAME + ".zst" and record.exists():
                    continue
                state = "frozen" if zst(record).exists() else "whole"
                sl = "sliced" if slicer.slice_of(record).exists() else "unsliced"
                parts = pieces(record) if state == "whole" else [zst(record)]
                rows.append((record, state, sl, allocated(parts)))
    for record, state, sl, size in rows:
        print(f"{state}\t{sl}\t{size / 2**30:.3f}\t{record}")
    total = {}
    for _, state, _, size in rows:
        total[state] = total.get(state, 0) + size
    print("; ".join(f"{k} {v / 2**30:.2f} GiB" for k, v in sorted(total.items())))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("records", nargs="*")
    ap.add_argument("--thaw", action="store_true")
    ap.add_argument("--status", action="store_true", help="the records under each directory, frozen or whole")
    ap.add_argument("--level", type=int, default=19)
    ap.add_argument("--unsliced", action="store_true", help="freeze a record that has no slice (no test reads it)")
    a = ap.parse_args(argv)
    if a.status:
        status(a.records)
        return 0
    if a.thaw:
        for r in a.records:
            thaw(r)
        return 0
    refused = [why for r in a.records if (why := refusal(r, a.unsliced))]
    if refused:
        print("\n".join(refused))
        return 1
    saved = sum(freeze(r, a.level) for r in a.records)
    print(f"{len(a.records)} records frozen; {saved / 2**30:.2f} GiB allocated freed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
