#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""panel_keys.py — the original's panel keys on a packet: the reach and the arm.

    uv run tools/recomp/panel_keys.py <install> <frame-snapshot.bin> <out.tsv>

Item 5491's oracle (`docs/CLIENT_INPUT.md` §113): the thirteen keys whose panel
buttons the client already answers. Two probes on each of [`CASES`]'s selections
of run1164's packet, on `box_walk.py`'s one-load rig:

- **lookup**: `KeyMap::lookup@007d4780(0, key, 0)`, its answer the entry the
  original takes for the whole key in the standard panel (−1 for none);
- **exec**: `Options::exec@0072c4b0(option, -1, 0)`, the key's arm with its
  panel empty (`Options::num` 0, so no button's `disable` is read): the package
  it wrote, and `selecting_spot`, `mode` and `opt.option` after it; a rename's is `popup`, stopped at `Popup::init`;
- **button** (item 5506): the transport's exec again with that one button on the panel, its `disable` 0 and 1, a spot
  armed before it, so what a greyed button's key does is run.

    frame  who  case  probe  key-or-option  members  answer  size  data  stop

A reading instrument: nothing here is a source, and neither the packet nor the
TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from attack_ground_keys import EXEC, KEY_MAP, LOOKUP, OPTIONS  # noqa: E402
from box_walk import Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, RET, SOUND_PLAY, SOUND_STUB, Seat, objects_of  # noqa: E402

S, C, A = 0x10000, 0x20000, 0x40000
KEYS = {"ctrlDelete": C | 0x2E, "G": 0x47, "T": 0x54, "ctrlE": C | 0x45, "M": 0x4D, "A": 0x41, "H": 0x48,
        "R": 0x52, "Y": 0x59, "Z": 0x5A, "E": 0x45, "altZ": A | 0x5A, "B": 0x42}
OPTION = {"disband_all": 16, "garrison": 26, "transport": 14, "auto_explore": 33, "move_to": 9, "attack_to": 10,
          "halt": 25, "gather": 51, "all_clear": 29, "alarm": 28, "rename": 279, "alarm_peasant": 27, "build": 0}
# Slot 1's objects on the packet, `airstrike_keys.py`'s; the rest by type.
CASES = [("empty", 1, [], 0), ("citizen", 1, [1], 0), ("u88", 1, [88], 0), ("plane", 1, [45], 0),
         ("heli", 1, [156], 0), ("plane_heli", 1, [45, 156], 0), ("plane_u88", 1, [45, 88], 0),
         ("citizen_u88", 1, [1, 88], 0), ("airport", 1, [2022], 1), ("foreign", 0, [1], 0)]
BUILDINGS = {"city": (0x19E, 0x19F, 0x1A0), "farm": (0x1A1,), "barracks": (427,), "library": (435,)}
PANEL, NUM, SPOT, MODE, OPT = 0x10, 0x20, 0x24, 0x74, 0x7C
# The packet holds no cursor library and no message font. `Cursors::set@007d06e0(n)`
# and `MessageWin::add_instructions@007e9850(String)` are each a `ret` of their
# arguments; `Popup::init@007c1c10` is `ud2`, so a stop there is the popup reached.
CURSOR_SET, ADD_INSTRUCTIONS, POPUP_INIT = 0x7D06E0, 0x7E9850, 0x7C1C10
STUBS = [(CURSOR_SET, b"\xc2\x04\x00"), (ADD_INSTRUCTIONS, b"\xc2\x14\x00"), (POPUP_INIT, b"\x0f\x0b")]
POPUP = "Invalid instruction"


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    s = Seat(install, packet, 0)
    rig = Rig(s)
    options = s.mem.u32(symbol(install, OPTIONS))
    key_map = s.mem.u32(symbol(install, KEY_MAP))
    cases = list(CASES)
    mine = objects_of(s.mem, s.g["objects"], 1)
    held = {}
    for name, types in BUILDINGS.items():
        got = [o[0] for o in mine if o[1] in types]
        if got:
            held[name] = got[0]
            cases.append((name, 1, got[:1], 1))
    if {"city", "library"} <= set(held):
        cases.append(("city_library", 1, [held["city"], held["library"]], 1))
        cases.append(("city_airport", 1, [held["city"], 2022], 1))
    panel = rig.step4.FRAME_STACK + 0x100
    rows, bad = [], 0
    for name, who, members, b in cases:
        seat = 1 if name == "foreign" else who
        group = s.groups + seat * GROUP_SIZE
        pokes = s.seat(seat) + [
            (group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([b, who])),
            (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
            (SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET), (s.package + 0x10, struct.pack("<h", 0)),
            (options + NUM, struct.pack("<ii", 0, 0)), (options + MODE, struct.pack("<i", 0))] + STUBS
        pokes = [p for p in pokes if p[1]]
        ids = ",".join(map(str, members))

        def emit(probe, what, answer, size, data, stop):
            rows.append(f"{s.snap.frame}\t{seat}\t{name}\t{probe}\t{what}\t{ids}\t{answer}\t{size}\t{data}\t# {stop}")
            print(rows[-1], flush=True)

        for label, key in KEYS.items():
            from unicorn.x86_const import UC_X86_REG_EAX
            stop, _ = rig.run(LOOKUP, key_map, [0, key, 0], pokes, (options, 4))
            answer = rig.uc.reg_read(UC_X86_REG_EAX)
            bad += "returned" not in stop
            emit("lookup", label, answer - (answer >> 31 << 32), "", "", stop)
        for label, option in OPTION.items():
            args = (EXEC, options, [option, -1, 0], pokes)
            stop, raw = rig.run(*args, (s.package + 0x10, 0x100))
            _, state = rig.run(*args, (options, 0x90))
            size = struct.unpack("<h", raw[:2])[0]
            at = lambda o: struct.unpack_from("<i", state, o)[0]  # noqa: E731
            popup = POPUP in stop and label == "rename"
            bad += "returned" not in stop and not popup
            emit("exec", label, f"spot={at(SPOT)} mode={at(MODE)} opt={at(OPT)}{' popup' if popup else ''}", size, raw[2:2 + size].hex(), stop)
        for disable in (0, 1):
            one = [(panel, struct.pack("<5i", OPTION["transport"], -1, 0, disable, -1)),
                   (options + PANEL, struct.pack("<I", panel)), (options + NUM, struct.pack("<ii", 1, 1))]
            args = (EXEC, options, [OPTION["transport"], -1, 0], pokes + one)
            stop, raw = rig.run(*args, (s.package + 0x10, 0x100))
            _, state = rig.run(*args, (options, 0x90))
            size = struct.unpack("<h", raw[:2])[0]
            bad += "returned" not in stop
            emit("button", f"transport disable={disable}", f"spot={struct.unpack_from('<i', state, SPOT)[0]}", size,
                 raw[2:2 + size].hex(), stop)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tprobe\tkey\tmembers\tanswer\tsize\tdata\tstop\n" + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
