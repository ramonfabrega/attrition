#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""group_names.py — a hot-key group's name and icon as the original writes them.

    uv run tools/recomp/group_names.py [--sweep RUN] <install> <out.tsv> <frame-snapshot.bin>...

Item 5604's oracle (`docs/CLIENT_INPUT.md` §137.4). `HotKeyGroupOut::update_name@007152f0` runs on each packet's kept
slots of the seat, and one row a slot is printed,

    run  held  key  buildings  members  city  stored name  stored icon  written name  written icon

`members` is a comma list of `type.captain.living[>type]`, the last a transport's passenger, or `type.city.living` in a
group of buildings, and `city` the name of the first member's city, empty for none and for one not in the game. With
`--sweep`, on that run's packet, a slot of the seat's own units whose type words are poked, so every arm is entered
whatever the packet holds:

    run  type  type  name  icon  age               one unit of each unit type, on key 1, and the type's slot `+0xec`
    run  mix   key  members  name  icon            groups of one to twelve, from a fixed seed, on all eighteen keys

A reading instrument: nothing here is a source, and no packet enters the repository.
"""
import multiprocessing
import os
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import score_list as sl  # noqa: E402
import stat_pages as sp  # noqa: E402
from box_walk import Rig  # noqa: E402
from resource_budget import fanout  # noqa: E402
from right_drag import Seat  # noqa: E402

UPDATE_NAME = 0x7152F0
NUM, BUILDINGS, WHO, LIST, VALID, NAME, ICON = 0xC, 0x49, 0x4A, 0x8CC, 0x9D8, 0x9E0, 0x9F4
UNIT_TYPES = range(0x32, 0x19E)
sl.column.SYMBOLS.update({"?types@@3VTypes@@A": "types", "?cities@@3VCities@@A": "cities"})


class Slots:
    def __init__(self, install, path):
        self.rig = Rig(Seat(install, path, 0))
        self.syms, self.mem = sl.symbols(install), self.rig.s.mem
        self.read = self.rig.s.snap.read
        self.seat = self.mem.u32(self.rig.s.console + 0x298)
        self.base = self.mem.u32(self.syms["hotkeys"] + 0x10)
        self.types = self.mem.u32(self.syms["types"] + 0x14)

    def s16(self, a):
        return struct.unpack("<h", self.read(a, 2))[0]

    def i32(self, a):
        return struct.unpack("<i", self.read(a, 4))[0]

    def objects(self, who):
        return self.mem.u32(self.syms["object_lists"] + 0x14 + who * 0x1C)

    def slot(self, key):
        return self.base + (self.seat * 18 + key) * sp.GROUP

    def written(self, g, pokes=()):
        """`[name, icon]`, read at the `ret 4`, before the machine is put back."""
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP
        uc, got, st = self.rig.uc, [], self.rig.step4
        esp = st.FRAME_STACK + st.FRAME_STACK_SIZE - 0x100

        def ret(uc, at, _size, _):
            if uc.reg_read(UC_X86_REG_ESP) == esp and bytes(uc.mem_read(at, 1)) == b"\xc2":
                got[:] = [sp.string(uc.mem_read, g + NAME), struct.unpack("<i", uc.mem_read(g + ICON, 4))[0]]

        hook = uc.hook_add(UC_HOOK_CODE, ret, begin=UPDATE_NAME, end=UPDATE_NAME + 0x1000)
        stop, _ = self.rig.run(UPDATE_NAME, g, [1], list(pokes), (g, 4))
        uc.hook_del(hook)
        if stop != sl.RETURNED or not got:
            raise ValueError(f"update_name: {stop}")
        return got

    def type_of(self, obj):
        return self.mem.u32(self.mem.u32(obj + 0x18) + 4)

    def member(self, who, o, building):
        obj = self.mem.u32(self.objects(who) + 4 * o)
        living = self.read(obj + 8, 1)[0] & 1
        if building:
            return f"{self.type_of(obj)}.{self.s16(obj + 0x72)}.{living}"
        down, inside = self.s16(obj + 0x28), ""
        if down >= 0:
            inside = f">{self.type_of(self.mem.u32(self.objects(self.read(obj + 0x3E, 1)[0]) + 4 * down))}"
        return f"{self.type_of(obj)}.{int(self.s16(obj + 0x8E) < 0)}.{living}{inside}"

    def held(self):
        for key in range(18):
            g = self.slot(key)
            num = self.i32(g + NUM)
            if not 0 < num <= 0x80:
                continue
            building, who = self.read(g + BUILDINGS, 1)[0], self.read(g + WHO, 1)[0]
            olist = [self.s16(g + LIST + 2 * k) for k in range(num)]
            city = ""
            if building:
                c = self.s16(self.mem.u32(self.objects(who) + 4 * olist[0]) + 0x72)
                if c >= 0:
                    at = self.mem.u32(self.mem.u32(self.syms["cities"] + 0x10 + who * 0x1C) + 4 * c)
                    city = sp.string(self.read, at + 0x90) if self.read(at + 4, 1)[0] & 1 else ""
            members = ",".join(self.member(who, o, building) for o in olist)
            yield ("held", key, building, members, city, sp.string(self.read, g + NAME), self.i32(g + ICON), *self.written(g))

    def sweep(self):
        from unicorn.x86_const import UC_X86_REG_EAX
        objs, own = self.objects(self.seat), []
        for o in range(400):
            obj = self.mem.u32(objs + 4 * o)
            if obj and self.read(obj + 8, 1)[0] & 1 and self.s16(obj + 0x8E) < 0 and self.type_of(obj) in UNIT_TYPES:
                own.append((o, obj))
        kind = {t: self.mem.u32(self.types + 4 * t) for t in UNIT_TYPES}

        def poked(key, members):
            g, free, olist = self.slot(key), iter(own), []
            pokes = [(g + VALID, bytes(4)), (g + BUILDINGS, b"\0"), (g + WHO, bytes([self.seat]))]
            for t, inside in members:
                o, obj = next(free)
                olist.append(o)
                down = -1
                if inside is not None:
                    down, held = next(free)
                    pokes.append((held + 0x18, struct.pack("<I", kind[inside])))
                pokes += [(obj + 0x18, struct.pack("<I", kind[t])), (obj + 0x28, struct.pack("<h", down)), (obj + 0x3E, bytes([self.seat]))]
            pokes += [(g + NUM, struct.pack("<I", len(olist))), (g + LIST, struct.pack(f"<{len(olist)}h", *olist))]
            return self.written(g, pokes)

        for t in UNIT_TYPES:
            # The table is the executable's, which no packet holds and the machine does.
            entry = struct.unpack("<I", self.rig.uc.mem_read(self.mem.u32(kind[t]) + 0xEC, 4))[0]
            stop, _ = self.rig.run(entry, kind[t], [], [], (kind[t], 4))
            age = self.rig.uc.reg_read(UC_X86_REG_EAX) if stop == sl.RETURNED else stop
            yield ("type", t, *poked(1, [(t, None)]), age)
        rng = random.Random(5604)
        ships = [t for t in UNIT_TYPES if self.mem.u32(kind[t] + 0x218) == 1]
        for n in range(900):
            few = rng.sample(ships if n % 5 == 0 else list(UNIT_TYPES), rng.randint(1, 4))
            members = [(rng.choice(few), rng.choice(UNIT_TYPES) if rng.random() < 0.2 else None) for _ in range(rng.randint(1, 12))]
            said = ",".join(f"{t}.1.1" + (f">{i}" if i is not None else "") for t, i in members)
            yield ("mix", n % 18, said, *poked(n % 18, members))


def packet(job):
    install, path, sweep = job
    run = path.split("/")[-3]
    try:
        s = Slots(install, path)
        return run, sl.RETURNED, list(s.held()) + (list(s.sweep()) if run == sweep else [])
    except (KeyError, ValueError, struct.error, StopIteration, RuntimeError) as e:
        return run, f"not read: {type(e).__name__} {e}", []


def main(argv):
    sweep = None
    if argv[:1] == ["--sweep"]:
        sweep, argv = argv[1], argv[2:]
    if len(argv) < 3:
        sys.exit(__doc__)
    bad = 0
    with open(argv[1], "w") as f, fanout(4, label="group_names", memory_mib_each=3072) as width, multiprocessing.Pool(width) as pool:
        for run, stop, out in pool.imap(packet, [(argv[0], p, sweep) for p in argv[2:]]):
            if stop != sl.RETURNED:
                bad += 1
                print(f"{run}: {stop}")
            for r in out:
                f.write("\t".join([run, *map(str, r)]) + "\n")
    print(f"{len(argv) - 2} packets, {bad} not read")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
