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
  * `asked`: no lister row, but a test asked the fixture audit's door for
    it (`testenv::experiment` or `testenv::dump`: a `<pid>.tsv` request row
    beside the lister's, naming the log or its sums file);
  * `unread`: no row of either kind (no test asked for it or read it on
    the listing run).

**A log a test asks for is never `unread`** (pass 1228): at pass 1227
(2026-12-20) `the_value_sweep_s_files_carry_their_value` asked
the door for run2691's take and read none of it (its take stalled, so no
scorer reads it). The lister had no row, the listing called it `unread`,
the freeze took it with no sums file beside it, and the next whole gate
read the door's request as `1 missing fixtures`. An `asked` log gets no
sums file and `freeze.py` never takes it: the door hands out the log while
it stands. The door's `dump` names a log by its bare `rontrace-<run>.log`,
resolved here as `testenv::dump_dir` does (`RON_GAMELOG_DIR`, else the
bottle's `Logs`).

The **sums file** (`<log>.sums`) is the log in its own format with only the
header and every `FRAME` (2), `INFO` (5) and checksum (13) record, in order;
its header's word 7 is `SUMS`. **With the head** (item 5048, the default
since) it also keeps every record before the first `FRAME` whole: the
setup path `mapgen`'s streaming readers take, 8 to 9 MiB a log; its
header's word 6 is then `HEAD`. Words 6 and 7 of a log are its frame
window, which no reader of a sums file takes. `--check` reads a file back
in the form its own header names.

**A sums file stands beside every name of its log** (item 5048): a filed
take is one file under two names, the take's `rontrace.log` and the
archive's `Logs/rontrace-<run>.log` (`tools/gamelog/filerun.py`), and each
name's readers ask `<name>.sums` (`testenv::experiment` and
`testenv::dump`). The file is written beside the take's name and hard-linked
beside the others, one file and no second copy, so the door needs no map
from one name to the other, and a log the freeze takes one name from
(`freeze.py` refuses a second name) still finds its sums under the name
that is left. A log with only the archive's name keeps its sums there.

`--write` writes one for each `sums` and `setup` log that no fitting file
serves, reads it back against the log (`--check`), puts it under the
archive's compression (`afsctool -c -T LZFSE`, one file at a time, as
`slice.py` does) and only then renames it into place and links it beside
the log's other names. Nothing is removed: the log goes cold only by
`freeze.py`, after every lane has taken the door that hands out the sums
file.
"""
import argparse
import json
import os
import struct
import subprocess
import sys
from pathlib import Path

MAGIC = 0x544E4F52
SUMS = 0x534D5553
HEAD = 0x44414548
KEEP = (2, 5, 13)
NAME = "rontrace.log"
AFSCTOOL = ("/opt/homebrew/bin/afsctool", "/usr/local/bin/afsctool")
# A record's kind is its first word, and every kind is under 256, so its
# low byte names it: `MARK` turns a kept kind's byte into 1.
MARK = bytes(1 if k in KEEP else 0 for k in range(256))
ROOTS = ("~/ron-golden", "~/ron-data")
KINDS = ("sums", "draws", "functions", "setup")
CHUNK = 1 << 22  # records a read: 128 MiB


def header(path):
    with open(path, "rb") as f:
        h = f.read(32)
    if len(h) < 32:
        raise SystemExit(f"{path}: no header")
    return list(struct.unpack("<8I", h))


def kind(b, j):
    return int.from_bytes(b[32 * j:32 * j + 4], "little")


def kept(path, head=True):
    """The bytes of every record the sums take, in order: with `head`,
    every record before the first `FRAME` too. Each record's kind byte is
    taken by a strided slice, so Python touches only the kept records."""
    out = bytearray()
    in_head = head
    with open(path, "rb") as f:
        f.seek(32)
        while True:
            b = f.read(32 * CHUNK)
            if not b:
                return bytes(out)
            if len(b) % 32:
                raise SystemExit(f"{path}: a record cut short")
            kinds = memoryview(b)[0::32].tobytes()
            start = 0
            if in_head:
                j = kinds.find(2)
                while j != -1 and kind(b, j) != 2:
                    j = kinds.find(2, j + 1)
                if j == -1:
                    out += b
                    continue
                out += b[:32 * j]
                in_head = False
                start = j
            marks = kinds.translate(MARK)
            j = marks.find(1, start)
            while j != -1:
                if kind(b, j) in KEEP:
                    out += b[32 * j:32 * j + 32]
                j = marks.find(1, j + 1)


def sums_bytes(log, head=True):
    h = header(log)
    if h[0] != MAGIC:
        raise SystemExit(f"{log}: not a trace log (no RONT header)")
    if h[7] == SUMS:
        raise SystemExit(f"{log}: is a sums file already")
    h[6] = HEAD if head else h[6]
    h[7] = SUMS
    return struct.pack("<8I", *h) + kept(log, head)


def has_head(sums):
    """Whether the sums file at `sums` keeps the head (word 6 `HEAD`)."""
    h = header(sums)
    return h[7] == SUMS and h[6] == HEAD


def check(log, sums=None, want=None):
    """Problems with `<log>.sums` against `log`; empty when it is the log's
    sums, in the form (with the head or without) its own header names."""
    sums = Path(sums or f"{log}.sums")
    if not sums.is_file():
        return [f"{sums}: none stands"]
    got = sums.read_bytes()
    if want is None:
        want = sums_bytes(log, head=len(got) >= 32 and has_head(sums))
    if got[:32] != want[:32]:
        return [f"header {struct.unpack('<8I', got[:32])} against {struct.unpack('<8I', want[:32])}"]
    if got != want:
        return [f"records differ: {len(got) - 32} bytes against {len(want) - 32}"]
    return []


def compress(path):
    """The archive's in-place compression on one file; False with no afsctool."""
    tool = next((t for t in AFSCTOOL if os.path.exists(t)), None)
    if tool is None:
        return False
    subprocess.run([tool, "-c", "-T", "LZFSE", str(path)], check=True)
    return True


