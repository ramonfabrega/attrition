#!/usr/bin/env python3
"""advance_keys.py — the original's F, ctrl Up and ctrl Down on a packet.

    python3 tools/recomp/advance_keys.py <install> <frame-snapshot.bin> <out.tsv>

Item 5415's oracle (`docs/CLIENT_INPUT.md` §80.6, §80.7). `Options::exec
@007188c0`'s `case 0x17`/`0x18` (`OPTION_ABOUT`, `OPTION_ADVANCE`) steps a
selection's point along its angle and issues `issue_move_to`, and no logger
dumps the order before it is sent. So the arm is run under `step4.py` on a
packet's own state, entered at `Options::exec@0072c4b0(option, -1, 0)` (the
overload `Console::exec_keymap` calls, which builds the `Option` and finds
its `disable`), `this` the packet's `MiscAccess::options`.

The seat and the select group are poked as `right_drag.py`'s `Seat` pokes
them, from the slot the case names. `SoundRef::play` answers at once, as
there. The keys are `step4.py`'s `STEP4_KEYS`: shift (`0x10`) and alt
(`0x12`), for the arm's queue. The package is read back after its size.

Rows, one a case and keys:

    frame  who  case  option  keys  members  size  data  stop

The cases: `scout` (slot 0's Scout alone, in no group), `citizen` (one of
slot 0's citizens, gathering), `army` (slot 1's group 64 whole, in its
list's order: the moved group), `member` (the group's first member alone)
`scout1` (slot 1's Scout, the one member of its group), `plane` (slot 1's
first plane in no group) and `pair` (the group's first member and slot 1's
first citizen, gathering). Slot 0's Scout is dead on run1164's packet
(`+0x8` bit 0 clear), so `can_activate` refuses it. A reading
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
from right_drag import SOUND_PLAY, SOUND_STUB, Seat, objects_of  # noqa: E402

EXEC = 0x72C4B0
OPTIONS = "?options@MiscAccess@@2AAVOptions@@A"
GROUPS = "?groups@@3VGroups@@A"
UNITS = "?units@@3VUnits@@A"
GROUP_STRIDE = 0x9D4
DUMP = 0x200
KEYS = {"none": "", "shift": "10", "alt": "12"}
OPTIONS_RUN = {24: "advance", 23: "about"}


def symbol(install, name):
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] == name:
            return int(parts[2], 16)
    sys.exit(f"advance_keys.py: {name} not in the map")


def group_of(s, units, who, oid):
    data = s.mem.u32(units + who * 0x1C + 0x10)
    u = s.mem.u32(data + 4 * oid)
    return s.mem.s16(u + 0x80)


def group_list(s, groups, gi):
    g = s.mem.u32(groups + 0x10) + gi * GROUP_STRIDE
    n = s.mem.u32(g + 0xC)
    return [s.mem.s16(g + 0x8CC + 2 * i) for i in range(n)], s.mem.u8(g + 0x4A)


def press(s, this, who, members, option, keys):
    pokes = s.seat(who)
    group = s.groups + who * GROUP_SIZE
    pokes += [(group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([0, who])),
              (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
              (SOUND_PLAY, SOUND_STUB), (s.package + 0x10, struct.pack("<h", 0))]
    exe = os.path.join(s.install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--entry", f"{EXEC:x}",
           "--this", f"{this:x}", "--args", f"{option},-1,0", "--max-insns", "20000000",
           "--dump", f"{s.package + 0x10:x}+0:{DUMP:x}"]
    for va, v in pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    env = dict(os.environ, STEP4_KEYS=KEYS[keys])
    lines = subprocess.run(cmd, capture_output=True, text=True, env=env).stdout.splitlines()
    stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
    at = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {s.package + 0x10:08x}+{DUMP:x}")), None)
    if at is None:
        return None, "", stop
    raw = bytes.fromhex("".join(ln.split()[1] for ln in lines[at + 1:at + 1 + DUMP // 16] if len(ln.split()) > 1))
    size = struct.unpack("<h", raw[:2])[0]
    return size, raw[2:2 + max(size, 0)].hex(), stop


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    s = Seat(install, packet, 0)
    this = s.mem.u32(symbol(install, OPTIONS))
    groups, units = symbol(install, GROUPS), symbol(install, UNITS)
    zero = objects_of(s.mem, s.g["objects"], 0)
    one = objects_of(s.mem, s.g["objects"], 1)
    scout = next(o for o in zero if o[1] == 0x4B)
    citizen = next(o for o in zero if o[1] == 0x32)
    army, _ = group_list(s, groups, 64)
    scout1 = next(o for o in one if o[1] == 0x4B)
    g1 = group_of(s, units, 1, scout1[0])
    list1, _ = group_list(s, groups, g1) if g1 >= 0 else ([scout1[0]], None)
    plane = next(o for o in one if o[1] == 0x130 and group_of(s, units, 1, o[0]) < 0)
    citizen1 = next(o for o in one if o[1] == 0x32)
    cases = [("scout", 0, [scout[0]]), ("citizen", 0, [citizen[0]]), ("army", 1, army),
             ("member", 1, army[:1]), ("scout1", 1, list1), ("plane", 1, [plane[0]]),
             ("pair", 1, [army[0], citizen1[0]])]
    rows, bad = [], 0
    for name, who, members in cases:
        for option in OPTIONS_RUN:
            for keys in KEYS:
                size, data, stop = press(s, this, who, members, option, keys)
                if size is None:
                    bad += 1
                rows.append(f"{s.snap.frame}\t{who}\t{name}\t{option}\t{keys}\t"
                            f"{','.join(str(m) for m in members)}\t{size}\t{data}\t# {stop}")
                print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\toption\tkeys\tmembers\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
