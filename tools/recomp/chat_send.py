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


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    s = Seat(install, packet, 0)
    import step4
    answer_wtoi(step4)
    rig = Rig(s)
    leaders = s.mem.u32(symbol(install, LEADERS))
    at = rig.step4.FRAME_STACK + 0x1000
    rows, bad = [], 0
    for who, live, allies, muted in TABLES:
        pokes = s.seat(who) + [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET),
                               (s.package + 0x10, struct.pack("<h", 0)),
                               (s.game + NUM_NATIONS, struct.pack("<i", len(live)))]
        for k in range(8):
            rec = leaders + k * LEADER_SIZE
            flags = s.mem.u32(rec) & ~1 | (k in live)
            both = {who, *allies}
            pokes.append((rec, struct.pack("<I", flags)))
            pokes.append((rec + DIPLOS, struct.pack("<8i", *(2 if k in both and j in both else 0 for j in range(8)))))
            pokes.append((rec + CHAT_STATUS, struct.pack("<8i", *(int(j in muted) for j in range(8)))))
        for flags in (0, 1, 2, 3):
            for line in LINES if flags == 0 or len(live) == 2 else LINES[:1]:
                stop, raw = rig.run(at, 0, [], pokes + thunk(at, line, flags, leaders + who * LEADER_SIZE),
                                    (s.package + 0x10, 0x200))
                size = struct.unpack("<h", raw[:2])[0]
                bad += "returned" not in stop
                if size == 0:
                    got = ["-"] * 4
                else:
                    data = raw[2:2 + size]
                    assert data[0] == 0x44, data.hex()
                    bits, taunt, num, n = struct.unpack_from("<iiiI", data, 1)
                    got = [bits, taunt, num, repr(data[17:17 + 2 * n].decode("utf-16-le"))]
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