def link_beside(sums, names):
    """`<name>.sums` for each other name of the log, a hard link to `sums`."""
    out = []
    for name in names:
        dst = Path(f"{name}.sums")
        if dst.exists() and os.path.samefile(dst, sums):
            continue
        tmp = dst.with_name(dst.name + ".tmp")
        tmp.unlink(missing_ok=True)
        os.link(sums, tmp)
        os.replace(tmp, dst)
        out.append(dst)
    return out


def write(log, head=True, also=(), pack=False):
    """Write `<log>.sums`, read it back, compress it when `pack`, rename it
    into place, and link it beside `also`, the log's other names."""
    out = Path(f"{log}.sums")
    tmp = out.with_name(out.name + ".tmp")
    want = sums_bytes(log, head)
    tmp.write_bytes(want)
    problems = check(log, tmp, want)
    if not problems and pack and compress(tmp):
        problems = check(log, tmp, want)
    if problems:
        tmp.unlink()
        raise SystemExit(f"{log}: the sums file does not read back: {problems}")
    os.replace(tmp, out)
    link_beside(out, [n for n in also if Path(n) != Path(log)])
    return out


def serves(cls, names):
    """Whether sums files beside every one of `names` serve a log of class
    `cls`: one file, with the head when a setup reader takes the log."""
    files = [Path(f"{n}.sums") for n in names]
    if cls not in ("sums", "setup") or not all(f.is_file() for f in files):
        return False
    if len({(f.stat().st_dev, f.stat().st_ino) for f in files}) != 1:
        return False
    return cls == "sums" or has_head(files[0])


LOGS_DIR = "~/ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs"


def dump_dir():
    """Where the dump door (`testenv::dump`) resolves a bare name."""
    return os.environ.get("RON_GAMELOG_DIR") or os.path.expanduser(LOGS_DIR)


def asked(dirs):
    """`{log: {test}}`: every trace log a test asked the fixture audit's
    door for, from its `<pid>.tsv` rows (present, name and test, the last
    two in hex). A name of the log's sums file counts for the log."""
    out = {}
    for d in dirs:
        for f in sorted(Path(d).glob("*.tsv")):
            for line in f.read_text().splitlines():
                cells = line.split("\t")
                if len(cells) != 3 or cells[0] not in ("0", "1"):
                    raise SystemExit(f"{f}: not a fixture request row: {line!r}")
                name = bytes.fromhex(cells[1]).decode()
                if name.endswith(".sums"):
                    name = name[: -len(".sums")]
                if not is_log(os.path.basename(name)):
                    continue
                if not os.path.isabs(name):
                    name = os.path.join(dump_dir(), name)
                out.setdefault(os.path.realpath(name), set()).add(bytes.fromhex(cells[2]).decode())
    return out


