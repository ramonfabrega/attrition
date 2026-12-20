#!/usr/bin/env python3
"""find_leader.py — the voice a group answers in, run by the original on a packet.

    python3 tools/recomp/find_leader.py <install> <frame-snapshot.bin> <out.tsv>

Item 5438's oracle (`docs/CLIENT_INPUT.md` §89, `docs/CLIENT_FIDELITY.md`
F34). An order a group answers plays one member's acknowledgment:
`GroupData::play_sound@0070d060` takes `list[0]` for a building group and
`GroupData::find_leader@0070ccb0` otherwise, re-checks the member's
`flags & 1`, and tail-jumps to `SubObjectData::play_sound_nonlocal@00662600`
with that member in `ecx`. No logger writes the sound played, so both are run
under `step4.py` on a packet's own state: the slot's select group
(`select_groups` `+0x14`'s array, `0x9f0` a group) is poked to hold the
case's members (`num` `+0xc`, `buildings` `+0x49`, `who` `+0x4a`, `list`
`+0x8cc`) and then

- `find_leader` with a null out-pointer, its `eax` the leader's object
  number (−1 for none), and
- `play_sound` with `play_sound_nonlocal` patched to `mov eax, ecx; ret 8`,
  so its `eax` is the object whose voice would play (0, `SOUND_INVALID`,
  when none), named back to its object number through `objects[who]`.

Nothing else is poked: every member's `flags`, `inside_up` and `o_up` are
the packet's own, and each row prints them as the walk's three virtual
calls read them (`+0x8 & 1`, `+0x82`'s sign bit, `+0x8e < 0`). The cases
are chosen off the packet (`objscan.py`): slot 0's dead Scout and citizens
(open slots, bit 0 clear), slot 1's garrisoned citizen and the planes in
their airfields (`inside_up` set), slot 1's battalion figures (`o_up` set),
and a spread of types for the key. Rows, one a case:

    frame  who  case  buildings  members  find_leader  played  member_bits  stop

`members` is comma-separated object numbers; `member_bits` is
`o:active/captain/on_map` per member. A reading instrument: nothing here is a
source, and neither the packet nor the TSV enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
from panels import GROUP_SIZE, SELECT_DATA_AT, Mem, globals_of  # noqa: E402
from snapshot import Snapshot  # noqa: E402

FIND_LEADER, PLAY_SOUND, PLAY_SOUND_NONLOCAL = 0x70CCB0, 0x70D060, 0x662600
# `mov eax, ecx; ret 8`: the object `play_sound` hands its voice to.
ECHO_THIS = bytes([0x89, 0xC8, 0xC2, 0x08, 0x00])
OBJECTS = 0xC0AB70
MOVE_ACK = 0  # the category is passed through untouched; any value serves

CASES = [
    # (case, who, buildings, members)
    ("dead_scout_and_citizen", 0, 0, [0, 1]),
    ("dead_citizen_and_citizen", 0, 0, [3, 1]),
    ("all_dead", 0, 0, [3, 0]),
    ("dead_alone", 0, 0, [0]),
    ("dead_then_live_scout_first", 0, 0, [0, 3, 2]),
    ("garrisoned_citizen_and_citizen", 1, 0, [14, 1]),
    ("citizen_and_garrisoned_citizen", 1, 0, [1, 14]),
    ("garrisoned_alone", 1, 0, [14]),
    ("garrisoned_and_figure", 1, 0, [14, 20]),
    ("figure_and_captain", 1, 0, [20, 19]),
    ("figures_alone", 1, 0, [20, 21]),
    ("parked_plane_and_plane", 1, 0, [45, 115]),
    ("two_parked_planes", 1, 0, [45, 50]),
    ("parked_bomber_and_fighter", 1, 0, [45, 68]),
    ("parked_fighter_and_bomber", 1, 0, [68, 45]),
    ("parked_plane_and_garrisoned_citizen", 1, 0, [45, 14]),
    ("garrisoned_citizen_and_parked_plane", 1, 0, [14, 45]),
    ("everything", 1, 0, [14, 20, 45, 1, 19, 88]),
    ("types_forward", 1, 0, [19, 120, 34, 86, 88, 113, 47, 16, 76, 26, 43, 1]),
    ("types_backward", 1, 0, [1, 43, 26, 76, 16, 47, 113, 88, 86, 34, 120, 19]),
    ("caravan_and_citizen", 1, 0, [26, 1]),
    ("type_3d_and_citizen", 1, 0, [43, 1]),
    ("scout_kind_and_citizen", 1, 0, [76, 1]),
    ("plane_on_map_and_infantry", 1, 0, [115, 19]),
    ("ships_and_siege", 1, 0, [86, 98, 120, 113]),
    ("building_group", 1, 1, [2006, 2000]),
    ("building_group_reversed", 1, 1, [2000, 2006]),
    ("building_group_slot0", 0, 1, [2001, 2000]),
]


def signed16(v):
    v &= 0xFFFF
    return v - 0x10000 if v & 0x8000 else v


def run(install, packet, entry, this, args, pokes):
    exe = os.path.join(install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, packet, "--entry", f"{entry:x}",
           "--this", f"{this:x}", "--args", ",".join(str(a) for a in args), "--max-insns", "2000000"]
    for va, v in [(PLAY_SOUND_NONLOCAL, ECHO_THIS)] + pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    lines = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
    stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
    eax = next((ln for ln in lines if ln.startswith("eax at the stop:")), "")
    if "returned" not in stop or "(" not in eax:
        return None, stop
    v = int(eax.split("(")[1].rstrip(")")) & 0xFFFFFFFF
    return v, stop


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    g = globals_of(install)
    snap = Snapshot(packet)
    mem = Mem(snap)
    groups = mem.u32(g["select_groups"] + SELECT_DATA_AT)

    def obj(who, o):
        data = mem.u32(OBJECTS + who * 0x1C + 0x14)
        return mem.u32(data + 4 * o)

    def bits(who, o):
        p = obj(who, o)
        if o >= 2000:
            return f"{o}:{mem.u32(p + 8) & 1}"
        return (f"{o}:{mem.u32(p + 8) & 1}/{int(signed16(mem.u32(p + 0x8E)) < 0)}/"
                f"{(mem.u32(p + 0x82) & 0xFFFF) >> 15}")

    print(f"packet {packet}: frame {snap.frame}", flush=True)
    rows, dead = [], 0
    for name, who, buildings, members in CASES:
        group = groups + who * GROUP_SIZE
        pokes = [(group + 0xC, struct.pack("<I", len(members))), (group + 0x49, bytes([buildings, who])),
                 (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members))]
        lead, stop1 = run(install, packet, FIND_LEADER, group, [0], pokes)
        played, stop2 = run(install, packet, PLAY_SOUND, group, [MOVE_ACK, 0], pokes)
        if lead is None or played is None:
            dead += 1
        lead_s = "" if lead is None else str(lead - (1 << 32) if lead & 0x80000000 else lead)
        if played is None:
            played_s = ""
        elif played == 0:
            played_s = "-1"
        else:
            hit = [m for m in members if obj(who, m) == played]
            played_s = str(hit[0]) if hit else f"?{played:#x}"
        member_bits = ",".join(bits(who, m) for m in members)
        rows.append(f"{snap.frame}\t{who}\t{name}\t{buildings}\t{','.join(map(str, members))}\t{lead_s}\t"
                    f"{played_s}\t{member_bits}\t# {stop1}; {stop2}")
        print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tbuildings\tmembers\tfind_leader\tplayed\tmember_bits\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; stopped: {dead} run(s) that did not return")
    return 1 if dead else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
