#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""stat_pages.py — the score list's pages past 1 as the original writes them, on any packet.

    uv run tools/recomp/stat_pages.py [--seats] [--pages 2,3,4] <install> <out.tsv> <frame-snapshot.bin>...

Items 5601's and 5602's oracle (`docs/CLIENT_INPUT.md` §137.4, §137.6). `StatWin::on_redraw@007f0e70` runs whole on the
packet's own state as `score_list.py` runs it, with `stat_mode` poked to each page, 5, 6 and 7 unless named, and the list
shown. Nothing is drawn: each thing is printed where the original hands it on,

    run  page  line  flags  who  extra  text       the entries `setup_entries@007ed7b0` left, the first at the top
    run  page  text  x  y  string                  `Buffer::write_multi_font_raw_l`
    run  page  font  name                          the family each line asks
    run  page  spot  who  kind  left  top  right  bottom     `Spot::add`, in the window's own pixels
    run  page  icon  left  top  right  bottom  x  y          `IFaceRenderManager::add`: the crop, and its corner
    run  page  art   x  y  w  h  colour            `add_smooth`: the pointer's two halves, and the icon again

With `--seats` each page is written for every leader in the game, the console's `who` poked to it, and the run's column
reads `run1575/1` (item 5620).

and what the pages are written from:

    run  game    semaphore  team_style  seat
    run  leader  who  flags  team  met  colour  name  tribe  dip     as `score_list.py`'s
    run  slots   food  timber  wealth  knowledge  metal  oil         the seat's `gather_slots`
    run  group   key  num  living  valid  buildings  who  icon  name  leader  type's name    the seat's eighteen

