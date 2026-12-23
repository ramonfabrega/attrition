#!/usr/bin/env python3
"""box_walk.py — which objects the original's box takes, on a packet.

    uv run tools/recomp/box_walk.py <install> <frame-snapshot.bin> <out> --boxes X0,Y0,X1,Y1,STEP,W,H[;...] [--who N[,N]] [--walks [--donor <packet>]] [--table]
    uv run tools/recomp/box_walk.py <install> <frame-snapshot.bin> <out> --cases <file> [--walks] [--live] [--on-screen] [--fog] [--beaten] [--unfiltered] [--aboard TYPE]

Item 5457's oracle (`docs/CLIENT_INPUT.md` §97, `docs/CLIENT_FIDELITY.md`
F06). A drag's release runs `Console::on_left_up@007cde90(x, y)`; with
`dragging` 1 and `clicking` 0 it takes the box arm: it sorts `select_x`,
`select_x2`, `select_y`, `select_y2` (`+0x328`..`+0x334`) as a
`RectTemplate<short>`, clears the select group (no shift), walks the kinds
from units on and, inside a kind, the slots `who + i & 7`, adding each
candidate `UnitOut::around_bounding_volume` or `WallOut::around_bounding_volume`
answers true for, then culls by the modifiers and the profile's `0x200000`
(the civilian rule). No logger dumps the box, so it is run unstubbed under
`step4.py` on the packet's own state, its bounding volumes and its render
lists the packet's:

- the seat is poked (`right_drag.Seat.seat`), as `left_click.py` pokes it;
- `dragging` 1, `clicking` 0, `suppress_click` 0, and the four corners;
- at `0x7cea13`, where the cull's path and the no-cull path meet before
  `SelectGroup::selection_sound`, the function's own epilogue is poked in
  (`pop edi; pop esi; pop ebx`, `fs:0` from `[ebp-0xc]`, `mov esp, ebp;
  pop ebp; ret 8`, as at `7ce2ba`), so no sound plays and nothing past the
  selection runs; the select group of the seat's `play` is dumped:
  `num` (`+0xc`), the owner byte (`+0x4a`) and the members (`+0x8cc`, a
  short each, the owner's slot).

`_Init_thread_notify@0055d3c1` is answered `ret`, and the sound play is
stubbed, as `right_drag.py` does. `GetKeyState` answers 0: no modifier, but
for a `--cases` row's.

**One machine a process** (item 5493, §112.2). The packet is loaded once
and each box's writes are undone after it (every store the run makes, and
every store an import's stub makes, is put back), so a box costs its own
instructions and not the packet's load. `step4.py` is not launched; its
machine, its import stubs and its stop line are what run.

**`--cases <file>`** (item 5493, §112): one run a line, its fields

    seat  keys  held  x0  y0  x1  y1

`keys` the modifiers held (`s` shift, `c` ctrl, `a` alt, `-` none), `held`
the seat's select group before the release, `who:o,o,...` in its order
(`-` empty, poked so: the packet's own group may hold what its player had
selected, run1992's its capital, and shift keeps it; `buildings` `+0x49` is 1 where the first is 2000 or over). A
table the tool printed from cases is itself such a file: its answers, past
the seventh field, are not read.
**`--live`** clears the playback bit (`semaphore[0] & 0x10`) for the run:
under it `SelectGroup::add` switches the console's seat on another seat's
unit (A-16's fourth row, not this tool's). **`--fog`** clears the display
reveal (`semaphore[0] & 0x42`), so the walk asks `is_seen`, a lobby's game
(item 5501). **`--beaten`** sets the seat's `Player::flags & 0x40` (item 5556, §126): the
person out of a game that goes on, `Player::is_over`, the arm beside each
of the walk's reads of the reveal. **`--unfiltered`** clears the profile's
`prefs & 0x200000`, the box's filter. **`--on-screen`** sets every
building's on-screen byte (`+0x1c`), so a box off the packet's own view
walks the buildings the renderer's cull left out of that view;
`UnitOut::around_bounding_volume` asks no such byte.

**`--aboard TYPE`** (item 5503, §112.8) gives the first unit aboard every
unit that carries one the type `TYPE`: `0x32`, a Citizen, for the cull's
worker-carrying transport, which no packet holds.

**`--walks`** (item 5462, §99): the run goes on past the meet, through
`SelectGroup::selection_sound@007162c0` (answered `ret`), and, with no
modifier and an empty group, the empty box's three walks: the items
(`ItemOut::around_bounding_volume`, `item_ox` `+0x9dc`), the goods
(`GoodOut::around_bounding_volume`, `good_ox` `+0x9e0`) and the herds'
units (a unit's herd's good into `good_ox`). Its stop is `0x7cee34`, where
the three walks' ends and `SoundGlobal::play@0097f770` (answered `ret 4`)
meet before `Options::reset`, with the same epilogue poked in. Each line
then carries two columns more: `item_ox` and `good_ox` (`-1` for none;
`SelectGroup::clear` writes both `-1` before the walk).

**`--donor <packet>`** (item 5462, §99.1): a good's piece is loaded on
first use (`GraphicPieces::get_rdata@00907740` → `verify_load`, which reads
the art's XML from disk); the goods walk asks every live, seen, available
good on the screen, so one good the packet never drew stops every box's
run in `XMLNode::get_element`. For each good type whose piece the packet
lacks and `<packet>` (the same install, another game) holds, the piece is
grafted at the foot of `step4.py`'s stack (`0x7d000100` on, never reached
by a run): an `RData` shell whose `packets[0x14]` is a copy of the donor's
`BoundingVolumePacket`, its volumes copied whole (`BoundingSphere`, 0x14
bytes, the only class a good's piece has shown). `GoodOut::around_bounding_volume`
reads nothing else of the piece.

Each line of the out file is one box: `box x0 y0 x1 y1 <tab> owner <tab>
o,o,...` (`-` where it took nothing, `?` where the run did not reach the
stop). With `--table`, or from `--cases`, the file is the committed table
itself, byte for byte: the seat first, both seats in one file, the header
naming the packet and the arguments, and a grid's boxes that took nothing
left out. A reading instrument: nothing here is a source, and no packet
enters the repository; its tables do, under `crates/client/src/`.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
from right_drag import (CLICKING, DRAGGING, FLAGS_AT, INIT_THREAD_NOTIFY, PLAYER_SIZE, PLAYERS_AT, RET, SELECT_X,  # noqa: E402
                        SOUND_PLAY, SOUND_STUB, Seat, objects_of)
from panels import GROUP_SIZE  # noqa: E402

ON_LEFT_UP = 0x7CDE90
SUPPRESS_CLICK = 0x2F4
MEET = 0x7CEA13
EPILOGUE = bytes([0x5F, 0x5E, 0x5B, 0x8B, 0x4D, 0xF4, 0x64, 0x89, 0x0D, 0, 0, 0, 0, 0x8B, 0xE5, 0x5D, 0xC2, 8, 0])
MEMBERS_AT = 0x8CC
# `--walks`: the stop after the empty box's walks, its two stubs, and the
# group's two fields (`SelectGroup +0x9dc`, `+0x9e0`, the stores at
# `7cebe2` and `7cee29`).
WALKS_END = 0x7CEE34
SELECTION_SOUND, SOUND_GLOBAL_PLAY = 0x7162C0, 0x97F770
RET4 = bytes([0xC2, 4, 0])
ITEM_OX_AT, GOOD_OX_AT = 0x9DC, 0x9E0
BUILDINGS_AT = 0x49  # `GroupData::buildings`, its owner byte after it
PREFS = 0xECD030 + 0x34  # `?player_profile@@3UPlayerProfile@@A` `+0x34`, read at `7ce6e8`
INSIDE_DOWN, INSIDE_DOWN_WHO = 0x28, 0x3E  # `ObjectData`'s first object aboard
ON_SCREEN_AT = 0x1C  # `SubObjectOut::is_on_screen@+0x70`'s byte
KEYS = {"s": "10", "c": "11", "a": "12"}  # `shift_key`, `ctrl_key`, `alt_key`'s virtual keys
# `--donor`: `MiscAccess::graphic_pieces`, its `data_pieces` (`+0x718`, a
# `PtrArray`: `num` `+4`, `list` `+0x10`) and `first_good_piece` (`+0xd58`);
# `RData::packets` (`+8`, 24 pointers, the volumes' at `[0x14]`), and the
# volume classes the graft copies by size.
GRAPHIC_PIECES = 0xC06214
DATA_PIECES_NUM, DATA_PIECES_LIST, FIRST_GOOD_PIECE, FIRST_ITEM_PIECE = 0x71C, 0x728, 0xD58, 0xD60
RDATA_SIZE, VOLUMES_PACKET_AT, PACKET_SIZE = 0xA4, 8 + 4 * 0x14, 0x28
VOLUME_SIZES = {0xB67788: 0x14}  # ??_7BoundingSphere@@6B@
GRAFT_AT = 0x7D000100


def graft(s, donor):
    """The pokes that give `s`'s packet each good piece it lacks and
    `donor` holds, and the good types grafted."""
    from panels import Mem
    from snapshot import Snapshot
    d = Mem(Snapshot(donor))

    def pieces(m):
        gp = m.u32(GRAPHIC_PIECES)
        return gp, m.u32(gp + DATA_PIECES_LIST), m.u32(gp + FIRST_GOOD_PIECE), m.u32(gp + FIRST_ITEM_PIECE)

    _, lst, first, end = pieces(s.mem)
    _, dlst, dfirst, dend = pieces(d)
    if end - first != dend - dfirst:
        sys.exit("box_walk.py --donor: the two packets' good pieces differ in number")
    pokes, types, at = [], [], GRAFT_AT
    for t in range(end - first):
        if s.mem.u32(lst + 4 * (first + t)) or not d.u32(dlst + 4 * (dfirst + t)):
            continue
        packet = d.u32(d.u32(dlst + 4 * (dfirst + t)) + VOLUMES_PACKET_AT)
        rdata = bytearray(RDATA_SIZE)
        if packet:
            words = [d.u32(packet + 4 * k) for k in range(PACKET_SIZE // 4)]
            num, vols = words[3], words[6]
            list_at, vol_at = at + RDATA_SIZE + PACKET_SIZE, at + RDATA_SIZE + PACKET_SIZE + 4 * num
            words[6] = list_at
            body, ptrs = b"", []
            for k in range(num):
                v = d.u32(vols + 4 * k)
                size = VOLUME_SIZES.get(d.u32(v))
                if size is None:
                    sys.exit(f"box_walk.py --donor: good {t}'s volume {k} is of an uncopied class {d.u32(v):#x}")
                ptrs.append(vol_at + len(body))
                body += b"".join(struct.pack("<I", d.u32(v + 4 * w)) for w in range(size // 4))
            struct.pack_into("<I", rdata, VOLUMES_PACKET_AT, at + RDATA_SIZE)
            blob = bytes(rdata) + struct.pack(f"<{len(words)}I", *words) + struct.pack(f"<{num}I", *ptrs) + body
        else:
            blob = bytes(rdata)
        pokes += [(at, blob), (lst + 4 * (first + t), struct.pack("<I", at))]
        types.append(t)
        at += (len(blob) + 15) & ~15
    return pokes, types


class Rig:
    """The packet on one machine, each run's writes undone after it."""

    def __init__(self, s):
        import callfn
        import step4
        from difftest import EmuMachine, load_into_unicorn
        from image import Image
        from snapshot import seat_page
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE

        self.s, self.step4 = s, step4
        exe = os.path.join(s.install, "riseofnations.exe")
        self.m = EmuMachine(callfn.Image(exe), Image(exe).imports())
        skipped = load_into_unicorn(self.m, callfn.Image(exe), s.snap)
        self.m.patch_iat()
        self.uc = uc = self.m.uc
        (teb, _, _), _ = step4.find_teb(s.snap, s.snap.thread)
        step4.set_fs(uc, teb)
        # The thread's own page, as `step4.py` seats it: a function's static reads `fs:0x2c`.
        seat_page(uc, s.snap, teb, skipped)
        uc.hook_del(self.m.stub_hook)
        uc.mem_map(step4.FRAME_STACK, step4.FRAME_STACK_SIZE)
        self.undo, self.stop = [], None
        write = uc.mem_write

        def logged(at, data):
            self.undo.append((at, bytes(uc.mem_read(at, len(data)))))
            write(at, bytes(data))

        self.write, uc.mem_write = write, logged
        stubs = step4.Stubs(uc)

        def on_import(uc, a, _s, _):
            n = self.m.stubs.get(a, "?")
            if not stubs.handle(n):
                self.stop = f"import not stubbed: {n}"
                uc.emu_stop()

        def on_store(uc, _access, at, size, _value, _):
            self.undo.append((at, bytes(uc.mem_read(at, size))))

        uc.hook_add(UC_HOOK_CODE, on_import, begin=step4.STUBS, end=step4.STUBS + 0xFFF)
        uc.hook_add(UC_HOOK_MEM_WRITE, on_store)

    def run(self, entry, this, args, pokes, dump, keys=""):
        """`(stop line, the dumped bytes)`, a list of them for a list of
        dumps; the machine is the packet's again after."""
        from unicorn import UcError
        from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP
        st, uc = self.step4, self.uc
        os.environ["STEP4_KEYS"] = ",".join(KEYS[k] for k in keys)
        self.undo.clear()
        self.stop = None
        self.m.fault = None
        for va, v in pokes:
            uc.mem_write(va, v)
        esp = st.FRAME_STACK + st.FRAME_STACK_SIZE - 0x100
        uc.mem_write(esp, struct.pack("<I", st.SENTINEL) + b"".join(struct.pack("<I", a & 0xFFFFFFFF) for a in args))
        uc.reg_write(UC_X86_REG_ESP, esp)
        uc.reg_write(UC_X86_REG_ECX, this)
        # A poke into code the machine has already translated is seen only
        # once its translation is dropped.
        uc.ctl_flush_tb()
        try:
            uc.emu_start(entry, st.SENTINEL, count=60_000_000)
            eip = uc.reg_read(UC_X86_REG_EIP)
            if self.stop is None:
                self.stop = "the frame returned" if eip == st.SENTINEL else f"instruction cap at eip {eip:08x}"
        except UcError as e:
            f = self.m.fault
            self.stop = f"{e}" if f is None else f"{e}: access {f[0]} at {f[1]:08x} from eip {f[3]:08x}"
        raw = [bytes(uc.mem_read(*d)) for d in dump] if isinstance(dump, list) else bytes(uc.mem_read(*dump))
        for at, old in reversed(self.undo):
            self.write(at, old)
        return f"stopped: {self.stop}", raw


