#!/usr/bin/env python3
"""sums.py — a trace log's sums file, and the lister of what each test takes
from a log (item 5033; DECISIONS 173 §5).

    python3 tools/trace/sums.py --audit DIR [DIR …] [--json OUT]
    python3 tools/trace/sums.py --audit DIR [DIR …] --write
    python3 tools/trace/sums.py <log> [<log> …]           # write, as at filing
    python3 tools/trace/sums.py --check <log> [<log> …]

A `rontrace.log` holds three things a test reads: the checksum hook's sums
(`crates/rondata/src/trace/checksums.rs`), the draws (`Trace::parse`,
`card::draws`) and the function list (`Trace::first_entry`). Every Rust
reader takes the log through `trace::Log`, which writes one row per log,
test and kind into `<RON_FIXTURE_AUDIT_DIR>/<pid>.logs`: `sums`, `draws` or
`functions`, path and test in hex.

`--audit` reads those rows and every log on disk (`~/ron-golden`,
`~/ron-data`) and sorts each log into one class:

  * `sums`: every row is `sums`, so a sums file serves every reader;
  * `setup`: `sums` and `setup` rows only (`mapgen`'s streaming readers take
    the draws before the first `FRAME`, by the archive's `rontrace-<run>.log`
    name); a sums file does not serve them;
  * `whole`: a `draws` or `functions` row, so a reader needs the log;
  * `unread`: no row (no test read it on the listing run).

The **sums file** (`<log>.sums`) is the log in its own format with only the
header and every `FRAME` (2), `INFO` (5) and checksum (13) record, in order;
its header's word 7 is `SUMS`. `--write` writes one for each `sums` log,
reads it back against the log (`--check`) and only then renames it into
place. Nothing is removed: the log goes cold only by `freeze.py`, after
every lane has taken the door that hands out the sums file.
"""
import argparse
import json
import os
import struct
import sys
from array import array
from pathlib import Path

MAGIC = 0x544E4F52
SUMS = 0x534D5553
KEEP = (2, 5, 13)
NAME = "rontrace.log"
ROOTS = ("~/ron-golden", "~/ron-data")
KINDS = ("sums", "draws", "functions", "setup")
CHUNK = 1 << 22  # records a read: 128 MiB


def words(path):
    """The log's records after the header, a chunk at a time, as `array('I')`."""
    with open(path, "rb") as f:
        head = f.read(32)
        while True:
            b = f.read(32 * CHUNK)
            if not b:
                return
            if len(b) % 32:
                raise SystemExit(f"{path}: a record cut short")
            a = array("I")
            a.frombytes(b)
            if sys.byteorder != "little":
                a.byteswap()
            yield a


def header(path):
    with open(path, "rb") as f:
        h = f.read(32)
    if len(h) < 32:
        raise SystemExit(f"{path}: no header")
    return list(struct.unpack("<8I", h))


def kept(path):
    """The bytes of every record the sums take, in order."""
    out = bytearray()
    for a in words(path):
        for i in range(0, len(a), 8):
            if a[i] in KEEP:
                out += a[i:i + 8].tobytes() if sys.byteorder == "little" else struct.pack("<8I", *a[i:i + 8])
    return bytes(out)


def sums_bytes(log):
    h = header(log)
    if h[0] != MAGIC:
        raise SystemExit(f"{log}: not a trace log (no RONT header)")
    if h[7] == SUMS:
        raise SystemExit(f"{log}: is a sums file already")
    h[7] = SUMS
    return struct.pack("<8I", *h) + kept(log)


def check(log, sums=None):
    """Problems with `<log>.sums` against `log`; empty when it is the log's sums."""
    sums = Path(sums or f"{log}.sums")
    if not sums.is_file():
        return [f"{sums}: none stands"]
    want = sums_bytes(log)
    got = sums.read_bytes()
    if got[:32] != want[:32]:
        return [f"header {struct.unpack('<8I', got[:32])} against {struct.unpack('<8I', want[:32])}"]
    if got != want:
        return [f"records differ: {len(got) - 32} bytes against {len(want) - 32}"]
    return []


