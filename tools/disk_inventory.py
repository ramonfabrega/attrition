#!/usr/bin/env python3
"""disk_inventory.py — what attrition holds on disk, where, and against what budget.

    python3 tools/disk_inventory.py [--json FILE] [--top N] [--check] [--quick]

Read-only: it deletes nothing and has no flag that could. It walks every
place the project writes, classes each file by what wrote it, and prints one
table: the class, its files, its apparent size, what it costs the volume
(allocated blocks, `st_blocks * 512`, so APFS compression is counted) and the
budget it is steered against (`BUDGET`, `docs/DECISIONS.md` entry 173 §3).
`--check` exits 1 when a row, the project or the volume's free space is
outside the budget, or a packet of the archives is still writable; a pass reads it (`tools/pass_acts.sh`), and nothing fails
a gate on it.

On 2026-12-03 four lanes and a booking gate took the volume to 12 GB free and
a row's ranges take, which asks 32, was refused for hours. Nothing had said
what the project held: `tools/archive_census.py` reads the two archives entry
by entry, `tools/disk.py` clears two regenerable classes after a green gate,
and no tool summed the build trees, the caches, the wine prefix and the temp
directory beside them. Ramon's word that day: the project does not grow
unbounded, and it knows what it costs.

What it walks, and the class each file lands in:

* the two archives (`~/ron-golden`, `~/ron-data`): the decoded-oracle cache
  (`.ron-oracle-v1`), packets (`frame-snapshot*`), ranges records
  (`rontrace.ranges*`), the rest of a trace (`rontrace*`), gamelog dumps,
  index sidecars, executables a take saved, recordings, images, the rest;
* every worktree `git worktree list` names and every `~/.codex/worktrees/*/attrition`:
  `target/<profile>` with its `incremental` apart, the install (`game/`),
  `.git`, the source;
* `~/Library/Caches/attrition` by its top-level entry's kind, `$TMPDIR/attrition-*`,
  the wine prefix, the capture lanes' prefixes, the Ghidra project and its
  export, the transcripts under `~/.claude/projects/*attrition*`.

A file with several names (a filed take is a hard link, DECISIONS 156 §6) is
counted once, under the first name the walk meets; the archives are walked
golden first, so a twin's bytes read under `ron-golden`. A symlink is never
followed. `--quick` skips the per-file walk of the archives and reads them
with `du -sk` (seconds; no classes).

The figures are GiB (2^30). `df -g`'s "GB" is the same unit.
"""

import argparse
import datetime
import glob
import json
import os
import re
import subprocess
import sys
import time

GIB = 1 << 30
HOME = os.path.expanduser("~")

# The budget, GiB allocated at rest: a pass's end, no lane out, no gate
# running (`docs/DECISIONS.md` entry 173 §3; the figure beside each is what
# the class held on 2026-12-03 after the compressor and the fold). A row is
# a label, its cap and the groups it sums; `each` caps every matching group
# on its own. The transcripts are the harness's and are under no row. The
# archives' cap falls as items 5032 to 5034 land; a pass lowers it to what
# it measures plus a tranche's growth, and never raises it without a ruling.
BUDGET = (
    ("the archives", 140, ("archive: ",), False),                      # 133
    # 35 → 40 at the pass of 2026-12-07 (DECISIONS 178 §8): the three held
    # 36.9 at rest, 7.8 of it the gate tree's debug profile, which item 5096
    # put on the gate's guard step; 31 with this tree's own profile cleaned.
    ("the standing build trees", 40,                                    # 33
     ("tree: the root checkout", "tree: replan-pdb", "tree: gate"), False),
    ("a lane's tree, each", 10, ("tree: ",), True),                     # 8
    # 20 → 23 at the pass of 2026-12-20 (DECISIONS 201 §7): the emulator's
    # cache is 15 of the 20.8 and live, 14.2 a tranche before; each packet
    # sweep a client lane adds is a keyed entry a gate reads. The rest is 5.8.
    # 23 → 30 and the project's 220 → 245 on 2026-12-28 (DECISIONS 219 §3).
    ("the caches", 30, ("caches ",), False),                            # 26.6
    ("the temp directory", 6, ("temp ",), False),                       # 4
    ("prefixes, Ghidra, scratch", 8,                                    # 7
     ("wine prefix", "capture lanes", "ghidra", "scratch"), False),
)
# Everything the walk finds, the transcripts among it (205 that day).
PROJECT = 245
# The volume's free space at rest (147 that day). A tranche stands on it:
# four lanes' trees at 10, a gate's swing of 18 and a take's raw peak of 12
# leave 30, the line under which the runner refuses a ranges take.
FREE_FLOOR = 100

