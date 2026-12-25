#!/usr/bin/env python3
"""A building's two garrison cells, and what the order behind each empties, by the original's own functions on a packet.

    uv run --locked --project tools/emu python tools/recomp/eject_cells.py <install> <frame-snapshot.bin>

`BuildOut::make_options` on a finished building of slot 0, its type and what stands inside it poked, the
selection poked with it. One row a case: the building's type, what is inside, who is selected, and the cells of
options 30 (Back to Work) and 31 (Eject) as `(option, x, y)`. Then `Group::action_eject_all` on the capital, `Unit::come_out`
answered "refused" (its search does not end on a unit poked inside), so a row says who is asked out first and whether the
building's deferred bit (`+0x60 & 0x4000`) is set. CLIENT_INPUT section 131. Keep the output out of git.

With `--group` the rows are `SelectGroup::make_options`' instead, the cells the panel shows for two buildings selected (item
5650): each pair of types, what stands inside each, and the merged list's 30 and 31 after its purge.
"""
import struct
import sys

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ECX
from window_keys import Original, body, word

MAKE_OPTIONS, EJECT_ALL, COME_OUT = 0x629ED0, 0x710B40, 0x617C10
GROUP_OPTIONS, REBUILD = 0x716320, 0x90  # the group's returns at once where Options::rebuild is clear
REFUSED = b"\xb8\x01\0\0\0\xc2\x04\0"  # mov eax, 1; ret 4
TYPE, INSIDE, OWNER, COUNT, LIST = 0x18, 0x28, 0x3E, 0x20, 0x10
CITIZEN, SCHOLAR, MILITIA, SOLDIER = 0x32, 0x34, 0x42, 0x84
BUILDINGS = {
    "city": None, "farm": 0x1A1, "university": 0x1A4, "oilwell": 0x1A5, "barracks": 0x1AB, "stable": 0x1AC,
    "market": 0x1B4, "tower": 0x1B7, "stockade": 0x1B9, "fort": 0x1BB, "fortress": 0x1BD, "redoubt": 0x1BE,
    "airbase": 0x1BF, "silo": 0x208, "redfort": 0x216,
}
PAIRS = [("city", "city"), ("city", "tower"), ("tower", "city"), ("tower", "tower"), ("fort", "barracks"), ("farm", "farm"),
         ("farm", "tower"), ("market", "market"), ("market", "tower"), ("tower", "market"), ("tower", "airbase"),
         ("airbase", "tower"), ("silo", "tower")]
INSIDES = {"-": None, "citizen": CITIZEN, "militia": MILITIA, "scholar": SCHOLAR, "soldier": SOLDIER}


def short(v):
    return struct.pack("<h", v)


def main(install, packet, mode=""):
    r = Original(install, packet)
    m, opt = r.s.mem, r.options
    adds = m.u32(opt + LIST)
    first, other, a, b = (r.mine[o][2] for o in (2000, 2001, 1, 2))
    live = (r.s.semaphore, bytes([r.s.held_semaphore & ~0x56]))
    of = lambda at, ty: [(at + TYPE, word(m.u32(r.types + 4 * ty)))] if ty else []  # noqa: E731

    def hold(at, units):
        """The chain: the building names the first figure, each figure the next."""
        out = []
        for up, down in zip([at, *(r.mine[u][2] for u in units)], [*units, -1]):
            out += [(up + INSIDE, short(down)), (up + OWNER, b"\0")]
        return out

    def cells(extra, held, entry=(MAKE_OPTIONS, first, [])):
        pokes = r.base + body(r.group, held) + [live, (opt + 0x74, word(0)), (opt + COUNT, word(0)),
                                                (opt + REBUILD, word(1))] + extra
        stop, (n, rows) = r.rig.run(*entry, pokes, [(opt + COUNT, 4), (adds, 2000)])
        n = struct.unpack("<i", n)[0]
        rows = [struct.unpack_from("<i12xbb", rows, 20 * i) for i in range(min(n, 100))]
        return [x for x in rows if x[0] in (30, 31)], len(rows), stop

    if mode == "--group":
        city = r.mine[2000][1]
        for one, two in PAIRS:
            for x, y in (("-", "-"), ("citizen", "-"), ("-", "citizen"), ("soldier", "-"), ("-", "soldier"),
                         ("citizen", "citizen"), ("soldier", "citizen")):
                extra = of(first, BUILDINGS[one] or city) + of(other, BUILDINGS[two] or city) + of(a, INSIDES[x])
                extra += of(b, INSIDES[y]) + hold(first, [1] if INSIDES[x] else []) + hold(other, [2] if INSIDES[y] else [])
                got = cells(extra, (2000, 2001), (GROUP_OPTIONS, r.group, [0]))
                print("group", f"{one} {x}", f"{two} {y}", *got, sep="\t")
        return
    for name, ty in BUILDINGS.items():
        for inside, unit in INSIDES.items():
            extra = of(first, ty) + of(a, unit) + hold(first, [1] if unit else [])
            print(name, inside, "alone", *cells(extra, (2000,)), sep="\t")
    # The block's second way in: the building empty, another of the selection's holds.
    for name, unit in (("citizen", CITIZEN), ("soldier", SOLDIER)):
        for held in ((2000,), (2000, 2001)):
            got = cells(of(a, unit) + hold(first, []) + hold(other, [1]), held)
            print("city", "-", f"{name} in 2001, held {held}", *got, sep="\t")
    # The order: a soldier ahead of a Citizen in the chain.
    asked, number = [], {r.mine[u][2]: u for u in (1, 2)}
    r.rig.uc.hook_add(UC_HOOK_CODE, lambda uc, *_: asked.append(number.get(uc.reg_read(UC_X86_REG_ECX))),
                      begin=COME_OUT, end=COME_OUT)
    for back in (0, 1):
        for units in ((1,), (2,), (2, 1), (1, 2)):
            asked.clear()
            pokes = r.base + body(r.group, (2000,)) + of(a, CITIZEN) + of(b, SOLDIER) + hold(first, units) + [
                live, (COME_OUT, REFUSED), (first + 0x60, short(0))]
            stop, dumps = r.rig.run(EJECT_ALL, r.group, [back, -1, -1, -1], pokes, [(first + 0x60, 2)])
            print("order", back, units, f"asked {asked}", dumps[0].hex(), stop, sep="\t")


if __name__ == "__main__":
    main(*sys.argv[1:])
