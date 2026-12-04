#!/usr/bin/env python3
"""archive_dedup.py — one copy of a file the capture archives hold many times.

    python3 tools/archive_dedup.py [--root DIR …] [--min-age-hours N]            # the dry run
    python3 tools/archive_dedup.py --link --manifest FILE [--root DIR …]          # the links

On 2026-12-03 the two archives held 165 GiB and about 33 of it was the same
bytes again (`docs/DECISIONS.md` entry 173 §2): the runner copies the game's
three executables and the tracer's function list into every take, so one
executable stood 1,560 times, and a capture filed before 2026-11-23 was
copied into the logs directory where one filed since is linked. Nothing
reads a second copy as a second copy.

Without `--link` it changes nothing: it prints the sets it would fold, by
class, and what they hold. With `--link`, every name of a duplicate becomes
a hard link to the set's keeper. No content leaves the archive and every
path reads as it did; what goes is the second copy's own blocks. Ramon's
word for it is 2026-12-03's ("ok with refactoring tests/archives").

How a set is decided, and what is never touched:

* a file under `.ron-oracle-v1` (the decoded cache, `tools/disk.py`'s) or
  under a cargo profile directory (a `debug` or `release` holding `deps`),
  a symlink, a file under 64 KiB, and a file written inside
  `--min-age-hours` (24: a take in flight, or one a lane has not filed);
* candidates share a size and a digest of their first, middle and last
  megabyte; **before a name is replaced the two files are compared byte for
  byte**, and a pair that differs is left and counted;
* the keeper is the copy the tests ask for where there is one (a name in
  the profile's `Logs`, so no reader's fingerprint of it moves), then one
  the volume already holds compressed, then the one with the most names. A
  compressed keeper matters: the compressor's workers take an uncompressed
  file by each of its names (DECISIONS 156 §6), and they skip a compressed
  one. So this runs after `tools/archive_compress.py`, never beside it;
* a duplicate's every name is replaced (`link` to a temporary name beside
  it, then `rename` over it, so no moment has the path missing), and the
  manifest takes one line a name: the name, the keeper, the bytes.

The figures are allocated blocks (`st_blocks * 512`).
"""

import argparse
import filecmp
import hashlib
import os
import stat
import sys
import time

GIB = 1 << 30
HOME = os.path.expanduser("~")
MIN_BYTES = 64 << 10
UF_COMPRESSED = 0x20
SUFFIX = ".dedup-tmp"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from disk_inventory import archive_class  # noqa: E402


def signature(path, size):
    """A digest of the first, middle and last megabyte: what picks the
    candidates. The byte compare decides."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        h.update(f.read(1 << 20))
        if size > (2 << 20):
            f.seek(size // 2)
            h.update(f.read(1 << 20))
            f.seek(size - (1 << 20))
            h.update(f.read(1 << 20))
    return h.digest()


def scan(roots, min_age_hours, now=None):
    """`{size: {(dev, ino): [stat, [names]]}}` over the roots."""
    now = time.time() if now is None else now
    newest = now - min_age_hours * 3600
    by_size = {}
    for root in roots:
        for here, dirs, files in os.walk(root):
            if ".ron-oracle-v1" in dirs:
                dirs.remove(".ron-oracle-v1")
            if "deps" in dirs and os.path.basename(here) in ("debug", "release"):
                dirs[:] = []  # a cargo profile directory: the compiler's own files
                continue
            for name in files:
                path = os.path.join(here, name)
                try:
                    st = os.lstat(path)
                except OSError:
                    continue
                if not stat.S_ISREG(st.st_mode) or st.st_size < MIN_BYTES or name.endswith(SUFFIX):
                    continue
                if st.st_mtime > newest:
                    continue
                entry = by_size.setdefault(st.st_size, {}).setdefault((st.st_dev, st.st_ino), [st, []])
                entry[1].append(path)
    return by_size


def keeper_rank(entry):
    st, names = entry
    asked = any("/Logs/" in name for name in names)
    return (asked, bool(st.st_flags & UF_COMPRESSED), len(names), -st.st_ino)


def sets(by_size):
    """Each set of two inodes or more that share a size and a signature:
    `(class, [keeper, duplicate, …])`, an entry `[stat, [names]]`."""
    out = []
    for size, inodes in by_size.items():
        if len(inodes) < 2:
            continue
        groups = {}
        for entry in inodes.values():
            try:
                groups.setdefault(signature(entry[1][0], size), []).append(entry)
            except OSError:
                continue
        for members in groups.values():
            if len(members) < 2:
                continue
            members.sort(key=keeper_rank, reverse=True)
            out.append((archive_class(members[0][1][0]), members))
    return out


def relink(keeper, name):
    """`name` becomes a link to `keeper`; the path is never missing."""
    tmp = name + SUFFIX
    if os.path.lexists(tmp):
        os.unlink(tmp)
    os.link(keeper, tmp)
    os.replace(tmp, name)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", action="append", help="a tree to fold (default: ~/ron-golden and ~/ron-data)")
    ap.add_argument("--min-age-hours", type=float, default=24.0)
    ap.add_argument("--link", action="store_true", help="replace each duplicate's names with links to its keeper")
    ap.add_argument("--manifest", help="with --link: one line a replaced name")
    args = ap.parse_args(argv)
    if args.link and not args.manifest:
        ap.error("--link wants --manifest FILE: what was folded is written down")
    roots = args.root or [os.path.join(HOME, "ron-golden"), os.path.join(HOME, "ron-data")]
    if args.manifest and any(os.path.abspath(args.manifest).startswith(os.path.abspath(r) + os.sep) for r in roots):
        ap.error("the manifest stands outside the trees it describes")

    found = sets(scan(roots, args.min_age_hours))
    by_class = {}
    manifest = open(args.manifest, "w") if args.link else None
    differed = failed = 0
    for cls, members in sorted(found, key=lambda s: s[0]):
        keeper = members[0][1][0]
        row = by_class.setdefault(cls, [0, 0, 0, 0])  # sets, names, bytes, folded bytes
        row[0] += 1
        for st, names in members[1:]:
            row[1] += len(names)
            row[2] += st.st_blocks * 512
            if not args.link:
                continue
            try:
                if not filecmp.cmp(keeper, names[0], shallow=False):
                    differed += 1
                    continue
                for name in names:
                    relink(keeper, name)
                    manifest.write("%s\t%s\t%d\n" % (name, keeper, st.st_size))
                row[3] += st.st_blocks * 512
            except OSError as e:
                failed += 1
                print("FAILED %s: %s" % (names[0], e), file=sys.stderr)
    if manifest:
        manifest.close()

    print("%-22s %8s %8s %10s%s" % ("class", "sets", "names", "GiB", "     folded" if args.link else ""))
    for cls, row in sorted(by_class.items(), key=lambda kv: -kv[1][2]):
        print("%-22s %8d %8d %10.2f%s" % (cls, row[0], row[1], row[2] / GIB,
                                         ("%11.2f" % (row[3] / GIB)) if args.link else ""))
    total = sum(row[2] for row in by_class.values())
    if args.link:
        folded = sum(row[3] for row in by_class.values())
        print("folded %.1f GiB of %.1f; %d pair(s) differed past the sample and were left, %d failed"
              % (folded / GIB, total / GIB, differed, failed))
        return 1 if failed else 0
    print("%.1f GiB in second copies (by size and a sampled digest; --link compares every byte first)" % (total / GIB))
    return 0


if __name__ == "__main__":
    sys.exit(main())
