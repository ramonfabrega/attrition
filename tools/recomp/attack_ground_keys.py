#!/usr/bin/env python3
"""attack_ground_keys.py — the original's B on a packet: the reach and the pick.

    python3 tools/recomp/attack_ground_keys.py <install> <frame-snapshot.bin> <out.tsv>

Item 5417's oracle (`docs/CLIENT_INPUT.md` §80.8). B reaches option 34,
`OPTION_ATTACK_GROUND`, by two entries: 159 (kind -3, a unit selection whose
`find_leader` member's type answers `UnitTypeData::can_attack_ground`) and 330
(the Missile Silo's, type 520). The key arms a pick; the next left press runs
`Options::picked_spot@00721c40`'s `OPTION_ATTACK_GROUND` arm, which issues
`GroupOut::issue_attack_ground`, command 9. No logger dumps either, so both are
run under `step4.py` on a packet's own state:

- **the reach**: `KeyMap::lookup@007d4780(0, 0x42, 0)` on `MiscAccess::key_map`,
  its answer the entry the original takes for plain B on the selection;
- **the pick**: `Options::exec@0072c4b0(34, -1, 1)`. Its `param` 1 makes
  `Options::do_attack_ground` call `picked_spot(mouse_stroke_x, mouse_stroke_y,
  -1, -1)` at once, the arm a click on the armed pick reaches (its last two
  arguments the arm never reads). The console's `mouse_stroke_x`/`_y`
  (`+0x2d4`, `+0x2d8`) are poked with the point.

The seat and select group are poked as `advance_keys.py` pokes them, with the
group's `+0x49` (holds buildings) set for a building case. `SoundRef::play`
answers at once. The keys are `step4.py`'s `STEP4_KEYS` (shift `0x10`, alt
`0x12`), the pick's queue. The package is read back after its size.

Rows, one a case, a probe, a point and keys:

    frame  who  case  probe  point  keys  members  answer  size  data  stop

`probe` is `lookup` (the answer is the entry, no package) or `pick` (the
answer is empty). A reading instrument: nothing here is a source, and neither
the packet nor the TSV enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
from advance_keys import group_list, symbol  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import SOUND_PLAY, SOUND_STUB, Seat  # noqa: E402

EXEC = 0x72C4B0
LOOKUP = 0x7D4780
OPTIONS = "?options@MiscAccess@@2AAVOptions@@A"
KEY_MAP = "?key_map@MiscAccess@@2AAUKeyMap@@A"
GROUPS = "?groups@@3VGroups@@A"
MOUSE_STROKE = 0x2D4
DUMP = 0x200
KEYS = {"none": "", "shift": "10", "alt": "12"}
OPTION_ATTACK_GROUND = 34
KEY_B = 0x42

# The points, each the ground point ours' `ground_at` gives for its pixel
# (`input::tests::ATTACK_GROUND_POINTS`): slot 0's land, slot 1's, no one's,
# and off the map (x < 0).
POINTS = {"enemy": (3176, 30742), "own": (38484, 16276), "neutral": (20735, 30738),
          "offmap": (-3436, 30749)}

# The cases: (name, slot, members, holds buildings). Slot 1's objects on
# run1164's packet: 88, 113, 120 and 19 (ours' `can_attack_ground` true),
# 86, 34, 80, 76, 47 and 16 (false), the plane 45 (off the map), the
# helicopter 156, the Spy 165, the General 167, the citizen 1, the Missile
# Silo 2020.
REACH = [("u88", 1, [88], 0), ("u113", 1, [113], 0), ("u120", 1, [120], 0), ("u19", 1, [19], 0),
         ("u86", 1, [86], 0), ("u34", 1, [34], 0), ("u80", 1, [80], 0), ("u76", 1, [76], 0),
         ("u47", 1, [47], 0), ("u16", 1, [16], 0), ("plane", 1, [45], 0), ("heli", 1, [156], 0),
         ("spy", 1, [165], 0), ("general", 1, [167], 0), ("citizen", 1, [1], 0),
         ("silo", 1, [2020], 1), ("silos", 1, [2020, 2032], 1), ("pair86_88", 1, [86, 88], 0),
         ("pair88_86", 1, [88, 86], 0), ("pair88_citizen", 1, [88, 1], 0),
         ("citizen0", 0, [1], 0)]
PICK = ["u88", "plane", "silo", "army", "pair88_citizen"]


def run(s, entry, this, args, who, members, buildings, keys, point=None, extra=()):
    pokes = s.seat(who) + list(extra)
    group = s.groups + who * GROUP_SIZE
    pokes += [(group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([buildings, who])),
              (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
              (SOUND_PLAY, SOUND_STUB), (s.package + 0x10, struct.pack("<h", 0))]
    if point is not None:
        pokes.append((s.console + MOUSE_STROKE, struct.pack("<ii", *point)))
    exe = os.path.join(s.install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--entry", f"{entry:x}",
           "--this", f"{this:x}", "--args", ",".join(str(a) for a in args), "--max-insns", "20000000",
           "--dump", f"{s.package + 0x10:x}+0:{DUMP:x}"]
    for va, v in pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    env = dict(os.environ, STEP4_KEYS=KEYS[keys])
    lines = subprocess.run(cmd, capture_output=True, text=True, env=env).stdout.splitlines()
    stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
    eax = next((ln for ln in lines if ln.startswith("eax at the stop:")), "")
    answer = eax.split("(")[1].rstrip(")") if "(" in eax else ""
    at = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {s.package + 0x10:08x}+{DUMP:x}")), None)
    if at is None:
        return answer, None, "", stop
    raw = bytes.fromhex("".join(ln.split()[1] for ln in lines[at + 1:at + 1 + DUMP // 16] if len(ln.split()) > 1))
    size = struct.unpack("<h", raw[:2])[0]
    return answer, size, raw[2:2 + max(size, 0)].hex(), stop


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    only = set(argv[3:])
    s = Seat(install, packet, 0)
    options = s.mem.u32(symbol(install, OPTIONS))
    key_map = s.mem.u32(symbol(install, KEY_MAP))
    army, _ = group_list(s, symbol(install, GROUPS), 64)
    cases = {name: (who, members, b) for name, who, members, b in REACH}
    cases["army"] = (1, army, 0)
    rows, bad = [], 0

    def emit(who, name, probe, point, keys, members, answer, size, data, stop):
        rows.append(f"{s.snap.frame}\t{who}\t{name}\t{probe}\t{point}\t{keys}\t"
                    f"{','.join(str(m) for m in members)}\t{answer}\t{size}\t{data}\t# {stop}")
        print(rows[-1], flush=True)

    if not only or "lookup" in only:
        for name, (who, members, b) in cases.items():
            answer, size, data, stop = run(s, LOOKUP, key_map, [0, KEY_B, 0], who, members, b, "none")
            if not answer:
                bad += 1
            emit(who, name, "lookup", "-", "none", members, answer, size, "", stop)
    if not only or "pick" in only:
        for name in PICK:
            who, members, b = cases[name]
            for point in POINTS:
                for keys in (KEYS if point == "enemy" else ["none"]):
                    answer, size, data, stop = run(s, EXEC, options, [OPTION_ATTACK_GROUND, -1, 1], who,
                                                   members, b, keys, POINTS[point])
                    if size is None:
                        bad += 1
                    emit(who, name, "pick", point, keys, members, "", size, data, stop)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
