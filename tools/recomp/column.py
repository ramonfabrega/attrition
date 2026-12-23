#!/usr/bin/env python3
"""column.py — the queue column's buttons, read off every packet and checked against its rule.

    python3 tools/recomp/column.py <install> <out.tsv> [packet ...]
    python3 tools/recomp/column.py --queues <install> <packet> ...

Item 5540's oracle (`docs/CLIENT_INPUT.md` §118.6, `docs/CLIENT_FIDELITY.md`
F09). `IFaceMainBase::setup_progress_buttons@0080db10` lays the column on
every rendered frame out of `IFaceButtonPool::taken_buttons`, so a packet
holds the last one laid. Nothing is run: each button of the pool whose parent
is the console and whose window id is -1 is a row,

    run  map  frame  seat  k  left  top  right  bottom  kind  type  who  object  city

`kind` the `IFaceButtonType`, `type` the `TypeIndex` (-1 for a wonder's
site), `k` its place in the column. A packet with no button is a row with
`k` -1. With no packet named, every `~/ron-golden/*/map-*/frame-snapshot*.bin`.

`--queues` (item 5553) prints the seat's own queues instead, an entry a line:
run, frame, building, `TypeIndex`, and 1 where the leader's `tech` bit is set,
which for a unit or a building is what the column leaves out.

**The rule, checked on every packet** (a part is printed and the exit is 1):

- *The rectangles*: the first column holds six and every later one seven, 67
  px left of the last; 45 px a button; 61 by 39 each. 1920 wide alone.
- *The top*: `draw_timers@0080b060`'s answer: 45; 32 while a rush rule past
  row 8 still bars war; 44 for each living leader whose capital's clock runs,
  under `elimination` 1; 90 with an Armageddon count; 44 for a leader whose
  wonder clock runs and 44 for one whose territory clock does, under
  `victory` 0; 44 for the time limit's clock, under `victory` 4 from frame 0
  (run2887, item 5555). In no packet, and so a reading (item 5565, §125.4):
  the chairs' 44 under `victory` 5; 16 for the seat's target, 16 for its
  hunter and 16 blank under `team_style` 2; 16 a living leader with an offer
  to the seat and 16 after them.
- *The order*: the seat's own queues, then the sites by leader from the
  seat's own round, then the rivals' the same way.

A reading instrument: nothing here is a source, and neither a packet nor the
TSV enters the repository.
"""
import bisect
import collections
import glob
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from snapshot import Snapshot  # noqa: E402

SYMBOLS = {
    "?taken_buttons@IFaceButtonPool@@2V?$Stack@PAVIFaceButton@@@@A": "taken",
    "?console@MiscAccess@@2AAVConsole@@A": "console",
    "?leadersc@GameAccessConst@@2ABVLeaders@@B": "leaders",
    "?gamec@GameAccessConst@@2ABVGame@@B": "game",
    "?objects@GameAccess@@2AAVObjects@@A": "objects",
}
RUSH_LIST = 0xE80088  # `rush_rules.list`, as `draw_timers` :688 reads it
WINDOW_ID, PARENT, RECT = 0xC, 0x74, 0x126
WHO_AT, LEADER, LEADERS = 0x298, 0x6EEC, 8
LOST_CAPITAL, WONDERWIN, POPWIN = 0x418, 0x44C, 0x444
# `Objects`' list and count a leader; a `Build`'s queue: its count, its array,
# an entry's size and its type; the leader's `tech` bits. As `:86-:125` read them.
LISTS, LIST, COUNTS, FIRST = 0x14, 0x1C, 0x184, 2000
QUEUED, QUEUE, ENTRY, TYPE, TECH = 0x82, 0x8C, 0x14, 4, 0x6C18
FRAME, ARMAGEDDON, OPTIONS = 0x550, 0x6E0, 0xC + 0x18
STYLE, RUSH, ELIMINATION, VICTORY = 0, 0xE, 0x13, 0x14
# `LeaderData::dip`, a `Diplomacy` a leader: any_offer, treaty, offers, attacks.
DIP, DEAL = 0x692C, 0x5C
SITE = 4  # IFACEBUTTON_BUILDING, and its type -1
TOP, PITCH, ACROSS, SIZE, RIGHT = 45, 45, 67, (61, 39), 1847
COLUMNS = "run map frame seat k left top right bottom kind type who object city".split()


