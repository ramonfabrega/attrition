#!/usr/bin/env python3
"""airstrike_keys.py — the original's A and ctrl A on a packet: the reach and the pick.

    python3 tools/recomp/airstrike_keys.py <install> <frame-snapshot.bin> <out.tsv> [lookup|pick|carrier|target|war|repair|recall|stance]

Item 5419's oracle (`docs/CLIENT_INPUT.md` §80.9). A reaches option 36,
`OPTION_AIRSTRIKE`, by entry 160 (kind -5: a unit selection whose air units
less its helicopters, type 0x136, are not zero) once 155 `OPTION_ATTACK_TO`
(kind -6) has failed; ctrl A by entry 163 (kind 351, the Aircraft Carrier).
The key arms a pick (`Options::do_airstrike@0071cb00`); the next left press
runs `Options::picked_spot@00721c40`'s `OPTION_AIRSTRIKE` arm, which writes the
point to the console's `drag_x2`/`drag_y2` and calls
`Console::execute_at_cursor@007c6630(0, 2)`. No logger dumps either, so both are
run under `step4.py` on a packet's own state, as `attack_ground_keys.py` runs B:

- **the reach**: `KeyMap::lookup@007d4780(0, key, 0)` with `key` 0x41 (A) or
  0x20041 (ctrl A), its answer the entry the original takes;
- **the pick**: `Options::exec@0072c4b0(36, -1, 1)`, whose `param` 1 makes
  `do_airstrike` call `picked_spot(mouse_stroke_x, mouse_stroke_y, -1, -1)` at
  once. The console's `mouse_stroke_x`/`_y` are poked with the point, and its
  `select_x`..`select_y2` box (`+0x328`, what `Console::find_target@007cba20`
  searches) with a screen point far off the view, so that every search finds
  nothing and the rows are the ground's arm.

`carrier` runs the Aircraft Carrier's rows (run1484's packet, `1/18`) in place
of the others. `target` (item 5433, §88) runs the pick with the select box on
an object instead of off the view: the box is
`MiscAccess::world_to_screen@00583810` of the object's position at height 0 on
the packet's own camera (`right_drag.pixel`), as one point (`find_target`
widens it ±5 px), and `mouse_stroke_x`/`_y` is the object's position; the
`point` column names the target as `<who>/<id>`. `war` (item 5435, §88.3) runs
the same pick at each of slot 0's objects on the view (`WAR`), with the plane
group and the Artillery's. `repair` runs V's reach
(item 5433, §88): `lookup(0, 0x56, 0)` and shift V on [`REPAIR`]'s selections,
the answer entry 392 (`OPTION_REPAIR`, kind 0x32) or another. `recall` (item
5439, §90) runs Y's and E's reach, `lookup(0, 0x59, 0)` and `lookup(0, 0x45, 0)`,
plain and shifted, on [`RECALL`]'s selections (with `carrier`, run1484's Carrier
and nothing else), and then `Options::exec@0072c4b0` of options 44
(`OPTION_REPEAT`, `set_air_repeat`), 45 and 46 (`OPTION_RETURN`,
`OPTION_RECALL`, both `recall_aircraft`) on each, the package what they wrote. Rows, one a case, a probe, a key or a point, and keys:

    frame  who  case  probe  point  keys  members  answer  size  data  stop

A reading instrument: nothing here is a source, and neither the packet nor the
TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from attack_ground_keys import EXEC, KEY_MAP, LOOKUP, OPTIONS, POINTS, run as run_b  # noqa: E402
from right_drag import Seat  # noqa: E402

OPTION_AIRSTRIKE = 36
KEY_A, CTRL = 0x41, 0x20000
SELECT_BOX = 0x328
OFF_VIEW = (-4000, -4000, -4000, -4000)
# `_Init_thread_notify@0055d3c1` (item 5435): a function-local static's first
# init calls the CRT's cached `WakeAllConditionVariable`, a DLL pointer the
# packet does not hold, and the run faults at `0x7bf77de0`. One thread runs
# here and nothing waits, so a `ret` stands in for the wake.
INIT_THREAD_NOTIFY = 0x55D3C1
# A run is an answer when it stops here. `step4.py` prints its dump after a
# fault too, and `eax`'s text is never empty: every count below asks this
# line (item 5435 for the target and war rows; the pass of 2026-12-20,
# second, for the lookups and the pick, reader B's F1).
RETURNED = "stopped: the frame returned"

# Slot 1's objects on run1164's packet (`objscan.py`): the planes 45, 105
# (0x130) and 68 (0x126), each inside an Airport; the helicopter 156; the
# Artillery 88; the citizen 1; the Airport 2022; slot 0's citizen 1.
REACH = [("plane", 1, [45], 0), ("plane105", 1, [105], 0), ("bomber", 1, [68], 0),
         ("planes", 1, [45, 68, 105], 0), ("heli", 1, [156], 0), ("plane_heli", 1, [45, 156], 0),
         ("heli_plane", 1, [156, 45], 0), ("plane_u88", 1, [45, 88], 0), ("u88", 1, [88], 0),
         ("citizen", 1, [1], 0), ("airport", 1, [2022], 1), ("citizen0", 0, [1], 0)]
PICK = ["plane", "bomber", "planes", "heli", "plane_u88", "u88"]
# `target`'s objects on run1164's packet, on the view (`right_drag.objects_of`):
# slot 0's units 5 (0x32) and 0 (0x4b), its buildings 2005 (0x1b3) and 2000
# (0x19e); slot 1's own Artillery 88 and unit 110 (0x79).
TARGETS = [(0, 5), (0, 0), (0, 2005), (0, 2000), (1, 88), (1, 110)]
# `repair`'s selections: `REACH`'s by name, and the citizen with the Artillery.
REPAIR = ["citizen", "citizen0", "plane", "u88", "airport", "heli"]
KEY_V = 0x56
TARGET_PICK = ["plane", "planes", "heli", "u88", "plane_u88"]
# run1484's packet: slot 1's Aircraft Carrier 18, which holds nothing.
CARRIER = [("carrier", 1, [18], 0)]
# `recall`'s selections: `REACH`'s by name, and the plane with the Artillery
# in both orders (`plane_u88` is `REACH`'s).
RECALL = ["plane", "planes", "heli", "plane_heli", "u88", "citizen", "airport", "citizen0"]
KEY_Y, KEY_E, SHIFT = 0x59, 0x45, 0x10000
OPTION_REPEAT, OPTION_RETURN, OPTION_RECALL = 44, 45, 46


def run(s, entry, this, args, who, members, buildings, keys, point=None):
    """`attack_ground_keys.run`, with the console's search box off the view."""
    extra = [(s.console + SELECT_BOX, struct.pack("<iiii", *OFF_VIEW))]
    return run_b(s, entry, this, args, who, members, buildings, keys, point, extra)


