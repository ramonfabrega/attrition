#!/usr/bin/env python3
"""siege_attack.py — `Group::action_siege_attack` run whole on a packet's own group.

    uv run --locked --project tools/emu python tools/recomp/siege_attack.py <install> <frame-snapshot.bin> <group index> <out.tsv>

Item 5563's oracle (`docs/RECGAME.md` §214.7). The function is entered on the pool's own group, at the first building of
another player, and its two callees are read at their entry: `Group::action_attack` and `Group::action_guard`, each with
its group's members in order and its arguments. A row pokes the member list alone: the group as it stands, the same
reversed, its siege alone, and the rest alone. A run that did not return is counted and fails the tool.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from advance_keys import GROUP_STRIDE, group_list, symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from right_drag import SOUND_PLAY, SOUND_STUB, Seat, objects_of  # noqa: E402

ENTRY = 0x706FF0
CALLEES = {"attack": (0x712490, 5), "guard": (0x6FCD30, 4)}
SIEGE = range(0x109, 0x116)  # `TypeIndex` CATAPULT to BASILICACANNON
QUEUE_NEW = 2


def main(argv):
    if len(argv) != 4:
        sys.exit(__doc__)
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_ESP
    install, packet, index, out = argv[0], argv[1], int(argv[2]), argv[3]
    s = Seat(install, packet, 0)
    groups, objects = symbol(install, "?groups@@3VGroups@@A"), symbol(install, "?objects@@3VObjects@@A")
    this = s.mem.u32(groups + 0x10) + index * GROUP_STRIDE
    members, who = group_list(s, groups, index)
    types = {o: t for o, t, *_ in objects_of(s.mem, objects, who)}
    foe, target = next((w, o) for w in range(8) if w != who for o, *_ in objects_of(s.mem, objects, w) if o >= 2000)
    rig, calls = Rig(s), []

    def entered(name, words):
        def on(uc, *_):
            g, esp = uc.reg_read(UC_X86_REG_ECX), uc.reg_read(UC_X86_REG_ESP)
            n = struct.unpack("<i", uc.mem_read(g + 0xC, 4))[0]
            listed = struct.unpack(f"<{n}h", uc.mem_read(g + 0x8CC, 2 * n))
            args = struct.unpack(f"<{words}i", uc.mem_read(esp + 4, 4 * words))
            calls.append((name, "its own" if g == this else "the stack's", listed, args))
        return on

    for name, (va, words) in CALLEES.items():
        rig.uc.hook_add(UC_HOOK_CODE, entered(name, words), begin=va, end=va)
    siege = [m for m in members if types.get(m) in SIEGE]
    rest = [m for m in members if m not in siege]
    rows, bad = [f"# {packet.split('/')[-3]} group {index} of {who}: {len(siege)} siege, {len(rest)} other; at {foe}/{target}"], 0
    for case, listed in (("mixed", members), ("reversed", members[::-1]), ("siege", siege), ("rest", rest)):
        calls.clear()
        pokes = [(SOUND_PLAY, SOUND_STUB), (this + 0xC, struct.pack("<i", len(listed))),
                 (this + 0x8CC, struct.pack(f"<{len(listed)}h", *listed))]
        stop, _ = rig.run(ENTRY, this, [target, foe, QUEUE_NEW], pokes, (this, 4))
        bad += "returned" not in stop
        rows.append(f"{case}\t{','.join(map(str, listed))}\t# {stop}")
        rows += [f"\t{n}\t{whose}\t{','.join(map(str, m))}\t{a}" for n, whose, m, a in calls]
    print("\n".join(rows))
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
