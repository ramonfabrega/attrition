#!/usr/bin/env python3
"""handlers.py — the order handlers each take's coverage enters (item 5513,
`docs/RECGAME.md` §214).

    handlers.py <takes.tsv> --out <digest.tsv> [--jobs N] [--only NAME,..] [--fresh]
    handlers.py --table <digest.tsv>

`<takes.tsv>` is `diff::handlers::the_scored_takes_are_the_pins_own`'s list
(`RON_SCORED_TAKES=<file>`): `set, name, dir` a line, the log at
`~/<dir>/map-*/rontrace.log` or, once cold, its `.zst` (read in a stream,
never thawed). Its first line is
`#handlers` and the 83 names. A take the digest already holds is not read
again unless `--fresh`; the kept digest is `~/ron-golden/order-handlers.tsv`,
which the pin (`diff::handlers`) reads. The digest is a line a take, in the list's order:

    set  name  coverage-records  records  Class::process_x@frame,…

`coverage-records` 0 is a take made without `cover=1`, which can say nothing;
`-` a take with no log. The frame is the original's when the handler was
first entered. `--table` prints the 83 by the first take that enters each.
The 83 and their addresses are the export's index (`RON_DECOMP_INDEX`,
default `~/ghidra-projects/decomp/INDEX.tsv`): every `CommandPackage::process_*`.
"""
import argparse
import array
import glob
import multiprocessing
import os
import subprocess
import sys

HOME = os.path.expanduser("~")
INDEX = os.environ.get("RON_DECOMP_INDEX", f"{HOME}/ghidra-projects/decomp/INDEX.tsv")
MAGIC, HIT, FRAME, WORDS = 0x544E4F52, 0, 2, 8
CLASS = "CommandPackage::process_"


def handlers():
    """`{va: process_x}` of every handler the export's index names."""
    out = {}
    with open(INDEX, encoding="utf-8", errors="replace") as f:
        for line in f:
            va, name = line.rstrip("\n").split("\t")[:2]
            if name.startswith(CLASS):
                out[int(va, 16)] = name.split("(")[0].split("::")[1]
    return out


def log_of(directory):
    """The take's log, warm before cold; None with neither."""
    for end in ("rontrace.log", "rontrace.log.zst"):
        found = sorted(glob.glob(f"{HOME}/{directory}/map-*/{end}"))
        if found:
            return found[0]
    return None


def chunks(path, size=1 << 25):
    """The log's bytes in whole records, a cold one through `zstd -dc`."""
    cold = path.endswith(".zst")
    proc = subprocess.Popen(["zstd", "-dc", "--long=31", path], stdout=subprocess.PIPE) if cold else None
    with proc.stdout if cold else open(path, "rb") as f:
        while data := f.read(size):
            yield data
    if cold and proc.wait() != 0:
        raise ValueError("zstd failed")


def entered(blocks, want):
    """`(coverage records, records, {name: first frame})` of a log's blocks.

    A block with no coverage record is read for its last frame alone: the
    records stand on a function's first entry, so most of a log has none.
    """
    hits = records = 0
    frame, frames, head = -1, {}, True
    for data in blocks:
        # A stopped trace can end partway through its last record.
        words = array.array("I", data[: len(data) - len(data) % (4 * WORDS)])
        if head:
            if not words or words[0] != MAGIC:
                raise ValueError("not a rontrace.log")
            words, head = words[WORDS:], False
        kinds, args = words[0::WORDS], words[1::WORDS]
        n = kinds.count(HIT)
        hits, records = hits + n, records + len(kinds)
        if n:
            for kind, arg in zip(kinds, args):
                if kind == FRAME:
                    frame = arg
                elif kind == HIT and arg in want:
                    frames.setdefault(want[arg], frame)
        else:
            i = len(kinds) - 1
            while i >= 0 and kinds[i] != FRAME:
                i -= 1
            frame = args[i] if i >= 0 else frame
    return hits, records, {n: f - (1 << 32) if f >= 1 << 31 else f for n, f in frames.items()}


def digest(take):
    kind, name, directory = take
    path = log_of(directory)
    if path is None:
        return "\t".join((kind, name, "-", "-", ""))
    try:
        hits, records, frames = entered(chunks(path), handlers())
    except ValueError as e:
        sys.exit(f"{path}: {e}")
    got = ",".join(f"{n}@{f}" for n, f in sorted(frames.items()))
    return "\t".join((kind, name, str(hits), str(records), got))


def table(path):
    rows = [line.rstrip("\n").split("\t") for line in open(path) if line[0] != "#"]
    first, count = {}, {}
    for kind, name, _, _, got in rows:
        for h in filter(None, got.split(",")):
            h, frame = h.split("@")
            first.setdefault(h, f"{name} on {frame} ({kind})")
            count[h] = count.get(h, 0) + 1
    names = sorted(handlers().values())
    for h in names:
        print(f"{h}\t{count.get(h, 0)}\t{first.get(h, '-')}")
    blind = sum(r[2] == "0" for r in rows)
    none = sum(r[2] == "-" for r in rows)
    print(f"{len(first)} of {len(names)} entered; {len(rows)} takes, "
          f"{len(rows) - blind - none} with coverage, {blind} without, {none} with no log")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    p.add_argument("takes", nargs="?")
    p.add_argument("--out")
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--only")
    p.add_argument("--fresh", action="store_true")
    p.add_argument("--table", metavar="DIGEST")
    a = p.parse_args()
    if a.table:
        return table(a.table)
    if not a.takes or not a.out:
        p.error("a take list and --out, or --table")
    takes = [line.rstrip("\n").split("\t") for line in open(a.takes)]
    if a.only:
        only = a.only.split(",")
        takes = [t for t in takes if t[1] in only]
    held = {}
    if os.path.exists(a.out) and not a.fresh:
        rows = [line.rstrip("\n") for line in open(a.out) if line[0] != "#"]
        held = {r.split("\t")[1]: r for r in rows if r.split("\t")[2] != "-"}
    owed = [t for t in takes if t[1] not in held]
    with multiprocessing.Pool(a.jobs) as pool, open(f"{a.out}.part", "w") as out:
        out.write("#handlers\t" + ",".join(sorted(handlers().values())) + "\n")
        read_now = pool.imap(digest, owed)
        for kind, name, _ in takes:
            line = "\t".join([kind] + held[name].split("\t")[1:]) if name in held else next(read_now)
            out.write(line + "\n")
            out.flush()
    os.replace(f"{a.out}.part", a.out)
    table(a.out)


if __name__ == "__main__":
    main()
