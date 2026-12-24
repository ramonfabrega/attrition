#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""assassin_readers.py — the last four readers of a leader's target, each run by the original on a packet.

    uv run --locked --project tools/emu python tools/recomp/assassin_readers.py <install> <frame-snapshot.bin> <out.tsv> [reader ..]

Item 5607's oracle (`docs/RECGAME.md` §244). The readers, each whole and each under `team_style` 1 and 2:

    attrition   `Unit::process_attrition@005e11a0`, a unit of each domain, its cell's owner byte (`+0xf`) poked to each seat
    cost        `PathFinder::calc_cost@00684e50`, one world step of an army's, a worker's and nobody's walk, onto the same cells
    building    `Leader::produce_building@006e1400`, a Fort's walk, the runner-up bytes (`+0x10`) round its city poked to -2 .. 7
    damage      `ObjectData::get_damage@00644130`, a building and a land unit on another's ship and on its land unit

Every two leaders are poked to war. A row is `reader  case  style  who  other  target of who  target of other  the answer  # stop`.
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
from right_drag import SOUND_PLAY, SOUND_STUB, WHO_AT, Seat  # noqa: E402

ATTRITION, COST, BUILDING, DAMAGE = 0x5E11A0, 0x684E50, 0x6E1400, 0x644130
START_LIST, TEAM_STYLE = 0x65C, 0x24
WORLD, OBJECTS, CITIES = 0xC06188, 0xC0AB84, 0xC09970  # the lists a leader each 0x1c
XY, DIPLOS, WALLS, CELL = 0x63637, 0x74, 2000, 0x1C
MARKS = 0x400080
# `produce_building` at its owner test and past it: `ebx` the score, `[ebp-0x54]` the runner-up.
# The placing begins at `WALK_END`, and the run leaves there: it reads what no packet holds.
OWNER_TEST, SCORED, WALK_END, LEAVE = 0x6E2195, 0x6E21B7, 0x6E25DC, bytes([0xC9, 0xC2, 0xC, 0])
FORT = 0x1BB


def i32(v):
    return struct.pack("<i", v)