def write(log):
    """Write `<log>.sums`, read it back, and rename it into place."""
    out = Path(f"{log}.sums")
    tmp = out.with_name(out.name + ".tmp")
    tmp.write_bytes(sums_bytes(log))
    problems = check(log, tmp)
    if problems:
        tmp.unlink()
        raise SystemExit(f"{log}: the sums file does not read back: {problems}")
    os.replace(tmp, out)
    return out


def rows(dirs):
    """`{log: {"kinds": {kind}, "tests": {test}}}` from the lister's rows."""
    out = {}
    for d in dirs:
        for f in sorted(Path(d).glob("*.logs")):
            for line in f.read_text().splitlines():
                cells = line.split("\t")
                if len(cells) != 3 or cells[0] not in KINDS:
                    raise SystemExit(f"{f}: not a lister row: {line!r}")
                log = os.path.realpath(bytes.fromhex(cells[1]).decode())
                if log.endswith(".sums"):
                    log = log[: -len(".sums")]
                row = out.setdefault(log, {"kinds": set(), "tests": set()})
                row["kinds"].add(cells[0])
                row["tests"].add(bytes.fromhex(cells[2]).decode())
    return out


def on_disk(roots=None):
    for root in roots or ROOTS:
        for d, _, files in os.walk(os.path.expanduser(root)):
            if NAME in files:
                yield os.path.realpath(os.path.join(d, NAME))


def allocated(path):
    try:
        return os.stat(path).st_blocks * 512
    except OSError:
        return 0


RANK = ("unread", "sums", "setup", "whole")


def inode(path):
    try:
        st = os.stat(path)
        return (st.st_dev, st.st_ino)
    except OSError:
        return path


def classes(listed, logs):
    """`{log: class}` for every log on disk and every listed one. **A log
    is one file under every name it has** (the take's `rontrace.log` and the
    archive's `rontrace-<run>.log` are hard links, `filerun.py`): each name
    takes the strongest class of any name of its file."""
    own = {}
    for log in set(logs) | set(listed):
        kinds = listed.get(log, {}).get("kinds", set())
        own[log] = ("unread" if not kinds else "sums" if kinds == {"sums"}
                    else "setup" if kinds <= {"sums", "setup"} else "whole")
    best = {}
    for log, c in own.items():
        k = inode(log)
        if RANK.index(c) > RANK.index(best.get(k, "unread")):
            best[k] = c
    return {log: best.get(inode(log), "unread") for log in own}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("logs", nargs="*")
    ap.add_argument("--audit", nargs="+", metavar="DIR")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--json")
    a = ap.parse_args(argv)
    if a.check:
        bad = 0
        for log in a.logs:
            problems = check(log)
            bad += bool(problems)
            print(f"{log}: " + ("; ".join(problems) if problems else "the sums file is the log's"))
        return 1 if bad else 0
    if not a.audit:
        for log in a.logs:
            print(f"{write(log)}: {allocated(log) / 2**20:.1f} MiB log, {os.path.getsize(f'{log}.sums') / 2**20:.2f} MiB sums")
        return 0
    listed = rows(a.audit)
    cls = classes(listed, list(on_disk()))
    gib = {c: 0 for c in RANK}
    count = {c: 0 for c in gib}
    seen = set()
    for log, c in cls.items():
        if inode(log) in seen:
            continue
        seen.add(inode(log))
        gib[c] += allocated(log) / 2**30
        count[c] += 1
    for c in gib:
        print(f"{c:7} {count[c]:5} logs {gib[c]:7.2f} GiB allocated (a file once, under every name)")
    for log in sorted(l for l, c in cls.items() if c != "unread" and l in listed):
        row = listed[log]
        print(f"  {cls[log]:5} {allocated(log) / 2**20:8.1f} MiB  {log}  "
              f"{','.join(sorted(row['kinds']))}  {len(row['tests'])} tests")
    if a.json:
        Path(a.json).write_text(json.dumps({
            log: {"class": c, "allocated": allocated(log),
                  "kinds": sorted(listed.get(log, {}).get("kinds", ())),
                  "tests": sorted(listed.get(log, {}).get("tests", ()))}
            for log, c in sorted(cls.items())}, indent=1) + "\n")
    if a.write:
        for log in sorted(l for l, c in cls.items()
                          if c == "sums" and os.path.basename(l) == NAME and os.path.isfile(l)):
            print(f"wrote {write(log)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
