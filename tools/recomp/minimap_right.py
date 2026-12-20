#!/usr/bin/env python3
"""minimap_right.py — the original's right press on the minimap, on a packet.

    python3 tools/recomp/minimap_right.py <install> <frame-snapshot.bin> <out.tsv> [--who N] [--traders]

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

**The trader's arm** (item 5407, §77.10, parked 5399a). A selection whose
leader is a Caravan asks `ObjectsData::find_building@0065d260(x, y,
SEARCH_ALL, -1, 0xc00, 0, FILTER_BASE_TYPE, VILLAGE, 0)` at the press's
point and at the release's, each `RenderWindow::mouse_to_xy_plane
@007f16a0` of the minimap's `down_x`/`down_y` (`+0x1328`) and
`down_x2`/`down_y2` (`+0x1330`) through its own camera. That camera is
renderer state (F23), so `mouse_to_xy_plane` is patched to the identity
(`*out_x = px; *out_y = py; ret 0x14`, read at `8c7724`–`8c7765` and
`7f1909`) and the four fields are poked with the world points the row
names: the press's and the release's. `BaseCamera::select@00537c90`
(thiscall, no arguments), which the arm calls around the two, sets the
active camera and calls through it, renderer state too, and answers at
once (`ret`). The search itself runs, on the
packet's own cells, and so do `verify_trade` and `issue_trade`. The
release's point is also `get_mouse_loc`'s, the move's when nothing is
found. The trader cases are `trader_<press>_<release>`, each point a city
of the seat's (`own`, `own2`), another slot's (`enemy`), the seat's Market
(`market`), the ground four cells and more from any building (`ground`),
or the seat's city's point plus 600 on x (`near`).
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
MOUSE_TO_XY_PLANE = 0x7F16A0
CAMERA_SELECT = 0x537C90
DOWN_X = 0x1328
# `mouse_to_xy_plane` (thiscall, five stack words, `ret 0x14`) as the
# identity: the pixel arguments written through the two out pointers.
IDENTITY = bytes([0x8B, 0x44, 0x24, 0x04, 0x8B, 0x54, 0x24, 0x0C, 0x89, 0x02,
                  0x8B, 0x44, 0x24, 0x08, 0x8B, 0x54, 0x24, 0x10, 0x89, 0x02, 0xC2, 0x14, 0x00])
CITIES = (0x19E, 0x19F, 0x1A0)  # VILLAGE, TOWN, METROPOLIS
MARKET = 0x1B4
TRADER_KEYS = ("none", "shift", "alt", "ctrl")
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


def press(s, this, members, point, keys, down=None):
    pokes = s.seat(s.who)
    if down is not None:
        pokes += [(this + DOWN_X, struct.pack("<iiii", *down[0], *down[1])), (MOUSE_TO_XY_PLANE, IDENTITY),
                  (CAMERA_SELECT, bytes([0xC3]))]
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


def traders(s, this, who, mine, rows):
    """The trader's arm: a Caravan of the seat's, pressed and released on
    the points the case names (the docstring's list)."""
    caravan = next((o for o in mine if o[1] == CARAVAN), None)
    if caravan is None:
        print(f"minimap_right.py: slot {who} holds no Caravan on this packet; no trader rows", flush=True)
        return 0
    every = [o for w in range(8) for o in objects_of(s.mem, s.g["objects"], w)]
    built = [o for o in every if o[1] in BUILDTYPES]
    own = [o for o in mine if o[1] in CITIES]
    enemy = next((o for w in range(8) if w != who for o in objects_of(s.mem, s.g["objects"], w)
                  if o[1] in CITIES), None)
    market = next((o for o in mine if o[1] == MARKET), None)
    cell = 0x300

    def clear(x, y):
        return all(max(abs(x - b[3]), abs(y - b[4])) >= 5 * cell for b in built)

    home = own[0] if own else caravan
    ground = next(((home[3] + dx, home[4] + dy) for r in range(6, 40) for dx, dy in
                   ((r * cell, 0), (-r * cell, 0), (0, r * cell), (0, -r * cell)) if clear(home[3] + dx, home[4] + dy)
                   and dx + home[3] > 0 and dy + home[4] > 0), None)
    at = {"own": own[0][3:5] if own else None, "own2": own[1][3:5] if len(own) > 1 else None,
          "enemy": enemy[3:5] if enemy else None, "market": market[3:5] if market else None,
          "ground": ground, "near": (own[0][3] + 600, own[0][4]) if own else None}
    cases = [("own", "own"), ("near", "near"), ("own", "own2"), ("own", "enemy"), ("enemy", "enemy"),
             ("own", "ground"), ("ground", "own"), ("ground", "ground"), ("market", "market"),
             ("enemy", "own")]
    bad = 0
    for p, r in cases:
        name = f"trader_{p}_{r}"
        if at[p] is None or at[r] is None:
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t\t{caravan[0]}\t{hex(caravan[1])}\t\t-1\t\t# not on this packet")
            print(rows[-1], flush=True)
            continue
        for keys in TRADER_KEYS:
            size, data, stop = press(s, this, [caravan[0]], at[r], keys, (at[p], at[r]))
            if size is None:
                bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{keys}\t{caravan[0]}\t{hex(caravan[1])}\t"
                        f"{at[p][0]},{at[p][1]}>{at[r][0]},{at[r][1]}\t{size}\t{data}\t# {stop}")
            print(rows[-1], flush=True)
    ids = {k: next((o for o in every if v is not None and o[3:5] == tuple(v)), None) for k, v in at.items()}
    for k, o in ids.items():
        print(f"# {k}: {at[k]} {'object ' + str(o[0]) + ' type ' + hex(o[1]) if o else ''}", flush=True)
    return bad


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
    cases = [] if "--traders" in argv else [("plane", [plane]), ("land", [land]), ("mixed", [plane, land])]
    for name, members in cases:
        for keys in KEYS:
            size, data, stop = press(s, this, [m[0] for m in members], point, keys)
            if size is None:
                bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{keys}\t{','.join(str(m[0]) for m in members)}\t"
                        f"{','.join(hex(m[1]) for m in members)}\t{point[0]},{point[1]}\t{size}\t{data}\t# {stop}")
            print(rows[-1], flush=True)
    bad += traders(s, this, who, mine, rows)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tkeys\tmembers\tmember_types\tpoint\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
