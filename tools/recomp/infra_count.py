#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""The infrastructure's six counts and six limits, on packets (item 5598, CLIENT_INPUT §139.1).

    uv run --locked --project tools/emu python tools/recomp/infra_count.py <install> <out.tsv> <frame-snapshot.bin>...

`IFaceResources::draw_infra_area@00818270` runs with the strip's word poked 6 and `get_who` answering each leader in
turn, its drawing returned at once, and leaves its walk on the strip. The limits are what `draw_infra@00817f30` reads:
`LeaderData +0x8a4`, a word a good, and `get_caravan_limit(1)@006dca50` for the wealth. A row is

    run leader held|walked count,most by TypeIndex: food timber wealth knowledge metal oil

`held` is the packet's own strip, the counts its last draw left and no limit: the photograph's, where the area stood open.
"""
import struct
import sys

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX

import recall_keys as rk
from strip_keys import ADJUST_RECTS, FLAGS
from window_keys import Original, word

AREA, INFRA, GET_WHO, CARAVAN_LIMIT = 0x818270, 0x817f30, 0x81a8b0, 0x6dca50
BORDER, VERT, HORIZ, SPOT_ADD = 0x51d260, 0x51d0d0, 0x51cf80, 0x526470
COUNTS, SLOTS, SPOTS = 0x47c, 0x8a4, 0x184
# farmers, woodchoppers, miners, scholars, drillers, caravans -> TypeIndex order
BY_TYPE = (0, 1, 5, 3, 2, 4)


def ret(n):
    return b"\xc2" + struct.pack("<H", n)


def main(install, out, *packets):
    rows = []
    for path in packets:
        run = path.split("/")[-3]
        o = Original(install, path)
        mem, seen = o.s.mem, []
        o.rig.uc.hook_add(UC_HOOK_CODE, lambda uc, *_: seen.append(uc.reg_read(UC_X86_REG_ECX)),
                          begin=ADJUST_RECTS, end=ADJUST_RECTS)
        o.press(rk.A | ord("R"))
        strip = seen[0]
        held = [mem.u32(strip + COUNTS + 4 * i) for i in BY_TYPE]
        rows.append((run, "-", "held", *held, f"flags {mem.u32(strip + FLAGS) & 0xff}"))
        base = o.base + [(strip + FLAGS, b"\x06"), (strip + SPOTS, word(0)), (o.scratch, bytes(8)),
                         (BORDER, ret(0x1c)), (VERT, ret(0x14)), (HORIZ, ret(0x14)),
                         (SPOT_ADD, ret(0x18)), (INFRA, ret(8))]
        for who in range(8):
            leader = o.leader + who * rk.LEADER_SIZE
            if not mem.u32(leader) & 1:
                continue
            # 0xff: a count the walk did not write is seen.
            pokes = [*base, (GET_WHO, b"\xb8" + word(who) + b"\xc3"), (strip + COUNTS, b"\xff" * 24)]
            stop, (raw,) = o.rig.run(AREA, strip, [o.scratch], pokes, [(strip + COUNTS, 24)])
            six = struct.unpack("<6i", raw)
            most = [mem.u32(leader + SLOTS + 4 * g) for g in range(6)]
            asked, _ = o.rig.run(CARAVAN_LIMIT, leader, [1], o.base, [])
            most[2] = o.rig.uc.reg_read(UC_X86_REG_EAX)
            rows.append((run, who, "walked", *(f"{six[i]},{m}" for i, m in zip(BY_TYPE, most)), stop, asked))
    text = "".join("\t".join(map(str, r)) + "\n" for r in rows)
    print(text, end="")
    with open(out, "w") as f:
        f.write(text)


if __name__ == "__main__":
    main(*sys.argv[1:])
