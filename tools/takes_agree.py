#!/usr/bin/env python3
"""takes_agree.py — do the original's own takes of one game agree?

    python3 tools/takes_agree.py <take> <take> [<take> …]
    python3 tools/takes_agree.py <take> <take> --through STATE
    python3 tools/takes_agree.py --of <take> [--root DIR …]
    python3 tools/takes_agree.py --census [--tsv OUT] [--root DIR …]

Every held-out score rests on one take of its game file. Two takes of one
file can part: run2353 and run2377 ran item 5145's row 130 on one line,
tracer source, defines and pool lane, and their units sums differ from
frame 4578 on, where run2359 and run2377 agree on all 23,156 shared sets
(items 5189 and 5191; DECISIONS 183 §2). A row whose print and score
disagree, or whose parting no reading explains, asks this before a reading.
Two lanes each wrote the comparison in a job directory (`cmpsums.py`,
`cmpsums3.py`); the pass of 2026-12-11 was the third use.

A take is a run's directory, a map directory under it, a `rontrace.log` or
its `.sums` file. The sums file is read (`tools/trace/sums.py`: 20 MB where
the log is 3 GB); a take with none is said and skipped, never read whole.

A **set** is four checksum records, parts 0 to 3, as
`crates/rondata/src/trace/checksums.rs` reads them; its frame is part 0's
word 7. The twelve state lines are compared, frame by frame, over the frames
both takes hold: the list of a frame's sets on each side. The three lines
that are not state (`rules`, `scenario_data`, `script_run_time`) are not
compared.

`--through STATE` asks whether the takes agree on every state to that one, a
pin's own number (state N is frame N - 1): 0 they do, 1 the first state they
part on, 2 one of them stops short of it or has no sums file. A window's sums
run from the start to its end frame, so a window beside a scored take answers.
`tools/brief.py` asks it of a row's leaf before the lane is seated.

`--of` compares one take with every other take on disk of the recording its
receipt names: what `tools/pass_takes.sh` asks of each take it files, so a
row's ranges take is a second witness of its sums take before an item is
written on either. A take with no other is said, exit 0.

`--census` groups every take under the roots by the SHA-256 of the
recording its receipt names and compares each group's takes with its first:
how often a take parts is a count of what is on disk, before any take is
booked to ask it. A take played from a lobby line carries no recording and
is in no group.

Exit 0: every pair compared agrees on every shared frame. 1: a pair parts.
2: usage, or nothing to compare.
"""
import argparse
import json
import struct
import sys
from pathlib import Path

K_CSUM = 13
LINES = ("units", "builds", "walls", "ammo", "deaths", "groups", "guys",
         "leaders", "cities", "items", "goods", "world")
ROOTS = ("~/ron-golden",)


def sums_file(take):
    """The sums file a take names, or None when it holds none."""
    p = Path(take).expanduser()
    if p.is_file():
        if p.name.endswith(".sums"):
            return p
        s = p.with_name(p.name + ".sums")
        return s if s.is_file() else None
    found = sorted(p.glob("rontrace.log.sums")) or sorted(p.glob("map-*/rontrace.log.sums"))
    return found[0] if found else None


def sets(path):
    """`{frame: [twelve words, …]}`: every whole set of the file, a frame's
    sets in the order written. A part out of order drops the set it began,
    as the Rust reader does."""
    return sets_of_bytes(Path(path).read_bytes())


def sets_of_bytes(data):
    out = {}
    parts = []
    for off in range(32, len(data) - 31, 32):
        if data[off] != K_CSUM or data[off + 1:off + 4] != b"\0\0\0":
            continue
        r = struct.unpack_from("<8I", data, off)
        part = r[1] & 0xff
        if part != len(parts) or (parts and parts[0][1] >> 8 != r[1] >> 8):
            parts = []
            if part != 0:
                continue
        parts.append(r)
        if len(parts) < 4:
            continue
        words = parts[0][3:7] + parts[1][2:7] + parts[2][2:7]
        frame = struct.unpack("<i", struct.pack("<I", parts[0][7]))[0]
        out.setdefault(frame, []).append(tuple(words[:12]))
        parts = []
    return out


