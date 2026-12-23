#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""The open market's buttons, pressed and darkened (item 5561, CLIENT_INPUT §135).

    uv run --locked --project tools/emu python tools/recomp/market_buttons.py <install> <frame-snapshot.bin>

The strip's word is poked 3, the market open. `press`: `IFaceResources::on_button_clicked@0081b570` on each
button under each modifier, `Options::exec`'s option and good, and the package it leaves. `lit`:
`update_visibility@0081ba60` with slot 0's stockpile poked, and what it leaves on each button: the good, whether
it shows, what `Window::set_enabled` was last given (- for never), and the price it writes (-1 for none).
"""
import struct
import sys

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ECX

import recall_keys as rk
from strip_keys import ADJUST_RECTS, FLAGS
from window_keys import Original, arguments, word

CLICKED, VISIBILITY = 0x81b570, 0x81ba60
BUTTONS, STRIDE, COUNT = 0x804, 0x3c4, 15  # IFaceResources::buttons, sizeof(IFaceButton); 3.. sell, 9.. buy
INDEX, SHOWN, PRICE = 0x358, 0x3bc, 0x3be
SET_ENABLED, HIDE = 0xa54110, 0xa54780
KEY = 0x8221  # LeaderDataEncrypt::bucket's, by TypeIndex, wealth 2


def main(install, packet):
    o = Original(install, packet)
    mem, seen = o.s.mem, []
    o.rig.uc.hook_add(UC_HOOK_CODE, lambda uc, *_: seen.append(uc.reg_read(UC_X86_REG_ECX)),
                      begin=ADJUST_RECTS, end=ADJUST_RECTS)
    o.press(rk.A | ord("R"))
    strip = seen[0]
    base = o.base + [(strip + FLAGS, b"\x03")]
    for i in range(3, COUNT):
        for mods in ("", "s", "a", "sa", "c"):
            o.calls = {}
            stop, (package,) = o.rig.run(CLICKED, strip, [i], base, [(o.s.package + 0x10, 0x40)], mods)
            n = struct.unpack_from("<H", package)[0]
            print("press", i, mods or "-", *o.calls["exec"][:2], package[2:2 + n].hex() or "-", stop, sep="\t")
    given = {}
    o.rig.uc.hook_add(UC_HOOK_CODE, lambda uc, *_: given.__setitem__(uc.reg_read(UC_X86_REG_ECX), arguments(uc, 1)[0]),
                      begin=SET_ENABLED, end=SET_ENABLED)
    data = mem.u32(o.leader + 0x6eb8)
    own = [mem.u32(data + 4 * g) ^ KEY for g in range(6)]
    print("stockpile", *own, sep="\t")

    def lit(name, stock):
        pokes = base + [(data, b"".join(word(v ^ KEY) for v in stock))]
        given.clear()
        stop, (raw,) = o.rig.run(VISIBILITY, strip, [], pokes, [(strip + BUTTONS, COUNT * STRIDE)])
        row = []
        for i in range(3, COUNT):
            at = i * STRIDE
            good, = struct.unpack_from("<i", raw, at + INDEX)
            shown, price = struct.unpack_from("<Hh", raw, at + SHOWN)
            row.append((good, shown & 1, given.get(strip + BUTTONS + at, "-"), price))
        print("lit", name, *row, stop, sep="\t")
        return row

    lit("own", own)
    lit("poor", [99] * 6)
    lit("hundred", [100] * 6)
    rich = [5000] * 6
    lit("rich", rich)
    for wealth in (89, 90, 97, 98):
        lit(f"wealth {wealth}", [*rich[:2], wealth, *rich[3:]])


if __name__ == "__main__":
    main(*sys.argv[1:3])