ARCHIVE_CLASSES = (
    (re.compile(r"/\.ron-oracle-v1(/|$)"), "decoded oracle cache"),
    (re.compile(r"/frame-snapshot[^/]*$"), "packets"),
    (re.compile(r"/rontrace\.ranges[^/]*$"), "ranges records"),
    (re.compile(r"/rontrace[^/]*$"), "trace, other"),
    (re.compile(r"\.ronidx[^/]*$"), "index sidecars"),
    (re.compile(r"/[^/]*gamelog[^/]*\.txt[^/]*$", re.I), "gamelog dumps"),
    (re.compile(r"\.(exe|dll|pdb)$", re.I), "executables"),
    (re.compile(r"\.(rcx|rec)$", re.I), "recordings"),
    (re.compile(r"\.(png|bmp|tga|dds|jpg|ppm)$", re.I), "images"),
    (re.compile(r"\.(log|txt|tsv|json|md)$", re.I), "text, other"),
)


def archive_class(rel):
    path = "/" + rel
    for pattern, name in ARCHIVE_CLASSES:
        if pattern.search(path):
            return name
    return "other"


def tree_class(rel):
    parts = rel.split("/")
    if parts[0] == "target":
        profile = parts[1] if len(parts) > 2 else "(top)"
        if profile not in ("debug", "release"):
            # `target/<triple>/<profile>` and the odd directory
            profile = "/".join(parts[1:3]) if len(parts) > 3 else profile
        if "incremental" in parts[2:4]:
            return "target %s incremental" % profile
        return "target %s" % profile
    if parts[0] == "game":
        return "the install"
    if parts[0] == ".git":
        return ".git"
    return "source"


def cache_class(rel):
    top = rel.split("/")[0]
    if top == "emu-cache":
        return "emu-cache"
    if top == "gates":
        return "gate logs"
    if top.startswith("pass-") or top.startswith("reading-"):
        return "pass directories"
    return "items' scratch"


def top_class(rel):
    return rel.split("/")[0]


def one_class(_rel):
    return "all"


class Walk:
    def __init__(self):
        self.rows = {}      # (group, class) -> [files, apparent, allocated]
        self.seen = set()   # (dev, ino) of files with more than one name
        self.twins = [0, 0]  # names skipped, their allocated bytes
        self.weeks = {}     # group -> {iso week: allocated}
        self.entries = {}   # group -> {top-level entry: allocated}
        self.largest = []   # (allocated, path)
        self.errors = 0
        self.prune = set()  # directories another walk owns (a worktree inside the root checkout)
        self.class_weeks = {}  # (group, class) -> {iso week: allocated}
        self.writable = []  # the archives' packets anything may still write over

    def add(self, group, cls, rel, st, path):
        if st.st_nlink > 1:
            key = (st.st_dev, st.st_ino)
            if key in self.seen:
                self.twins[0] += 1
                self.twins[1] += st.st_blocks * 512
                return
            self.seen.add(key)
        if cls == "packets" and st.st_mode & 0o222:
            self.writable.append(path)
        alloc = st.st_blocks * 512
        row = self.rows.setdefault((group, cls), [0, 0, 0])
        row[0] += 1
        row[1] += st.st_size
        row[2] += alloc
        week = datetime.date.fromtimestamp(st.st_mtime).isocalendar()
        weeks = self.weeks.setdefault(group, {})
        label = "%d-W%02d" % (week[0], week[1])
        weeks[label] = weeks.get(label, 0) + alloc
        cw = self.class_weeks.setdefault((group, cls), {})
        cw[label] = cw.get(label, 0) + alloc
        entries = self.entries.setdefault(group, {})
        top = rel.split("/")[0]
        entries[top] = entries.get(top, 0) + alloc
        if alloc >= GIB // 2:
            self.largest.append((alloc, path))

    def walk(self, group, root, classify):
        root = root.rstrip("/")
        if not os.path.lexists(root):
            return
        if not os.path.isdir(root) or os.path.islink(root):
            try:
                st = os.lstat(root)
            except OSError:
                self.errors += 1
                return
            self.add(group, classify(os.path.basename(root)), os.path.basename(root), st, root)
            return
        stack = [root]
        strip = len(root) + 1
        while stack:
            here = stack.pop()
            try:
                it = os.scandir(here)
            except OSError:
                self.errors += 1
                continue
            with it:
                for entry in it:
                    try:
                        if entry.is_dir(follow_symlinks=False):
                            if entry.path not in self.prune:
                                stack.append(entry.path)
                            continue
                        st = entry.stat(follow_symlinks=False)
                    except OSError:
                        self.errors += 1
                        continue
                    rel = entry.path[strip:]
                    self.add(group, classify(rel), rel, st, entry.path)


