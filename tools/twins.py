#!/usr/bin/env python3
"""twins.py — every declared game's take against every other's, by a digest
of its checksum lines (item 5473; DECISIONS 205 §3).

    python3 tools/twins.py                  # every take digested, equal ones printed
    python3 tools/twins.py --tsv OUT        # and one row a take: battery, row, run, frames, digest

A held-out battery declares eight games, and each is played by the original
as one run (`Battery::run_of`). Two declared games whose takes agree on the
twelve state lines on every frame are one game twice: the thirty-fifth's
rows 1021, 1111 and 1112 (run2825, run2830, run2831) read the thirty-third's
row 9 (run2582) on every one of 17,053 frames (`takes_agree.py`, the pass of
2026-12-21). The value each set changes no state line there: `SCORE_GOAL` 11
is unread under its `VICTORY` 0, `GAME_RULES` 11 and `POPWIN` 0 are read and
decide nothing the lines hold (`docs/RECGAME.md` §208).

A take's **digest** is SHA-256 over its sets as `takes_agree.sets` reads
them, frame by frame in order, each frame's sets in the order written: the
twelve state lines, never `rules`, `scenario_data` or `script_run_time`.
Two takes are twins when their digests are equal, which is every frame held
and every set on it.

The declared games are read from the crate, not listed here: every
`Battery { … }` literal under `crates/rondata/src/diff/` (its `run`, its
`runs`, and its table's eight `row:` fields in order), plus the sample
(run1662) and the Mesa game (run1915). The six other games of the headline
(entry 142 §1, 144 §1) are not read: their takes are not run directories of
one recipe.

The twins the crate names are `diff::twins::TWINS`, parsed from
`crates/rondata/src/diff/twins.rs`: each a `Twin { row, run, of_row,
of_run, frames, digest }`, the later take and the earliest of its group
(the least run). A twin found prints `named` or `UNNAMED`; a named pair
whose takes are no longer equal, or whose digest or frames are not the
constant's, prints `PARTED`.

`unnamed()` is the pin step's half (`tools/pin_found.py`): the rows about
to be pinned whose take equals an earlier declared game's, and which
`TWINS` does not name.

Exit 0: every equal pair is named and every named pair is equal. 1: an
unnamed twin or a parted named one. 2: no take on disk.
"""
import argparse
import hashlib
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import takes_agree  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
DIFF = ROOT / "crates/rondata/src/diff"
TWINS_RS = DIFF / "twins.rs"
GOLDEN = Path("~/ron-golden").expanduser()
# The headline's two games outside the batteries whose takes are run
# directories: the 2017 sample (`sample::SAMPLE_HOOK`) and the Mesa game
# (`mesa_game`).
OTHERS = (("SAMPLE", 0, 0, 1662), ("MESA", 0, 0, 1915))

BATTERY = re.compile(r"const (\w+): (?:super::held_out::)?Battery = (?:super::held_out::)?Battery \{(.*?)\n\};",
                     re.S)
FIELD = re.compile(r"^\s*(\w+): (.*?),\s*$", re.M)
TWIN = re.compile(r"Twin \{\s*row: (\d+),\s*run: (\d+),\s*of_row: (\d+),\s*of_run: (\d+),\s*"
                  r"frames: (\d+),\s*digest: \"([0-9a-f]{64})\",?\s*\}")


def sources():
    return sorted(DIFF.glob("held_*.rs"))


def const_body(texts, name):
    """The text between `const NAME…= [` and its closing `];`, in any file."""
    pat = re.compile(r"const " + re.escape(name) + r": [^=]*= \[(.*?)\n\];", re.S)
    for t in texts:
        m = pat.search(t)
        if m:
            return m.group(1)
    raise LookupError(f"no const {name}")


def runs_of(texts, spelled):
    """A `runs:` field's numbers: `&[]`, `&[a, b, …]` or `&CONST`."""
    spelled = spelled.strip().lstrip("&")
    if spelled.startswith("["):
        return [int(x) for x in re.findall(r"\d+", spelled)]
    pat = re.compile(r"const " + re.escape(spelled) + r": \[usize; \d+\] = \[([^\]]*)\]")
    for t in texts:
        m = pat.search(t)
        if m:
            return [int(x) for x in re.findall(r"\d+", m.group(1))]
    raise LookupError(f"no const {spelled}")


def declared(files=None):
    """`[(battery, k, row, run)]` for every battery literal in the files, in
    file order, each game `k` of its table."""
    texts = [Path(f).read_text() for f in (files or sources())]
    out = []
    for t in texts:
        for m in BATTERY.finditer(t):
            name, body = m.group(1), m.group(2)
            fields = dict(FIELD.findall(body))
            run = int(fields["run"])
            runs = runs_of(texts, fields.get("runs", "&[]"))
            table = fields["table"].strip().lstrip("&")
            rows = [int(r) for r in re.findall(r"^\s+row: (\d+),", const_body(texts, table), re.M)]
            if not rows:
                raise LookupError(f"{name}: table {table} declares no row")
            for k, row in enumerate(rows):
                out.append((name, k, row, runs[k] if k < len(runs) else run + k))
    return out


