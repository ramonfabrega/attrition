#!/usr/bin/env python3
"""drag_form.py — the original's left press during a right drag, on a packet.

    python3 tools/recomp/drag_form.py <install> <frame-snapshot.bin> <out.tsv> [--who N] [--empty]

Item 5418's oracle (`docs/CLIENT_INPUT.md` §82, `docs/CLIENT_FIDELITY.md`
F09). `Console::down@007cd8f0` with `param_3` 0 (the left button) while
`dragging` is 2 (the right button's drag alone) asks
`Console::is_dragging_formation@007c62c0`, and when it answers yes writes
`drag_form = (drag_form + 1) % 5` and returns. No logger dumps `drag_form`,
and no recording holds both buttons. So the presses are run under
`step4.py` on a packet's own state, chained on one machine with `--then`
(each entry a fresh stack, the same `this` and the same arguments), and
then `Console::on_right_up@007cd3c0`, the release, whose package is read
back as `right_drag.py` reads it.

The seat, the select group (one land unit of the slot that is neither a
plane nor a trader, so the release reaches the facing move), `dragging` 2,
`drag_x`/`drag_y`, `select_x`/`select_y` and the package's size are
`right_drag.Seat.drag`'s pokes. On top of them each case pokes
`drag_form`/`drag_form_mod` `+0x2e0` (the right press's
`get_form`/`get_form_mod_option`), `clicking` `+0x2f0` (0 once the drag
has passed `click_drag_right_sensitive`, 1 before), `cursors.cursor`
(`?cursors@@3VCursors@@A` `+0x18`) and `player_profile.prefs`
(`?player_profile@@3UPlayerProfile@@A` `+0x34`). The press's pixel and the
release's are the call's arguments; `down` reads `param_1`/`param_2` only
with `dragging` 0, so they are inert here.

Rows, one a case:

    frame  who  case  member  presses  form0  clicking  cursor  prefs  form_after  dragging_after  size  data  stop

`form_after`/`dragging_after` are the console's words after the presses,
before the release (a run with `--dump` of `+0x2dc`), and `stop` leads with
the select group's count after the whole chain. The last two rows chain
`Console::on_left_up@007cde90` before or after the release; `data` is the
release's package after its 2-byte size, hex. A reading instrument: nothing
here is a source, and neither the packet nor the TSV enters the repository.

**`--empty`** (item 5448, §87.3): `Console::down`'s right press over a select
group whose count (`+0xC`) is 0, outside the editor (`semaphore[1] & 8`).
Each link of the chain carries its own `param_3` (`step4.py --then
HEX@x,y,button`), so a right press and then a left press run on one
machine. After each case the console's words from `dragging` to
`select_y2` are read (`+0x2dc`, 0x5c bytes), poked first to sentinels so
a word the chain did not write reads as poked. Rows:

    frame  who  case  chain  dragging  clicking  drag_x  drag_y  select_x  select_y  size  group  stop

`chain` names each link (`R`/`L` a right or left press with its pixel,
`r`/`l` a release). The `counted` cases are the same chain over a
one-unit group, the arm that does run: a perturbation that shows the
reading is not blind. **A run is counted only on `the frame returned`.**

**Both modes' rows are pinned**, the default's by `FORM_ROWS` (item 5489;
before it a changed form passed) and these (`EMPTY_ROWS`, item 5455, the pass of 2026-12-20's
reader B F4): a row that parts from its pin is counted bad and the exit is
1, so the table in §87.3 and §95 is the tool's and not a reaped TSV's.
Item 5455 (§95.2) adds the arms reader C read: a left press and then a
right press over a counted group (C1), its `on_right_up`, and a right press
and a left press over a group whose `who` byte (`+0x4a`) is another slot's
(C6), beside the same chain over the slot's own.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from right_drag import (CARAVAN, CLICKING, DRAG_FORM, DRAG_X, DRAGGING, ON_RIGHT_UP, PLANES, SELECT_X,  # noqa: E402
                        SELECT_X2, SOUND_PLAY, SOUND_STUB, Seat, objects_of)
from panels import GROUP_SIZE  # noqa: E402

DOWN, ON_LEFT_UP = 0x7CD8F0, 0x7CDE90
CURSORS_AT, CURSOR_AT = 0xE8A760, 0x18
PROFILE_AT, PREFS_AT = 0xECD030, 0x34
MERCHANT_FLEET = 0x13E
# Land units only: the types under `0x192` that are no ship, read off the
# object's own `COUNT_DOMAIN` would need the type table; the caller picks a
# member by type below and names it in the row.
PRESS, RELEASE = (500, 400), (540, 425)
# `Window::update_cursor@00a502e0` (cdecl, no arguments) answered `ret`: a
# press that does not cycle calls `Cursors::set(-1)`, which shows the
# pointer through it, and the pointer's image is renderer state no packet
# holds (it faulted at `00a5030f` before the stub). `Cursors::set` still
# writes `cursors.cursor`.
UPDATE_CURSOR, UPDATE_CURSOR_STUB = 0xA502E0, bytes([0xC3])
RETURNED = "stopped: the frame returned"
# `GameAccessConst::gamec` and its `semaphore.ptr` (`Console::down`'s
# `testb $0x8, 0x821(%eax)` at `7cda12`: byte 1 of the word at `+0x820`).
GAMEC_AT, SEMAPHORE_AT = 0xC061E8, 0x820
# `--empty`: the console's words read after each chain, `dragging` (`+0x2dc`)
# to `select_y2` (`+0x334`), and the sentinels poked over them first.
WORDS_AT, WORDS_LEN = 0x2DC, 0x5C
SENT_DRAG, SENT_SELECT = (30000, 20000), (111, 222)
LEFT = (620, 470)
# `--empty`'s pins: (dragging, clicking, drag_x, drag_y, select_x, select_y,
# size), run1164's packet, frame 4528, slot 1 (items 5448, 5455).
POKED = (*SENT_DRAG, *SENT_SELECT)
EMPTY_ROWS = {
    "right": (0, 0, *POKED, 0),
    "right_left": (1, 1, 4920, 31970, *LEFT, 0),
    "right_rightup": (0, 0, *POKED, 0),
    "right_left_rightup": (0, 0, 4920, 31970, *LEFT, 0),
    "counted_right": (2, 1, 4035, 31849, *PRESS, 0),
    "counted_right_left_0x400": (3, 1, 4035, 31849, *PRESS, 0),
    "counted_rightup": (0, 0, *POKED, 0),
    # Item 5455 (§95.2): the left held first, then the right (C1); the
    # cycle over the slot's own group and over another slot's (C6).
    "counted_left_right": (3, 1, 4920, 31970, *LEFT, 0),
    "counted_left_right_rightup": (0, 0, 4920, 31970, *LEFT, 0),
    "counted_right_left": (2, 1, 4035, 31849, *PRESS, 0),
    "foreign_right_left": (3, 1, 4035, 31849, *PRESS, 0),
}


def _moved(form, width, pixel="0730750000204e0000", tail="01000000000041ae01"):
    """The release's package: `group(1: 0)`, then the `move_to`, whose tail
    is `set_angle`'s order, the form and the width."""
    return "000101000007" + pixel[2:] + tail + f"02{form:02x}{width:02x}00"


