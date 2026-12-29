#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""unit_levels.py — each unit type's military level and age, by lobby, as the original caches them.

    uv run tools/recomp/unit_levels.py <install> <frame-snapshot.bin> <out.tsv>

Item 5728's oracle (`docs/RECGAME.md` §285). `Types::finalize_grafting@00669840`
writes `UnitTypeData::military_level` (`+0x2dc`) and `ObjectTypeData::age`
(`+0x278`) of every unit type in the game's lobby, and a recording's rules
section carries both words. It is run whole on a packet's state with four of
the lobby's bytes poked in `GameInfo` (`GAME_RULES` `+0x2a`,
`STARTING_TECHNOLOGY` `+0x34`, `STARTING_TECHNOLOGY2` `+0x35`,
`ENDING_TECHNOLOGY` `+0x36`) and both words poked to a mark first, so a type
it does not write shows the mark and not the packet's own lobby: a mark left
standing refuses the table. The types from `0x192` on keep theirs, so they are
not asked. Only the imports `step4.py` stubs are stubbed.

The lobbies: rules 0, 1, 9 and 11 at every start and every end not under it
(a start of 8, All Technologies, to 7), the second start 1; and rules 8,
Barbarians at the Gates, at every pair of starts, to 7 and to the first
start's own end. A row is

    rules  start  start2  end  type  level  age

The packet is any one of a game under way: run1962's stands for the kept
table. Never over a file.
"""
import os
import struct
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

FINALIZE_GRAFTING = 0x669840
GAME_INFO, UNIT_TYPES = 0xC061E8, 0xC0A274
LEVEL, AGE = 0x2DC, 0x278
TYPES = range(0x32, 0x192)
MARK = struct.pack("<i", -77)


def lobbies():
    out = []
    for rules in (0, 1, 9, 11):
        for start in range(9):
            for end in range(max(1, min(start, 7)), 8):
                out.append((rules, start, 1, end))
    for start in range(9):
        for second in range(9):
            for end in sorted({7, max(1, min(start, 7))}):
                out.append((8, start, second, end))
    return out


def main(argv):
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    install, packet, out = argv
    if os.path.exists(out):
        print(f"{out} stands", file=sys.stderr)
        return 2
    from box_walk import Rig
    from right_drag import Seat

    seat = Seat(install, packet, 0)
    rig = Rig(seat)
    info, units = seat.mem.u32(GAME_INFO), seat.mem.u32(UNIT_TYPES)
    at = [seat.mem.u32(units + 4 * t) for t in TYPES]
    marks = [(u + o, MARK) for u in at for o in (LEVEL, AGE)]
    rows = []
    for lobby in lobbies():
        rules, start, second, end = lobby
        pokes = [(info + 0x2A, bytes([rules])), (info + 0x34, bytes([start])),
                 (info + 0x35, bytes([second])), (info + 0x36, bytes([end]))]
        stop, raw = rig.run(FINALIZE_GRAFTING, 0, [], pokes + marks, [(u + o, 4) for u in at for o in (LEVEL, AGE)])
        if "returned" not in stop:
            print(f"{lobby}: {stop}", file=sys.stderr)
            return 1
        words = [struct.unpack("<i", w)[0] for w in raw]
        if MARK in raw:
            print(f"{lobby}: {raw.count(MARK)} words the original did not write", file=sys.stderr)
            return 1
        rows += ["\t".join(map(str, (*lobby, t, words[2 * i], words[2 * i + 1]))) for i, t in enumerate(TYPES)]
    with open(out, "x") as f:
        f.write("# rules\tstart\tstart2\tend\ttype\tlevel\tage\n" + "\n".join(rows) + "\n")
    print(f"{len(lobbies())} lobbies, {len(rows)} rows to {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