def take(rig, who, x0, y0, x1, y1, walks=False, extra=(), keys="", held=None):
    """`(owner, [o, ...])` the box `(x0, y0)`-`(x1, y1)` leaves in `who`'s
    select group, or `(None, stop)` where the run did not reach [`MEET`].
    With `walks`, `(owner, [o, ...], item_ox, good_ox)` at [`WALKS_END`].
    `keys` the modifiers held, `held` `(owner, [o, ...])` the group before,
    `None` the packet's own (a shift box adds to it)."""
    s = rig.s
    group = s.groups + who * GROUP_SIZE
    pokes = s.seat(who) + [
        (s.console + DRAGGING, struct.pack("<I", 1)),
        (s.console + CLICKING, struct.pack("<I", 0)),
        (s.console + SUPPRESS_CLICK, struct.pack("<I", 0)),
        (s.console + SELECT_X, struct.pack("<iiii", x0, y0, x1, y1)),
        (INIT_THREAD_NOTIFY, RET),
        (SOUND_PLAY, SOUND_STUB),
    ] + ([(SELECTION_SOUND, RET), (SOUND_GLOBAL_PLAY, RET4), (WALKS_END, EPILOGUE)] if walks else [(MEET, EPILOGUE)])
    if held is not None:
        owner, members = held
        pokes += [(group + 0xC, struct.pack("<i", len(members))),
                  (group + BUILDINGS_AT, bytes([1 if members and members[0] >= 2000 else 0, owner])),
                  (group + MEMBERS_AT, struct.pack(f"<{len(members)}h", *members)),
                  (group + ITEM_OX_AT, struct.pack("<ii", -1, -1))]
    pokes += list(extra)
    stop, raw = rig.run(ON_LEFT_UP, s.console, (x1, y1), pokes, (group, GROUP_SIZE), keys)
    if "the frame returned" not in stop:
        return None, stop
    num = struct.unpack_from("<i", raw, 0xC)[0]
    owner = raw[0x4A]
    members = [struct.unpack_from("<h", raw, MEMBERS_AT + 2 * k)[0] for k in range(max(num, 0))]
    if walks:
        item, good = struct.unpack_from("<ii", raw, ITEM_OX_AT)
        return (owner, members, item, good), stop
    return (owner, members), stop