The face is `score_list.py`'s: a character 8 px wide and a line 16 high, and the window 500 by 884.
A reading instrument: nothing here is a source, and no packet enters the repository.
"""
import multiprocessing
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import score_list as sl  # noqa: E402
from box_walk import PREFS, Rig  # noqa: E402
from resource_budget import fanout  # noqa: E402
from right_drag import Seat  # noqa: E402

PAGES = (5, 6, 7)
ENTRIES, FONT_GET, ADD = sl.STAT_WIN + 0x470, 0x522050, 0x51F440
GET_TEAM, FIND_LEADER = 0x6EC040, 0x70CCB0
SIZE, GROUP, SLOTS = 0x6EEC, 0x9FC, 0x8A4
# `String::char_to_wchar(ecx: to, edx: from)` asks kernel32, which no packet holds: a byte a character here.
WIDEN = {0xA17C30: bytes.fromhex("5331c00fb61c0266891c414085db75f3485bc3")}
sl.column.SYMBOLS.update({"?hotkey_groups@@3VHotKeyGroups@@A": "hotkeys", "?tribes@@3VTribes@@A": "tribes",
                          "?objects@@3VObjects@@A": "object_lists"})


def string(read, a):
    """The `String` at `a`: `read` is the packet's own, or the machine's while a page runs."""
    data, _, off, n, flags = struct.unpack("<IHHHB", bytes(read(a, 11)))
    base = data if flags & 1 else struct.unpack("<I", read(data, 4))[0] if n else 0
    return bytes(read(base + 2 * off, 2 * n)).decode("utf-16-le") if n else ""


def page(rig, mode, seat=None):
    """`(stop, [row])`: `on_redraw` run once at `mode`, the console on leader `seat` if one is named."""
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_READ_UNMAPPED
    from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_XMM2, UC_X86_REG_XMM3
    uc, out, pages = rig.uc, [], []

    def seen(uc, at, _size, _):
        esp = uc.reg_read(UC_X86_REG_ESP)
        a = struct.unpack("<8i", uc.mem_read(esp + 4, 32))
        if at == sl.RAW:
            out.append(("text", a[1], a[2], string(uc.mem_read, a[0])[:a[3]]))
        elif at == FONT_GET:
            out.append(("font", string(uc.mem_read, a[0])))
        elif at == sl.SPOT:
            out.append(("spot", a[0], a[1], a[2], a[3], a[2] + a[4], a[3] + a[5]))
        elif at == ADD:
            left, right, top, bottom = struct.unpack("<4h", uc.mem_read((a[0] & 0xFFFFFFFF) + 4, 8))
            out.append(("icon", left, top, right, bottom, a[1], a[2]))
        elif at == sl.ART:
            w, h = struct.unpack("<ff", uc.mem_read(esp + 8, 8))
            x, y = (struct.unpack("<f", struct.pack("<I", uc.reg_read(r) & 0xFFFFFFFF))[0] for r in (UC_X86_REG_XMM2, UC_X86_REG_XMM3))
            out.append(("art", *map(int, (x, y, w, h)), f"{a[3] & 0xFFFFFFFF:08x}"))

    def table(uc, _access, at, _size, _value, _):
        if at >> 12 in pages:
            return False
        pages.append(at >> 12)
        uc.mem_map(at & ~0xFFF, 0x1000)
        rig.write(at & ~0xFFF, struct.pack("<I", sl.HEIGHT) * 0x400)
        return True

    def entries(uc, *_):
        """At the loop: `setup_entries` has returned."""
        n, base = (struct.unpack("<I", uc.mem_read(ENTRIES + k, 4))[0] for k in (4, 0x10))
        for k in range(n):
            flags, who, extra = struct.unpack("<3i", uc.mem_read(base + k * 0x2C + 0x20, 12))
            out.append(("line", flags, who, extra, string(uc.mem_read, base + k * 0x2C)))

    first = [True]

    def once(uc, at, _size, _):
        if first[0]:
            first[0] = False
            entries(uc)

    hooks = [uc.hook_add(UC_HOOK_MEM_READ_UNMAPPED, table)]
    hooks.append(uc.hook_add(UC_HOOK_CODE, once, begin=FONT_GET, end=FONT_GET))
    hooks += [uc.hook_add(UC_HOOK_CODE, seen, begin=a, end=a) for a in (sl.RAW, FONT_GET, sl.SPOT, ADD, sl.ART)]
    prefs = rig.s.mem.u32(PREFS)
    pokes = list({**sl.RET, **WIDEN}.items()) + [(PREFS, struct.pack("<I", prefs | 4)), (sl.STAT_MODE, struct.pack("<I", mode))]
    if seat is not None:
        pokes.append((rig.s.console + 0x298, struct.pack("<I", seat)))
    stop, _ = rig.run(sl.ON_REDRAW, sl.STAT_WIN, [], pokes, (sl.STAT_WIN, 4))
    for h in hooks:
        uc.hook_del(h)
    return stop, out


def inputs(rig, syms):
    from unicorn.x86_const import UC_X86_REG_EAX
    s, mem = rig.s, rig.s.mem
    options, seat = s.game + 0xC + 0x18, mem.u32(s.console + 0x298)
    byte = lambda a: s.snap.read(a, 1)[0]  # noqa: E731

    def call(entry, this, *args):
        stop, _ = rig.run(entry, this, args, [], (sl.STAT_WIN, 4))
        if stop != sl.RETURNED:
            raise ValueError(f"{entry:08x}: {stop}")
        v = rig.uc.reg_read(UC_X86_REG_EAX)
        return v - (1 << 32) if v >> 31 else v

    named = {r[1]: r[15:] for r in sl.inputs(rig) if r[0] == "leader"}
    yield "game", s.held_semaphore, byte(options), seat
    leaders, tribes = mem.u32(rig.leaders), mem.u32(syms["tribes"] + 0x14)
    for who in range(8):
        p = leaders + who * SIZE
        if not mem.u32(p) & 1:
            continue
        yield ("leader", who, mem.u32(p), call(GET_TEAM, p), mem.u32(leaders + seat * SIZE + 0x94 + who * 4) & 1,
               byte(p + 0x6928), named[who][0], string(s.snap.read, tribes + 0x18 + mem.u32(p + 0xC) * 0x5F0), named[who][1])
    yield ("slots", *struct.unpack("<6i", s.snap.read(leaders + seat * SIZE + SLOTS, 24)))
    base = mem.u32(syms["hotkeys"] + 0x10)
    for key in range(18):
        g = base + (seat * 18 + key) * GROUP
        num, who = struct.unpack("<i", s.snap.read(g + 0xC, 4))[0], byte(g + 0x4A)
        objects = mem.u32(syms["object_lists"] + 0x14 + who * 0x1C)
        at = lambda k: mem.u32(objects + struct.unpack("<h", s.snap.read(g + 0x8CC + 2 * k, 2))[0] * 4)  # noqa: E731, B023
        living = sum(mem.u32(at(k) + 8) & 1 for k in range(max(num, 0)))
        lead, name = -1, ""
        if living == 1:
            lead = struct.unpack("<h", s.snap.read(g + 0x8CC, 2))[0] if byte(g + 0x49) else call(FIND_LEADER, g, 0)
            if lead >= 0:
                name = string(s.snap.read, mem.u32(mem.u32(objects + lead * 4) + 0x18) + 0x60)
        yield ("group", key, num, living, mem.u32(g + 0x9D8), byte(g + 0x49), who, struct.unpack("<i", s.snap.read(g + 0x9F4, 4))[0],
               string(s.snap.read, g + 0x9E0), lead, name)


def packet(job):
    install, path, modes, seats = job
    run = path.split("/")[-3]
    try:
        rig = Rig(Seat(install, path, 0))
        syms = sl.symbols(install)
        rig.leaders, rig.world = syms["leaders"], syms["world"]
        out, stops = [(run, *r) for r in inputs(rig, syms)], []
        for seat in [r[2] for r in out if r[1] == "leader"] if seats else [None]:
            for mode in modes:
                stop, rows = page(rig, mode, seat)
                stops.append(stop)
                out += [(run if seat is None else f"{run}/{seat}", mode, *r) for r in rows]
        return run, next((s for s in stops if s != sl.RETURNED), sl.RETURNED), out
    except (KeyError, ValueError, struct.error) as e:
        return run, f"not read: {type(e).__name__} {e}", []


def main(argv):
    modes, seats = PAGES, argv[:1] == ["--seats"]
    argv = argv[seats:]
    if argv[:1] == ["--pages"]:
        modes, argv = tuple(map(int, argv[1].split(","))), argv[2:]
    if len(argv) < 3:
        sys.exit(__doc__)
    bad = 0
    with open(argv[1], "w") as f, fanout(4, label="stat_pages", memory_mib_each=3072) as width, multiprocessing.Pool(width) as pool:
        for run, stop, out in pool.imap(packet, [(argv[0], p, modes, seats) for p in argv[2:]]):
            if stop != sl.RETURNED:
                bad += 1
                print(f"{run}: {stop}")
            for r in out:
                f.write("\t".join(map(str, r)) + "\n")
    print(f"{len(argv) - 2} packets, {bad} not read")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