def named(path=TWINS_RS):
    """`diff::twins::TWINS` as `{(row, run): ((row, run), frames, digest)}`;
    empty with no file."""
    p = Path(path)
    if not p.is_file():
        return {}
    return {(int(a), int(b)): ((int(c), int(d)), int(f), h)
            for a, b, c, d, f, h in TWIN.findall(p.read_text())}


def digest(sets):
    """SHA-256 over a take's sets, frame by frame (`takes_agree.sets`)."""
    h = hashlib.sha256()
    for frame in sorted(sets):
        h.update(frame.to_bytes(4, "little", signed=True))
        for words in sets[frame]:
            h.update(len(words).to_bytes(1, "little"))
            for w in words:
                h.update(w.to_bytes(4, "little"))
        h.update(b"\xff")
    return h.hexdigest()


def take(run, golden=GOLDEN):
    """`(frames, digest)` of a run's take, or None where its sums file is not on disk."""
    s = takes_agree.sums_file(Path(golden) / f"run{run}")
    if s is None:
        return None
    sets = takes_agree.sets(s)
    return len(sets), digest(sets)


def groups(rows):
    """`{digest: [row, …]}` of digests two or more rows share, each row
    `(battery, k, row, run, frames)`, the groups' members in run order."""
    by = {}
    for r in rows:
        by.setdefault(r[-1], []).append(r[:-1])
    return {d: sorted(m, key=lambda r: r[3]) for d, m in by.items() if len(m) > 1}


def pairs(grouped):
    """`{(row, run): ((row, run), digest)}`: each later take of a group
    against its earliest."""
    out = {}
    for d, members in grouped.items():
        first = members[0]
        for m in members[1:]:
            out[(m[2], m[3])] = ((first[2], first[3]), d)
    return out


def verdict(found, names, out=sys.stdout):
    """Print each twin found against the names, and each name found parted.
    0 when they are one list, 1 otherwise."""
    code = 0
    for key, (of, d) in sorted(found.items(), key=lambda kv: kv[0][1]):
        name = names.get(key)
        mark = "named" if name and name[0] == of and name[2] == d else "UNNAMED"
        if mark == "UNNAMED":
            code = 1
        print(f"  twin row {key[0]} run{key[1]} = row {of[0]} run{of[1]}: {mark}", file=out)
    for key, (of, _, d) in sorted(names.items(), key=lambda kv: kv[0][1]):
        if found.get(key) != (of, d):
            code = 1
            print(f"  PARTED: TWINS names row {key[0]} run{key[1]} = row {of[0]} run{of[1]} "
                  f"at {d[:16]}…, and their takes are not that", file=out)
    return code


def unnamed(new, golden=GOLDEN, games=None, names=None, take_of=take):
    """The pin step's refusal (`tools/pin_found.py`): of `new`, `[(row, run)]`
    about to be pinned, each whose take equals a declared game's of an
    earlier run and which `TWINS` does not name, as `(row, run, of_row,
    of_run)`. A new row whose take is not on disk is no twin here."""
    games = declared() + list(OTHERS) if games is None else games
    names = named() if names is None else names
    new = [(int(r), int(n)) for r, n in new]
    mine = {}
    for row, run in new:
        t = take_of(run, golden)
        if t is not None:
            mine[(row, run)] = t[1]
    if not mine:
        return []
    others = {}
    for _, _, row, run in games:
        if (row, run) in mine:
            continue
        t = take_of(run, golden)
        if t is not None:
            others.setdefault(t[1], []).append((run, row))
    for (row, run), d in mine.items():
        others.setdefault(d, []).append((run, row))
    out = []
    for (row, run), d in sorted(mine.items(), key=lambda kv: kv[0][1]):
        first_run, first_row = min(others[d])
        if first_run >= run:
            continue
        name = names.get((row, run))
        if not name or name[0] != (first_row, first_run):
            out.append((row, run, first_row, first_run))
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tsv")
    ap.add_argument("--golden", default=str(GOLDEN))
    args = ap.parse_args(argv)
    games = declared() + list(OTHERS)
    rows, missing = [], []
    for battery, k, row, run in games:
        t = take(run, args.golden)
        if t is None:
            missing.append((battery, row, run))
            continue
        rows.append((battery, k, row, run, t[0], t[1]))
    if not rows:
        print("twins: no declared take on disk", file=sys.stderr)
        return 2
    if args.tsv:
        with open(args.tsv, "w") as f:
            for battery, k, row, run, frames, d in rows:
                f.write(f"{battery}\t{row}\trun{run}\t{frames}\t{d}\n")
    grouped = groups([r[:4] + (r[5],) for r in rows])
    found = pairs(grouped)
    distinct = len({r[5] for r in rows})
    print(f"twins: {len(games)} declared games, {len(rows)} takes on disk, "
          f"{len(missing)} not; {distinct} distinct; {len(grouped)} groups of equal takes")
    for d, members in grouped.items():
        said = ", ".join(f"{b} row {row} run{run}" for b, _, row, run in members)
        frames = next(r[4] for r in rows if r[5] == d)
        print(f"  equal on every one of {frames} frames: {said}")
    for battery, row, run in missing:
        print(f"  no take on disk: {battery} row {row} run{run}")
    return verdict(found, named())


if __name__ == "__main__":
    sys.exit(main())
