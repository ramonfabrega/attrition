#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""option_grid.py — what every building, and a group of them, adds to the options' window.

    RON_OPTION_CASES=<new.inputs> zsh tools/check.sh test --release -p client --bins every_selection_of_buildings
    uv run --locked --project tools/emu python tools/recomp/option_grid.py <install> <frame-snapshot.bin> <new.inputs> <new.tsv>

Item 5696's oracle (`docs/CLIENT_INPUT.md` §158.4, §131.1): `BuildOut::make_options@00629ed0` whole for one building and
`SelectGroup::make_options@00716320` whole (its members' adds, `Options::add`'s merge, `Options::purge@0072bfd0`) for more, on
slot 1's buildings of run1164's packet given the types, with nothing queued in any of the slot's. An input line:

    age tribe had first last member member...

the state as `train_grid.py` takes it, or `own member...` for the packet's own, and a member `type:active:inside`, the type in hex, `inside` 0 for nobody, 1 a Citizen, 2 a soldier. A selection is a `#` line, the input as
posed, then a row an option left, in their order:

    option x y of disable count

A run that does not return is a row of option -1. A reading instrument: nothing here is a source.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import recall_keys as rk  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from train_grid import AGES, ENDING, HAD, MAKE_OPTIONS, MASK, OBS, QUEUED, SECRET, STARTING, TRIBE  # noqa: E402
from window_keys import Original, word  # noqa: E402

GROUP_OPTIONS = 0x716320
BODIES = (2013, 2012, 2019, 2017)
# `ObjectData`: the first inside (a building's) and the next (a unit's), and whose it is.
INSIDE, INSIDE_WHO = 0x28, 0x3E
CITIZEN, SOLDIER = 0x32, 0x8B
TECH_BYTES = 101


def main(argv):
    if len(argv) != 4:
        sys.exit(__doc__)
    install, packet, cases, out = argv
    r = Original(install, packet)
    s, m = r.s, r.s.mem
    opt, leader = r.options, r.leader + rk.LEADER_SIZE
    adds, group = m.u32(opt + 0x10), s.groups + GROUP_SIZE
    mine = rk.objects_of(m, s.g["objects"], 1)
    at = {o[0]: o[2] for o in mine}
    idle = [(o[2] + QUEUED, bytes(1)) for o in mine if o[0] >= 2000]
    live = (s.semaphore, bytes([s.held_semaphore & ~0x56]))
    units = {k: [(o[0], o[2]) for o in mine if o[0] < 2000 and o[1] == t] for k, t in ((1, CITIZEN), (2, SOLDIER))}
    own = (m.u32(m.u32(leader + SECRET) + AGES) ^ MASK, m.u32(leader + TRIBE),
           bytes(r.rig.uc.mem_read(leader + HAD, TECH_BYTES)).hex(), m.u32(s.game + STARTING) & 0xFF, m.u32(s.game + ENDING) & 0xFF)
    failed = 0
    with open(cases) as f, open(out, "x") as o:
        for line in f:
            if line.startswith("own "):
                (age, tribe, had, first, last), members = own, line.split()[1:]
            else:
                age, tribe, had, first, last, *members = line.split()
            left = {k: list(v) for k, v in units.items()}
            pokes = r.base + s.seat(1) + idle + [
                (group + 0xC, word(len(members))), (group + 0x49, bytes([1, 1])), live,
                (opt + 0x74, word(0)), (opt + 0x20, word(0)), (opt + 0x90, word(1)),
                (leader + TRIBE, word(int(tribe))), (leader + HAD, bytes.fromhex(had)),
                (m.u32(leader + SECRET) + AGES, word(int(age) ^ MASK)),
                (s.game + STARTING, bytes([int(first)])), (s.game + ENDING, bytes([int(last)]))]
            if not line.startswith("own "):
                pokes.append((leader + OBS, bytes(TECH_BYTES)))
            for i, (body, member) in enumerate(zip(BODIES, members, strict=False)):
                ty, active, inside = member.split(":")
                b = at[body]
                pokes += [(group + 0x8CC + 2 * i, struct.pack("<h", body)), (b + 0x18, word(m.u32(r.types + 4 * int(ty, 16)))),
                          (b + 8, word(m.u32(b + 8) & ~4 | 4 * int(active))), (b + INSIDE, struct.pack("<h", -1)), (b + INSIDE_WHO, b"\1")]
                if inside != "0":
                    held, u = left[int(inside)].pop(0)  # the first of the type, a squad's captain: a follower is nobody inside
                    pokes += [(b + INSIDE, struct.pack("<h", held)), (u + INSIDE, struct.pack("<h", -1)), (u + INSIDE_WHO, b"\1")]
            call = (MAKE_OPTIONS, at[BODIES[0]], []) if len(members) == 1 else (GROUP_OPTIONS, group, [0])
            stop, (n, rows) = r.rig.run(*call, pokes, [(opt + 0x20, 4), (adds, 2000)])
            print("#", age, tribe, had, first, last, *members, file=o)
            if stop != "stopped: the frame returned":
                failed += 1
                print("-1\t0\t0\t-1\t0\t0", file=o)
                print(line[:40], *members, stop)
                continue
            for i in range(struct.unpack("<i", n)[0]):
                option, of, count, disable, x, y = struct.unpack_from("<iiiibb", rows, 20 * i)
                print(option, x, y, of, disable, count, sep="\t", file=o)
    sys.exit(failed != 0)


if __name__ == "__main__":
    main(sys.argv[1:])
