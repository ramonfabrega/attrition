#!/usr/bin/env python3
"""box_walk.py — which objects the original's box takes, on a packet.

    python3 tools/recomp/box_walk.py <install> <frame-snapshot.bin> <out> --boxes X0,Y0,X1,Y1,STEP,W,H[;...] [--who N] [--walks [--donor <packet>]]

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
stubbed, as `right_drag.py` does. `GetKeyState` answers 0 under
`step4.py`: no modifier.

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
stop). A reading instrument: nothing here is a source, and neither the
packet nor the table enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from right_drag import (CLICKING, DRAGGING, INIT_THREAD_NOTIFY, RET, SELECT_X, SOUND_PLAY,  # noqa: E402
                        SOUND_STUB, Seat)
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


def take(s, who, x0, y0, x1, y1, walks=False, extra=()):
    """`(owner, [o, ...])` the box `(x0, y0)`-`(x1, y1)` leaves in `who`'s
    select group, or `(None, stop)` where the run did not reach [`MEET`].
    With `walks`, `(owner, [o, ...], item_ox, good_ox)` at [`WALKS_END`]."""
    group = s.groups + who * GROUP_SIZE
    pokes = s.seat(who) + [
        (s.console + DRAGGING, struct.pack("<I", 1)),
        (s.console + CLICKING, struct.pack("<I", 0)),
        (s.console + SUPPRESS_CLICK, struct.pack("<I", 0)),
        (s.console + SELECT_X, struct.pack("<iiii", x0, y0, x1, y1)),
        (INIT_THREAD_NOTIFY, RET),
        (SOUND_PLAY, SOUND_STUB),
    ] + ([(SELECTION_SOUND, RET), (SOUND_GLOBAL_PLAY, RET4), (WALKS_END, EPILOGUE)] if walks else [(MEET, EPILOGUE)])
    pokes += list(extra)
    exe = os.path.join(s.install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--entry", f"{ON_LEFT_UP:x}",
           "--this", f"{s.console:x}", "--args", f"{x1},{y1}", "--max-insns", "60000000",
           "--dump", f"{group:x}+0:{GROUP_SIZE}"]
    for va, v in pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    out = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
    stop = next((ln for ln in out if ln.startswith("stopped:")), "stopped: no stop line")
    if "the frame returned" not in stop:
        return None, stop
    at = next(i for i, ln in enumerate(out) if ln.startswith(f"dump {group:08x}"))
    raw = b"".join(bytes.fromhex(ln.split()[1]) for ln in out[at + 1:at + 1 + (GROUP_SIZE + 15) // 16])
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


def main(argv):
    if len(argv) < 3 or "--boxes" not in argv:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 0
    walks = "--walks" in argv
    s = Seat(install, packet, who)
    extra, grafted = graft(s, argv[argv.index("--donor") + 1]) if "--donor" in argv else ([], [])
    if grafted:
        print(f"grafted the good pieces of types {grafted} from {argv[argv.index('--donor') + 1]}")
    from concurrent.futures import ThreadPoolExecutor
    todo = list(boxes(argv[argv.index("--boxes") + 1]))
    # Eight `step4.py` at most, from the host budget (the pass of 2026-12-21):
    # two seats side by side share its slots rather than add.
    sys.path.append(os.path.dirname(HERE))
    import resource_budget
    with resource_budget.fanout(8, label=f"box_walk seat {who} {packet}") as width, ThreadPoolExecutor(width) as ex:
        got = list(ex.map(lambda b: take(s, who, *b, walks=walks, extra=extra), todo))
    stop_at = WALKS_END if walks else MEET
    lines, bad, stops = [f"# frame {s.snap.frame}, seat {who}, Console::on_left_up to {stop_at:#x}, {len(todo)} boxes" + (f", good pieces {grafted} grafted" if grafted else "")], 0, set()
    for b, (a, stop) in zip(todo, got):
        if a is None or "the frame returned" not in stop:
            bad += 1
            stops.add(stop)
            lines.append(f"box\t{b[0]}\t{b[1]}\t{b[2]}\t{b[3]}\t?\t?" + ("\t?\t?" if walks else ""))
        else:
            tail = f"\t{a[2]}\t{a[3]}" if walks else ""
            lines.append(f"box\t{b[0]}\t{b[1]}\t{b[2]}\t{b[3]}\t{a[0]}\t{','.join(map(str, a[1])) or '-'}" + tail)
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines[:40]))
    print(f"{len(todo)} boxes to {out}; {bad} run(s) that did not reach the stop {stop_at:#x} {sorted(stops)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