# `war` (item 5435, §88.3): run1164's slot 0 is at war with slot 1
# (`diplos` 0 both ways), so the box at each of slot 0's objects on the view,
# the plane group and the Artillery's, under no modifier.
WAR = [(0, i) for i in range(14)] + [(0, 2000 + i) for i in range(7)]
WAR_PICK = ["plane", "u88"]


def targets(s, install, out, options, objects=TARGETS, picks=TARGET_PICK, modifiers=("none", "shift")):
    """The pick with the select box on each of [`TARGETS`]'s objects."""
    from callfn import Image
    from packet_points import PacketMachine
    from right_drag import objects_of, pixel
    machine = PacketMachine(Image(os.path.join(install, "riseofnations.exe")), s.snap)
    cases = {name: (who, members, b) for name, who, members, b in REACH}
    at = {(w, o[0]): o for w in range(8) for o in objects_of(s.mem, s.g["objects"], w)}
    rows, bad = [], 0
    for tw, tid in objects:
        _, ttype, _, tx, ty = at[(tw, tid)]
        px, py = pixel(machine, tx, ty)
        box = [(s.console + SELECT_BOX, struct.pack("<iiii", px, py, px, py)), (INIT_THREAD_NOTIFY, b"\xc3")]
        for name in picks:
            who, members, b = cases[name]
            for keys in modifiers:
                _, size, data, stop = run_b(s, EXEC, options, [OPTION_AIRSTRIKE, -1, 1], who, members, b, keys,
                                            (tx, ty), box)
                if size is None or stop != RETURNED:
                    bad += 1
                rows.append(f"{s.snap.frame}\t{who}\t{name}\tpick\t{tw}/{tid}\t{keys}\t"
                            f"{','.join(str(m) for m in members)}\t\t{size}\t{data}\t"
                            f"# type {ttype:#x} at ({tx},{ty}) pixel ({px},{py}); {stop}")
                print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


