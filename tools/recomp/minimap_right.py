#!/usr/bin/env python3
"""minimap_right.py — the original's right press on the minimap, on a packet.

    python3 tools/recomp/minimap_right.py <install> <frame-snapshot.bin> <out.tsv> [--who N]

Item 5399's oracle (`docs/CLIENT_INPUT.md` §77.7, `docs/CLIENT_FIDELITY.md`
F10). `WorldMap::on_right_up@008c7050` decides, for a unit selection,
between a trade, a patrol, an attack-move and a move, and no logger dumps
that decision. So it is run under `step4.py` on a packet's own state from
slot `--who`'s seat (default 1, as `right_drag.py`'s: the held packets'
console is slot 0, which owns no plane).

The seat and the select group are poked as `right_drag.py` pokes them (its
`Seat`). One function is patched: `WorldMap::get_mouse_loc@008d26a0`
(thiscall, two pointers, `ret 8`) writes the row's world point through its
two arguments and answers 1. Which world point a minimap pixel names is
F23's question, not this tool's: the pixel goes through the minimap's own
camera (`mouse_to_xy_plane`), which is renderer state. `this` is the
packet's `MiscAccess::worldmap`. The keys are `step4.py`'s `STEP4_KEYS`:
`GetKeyState` answers held for shift (`0x10`), ctrl (`0x11`) or alt
(`0x12`) as the row names them, and 0 otherwise. The package is read back
as `right_drag.py` reads it.

Rows, one a case:

    frame  who  case  keys  members  member_types  point  size  data  stop

`case` is `plane` (a plane alone), `land` (a unit that is neither a plane
nor a trader) and `mixed` (the plane and the land unit, the plane first).
`data` is the package's bytes after its 2-byte size, hex. A reading
instrument: nothing here is a source, and neither the packet nor the TSV
enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
from panels import GROUP_SIZE  # noqa: E402
from right_drag import BUILDTYPES, CARAVAN, PLANES, SOUND_PLAY, SOUND_STUB, Seat, objects_of  # noqa: E402

ON_RIGHT_UP = 0x8C7050
GET_MOUSE_LOC = 0x8D26A0
WORLDMAP = "?worldmap@MiscAccess@@2PAVWorldMap@@A"
KEYS = {"none": "", "shift": "10", "ctrl": "11", "alt": "12", "ctrl+alt": "11,12", "shift+ctrl": "10,11"}


def mouse_loc(x, y):
    """`get_mouse_loc` patched: `*arg0 = x; *arg1 = y; return 1; ret 8`."""
    return (bytes([0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00]) + struct.pack("<i", x)
            + bytes([0x8B, 0x44, 0x24, 0x08, 0xC7, 0x00]) + struct.pack("<i", y)
            + bytes([0xB8]) + struct.pack("<i", 1) + bytes([0xC2, 0x08, 0x00]))


def worldmap_of(install):
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] == WORLDMAP:
            return int(parts[2], 16)
    sys.exit("minimap_right.py: MiscAccess::worldmap not in the map")


def press(s, this, members, point, keys):
    pokes = s.seat(s.who)
    group = s.groups + s.who * GROUP_SIZE
    pokes += [(group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([0, s.who])),
              (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
              (GET_MOUSE_LOC, mouse_loc(*point)), (SOUND_PLAY, SOUND_STUB),
              (s.package + 0x10, struct.pack("<h", 0))]
    exe = os.path.join(s.install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--entry", f"{ON_RIGHT_UP:x}",
           "--this", f"{this:x}", "--args", "0,0", "--max-insns", "20000000",
           "--dump", f"{s.package + 0x10:x}+0:64"]
    for va, v in pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    env = dict(os.environ, STEP4_KEYS=KEYS[keys])
    lines = subprocess.run(cmd, capture_output=True, text=True, env=env).stdout.splitlines()
    stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
    at = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {s.package + 0x10:08x}+64")), None)
    if at is None:
        return None, "", stop
    raw = bytes.fromhex("".join(ln.split()[1] for ln in lines[at + 1:at + 5] if len(ln.split()) > 1))
    size = struct.unpack("<h", raw[:2])[0]
    return size, raw[2:2 + max(size, 0)].hex(), stop


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 1
    s = Seat(install, packet, who)
    this = s.mem.u32(worldmap_of(install))
    if not this:
        sys.exit("minimap_right.py: the packet's MiscAccess::worldmap is null")
    mine = objects_of(s.mem, s.g["objects"], who)
    plane = next((o for o in mine if o[1] in PLANES), None)
    land = next((o for o in mine if o[1] < BUILDTYPES.start and o[1] not in PLANES and o[1] != CARAVAN), None)
    if plane is None or land is None:
        sys.exit(f"minimap_right.py: slot {who} holds no plane or no land unit on this packet")
    point = (plane[3] + 2000, plane[4] + 1000)
    rows, bad = [], 0
    cases = [("plane", [plane]), ("land", [land]), ("mixed", [plane, land])]
    for name, members in cases:
        for keys in KEYS:
            size, data, stop = press(s, this, [m[0] for m in members], point, keys)
            if size is None:
                bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{keys}\t{','.join(str(m[0]) for m in members)}\t"
                        f"{','.join(hex(m[1]) for m in members)}\t{point[0]},{point[1]}\t{size}\t{data}\t# {stop}")
            print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tkeys\tmembers\tmember_types\tpoint\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
