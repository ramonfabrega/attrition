#!/usr/bin/env python3
"""blip_pages.py — the blips the original's minimap lays under each page of the score list, on packets.

    uv run tools/recomp/blip_pages.py <install> <out.tsv> <frame-snapshot.bin>...

Item 5589's oracle (`docs/CLIENT_INPUT.md` §137.2). `WorldMap::render_blips@008cc700` runs whole as `blip_gate.py`
runs it, under `stat_mode` 0 to 8, under the game's own fog and under the reveal, and with `graphic_tick & 8` clear
and set. A row is a blip: run, page, reveal, phase, layer, x, y, fill, outline, size, shape. **And what the borders
are asked for**: `WorldMap::on_redraw@008c81f0` from its test of the page (8c8437) to its call of `render_borders
@008cc490`, under each page, the list shown and hidden: `run borders page shown argument`. Its head draws, on a
module no packet holds. A count by case is printed for one packet. A reading instrument: nothing here is a source.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import collections
import multiprocessing
import struct
import sys

import blip_gate as g
from box_walk import PREFS
from resource_budget import fanout

TICK_AT, STAT_MODE = 0x844, PREFS + 0x10  # `Game::graphic_tick`
PAGE_TEST, RENDER_BORDERS = 0x8C8437, 0x8CC490


def packet(job):
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EDI, UC_X86_REG_EIP, UC_X86_REG_ESP
    install, path = job
    run = path.split("/")[-3]
    try:
        s = g.Seat(install, path, 0)
        rig = g.Rig(s)
        this, scene = (s.mem.u32(g.symbol(install, n)) for n in (g.WORLDMAP, g.SCENE))
    except (KeyError, ValueError, struct.error) as e:
        return run, [f"not read: {e}"], []
    uc, laid, asked = rig.uc, [], []

    def on_add(uc, _at, _size, _):
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret, *a = struct.unpack("<10I", uc.mem_read(esp, 40))
        laid.append((a[7], a[0], a[1], f"{a[2]:08x}", f"{a[3]:08x}", a[4], a[6]))
        uc.reg_write(UC_X86_REG_ESP, esp + 40)
        uc.reg_write(UC_X86_REG_EIP, ret)

    def on_test(uc, _at, _size, _):
        uc.reg_write(UC_X86_REG_EDI, this)

    def on_borders(uc, _at, _size, _):
        asked.append(struct.unpack("<I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0])
        uc.emu_stop()

    for at, f in ((g.ADD_BLIP, on_add), (PAGE_TEST, on_test), (RENDER_BORDERS, on_borders)):
        uc.hook_add(UC_HOOK_CODE, f, begin=at, end=at)
    word = lambda v: struct.pack("<I", v)  # noqa: E731
    stops, out, held = set(), [], s.mem.u32(PREFS)
    for page in range(9):
        for reveal in (0, 2):
            for phase in (0, 8):
                laid.clear()
                pokes = s.seat(0) + [(scene + g.RECALC_MINIMAP, b"\x01"), (this + g.SURFACE_AT, bytes(4)),
                                     (STAT_MODE, word(page)), (s.game + TICK_AT, word(phase)),
                                     (s.semaphore, bytes([s.held_semaphore & ~0x42 | reveal]))]
                stops.add(rig.run(g.RENDER_BLIPS, this, [], pokes, (s.semaphore, 1))[0])
                out += [(run, page, reveal >> 1, phase >> 3, *r) for r in laid]
        for shown in (4, 0):
            asked.clear()
            rig.run(PAGE_TEST, this, [], [(STAT_MODE, word(page)), (PREFS, word(held & ~4 | shown))], (s.semaphore, 1))
            out.append((run, "borders", page, shown >> 2, *asked))
    return run, sorted(stops), out


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    jobs = [(argv[0], p) for p in argv[2:]]
    with open(argv[1], "w") as f, fanout(min(4, len(jobs)), label="blip_pages", memory_mib_each=3072) as width, \
            multiprocessing.Pool(width) as pool:
        for run, stops, out in pool.imap(packet, jobs):
            if stops != ["stopped: the frame returned"]:
                print(run, *stops, sep="\t")
            f.writelines("\t".join(map(str, r)) + "\n" for r in out)
            if len(jobs) == 1:
                by = collections.Counter((r[1], r[2], r[3], r[4], r[9], r[10]) for r in out if r[1] != "borders")
                for k in sorted(by):
                    print("page %d reveal %d phase %d layer %d size %d shape %d:" % k, by[k])
                print("borders", *("".join(map(str, r[2:])) for r in out if r[1] == "borders"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
