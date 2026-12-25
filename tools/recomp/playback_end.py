#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""playback_end.py — a playback's end under each value of its preference, and the watcher's speed keys, on a packet.

    uv run tools/recomp/playback_end.py <install> <frame-snapshot.bin> <out.tsv>

Item 5637's oracle (`docs/CLIENT_INPUT.md` §144).

- **end**: `RecordGame::read_package@00952d90(local_package, -1, -1, last)` run
  whole over a file at its end, `semaphore[0]` a playback's (`0x10`), a paused
  network one's (`0x14`) and a decided one's (`0x50`), the profile's
  `PlaybackContinue` absent, 0, 1 and 2. `prefs2_get`, `Prefs::get` and the
  strings run; the host's two profile functions are answered here: absent gives
  the caller's own fallback back, as `GetPrivateProfileStringW` does. The file
  is a `gz_stream` at its end (`+0x3c` 1, mode `r`), and `File::close` is
  answered, the disk's, as `file_exist` is (1). Two controls: a file not at its end, whose read comes
  back empty, and `last` 1, the second read of one turn.
- **halt**, **move**: `Options::do_halt@0071c580` and the right press's
  `Console::right_click@007c4e70` on open ground, the seat's Citizen
  selected, under the semaphore that end left: the bytes the person's key and
  press write. A press the gate refuses is handed to `Console::left_click@
  007c3bc0`, a pick, which is answered: it draws.
- **asks**: `CommandManager::check_accept_issue@00940a70` under it, what a chat
  and a diplomacy order ask.
- **speed**: `TurnControl::issue_speed_up@00956bf0` and `issue_speed_down@
  00956b90` from each speed, the clock not asked for held at 2, under a
  playback, a live game, and the game that end leaves; then `get_frame_timing@
  00957920` on what stands.

    case world input | semaphore answer asked written package speed playback_speed ms stop

A reading instrument: nothing here is a source, and neither the packet nor the
TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from box_walk import RET4, SOUND_GLOBAL_PLAY, Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from recall_keys import ADD_MESSAGE, LOG_SAY  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, RET, SELECT_X, SOUND_PLAY, SOUND_STUB, Seat, objects_of, pixel  # noqa: E402
from right_press import DRAG_FORM, DRAG_X2  # noqa: E402

READ_PACKAGE, FILE_CLOSE, FILE_EXIST, GZREAD = 0x952D90, 0xA2DC70, 0xA2D0A0, 0x509140
DO_HALT, RIGHT_CLICK, LEFT_CLICK, CHECK_ACCEPT_ISSUE = 0x71C580, 0x7C4E70, 0x7C3BC0, 0x940A70
SPEED_UP, SPEED_DOWN, FRAME_TIMING = 0x956BF0, 0x956B90, 0x957920
RECORD_GAME, TURN_CONTROL = "?record_game@@3URecordGame@@A", "?turn_control@@3VTurnControl@@A"
GET_PROFILE, WRITE_PROFILE = "_kernel32_GetPrivateProfileStringW_Ptr", "_kernel32_WritePrivateProfileStringW_Ptr"
GZFILE, FILE, GZ_EOF, GZ_MODE = 0x40, 0x44, 0x3C, 0x5C  # `RecordGame::file`, `gz_stream`
SPEED = 0x30  # `TurnControl::speed`, then `playback_speed`
WHO = 1
PREFS = {"absent": None, "0": "0", "1": "1", "2": "2"}


