#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""pick_grid.py — what the options' window holds under an armed pick, and what its two cells do.

    uv run --locked --project tools/emu python tools/recomp/pick_grid.py <install> <frame-snapshot.bin> <new.tsv>

Item 5698's oracle (`docs/CLIENT_INPUT.md` §163), on slot 1's seat of run1164's packet. A `bar` row is
`SelectGroup::make_options@00716320` whole on a selection, with `Options::selecting_spot` and `opt.option` poked and the mode the
standard panel's (page -1) or a build page's:

    bar  selection  page  pick  adds    (pick -1: none armed; an add is option:x,y:type:disable)

and an `act` row `Options::exec@0072c4b0(option, -1, 0)` from the same state, what it left and the package it wrote:

    act  selection  page  pick  option  spot  mode  members  package

A reading instrument: nothing here is a source.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import recall_keys as rk  # noqa: E402
from panel_keys import ADD_INSTRUCTIONS, CURSOR_SET, EXEC, MODE, OPT, SPOT  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from train_grid import QUEUED  # noqa: E402
from window_keys import Original, word  # noqa: E402

GROUP_OPTIONS = 0x716320
INSIDE, INSIDE_WHO = 0x28, 0x3E
STANCE = 0x74  # `LeaderData`'s stance on each slot, 2 an ally
BODIES = (2013, 2012)
CITIZEN, SCOUT, SOLDIER = (0x32,), (0x3A, 0x3F), (0x8B,)
MOVE_TO, GARRISON, ATTACK_GROUND, GATHER, CLEAR_GATHER, CANCEL, PING = 9, 26, 34, 51, 52, 67, 86
BUILDINGS = {"barracks": (0x1AB, 1), "airbase": (0x1BF, 1), "dock": (0x1B0, 1), "city": (0x19E, 1), "market": (0x1B4, 1),
             "library": (0x1B3, 1), "silo": (0x208, 1), "site": (0x1AB, 0)}


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    r = Original(install, packet)
    r.calls = {}  # what its trace writes to; unread here
    s, m = r.s, r.s.mem
    opt, group = r.options, s.groups + GROUP_SIZE
    adds = m.u32(opt + 0x10)
    of = {w: rk.objects_of(m, s.g["objects"], w) for w in (0, 1)}
    at = {o[0]: o[2] for o in of[1]}
    first = lambda types: next(o[0] for o in of[1] if o[0] < 2000 and o[1] in types)  # noqa: E731
    citizen, scout, soldier = map(first, (CITIZEN, SCOUT, SOLDIER))
    theirs = next(o for o in of[0] if o[0] >= 2000)
    base = r.base + s.seat(1) + [(o[2] + QUEUED, bytes(1)) for o in of[1] if o[0] >= 2000] + [
        (s.semaphore, bytes([s.held_semaphore & ~0x56])), (CURSOR_SET, b"\xc2\x04\x00"), (ADD_INSTRUCTIONS, b"\xc2\x14\x00")]

    def held(members, who=1):
        return [(group + 0xC, word(len(members))), (group + 0x49, bytes([int(members[0] >= 2000), who])),
                (group + 0x8CC, b"".join(struct.pack("<h", o) for o in members))]

    def typed(body, ty, active):
        b = at[body]
        return [(b + 0x18, word(m.u32(r.types + 4 * ty))), (b + 8, word(m.u32(b + 8) & ~4 | 4 * active))]

    inside = [(theirs[2] + INSIDE, struct.pack("<h", soldier)), (theirs[2] + INSIDE_WHO, b"\1"),
              (at[soldier] + INSIDE, struct.pack("<h", -1)), (at[soldier] + INSIDE_WHO, b"\1")]
    stance = lambda v: [(r.leader + a * rk.LEADER_SIZE + STANCE + 4 * b, word(v)) for a, b in ((0, 1), (1, 0))]  # noqa: E731
    cases = {k: held(BODIES[:1]) + typed(BODIES[0], *v) for k, v in BUILDINGS.items()}
    cases["two_barracks"] = held(BODIES) + typed(BODIES[0], 0x1AB, 1) + typed(BODIES[1], 0x1AB, 1)
    cases["ally_s"] = held([theirs[0]], 0) + inside + stance(2)
    cases["enemy_s"] = held([theirs[0]], 0) + inside + stance(0)
    units = {"citizen": [citizen], "scout": [scout], "soldier": [soldier], "citizen_soldier": [citizen, soldier]}
    cases |= {k: held(v) for k, v in units.items()}
    failed = 0
    returned = "stopped: the frame returned"
    with open(out, "x") as o:
        def emit(*row):
            print(*row, sep="\t", file=o)
            print(*row, sep="  ")

        def state(name, page, pick):
            return base + cases[name] + [
                (opt + MODE, struct.pack("<ii", int(page >= 0), max(page, 0))), (opt + 0x20, word(0)), (opt + 0x90, word(1)),
                (opt + SPOT, word(int(pick >= 0))), (opt + OPT, word(max(pick, 0)))]

        for name in cases:
            unit = name in units
            picks = (-1, MOVE_TO, GARRISON, PING) if unit else (-1, ATTACK_GROUND, GATHER, PING)
            for page in ((-1, 0, 2) if name.startswith("citizen") else (-1,)):
                for pick in picks:
                    stop, (n, rows) = r.rig.run(GROUP_OPTIONS, group, [0], state(name, page, pick), [(opt + 0x20, 4), (adds, 2000)])
                    if stop != returned:
                        failed += 1
                        emit("bar", name, page, pick, stop)
                        continue
                    got = [struct.unpack_from("<iiiibb", rows, 20 * i) for i in range(struct.unpack("<i", n)[0])]
                    emit("bar", name, page, pick, " ".join(f"{a}:{x},{y}:{t}:{d}" for a, t, _, d, x, y in got) or "-")
        acts = [("barracks", -1, GATHER, CLEAR_GATHER), ("barracks", -1, -1, CLEAR_GATHER), ("two_barracks", -1, GATHER, CLEAR_GATHER)]
        acts += [(n, -1, p, CANCEL) for n in ("barracks", "city") for p in (GATHER, PING, -1)]
        acts += [("citizen", g, p, CANCEL) for g in (-1, 0) for p in (MOVE_TO, PING, -1)]
        for name, page, pick, option in acts:
            pokes = [*state(name, page, pick), (s.package + 0x10, bytes(2))]
            stop, (state_, num, package) = r.rig.run(EXEC, opt, [option, -1 & 0xFFFFFFFF, 0], pokes,
                                                     [(opt, 0x90), (group + 0xC, 4), (s.package + 0x10, 0x100)])
            failed += stop != returned
            size = struct.unpack_from("<h", package)[0]
            word_at = lambda a: struct.unpack_from("<i", state_, a)[0]  # noqa: E731, B023
            emit("act", name, page, pick, option, word_at(SPOT), word_at(MODE), struct.unpack("<i", num)[0],
                 package[2:2 + size].hex() or "-", *([] if stop == returned else [stop]))
    sys.exit(failed != 0)


if __name__ == "__main__":
    main(sys.argv[1:])
