#!/usr/bin/env python3
"""right_drag.py — the original's right drag with a plane or a trader, on a packet.

    python3 tools/recomp/right_drag.py <install> <frame-snapshot.bin> <out.tsv> [--who N]

Item 5370's oracle (`docs/CLIENT_INPUT.md` §72, `docs/CLIENT_FIDELITY.md`
F10). `Console::on_right_up@007cd3c0` with `dragging` 2 decides between a
trade, a patrol and a facing move, and no logger dumps that decision. So it
is run under `step4.py` on a packet's own state from slot `--who`'s seat
(default 1: the held packets' console is slot 0, which has no plane or
trader). The seat is poked: the console's `who` `+0x298` and `play` `+0x2a0`
to the slot, and that slot's `Player` (`gamec->info.player[N]`, `+0xc +
0x38 + N·0x8c`) given slot 0's `flags` `+0x30` and `net_player` `+0x7c`, so
`check_accept_issue`'s `is_active_connection` answers as it does for the
seat. The slot's select group (`select_groups` `+0x14`'s array, `0x9f0` a
group) is poked to hold the run's one member (`num` `+0xc`, `buildings`
`+0x49` 0, `who` `+0x4a`, `list` `+0x8cc`), the console's drag to `dragging`
2 and `clicking` 0, `drag_x`/`drag_y` `+0x308` to a ground point,
`select_x`/`select_y` `+0x328` to the press's pixel and
`select_x2`/`select_y2` `+0x330` to the release's, and
`command_manager.local_package`'s size to 0. The release's pixel is the
call's two arguments. `GetKeyState` answers 0 under `step4.py`, so the
queue is `QUEUE_NEW`. The package's bytes are read back.

A pixel over a building is `MiscAccess::world_to_screen@00583810` of its
position (`+0x10`/`+0x14`, masked with `0x63637`) at height 0, on the
packet's own camera (`tools/render/packet_points.py`'s machine). Each such
pixel is first proved: `Console::find_first_target@007c5870` with
`SEARCH_NON_ENEMY` (7, the listing's `push 7` at `7cd602`) is run from the
building owner's seat, and must answer the building's id. A run whose press
does not name its building for its owner is written as `unproved`.

`--search X0,Y0,X1,Y1,STEP` (item 5429) runs the search itself instead,
unstubbed: `find_first_target(SEARCH_NON_ENEMY)` from `--who`'s seat at
every pixel of the grid, or with `--second ID,SLOT` `find_second_target`
with `FILTER_NOT_ME` of that first end. Its bounding volumes run on the
packet; `_Init_thread_notify` is answered `ret` (below). The out file is a
map: a `legend` line per object found (letter, slot, id), then one `map`
line per grid row, `.` where the search answers −1. `--semaphore B` (item
5447) pokes `gamec->semaphore`'s first byte (`+0x814 + 0xc`) to `B` for
every run: `find_target_daemon`'s gate admits any object on `B & 0x42`
(the display reveal), so the packet's own byte against it with `0x42`
cleared says which of the search's answers the reveal admitted.

Rows, one a case:

    frame  who  case  member  member_type  press  release  size  data  stop

`case` is `plane` (a plane, the drag on the ground), `trader_enemy_market`
(a Caravan, the press on another slot's Market), `trader_own_building` (a
Caravan, the press on its own building that is no Market) and
`trader_own_market` (a Caravan, the press on its own Market, the release on
the ground). `data` is the package's bytes after its 2-byte size, hex. A
reading instrument: nothing here is a source, and neither the packet nor
the TSV enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
from panels import GROUP_SIZE, LOCAL_PACKAGE_AT, PLAY_AT, SELECT_DATA_AT, WHO_AT, Mem, globals_of  # noqa: E402
from snapshot import Snapshot  # noqa: E402

ON_RIGHT_UP = 0x7CD3C0
FIND_FIRST_TARGET = 0x7C5870
WORLD_TO_SCREEN = 0x583810
SEARCH_NON_ENEMY = 7
MASK = 0x63637
CARAVAN, MARKET = 0x3B, 0x1B4
# The aircraft the packets hold that `UnitData::is_plane` answers for: the
# fighters and bombers, no helicopter (`FLAG_HELICOPTER`); the tool asserts
# nothing about a type outside this list.
PLANES = (0x11F, 0x120, 0x122, 0x123, 0x124, 0x125, 0x126, 0x127, 0x130, 0x131)
BUILDTYPES = range(0x192, 0x21F)
# `SoundRef::play@0097fb30` (thiscall, no arguments) answered `xor eax, eax;
# ret`: the ack `on_right_up` plays before each issue reaches DirectSound,
# which no packet holds, and `on_right_up` ignores the status it returns.
SOUND_PLAY, SOUND_STUB = 0x97FB30, bytes([0x31, 0xC0, 0xC3])
# `_Init_thread_notify@0055d3c1` (cdecl, no arguments) answered `ret`
# (item 5429): `BoundingBox::distance@005440e0` builds its static
# `screen_verts` under the CRT's thread-safe static guard, whose footer
# wakes waiting threads through `WakeAllConditionVariable`, a pointer into
# the host's kernel32 the packet does not hold. No other thread waits on a
# packet, and nothing the search reads is written there.
INIT_THREAD_NOTIFY, RET = 0x55D3C1, bytes([0xC3])
# `Game::semaphore`'s first byte (`BitMask<256>` at `+0x814`, its bits at
# `+0xc`; `panels.SEMAPHORE_2_AT` is its third byte).
SEMAPHORE_AT = 0x814 + 0xC
DRAGGING, DRAG_FORM, DRAG_FORM_MOD, CLICKING = 0x2DC, 0x2E0, 0x2E4, 0x2F0
DRAG_X, SELECT_X, SELECT_X2 = 0x308, 0x328, 0x330
PLAYERS_AT, PLAYER_SIZE, FLAGS_AT, NET_PLAYER_AT = 0xC + 0x38, 0x8C, 0x30, 0x7C


def signed(v):
    return v - (1 << 32) if v & 0x80000000 else v


def objects_of(mem, objects, who):
    """(id, type, address, x, y) of every object of the slot."""
    rec = objects + who * 0x1C
    data, size = mem.u32(rec + 0x14), mem.u32(rec + 0x8)
    out = []
    for i in range(size or 0):
        p = mem.u32(data + 4 * i)
        if not p:
            continue
        tp = mem.u32(p + 0x18)
        t = mem.u32(tp + 4) if tp else None
        if t is None:
            continue
        x, y = signed(mem.u32(p + 0x10) ^ MASK), signed(mem.u32(p + 0x14) ^ MASK)
        out.append((mem.s16(p + 0xA), t, p, x, y))
    return sorted(out)


def pixel(machine, x, y):
    from packet_points import SCRATCH
    machine.call(WORLD_TO_SCREEN, (x, y, 0, 0, 0), ecx=SCRATCH, edx=SCRATCH + 4)
    return struct.unpack("<ii", machine.uc.mem_read(SCRATCH, 8))


def step4(install, packet, entry, this, args, pokes, dump=None):
    exe = os.path.join(install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, packet, "--entry", f"{entry:x}", "--this", f"{this:x}",
           "--args", ",".join(str(a) for a in args), "--max-insns", "20000000"]
    for va, v in [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET)] + pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    if dump:
        cmd += ["--dump", f"{dump[0]:x}+0:{dump[1]}"]
    out = subprocess.run(cmd, capture_output=True, text=True).stdout
    stop = next((ln for ln in out.splitlines() if ln.startswith("stopped:")), "stopped: no stop line")
    eax = next((ln for ln in out.splitlines() if ln.startswith("eax at the stop:")), "")
    return out.splitlines(), stop, eax


FIND_SECOND_TARGET = 0x7C57B0
# `step4.py`'s stop line for a run that is an answer.
RETURNED = "stopped: the frame returned"
VALID_SEARCH = 0x67DAA0


def answer(oid, who):
    """`find_*_target` (thiscall, nine stack words, `ret 0x24`) patched to
    write `who` through its first argument and answer `oid`."""
    return (bytes([0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00]) + struct.pack("<i", who) + bytes([0xB8])
            + struct.pack("<i", oid) + bytes([0xC2, 0x24, 0x00]))


class Seat:
    def __init__(self, install, packet, who):
        self.install, self.packet, self.who = install, packet, who
        self.g = globals_of(install)
        self.snap = Snapshot(packet)
        self.mem = Mem(self.snap)
        self.console = self.mem.u32(self.g["console"])
        self.game = self.mem.u32(self.g["game"])
        self.package = self.g["command_manager"] + LOCAL_PACKAGE_AT
        self.groups = self.mem.u32(self.g["select_groups"] + SELECT_DATA_AT)
        self.semaphore = self.game + SEMAPHORE_AT
        self.held_semaphore = self.mem.u8(self.semaphore)
        self.extra = []

    def seat(self, who):
        """The pokes that make slot `who` the console's seat."""
        p0 = self.game + PLAYERS_AT
        pw = p0 + who * PLAYER_SIZE
        flags = self.mem.u32(p0 + FLAGS_AT) & 0xFFFF
        net = self.mem.u32(p0 + NET_PLAYER_AT)
        return [(self.console + WHO_AT, struct.pack("<I", who)), (self.console + PLAY_AT, struct.pack("<I", who)),
                (pw + FLAGS_AT, struct.pack("<H", flags)), (pw + NET_PLAYER_AT, struct.pack("<I", net))]

    def names(self, who, press, oid):
        """Whether `find_first_target(SEARCH_NON_ENEMY)` at `press`, from
        `who`'s seat, answers `oid`."""
        out = self.console + 0x2EC  # dragged_stamp: a word the call may write
        pokes = self.seat(who) + [(self.console + SELECT_X, struct.pack("<ii", *press))]
        _, stop, eax = step4(self.install, self.packet, FIND_FIRST_TARGET, self.console,
                             [out, SEARCH_NON_ENEMY, 0, 0, 0, 0, 0, 0, 0], pokes)
        # A run that did not return names nothing, whatever `eax` held at
        # its fault (the pass of 2026-12-19's reader B F2, item 5455).
        got = int(eax.split("(")[1].rstrip(")")) if stop == RETURNED and "(" in eax else None
        return got is not None and got == oid, got, stop

    def search(self, who, press, first=None):
        """`find_first_target(SEARCH_NON_ENEMY)` at `press` from `who`'s
        seat, unstubbed: its bounding volumes run on the packet (item
        5429). With `first` `(id, slot)`, `find_second_target` at `press`
        as the release's search, `FILTER_NOT_ME` of `first`. `(id, slot)`
        it answers and writes, or `None` where the run did not return."""
        out = self.console + 0x2EC  # dragged_stamp: the slot is written here
        at = SELECT_X if first is None else SELECT_X2
        pokes = self.seat(who) + [(self.console + at, struct.pack("<ii", *press)), (out, struct.pack("<i", -7))]
        pokes += self.extra
        entry = FIND_FIRST_TARGET if first is None else FIND_SECOND_TARGET
        args = [out, SEARCH_NON_ENEMY, 0, 0, 0, 0, 0, 0, 0] if first is None else \
            [out, SEARCH_NON_ENEMY, 0, 0, first[0], first[1], 0, 0, 0]
        lines, stop, eax = step4(self.install, self.packet, entry, self.console, args, pokes, (out, 4))
        if "returned" not in stop or "(" not in eax:
            return None
        got = signed(int(eax.split("(")[1].rstrip(")")) & 0xFFFFFFFF)
        at = next(i for i, ln in enumerate(lines) if ln.startswith(f"dump {out:08x}+4"))
        whose = struct.unpack("<i", bytes.fromhex(lines[at + 1].split()[1]))[0]
        return got, whose

    def drag(self, member, press, release, ground, first=None):
        pokes = self.seat(self.who)
        if first is not None:
            pokes += [(FIND_FIRST_TARGET, answer(*first)), (FIND_SECOND_TARGET, answer(-1, -1))]
        group = self.groups + self.who * GROUP_SIZE
        pokes += [(group + 0xC, struct.pack("<I", 1)), (group + 0x49, bytes([0, self.who])),
                  (group + 0x8CC, struct.pack("<h", member)),
                  (self.console + DRAGGING, struct.pack("<I", 2)), (self.console + CLICKING, struct.pack("<I", 0)),
                  (self.console + DRAG_FORM, struct.pack("<ii", 0, 50)),
                  (self.console + DRAG_X, struct.pack("<ii", *ground)),
                  (self.console + SELECT_X, struct.pack("<ii", *press)),
                  (self.console + SELECT_X2, struct.pack("<ii", *release)),
                  (self.package + 0x10, struct.pack("<h", 0))]
        lines, stop, _ = step4(self.install, self.packet, ON_RIGHT_UP, self.console, list(release), pokes,
                               (self.package + 0x10, 64))
        at = next((i for i, ln in enumerate(lines) if ln.startswith(f"dump {self.package + 0x10:08x}+64")), None)
        # A faulted release reads as no package, never as size 0 (item 5455).
        if at is None or stop != RETURNED:
            return None, "", stop
        raw = bytes.fromhex("".join(ln.split()[1] for ln in lines[at + 1:at + 5] if len(ln.split()) > 1))
        size = struct.unpack("<h", raw[:2])[0]
        return size, raw[2:2 + max(size, 0)].hex(), stop