class Bench:
    def __init__(self, install, packet):
        self.s = s = Seat(install, packet, 0)
        import step4
        answer_strrchr(step4)
        self.rig, self.mem = Rig(s), s.mem
        m = self.mem
        self.leaders = m.u32(symbol(install, LEADERS))
        self.living = [k for k in range(8) if m.u32(self.leaders + k * LEADER_SIZE) & 3 == 3]
        self.ring = [w for w in (m.u32(s.game + START_LIST + 4 * k) for k in range(8)) if w in self.living]
        world = m.u32(WORLD)
        self.width, self.cells = m.u32(world), m.u32(world + 0x134)
        self.war = [(SOUND_PLAY, SOUND_STUB)]
        for a in self.living:
            self.war += [(self.leaders + a * LEADER_SIZE + DIPLOS + 4 * b, i32(0)) for b in self.living if b != a]
        self.rows, self.bad = [], 0

    def target(self, who):
        return self.ring[(self.ring.index(who) + 1) % len(self.ring)]

    def object(self, who, o):
        return self.mem.u32(self.mem.u32(OBJECTS + 0x1C * who) + 4 * o)

    def units(self, who):
        """`(o, address, its type's domain)` of `who`'s units on the map."""
        for o in range(1000):
            u = self.object(who, o)
            if u and self.mem.u8(u + 8) & 1 and self.mem.u8(u + 9) == who:
                yield o, u, self.mem.u32(self.mem.u32(u + 0x18) + 0x218)

    def at(self, obj):
        return self.mem.u32(obj + 0x10) ^ XY, self.mem.u32(obj + 0x14) ^ XY

    def cell(self, x, y):
        return self.cells + (y // 0x300 * self.width + x // 0x300) * CELL

    def style(self, n):
        return [(self.s.game + TEAM_STYLE, bytes([n]))]

    def row(self, reader, case, style, who, other, answer, stop):
        self.bad += "returned" not in stop
        theirs = self.target(other) if other in self.living else "-"
        self.rows.append(f"{reader}\t{case}\t{style}\t{who}\t{other}\t{self.target(who)}\t{theirs}\t{answer}\t# {stop}")


def attrition(b):
    names = {0: "land", 1: "sea", 2: "air"}
    for who in b.living:
        # The console's seat is told of it in words: the run is another's.
        seat = [(b.s.console + WHO_AT, i32(b.living[b.living.index(who) - 1]))]
        for domain, name in names.items():
            for o, u, d in b.units(who):
                if d != domain:
                    continue
                foe = next(k for k in b.living if k not in (who, b.target(who)))
                got = []
                for style in (1, 2):
                    for ground in b.living:
                        pokes = b.war + seat + b.style(style) + [(b.cell(*b.at(u)) + 0xF, bytes([ground]))]
                        stop, (masks, period) = b.rig.run(ATTRITION, u, [], pokes, [(u + 0x68, 4), (u + 0x9E, 2)])
                        mark = struct.unpack("<I", masks)[0] & MARKS
                        got.append((style, ground, mark, struct.unpack("<h", period)[0], stop))
                # An exempt type says nothing of the arm; a ship is always one.
                if domain != 1 and not any(g[1] == foe and g[2] for g in got):
                    continue
                for style, ground, mark, period, stop in got:
                    b.row("attrition", f"{name} {o} type {b.mem.u32(b.mem.u32(u + 0x18) + 4)}", style, who, ground,
                          f"mark {mark:06x} period {period}", stop)
                break


def eax(b):
    from unicorn.x86_const import UC_X86_REG_EAX
    return struct.unpack("<i", struct.pack("<I", b.rig.uc.reg_read(UC_X86_REG_EAX)))[0]


def cost(b):
    import step4
    # A `PathFinder` of our own at the foot of the run's stack: its unit, its goal, the army's and the worker's words.
    pf, flag = step4.FRAME_STACK + 0x1000, step4.FRAME_STACK + 0x2000
    for who in b.living[:2]:
        for o, u, d in b.units(who):
            x, y = (v // 0x300 * 0x300 + 0x180 for v in b.at(u))
            to = x + 0x300
            walk = [(pf, bytes(0x200)), (pf + 0x54, struct.pack("<Iii", u, to, y)), (flag, bytes(4))]
            b.rig.run(COST, pf, [x, y, to, y, 4, 0x300, 2, flag], walk, (flag, 1))
            if d == 0 and eax(b) != 0x7FFFFFFF:
                break
        for case, army, worker in (("army", 1, 0), ("worker", 0, 1), ("neither", 0, 0)):
            walk = [(pf, bytes(0x200)), (pf + 0x54, struct.pack("<Iii", u, to, y)), (pf + 0x70, i32(army)),
                    (pf + 0x78, i32(worker)), (flag, bytes(4))]
            for style in (1, 2):
                for ground in [-1, *b.living]:
                    pokes = b.war + b.style(style) + walk + [(b.cell(to, y) + 0xF, struct.pack("b", ground))]
                    stop, _ = b.rig.run(COST, pf, [x, y, to, y, 4, 0x300, 2, flag], pokes, (flag, 1))
                    b.row("cost", f"{case}, unit {o}", style, who, ground, eax(b), stop)


def damage(b):
    for who in b.living[:4]:
        # The hardest hitter on land: a blow of nothing doubles to nothing.
        land = max((u for _, u, d in b.units(who) if d == 0), key=lambda u: b.mem.u32(b.mem.u32(u + 0x18) + 0x1E4), default=None)
        built = next((w for w in (b.object(who, WALLS + k) for k in range(60)) if w and b.mem.u8(w + 8) & 5 == 5), None)
        for name, this in (("a land unit", land), ("a building", built)):
            for other in b.living:
                for domain, what in ((1, "ship"), (0, "land unit")):
                    hit = next(((o, u) for o, u, d in b.units(other) if d == domain), None)
                    if other == who or hit is None or this is None:
                        continue
                    o, u = hit
                    clear = [(u + 0x68, struct.pack("<I", b.mem.u32(u + 0x68) & ~0x400000))]
                    for style in (1, 2):
                        stop, _ = b.rig.run(DAMAGE, this, [o, other, 0, 0, 0, 0], b.war + b.style(style) + clear, (u, 4))
                        b.row("damage", f"{name} on a {what}", style, who, other, eax(b), stop)


def building(b):
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_EBX
    seen = []
    uc = b.rig.uc

    def before(uc, *_):
        seen.append([struct.unpack("<i", uc.mem_read(uc.reg_read(UC_X86_REG_EBP) - 0x54, 4))[0],
                     struct.unpack("<i", struct.pack("<I", uc.reg_read(UC_X86_REG_EBX)))[0], None])

    def after(uc, *_):
        seen[-1][2] = struct.unpack("<i", struct.pack("<I", uc.reg_read(UC_X86_REG_EBX)))[0]

    uc.hook_add(UC_HOOK_CODE, before, begin=OWNER_TEST, end=OWNER_TEST)
    uc.hook_add(UC_HOOK_CODE, after, begin=SCORED, end=SCORED)
    for who in b.living[:2]:
        cities = b.mem.u32(CITIES + 0x1C * who)
        near = next(o for o in range(WALLS, WALLS + 60) if (w := b.object(who, o)) and b.mem.u8(w + 8) & 0x25 == 0x25
                    and not b.mem.u32(w + 0x72) & 0x8000)
        w = b.object(who, near)
        x, y = b.at(w)
        # Each cell round the city, its runner-up in turn from -2 up.
        ring = [(b.cell(x + dx * 0x300, y + dy * 0x300) + 0x10, struct.pack("b", (dx * 3 + dy) % 10 - 2))
                for dx in range(-9, 10) for dy in range(-9, 10)]
        for style in (1, 2):
            seen.clear()
            stop, _ = b.rig.run(BUILDING, b.leaders + who * LEADER_SIZE, [FORT, near, b.mem.u32(b.mem.u32(cities) + 8)],
                                b.war + b.style(style) + ring + [(WALK_END, LEAVE)], (b.leaders, 4))
            by = {}
            for second, held, scored in seen:
                if held > 0 and scored is not None:
                    by.setdefault(second, set()).add(scored / held if scored > held else -(held // scored if scored else 0))
            for second in sorted(by):
                b.row("building", f"Fort, {len(seen)} cells", style, who, second, sorted(by[second]), stop)
            if not by:
                b.row("building", "Fort, no cell", style, who, who, "-", stop)


READERS = {"attrition": attrition, "cost": cost, "building": building, "damage": damage}


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out, *which = argv
    b = Bench(install, packet)
    for name in which or READERS:
        READERS[name](b)
    head = f"# {packet.split('/')[-3]}, the start's ring of the living {b.ring}; tools/recomp/assassin_readers.py"
    with open(out, "w") as f:
        f.write("\n".join([head, *b.rows]) + "\n")
    print(head)
    print("\n".join(b.rows))
    print(f"{len(b.rows)} rows, {b.bad} run(s) that did not return")
    return 1 if b.bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
