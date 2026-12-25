#!/usr/bin/env python3
"""building_attack.py — `Group::action_attack` on a group of buildings, and the frame that reads what it wrote, on a packet.

    uv run --locked --project tools/emu python tools/recomp/building_attack.py <install> <frame-snapshot.bin> <out.tsv> --who N --list
    uv run --locked --project tools/emu python tools/recomp/building_attack.py <install> <frame-snapshot.bin> <out.tsv> --who N --group ID[,ID...] --target W/O [--target ...] [--diplo MINE,THEIRS] [--whole] [--arrows N] [--move W/O=DX,DY ...] [--frames K]

Item 5652's oracle (`docs/GROUPS.md` §10.1). `--list` prints `--who`'s buildings, and for each the other slots' objects
`ObjectData::is_in_range@00648d70` puts in its range. Otherwise the slot's select group is poked to the `--group` (its
`+0x49` 1), and `Group::action_attack@00712490(o, whom, 1, queue, 0)` run whole from that slot's seat, once a `queue`
(0, 1, 2); a row a member: `build_masks` (`+0x60`), `attack_ox` (`+0x7c`), `attack_whom` (`+0x81`) before and after.

Then the consumer: `Build::do_attack@006228f0` run whole on each member as marked, `recharging` (`+0x7a`) poked 0 so the
call is past its countdown, over `--frames` consecutive `game->frame` words, each call from the state the last one left in
those three fields and `+0x8`. `fired` is `Object::fire_ammo@0064c8b0`'s arguments, answered at its entry: no round is
made. The same frames run unmarked beside it. `--diplo` is `right_press.py`'s poke of `LeaderData::diplos` for the
target's slot. `--whole` clears the members' damage (`+0x24`): a building with no hits left fires at nothing. `--arrows N`
answers `BuildData::get_garrison_arrows@0062e3d0` N at its entry, a city's garrison where none is inside. `--move`
pokes an object's `x`/`y` to the first member's plus the offset, in world units; its cell's chain is not moved, so the
search (`Object::find_nearby_target`) does not find it there and `is_in_range` does. A reading instrument: neither
the packet nor the TSV enters the repository.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from box_walk import Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from recall_keys import LEADER_SIZE, LEADERS, symbol  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, MASK, RET, RETURNED, SOUND_PLAY, SOUND_STUB, Seat, objects_of, signed  # noqa: E402

ACTION_ATTACK, DO_ATTACK, FIRE_AMMO, IN_RANGE = 0x712490, 0x6228F0, 0x64C8B0, 0x648D70
ARROWS = 0x62E3D0
DIPLOS, FRAME_AT = 0x74, 0x550
SPAN = 0xDC


def fields(raw):
    """`(flags, build_masks, recharging, attack_ox, attack_whom)` of a building's bytes."""
    return (raw[8], struct.unpack_from("<H", raw, 0x60)[0], *struct.unpack_from("<hh", raw, 0x7A),
            struct.unpack_from("<b", raw, 0x81)[0])