def search_map(s, who, box, first, out):
    """`--search X0,Y0,X1,Y1,STEP` (item 5429): the search's answer at
    every pixel of the grid, from `who`'s seat, as a map: one line of
    characters a grid row, `.` for none and a legend letter an object."""
    from concurrent.futures import ThreadPoolExecutor
    x0, y0, x1, y1, step = box
    xs, ys = range(x0, x1 + 1, step), range(y0, y1 + 1, step)
    # Eight `step4.py` at most, from the host budget (the pass of 2026-12-21).
    sys.path.append(os.path.dirname(HERE))
    import resource_budget
    with resource_budget.fanout(8, label=f"right_drag search seat {who}") as width, ThreadPoolExecutor(width) as ex:
        got = dict(zip([(x, y) for y in ys for x in xs],
                       ex.map(lambda p: s.search(who, p, first), [(x, y) for y in ys for x in xs])))
    legend, lines, bad = {}, [], 0
    for y in ys:
        row = ""
        for x in xs:
            a = got[(x, y)]
            if a is None:
                bad, row = bad + 1, row + "?"
            elif a[0] < 0:
                row += "."
            else:
                row += legend.setdefault(a, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"[len(legend)])
        lines.append(f"map\t{y}\t{row}")
    sem = next((v[0] for a, v in s.extra if a == s.semaphore), s.held_semaphore)
    head = [f"# frame {s.snap.frame}, seat {who}, {'find_second_target, first ' + str(first) if first else 'find_first_target'}"
            f", SEARCH_NON_ENEMY; x {x0}..{x1}, y {y0}..{y1}, step {step}; semaphore {sem:#04x}"
            f" (held {s.held_semaphore:#04x})"]
    head += [f"legend\t{c}\t{w}\t{o}" for (o, w), c in legend.items()]
    with open(out, "w") as f:
        f.write("\n".join(head + lines) + "\n")
    print("\n".join(head + lines))
    print(f"{len(got)} pixels to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 1
    s = Seat(install, packet, who)
    if "--semaphore" in argv:
        s.extra.append((s.semaphore, bytes([int(argv[argv.index("--semaphore") + 1], 0)])))
    if "--search" in argv:
        box = tuple(int(v) for v in argv[argv.index("--search") + 1].split(","))
        first = tuple(int(v) for v in argv[argv.index("--second") + 1].split(",")) if "--second" in argv else None
        return search_map(s, who, box, first, out)
    from callfn import Image
    from packet_points import PacketMachine
    machine = PacketMachine(Image(os.path.join(install, "riseofnations.exe")), s.snap)
    mine = objects_of(s.mem, s.g["objects"], who)
    others = [(w, o) for w in range(8) if w != who for o in objects_of(s.mem, s.g["objects"], w)]
    plane = next((o for o in mine if o[1] in PLANES), None)
    caravan = next((o for o in mine if o[1] == CARAVAN), None)
    own_market = next((o for o in mine if o[1] == MARKET), None)
    own_other = next((o for o in mine if o[1] in BUILDTYPES and o[1] != MARKET), None)
    enemy_market = next(((w, o) for w, o in others if o[1] == MARKET), None)
    rows, bad = [], 0

    def case(name, member, target, owner):
        nonlocal bad
        if member is None or target is None:
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t-1\t-1\t\t\t-1\t\t# not on this packet")
            return
        mid, mtype, _, mx, my = member
        tid, _, _, tx, ty = target
        press = pixel(machine, tx, ty)
        ok, got, stop = s.names(owner, press, tid) if owner is not None else (True, None, RETURNED)
        if not ok or stop != RETURNED:
            bad += 1
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t{mid}\t{mtype}\t{press}\t\t-1\t\t# unproved: {got} {stop}")
            return
        release = (press[0] + 40, press[1] + 25)
        size, data, stop = s.drag(mid, press, release, (tx, ty))
        if size is None or stop != RETURNED:
            bad += 1
        rows.append(f"{s.snap.frame}\t{who}\t{name}\t{mid}\t{mtype}\t{press[0]},{press[1]}\t"
                    f"{release[0]},{release[1]}\t{size}\t{data}\t# target {tid} at ({tx},{ty}); {stop}")
        print(rows[-1], flush=True)

    # A plane's drag on the ground: its press on its own position (the
    # unit-search the trade arm runs never reaches a plane selection).
    if plane is not None:
        mid, mtype, _, mx, my = plane
        press, release = (500, 400), (540, 425)
        ground = (mx + 2000, my + 1000)
        size, data, stop = s.drag(mid, press, release, ground)
        if size is None or stop != RETURNED:
            bad += 1
        rows.append(f"{s.snap.frame}\t{who}\tplane\t{mid}\t{mtype}\t500,400\t540,425\t{size}\t{data}\t"
                    f"# ground ({ground[0]},{ground[1]}); {stop}")
        print(rows[-1], flush=True)
    # The trader's arm, given what `find_first_target(SEARCH_NON_ENEMY)`
    # answers at the press (the pick itself is F05's: its bounding volumes
    # are renderer state no packet runs): -1, as over an enemy's Market, the
    # search taking only the slots `valid_search` admits; the slot's own
    # building that is no Market; the slot's own Market. The second search
    # answers -1 (the release on the ground).
    for name, first in (("trader_none", (-1, -1)),
                        ("trader_own_building", (own_other[0], who) if own_other else None),
                        ("trader_own_market", (own_market[0], who) if own_market else None)):
        if caravan is None or first is None:
            rows.append(f"{s.snap.frame}\t{who}\t{name}\t-1\t-1\t\t\t-1\t\t# not on this packet")
            continue
        size, data, stop = s.drag(caravan[0], (500, 400), (540, 425), (caravan[3] + 2000, caravan[4] + 1000), first)
        if size is None or stop != RETURNED:
            bad += 1
        rows.append(f"{s.snap.frame}\t{who}\t{name}\t{caravan[0]}\t{caravan[1]}\t500,400\t540,425\t{size}\t"
                    f"{data}\t# first {first}; ground ({caravan[3] + 2000},{caravan[4] + 1000}); {stop}")
        print(rows[-1], flush=True)
    # `Search::valid_search(who, SEARCH_NON_ENEMY, slot)`, the gate of
    # `find_target_daemon`'s slot loop, for every live slot from the seat.
    for w in range(8):
        if objects_of(s.mem, s.g["objects"], w):
            _, stop, eax = step4(install, packet, VALID_SEARCH, who, [SEARCH_NON_ENEMY, w, 0], s.seat(who))
            bad += stop != RETURNED
            rows.append(f"{s.snap.frame}\t{who}\tvalid_search\t{w}\t\t\t\t\t{eax}\t# {stop}")
            print(rows[-1], flush=True)
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tmember\tmember_type\tpress\trelease\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return or were unproved")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