def compare(a, b):
    """Two takes' sets over their shared frames: the count shared, the
    frames that differ, and for the first of them each differing line's two
    words (the last set of the frame on each side)."""
    shared = sorted(set(a) & set(b))
    differing = [f for f in shared if a[f] != b[f]]
    first = None
    if differing:
        f = differing[0]
        x, y = a[f][-1], b[f][-1]
        first = (f, [(LINES[i], x[i], y[i]) for i in range(12) if x[i] != y[i]],
                 (len(a[f]), len(b[f])))
    return {"shared": len(shared), "last": shared[-1] if shared else None,
            "differing": len(differing), "first": first}


def describe(name_a, name_b, c):
    head = f"{name_a} against {name_b}: {c['shared']} frames shared"
    if not c["shared"]:
        return head
    head += f", to {c['last']}"
    if not c["differing"]:
        return head + ": agree on every one"
    f, lines, counts = c["first"]
    said = ", ".join(f"{n} {x} against {y}" for n, x, y in lines) or \
        f"the sets' count, {counts[0]} against {counts[1]}"
    return head + f": PART on frame {f} ({said}); {c['differing']} frames differ"


def name_of(path):
    for part in Path(path).parts[::-1]:
        if part.startswith("run"):
            return part
    return str(path)


def receipts(roots, pattern="run*/receipt.json"):
    """`(run directory, recording sha, recording name)` for every receipt
    under the roots that names a recording."""
    for root in roots:
        for rec in sorted(Path(root).expanduser().glob(pattern)):
            try:
                entries = json.loads(rec.read_text())
            except (OSError, ValueError):
                continue
            if isinstance(entries, dict):
                entries = [entries]
            for e in entries:
                r = e.get("recording") if isinstance(e, dict) else None
                if isinstance(r, dict) and r.get("sha256"):
                    yield rec.parent, r["sha256"], Path(r.get("path", "?")).name
                    break


def of(take, roots, out=sys.stdout):
    """One take against every other take of its recording. 0 agree or
    alone, 1 a pair parts, 2 no receipt, recording or sums."""
    run = Path(take).expanduser()
    # A bare run name is a run under a root (item 5271: `--of run2480` from a
    # tree holding no such directory climbed to `/`, and `glob` refused the
    # pattern `/receipt.json` it was then handed).
    if not run.exists():
        under = [Path(r).expanduser() / take for r in roots]
        run = next((p for p in under if p.is_dir()), run)
    run = run.resolve()
    # A map directory keeps a receipt of its own; the run's is the take's.
    while run != run.parent and not (run.name.startswith("run") and (run / "receipt.json").is_file()):
        run = run.parent
    if run == run.parent:
        print(f"{take}: no receipt naming a recording at or above it, nor under a root", file=sys.stderr)
        return 2
    mine = [r for r in receipts([run.parent], pattern=run.name + "/receipt.json")]
    own = sums_file(run)
    if not mine or own is None:
        print(f"{take}: no receipt naming a recording, or no sums file", file=sys.stderr)
        return 2
    sha, rcx = mine[0][1], mine[0][2]
    base = sets(own)
    others = [r for r, s, _ in receipts(list(roots) + [run.parent]) if s == sha and r.resolve() != run]
    seen, code, compared = set(), 0, 0
    for other in others:
        s = sums_file(other)
        if other.resolve() in seen or s is None:
            continue
        seen.add(other.resolve())
        c = compare(base, sets(s))
        if not c["shared"]:
            continue
        compared += 1
        print(describe(run.name, other.name, c), file=out)
        if c["differing"]:
            code = 1
    if not compared:
        print(f"{run.name}: the only take on disk of {rcx}", file=out)
    return code


def under_root(take, roots):
    """The path a take names: itself, or a bare run name under a root."""
    p = Path(take).expanduser()
    return p if p.exists() else next((q for r in roots if (q := Path(r).expanduser() / take).is_dir()), p)