# The default mode's pins: (form_after, dragging_after, size, data), the
# same packet and seat, member 0 (item 5489; `docs/CLIENT_INPUT.md` §82.2,
# whose table these are). A cycle past 4 is form 0 again; a press before
# the drag's slop is `right_click`'s move at the release's point; `dragging`
# 3 issues nothing.
FORM_ROWS = {
    "none": (0, 2, 27, _moved(0, 50)),
    "one": (1, 2, 27, _moved(1, 50)),
    "two": (2, 2, 27, _moved(2, 50)),
    "four": (4, 2, 27, _moved(4, 50)),
    "five": (0, 2, 27, _moved(0, 50)),
    "six": (1, 2, 27, _moved(1, 50)),
    "from_three": (0, 2, 27, _moved(0, 50)),
    "from_nine": (0, 2, 27, _moved(0, 50)),
    "width_kept": (3, 2, 27, _moved(3, 70)),
    "clicking_cursor_none": (1, 2, 27, "00010100000705110000ad7c000000000000000000000102013200"),
    "clicking_cursor_14": (0, 3, 0, ""),
    "cursor_14_dragged": (1, 2, 27, _moved(1, 50)),
    "prefs_400": (0, 3, 0, ""),
    "left_up_then_right_up": (1, 2, 27, _moved(1, 50)),
    "right_up_then_left_up": (1, 2, 27, _moved(1, 50)),
}