def boxes(spec):
    for part in spec.split(";"):
        x0, y0, x1, y1, step, w, h = (int(v) for v in part.split(","))
        for y in range(y0, y1 + 1, step):
            for x in range(x0, x1 + 1, step):
                yield (x, y, x + w, y + h)


def cases(path):
    """`(seat, keys, held, box)` a line of the `--cases` file."""
    for line in open(path):
        if line.startswith("#") or not line.strip():
            continue
        seat, keys, held, *box = line.split()
        owner, _, members = held.partition(":")
        yield (int(seat), "" if keys == "-" else keys,
               (0, []) if held == "-" else (int(owner), [int(o) for o in members.split(",")]), tuple(int(v) for v in box[:4]))


def aboard(s, want):
    """The pokes that give the first unit aboard each unit that carries one the type `want` (`--aboard`): its type
    pointer (`+0x18`) is the first of that type's on the packet."""
    units = {who: {o: p for o, _t, p, _x, _y in objects_of(s.mem, s.g["objects"], who) if o < 2000} for who in range(8)}
    held = [p for by_o in units.values() for p in by_o.values()]
    types = {s.mem.u32(s.mem.u32(p + 0x18) + 4): s.mem.u32(p + 0x18) for p in held}
    if want not in types:
        sys.exit(f"box_walk.py --aboard: no unit of type {want:#x} on the packet")
    first = [units.get(s.mem.u8(p + INSIDE_DOWN_WHO), {}).get(s.mem.s16(p + INSIDE_DOWN)) for p in held
             if s.mem.s16(p + INSIDE_DOWN) >= 0]
    return [(p + 0x18, struct.pack("<I", types[want])) for p in first if p]


