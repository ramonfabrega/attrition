#!/usr/bin/env python3
"""map_pick.py — the original's left press on the minimap with a pick armed, on a packet.

    uv run tools/recomp/map_pick.py <install> <frame-snapshot.bin> <out.tsv> [--point X,Y] [--casters]

Item 5585's oracle (`docs/CLIENT_INPUT.md` §134). `WorldMap::on_left_down
@008c79b0` is run whole on `box_walk.Rig`'s one machine, from slot 1's seat,
with `Options::selecting_spot` (`+0x24`) set and `opt.option` (`+0x7c`) one of
the arms' or with nothing armed. `Options::picked_spot@00721c40` runs, as do
`Console::execute_at_cursor` and `find_target` under it. **Answered**:
`WorldMap::get_mouse_loc@008d26a0`, as `minimap_right.py` answers it (it writes
`--point`: which point a pixel names is §127's); `MessageWin::add_event`,
`WorldMap::update_world_map@008d2ba0`, each recorded;
the sound; `_Init_thread_notify`. `Options::reset@0072c040` and `picked_spot`
are recorded and run.

**The select box** (`+0x328`), what `find_target` searches, is the console's and
no handler of the minimap's writes it, so each arm runs with it `off`, out of
the view, and `on`, at a pixel `find_target` answers with a unit of slot 0's (`seen`: the
same, with the three `is_seen` bodies answering 1); then under shift (`s`) and
ctrl (`c`), and last the right release, `WorldMap::on_right_up@008c7050`
(`R-`; `L+` is the left press). Rows:

    frame  arm  members  event  keys  box  size  data  armed  moving_cam  capture  calls  stop

`armed` is `selecting_spot` after, `moving_cam` the map's word, `capture` who
holds `Window::mouse_capture` (0 nobody), `calls` the recorded calls in order. A reading instrument:
nothing here is a source, and neither the packet nor the TSV enters the
repository.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for d in ("", os.path.join("..", "render"), os.path.join("..", "emu")):
    sys.path.insert(0, os.path.join(HERE, d))
from box_walk import Rig  # noqa: E402
from minimap_right import GET_MOUSE_LOC, mouse_loc, worldmap_of  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_press import FIND_TARGET, IS_SEEN, LIFTS, SEARCH_ALL, UNITS_AND_BUILDINGS  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, RET, RETURNED, SELECT_X, SOUND_PLAY, SOUND_STUB, Seat, objects_of, pixel, signed  # noqa: E402

ON_LEFT_DOWN, ON_RIGHT_UP = 0x8C79B0, 0x8C7050
PATROL = 8
OPTIONS = 0xC06204
SELECTING, OPTION, OBJECT = 0x24, 0x7C, 0x80
MOVING_CAM, MOUSE_CAPTURE = 0x1320, 0xE334F4
RESET, PICKED_SPOT = 0x72C040, 0x721C40
STUBS = {0x7E9B70: ("add_event", 9), 0x8D2BA0: ("camera", 0)}
WHO = 1
OFF_VIEW = (-4000, -4000)
SEEN = bytes([0xB8, 1, 0, 0, 0, 0xC2, 0x08, 0x00])  # `mov eax, 1; ret 8`
# (arm, option, object, buildings, members): run1164's packet, slot 1: the
# Artillery 88, the plane 45, the Airport 2022 (`airstrike_keys.REACH`).
ARMS = [("none", None, 0, 0, [88]), ("attack_to", 10, 0, 0, [88]), ("move_to", 9, 0, 0, [88]),
        ("patrol", PATROL, 0, 0, [88]), ("attack_ground", 34, 0, 0, [88]), ("airstrike", 36, 0, 0, [88]),
        ("airstrike_plane", 36, 0, 0, [45]), ("gather", 51, 0, 1, [2022]), ("spell", 4, 0x284, 0, [88]),
        ("repair", 3, 0, 0, [1])]


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
    install, packet, out = argv[:3]
    point = tuple(int(v) for v in argv[argv.index("--point") + 1].split(",")) if "--point" in argv else (24990, 24845)
    s = Seat(install, packet, WHO)
    rig, calls = Rig(s), []
    options, this = s.mem.u32(OPTIONS), s.mem.u32(worldmap_of(install))

    def words(uc, n):
        return struct.unpack(f"<{n + 1}i", uc.mem_read(uc.reg_read(UC_X86_REG_ESP), 4 * n + 4))

    def answered(uc, at, _size, _):
        name, n = STUBS[at]
        back = words(uc, n)[0]
        calls.append(name)
        uc.reg_write(UC_X86_REG_EAX, 0)
        uc.reg_write(UC_X86_REG_ESP, uc.reg_read(UC_X86_REG_ESP) + 4 + 4 * n)
        uc.reg_write(UC_X86_REG_EIP, back & 0xFFFFFFFF)

    def seen(uc, at, _size, _):
        calls.append("reset" if at == RESET else f"picked_spot{words(uc, 4)[1:]}")

    for at in STUBS:
        rig.uc.hook_add(UC_HOOK_CODE, answered, begin=at, end=at)
    for at in (RESET, PICKED_SPOT):
        rig.uc.hook_add(UC_HOOK_CODE, seen, begin=at, end=at)
    calm = [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET)]
    word = s.console + 0x2EC  # the search writes the slot here

    def found(px, py, o):
        pokes = s.seat(WHO) + calm + [(s.console + SELECT_X, struct.pack("<iiii", px, py, px, py))]
        stop, raw = rig.run(FIND_TARGET, s.console, [word, SEARCH_ALL, UNITS_AND_BUILDINGS] + [0] * 6, pokes, (word, 4))
        return stop == RETURNED and (struct.unpack("<i", raw)[0], signed(rig.uc.reg_read(UC_X86_REG_EAX))) == (0, o)

    foe = next((o, (px, py - d)) for o in objects_of(s.mem, s.g["objects"], 0) if o[0] < 2000
               for px, py in [pixel(rig.m, o[3], o[4])] for d in LIFTS if found(px, py - d, o[0]))
    boxes = {"off": OFF_VIEW, "on": foe[1], "seen": foe[1]}
    print(f"point {point}; the foe 0/{foe[0][0]} type {foe[0][1]:#x} at {foe[0][3:5]}, pixel {foe[1]}")
    if "--casters" in argv:
        kinds = {o[1]: o[0] for o in objects_of(s.mem, s.g["objects"], WHO)}
        arms = [(f"spell {t:#x}", 4, 0x284, int(o >= 2000), [o]) for t, o in sorted(kinds.items())]
    else:
        arms = ARMS
    rows, bad = [], 0
    group = s.groups + WHO * GROUP_SIZE
    handlers = {"L+": ON_LEFT_DOWN, "R-": ON_RIGHT_UP}
    for arm, option, obj, b, members in arms:
        for ev, keys, box in (("L+", "", "off"), ("L+", "", "on"), ("L+", "", "seen"), ("L+", "s", "off"), ("L+", "c", "off"),
                              ("R-", "", "off")):
            calls.clear()
            pokes = s.seat(WHO) + [
                (group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([b, WHO])),
                (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
                (s.console + SELECT_X, struct.pack("<iiii", *boxes[box] * 2)),
                (options + SELECTING, struct.pack("<i", int(option is not None))),
                (options + OPTION, struct.pack("<ii", option or 0, obj)),
                (this + MOVING_CAM, struct.pack("<ii", 0, 0)), (MOUSE_CAPTURE, bytes(4)),
                (GET_MOUSE_LOC, mouse_loc(*point)), (s.package + 0x10, struct.pack("<h", 0))] + calm
            if box == "seen":
                pokes += [(va, SEEN) for va in IS_SEEN]
            stop, raw = rig.run(handlers[ev], this, [0, 0], pokes, [
                (s.package + 0x10, 128), (options + SELECTING, 4), (this + MOVING_CAM, 4), (MOUSE_CAPTURE, 4)], keys)
            size = struct.unpack("<h", raw[0][:2])[0]
            armed, moving, held = (struct.unpack("<I", r)[0] for r in raw[1:])
            bad += stop != RETURNED
            rows.append(f"{s.snap.frame}\t{arm}\t{','.join(map(str, members))}\t{ev}\t{keys or '-'}\t{box}\t{size}\t"
                        f"{raw[0][2:2 + max(size, 0)].hex()}\tarmed {armed}\tmoving {moving}\t"
                        f"{'held' if held == this else held}\t{' '.join(calls)}\t# {stop}")
            print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\tarm\tmembers\tevent\tkeys\tbox\tsize\tdata\tarmed\tmoving_cam\tcapture\tcalls\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