def parts(pins, name, vals):
    """`vals` against `name`'s pin: "" where they agree, else the mark the
    row carries. A case with no pin parts: a new row lands with its own."""
    pin = pins.get(name)
    if pin is None:
        return "\t# no pin"
    return "" if pin == vals else f"\t# parts from the pin {pin}"


def run(s, member, presses, form0, width0, clicking, cursor, prefs, release=None):
    group = s.groups + s.who * GROUP_SIZE
    pokes = s.seat(s.who) + [
        (group + 0xC, struct.pack("<I", 1)), (group + 0x49, bytes([0, s.who])),
        (group + 0x8CC, struct.pack("<h", member)),
        (s.console + DRAGGING, struct.pack("<I", 2)), (s.console + CLICKING, struct.pack("<I", clicking)),
        (s.console + DRAG_FORM, struct.pack("<ii", form0, width0)),
        (s.console + DRAG_X, struct.pack("<ii", 30000, 20000)),
        (s.console + SELECT_X, struct.pack("<ii", *PRESS)),
        (s.console + SELECT_X2, struct.pack("<ii", *RELEASE)),
        (CURSORS_AT + CURSOR_AT, struct.pack("<i", cursor)),
        (PROFILE_AT + PREFS_AT, struct.pack("<I", prefs)),
        (s.package + 0x10, struct.pack("<h", 0)),
    ]
    exe = os.path.join(s.install, "riseofnations.exe")

    def go(entries, dump):
        cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--this", f"{s.console:x}",
               "--args", f"{RELEASE[0]},{RELEASE[1]},0", "--max-insns", "20000000",
               "--entry", f"{entries[0]:x}", "--dump", f"{dump[0]:x}+0:{dump[1]}"]
        for e in entries[1:]:
            cmd += ["--then", f"{e:x}"]
        for va, v in [(SOUND_PLAY, SOUND_STUB), (UPDATE_CURSOR, UPDATE_CURSOR_STUB)] + pokes:
            cmd += ["--poke", f"{va:x}={v.hex()}"]
        lines = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
        stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
        at = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {dump[0]:08x}+")), None)
        if at is None:
            return None, stop
        raw = bytes.fromhex("".join(ln.split()[1] for ln in lines[at + 1:at + 1 + (dump[1] + 15) // 16]
                                    if len(ln.split()) > 1))
        return raw, stop

    # The presses alone, the console's words after them.
    if presses:
        raw, stop = go([DOWN] * presses, (s.console + DRAGGING, 16))
        if raw is None:
            return None
        dragging, form, _width = struct.unpack("<iii", raw[:12])
    else:
        dragging, form, stop = 2, form0, "stopped: no press"
    # The presses, then the release: the package.
    raw, stop2 = go([DOWN] * presses + (release or [ON_RIGHT_UP]), (s.package + 0x10, 64))
    if raw is None:
        return None
    size = struct.unpack("<h", raw[:2])[0]
    # The select group's count after the whole chain: a left release that
    # selected would have changed it.
    num, _ = go([DOWN] * presses + (release or [ON_RIGHT_UP]), (group + 0xC, 4))
    count = struct.unpack("<i", num)[0] if num else None
    returned = all(st in (RETURNED, "stopped: no press") for st in (stop, stop2))
    return (form, dragging, size, raw[2:2 + max(size, 0)].hex(), f"group {count}; {stop}; {stop2}",
            RETURNED if returned else "no")


def empty(s, chain, counted, member, prefs, owner=None):
    """`--empty`'s one case: the chain of `(entry, x, y, button)` links run on
    one machine, from `dragging` 0 over a select group of count 0, or of
    one unit with `counted`. `(words, size, count, stop)`, the words the
    console's from `dragging` to `select_y2`. `owner` pokes the group's
    `who` byte (`+0x4a`), the seat's by default."""
    group = s.groups + s.who * GROUP_SIZE
    pokes = s.seat(s.who) + [
        (group + 0xC, struct.pack("<I", 1 if counted else 0)),
        (group + 0x49, bytes([0, s.who if owner is None else owner])),
        (group + 0x8CC, struct.pack("<h", member)),
        (s.console + DRAGGING, struct.pack("<I", 0)), (s.console + CLICKING, struct.pack("<I", 0)),
        (s.console + DRAG_X, struct.pack("<iiii", *SENT_DRAG, *SENT_DRAG)),
        (s.console + SELECT_X, struct.pack("<iiii", *SENT_SELECT, *SENT_SELECT)),
        (CURSORS_AT + CURSOR_AT, struct.pack("<i", -1)),
        (PROFILE_AT + PREFS_AT, struct.pack("<I", prefs)),
        (s.package + 0x10, struct.pack("<h", 0)),
    ]
    exe = os.path.join(s.install, "riseofnations.exe")
    (at, *args), rest = chain[0], chain[1:]
    out = {}
    for name, (va, n) in [("words", (s.console + WORDS_AT, WORDS_LEN)), ("package", (s.package + 0x10, 64)),
                          ("group", (group + 0xC, 4))]:
        cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--this", f"{s.console:x}",
               "--args", ",".join(str(a) for a in args), "--max-insns", "20000000",
               "--entry", f"{at:x}", "--dump", f"{va:x}+0:{n}"]
        for e, *a in rest:
            cmd += ["--then", f"{e:x}@" + ",".join(str(v) for v in a)]
        for pva, v in [(SOUND_PLAY, SOUND_STUB), (UPDATE_CURSOR, UPDATE_CURSOR_STUB)] + pokes:
            cmd += ["--poke", f"{pva:x}={v.hex()}"]
        lines = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
        stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
        k = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {va:08x}+")), None)
        if stop != RETURNED or k is None:
            return None, stop
        out[name] = bytes.fromhex("".join(ln.split()[1] for ln in lines[k + 1:k + 1 + (n + 15) // 16]
                                          if len(ln.split()) > 1))
    words = struct.unpack("<23i", out["words"][:WORDS_LEN])
    size = struct.unpack("<h", out["package"][:2])[0]
    return (words, size, struct.unpack("<i", out["group"])[0]), RETURNED


def main_empty(s, out, member, prefs0):
    """`--empty`: the right press over an empty select group (item 5448)."""
    gamec = s.mem.u32(GAMEC_AT)
    sem1 = s.mem.u32(gamec + SEMAPHORE_AT) >> 8 & 0xFF
    print(f"semaphore[1] {sem1:#x} (the editor's bit 8: {sem1 & 8})", flush=True)
    R, L = (DOWN, *PRESS, 1), (DOWN, *LEFT, 0)
    r = (ON_RIGHT_UP, *RELEASE)
    clear = prefs0 & ~0x400
    cases = [
        # (case, chain, counted, prefs)
        ("right", [R], False, clear),
        ("right_left", [R, L], False, clear),
        ("right_rightup", [R, r], False, clear),
        ("right_left_rightup", [R, L, r], False, clear),
        # The left release under `dragging` 1 is the left click's own arm;
        # on this packet it faults in `XMLNode::get_element` (a lazy load,
        # outside the packet's ranges), so its release after is the last
        # case's: `on_right_up` over `dragging` 0 with a counted group.
        # The arm that does run, over a counted group: the instrument's red.
        ("counted_right", [R], True, clear),
        ("counted_right_left_0x400", [R, L], True, clear | 0x400),
        # The release over `dragging` 0 with a counted group.
        ("counted_rightup", [r], True, clear),
        # Item 5455 (§95.2). C1: the left held first, then a right press
        # over a counted group, and its release.
        ("counted_left_right", [L, R], True, clear),
        ("counted_left_right_rightup", [L, R, r], True, clear),
        # C6: the cycle over the slot's own group, and over another's.
        ("counted_right_left", [R, L], True, clear),
        ("foreign_right_left", [R, L], True, clear),
    ]
    other = 0 if s.who != 0 else 1
    names = {DOWN: "down", ON_RIGHT_UP: "on_right_up", ON_LEFT_UP: "on_left_up"}
    rows, bad = [], 0
    for name, chain, counted, prefs in cases:
        text = " ".join(f"{names[e]}({','.join(str(v) for v in a)})" for e, *a in chain)
        got, stop = empty(s, chain, counted, member, prefs, other if name.startswith("foreign") else None)
        if got is None or stop != RETURNED:
            bad += 1
            rows.append(f"{s.snap.frame}\t{s.who}\t{name}\t{text}\t\t\t\t\t\t\t\t\t{stop}")
        else:
            words, size, count = got
            w = {off: words[(off - WORDS_AT) // 4] for off in range(WORDS_AT, WORDS_AT + WORDS_LEN, 4)}
            vals = (w[DRAGGING], w[CLICKING], w[DRAG_X], w[DRAG_X + 4], w[SELECT_X], w[SELECT_X + 4], size)
            mark = parts(EMPTY_ROWS, name, vals)
            bad += bool(mark)
            rows.append(f"{s.snap.frame}\t{s.who}\t{name}\t{text}\t" + "\t".join(map(str, vals))
                        + f"\t{count}\t{stop}{mark}")
        print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tchain\tdragging\tclicking\tdrag_x\tdrag_y\tselect_x\tselect_y\tsize\t"
                "group\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return or part from the pin")
    return 1 if bad else 0


def form_cases(cursor0, prefs0):
    """The default mode's runs; each has its pin in `FORM_ROWS`."""
    return [
        # (case, presses, form0, width0, clicking, cursor, prefs)
        ("none", 0, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("one", 1, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("two", 2, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("four", 4, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("five", 5, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("six", 6, 0, 50, 0, cursor0, prefs0 & ~0x400),
        ("from_three", 2, 3, 50, 0, cursor0, prefs0 & ~0x400),
        ("from_nine", 1, 9, 50, 0, cursor0, prefs0 & ~0x400),
        ("width_kept", 1, 2, 70, 0, cursor0, prefs0 & ~0x400),
        ("clicking_cursor_none", 1, 0, 50, 1, -1, prefs0 & ~0x400),
        ("clicking_cursor_14", 1, 0, 50, 1, 14, prefs0 & ~0x400),
        ("cursor_14_dragged", 1, 0, 50, 0, 14, prefs0 & ~0x400),
        ("prefs_400", 1, 0, 50, 0, -1, prefs0 | 0x400),
        # The left release, before the right release and after it
        # (`Console::on_left_up@007cde90`, the same two pixel arguments).
        ("left_up_then_right_up", 1, 0, 50, 0, -1, prefs0 & ~0x400, [ON_LEFT_UP, ON_RIGHT_UP]),
        ("right_up_then_left_up", 1, 0, 50, 0, -1, prefs0 & ~0x400, [ON_RIGHT_UP, ON_LEFT_UP]),
    ]


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 1
    s = Seat(install, packet, who)
    cursor0 = struct.unpack("<i", struct.pack("<I", s.mem.u32(CURSORS_AT + CURSOR_AT)))[0]
    prefs0 = s.mem.u32(PROFILE_AT + PREFS_AT)
    mine = objects_of(s.mem, s.g["objects"], who)
    land = [o for o in mine if o[1] < 0x192 and o[1] not in PLANES + (CARAVAN, MERCHANT_FLEET)]
    member = next(o for o in land if o[1] not in (0x32, 0x33)) if land else None
    if member is None:
        sys.exit("drag_form.py: no land unit of the slot on this packet")
    print(f"packet {packet}: frame {s.snap.frame}, cursor {cursor0}, prefs {prefs0:#x}, member {member[0]} "
          f"type {member[1]:#x}", flush=True)
    if "--empty" in argv:
        return main_empty(s, out, member[0], prefs0)
    cases = form_cases(cursor0, prefs0)
    rows, bad = [], 0
    for name, presses, form0, width0, clicking, cursor, prefs, *release in cases:
        got = run(s, member[0], presses, form0, width0, clicking, cursor, prefs, release[0] if release else None)
        if got is None or got[-1] != RETURNED:
            bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{member[0]}\t{presses}\t{form0}\t{clicking}\t{cursor}\t"
                        f"{prefs:#x}\t\t\t-1\t\t# no dump, or a run that did not return: {got and got[4]}")
        else:
            form, dragging, size, data, stop, _ = got
            mark = parts(FORM_ROWS, name, (form, dragging, size, data))
            bad += bool(mark)
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{member[0]}\t{presses}\t{form0}\t{clicking}\t{cursor}\t"
                        f"{prefs:#x}\t{form}\t{dragging}\t{size}\t{data}\t# width0 {width0}; {stop}{mark}")
        print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tmember\tpresses\tform0\tclicking\tcursor\tprefs\tform_after\t"
                "dragging_after\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) with no dump or that part from the pin")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