def symbols(install):
    out = {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in SYMBOLS:
            out[SYMBOLS[parts[1]]] = int(parts[2], 16)
    return out


class Mem:
    def __init__(self, path):
        self.s = Snapshot(path)
        self.starts = [r[0] for r in self.s.ranges]

    def read(self, a, n):
        base, size, off = self.s.ranges[bisect.bisect_right(self.starts, a) - 1]
        if not (base <= a and a + n <= base + size):
            raise KeyError(f"{a:08x}: not in the packet")
        self.s.f.seek(off + a - base)
        return self.s.f.read(n)

    def i32(self, a):
        return struct.unpack("<i", self.read(a, 4))[0]

    def u32(self, a):
        return self.i32(a) & 0xFFFFFFFF


def rect(k, top):
    column, row = (0, k) if k < 6 else ((k - 6) // 7 + 1, (k - 6) % 7)
    left, y = RIGHT - ACROSS * column, top + PITCH * row
    return left, y, left + SIZE[0], y + SIZE[1]


def offered(m, seat, other):
    """`other`'s offer to `seat` is up, as `draw_timers` :1399 to :1420 asks it."""
    mine = struct.unpack("<23i", m.read(seat[1] + DIP + other[0] * DEAL, DEAL))
    asks = mine[2] != -1 or any(mine[3:9]) or any(mine[15:])
    return asks and m.i32(other[1] + DIP + seat[0] * DEAL + 4) != 0


def column_top(m, g, seat):
    game, leaders = m.u32(g["game"]), m.u32(g["leaders"])
    info, frame = m.read(game + OPTIONS, 0x1E), m.i32(game + FRAME)
    at = [leaders + who * LEADER for who in range(LEADERS)]
    living = [a for a in at if m.u32(a) & 3 == 3]
    top = TOP
    if info[RUSH] > 8 and frame < m.i32(m.u32(RUSH_LIST) + info[RUSH] * 0x58 + 0x3C) * 900:
        top += 32
    if info[ELIMINATION] == 1:
        top += 44 * sum(m.i32(a + LOST_CAPITAL) != 0 for a in living)
    if m.i32(game + ARMAGEDDON) != 0:
        top += 90
    if info[VICTORY] == 0:
        top += 44 * any(m.i32(a + WONDERWIN) != 0 for a in living)
        top += 44 * any(m.i32(a + POPWIN) != 0 for a in living)
    if info[VICTORY] in (4, 5):
        top += 44
    rivals = [(i, a) for i, a in enumerate(at) if i != seat and a in living]
    if info[STYLE] == 2:
        top += 16 * (1 + bool(rivals) + bool(rivals and at[seat] in living))
    lines = sum(offered(m, (seat, at[seat]), r) for r in rivals)
    return top + 16 * (lines + bool(lines))


def one(path, g, fields):
    run, where = path.split(os.sep)[-3:-1]
    try:
        m = Mem(path)
    except Exception as e:  # a take cut short: no ranges to read
        return run, None, [f"{run}: not read, {type(e).__name__}: {e}"]
    console = m.u32(g["console"])
    seat = m.i32(console + WHO_AT)
    head = (run, where, m.s.frame, seat)
    pool, _, n, _ = struct.unpack("<4I", m.read(g["taken"], 16))
    rows, bad = [], []
    for b in struct.unpack(f"<{n}I", m.read(pool, 4 * n)) if n else ():
        if m.u32(b + PARENT) == console and m.i32(b + WINDOW_ID) == -1:
            left, right, top, bottom = struct.unpack("<4h", m.read(b + RECT, 8))
            rows.append((left, top, right, bottom) + tuple(m.i32(b + f) for f in fields))
    if rows:
        top = column_top(m, g, seat)
        for k, r in enumerate(rows):
            if r[:4] != rect(k, top):
                bad.append(f"{run}: button {k} at {r[:4]}, the rule's {rect(k, top)}")
    order = []
    for kind, ty, who, *_ in (r[4:] for r in rows):
        site = kind == SITE and ty == -1
        order.append((1 if site else 0 if who == seat else 2, (who - seat) % LEADERS))
    if order != sorted(order):
        bad.append(f"{run}: the order is {order}")
    return run, [head + (k,) + r for k, r in enumerate(rows)] or [head + (-1,) + ("",) * 9], bad


def queues(path, g):
    m = Mem(path)
    run, seat = path.split(os.sep)[-3], m.i32(m.u32(g["console"]) + WHO_AT)
    objects, leader = m.u32(g["objects"]), m.u32(g["leaders"]) + seat * LEADER
    built = m.u32(objects + LISTS + seat * LIST)
    for o in range(FIRST, m.i32(objects + COUNTS + seat * 4)):
        b = m.u32(built + 4 * o)
        for k in range(m.read(b + QUEUED, 1)[0]):
            t = struct.unpack("<h", m.read(m.u32(b + QUEUE) + k * ENTRY + TYPE, 2))[0]
            had = m.read(leader + TECH + (t >> 3), 1)[0] >> (t & 7) & 1
            print(run, m.s.frame, o, t, had, sep="\t")


def button_fields():
    """`IFaceButton`'s own offsets, off the export's type records."""
    want, inside = {}, False
    for line in open(os.path.expanduser("~/ghidra-projects/decomp/types.txt")):
        if line.startswith("struct /rise.pdb/IFaceButton "):
            inside = True
        elif inside and not line.strip():
            break
        elif inside and len(line.split()) > 2:
            want[line.split()[-1]] = int(line.split()[0], 16)
    return [want[k] for k in ("type", "t", "who", "o", "city")]


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    if argv[1] == "--queues":
        g = symbols(argv[2])
        for p in argv[3:]:
            queues(p, g)
        return 0
    install, out = argv[1:3]
    packets = argv[3:] or sorted(glob.glob(os.path.expanduser("~/ron-golden/*/map-*/frame-snapshot*.bin")))
    g, fields = symbols(install), button_fields()
    lengths, parts, unread = collections.Counter(), [], []
    with open(out, "w") as f:
        f.write("\t".join(COLUMNS) + "\n")
        for _, rows, bad in (one(p, g, fields) for p in packets):
            if rows is None:
                unread += bad
                continue
            parts += bad
            lengths[sum(r[4] >= 0 for r in rows)] += 1
            f.writelines("\t".join(map(str, r)) + "\n" for r in rows)
    print("\n".join(unread + parts))
    held = sum(n for k, n in lengths.items() if k)
    print(f"{sum(lengths.values())} packets, {held} with a column, {sum(k * n for k, n in lengths.items())} buttons, "
          f"{len(parts)} parted, {len(unread)} not read -> {out}")
    print("buttons a column: " + ", ".join(f"{k}: {n}" for k, n in sorted(lengths.items())))
    return 1 if parts or not held else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
