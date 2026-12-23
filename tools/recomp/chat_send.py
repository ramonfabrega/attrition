#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""chat_send.py — who a chat line reaches and what is put ahead of it, on a packet.

    uv run tools/recomp/chat_send.py <install> <frame-snapshot.bin> <out.tsv>

Item 5497's oracle (`docs/CLIENT_INPUT.md` §117.1). `LeaderOut::issue_chat
@006d2c50(line, flags)` is run whole on the packet, the `CommandManager::
issue_chat@00942b10` under it too, and the package it wrote is decoded
(`rondata::commands`' `Chat`). The console's seat, the live leaders, their
`diplos` (2 an ally, both ways) and the seat's `chat_status` are poked by the
row; `Game::num_nations` is the live count. The packet's own string table
serves the prefixes, printed as they come: the TSV stays outside the repo.

    who  live  allies  muted  flags  line  bits  taunt  taunt_num  text  # stop

    uv run tools/recomp/chat_send.py <install> <frame-snapshot.bin> <out.tsv> --screen

Item 5541's half: the arm the options' `mode` picks, and Enter on the diplomacy
screens. Twenty and nineteen are the negotiation and the overview (`OptionMode`,
the PDB's); `whom` is `mode_data`. It wants a packet of eight seated leaders:
the name is the seat's own `Player::name`, and a slot no player holds spells
player 0's.

- **send**: `issue_chat` as above with `mode` and `mode_data` poked;
- **key**: the packet's own `IFaceDiplo` or `IFaceDiploNeg`, its edit box given
  the line by `EditBox::set_text`, then `IFaceDiploBase::on_key_click@008017f0`
  whole. After the package: the box's length and caret, `mode` and `mode_data`.

    case  mode  whom  who  live  allies  muted  flags|key  line  bits  taunt  taunt_num  text  after  # stop

`--beaten` in its place (item 5545) is 19 of those rows with leader 2 defeated
as `Leader::defeat@006ecb00` leaves its flags: still seated, so still in `live`.
"""
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from right_drag import INIT_THREAD_NOTIFY, RET, SOUND_PLAY, SOUND_STUB, Seat  # noqa: E402

ISSUE, STRING, NUM_NATIONS = 0x6D2C50, 0xA1EDD0, 0x6A0
ON_KEY_CLICK, SET_TEXT, PLAY_CATEGORY, PLAY_SOUND = 0x8017F0, 0x530F70, 0x97F340, 0x97F770
SCREENS = {19: 0xB29BF8, 20: 0xB355BC}  # `IFaceDiplo`'s and `IFaceDiploNeg`'s vftables
FIND_EDIT, CHAT_ID, BUFFER_LEN, CARET = 0x70, 0x265C, 0x284 + 8, 0x2F0
INT_STR_ARRAY = "?int_str_array@@3PAVStringTable@@A"
LEADERS = "?leadersc@GameAccessConst@@2ABVLeaders@@B"
LEADER_SIZE, CHAT_STATUS, DIPLOS = 0x1BBB * 4, 0x54, 0x74
LINES = ["hi", " hi ", "*hi", "!hi", ";hi", ":hi", "@hi", "*;hi", "123 go", "-1", "*", " "]
# (who, live slots, allies of who, slots who has muted)
TABLES = [
    (0, (0, 1), (), ()), (1, (0, 1), (), ()), (0, (0, 1), (1,), ()),
    (0, (0, 1, 2, 3), (), ()), (1, (0, 1, 2, 3), (2,), ()), (1, (0, 1, 2, 3), (0, 2, 3), ()),
    (0, (0, 2, 5), (5,), ()), (0, (0, 1, 2, 3), (1,), (2, 3)), (0, (0, 1, 2, 3), (1,), (1,)),
    (0, (0, 1, 2, 3), (1,), (2,)), (0, (0, 1, 2, 3), (1, 2), (2, 3)), (0, (0, 1), (), (1,)),
]


def answer_wtoi(step4):
    """`_wtoi` (cdecl): the leading spaces, a sign and the digits after it."""
    class Stubs(step4.Stubs):
        def handle(self, name):
            if name != "_wtoi":
                return super().handle(name)
            p, text = self.arg(0), ""
            while (c := bytes(self.uc.mem_read(p + 2 * len(text), 2)).decode("utf-16-le", "replace")) != "\0":
                text += c
            got = re.match(r"\s*([+-]?\d+)", text)
            self.ret(0, int(got.group(1)) & 0xFFFFFFFF if got else 0)
            return True
    step4.Stubs = Stubs


def thunk(at, line, flags, leader):
    """`String s(line); leader->issue_chat(&s, flags)`, as machine code."""
    text = at + 0x100
    code = b"\x68" + struct.pack("<I", text) + b"\xb9" + struct.pack("<I", at + 0x80)
    code += b"\xb8" + struct.pack("<I", STRING) + b"\xff\xd0"
    code += b"\x68" + struct.pack("<I", flags) + b"\x68" + struct.pack("<I", at + 0x80)
    code += b"\xb9" + struct.pack("<I", leader) + b"\xb8" + struct.pack("<I", ISSUE) + b"\xff\xd0\xc3"
    return [(at, code), (text, line.encode("utf-16-le") + b"\0\0")]


def table(s, leaders, who, live, allies, muted, beaten=()):
    """The pokes of one table: who is seated, allied, muted and defeated."""
    pokes = s.seat(who) + [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET),
                           (s.package + 0x10, struct.pack("<h", 0)),
                           (s.game + NUM_NATIONS, struct.pack("<i", len(live)))]
    for k in range(8):
        rec = leaders + k * LEADER_SIZE
        flags = s.mem.u32(rec) & ~1 | (k in live)
        if k in beaten:  # `Leader::defeat@006ecb00`: 2 cleared, 0x40 set, 1 as it was
            flags = flags & ~2 | 0x40
        both = {who, *allies}
        pokes.append((rec, struct.pack("<I", flags)))
        pokes.append((rec + DIPLOS, struct.pack("<8i", *(2 if k in both and j in both else 0 for j in range(8)))))
        pokes.append((rec + CHAT_STATUS, struct.pack("<8i", *(int(j in muted) for j in range(8)))))
    return pokes


def decoded(raw):
    """The package's one `Chat`, or dashes for none."""
    size = struct.unpack("<h", raw[:2])[0]
    if size == 0:
        return ["-"] * 4
    data = raw[2:2 + size]
    assert data[0] == 0x44, data.hex()
    bits, taunt, num, n = struct.unpack_from("<iiiI", data, 1)
    assert size == 19 + 2 * n, data.hex()  # the terminator too
    return [bits, taunt, num, repr(data[17:17 + 2 * n].decode("utf-16-le"))]


def screen_cases():
    """`(case, mode, whom, who, live, allies, muted, flags or key, line)`."""
    four, plain = (0, 1, 2, 3), (0, (0, 1, 2, 3), (1,), ())
    for mode in range(21):
        yield ("send", mode, 2, *plain, 0, "hi")
    for whom in (1, 2, 3):
        for line in LINES:
            yield ("send", 20, whom, *plain, 0, line)
    for mode, whom in ((20, 2), (19, 2), (0, 2), (0, -1)):
        for flags in range(7):
            yield ("send", mode, whom, *plain, flags, "hi")
    for flags in (0, 4):
        yield ("send", 20, 2, 0, four, (1,), (2,), flags, "hi")  # the one leader muted
        yield ("send", 20, 2, 0, four, (1,), (1, 3), flags, "hi")  # the others muted
        yield ("send", 20, 2, 0, (0, 1, 3), (1,), (), flags, "hi")  # out of the game
        yield ("send", 20, 2, 1, four, (2,), (), flags, "hi")  # another seat, an ally
        yield ("send", 20, 5, 0, (0, 2, 5), (), (), flags, "hi")
        yield ("send", 20, 1, 0, (0, 1), (), (), flags, "hi")  # two nations
        yield ("send", 20, 0, *plain, flags, "hi")  # the seat itself
    # One hearer of three or more, a muted member of its kind (5497a).
    for allies, muted in (((1, 2), (2, 3)), ((1,), (1, 2)), ((1, 2), (1, 3)), ((), (1, 3)), ((), (1, 2))):
        yield ("send", 0, -1, 0, four, allies, muted, 0, "hi")
        yield ("send", 19, -1, 0, four, allies, muted, 0, " hi ")
    for mode in (20, 19):
        for key in (0x0D, 0x1000D, 0x2000D, 0x4000D):
            yield ("key", mode, 2, *plain, key, "hi")
        for line in ("", " ", " hi ", "*hi", ";hi", ":hi", "@hi", "cheat hi", "123 go"):
            yield ("key", mode, 2, *plain, 0x0D, line)
        yield ("key", mode, 2, 0, four, (1,), (2,), 0x0D, "hi")
        yield ("key", mode, 2, 0, (0, 1, 3), (1,), (), 0x0D, "hi")


def beaten_cases():
    """[`screen_cases`]'s row with leader 2 defeated (item 5545): the plain box, both screens, their Enter."""
    four, plain = (0, 1, 2, 3), (0, (0, 1, 2, 3), (1,), ())
    for mode in (0, 19, 20):
        for flags in (0, 1, 2, 3, 4):
            yield ("send", mode, 2, *plain, flags, "hi")
    yield ("send", 0, -1, 0, four, (1, 2), (2, 3), 0, "hi")  # 5497a's, the defeated one muted
    yield ("send", 0, -1, 0, four, (1, 2), (1, 3), 0, "hi")  # 5497a's, the defeated one the hearer
    for mode in (20, 19):
        yield ("key", mode, 2, *plain, 0x0D, "hi")


def find_screens(s):
    """The packet's one object of each screen's class."""
    got = {}
    for base, size, _ in s.snap.ranges:
        raw = s.snap.read(base, size)
        for mode, vt in SCREENS.items():
            at = raw.find(struct.pack("<I", vt))
            while at >= 0:
                if (base + at) % 4 == 0 and base + at not in got.setdefault(mode, []):
                    got[mode].append(base + at)
                at = raw.find(struct.pack("<I", vt), at + 1)
    assert all(len(got.get(m, [])) == 1 for m in SCREENS), got
    return {m: v[0] for m, v in got.items()}


def key_thunk(at, line, key, screen, edit):
    """`String s(line); edit->set_text(&s); screen->on_key_click(0, key)`."""
    text, held = at + 0x100, at + 0x80
    code = b"\x68" + struct.pack("<I", text) + b"\xb9" + struct.pack("<I", held)
    code += b"\xb8" + struct.pack("<I", STRING) + b"\xff\xd0"
    code += b"\x68" + struct.pack("<I", held) + b"\xb9" + struct.pack("<I", edit)
    code += b"\xb8" + struct.pack("<I", SET_TEXT) + b"\xff\xd0"
    code += b"\x68" + struct.pack("<I", key) + b"\x6a\x00" + b"\xb9" + struct.pack("<I", screen)
    code += b"\xb8" + struct.pack("<I", ON_KEY_CLICK) + b"\xff\xd0\xc3"
    return [(at, code), (text, line.encode("utf-16-le") + b"\0\0")]


def screen_rows(install, s, rig, leaders, at, out, cases, beaten=()):
    from attack_ground_keys import OPTIONS
    from panel_keys import MODE
    options = s.mem.u32(symbol(install, OPTIONS))
    objects = find_screens(s)
    chat_id = s.mem.u32(s.mem.u32(symbol(install, INT_STR_ARRAY)) + 0x10) + CHAT_ID
    edits = {}
    for mode, obj in objects.items():
        find = s.mem.u32(SCREENS[mode] + FIND_EDIT)
        # `push 0; push -1; push id; mov ecx, obj; mov eax, find; call eax; mov [at + 0xf0], eax; ret`
        code = b"\x6a\x00\x6a\xff\x68" + struct.pack("<I", chat_id) + b"\xb9" + struct.pack("<I", obj)
        code += b"\xb8" + struct.pack("<I", find) + b"\xff\xd0\xa3" + struct.pack("<I", at + 0xF0) + b"\xc3"
        stop, raw = rig.run(at, 0, [], [(at, code)], (at + 0xF0, 4))
        edits[mode] = struct.unpack("<I", raw)[0]
        print(f"# mode {mode}: the screen {obj:08x}, its edit box {edits[mode]:08x} ({stop})")
        assert "returned" in stop and edits[mode], "no edit box"
    rows, bad = [], 0
    for case, mode, whom, who, live, allies, muted, what, line in cases:
        pokes = table(s, leaders, who, live, allies, muted, beaten) + [
            # Bit 0x10 returns from `issue_chat` at once and 4 is the net's road: a live solo game has neither.
            (s.semaphore, bytes([s.held_semaphore & ~0x14])),
            (options + MODE, struct.pack("<ii", mode, whom)),
            (PLAY_CATEGORY, b"\xc2\x04\x00"), (PLAY_SOUND, b"\xc2\x04\x00")]
        dump = [(s.package + 0x10, 0x200), (options + MODE, 8)]
        if case == "send":
            pokes += thunk(at, line, what, leaders + who * LEADER_SIZE)
        else:
            pokes += key_thunk(at, line, what, objects[mode], edits[mode])
            dump += [(edits[mode] + BUFFER_LEN, 2), (edits[mode] + CARET, 4)]
        stop, raw = rig.run(at, 0, [], pokes, dump)
        bad += "returned" not in stop
        after = "mode %d whom %d" % struct.unpack("<ii", raw[1])
        if case == "key":
            after += " box %d caret %d" % (struct.unpack("<H", raw[2])[0], struct.unpack("<i", raw[3])[0])
        show = lambda slots: "".join(map(str, slots)) or "-"  # noqa: E731
        cells = [case, mode, whom, who, show(live), show(allies), show(muted), hex(what) if case == "key" else what,
                 repr(line), *decoded(raw[0]), after]
        rows.append("\t".join(map(str, cells)) + f"\t# {stop}")
        print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# case\tmode\twhom\twho\tlive\tallies\tmuted\tflags|key\tline\tbits\ttaunt\ttaunt_num\ttext\tafter\tstop\n"
                + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    assert any("\t-\t-\t-\t-\t" not in r for r in rows), "every row sent nothing: the rig is blind"
    return 1 if bad else 0


def main(argv):
    screen, beaten = "--screen" in argv, "--beaten" in argv
    argv = [a for a in argv if a not in ("--screen", "--beaten")]
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    s = Seat(install, packet, 0)
    import step4
    answer_wtoi(step4)
    rig = Rig(s)
    leaders = s.mem.u32(symbol(install, LEADERS))
    at = rig.step4.FRAME_STACK + 0x1000
    if beaten:
        return screen_rows(install, s, rig, leaders, at, out, beaten_cases(), (2,))
    if screen:
        return screen_rows(install, s, rig, leaders, at, out, screen_cases())
    rows, bad = [], 0
    for who, live, allies, muted in TABLES:
        pokes = table(s, leaders, who, live, allies, muted)
        for flags in (0, 1, 2, 3):
            for line in LINES if flags == 0 or len(live) == 2 else LINES[:1]:
                stop, raw = rig.run(at, 0, [], pokes + thunk(at, line, flags, leaders + who * LEADER_SIZE),
                                    (s.package + 0x10, 0x200))
                bad += "returned" not in stop
                got = decoded(raw)
                cells = [who, "".join(map(str, live)), "".join(map(str, allies)) or "-",
                         "".join(map(str, muted)) or "-", flags, repr(line), *got]
                rows.append("\t".join(map(str, cells)) + f"\t# {stop}")
                print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# who\tlive\tallies\tmuted\tflags\tline\tbits\ttaunt\ttaunt_num\ttext\tstop\n" + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
