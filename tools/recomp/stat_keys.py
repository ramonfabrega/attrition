#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""The score list's ten keys and its two steps (items 5589 and 5620, CLIENT_INPUT §137.1).

    uv run --locked --project tools/emu python tools/recomp/stat_keys.py <install> <frame-snapshot.bin>

Alt shift 1 to 9 and 0 through the window's own handler (`window_keys.Original`), in a live game and a decided one,
the list shown and hidden before. A row is the key, `exec_keymap`'s entry, `Options::exec`'s option, and each write of
`stat_mode` and of `prefs & 4` in its order: the page written, and `shown` or `hidden`. Then F12 and shift F12 the same
way, from pages 0, 1 and 8.
"""
import struct
import sys

from box_walk import PREFS
from unicorn import UC_HOOK_MEM_WRITE
from window_keys import Original

STAT_MODE = PREFS + 0x10
ALT_SHIFT = 0x50000


def main(install, packet):
    original = Original(install, packet)
    s, wrote = original.s, []
    held = s.mem.u32(PREFS)

    def record(uc, access, address, size, value, data):
        wrote.append(str(value) if address == STAT_MODE else "shown" if value & 4 else "hidden")

    for at in (PREFS, STAT_MODE):
        original.rig.uc.hook_add(UC_HOOK_MEM_WRITE, record, begin=at, end=at)
    for decided in (0, 0x40):
        for shown in (4, 0):
            pokes = [(PREFS, struct.pack("<I", held & ~4 | shown)),
                     (s.semaphore, bytes([s.held_semaphore & ~0x40 | decided]))]
            print("decided" if decided else "live", "shown" if shown else "hidden", sep="\t")
            for key in "1234567890":
                # The pokes are writes of the host's, which no hook sees.
                wrote.clear()
                calls = original.press(ALT_SHIFT | ord(key), extra=pokes)[1]
                print(f"alt shift {key}", calls["entry"][0], calls["exec"][0], *wrote, sep="\t")
            for key, name in ((0x7B, "F12"), (0x1007B, "shift F12")):
                for page in (0, 1, 8):
                    wrote.clear()
                    calls = original.press(key, extra=[*pokes, (STAT_MODE, struct.pack("<I", page))])[1]
                    print(f"{name} from {page}", calls["entry"][0], calls["exec"][0], *wrote, sep="\t")


if __name__ == "__main__":
    main(*sys.argv[1:3])
