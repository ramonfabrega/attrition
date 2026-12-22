#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""player_names.py — the name of each computer's seat, on every packet, beside the rule read.

    uv run tools/recomp/player_names.py <install> <frame-snapshot.bin>...

Item 5541 (`docs/CLIENT_INPUT.md` §117.6). `LeaderData::get_name@006daa70` is the
seat's `Player::name`, and a computer's is `Player::generate_name@006ee3c0`'s: of
its nation's `<LEADER>`s, the one at (the game's seed + the computers of that
nation in the seats before it) modulo their count. The packet's own name is held
to that; every seat that parts is printed, and the exit is 1 for any; a packet cut short is named and not read.

A reading instrument: nothing here is a source, and no packet enters the repository.
"""
import os
import re
import struct
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from right_drag import FLAGS_AT, PLAYERS_AT, PLAYER_SIZE, Seat  # noqa: E402

SEED, TRIBE, PLAY, NAME = 0xC + 4, 0x32, 0x36, 0x40  # `GameInfo::seed`; `struct Player`
SEATED, HUMAN = 1, 4


def leaders_of(install):
    """Each nation's `<LEADER>`s, by `rules.xml`'s `TRIBES` order."""
    def text(*p):
        with open(os.path.join(install, *p), encoding="utf-8", errors="replace") as f:
            return f.read()
    rules = text("Data", "rules.xml")
    files = re.findall(r"<FILE>\s*(.*?)\s*</FILE>", rules[rules.index("<TRIBES"):rules.index("</TRIBES>")])
    held = {}

    def of(tribe):
        if tribe not in held:
            m = re.search(r"<LEADERS>(.*?)</LEADERS>", text("tribes", files[tribe].lower()), re.S)
            held[tribe] = [n.strip() for n in re.findall(r"<LEADER>(.*?)</LEADER>", m.group(1), re.S)] if m else []
        return held[tribe]
    return of


def packet(job):
    install, path = job
    try:
        s, of = Seat(install, path, 0), leaders_of(install)
    except (struct.error, ValueError) as e:
        return f"{path}: {e}"
    seed = s.mem.u32(s.game + SEED)

    def string(a):
        data, _, off, n, flags = struct.unpack("<IHHHB", s.snap.read(a, 11))
        base = data if flags & 1 else s.mem.u32(data) if n else 0
        return s.snap.read(base + 2 * off, 2 * n).decode("utf-16-le") if n else ""

    at = [s.game + PLAYERS_AT + k * PLAYER_SIZE for k in range(8)]
    byte = lambda a: s.snap.read(a, 1)[0]  # noqa: E731
    seats = [(s.mem.u32(p + FLAGS_AT) & (SEATED | HUMAN), byte(p + TRIBE)) for p in at]
    out = []
    for k, (kind, tribe) in enumerate(seats):
        if kind == SEATED:
            before = seats[:byte(at[k] + PLAY)].count((SEATED, tribe))
            names = of(tribe)
            out.append((path, k, tribe, seed, before, string(at[k] + NAME), names[(seed + before) % len(names)]))
    return out


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    with ProcessPoolExecutor(4) as pool:
        got = list(pool.map(packet, [(argv[0], p) for p in argv[1:]]))
    torn = [g for g in got if isinstance(g, str)]
    rows = [r for g in got if not isinstance(g, str) for r in g]
    for t in torn:
        print("UNREAD", t, sep="\t")
    bad = [r for r in rows if r[5] != r[6]]
    for r in bad:
        print("PARTS", *r, sep="\t")
    print(f"{len(got) - len(torn)} packets read of {len(got)}, {len(rows)} computers' seats of {len({r[3] for r in rows})} seeds and "
          f"{len({r[2] for r in rows})} nations, {sum(r[4] > 0 for r in rows)} of them not their "
          f"nation's first; {len(bad)} part")
    return 1 if bad or not rows else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
