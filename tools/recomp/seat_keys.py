#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""seat_keys.py — alt and a nation's digit, and an F key in a revealed game, on a packet.

    uv run tools/recomp/seat_keys.py <install> <frame-snapshot.bin> <out.tsv>
    uv run tools/recomp/seat_keys.py <install> <frame-snapshot.bin> <out.tsv> --under <seat>

Item 5523's oracle (`docs/CLIENT_INPUT.md` §116.7): `Console::on_key_down@
007cc210(key)` run whole, as `recall_keys.py` runs it, for the two arms its table
did not reach. The seat is slot 1's, the game's one human, a pick armed.

- **nation**: alt and each digit, under each of [`WORLDS`]: who is met, seated
  (`leader_flags & 1`), active (2), human (4), and `semaphore[0]`;
- **seat**: F1 to F8 on empty slots with `semaphore[0]`'s reveal (2) or decided
  (`0x40`) bit, and with neither;
- **order**: with the console on leader n and its object 2000 selected,
  `GroupOut::issue_halt@0070ad70`: the package it writes, and who it names;
- **out** (item 5543): F1 to F8 with the seat's `Player::flags` lost (`0x80`)
  or gone (`0x10`), and a tournament's bits with each;
- **home**: the seat back from a computer's console: alt and each digit, and an
  F key whose slot of leader 0's holds that leader's group or is empty.

- **--under** (item 5552, §122.3, the pass's `fkey_end.py` with the seat an
  argument): the end window `Window::modal`, with the `~` console the key capture
  and without, each key through `get_key_window` and `Window::on_key`, and a
  digit's character through `on_char`. The last column says whether
  `Console::on_key_down` was entered.

    case world key | who play mode mode_data spot group(who:members) camera sounds package stop

A reading instrument: nothing here is a source, and neither the packet nor the
TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from attack_ground_keys import OPTIONS  # noqa: E402
from box_walk import RET4, SELECTION_SOUND, SOUND_GLOBAL_PLAY, Rig  # noqa: E402
from panel_keys import MODE, NUM, SPOT, STUBS  # noqa: E402
from panels import GROUP_SIZE, PLAY_AT, WHO_AT  # noqa: E402
from recall_keys import (A, ADD_MESSAGE, CAMERA, C, DRAGGING, HOT, HOT_SIZE, LEADER_SIZE, LEADERS, LOC, LOG_SAY,  # noqa: E402
                         ON_KEY_DOWN, S, STRING_CLOSE, STRING_NEW, UPDATE_TRANSFORMS)
from right_drag import FLAGS_AT, INIT_THREAD_NOTIFY, PLAYER_SIZE, PLAYERS_AT, RET, SOUND_PLAY, SOUND_STUB, Seat  # noqa: E402

WHO, MET, ISSUE_HALT, OPT = 1, 0x94, 0x70AD70, 0x7C
GET_KEY_WINDOW, ON_KEY, ON_CHAR = 0xA4F5B0, 0xA54EF0, 0xA54EC0
WINDOW_GLOBALS = {"?key_capture@Window@@2PAV1@A": "capture", "?modal@Window@@2PAV1@A": "modal",
                  "?modal_count@Window@@2HA": "count", "?focus@Window@@2PAV1@A": "focus",
                  "?console_win@MiscAccess@@2PAVConsoleWin@@A": "console", "?end_game_win@@3VEndGameWin@@A": "end"}
WINDOW_FLAGS, TRANSLATE_IMPORT = 8, 0xC8DC78
MEMBERS, OWNER, INFO_FLAGS = 0x8CC, 0x4A, 0x20


def under_the_console(install, s, rig, run, world, empty, no_slots, rows):
    """`--under`'s cases: the keys as the message pump hands them out."""
    from unicorn import UC_HOOK_CODE
    g, m = {}, s.mem
    with open(install + "/sbl/rise_z.map", encoding="latin-1") as f:
        for line in f:
            p = line.split()
            if len(p) >= 3 and p[1] in WINDOW_GLOBALS:
                g[WINDOW_GLOBALS[p[1]]] = int(p[2], 16)
    console, end, at = m.u32(g["console"]), g["end"], rig.step4.FRAME_STACK + 0x1000
    word = lambda v: struct.pack("<I", v & 0xFFFFFFFF)  # noqa: E731
    ask = b"\xb8" + word(GET_KEY_WINDOW) + b"\xff\xd0\x89\xc1"

    def pump(vk, ch):
        code = ask + b"\x6a\x01\x68" + word(vk) + b"\xb8" + word(ON_KEY) + b"\xff\xd0"
        if ch:
            code += ask + b"\x68" + word(ch) + b"\xb8" + word(ON_CHAR) + b"\xff\xd0"
        return [(at, code + b"\xc3"), (at + 0x80, b"\x31\xc0\xc2\x08\x00"), (TRANSLATE_IMPORT, word(at + 0x80))]

    asked = []
    rig.uc.hook_add(UC_HOOK_CODE, lambda *_: asked.append(1), begin=ON_KEY_DOWN, end=ON_KEY_DOWN)
    keys = [(f"F{k + 1}", 0x70 + k, 0) for k in range(8)] + [("ctrl F2", 0x71 | C, 0), ("shift F3", 0x72 | S, 0)]
    keys += [(f"alt {d}", 0x30 + d | A, 0x30 + d) for d in range(4)]
    for name, sem in (("live", 0), ("decided", 0x40), ("reveal", 2)):
        for capture in (console, 0):
            for key, vk, ch in keys:
                asked.clear()
                run("end window open", f"{name}, capture {'console' if capture else 'none'}", key, at, 0, [],
                    world(sem=sem) + empty + no_slots + pump(vk, ch) + [
                        (g["capture"], word(capture)), (g["modal"], word(end)), (g["count"], word(1)), (g["focus"], word(0)),
                        (console + WINDOW_FLAGS, word(m.u32(console + WINDOW_FLAGS) & ~0x19 | bool(capture))),
                        (end + WINDOW_FLAGS, word(m.u32(end + WINDOW_FLAGS) & ~0x19 | 1))])
                rows[-1] += "\t" + ("asked" if asked else "never asked")


def written(out, rows, bad):
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


def main(argv):
    global WHO
    under = len(argv) == 5 and argv[3] == "--under"
    if len(argv) != 3 and not under:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    if under:
        WHO = int(argv[4])
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_ESP
    s = Seat(install, packet, WHO)
    rig, m = Rig(s), s.mem
    options, camera = m.u32(symbol(install, OPTIONS)), m.u32(symbol(install, CAMERA))
    hot, leaders = m.u32(symbol(install, HOT) + 0x10), m.u32(symbol(install, LEADERS))
    sounds = []

    def heard(uc, at, _size, _):
        sounds.append("sel" if at == SELECTION_SOUND else
                      str(struct.unpack("<i", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0]))

    for at in (SELECTION_SOUND, SOUND_GLOBAL_PLAY):
        rig.uc.hook_add(UC_HOOK_CODE, heard, begin=at, end=at)
    flags = [m.u32(leaders + w * LEADER_SIZE) for w in range(8)]
    met = [m.u32(leaders + WHO * LEADER_SIZE + MET + 4 * w) for w in range(8)]
    print("leader_flags", [hex(f) for f in flags], "met", met, "semaphore", hex(s.held_semaphore))

    def world(sem=0, flag=None, unmet=(), seat=WHO):
        """The pokes of one world: `flag` `{leader: flags' low three bits}`."""
        low = {w: (7 if w == WHO else 3) if flags[w] & 1 else 0 for w in range(8)} | (flag or {})
        return s.seat(seat) + STUBS + [
            (SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET), (SELECTION_SOUND, RET), (SOUND_GLOBAL_PLAY, RET4),
            (s.semaphore, bytes([s.held_semaphore & ~0xD6 | sem])), (s.console + DRAGGING, struct.pack("<I", 0)),
            (options + NUM, struct.pack("<ii", 0, 1)), (options + MODE, struct.pack("<i", 0)),
            (options + OPT, struct.pack("<i", 9)), (s.package + 0x10, struct.pack("<h", 0)),
            (UPDATE_TRANSFORMS, RET), (STRING_NEW, b"\x89\xC8" + RET4), (STRING_CLOSE, RET),
            (symbol(install, LOG_SAY), bytes([0xC2, 0x28, 0])), (symbol(install, ADD_MESSAGE), bytes([0xC2, 0x28, 0])),
            (camera + LOC, struct.pack("<ff", 8000, 8000))] + [
            (leaders + w * LEADER_SIZE, struct.pack("<I", flags[w] & ~7 | low[w])) for w in range(8)] + [
            (leaders + WHO * LEADER_SIZE + MET + 4 * w, struct.pack("<I", met[w] & ~1 | (w not in unmet))) for w in range(8)]

    rows, bad = [], 0

    def body(who, members):
        g = s.groups + who * GROUP_SIZE
        return [(g + 0xC, struct.pack("<i", len(members))), (g + 0x18, struct.pack("<ii", 0, 0)),
                (g + 0x49, bytes([int(bool(members) and members[0] >= 2000), who]))] + (
                    [(g + MEMBERS, struct.pack(f"<{len(members)}h", *members))] if members else [])

    def run(case, name, key, entry, this, args, pokes):
        nonlocal bad
        sounds.clear()
        stop, (who, play, mode, spot, groups, cam, pack) = rig.run(entry, this, args, pokes, [
            (s.console + WHO_AT, 4), (s.console + PLAY_AT, 4), (options + MODE, 8), (options + SPOT, 4),
            (s.groups, 8 * GROUP_SIZE), (camera + LOC, 8), (s.package + 0x10, 0x100)])
        bad += "returned" not in stop
        one = lambda b: struct.unpack("<i", b[:4])[0]  # noqa: E731
        p = one(play)
        g = groups[p * GROUP_SIZE:(p + 1) * GROUP_SIZE]
        n = struct.unpack_from("<i", g, 0xC)[0]
        held = f"{g[OWNER]}:" + ",".join(map(str, struct.unpack_from(f"<{n}h", g, MEMBERS))) if n > 0 else "-"
        size = struct.unpack("<h", pack[:2])[0]
        rows.append("\t".join(map(str, (
            case, name, key, "|", one(who), p, *struct.unpack("<ii", mode), one(spot), held,
            "%g,%g" % struct.unpack("<ff", cam), " ".join(sounds) or "-", pack[2:2 + size].hex() or "-",
            "" if "the frame returned" in stop else stop))))

    empty = body(WHO, [1])
    no_slots = [(hot + i * HOT_SIZE + 0xC, struct.pack("<i", 0)) for i in range(144)]
    no_slots += [(hot + i * HOT_SIZE + 0x9D8, struct.pack("<i", 0)) for i in range(144)]
    if under:
        under_the_console(install, s, rig, run, world, empty, no_slots, rows)
        return written(out, rows, bad)
    seated = [w for w in range(8) if flags[w] & 1]
    other = next(w for w in seated if w != WHO)
    last = seated[-1]
    worlds = {
        "plain": {}, "unmet": {"unmet": (other,)}, "inactive": {"flag": {other: 1}},
        "unseated": {"flag": {other: 0}}, "human": {"flag": {other: 7}}, "last human": {"flag": {last: 7}},
        "decided": {"sem": 0x40}, "decided, inactive": {"sem": 0x40, "flag": {other: 1}},
        "reveal": {"sem": 2}, "teams": {"sem": 0x80}}
    for name, w in worlds.items():
        for d in range(10):
            run("nation", name, f"alt {d}", ON_KEY_DOWN, s.console, [0x30 + d | A], world(**w) + empty)
    for mod, bits in (("alt shift", A | S), ("alt ctrl", A | C)):
        run("nation", "plain", f"{mod} 1", ON_KEY_DOWN, s.console, [0x31 | bits], world() + empty)
    for name, w in (("plain", {}), ("reveal", {"sem": 2}), ("decided", {"sem": 0x40}),
                    ("reveal, inactive", {"sem": 2, "flag": {other: 1}})):
        for held, slots in (("empty slots", no_slots), ("own slots", [])):
            for k in range(8):
                run("seat", f"{name}, {held}", f"F{k + 1}", ON_KEY_DOWN, s.console, [0x70 + k], world(**w) + empty + slots)
    for k in range(8):
        run("seat", "reveal, shift", f"F{k + 1}", ON_KEY_DOWN, s.console, [0x70 + k | S], world(sem=2) + empty + no_slots)
    # Back from a computer's console: the digits and F keys pressed there.
    for k in range(8):
        run("back", f"reveal, on {other}", f"F{k + 1}", ON_KEY_DOWN, s.console, [0x70 + k], world(sem=2, seat=other) + body(other, [2000]))
    for d in range(3):
        run("back", f"reveal, on {other}", f"{d}", ON_KEY_DOWN, s.console, [0x30 + d], world(sem=2, seat=other) + body(other, [2000]))
        run("back", f"reveal, on {other}", f"ctrl {d}", ON_KEY_DOWN, s.console, [0x30 + d | C], world(sem=2, seat=other) + body(other, [2000]))
    for sem in (0, 2, 0x40):
        for w in seated:
            run("order", f"sem {sem:#x}", f"halt on {w}", ISSUE_HALT, s.groups + w * GROUP_SIZE, [], world(sem=sem, seat=w) + body(w, [2000]))
    # The seat out of the game (`Player::is_over`), and the same in a tournament.
    at, info = s.game + PLAYERS_AT + WHO * PLAYER_SIZE + FLAGS_AT, s.game + INFO_FLAGS
    for name, bits, sem, more in (("over, 0x80", 0x80, 0, 0), ("over, 0x10", 0x10, 0, 0), ("over, 0x100", 0x100, 0, 0),
                                  ("over, a tournament", 0x80, 4, 0x80), ("over, multiplayer", 0x80, 4, 0)):
        for k in range(8):
            pokes = world(sem=sem) + empty + no_slots
            held = next((struct.unpack("<H", v)[0] for a, v in reversed(pokes) if a == at), m.u32(at) & 0xFFFF)
            pokes += [(at, struct.pack("<H", held | bits)), (info, struct.pack("<I", m.u32(info) & ~0x80 | more))]
            run("out", name, f"F{k + 1}", ON_KEY_DOWN, s.console, [0x70 + k], pokes)
    for sem in (0, 2, 0x40):
        far = world(sem=sem, seat=other) + body(other, [2000])
        far += [(leaders + other * LEADER_SIZE + MET + 4 * w, struct.pack("<I", 1)) for w in range(8)]
        for d in range(10):
            run("home", f"sem {sem:#x}, on {other}", f"alt {d}", ON_KEY_DOWN, s.console, [0x30 + d | A], far)
        for k in range(8):
            run("home", f"sem {sem:#x}, on {other}, empty slots", f"F{k + 1}", ON_KEY_DOWN, s.console, [0x70 + k], far + no_slots)
    return written(out, rows, bad)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
