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

With `--arms` the same function on what those pairs leave out (item 5655): a decoy inside, an unfinished building, and the
buildings of leader 1 with units of slot 0 inside, allied (`diplos` 2) both ways, one way or as the packet holds them.
"""
import struct
import sys

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ECX
from recall_keys import LEADER_SIZE, objects_of
from window_keys import Original, body, word

MAKE_OPTIONS, EJECT_ALL, COME_OUT = 0x629ED0, 0x710B40, 0x617C10
GROUP_OPTIONS, REBUILD = 0x716320, 0x90  # the group's returns at once where Options::rebuild is clear
REFUSED = b"\xb8\x01\0\0\0\xc2\x04\0"  # mov eax, 1; ret 4
TYPE, INSIDE, OWNER, COUNT, LIST = 0x18, 0x28, 0x3E, 0x20, 0x10
FLAGS, ACTIVE, MASKS = 0x08, 4, 0x68
DIPLOS, GROUP_WHO = 0x74, 0x4A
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

    if mode == "--arms":
        return arms(r, of, hold, cells)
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


def arms(r, of, hold, cells):
    """The rows of `--arms`: what is selected, what stands inside, the 30 and 31, the options laid."""
    m, (first, other, a, b) = r.s.mem, (r.mine[o][2] for o in (2000, 2001, 1, 2))
    unfinished = lambda at: [(at + FLAGS, word(m.u32(at + FLAGS) & ~ACTIVE))]  # noqa: E731
    group = lambda extra, held: cells(extra, held, (GROUP_OPTIONS, r.group, [0]))  # noqa: E731
    units = {"-": [], "soldier": of(a, SOLDIER), "citizen": of(a, CITIZEN)}
    units |= {f"decoy {n}": units[n] + [(a + MASKS, word(m.u32(a + MASKS) | 1))] for n in ("soldier", "citizen")}
    for one, two, x, y, sites in (
        ("tower", None, "decoy soldier", None, ""), ("tower", None, "decoy citizen", None, ""),
        ("tower", "tower", "decoy soldier", "-", ""), ("tower", "tower", "-", "decoy soldier", ""),
        ("tower", "tower", "decoy citizen", "-", ""), ("market", "tower", "decoy soldier", "-", ""),
        ("tower", "tower", "decoy soldier", "soldier", ""), ("tower", None, "soldier", None, "1"),
        ("market", None, "soldier", None, "1"), ("tower", "tower", "soldier", "-", "2"),
        ("tower", "tower", "-", "soldier", "1"), ("barracks", "farm", "soldier", "-", "2"),
        ("tower", "market", "soldier", "-", "2"), ("market", "tower", "soldier", "-", "2"),
        ("tower", "tower", "soldier", "-", "12"),
    ):
        extra = of(first, BUILDINGS[one]) + (of(other, BUILDINGS[two]) if two else [])
        # Both hold: the second's is unit 2, a soldier of its own.
        both = x != "-" and y not in (None, "-")
        extra += units[x if x != "-" else y] + (of(b, SOLDIER) if both else [])
        extra += hold(first, [1] if x != "-" else []) + hold(other, [2 if both else 1] if y not in (None, "-") else [])
        extra += (unfinished(first) if "1" in sites else []) + (unfinished(other) if "2" in sites else [])
        print("own", f"{one} {x}", f"{two} {y}" if two else "", f"unfinished {sites or '-'}",
              *group(extra, (2000, 2001) if two else (2000,)), sep="\t")
    their = {o[0]: o[2] for o in objects_of(m, r.s.g["objects"], 1)}
    (o1, one), (o2, two) = [(o, at) for o, at in their.items() if o >= 2000][:2]
    u = next(o for o in their if o < 2000)
    ours, theirs = r.leader, r.leader + LEADER_SIZE
    says = {"0>1": [(ours + DIPLOS + 4 * 1, word(2))], "1>0": [(theirs + DIPLOS, word(2))], "as held": []}
    says["allied"] = says["0>1"] + says["1>0"]

    def inside(at, unit, who):
        chain = [(at + INSIDE, short(unit[0] if unit else -1))]
        return chain + ([(at + OWNER, bytes([who])), (unit[1] + INSIDE, short(-1)), (unit[1] + OWNER, b"\0")] if unit else [])

    mine, second, foreign = (1, a), (2, b), (u, their[u])
    soldier, whose = of(a, SOLDIER) + of(b, SOLDIER), [(r.group + GROUP_WHO, b"\1")]
    for relation in ("allied", "0>1", "1>0", "as held"):
        for name in ("city", "tower", "barracks", "market", "airbase"):
            held = inside(one, mine, 0)
            for who, chain in (("my soldier", held), ("my citizen", held + of(a, CITIZEN)),
                               ("theirs", inside(one, foreign, 1)), ("-", inside(one, None, 0))):
                extra = of(one, BUILDINGS[name]) + says[relation] + soldier + chain + whose
                print("leader 1's", name, who, relation, *group(extra, (o1,)), sep="\t")
    towers = of(one, BUILDINGS["tower"]) + of(two, BUILDINGS["tower"]) + says["allied"] + soldier + whose
    decoy, first_in = units["decoy soldier"], inside(one, mine, 0)
    print("leader 1's", "tower", "my decoy", "allied", *group(towers + decoy + first_in, (o1,)), sep="\t")
    print("leader 1's", "tower, unfinished", "mine", "allied", *group(towers + first_in + unfinished(one), (o1,)), sep="\t")
    for who, chain in (("mine, -", first_in + inside(two, None, 0)), ("-, mine", inside(one, None, 0) + inside(two, mine, 0)),
                       ("mine, mine", first_in + inside(two, second, 0))):
        print("leader 1's", "tower, tower", who, "allied", *group(towers + chain, (o1, o2)), sep="\t")


if __name__ == "__main__":
    main(*sys.argv[1:])
