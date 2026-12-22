#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""recall_keys.py — the original's hot-key group keys on a packet.

    uv run tools/recomp/recall_keys.py <install> <frame-snapshot.bin> <out.tsv>

Item 5507's oracle (`docs/CLIENT_INPUT.md` §116): `Console::on_key_down@
007cc210(key)` run whole on `box_walk.py`'s one-load rig, for the digits and F1
to F8. The seat is slot 1's, poked the game's one human (`leader_flags & 4`),
in a lobby's own game: `semaphore[0]`'s playback (`0x10`), multiplayer (4) and
reveal (`0x42`) bits cleared. The hot-key slot the key names is poked into the
packet's `HotKeyGroups`, and so are the select group and the camera, except in
the `own` rows, whose slots are the packet's.

    case key mods slot held camera | owner members camera zoom pan package slot-after sounds stop

`slot` is `-` (empty), `o,o,..` or `screen`; `camera` the camera's offset from
the slot's own `GroupData::get_loc`, as `x+dx`, or `pan` with `panning` 1;
`sounds` each `SoundGlobal::play`'s number and `sel` for `selection_sound`. A
first block, `map`, is every key and modifier `KeyMap::lookup@007d4780` takes
before the handler's hot-key arm, by selection. A reading instrument: nothing
here is a source.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from attack_ground_keys import KEY_MAP, LOOKUP, OPTIONS  # noqa: E402
from box_walk import RET4, SELECTION_SOUND, SOUND_GLOBAL_PLAY, Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from panel_keys import MODE, NUM, SPOT, STUBS  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, RET, SOUND_PLAY, SOUND_STUB, Seat, objects_of  # noqa: E402

ON_KEY_DOWN, ADD_MESSAGE = 0x7CC210, "?add_message@MessageWin@@QAEXABVString@@VCoord@@1HAAVColor@@HHHPAVTextBubble@@H@Z"
# `Camera::update_transforms@008430a0`, the camera's vslot `+8` under `set_loc`:
# renderer state (a D3D resource the packet does not hold).
UPDATE_TRANSFORMS = 0x8430A0
# The arm that moves the console's seat names its source file to the log:
# `String::String(const char *)@00a1d660` reaches the host's kernel32, so it, its
# `close` and `Log::say` are each a return of their arguments.
STRING_NEW, STRING_CLOSE = 0xA1D660, 0xA1CF40
LOG_SAY = "?say@Log@@UAEXABVString@@0HHHHHHHH@Z"
HOT, HOT_SIZE = "?hotkey_groups@@3VHotKeyGroups@@A", 0x9FC
CAMERA, LEADERS = "?camera@MiscAccess@@2AAVCamera@@A", "?leadersc@GameAccessConst@@2ABVLeaders@@B"
LEADER_SIZE, DRAGGING, WHO = 0x6EEC, 0x2DC, 1
ZOOM, PAN, LOC = 0x294, 0x2A0, 0x304
S, C, A = 0x10000, 0x20000, 0x40000
MODS = {"-": 0, "s": S, "c": C, "sc": S | C, "a": A, "sa": S | A, "ca": C | A, "sca": S | C | A}
KEYS = {**{str(d): 0x30 + d for d in range(10)}, **{f"F{n}": 0x6F + n for n in range(1, 9)}}
SCREEN = (20000, 30000, 5)


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ESP
    s = Seat(install, packet, WHO)
    rig, m = Rig(s), s.mem
    options, key_map = m.u32(symbol(install, OPTIONS)), m.u32(symbol(install, KEY_MAP))
    camera, hot = m.u32(symbol(install, CAMERA)), m.u32(symbol(install, HOT) + 0x10)
    leaders = m.u32(symbol(install, LEADERS))
    group = s.groups + WHO * GROUP_SIZE
    mine = {o[0]: o for o in objects_of(m, s.g["objects"], WHO)}
    dead = 68  # a plane of slot 1's; the packet holds no dead one, so its live bit (`+8`, 1) is poked clear
    sounds = []

    def heard(uc, at, _size, _):
        sounds.append("sel" if at == SELECTION_SOUND else
                      str(struct.unpack("<i", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0]))

    for at in (SELECTION_SOUND, SOUND_GLOBAL_PLAY):
        rig.uc.hook_add(UC_HOOK_CODE, heard, begin=at, end=at)

    def body(members):
        b = 1 if members and members[0] >= 2000 else 0
        return [(0xC, struct.pack("<i", len(members))), (0x18, struct.pack("<ii", 0, 0)), (0x49, bytes([b, WHO if members else 0])),
                (0x8CC, struct.pack(f"<{len(members)}h", *members))]

    base = s.seat(WHO) + STUBS + [
        (SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET), (SELECTION_SOUND, RET), (SOUND_GLOBAL_PLAY, RET4),
        (s.semaphore, bytes([s.held_semaphore & ~0x56])), (s.console + DRAGGING, struct.pack("<I", 0)),
        (options + NUM, struct.pack("<ii", 0, 0)), (options + MODE, struct.pack("<i", 0)),
        (s.package + 0x10, struct.pack("<h", 0))] + [
        (UPDATE_TRANSFORMS, RET), (STRING_NEW, b"\x89\xC8" + RET4), (STRING_CLOSE, RET), (symbol(install, LOG_SAY), bytes([0xC2, 0x28, 0])),
        (symbol(install, ADD_MESSAGE), bytes([0xC2, 0x28, 0])), (mine[dead][2] + 8, bytes([m.u8(mine[dead][2] + 8) & ~1]))]
    base += [(leaders + w * LEADER_SIZE, struct.pack("<I", m.u32(leaders + w * LEADER_SIZE) & ~4 | (4 if w == WHO else 0)))
             for w in range(8)]
    rows, bad = [], 0

    def emit(*row):
        rows.append("\t".join(map(str, row)))

    for sel in ([], [1], [2000]):
        for name, key in KEYS.items():
            for mod, bits in MODS.items():
                stop, _ = rig.run(LOOKUP, key_map, [0, key | bits, 0], base + [(group + o, v) for o, v in body(sel) if v], (options, 4))
                entry = rig.uc.reg_read(UC_X86_REG_EAX)
                bad += "returned" not in stop
                if entry != 0xFFFFFFFF:
                    emit("map", name, mod, ",".join(map(str, sel)) or "-", entry)

    def press(case, key, mod, slot, held, cam="far"):
        nonlocal bad
        k = int(key) if key.isdigit() else 9 + int(key[1:])
        at = hot + (WHO * 18 + k) * HOT_SIZE
        pokes = list(base)
        if slot != "own":
            members = [] if slot == "screen" else slot
            pokes += [(at + o, v) for o, v in body(members)]
            pokes += [(at + 0x9D0, struct.pack("<ffii", SCREEN[0], SCREEN[1], int(slot == "screen"), SCREEN[2]))]
        pokes += [(group + o, v) for o, v in body(held)]
        x, y = 8000, 8000
        first = next((o for o in held if m.u32(mine[o][2] + 8) & 1), None) if held else None
        if isinstance(cam, int):
            x, y = mine[first][3] + cam, mine[first][4]
        pokes += [(camera + LOC, struct.pack("<ff", x, y)), (camera + PAN, struct.pack("<i", int(cam == "pan"))),
                  (camera + ZOOM, struct.pack("<i", 4))]
        sounds.clear()
        stop, raw = rig.run(ON_KEY_DOWN, s.console, [KEYS[key] | MODS[mod]], [p for p in pokes if p[1]],
                            [(group, GROUP_SIZE), (camera, 0x370), (s.package + 0x10, 0x100), (at, HOT_SIZE)])
        bad += "returned" not in stop
        g, c, p, h = raw

        def group_of(b):
            n = struct.unpack_from("<i", b, 0xC)[0]
            return f"{b[0x4A]}:" + ",".join(map(str, struct.unpack_from(f"<{n}h", b, 0x8CC))) if n > 0 else "-"

        size = struct.unpack("<h", p[:2])[0]
        text = lambda v: ",".join(map(str, v)) or "-" if isinstance(v, list) else v  # noqa: E731
        emit(case, key, mod, text(slot), text(held), f"{x:g},{y:g}" + (" pan" if cam == "pan" else ""), "|", group_of(g),
             "%g,%g" % struct.unpack_from("<ff", c, LOC), struct.unpack_from("<i", c, ZOOM)[0],
             ",".join(map(str, struct.unpack_from("<iii", c, PAN))) if struct.unpack_from("<i", c, PAN)[0] else "-",
             p[2:2 + size].hex() or "-", f"{group_of(h)} valid={struct.unpack_from('<i', h, 0x9D8)[0]}",
             " ".join(sounds) or "-", "" if "the frame returned" in stop else stop)

    slots = {"empty": [], "units": [1, 88], "building": [2000], "onedead": [1, dead], "alldead": [dead], "screen": "screen"}
    for name, slot in slots.items():
        for held in ([], [45], [2000], [1, 88]):
            for mod in ("-", "s", "c", "sc", "a"):
                press(name, "1", mod, slot, held)
    for slot in ([1], [2000]):
        for cam in (0, 1, 0x480, 0x481, -0x481, "pan"):
            press("again", "3", "-", slot, slot, cam)
    for key in KEYS:
        press("key", key, "-", [88], [])
        press("own", key, "-", "own", [])
    for key in KEYS:
        press("none", key, "-", [], [45])
    with open(out, "w") as f:
        f.write(f"# recall_keys.py: {'/'.join(os.path.abspath(packet).split('/')[-3:-1])}, frame {s.snap.frame}, seat {WHO}, dead {dead}\n"
                + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
