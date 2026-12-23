#!/usr/bin/env python3
"""ally_orders.py — `chat_set` and `ping` run by their own handlers, on a packet.

    uv run --locked --project tools/emu python tools/recomp/ally_orders.py <install> <frame-snapshot.bin> <out.tsv>

Item 5530's oracle (`docs/LEADERS.md` §9.7). A row enters `CommandPackage::process_chat_set@009458e0` or
`process_ping@009453f0` whole, on a package of player 0's laid on the scratch stack, and reads what it wrote.

The ping's rows stand leader 1 up as player 0's computer ally with two armies of no group (so `Army::send_here`
moves the army's own words and orders nobody), at (5000, 5000) and (9000, 9000), and ping (6000, 7000). Each row bends
one term. The console sits at leader 2, so the answer's line is not said; `Leader::receive_ping@006b95f0`, the mark on
the map, is answered `ret`. A run that did not return is counted and fails the tool.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from chat_send import CHAT_STATUS, DIPLOS, LEADER_SIZE, LEADERS  # noqa: E402
from right_drag import Seat  # noqa: E402

CHAT_SET, PING, RECEIVE_PING = 0x9458E0, 0x9453F0, 0x6B95F0
LAST_TAUNT, TAUNT_FRAME, FRAME = 0x354, 0x374, 0x550
ARMY_LISTS = 0xC09710  # `armies + 0x10`, a pointer to a leader's sixteen `Army *`, a leader each 0x1c
AT = (6000, 7000)
# name, then what it bends: request, age, alliance (0 to 1, 1 to 0), own chat_status, sender human, ally human, captains
PINGS = [
    ("asked", {}), ("age_225", {"age": 225}), ("age_226", {"age": 226}), ("food", {"request": 1}),
    ("never_asked", {"request": 0}), ("one_way", {"allied": (2, 1)}), ("other_way", {"allied": (1, 2)}),
    ("own_status_1", {"own": 1}), ("own_status_2", {"own": 2}), ("a_computer_s", {"human": 0}),
    ("a_human_ally", {"ally_human": 4}), ("no_captain", {"captains": (0, 0)}), ("far_has_nine", {"captains": (1, 9)}),
]


def answer_strrchr(step4):
    """`strrchr` (cdecl) on the log's file name, which holds no backslash: null."""
    class Stubs(step4.Stubs):
        def handle(self, name):
            if name != "strrchr":
                return super().handle(name)
            self.ret(0, 0)
            return True
    step4.Stubs = Stubs


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    s = Seat(install, packet, 0)
    import step4
    answer_strrchr(step4)
    rig = Rig(s)
    leaders = s.mem.u32(symbol(install, LEADERS))
    at = rig.step4.FRAME_STACK + 0x1000
    command = at + 0x40
    rows, bad = [], 0
    package = [(at, struct.pack("<IiiihH", 0, 0, 1, -1, 0, 0)), (RECEIVE_PING, b"\xc2\x10\x00")] + s.seat(2)

    def add(stop, *cells):
        nonlocal bad
        bad += "returned" not in stop
        rows.append("\t".join(map(str, cells)) + f"\t# {stop}")
        print(rows[-1], flush=True)

    for status in ([0, 1, 2, 0, 1, 2, 0, 1], [2] * 8, [0, 3, 255, 0, 0, 0, 0, 0]):
        stop, raw = rig.run(CHAT_SET, at, [command], package + [(command, bytes([0x45, *status]))],
                            (leaders + CHAT_STATUS, 32))
        add(stop, "chat_set", ",".join(map(str, status)), ",".join(map(str, struct.unpack("<8i", raw))))

    listed = s.mem.u32(ARMY_LISTS + 0x1C)
    armies = [s.mem.u32(listed + 4 * k) for k in range(16)]
    frame = struct.unpack("<i", struct.pack("<I", s.mem.u32(s.game + FRAME)))[0]
    for name, bend in PINGS:
        row = {"request": 16, "age": 11, "allied": (2, 2), "own": 0, "human": 4, "ally_human": 0,
               "captains": (1, 1), **bend}
        pokes = list(package) + [(command, struct.pack("<Bii", 0x32, *AT))]
        for k in range(8):
            rec = leaders + k * LEADER_SIZE
            human = {0: row["human"], 1: row["ally_human"]}.get(k, 0)
            flags = s.mem.u32(rec) & ~0x705 | (k < 3) | human | 0x100
            pokes += [(rec, struct.pack("<I", flags)), (rec + LAST_TAUNT, bytes(64)),
                      (rec + DIPLOS, struct.pack("<8i", *(2 if j == k else 1 for j in range(8)))),
                      (rec + CHAT_STATUS, bytes(32))]
        one = leaders + LEADER_SIZE
        pokes += [(leaders + DIPLOS + 4, struct.pack("<i", row["allied"][0])),
                  (one + DIPLOS, struct.pack("<i", row["allied"][1])),
                  (leaders + CHAT_STATUS, struct.pack("<i", row["own"])),
                  (one + LAST_TAUNT, struct.pack("<i", row["request"])),
                  (one + TAUNT_FRAME, struct.pack("<i", frame - row["age"]))]
        for k, a in enumerate(armies):
            pokes.append((a, struct.pack("<h", int(k in (3, 5)))))
        for a, p, n in zip((armies[3], armies[5]), (5000, 9000), row["captains"]):
            pokes += [(a + 0x14, struct.pack("<i", n)), (a + 0x24, bytes(8)), (a + 0x38, struct.pack("<2i", p, p)),
                      (a + 0x96, bytes(2))]
        got = []
        for a in (armies[3], armies[5]):
            stop, raw = rig.run(PING, at, [command], pokes, (a + 0x28, 0x18))
            hold, _, _, _, x, y = struct.unpack("<6i", raw)
            got.append(f"{hold},{x},{y}")
        add(stop, "ping", name, *got)
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
