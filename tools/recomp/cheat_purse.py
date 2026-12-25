#!/usr/bin/env python3
"""cheat_purse.py — the purse's two cheats run by their own handlers, on a packet, with every write listed.

    uv run --locked --project tools/emu python tools/recomp/cheat_purse.py <install> <frame-snapshot.bin> <out.tsv>

Item 5664's oracle (`docs/RECGAME.md` §266). A row enters `CommandPackage::process_cheat_increase_buckets@00944c50` or
`process_cheat_zero_buckets@00944b80` whole, on a package of player 0's laid on the scratch stack, for each leader the
packet seats, on the packet's purse and on one poked to -5, 0, 7, 999, 98,999 and 2,000,000, and prints the six
buckets before and after, then what the run left changed outside the stack: the leader's own fields, the scrambled
block's, `game`'s, the image's statics by address, and the heap's words (the line's text) by their count. `MessageWin::add_message` (the line on the screen) is answered `ret`,
and so is the sound. A run that did not return is counted and fails the tool.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from advance_keys import symbol  # noqa: E402
from ally_orders import answer_strrchr  # noqa: E402
from box_walk import Rig  # noqa: E402
from chat_send import LEADER_SIZE, LEADERS  # noqa: E402
from right_drag import Seat  # noqa: E402

UP, ZERO, ADD_MESSAGE = 0x944C50, 0x944B80, 0x7E9FB0
ENCRYPT, KEY = 0x6EB8, 0x8221
POKED = (-5, 0, 7, 999, 98_999, 2_000_000)
BLOCK = 0x200  # the scrambled block's bytes named by offset
IMAGE_END = 0x1400000
ADD_MESSAGE_ARGS = 10  # `ret 0x28` at 007ea1bd


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    s = Seat(install, packet, 0)
    import step4
    answer_strrchr(step4)
    rig = Rig(s)
    uc, st = rig.uc, rig.step4
    leaders = s.mem.u32(symbol(install, LEADERS))
    at = st.FRAME_STACK + 0x1000
    command = at + 0x40
    ret = b"\xc2" + struct.pack("<H", ADD_MESSAGE_ARGS * 4)
    rows, bad = [], 0
    # The run's own log of what it overwrote, kept before the rig puts it back.
    seen = {}

    def words(raw):
        return ",".join(str(struct.unpack("<i", struct.pack("<I", w ^ KEY))[0]) for w in struct.unpack("<6I", raw))

    def changed(count):
        """`{address: (before, after)}` of the bytes the run left changed, past the pokes' own entries."""
        first = {}
        for a, old in rig.undo[count:]:
            for k, b in enumerate(old):
                first.setdefault(a + k, b)
        now = {a: uc.mem_read(a, 1)[0] for a in first}
        return {a: (b, now[a]) for a, b in first.items()
                if b != now[a] and not st.FRAME_STACK <= a < st.FRAME_STACK + st.FRAME_STACK_SIZE}

    for who in range(8):
        rec = leaders + who * LEADER_SIZE
        if not s.mem.u32(rec) & 1:
            continue
        block = s.mem.u32(rec + ENCRYPT)
        for purse in (None, POKED):
            for name, entry, op in (("increase", UP, 0x41), ("zero", ZERO, 0x42)):
                pokes = [(at, struct.pack("<IiiihH", 0, 0, 1, -1, 0, 0)), (ADD_MESSAGE, ret),
                         (command, struct.pack("<Bi", op, who))]
                if purse:
                    pokes.append((block, struct.pack("<6I", *((v & 0xFFFFFFFF) ^ KEY for v in purse))))
                was = bytes(uc.mem_read(block, 24)) if not purse else pokes[-1][1]
                seen.clear()
                write, rig.write = rig.write, None

                def keep(a, old, write=write):
                    if not seen:
                        seen.update({0: None, **changed(len(pokes) + 1)})
                    write(a, old)

                rig.write = keep
                stop, raw = rig.run(entry, at, [command], pokes, (block, 24))
                rig.write = write
                seen.pop(0, None)
                bad += "returned" not in stop
                rest, heap = {}, set()
                for a in sorted(seen):
                    if block <= a < block + BLOCK:
                        key = f"encrypt+{(a - block) & ~3:#x}"
                    elif rec <= a < rec + LEADER_SIZE:
                        key = f"leader+{(a - rec) & ~3:#x}"
                    elif s.game <= a < s.game + 0x4000:
                        key = f"game+{a - s.game:#x}"
                    elif a < IMAGE_END:
                        key = f"{a & ~3:08x}"
                    else:
                        heap.add(a & ~3)
                        continue
                    rest[key] = seen[a]
                rows.append("\t".join([str(who), "packet" if not purse else "poked", name, words(was), words(raw),
                                       " ".join([*rest, f"heap:{len(heap)}"])]) + f"\t# {stop}")
                print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows; {bad} run(s) that did not return")
    return 1 if bad or not rows else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