def worker(job):
    """One process's share of the rows, on one machine: `[(row, answer, stop), ...]`."""
    install, packet, donor, walks, live, on_screen, fog, beaten, unfiltered, ferried, rows = job
    s = Seat(install, packet, 0)
    extra, grafted = graft(s, donor) if donor else ([], [])
    if live or fog:
        off = (0x10 if live else 0) | (0x42 if fog else 0)
        extra = extra + [(s.semaphore, bytes([s.held_semaphore & ~off]))]
    if unfiltered:
        extra = extra + [(PREFS, struct.pack("<I", s.mem.u32(PREFS) & ~0x200000))]
    if ferried:
        extra = extra + aboard(s, int(ferried, 0))
    if on_screen:
        extra = extra + [(p + ON_SCREEN_AT, b"\x01") for who in range(8)
                         for o, _t, p, _x, _y in objects_of(s.mem, s.g["objects"], who) if o >= 2000]
    rig = Rig(s)
    out = []
    for k, (who, keys, held, b) in rows:
        # After `Seat.seat`'s own poke of the same word: the later one stands.
        over = [(at, struct.pack("<H", struct.unpack("<H", v)[0] | 0x40)) for at, v in s.seat(who)
                if beaten and at == s.game + PLAYERS_AT + who * PLAYER_SIZE + FLAGS_AT]
        a, stop = take(rig, who, *b, walks=walks, extra=extra + over, keys=keys, held=held)
        out.append((k, a, stop))
    return s.snap.frame, grafted, out


