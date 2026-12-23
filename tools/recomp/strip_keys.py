#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""The strip's three keys under each word of `IFaceResources::flags` (item 5560, CLIENT_INPUT §124.5).

    uv run --locked --project tools/emu python tools/recomp/strip_keys.py <install> <frame-snapshot.bin>

Alt M, alt E and alt R through the window's own handler (`window_keys.Original`), the word poked 0 to 7. A row is
the key, `exec_keymap`'s entry, `Options::exec`'s option, and the word `adjust_rects@00819a90` is entered with.
The run stops past it, in the renderer, which no packet holds.
"""
import struct
import sys

import recall_keys as rk
from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ECX
from window_keys import Original

ADJUST_RECTS = 0x819a90
FLAGS = 0x470  # IFaceResources::flags


def main(install, packet):
    original = Original(install, packet)
    seen = []

    def record(uc, address, size, data):
        this = uc.reg_read(UC_X86_REG_ECX)
        seen.append((this, uc.mem_read(this + FLAGS, 1)[0]))

    original.rig.uc.hook_add(UC_HOOK_CODE, record, begin=ADJUST_RECTS, end=ADJUST_RECTS)
    original.press(rk.A | ord("R"))
    strip = seen[0][0]
    print("the packet's word", original.s.mem.u32(strip + FLAGS) & 0xff)
    for key in "MER":
        words = []
        for word in range(8):
            seen.clear()
            calls = original.press(rk.A | ord(key), extra=[(strip + FLAGS, struct.pack("B", word))])[1]
            words.append(seen[0][1])
        print(f"alt {key}", calls["entry"][0], calls["exec"][0], *words, sep="\t")


if __name__ == "__main__":
    main(*sys.argv[1:3])
