#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""sweep_guy_move_trackless.py — `Guy::move@005d9240` on a crew figure with no track, under unicorn (item 5488,
hand-written on tools/emu/hooks.py), with the real `Guy::set_anim@005da300` run inside it.

    uv run tools/emu/sweep_guy_move_trackless.py <install>/riseofnations.exe

`__thiscall`, no argument. The figure is `who` 3's object 0, figure 1 (`+0xa2`), `track_dx/dy` 0. Off its `des` it
asks `set_anim(CHAR_WALK, 0, 1)`, whose walk arm picks the slot off the figure's own `avg_speed` (`+0x84`) over its
type's `+0x2c0`, before `LAB_005d96cb` writes `last_speed` (`+0x80`) and the tail folds the average. On its `des`,
its angle settled and its slot `CHAR_DEFAULT`, it writes a zero step and folds that. `vector_dist` and `set_anim`
run; the packet's two lookups (every slot present, eight frames each), the log and `Guy::set_new_location@005d86f0`
(its two coordinates recorded) are answered.
Row: `<x> <y> <des_x> <des_y> <avg> <base> <slot> -> 0 | <last'> <avg'> <slot'> <calls>`, a call `move:<x>/<y>`.
"""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from callfn import STACK_BASE, STACK_SIZE  # noqa: E402
from unicorn.x86_const import UC_X86_REG_ESP  # noqa: E402

ENTRY = 0x005D9240
UNITS_LISTS = 0x00C0AEC0  # `units.field_0x10`, a stride of 0x1c a leader
UNITTYPES, CONSTANTS, PIECES, STRINGS = 0x00C061FC, 0x00C061F0, 0x00C06214, 0x00C06378
WHO, TYPE = 3, 0x7F


def main(argv):
    from hooks import Harness
    h = Harness(argv[1], {0x005D86F0: ("move", 3), 0x00918BE0: ("animobj", 1), 0x00918C40: ("time", 1),
                          0x0043CE70: ("say", 5)})
    h.answers.update(animobj=1, time=8)
    uc = h.m.uc
    rng = random.Random(5488)
    guy, unit, ty = h.alloc(0x100), h.alloc(0x200), h.alloc(0x400)
    slots, types, table = h.alloc(0x10), h.alloc(0x800), h.alloc(0x20)
    h.w32(UNITS_LISTS + WHO * 0x1C, slots)
    h.w32(slots, unit)
    h.w32(unit + 0x18, ty)
    h.w16(unit + 0x82, -1)
    h.w32(types + 4 * TYPE, ty)
    h.w32(table + 0x10, types)
    h.w32(UNITTYPES, table)
    constants = h.alloc(0x10)
    h.w32(constants + 4, 1)  # `unit_move_speed`
    h.w32(CONSTANTS, constants)
    pieces, piece_list, piece, packet = h.alloc(0x800), h.alloc(0x10), h.alloc(0x100), h.alloc(0x40)
    h.w32(PIECES, pieces)
    h.w32(pieces + 0x728, piece_list)
    h.w32(piece_list, piece)
    h.w32(piece + 0x54, packet)  # no action ids: `end_time` is the missing slot's 3
    h.w32(STRINGS, h.alloc(0x20))
    for _ in range(600):
        x, y = rng.randrange(0x2000, 0x6000), rng.randrange(0x2000, 0x6000)
        still = rng.random() < 0.15
        reach = rng.choice((4, 40, 400))
        dx, dy = (0, 0) if still else (rng.randint(-reach, reach), rng.randint(-reach, reach))
        base = rng.randint(8, 40)
        near = rng.choice((base * 6 // 10, base * 11 // 10, base)) + rng.randint(-1, 1)
        avg = rng.choice((0, near, rng.randrange(80)))
        slot = 0 if (dx, dy) == (0, 0) else rng.choice((0, 7, 8, 9))
        uc.mem_write(guy, bytes(0x100))
        for off, v in ((0x8, TYPE), (0xC, x), (0x10, y), (0x5C, x + dx), (0x60, y + dy), (0x78, 8), (0x84, avg)):
            h.w32(guy + off, v)
        h.w8(guy + 0x9C, slot)
        h.w8(guy + 0x9D, 1)
        h.w8(guy + 0xA1, WHO)
        h.w8(guy + 0xA2, 1)
        h.w32(ty + 0x2C0, base)
        h.w32(ty + 0x304, 1)
        h.calls.clear()
        h.call(ENTRY, ecx=guy)
        assert uc.reg_read(UC_X86_REG_ESP) == STACK_BASE + STACK_SIZE - 0x100, "wrong pop"
        calls = ",".join(f"move:{a[0]}/{a[1]}" for name, _, a, _ in h.calls if name == "move") or "-"
        out = uc.mem_read(guy + 0x9C, 1)[0]
        print(f"{x} {y} {x + dx} {y + dy} {avg} {base} {slot} -> 0 | "
              f"{h.r32(guy + 0x80)} {h.r32(guy + 0x84)} {out} {calls}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
