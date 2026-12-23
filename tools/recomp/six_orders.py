#!/usr/bin/env python3
"""Six orders of a person's, each from the original's own handler on a packet.

    uv run --locked --project tools/emu python tools/recomp/six_orders.py <install> <frame-snapshot.bin> [keys|...]

`window_keys.py`'s rig, slot 0 seated. One row a press: its name, the state,
the entry `KeyMap::lookup` found, the package's bytes, and how the run ended.
See CLIENT_INPUT §128. Keep the output out of git.
"""
import struct
import sys

import recall_keys as rk
from window_keys import Original, word

EJECT, SCRAMBLE, SPELL = 0x4A, 0x47, 0xDC
AIRBASE, TRANSPORTS = 0x1BF, (0x13E, 0x140)


def keys(r):
    m, s = r.s.mem, r.s
    theirs = {o[0]: o for o in rk.objects_of(m, s.g["objects"], 1)}
    ty = lambda at, t: (at + 24, word(m.u32(r.types + 4 * t)))  # noqa: E731
    unit = r.mine[1][2]
    base = [ty(r.mine[2001][2], AIRBASE)]
    foreign = [(r.group + 0x4A, b"\1")]
    ally = [(r.leader + a * rk.LEADER_SIZE + 0x74 + 4 * b, word(2)) for a, b in ((0, 1), (1, 0))]
    b1 = next(o for o in theirs if o >= 2000)
    cases = [
        ("units", (1, 2), []), ("none", (), []), ("building", (2000,), []), ("buildings", (2000, 2001), []),
        ("airbase", (2001,), base), ("airbase+capital", (2000, 2001), base),
        ("transport-13e", (1,), [ty(unit, TRANSPORTS[0])]), ("transport-140", (1,), [ty(unit, TRANSPORTS[1])]),
        ("unit-queue", (1,), [(unit + 0xA0, struct.pack("<h", 1))]),
        ("foreign-unit", (1,), foreign), ("foreign-building", (b1,), foreign),
        ("ally-building", (b1,), foreign + ally),
        ("unfinished", (2001,), [(r.mine[2001][2] + 8, bytes([m.u8(r.mine[2001][2] + 8) & ~0x20]))]),
    ]
    for name, held, extra in cases:
        for key, mods in ((EJECT, "-"), (EJECT, "s"), (SCRAMBLE, "-"), (SCRAMBLE, "s"),
                          (SPELL, "-"), (SPELL, "s"), (SPELL, "c"), (SPELL, "sc"), (SPELL, "a")):
            for state in ("live", "decided"):
                a = r.press(key | rk.MODS[mods], state, held, 0, extra)
                print(name, f"{key:#x}", mods, state, a[1].get("entry", (-2,))[0], a[7] or "-", a[-1], sep="\t")


def main(install, packet, what="keys"):
    {"keys": keys}[what](Original(install, packet))


if __name__ == "__main__":
    main(*sys.argv[1:])