def rows(dirs):
    """`{log: {"kinds": {kind}, "tests": {test}}}` from the lister's rows,
    with kind `asked` for a log the fixture audit's door handed out."""
    out = {}
    for log, tests in asked(dirs).items():
        row = out.setdefault(log, {"kinds": set(), "tests": set()})
        row["kinds"].add("asked")
        row["tests"] |= tests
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


def is_log(name):
    """A take's `rontrace.log` or the archive's `rontrace-<run>.log`."""
    return name == NAME or (name.startswith("rontrace-") and name.endswith(".log"))


def on_disk(roots=None):
    for root in roots or ROOTS:
        for d, _, files in os.walk(os.path.expanduser(root)):
            for f in files:
                if is_log(f):
                    yield os.path.realpath(os.path.join(d, f))


def allocated(path):
    try:
        return os.stat(path).st_blocks * 512
    except OSError:
        return 0


RANK = ("unread", "asked", "sums", "setup", "whole")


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
        read = kinds - {"asked"}
        own[log] = ("unread" if not kinds else "asked" if not read
                    else "sums" if read == {"sums"}
                    else "setup" if read <= {"sums", "setup"} else "whole")
    best = {}
    for log, c in own.items():
        k = inode(log)
        if RANK.index(c) > RANK.index(best.get(k, "unread")):
            best[k] = c
    return {log: best.get(inode(log), "unread") for log in own}


def files(cls):
    """`{inode: [names]}` of every log in `cls`, a file once."""
    out = {}
    for log in cls:
        out.setdefault(inode(log), []).append(log)
    return {k: sorted(v) for k, v in out.items()}


def primary(names):
    """The name a log's sums file is written beside: the take's, where the
    file has one, since the take is the archive's own record of the run and
    the freeze keeps it; else the archive's."""
    takes = [n for n in names if os.path.basename(n) == NAME]
    return (takes or names)[0]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("logs", nargs="*")
    ap.add_argument("--audit", nargs="+", metavar="DIR")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--no-head", action="store_true",
                    help="a sums file without the setup head (the form item 5033 wrote)")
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
            print(f"{write(log, head=not a.no_head)}: {allocated(log) / 2**20:.1f} MiB log, "
                  f"{os.path.getsize(f'{log}.sums') / 2**20:.2f} MiB sums")
        return 0
    listed = rows(a.audit)
    cls = classes(listed, list(on_disk()))
    by_file = files(cls)
    if a.write:
        for names in by_file.values():
            c = cls[names[0]]
            if c not in ("sums", "setup") or serves(c, names):
                continue
            log = primary(names)
            if not os.path.isfile(log):
                continue
            out = write(log, head=True, also=names, pack=True)
            print(f"wrote {out} ({c}, {len(names)} names): {allocated(log) / 2**20:.1f} MiB log, "
                  f"{allocated(out) / 2**20:.2f} MiB sums")
    gib = {c: 0 for c in RANK}
    count = {c: 0 for c in gib}
    served = {c: [0, 0, 0] for c in ("sums", "setup")}
    for names in by_file.values():
        c = cls[names[0]]
        gib[c] += allocated(names[0]) / 2**30
        count[c] += 1
        if c in served and serves(c, names):
            served[c][0] += 1
            served[c][1] += allocated(names[0]) / 2**30
            served[c][2] += allocated(f"{names[0]}.sums") / 2**20
    for c in gib:
        print(f"{c:7} {count[c]:5} logs {gib[c]:7.2f} GiB allocated (a file once, under every name)")
    for c, (n, g, m) in served.items():
        print(f"served  {c:5} {n:5} logs {g:7.2f} GiB allocated, by sums files of {m:.1f} MiB allocated")
    for log in sorted(l for l, c in cls.items() if c != "unread" and l in listed):
        row = listed[log]
        print(f"  {cls[log]:5} {allocated(log) / 2**20:8.1f} MiB  {log}  "
              f"{','.join(sorted(row['kinds']))}  {len(row['tests'])} tests")
    if a.json:
        Path(a.json).write_text(json.dumps({
            log: {"class": c, "allocated": allocated(log),
                  "kinds": sorted(listed.get(log, {}).get("kinds", ())),
                  "tests": sorted(listed.get(log, {}).get("tests", ())),
                  "served": serves(c, by_file[inode(log)])}
            for log, c in sorted(cls.items())}, indent=1) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
