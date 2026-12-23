#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""The minimap's follow let go off its quad, with the bar open or closed (item 5562, CLIENT_INPUT §124.6).

    uv run --locked --project tools/emu python tools/recomp/closed_follow.py <install> <frame-snapshot.bin> <X,Y on the map>

`mouse_capture.chain` on the packet's own `opened` (run1164's bar is open, run2883's closed). A row a chain, an event
each: the receiver, the holder after it (`m` the minimap, `c` the console, `-` none) and `moving_cam`. `H` is the hit
test a move runs. Exit 1 when a run did not return.
"""
import sys

import mouse_capture as mc
from right_drag import Seat

OFF = (900, 300)


def main(install, packet, at):
    on = tuple(map(int, at.split(",")))
    s, rig = Seat(install, packet, 1), mc.Rig(install, packet)
    press, let_go = ("L+", on), ("L-", OFF)
    off = (press, ("H", OFF), let_go)
    chains = {
        "let go on the quad": (press, ("H", on), ("L-", on)),
        "dragged off and back": (press, ("H", OFF), ("H", on), ("L-", on)),
        "let go off it": off,
        "then a click on the main view": off + (("L+", OFF), ("L-", OFF)),
        "then a click on the map": off + (("L+", on), ("L-", on)),
        "then a right click": off + (("R+", OFF), ("R-", OFF)),
        "a click whose press alone is off it": (press, let_go, ("L+", OFF), ("L-", on)),
    }
    bad = 0
    for name, events in chains.items():
        rows = mc.chain(rig, s, 0, 0, events, True)
        bad += any(r[8] != mc.RETURNED for r in rows)
        print(name, *(f"{r[0]} {r[2]}{r[3]}{r[9]}" for r in rows), *{r[8] for r in rows} - {mc.RETURNED}, sep="\t")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