# `stance` (item 5445, §92): the reach of `` ` `` and shift `` ` `` (entries 2
# and 3, `SYSTEM_TOGGLE_DEBUG_CONSOLE`, option -1) and of shift E (180,
# `STANCE_DEFENSIVE`), and `Options::exec@0072c4b0` of 180's option and param,
# `OPTION_STANCE` (0x11) and 1, which runs `Options::do_stance@00721480(1)`, on
# `RECALL`'s selections, the plane with the Artillery and an empty selection.
KEY_GRAVE, OPTION_STANCE, STANCE_DEFENSIVE = 0xC0, 0x11, 1
CHEAT_KEYS = 0x1CF0


def stance(s, out, options, key_map):
    cases = {name: (who, members, b) for name, who, members, b in REACH}
    cases["u88_plane"] = (1, [88, 45], 0)
    cases["empty"] = (1, [], 0)
    names = RECALL + ["plane_u88", "u88_plane", "empty"]
    cheat = s.mem.u32(s.console + CHEAT_KEYS)
    rows, bad = [f"# Console::cheat_keys (+{CHEAT_KEYS:#x}) {cheat}"], 0
    print(rows[0], flush=True)
    for name in names:
        who, members, b = cases[name]
        mem = ','.join(str(m) for m in members)
        for key, label in ((KEY_GRAVE, "grave"), (KEY_GRAVE | SHIFT, "shiftgrave"), (KEY_E | SHIFT, "shiftE")):
            answer, _, _, stop = run(s, LOOKUP, key_map, [0, key, 0], who, members, b, "none")
            if not answer or stop != RETURNED:
                bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\tlookup\t{label}\tnone\t{mem}\t{answer}\t\t\t# {stop}")
            print(rows[-1], flush=True)
        _, size, data, stop = run(s, EXEC, options, [OPTION_STANCE, STANCE_DEFENSIVE, 0], who, members, b, "none")
        if size is None or stop != RETURNED:
            bad += 1
        rows.append(f"{s.snap.frame}\t{who}\t{name}\texec\t{OPTION_STANCE}:{STANCE_DEFENSIVE}\tnone\t{mem}"
                    f"\t\t{size}\t{data}\t# {stop}")
        print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows) - 1} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    only = set(argv[3:])
    s = Seat(install, packet, 0)
    options = s.mem.u32(symbol(install, OPTIONS))
    key_map = s.mem.u32(symbol(install, KEY_MAP))
    if "target" in only:
        return targets(s, install, out, options)
    if "war" in only:
        return targets(s, install, out, options, WAR, WAR_PICK, ("none",))
    if "recall" in only:
        if "carrier" in only:
            cases = {name: (who, members, b) for name, who, members, b in CARRIER}
            names = ["carrier"]
        else:
            cases = {name: (who, members, b) for name, who, members, b in REACH}
            cases["u88_plane"] = (1, [88, 45], 0)
            names = RECALL + ["plane_u88", "u88_plane"]
        rows, bad = [], 0
        for name in names:
            who, members, b = cases[name]
            mem = ','.join(str(m) for m in members)
            for key, label in ((KEY_Y, "Y"), (KEY_Y | SHIFT, "shiftY"), (KEY_E, "E"), (KEY_E | SHIFT, "shiftE")):
                answer, _, _, stop = run(s, LOOKUP, key_map, [0, key, 0], who, members, b, "none")
                if not answer or stop != RETURNED:
                    bad += 1
                rows.append(f"{s.snap.frame}\t{who}\t{name}\tlookup\t{label}\tnone\t{mem}\t{answer}\t\t\t# {stop}")
                print(rows[-1], flush=True)
            for option in (OPTION_REPEAT, OPTION_RETURN, OPTION_RECALL):
                _, size, data, stop = run(s, EXEC, options, [option, -1, 0], who, members, b, "none")
                if size is None or stop != RETURNED:
                    bad += 1
                rows.append(f"{s.snap.frame}\t{who}\t{name}\texec\t{option}\tnone\t{mem}\t\t{size}\t{data}\t# {stop}")
                print(rows[-1], flush=True)
        with open(out, "w") as f:
            f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
            f.write("\n".join(rows) + "\n")
        print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
        return 1 if bad else 0
    if "stance" in only:
        return stance(s, out, options, key_map)
    if "repair" in only:
        cases = {name: (who, members, b) for name, who, members, b in REACH}
        cases["citizen_u88"] = (1, [1, 88], 0)
        cases["u88_citizen"] = (1, [88, 1], 0)
        rows, bad = [], 0
        for name in REPAIR + ["citizen_u88", "u88_citizen"]:
            who, members, b = cases[name]
            for key, label in ((KEY_V, "V"), (KEY_V | 0x10000, "shiftV")):
                answer, _, _, stop = run(s, LOOKUP, key_map, [0, key, 0], who, members, b, "none")
                if not answer or stop != RETURNED:
                    bad += 1
                rows.append(f"{s.snap.frame}\t{who}\t{name}\tlookup\t{label}\tnone\t"
                            f"{','.join(str(m) for m in members)}\t{answer}\t\t\t# {stop}")
                print(rows[-1], flush=True)
        with open(out, "w") as f:
            f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
            f.write("\n".join(rows) + "\n")
        print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
        return 1 if bad else 0
    reach, pick = (CARRIER, ["carrier"]) if "carrier" in only else (REACH, PICK)
    cases = {name: (who, members, b) for name, who, members, b in reach}
    rows, bad = [], 0
    box = [s.mem.u32(s.console + SELECT_BOX + 4 * i) for i in range(4)]
    print(f"# the packet's select box: {[x - (1 << 32) if x >> 31 else x for x in box]}", flush=True)

    def emit(who, name, probe, point, keys, members, answer, size, data, stop):
        rows.append(f"{s.snap.frame}\t{who}\t{name}\t{probe}\t{point}\t{keys}\t"
                    f"{','.join(str(m) for m in members)}\t{answer}\t{size}\t{data}\t# {stop}")
        print(rows[-1], flush=True)

    if not only or only & {"lookup", "carrier"}:
        for name, (who, members, b) in cases.items():
            for key, label in ((KEY_A, "A"), (KEY_A | CTRL, "ctrlA")):
                answer, size, data, stop = run(s, LOOKUP, key_map, [0, key, 0], who, members, b, "none")
                if not answer or stop != RETURNED:
                    bad += 1
                emit(who, name, "lookup", label, "none", members, answer, size, "", stop)
    if not only or only & {"pick", "carrier"}:
        for name in pick:
            who, members, b = cases[name]
            for point in POINTS:
                for keys in (("none", "shift", "alt") if point == "enemy" else ["none"]):
                    answer, size, data, stop = run(s, EXEC, options, [OPTION_AIRSTRIKE, -1, 1], who,
                                                   members, b, keys, POINTS[point])
                    if size is None or stop != RETURNED:
                        bad += 1
                    emit(who, name, "pick", point, keys, members, "", size, data, stop)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tprobe\tpoint\tkeys\tmembers\tanswer\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
