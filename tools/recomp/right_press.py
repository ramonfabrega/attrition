#!/usr/bin/env python3
"""right_press.py — the order the original's right press and picks give on what the seat has not seen, on a packet.

    uv run tools/recomp/right_press.py <install> <frame-snapshot.bin> <out.tsv> --who N --case NAME:B:ID[,ID...] [--case ...] [--modes 0,1,3] [--keep K] [--hide]

Item 5578's oracle (`docs/CLIENT_INPUT.md` §132). `Console::right_click@007c4e70`
runs `Console::execute_at_cursor@007c6630(0, 0)`; `Options::picked_spot@00721c40`
runs it with mode 1 for `OPTION_ATTACK_TO` and 3 for `OPTION_MOVE_TO`. It is run
whole, on `box_walk.Rig`'s one machine, from slot `--who`'s seat
(`right_drag.Seat.seat`), the select group poked to a `--case`'s members (`B` 1
for buildings), the select box (`+0x328`) at the target's pixel and
`drag_x2`/`drag_y2` (`+0x310`) at its position, once a sight:

- `reveal`: `gamec->semaphore[0]`'s `0x42` set to 2, the display reveal;
- `fog`: both bits clear;
- `beaten`: both clear and the seat's `Player::flags | 0x40`.

**The targets** are every object of another slot, each at a pixel first proved:
`Console::find_target@007cba20(SEARCH_ALL, 3)` under the reveal must name it at
its position's pixel (height 0) or at one of `LIFTS` above it. `seen` is the
object's own `is_seen` (vslot `+0x48`) of `(who, 0)` under the fog; `--keep K`
keeps the first K of each class (unit or building) and `seen`. `--hide` pokes the
three `is_seen` bodies (`UnitData`, `WallData`, `BuildData`) to answer 0, so an
object the packet shows stands for one the fog hides. Rows:

    frame  who  case  mode  target  type  seen  pixel  sight  found  size  data  stop

`found` is that search's answer under the row's sight, `data`
`command_manager.local_package`'s bytes, hex. A reading instrument: nothing
here is a source, and neither the packet nor the TSV enters the repository.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from box_walk import Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import (FLAGS_AT, INIT_THREAD_NOTIFY, PLAYER_SIZE, PLAYERS_AT, RET, RETURNED, SELECT_X, SOUND_PLAY,  # noqa: E402
                        SOUND_STUB, Seat, objects_of, pixel, signed)

EXECUTE_AT_CURSOR, FIND_TARGET = 0x7C6630, 0x7CBA20
SEARCH_ALL, UNITS_AND_BUILDINGS = 0, 3
DRAG_X2, DRAG_FORM = 0x310, 0x2E0
LIFTS = range(0, 121, 6)
# `is_seen(who, 0)`'s bodies (thiscall, two stack words) and `xor eax, eax; ret 8`.
IS_SEEN = (0x607A60, 0x642BD0, 0x62E1A0)
HIDDEN = bytes([0x31, 0xC0, 0xC2, 0x08, 0x00])
SIGHTS = ("reveal", "fog", "beaten")


def sight(s, who, name):
    """The seat's pokes under one of [`SIGHTS`]; a later poke of a word stands."""
    pokes = s.seat(who)
    pokes.append((s.semaphore, bytes([s.held_semaphore & ~0x42 | (2 if name == "reveal" else 0)])))
    if name == "beaten":
        at = s.game + PLAYERS_AT + who * PLAYER_SIZE + FLAGS_AT
        flags = struct.unpack("<H", next(v for a, v in pokes if a == at))[0]
        pokes.append((at, struct.pack("<H", flags | 0x40)))
    return pokes + [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET)]


def main(argv):
    if len(argv) < 3 or "--who" not in argv or "--case" not in argv:
        sys.exit(__doc__)
    from unicorn.x86_const import UC_X86_REG_EAX
    install, packet, out = argv[:3]

    def opts(name):
        return [argv[i + 1] for i, a in enumerate(argv) if a == name]
    who, keep = int(opts("--who")[0]), int((opts("--keep") or ["1000"])[0])
    modes = [int(m) for m in (opts("--modes") or ["0"])[0].split(",")]
    s = Seat(install, packet, who)
    rig = Rig(s)
    hide = [(va, HIDDEN) for va in IS_SEEN] if "--hide" in argv else []
    word = s.console + 0x2EC  # dragged_stamp: the search writes the slot here

    def box(px, py):
        return [(s.console + SELECT_X, struct.pack("<iiii", px, py, px, py))]

    def found(name, px, py):
        pokes = sight(s, who, name) + hide + box(px, py) + [(word, struct.pack("<i", -7))]
        stop, raw = rig.run(FIND_TARGET, s.console, [word, SEARCH_ALL, UNITS_AND_BUILDINGS] + [0] * 6, pokes, (word, 4))
        o = signed(rig.uc.reg_read(UC_X86_REG_EAX))
        return (struct.unpack("<i", raw)[0], o) if stop == RETURNED and o >= 0 else None if stop == RETURNED else stop

    targets, kept, unproved = [], {}, 0
    for w in (w for w in range(8) if w != who):
        for o, ttype, addr, x, y in objects_of(s.mem, s.g["objects"], w):
            px, py = pixel(rig.m, x, y)
            at = next((py - d for d in LIFTS if found("reveal", px, py - d) == (w, o)), None)
            if at is None:
                unproved += 1
                continue
            stop, _ = rig.run(s.mem.u32(s.mem.u32(addr) + 0x48), addr, [who, 0], sight(s, who, "fog") + hide, (word, 4))
            seen = rig.uc.reg_read(UC_X86_REG_EAX) if stop == RETURNED else stop
            k = (o >= 2000, seen)
            kept[k] = kept.get(k, 0) + 1
            if kept[k] <= keep:
                targets.append((w, o, ttype, x, y, px, at, seen))
    print(f"proved, by (building, seen): {kept}; {unproved} object(s) no pixel names")
    rows, bad = [], 0
    for case in opts("--case"):
        name, b, ids = case.split(":")
        ids = [int(i) for i in ids.split(",")]
        group = s.groups + who * GROUP_SIZE
        for mode in modes:
            for w, o, ttype, x, y, px, py, seen in targets:
                for g in SIGHTS:
                    pokes = sight(s, who, g) + hide + box(px, py) + [
                        (group + 0xC, struct.pack("<I", len(ids))), (group + 0x49, bytes([int(b), who])),
                        (group + 0x8CC, b"".join(struct.pack("<h", m) for m in ids)),
                        (s.console + DRAG_X2, struct.pack("<ii", x, y)),
                        (s.console + DRAG_FORM, struct.pack("<ii", 0, 50)), (s.package + 0x10, struct.pack("<h", 0))]
                    stop, raw = rig.run(EXECUTE_AT_CURSOR, s.console, [0, mode], pokes, (s.package + 0x10, 128))
                    size = struct.unpack("<h", raw[:2])[0] if stop == RETURNED else None
                    bad += size is None
                    f = found(g, px, py)
                    rows.append(f"{s.snap.frame}\t{who}\t{name}\t{mode}\t{w}/{o}\t{ttype:#x}\t{seen}\t{px},{py}\t{g}\t"
                                f"{'-' if f is None else '/'.join(map(str, f)) if isinstance(f, tuple) else f}\t{size}\t"
                                f"{raw[2:2 + max(size or 0, 0)].hex()}\t# {stop}")
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tmode\ttarget\ttype\tseen\tpixel\tsight\tfound\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print("\n".join(rows[:60]))
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
