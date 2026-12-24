#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""get_target.py — each leader's one target under the assassin's rule, run by the original on a packet.

    uv run --locked --project tools/emu python tools/recomp/get_target.py <install> <frame-snapshot.bin> <out.tsv>
    uv run --locked --project tools/emu python tools/recomp/get_target.py <install> --lists <frame-snapshot.bin>...

Item 5606's oracle (`docs/RECGAME.md` §243). `LeaderData::get_target@006da000` is entered for each of the eight leaders,
unstubbed, with `Game::start_list` (`+0x65c`) and its inverse `start_index` (`+0x67c`) poked to each of `LISTS`, and
every leader's `leader_flags` low two bits to one of the 256 sets of the living. A leader out of the set has 0, 1 or 2 in them by its
seat, so each of the three values that are not 3 is refused. A row is

    list  living  the eight answers, by seat

`living` in hex, seat 0 the low bit. A run that did not return fails the tool. `--lists` prints each packet's own
`start_list` with whether `start_index` is its inverse: the list the original drew, for ours to be held to.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from chat_send import LEADER_SIZE, LEADERS  # noqa: E402
from right_drag import Seat  # noqa: E402

GET_TARGET, START_LIST, START_INDEX = 0x6DA000, 0x65C, 0x67C
RETURNED = "stopped: the frame returned"
# The identity, and the two assassin rows' own (§239.3).
LISTS = [(0, 1, 2, 3, 4, 5, 6, 7), (3, 2, 5, 4, 7, 6, 1, 0), (5, 4, 7, 6, 1, 0, 3, 2)]


def ints(v):
    return struct.pack("<8i", *v)


def lists(install, packets):
    for path in packets:
        try:
            s = Seat(install, path, 0)
            own = [s.mem.u32(s.game + START_LIST + 4 * k) for k in range(8)]
            index = [s.mem.u32(s.game + START_INDEX + 4 * k) for k in range(8)]
        except Exception as e:  # a packet of another shape: named, and the rest go on
            print(f"{path.split('/')[-3]}\tnot read: {type(e).__name__} {e}", flush=True)
            continue
        inverse = sorted(own) == list(range(8)) and all(index[own[k]] == k for k in range(8))
        print(f"{path.split('/')[-3]}\t{' '.join(map(str, own))}\t{'inverse' if inverse else index}", flush=True)


def main(argv):
    if len(argv) >= 3 and argv[1] == "--lists":
        return lists(argv[0], argv[2:])
    if len(argv) != 3:
        sys.exit(__doc__)
    from unicorn.x86_const import UC_X86_REG_EAX
    install, packet, out = argv
    s = Seat(install, packet, 0)
    rig = Rig(s)
    leaders = s.mem.u32(symbol(install, LEADERS))
    rows = []
    for own in LISTS:
        index = [own.index(k) for k in range(8)]
        for living in range(256):
            pokes = [(s.game + START_LIST, ints(own)), (s.game + START_INDEX, ints(index))]
            for k in range(8):
                rec = leaders + k * LEADER_SIZE
                low = 3 if living >> k & 1 else k % 3
                pokes.append((rec, struct.pack("<I", s.mem.u32(rec) & ~3 | low)))
            answers = ""
            for k in range(8):
                stop, _ = rig.run(GET_TARGET, leaders + k * LEADER_SIZE, [], pokes, (leaders, 4))
                if stop != RETURNED:
                    sys.exit(f"{own} {living:02x} leader {k}: {stop}")
                answers += str(rig.uc.reg_read(UC_X86_REG_EAX))
            rows.append(f"{''.join(map(str, own))}\t{living:02x}\t{answers}")
    with open(out, "w") as f:
        f.write("# `LeaderData::get_target@006da000` run on a packet: tools/recomp/get_target.py\n")
        f.write("\n".join(rows) + "\n")
    print(f"{out}: {len(rows)} rows, {8 * len(rows)} runs, each returned")


if __name__ == "__main__":
    main(sys.argv[1:])
