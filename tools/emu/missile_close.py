#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""missile_close.py — a spent missile's `Unit::close@0060ee50`, whole (item 5528).

    uv run tools/emu/missile_close.py <riseofnations.exe> <decomp/INDEX.tsv>

`Object::die(this, 0, -1, 0.0)` closes a missile that has fired. The unit holds
the executable's own `Unit::vftable`; its type's two asked slots (`is`,
`is_caravan`) answer 0 and every direct callee is stubbed at its own `ret`.
Each row prints the leader's `+0x93c` after the call and what `Leader::defeat`
was called with: a last counted unit of a leader with no city defeats it,
`(0, -1, 0)`, and a missile is a unit there as any other.
"""
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hooks import Harness, retimm  # noqa: E402

EXE, INDEX = sys.argv[1], sys.argv[2]
CLOSE, END = 0x60EE50, 0x60FC00
LEADERS, LEADER = 0xE3A390, 0x6EEC
UNIT_VTABLE = 0xB417D0
GAME, UNITS = 0xC061EC, 0xC0AEC0  # `GameAccess::game`; `units[who]`'s list, 0x1c a leader
TRACK, DEFEAT, OBJECT_CLOSE = 0x6E0DD0, 0x6ECB00, 0x647160
OBJDUMP = "/opt/homebrew/opt/llvm/bin/llvm-objdump"


def callees():
    text = subprocess.run(
        [OBJDUMP, "-d", "--no-show-raw-insn", f"--start-address={CLOSE:#x}", f"--stop-address={END:#x}", EXE],
        capture_output=True, text=True, check=True).stdout
    addrs = sorted({int(a, 16) for a in re.findall(r"calll\s+0x([0-9a-f]+)", text)})
    out = {}
    for a, rets in retimm(EXE, INDEX, addrs, OBJDUMP).items():
        n = max((int(r.split("$")[1], 16) for r in rets if "$" in r), default=0)
        out[a] = (f"{a:06x}", n // 4)
    return out


CALLEES = callees()


def close(label, active=1, cities=0, pop=1, decoy=0, who=1, flags2=0, semaphore=0):
    h = Harness(EXE, CALLEES)
    leader = LEADERS + who * LEADER
    for off, v in ((0, 3), (4, flags2), (8, who), (0x3F8, cities), (0x93C, active), (0x940, pop * active)):
        h.w32(leader + off, v)
    game = h.alloc(0x4000)
    h.w32(GAME, game)
    h.w8(game + 0x821, semaphore)
    ty = h.alloc(0x400)
    h.w32(ty, h.vtable({0x60: ("is", 2, 0), 0x130: ("is_caravan", 0, 0)}))
    h.w32(ty + 4, 0x139)  # V2ROCKET
    h.w32(ty + 0x218, 2)  # AIR
    h.w32(ty + 0x1E4, 0x800_0000)  # the missile bit
    h.w32(ty + 0x2F0, pop)
    u = h.alloc(0x200)
    h.w32(u, UNIT_VTABLE)
    h.w8(u + 8, 1)
    h.w8(u + 9, who)
    h.w16(u + 0xA, 0)
    h.w32(u + 0x18, ty)
    h.w32(u + 0x68, decoy)
    for off in (0x82, 0x84, 0x86, 0x8E, 0x90):
        h.w16(u + off, -1)
    slot = h.alloc(16)
    h.w32(slot, u)
    h.w32(UNITS + who * 0x1C, slot)
    h.call(CLOSE, (0, -1, 0), ecx=u)
    named = [(c[0], c[2]) for c in h.calls]
    print(f"{label:34} active {active} -> {h.r32(leader + 0x93C)}"
          f"  track {[a[1] for n, a in named if n == f'{TRACK:06x}']}"
          f"  defeat {[a for n, a in named if n == f'{DEFEAT:06x}']}"
          f"  closed {sum(n == f'{OBJECT_CLOSE:06x}' for n, _ in named)}")


close("the last unit, no city")
close("another unit stands", active=2)
close("a city stands", cities=1)
close("no population", pop=0)
close("a decoy, no unit counted", active=0, decoy=1)
close("a slot past the leaders", who=8)
close("semaphore[1] & 8", semaphore=8)
close("leader_flags2 & 1", flags2=1)