def main(argv):
    if len(argv) < 3 or "--who" not in argv:
        sys.exit(__doc__)
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
    install, packet, out = argv[:3]

    def opts(name):
        return [argv[i + 1] for i, a in enumerate(argv) if a == name]
    who = int(opts("--who")[0])
    s = Seat(install, packet, who)
    rig = Rig(s)
    objects = {(w, o): (t, a) for w in range(8) for o, t, a, *_ in objects_of(s.mem, s.g["objects"], w)}
    base = s.seat(who) + [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET)]
    if opts("--diplo"):
        mine, theirs = (int(d) for d in opts("--diplo")[0].split(","))
        leaders = s.mem.u32(symbol(install, LEADERS))
        for v in {int(t.split("/")[0]) for t in opts("--target")}:
            for a, b, level in ((who, v, mine), (v, who, theirs)):
                base.append((leaders + a * LEADER_SIZE + DIPLOS + 4 * b, struct.pack("<i", level)))

    for word in opts("--move"):
        name, by = word.split("=")
        first = objects[who, int(opts("--group")[0].split(",")[0])][1]
        a = objects[tuple(int(x) for x in name.split("/"))][1]
        for at, d in zip((0x10, 0x14), by.split(",")):
            base.append((a + at, struct.pack("<I", ((s.mem.u32(first + at) ^ MASK) + int(d) & 0xFFFFFFFF) ^ MASK)))
    if opts("--arrows"):
        base.append((ARROWS, struct.pack("<BIB", 0xB8, int(opts("--arrows")[0]), 0xC3)))
    if "--whole" in argv:
        base += [(objects[who, int(i)][1] + 0x24, bytes(4)) for i in opts("--group")[0].split(",")]

    def close(a, b):
        """Within 40 tiles on each axis, which no type's range passes: `--list` asks the original of these alone."""
        return all(abs(signed(s.mem.u32(a + at) ^ MASK) - signed(s.mem.u32(b + at) ^ MASK)) <= 40 * 192 for at in (0x10, 0x14))

    def in_range(b, w, o):
        stop, _ = rig.run(IN_RANGE, b, [o, w, 0, 0], base, (b, 4))
        return rig.uc.reg_read(UC_X86_REG_EAX) if stop == RETURNED else stop

    def held(a):
        raw = bytearray(rig.uc.mem_read(a, SPAN))
        for at, v in base:
            if a <= at < a + SPAN:
                raw[at - a:at - a + len(v)] = v
        return bytes(raw)

    rows, bad = [], 0
    if "--list" in argv:
        for (w, o), (t, a) in sorted(objects.items()):
            if w != who or o < 2000 or not s.mem.u8(a + 8) & 4:
                continue
            attack = s.mem.u32(s.mem.u32(a + 0x18) + 0x1E8)
            near = [f"{v}/{p}({k:#x})" for (v, p), (k, b) in sorted(objects.items())
                    if attack and v != who and close(a, b) and in_range(a, v, p) == 1]
            print(f"{w}/{o}\t{t:#x}\tattack {attack}\t{fields(bytes(rig.uc.mem_read(a, SPAN)))}\t{' '.join(near)}")
        return 0

    fired = []

    def on_fire(uc, *_):
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret, o, w = struct.unpack("<Iii", uc.mem_read(esp, 12))
        fired.append(f"{w}/{o}")
        uc.reg_write(UC_X86_REG_ESP, esp + 12)
        uc.reg_write(UC_X86_REG_EIP, ret)

    rig.uc.hook_add(UC_HOOK_CODE, on_fire, None, FIRE_AMMO, FIRE_AMMO)
    ids = [int(i) for i in opts("--group")[0].split(",")]
    group = s.groups + who * GROUP_SIZE
    frames = int((opts("--frames") or ["34"])[0])
    for target in opts("--target"):
        w, o = (int(x) for x in target.split("/"))
        marked = {}
        for queue in (0, 1, 2):
            pokes = base + [(group + 0xC, struct.pack("<I", len(ids))), (group + 0x49, bytes([1, who])),
                            (group + 0x8CC, struct.pack(f"<{len(ids)}h", *ids))]
            addrs = [objects[who, i][1] for i in ids]
            stop, raw = rig.run(ACTION_ATTACK, group, [o, w, 1, queue, 0], pokes, [(a, SPAN) for a in addrs])
            bad += stop != RETURNED
            for i, a, after in zip(ids, addrs, raw):
                before = held(a)
                marked[i] = after
                parted = [hex(k) for k in range(SPAN) if before[k] != after[k]]
                rows.append(f"mark\t{target}\t{queue}\t{who}/{i}\t{fields(before)}\t{fields(after)}\t{','.join(parted)}\t# {stop}")
        for i in ids:
            a = objects[who, i][1]
            reach = in_range(a, w, o)
            for name in ("unmarked", "marked"):
                state = marked[i] if name == "marked" else held(a)
                line = []
                for k in range(frames):
                    fired.clear()
                    pokes = base + [(a, state), (a + 0x7A, bytes(2)), (s.game + FRAME_AT, struct.pack("<i", s.snap.frame + k))]
                    stop, state = rig.run(DO_ATTACK, a, [], pokes, (a, SPAN))
                    bad += stop != RETURNED
                    _, masks, _, ox, whom = fields(state)
                    word = f"{'!' if stop != RETURNED else ''}{masks & 4}:{whom}/{ox}:{'+'.join(fired) or '-'}"
                    if line and line[-1][0] == word:
                        line[-1][1] += 1
                    else:
                        line.append([word, 1])
                rows.append(f"do_attack\t{target}\tin range {reach}\t{who}/{i}\t{name}\t"
                            + " ".join(f"{x} x{n}" for x, n in line))
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print("\n".join(rows))
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