def main(argv):
    def opt(name):
        return argv[argv.index(name) + 1] if name in argv else None

    if len(argv) < 3 or ("--boxes" not in argv) == ("--cases" not in argv):
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    seats = [int(w) for w in (opt("--who") or "0").split(",")]
    walks, by_case = "--walks" in argv, "--cases" in argv
    table = by_case or "--table" in argv
    if len(seats) > 1 and not table:
        sys.exit("box_walk.py: two seats in one file is --table's form")
    todo = list(cases(opt("--cases"))) if by_case else \
        [(who, "", None, b) for who in seats for b in boxes(opt("--boxes"))]
    from concurrent.futures import ProcessPoolExecutor
    # Eight machines at most, from the host budget (the pass of 2026-12-21);
    # each holds the packet whole.
    sys.path.append(os.path.dirname(HERE))
    import resource_budget
    with resource_budget.fanout(min(8, 1 + len(todo) // 8), label=f"box_walk {packet}", memory_mib_each=3072) as width:
        numbered = list(enumerate(todo))
        jobs = [(install, packet, opt("--donor"), walks, "--live" in argv, "--on-screen" in argv, "--fog" in argv,
                 "--beaten" in argv, "--unfiltered" in argv, opt("--aboard"), numbered[k::width])
                for k in range(width)]
        with ProcessPoolExecutor(width) as ex:
            shares = list(ex.map(worker, jobs))
    frame, grafted, _ = shares[0]
    got = {k: (a, stop) for _, _, share in shares for k, a, stop in share}
    if grafted:
        print(f"grafted the good pieces of types {grafted} from {opt('--donor')}")
    stop_at = WALKS_END if walks else MEET
    bad, stops, rows = 0, set(), []
    for k, (who, keys, held, b) in enumerate(todo):
        a, stop = got[k]
        if a is None or "the frame returned" not in stop:
            bad += 1
            stops.add(stop)
            answer = ["?"] * (4 if walks else 2)
        else:
            answer = [str(a[0]), ",".join(map(str, a[1])) or "-"] + [str(v) for v in a[2:]]
        box = [str(v) for v in b]
        if by_case:
            was = "-" if not held[1] else f"{held[0]}:{','.join(map(str, held[1]))}"
            rows.append([str(who), keys or "-", was] + box + answer)
        elif not table:
            rows.append(["box"] + box + answer)
        elif a is None or a[1] or any(v != -1 for v in a[2:]):
            rows.append([str(who)] + box + answer)
    flags = " ".join(f for f in ("--walks", "--live", "--on-screen", "--fog", "--beaten", "--unfiltered") if f in argv)
    if opt("--aboard"):
        flags += f" --aboard {opt('--aboard')}"
    if table:
        head = (f"# box_walk.py's print: {'/'.join(os.path.abspath(packet).split('/')[-3:-1])}, frame {frame}, "
                + (f"--cases {flags}".rstrip() if by_case else f"--boxes {opt('--boxes')} --who {opt('--who') or 0} {flags}".rstrip())
                + (f", good pieces {grafted} grafted" if grafted else "") + f", to {stop_at:#x}: seat"
                + (", keys, held" if by_case else "") + ", x0, y0, x1, y1, owner, members"
                + (", item_ox, good_ox" if walks else "") + ("" if by_case else ". A box not listed took nothing") + ".")
    else:
        head = f"# frame {frame}, seat {seats[0]}, Console::on_left_up to {stop_at:#x}, {len(todo)} boxes" + (
            f", good pieces {grafted} grafted" if grafted else "")
    lines = [head] + ["\t".join(r) for r in rows]
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines[:40]))
    print(f"{len(todo)} boxes to {out}; {bad} run(s) that did not reach the stop {stop_at:#x} {sorted(stops)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