def through(a, b, state, roots=ROOTS):
    """Whether two takes agree on every state to `state`, itself in, a state
    being a pin's: state N is the sets of frame N - 1, state 0 the start's.
    `("agree", state)`; `("part", N)`, the first state they differ on;
    `("short", N)`, agreeing to N and one of them holding none past it (a
    window's sums run from the start to its end frame); `("missing", None)`
    where one has no sums file."""
    files = [sums_file(under_root(t, roots)) for t in (a, b)]
    if None in files:
        return "missing", None
    x, y = (sets(f) for f in files)
    for n in range(state + 1):
        if n - 1 not in x or n - 1 not in y:
            return "short", n - 1
        if x[n - 1] != y[n - 1]:
            return "part", n
    return "agree", state


SAID = {"agree": "agree through state {}", "part": "PART on state {}",
        "short": "agree, and hold no shared state past {}", "missing": "one has no sums file"}


def census(roots, out=sys.stdout):
    groups = {}
    for run, sha, rcx in receipts(roots):
        groups.setdefault(sha, (rcx, []))[1].append(run)
    rows = []
    no_sums = 0
    for sha, (rcx, runs) in sorted(groups.items(), key=lambda kv: kv[1][0]):
        if len(runs) < 2:
            continue
        held = []
        for run in runs:
            s = sums_file(run)
            if s is None:
                no_sums += 1
                continue
            held.append((run.name, sets(s)))
        if len(held) < 2:
            continue
        base_name, base = held[0]
        for other_name, other in held[1:]:
            c = compare(base, other)
            if c["shared"]:
                rows.append((rcx, base_name, other_name, c))
    parted = [r for r in rows if r[3]["differing"]]
    files = len({r[0] for r in rows})
    print(f"census: {len(rows)} pairs over {files} game files played more than once; "
          f"{len(rows) - len(parted)} agree on every shared frame, {len(parted)} part; "
          f"{no_sums} takes with no sums file skipped", file=out)
    for rcx, a, b, c in parted:
        print(f"  {rcx}: {describe(a, b, c)}", file=out)
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("takes", nargs="*")
    ap.add_argument("--census", action="store_true")
    ap.add_argument("--of", metavar="TAKE")
    ap.add_argument("--root", action="append")
    ap.add_argument("--through", type=int, metavar="STATE")
    ap.add_argument("--tsv")
    args = ap.parse_args(argv)
    if args.of:
        return of(args.of, args.root or ROOTS)
    if args.census:
        rows = census(args.root or ROOTS)
        if args.tsv:
            with open(args.tsv, "w") as f:
                for rcx, a, b, c in rows:
                    first = c["first"][0] if c["first"] else ""
                    lines = ",".join(n for n, _, _ in c["first"][1]) if c["first"] else ""
                    f.write(f"{rcx}\t{a}\t{b}\t{c['shared']}\t{c['last']}\t{c['differing']}\t{first}\t{lines}\n")
        if not rows:
            return 2
        return 1 if any(r[3]["differing"] for r in rows) else 0
    if args.through is not None and len(args.takes) > 1:
        code = 0
        for other in args.takes[1:]:
            verdict, n = through(args.takes[0], other, args.through, args.root or ROOTS)
            print(f"{args.takes[0]} against {other}: {SAID[verdict].format(n)}")
            code = max(code, {"agree": 0, "part": 1}.get(verdict, 2))
        return code
    if len(args.takes) < 2:
        ap.print_usage(sys.stderr)
        return 2
    held = []
    for take in args.takes:
        s = sums_file(take)
        if s is None:
            print(f"{take}: no sums file; `python3 tools/trace/sums.py <log>` writes one", file=sys.stderr)
            return 2
        held.append((name_of(s), sets(s)))
    code = 0
    base_name, base = held[0]
    for other_name, other in held[1:]:
        c = compare(base, other)
        print(describe(base_name, other_name, c))
        if c["differing"]:
            code = 1
    return code


if __name__ == "__main__":
    sys.exit(main())
