# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""force_site.py: which buildings a seat takes for a construction site, on a packet.

    uv run tools/recomp/force_site.py <install> <frame-snapshot.bin> <out.tsv> [--who 0,1,..] [--press X0,Y0,X1,Y1,STEP]

Item 5503's oracle (`docs/CLIENT_INPUT.md` §112.8). `WallOut::is_force_construction@0063e220` is run on every
building of the packet from each seat of `--who` (the console's `who` and `play` poked, `right_drag.Seat.seat`), once a
case, the display reveal and the playback bit cleared (`semaphore[0] & 0x52`) unless the case is `R` or `G`:

    -  the packet as it stands
    c  `ever_seen_completed` (`+0x63`) 0, and with it, one more word each:
    v  the seat's bit in `visible` (`+0x40`)        i  the seat's bit in `infiltrated` (`+0x3a`)
    s  not started (`flags & 2` clear)              r  `reveal_map` 3
    o  the seat an observer (its `flags | 0x100`)   R  the display reveal (`semaphore[0] | 2`)
    G  the decided game (`semaphore[0] | 0x40`)     x  the seat out (its `flags | 0x40`, `Player::resign`'s)

One row a building and seat: the seat, the owner, `o`, then the ten answers as one word in the order `-cvisroRGx`, then
the slot `GraphicPieces::get_construct_gpiece@00907840` answers for its type and `render_gpiece` (`+0x68`), less
`first_construct_piece`.
`--press` writes a row a pixel of the grid instead: `Console::left_click@007c3bc0`'s pick from the
seat in fog, as `left_click.py` reads it (the slot, `o`, the score's bits; −1 where it keeps none). It runs on
`box_walk.py`'s `Rig`, each run's writes undone. A reading instrument: no packet enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from box_walk import Rig  # noqa: E402
from left_click import EPILOGUE, LEFT_CLICK, STOPS, jmp  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import FLAGS_AT, INIT_THREAD_NOTIFY, PLAYER_SIZE, PLAYERS_AT, RET, SELECT_X, Seat, objects_of  # noqa: E402

IS_FORCE_CONSTRUCTION, GET_CONSTRUCT_GPIECE = 0x63E220, 0x907840
GRAPHIC_PIECES, FIRST_CONSTRUCT_PIECE, RENDER_GPIECE = 0xC06214, 0xDA0, 0x68
FLAGS, INFILTRATED, VISIBLE, COMPLETED = 0x8, 0x3A, 0x40, 0x63
REVEAL_MAP_AT = 0x30  # `Game::info`'s byte, `WallData::is_now_seen@00642ca0` reads it off `gamec`
CASES = "-cvisroRGx"
ANSWER = 0x7D000000  # the foot of `step4.py`'s stack, which no run reaches
THUNK = ANSWER + 0x10


def answer(rig, fn, this, args, pokes):
    """`fn`'s `eax` as a signed word, or `None` where it did not return: `push` each argument from the last, `call fn;
    mov [ANSWER], eax; ret`, laid beside the answer."""
    body = b"".join(b"\x68" + struct.pack("<I", a & 0xFFFFFFFF) for a in reversed(args))
    body += b"\xE8" + struct.pack("<i", fn - (THUNK + len(body) + 5)) + b"\xA3" + struct.pack("<I", ANSWER) + b"\xC3"
    stop, raw = rig.run(THUNK, this, (), pokes + [(ANSWER, b"\xff" * 4), (THUNK, body)], (ANSWER, 4))
    return struct.unpack("<i", raw)[0] if "the frame returned" in stop else None


def construct_slot(rig, p):
    m = rig.s.mem
    pieces = m.u32(GRAPHIC_PIECES)
    got = answer(rig, GET_CONSTRUCT_GPIECE, pieces, (m.u32(m.u32(p + 0x18) + 4), m.u32(p + RENDER_GPIECE)), [])
    return "?" if got is None else str(got - m.u32(pieces + FIRST_CONSTRUCT_PIECE))


def force(rig, who, p, case):
    """`is_force_construction` of the building at `p` from `who`'s seat under `case`."""
    s, m = rig.s, rig.s.mem
    sem = s.held_semaphore & ~0x52 | {"R": 2, "G": 0x40}.get(case, 0)
    pokes = s.seat(who) + [(s.semaphore, bytes([sem]))]
    if case != "-":
        pokes.append((p + COMPLETED, b"\0"))
    if case in "vi":
        at = p + (VISIBLE if case == "v" else INFILTRATED)
        pokes.append((at, bytes([m.u8(at) | 1 << who])))
    if case == "s":
        pokes.append((p + FLAGS, bytes([m.u8(p + FLAGS) & ~2])))
    if case == "r":
        pokes.append((s.game + REVEAL_MAP_AT, b"\3"))
    if case in "ox":
        at = s.game + PLAYERS_AT + who * PLAYER_SIZE + FLAGS_AT
        flags = m.u32(s.game + PLAYERS_AT + FLAGS_AT) & 0xFFFF
        pokes.append((at, struct.pack("<H", flags | (0x100 if case == "o" else 0x40))))
    got = answer(rig, IS_FORCE_CONSTRUCTION, p, (), pokes)
    return "?" if got is None else str(got)


def press(rig, who, x, y):
    """`(slot, o, score bits)` the click's walks keep at the pixel in fog, or `?`s."""
    s = rig.s
    group, meet = s.groups + who * GROUP_SIZE, STOPS["units"]
    # `mov eax, [esp+k]; mov [ANSWER+n], eax` for the walk's three locals, then the epilogue.
    body = b"".join(b"\x8B\x44\x24" + bytes([8 + 4 * k]) + b"\xA3" + struct.pack("<I", ANSWER + 4 * k) for k in range(3))
    body += jmp(THUNK + len(body), EPILOGUE)
    pokes = s.seat(who) + [
        (s.semaphore, bytes([s.held_semaphore & ~0x52])), (s.console + SELECT_X, struct.pack("<iiii", x, y, x, y)),
        (group + 0xC, struct.pack("<I", 0)), (group + 0x4A, b"\0"), (INIT_THREAD_NOTIFY, RET),
        (ANSWER, b"\xff" * 12), (THUNK, body), (meet, jmp(meet, THUNK))]
    stop, raw = rig.run(LEFT_CLICK, s.console, (0, 0), pokes, (ANSWER, 12))
    if "the frame returned" not in stop:
        return ["?"] * 3
    slot, o, score = struct.unpack("<iiI", raw)
    return [str(slot), str(o), f"{score:08x}"] if o >= 0 else ["-1", "-1", "-"]


def main(argv):
    def opt(name):
        return argv[argv.index(name) + 1] if name in argv else None

    if len(argv) < 3:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    seats = [int(w) for w in (opt("--who") or "0").split(",")]
    s = Seat(install, packet, 0)
    rig, rows = Rig(s), []
    if opt("--press"):
        x0, y0, x1, y1, step = (int(v) for v in opt("--press").split(","))
        rows = [[str(who), str(x), str(y)] + press(rig, who, x, y)
                for who in seats for y in range(y0, y1 + 1, step) for x in range(x0, x1 + 1, step)]
        rows = [r for r in rows if r[3] != "-1"]
        what, columns = f"--press {opt('--press')}", "seat, x, y, slot, o, the score's bits. A pixel not listed kept nothing"
    else:
        builds = [(owner, o, p) for owner in range(8) for o, _t, p, _x, _y in objects_of(s.mem, s.g["objects"], owner)
                  if 2000 <= o < 3000 and s.mem.u8(p + FLAGS) & 1]
        slots = {p: construct_slot(rig, p) for _, _, p in builds}
        rows = [[str(who), str(owner), str(o), "".join(force(rig, who, p, c) for c in CASES), slots[p]]
                for who in seats for owner, o, p in builds]
        what, columns = "is_force_construction@0063e220", f"seat, owner, o, the answers of the cases {CASES}, the construction slot"
    head = (f"# force_site.py's print: {'/'.join(os.path.abspath(packet).split('/')[-3:-1])}, frame {s.snap.frame}, "
            f"{what} --who {opt('--who') or 0}: {columns}.")
    with open(out, "w") as f:
        f.write("\n".join([head] + ["\t".join(r) for r in rows]) + "\n")
    bad = sum("?" in "".join(r) for r in rows)
    print(f"{len(rows)} rows to {out}; {bad} with a run that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
