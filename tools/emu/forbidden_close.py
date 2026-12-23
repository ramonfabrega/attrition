#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""forbidden_close.py — a Forbidden City that holds a city, closed (item 5549).

    uv run tools/emu/forbidden_close.py <riseofnations.exe> <decomp/INDEX.tsv>

`Build::close@00628980` entered on who 1's own Forbidden City, active, with
`Cities::close_city`, `City::close`, `Leader::lost_a_city`, `lost_capital`,
`defeat`, `defeat_by` and `LeaderData::find_capital` the executable's own and
every other callee stubbed at its `ret` (the pass of 2026-12-22's reader B
stubbed `close_city` too, so its run never entered `City::close`'s own
`lost_a_city`). Each row prints what `lost_a_city` and `lost_capital` were
asked, in order, with `city_num` at the call, and what who 1 holds after:
defeated, `defeat_type`, `defeated_by`, the capital clock's timer and modifier.
"""
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hooks import Harness, retimm  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.x86_const import UC_X86_REG_ESP  # noqa: E402

EXE, INDEX = sys.argv[1], sys.argv[2]
OBJDUMP = "/opt/homebrew/opt/llvm/bin/llvm-objdump"
CLOSE, LOST_CITY, LOST_CAPITAL = 0x628980, 0x6DC6D0, 0x6DC870
#: Run as they stand: `[start, end)`.
REAL = {CLOSE: 0x629740, 0x733310: 0x733380, 0x737550: 0x737990, LOST_CITY: 0x6DC870, LOST_CAPITAL: 0x6DCA90,
        0x6ECB00: 0x6ED100, 0x6D1C80: 0x6D20A0, 0x6EB930: 0x6EBA50}
LEADERS, LEADER, CITIES = 0xE3A390, 0x6EEC, 0xC09970
XOR = 0x63637
SEH_PROLOG = 0xA55F98


def callees():
    addrs = set()
    for start, end in REAL.items():
        text = subprocess.run(
            [OBJDUMP, "-d", "--no-show-raw-insn", f"--start-address={start:#x}", f"--stop-address={end:#x}", EXE],
            capture_output=True, text=True, check=True).stdout
        addrs |= {int(a, 16) for a in re.findall(r"calll\s+0x([0-9a-f]+)", text)}
    out = {}
    for a, rets in retimm(EXE, INDEX, sorted(addrs - set(REAL) - {SEH_PROLOG}), OBJDUMP).items():
        n = max((int(r.split("$")[1], 16) for r in rets if "$" in r), default=0)
        out[a] = (f"{a:06x}", n // 4)
    return out


CALLEES = callees()


def close(mode, slot, race, other, taken):
    """Who 1's Forbidden City in its city slot `slot`, of `race` (and founder);
    `other`: a city of who 1's own founding in the other slot; `taken`: who 0's
    one city is who 1's former capital."""
    h, who = Harness(EXE, CALLEES), 1
    game, world, objects, console, script, consts = (h.alloc(n) for n in (0x4000, 0x200, 0x400, 0x400, 0x400, 0x2000))
    for at, v in ((0xC061EC, game), (0xC061E8, game), (0xC06188, world), (0xC0618C, objects),
                  (0xC06210, console), (0xC0620C, script), (0xC061F0, consts), (0xC061E0, LEADERS),
                  (0xC061D4, CITIES - 0x10)):
        h.w32(at, v)
    h.w32(world, 20)
    h.w32(world + 0x78, 256)
    h.w32(world + 0x134, h.alloc(0x1C * 400))
    h.w32(console + 0x298, 7)
    thirds = h.alloc(1600)
    h.w32(0xCAE5FC, thirds)
    for n in range(400):
        h.w32(thirds + 4 * n, n // 3)
    h.w8(game + 0x37, mode)

    def city(owner, race, founder, building, index, was_capital=0):
        c = h.alloc(0x100)
        h.w16(c + 4, 1)
        h.w16(c + 6, index)
        h.w16(c + 8, building)
        h.w32(c + 0xC, 9600)
        h.w32(c + 0x10, 9600)
        for off, v in ((0x5E, owner), (0x5F, race), (0x60, founder), (0x68, was_capital)):
            h.w8(c + off, v)
        return c

    mine = [city(who, race, race, 2000, s) if s == slot else city(who, who, who, 2001, s)
            for s in (0, 1) if s == slot or other]
    held = {0: [city(0, 0, 0, 2000, 0, taken << who)], who: mine}
    for w, cs in held.items():
        p = LEADERS + w * LEADER
        for off, v in ((0, 3), (8, w), (0x10, -1), (0x3F8, len(cs)), (0x408, len(cs)), (0x41C, 0)):
            h.w32(p + off, v)
        arr = h.alloc(64)
        for i, c in enumerate(cs):
            h.w32(arr + 4 * i, c)
        h.w32(CITIES + w * 0x1C, arr)

    def filled(slots):
        v = h.vtable(slots)
        for off in range(0, 0x200, 4):
            if h.r32(v + off) == 0:
                h.w32(v + off, h.stub(f"slot {off:x}", 0, 0))
        return v

    def lineage(_, a):
        return int(a[0] == 0x213)

    ty, b = h.alloc(0x400), h.alloc(0x200)
    h.w32(ty, filled({0x60: ("is", 2, lineage), 0x1C: ("type is_wonder", 0, 1)}))
    h.w32(ty + 4, 0x213)
    types, of = h.alloc(0x40), h.alloc(4 * 0x340)
    h.w32(0xC061F8, types)
    h.w32(types + 0x10, of)
    h.w32(of + 4 * 0x213, ty)
    h.w32(b, filled({0xB8: ("build is", 2, lineage), 0x4C: ("is_active", 0, 1), 0xAC: ("self", 0, b),
                     0x2C: ("is_wonder", 0, 1)}))
    h.w32(b + 0x18, ty)
    h.w8(b + 8, 0x25)
    h.w8(b + 9, who)
    h.w16(b + 0xA, 2000)
    h.w16(b + 0x72, slot)
    for off in (0x74, 0x76, 0x78):
        h.w16(b + off, -1)
    h.w32(b + 0x10, 9600 ^ XOR)
    h.w32(b + 0x14, 9600 ^ XOR)
    objs = h.alloc(4 * 2002)
    h.w32(objs + 4 * 2000, b)
    h.w32(objs + 4 * 2001, b)
    h.w32(objects + 0x14 + who * 0x1C, objs)

    asked, p = [], LEADERS + who * LEADER

    def note(name, n):
        def hook(uc, _a, _s, _u):
            esp = uc.reg_read(UC_X86_REG_ESP)
            asked.append((name, *(h.r32(esp + 4 + 4 * i) for i in range(n)), "city_num", h.r32(p + 0x3F8)))
        return hook
    h.m.uc.hook_add(UC_HOOK_CODE, note("lost_a_city", 3), begin=LOST_CITY, end=LOST_CITY)
    h.m.uc.hook_add(UC_HOOK_CODE, note("lost_capital", 1), begin=LOST_CAPITAL, end=LOST_CAPITAL)
    h.call(CLOSE, (1, -1, 0), ecx=b, max_insns=2_000_000)
    fell = bool(h.r32(p) & 0x40)
    after = ((h.r32(p + 0x7DC), h.r32(p + 0x10)) if fell else None, h.r32(p + 0x418), h.r32(p + 0x41C))
    print(f"ELIMINATION {mode}, slot {slot}, race {race}, other {int(other)}, taken {int(taken)}: {after}  {asked}")


for case in ((3, 0, 1, True, False), (3, 0, 1, False, False), (3, 1, 1, True, False), (3, 0, 0, True, False),
             (3, 1, 0, True, False), (1, 0, 1, True, True), (0, 0, 1, True, True), (1, 0, 1, False, True)):
    close(*case)