def word(v):
    return struct.pack("<I", v & 0xFFFFFFFF)


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
    s = Seat(install, packet, WHO)
    rig = Rig(s)
    uc = rig.uc
    record, turn = symbol(install, RECORD_GAME), symbol(install, TURN_CONTROL)
    scratch = rig.step4.FRAME_STACK + 0x1000
    get_at, write_at, gz = scratch, scratch + 0x10, scratch + 0x100
    asked, wrote, held = [], [], [None]

    def wide(at):
        text = b""
        while (c := bytes(uc.mem_read(at + len(text), 2))) != b"\0\0":
            text += c
        return text.decode("utf-16-le")

    def answer(uc, at, _size, _):
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret, *a = struct.unpack("<7I", uc.mem_read(esp, 28))
        if at == get_at:
            fallback = wide(a[2]) if a[2] else ""
            asked.append(f"[{wide(a[0])}] {wide(a[1])} else {fallback!r} of {os.path.basename(wide(a[5]))}")
            text = fallback if held[0] is None else held[0]
            uc.mem_write(a[3], (text + "\0").encode("utf-16-le"))
            pops, eax = 24, len(text)
        else:
            wrote.append(f"{wide(a[1])}={wide(a[2])}")
            pops, eax = 16, 1
        uc.reg_write(UC_X86_REG_EAX, eax)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + pops)
        uc.reg_write(UC_X86_REG_EIP, ret)

    for at in (get_at, write_at):
        uc.hook_add(UC_HOOK_CODE, answer, begin=at, end=at)
    rows, bad = [], 0
    base = s.seat(WHO) + [
        (FILE_CLOSE, RET), (LEFT_CLICK, bytes([0xC2, 8, 0])), (FILE_EXIST, b"\xb8\x01\0\0\0\xc3"),
        (GZREAD, b"\x31\xc0\xc3"), (INIT_THREAD_NOTIFY, RET), (SOUND_PLAY, SOUND_STUB),
        (SOUND_GLOBAL_PLAY, RET4),
        (symbol(install, LOG_SAY), bytes([0xC2, 0x28, 0])), (symbol(install, ADD_MESSAGE), bytes([0xC2, 0x28, 0])),
        (symbol(install, GET_PROFILE), word(get_at)), (symbol(install, WRITE_PROFILE), word(write_at)),
        (s.package + 0x10, struct.pack("<h", 0))]

    def run(case, world, key, entry, this, args, pokes):
        nonlocal bad
        asked.clear()
        wrote.clear()
        stop, (sem, pack, clocks) = rig.run(entry, this, args, base + pokes, [
            (s.semaphore, 4), (s.package + 0x10, 0x40), (turn + SPEED, 8)])
        bad += "returned" not in stop
        eax = struct.unpack("<i", struct.pack("<I", uc.reg_read(UC_X86_REG_EAX)))[0]
        size = struct.unpack("<h", pack[:2])[0]
        speeds = struct.unpack("<ii", clocks)
        rows.append("\t".join(map(str, (
            case, world, key, "|", sem.hex(), eax, "; ".join(asked) or "-", "; ".join(wrote) or "-",
            pack[2:2 + size].hex() or "-", *speeds, "" if "returned" in stop else stop))))
        return sem, eax, speeds

    held_sem = bytes(uc.mem_read(s.semaphore, 4))
    group = s.groups + WHO * GROUP_SIZE
    one = [(group + 0xC, struct.pack("<i", 1)), (group + 0x49, bytes([0, WHO])), (group + 0x8CC, struct.pack("<h", 0))]
    ends = {}
    x, y = next((x, y) for o, _, _, x, y in objects_of(s.mem, s.g["objects"], WHO) if o == 0)
    x, y = x + 600, y + 600
    px, py = pixel(rig.m, x, y)

    def orders(world, key, sem):
        """The key's order, the press's, and what the other two ask."""
        live = [(s.semaphore, sem)] + one
        run("halt", world, key, DO_HALT, s.console, [], live)
        run("move", world, key, RIGHT_CLICK, s.console, [], live + [
            (s.console + SELECT_X, struct.pack("<iiii", px, py, px, py)), (s.console + DRAG_X2, struct.pack("<ii", x, y)),
            (s.console + DRAG_FORM, struct.pack("<ii", 0, 50))])
        run("asks", world, key, CHECK_ACCEPT_ISSUE, s.package, [], live)

    for bits in (0x10, 0x14, 0x50):
        sem = [(s.semaphore, bytes([bits]) + held_sem[1:])]
        for pref, text in PREFS.items():
            held[0] = text
            for name, eof, last in (("at its end", 1, 0), ("not at its end", 0, 0), ("at its end, read again", 1, 1)):
                stream = bytearray(0x80)
                stream[GZ_EOF], stream[GZ_MODE] = eof, ord("r")
                after, _, _ = run("end", f"{bits:#04x}, {name}", pref, READ_PACKAGE, record, [s.package, -1, -1, last], sem + [
                    (gz, bytes(stream)), (record + GZFILE, word(gz)), (record + FILE, word(0))])
                if eof and not last:
                    ends[bits, pref] = after
                    orders(f"after {bits:#04x}", pref, after)
    orders("live", "-", bytes([0]) + held_sem[1:])
    for name, sem in (("playback", bytes([0x10]) + held_sem[1:]), ("live", bytes([0]) + held_sem[1:]),
                      ("after the end", ends[0x10, "absent"])):
        for key, entry in (("up", SPEED_UP), ("down", SPEED_DOWN)):
            for v in range(5):
                clocks = (2, v) if name == "playback" else (v, 2)
                pokes = [(s.semaphore, sem), (turn + SPEED, struct.pack("<ii", *clocks))]
                _, _, speeds = run("speed", name, f"{key} from {v}", entry, turn, [], pokes)
                run("timing", name, f"{key} from {v}", FRAME_TIMING, turn, [],
                               pokes + [(turn + SPEED, struct.pack("<ii", *speeds))])
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