def du_bytes(paths):
    """`du -sk` over the paths in one run, so a file with a name under two
    of them is counted under the first."""
    out = subprocess.run(["du", "-sk"] + list(paths), capture_output=True, text=True).stdout
    sizes = [int(line.split()[0]) * 1024 for line in out.splitlines() if line.split()[:1] and line.split()[0].isdigit()]
    return sizes + [0] * (len(paths) - len(sizes))


def worktrees(repo):
    out = subprocess.run(["git", "-C", repo, "worktree", "list", "--porcelain"],
                         capture_output=True, text=True).stdout
    trees = [line[len("worktree "):] for line in out.splitlines() if line.startswith("worktree ")]
    for extra in sorted(glob.glob(os.path.join(HOME, ".codex/worktrees/*/attrition"))):
        if extra not in trees:
            trees.append(extra)
    return trees


def tree_label(path, repo_root):
    if path == repo_root:
        return "tree: the root checkout"
    if "/.codex/" in path:
        return "tree: codex " + path.split("/.codex/worktrees/")[1].split("/")[0]
    return "tree: " + os.path.basename(path)


def budget_rows(sums):
    """Each budget row against the groups' allocated bytes: (label, held,
    cap, over). A group lands under the first row that names it."""
    taken = set()
    out = []
    for label, cap, prefixes, each in BUDGET:
        mine = [g for g in sums if g not in taken and any(g.startswith(p) for p in prefixes)]
        taken.update(mine)
        if each:
            for g in sorted(mine):
                out.append(("%s (%s)" % (label, g[len("tree: "):]), sums[g], cap, sums[g] > cap * GIB))
        else:
            held = sum(sums[g] for g in mine)
            out.append((label, held, cap, held > cap * GIB))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--json", help="write every figure to this file")
    ap.add_argument("--top", type=int, default=12, help="largest entries and files to list")
    ap.add_argument("--check", action="store_true", help="exit 1 when a class or the free space is outside the budget")
    ap.add_argument("--quick", action="store_true", help="read the archives with du, no classes")
    args = ap.parse_args()

    here = os.path.dirname(os.path.abspath(__file__))
    common = subprocess.run(["git", "-C", here, "rev-parse", "--path-format=absolute", "--git-common-dir"],
                            capture_output=True, text=True).stdout.strip()
    repo_root = re.sub(r"/\.git$", "", common)
    started = time.time()
    w = Walk()

    golden = os.environ.get("RON_GOLDEN_DIR", os.path.join(HOME, "ron-golden"))
    data = os.path.join(HOME, "ron-data")
    quick = {}
    if args.quick:
        quick = dict(zip(("archive: ron-golden", "archive: ron-data"), du_bytes([golden, data])))
    else:
        w.walk("archive: ron-golden", golden, archive_class)
        w.walk("archive: ron-data", data, archive_class)
    trees = worktrees(repo_root)
    w.prune = set(trees)
    for tree in trees:
        w.walk(tree_label(tree, repo_root), tree, tree_class)
    w.walk("caches (~/Library/Caches/attrition)", os.path.join(HOME, "Library/Caches/attrition"), cache_class)
    tmp = os.environ.get("TMPDIR", "/tmp").rstrip("/")
    for path in sorted(glob.glob(os.path.join(tmp, "attrition-*"))):
        name = os.path.basename(path)
        kind = re.sub(r"[-_.][A-Za-z0-9_]*$", "", name) if not os.path.isdir(path) else re.sub(r"-[^-]*$", "", name)
        w.walk("temp ($TMPDIR/attrition-*)", path, lambda _rel, kind=kind: kind)
    w.walk("wine prefix (~/wine-ron)", os.path.join(HOME, "wine-ron"), one_class)
    for path in sorted(glob.glob(os.path.join(HOME, "ron-capture-lane*"))):
        w.walk("capture lanes (~/ron-capture-lane*)", path, lambda _rel, n=os.path.basename(path): n)
    w.walk("ghidra (~/ghidra-projects)", os.path.join(HOME, "ghidra-projects"), top_class)
    w.walk("scratch (~/ron-audit-scratch)", os.path.join(HOME, "ron-audit-scratch"), one_class)
    for path in sorted(glob.glob(os.path.join(HOME, ".claude/projects/*attrition*"))):
        w.walk("transcripts (~/.claude/projects/*attrition*)", path, one_class)

    vfs = os.statvfs(HOME)
    free = vfs.f_bavail * vfs.f_frsize
    size = vfs.f_blocks * vfs.f_frsize

    groups = {}
    for (group, cls), row in w.rows.items():
        groups.setdefault(group, {})[cls] = row
    for group, alloc in quick.items():
        groups[group] = {"all (du)": [0, alloc, alloc]}

    over = []
    total = [0, 0, 0]
    sums = {}
    print("%-46s %10s %10s %10s" % ("class", "files", "apparent", "allocated"))
    for group in sorted(groups, key=lambda g: -sum(r[2] for r in groups[g].values())):
        classes = groups[group]
        gsum = [sum(r[i] for r in classes.values()) for i in range(3)]
        sums[group] = gsum[2]
        for i in range(3):
            total[i] += gsum[i]
        print("%-46s %10d %10.1f %10.1f" % (group[:46], gsum[0], gsum[1] / GIB, gsum[2] / GIB))
        for cls in sorted(classes, key=lambda c: -classes[c][2]):
            row = classes[cls]
            if row[2] < GIB // 20 and len(classes) > 1:
                continue
            print("  %-44s %10d %10.1f %10.1f" % (cls[:44], row[0], row[1] / GIB, row[2] / GIB))
    print("%-46s %10d %10.1f %10.1f" % ("the project", total[0], total[1] / GIB, total[2] / GIB))
    print("names of a file already counted: %d, %.1f GiB not counted twice" % (w.twins[0], w.twins[1] / GIB))
    print("the volume: %.0f GiB, %.0f free; the project is %.0f %% of what is used"
          % (size / GIB, free / GIB, 100.0 * total[2] / max(1, size - free)))

    print("\n%-46s %10s %10s" % ("the budget, at rest", "holds", "budget"))
    for label, held, cap, is_over in budget_rows(sums):
        print("%-46s %10.1f %10d%s" % (label[:46], held / GIB, cap, "  OVER" if is_over else ""))
        if is_over:
            over.append("%s: %.1f GiB over a budget of %d" % (label, held / GIB, cap))
    is_over = total[2] > PROJECT * GIB
    print("%-46s %10.1f %10d%s" % ("the project", total[2] / GIB, PROJECT, "  OVER" if is_over else ""))
    if is_over:
        over.append("the project: %.1f GiB over a budget of %d" % (total[2] / GIB, PROJECT))
    is_under = free < FREE_FLOOR * GIB
    print("%-46s %10.1f %10d%s" % ("free space (a floor)", free / GIB, FREE_FLOOR, "  UNDER" if is_under else ""))
    if is_under:
        over.append("free space: %.0f GiB under a floor of %d" % (free / GIB, FREE_FLOOR))

    # A rig wrote its table over run1629's packet, which had no copy (2026-12-29):
    # `archive_compress.py` takes the write bits off each, and this counts them.
    if not args.quick:
        packets = sum(row[0] for (g, c), row in w.rows.items() if c == "packets" and g.startswith("archive: "))
        print("packets still writable: %d of %d" % (len(w.writable), packets))
        for path in w.writable:
            over.append("%s is a filed packet and still writable: `chmod a-w` it, or run archive_compress.py on its run" % path)

    for group in ("archive: ron-golden", "archive: ron-data"):
        weeks = w.weeks.get(group)
        if not weeks:
            continue
        print("\n%s by the week a file was last written (allocated GiB):" % group)
        for label in sorted(weeks)[-10:]:
            print("  %s %7.1f" % (label, weeks[label] / GIB))
        entries = w.entries.get(group, {})
        recent = sorted(weeks)[-4:]
        print("%s by class over the last four of them:" % group)
        print("  %-24s %s" % ("", " ".join("%9s" % label for label in recent)))
        for (g, cls), cw in sorted(w.class_weeks.items(), key=lambda kv: -sum(kv[1].get(x, 0) for x in recent)):
            if g != group or sum(cw.get(x, 0) for x in recent) < GIB // 10:
                continue
            print("  %-24s %s" % (cls, " ".join("%9.1f" % (cw.get(label, 0) / GIB) for label in recent)))
        print("%s, largest entries:" % group)
        for name in sorted(entries, key=lambda n: -entries[n])[:args.top]:
            print("  %7.1f  %s" % (entries[name] / GIB, name))
    if w.largest:
        print("\nlargest files (allocated GiB):")
        for alloc, path in sorted(w.largest, reverse=True)[:args.top]:
            print("  %7.1f  %s" % (alloc / GIB, path.replace(HOME, "~")))
    print("\nwalked in %.0f s, %d unreadable" % (time.time() - started, w.errors))

    if args.json:
        with open(args.json, "w") as f:
            json.dump({
                "at": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
                "volume_gib": size / GIB, "free_gib": free / GIB,
                "rows": [{"group": g, "class": c, "files": r[0], "apparent": r[1], "allocated": r[2]}
                         for (g, c), r in sorted(w.rows.items())],
                "twins": w.twins, "weeks": w.weeks, "entries": w.entries,
                "class_weeks": [{"group": g, "class": c, "weeks": cw} for (g, c), cw in sorted(w.class_weeks.items())],
                "largest": sorted(w.largest, reverse=True)[:200],
            }, f, indent=1)
    if over:
        print("\nOutside the budget:")
        for line in over:
            print("  " + line)
        if args.check:
            return 1
    else:
        print("\nWithin the budget.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
