#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""assassin_seen.py — when a capital shows itself to the leader who hunts its owner, run by the original on a packet.

    uv run --locked --project tools/emu python tools/recomp/assassin_seen.py <install> <frame-snapshot.bin> <out.tsv>

Item 5606's second oracle (`docs/RECGAME.md` §243.2). `Build::process@0061edf0` is entered whole on each living leader's
capital (object flags `+8 & 0x20`, its city's `+4 & 0x10`), its `ever_seen` (`+0x62`) poked to the owner's own bit alone.
Every case is run at a frame on the capital's phase of 200 and one off it. The bends: `team_style` 1; the hunter's bit there
already; the city no capital. `Wall::update_local_seen@0063ed50`, the vslot `+0x164`, is counted. A row is

    case  phase  owner  hunter  ever_seen after  update_local_seen's calls   # stop
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from ally_orders import answer_strrchr  # noqa: E402
from advance_keys import symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from chat_send import LEADER_SIZE, LEADERS  # noqa: E402
from right_drag import SOUND_PLAY, SOUND_STUB, Seat  # noqa: E402

PROCESS, LOCAL_SEEN = 0x61EDF0, 0x63ED50
START_LIST, FRAME, TEAM_STYLE = 0x65C, 0x550, 0x24
OBJECTS, CITIES = 0xC0AB84, 0xC09970  # each leader's object and city lists, a leader each 0x1c
WALLS = 2000


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    from unicorn import UC_HOOK_CODE
    install, packet, out = argv
    s = Seat(install, packet, 0)
    import step4
    answer_strrchr(step4)
    rig, mem, calls = Rig(s), s.mem, []
    rig.uc.hook_add(UC_HOOK_CODE, lambda *_: calls.append(1), begin=LOCAL_SEEN, end=LOCAL_SEEN)
    leaders = mem.u32(symbol(install, LEADERS))
    living = [k for k in range(8) if mem.u32(leaders + k * LEADER_SIZE) & 3 == 3]
    ring = [w for w in (mem.u32(s.game + START_LIST + 4 * k) for k in range(8)) if w in living]
    frame = mem.u32(s.game + FRAME)
    rows = [f"# {packet.split('/')[-3]}: `Build::process@0061edf0` on each capital; tools/recomp/assassin_seen.py"]
    bad = 0
    for who in living:
        objects, cities = mem.u32(OBJECTS + 0x1C * who), mem.u32(CITIES + 0x1C * who)
        for o in range(WALLS, WALLS + 60):
            b = mem.u32(objects + 4 * o)
            c = mem.u32(b + 0x72) & 0xFFFF if b else 0xFFFF
            if not b or mem.u8(b + 8) & 0x25 != 0x25 or c & 0x8000:
                continue
            city = mem.u32(cities + 4 * c)
            if mem.u8(city + 4) & 0x10:
                break
        else:
            continue
        hunter = ring[ring.index(who) - 1]
        flags = mem.u8(city + 4)
        cases = [("assassin", 2, 1 << who, flags), ("style 1", 1, 1 << who, flags),
                 ("seen already", 2, 1 << who | 1 << hunter, flags), ("no capital", 2, 1 << who, flags & ~0x10)]
        for off in (0, 1, 77):
            at = frame - (frame + o) % 200 + off
            for name, style, seen, bits in cases:
                calls.clear()
                pokes = [(SOUND_PLAY, SOUND_STUB), (s.game + TEAM_STYLE, bytes([style])),
                         (s.game + FRAME, struct.pack("<I", at)), (b + 0x62, bytes([seen])), (city + 4, bytes([bits]))]
                stop, raw = rig.run(PROCESS, b, [], pokes, (b + 0x62, 1))
                bad += "returned" not in stop
                rows.append(f"{name}\t{off}\t{who}\t{hunter}\t{seen:02x}\t{raw[0]:02x}\t{len(calls)}\t# {stop}")
    print("\n".join(rows))
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
