#!/usr/bin/env python3
"""left_click.py — which object the original's left click picks, on a packet.

    python3 tools/recomp/left_click.py <install> <frame-snapshot.bin> <out> --search X0,Y0,X1,Y1,STEP [--who N] [--mode units|herds] [--group-who N]

Item 5441's oracle (`docs/CLIENT_INPUT.md` §91, `docs/CLIENT_FIDELITY.md`
F05). A click's release runs `Console::left_click@007c3bc0(0, 0)`: it takes
`find_cam_vec@007c63a0` at the release pixel (`select_x2`/`select_y2`,
`+0x330`), sets the pick pixel to the midpoint of the press (`select_x`/
`select_y`, `+0x328`) and the release, then walks the render tree (units
through `UnitOut`, buildings through `WallOut`), the drawn unit list, and,
with no modifier held and the select group empty, the goods, the herds and
the items, each keeping the least score below 100000.0. No logger dumps the
pick, so it is run unstubbed under `step4.py` on the packet's own state, its
bounding volumes and its render lists the packet's:

- the seat is poked (`right_drag.Seat.seat`): the console's `who` and
  `play`, and that slot's player record given slot 0's `flags`;
- the slot's select group is poked empty (`num` 0), the state a plain click
  has just made it (and so the `prefs & 0x400` arm, which needs members,
  is not taken);
- the press and the release are both the grid's pixel;
- the select group's `who` byte (`+0x4a`) is poked `--group-who` (default
  0, what `Group::clear` leaves): once a best exists, the walks score a
  later candidate only when its slot is that byte (listing `7c3de3`-`7c3e05`);
- at the stop (`--mode`), `step4.py --hook` prints the frame's locals:
  `[esp+8]` the best's slot (-1 a good, -2 a herd, -3 an item), `[esp+0xc]`
  its index (-1 none), `[esp+0x10]` its score's bits; and the same address
  is poked `jmp 0x7c3d3b`, the function's own epilogue (`pop edi; pop esi;
  mov esp, ebp; pop ebp; ret 8`), so nothing is selected, sounded or reset.
  `units` stops at `0x7c4159`, where the render tree's and the drawn list's
  walks have met (the goods gate's first test); `herds` at `0x7c45ca`, where
  every path through the walks meets, with the goods tree's count poked 0
  (`GOODS_COUNT`: no packet holds the goods' volumes).

`_Init_thread_notify@0055d3c1` is answered `ret`, as `right_drag.py` answers
it (item 5429). `GetKeyState` answers 0 under `step4.py`: no modifier.

The out file is a map: a `legend` line per object found (letter, slot,
index, score of its first pixel), then one `map` line per grid row, `.`
where the walk keeps nothing and `?` where the run did not reach the hook.
A reading instrument: nothing here is a source, and neither the packet nor
the map enters the repository.
"""
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from right_drag import INIT_THREAD_NOTIFY, RET, SELECT_X, Seat, signed  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402

LEFT_CLICK = 0x7C3BC0
# Where the walks meet, and the epilogue they are sent to: `units` stops
# where the render tree's and the drawn list's walks have met (`0x7c4159`,
# the goods gate's first test), `herds` where every walk has.
STOPS = {"units": 0x7C4159, "herds": 0x7C45CA}
EPILOGUE = 0x7C3D3B
# The goods tree's count (`objects +0x300`, `cmpl $0, 0xc0ae70` at
# `7c41a8`): `herds` pokes it 0, so the good walk is skipped and the herd
# and item walks run. No packet on disk holds the goods' volumes
# (`GraphicPieces::loaded` is 0 on 47 or more of the 50 good pieces on
# each of 216 packets), and the walk's first good loads its piece from an
# XML tree the packet does not hold (item 5441).
GOODS_COUNT = 0xC0AE70
LETTERS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$%&*+-/:;<=>@^_~()[]{}|,"


def jmp(src, dst):
    return bytes([0xE9]) + struct.pack("<i", dst - (src + 5))


def pick(s, who, px, py, mode="units", group_who=0):
    """`(slot, index, score_bits)` the walks keep at `(px, py)` from `who`'s
    seat at [`STOPS`]`[mode]`, or `None` where the run did not reach it."""
    group = s.groups + who * GROUP_SIZE
    meet = STOPS[mode]
    pokes = s.seat(who) + [
        (s.console + SELECT_X, struct.pack("<iiii", px, py, px, py)),
        (group + 0xC, struct.pack("<I", 0)),
        (group + 0x4A, bytes([group_who])),
        (INIT_THREAD_NOTIFY, RET),
        (meet, jmp(meet, EPILOGUE)),
    ]
    if mode == "herds":
        pokes.append((GOODS_COUNT, struct.pack("<I", 0)))
    exe = os.path.join(s.install, "riseofnations.exe")
    cmd = ["uv", "run", os.path.join(HERE, "step4.py"), exe, s.packet, "--entry", f"{LEFT_CLICK:x}",
           "--this", f"{s.console:x}", "--args", "0,0", "--max-insns", "40000000", "--hook", f"{meet:x}:1"]
    for va, v in pokes:
        cmd += ["--poke", f"{va:x}={v.hex()}"]
    lines = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
    hook = next((ln for ln in lines if ln.startswith(f"hook {meet:08x}")), None)
    stop = next((ln for ln in lines if ln.startswith("stopped:")), "stopped: no stop line")
    if hook is None or "returned" not in stop:
        return None, stop
    words = dict(w.split("=") for w in hook.split() if w.startswith("[esp+"))
    slot = signed(int(words["[esp+8]"], 16))
    index = signed(int(words["[esp+12]"], 16))
    score = int(words["[esp+16]"], 16)
    return (slot, index, score), stop


def main(argv):
    if len(argv) < 3 or "--search" not in argv:
        sys.exit(__doc__)
    install, packet, out = argv[:3]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 0
    mode = argv[argv.index("--mode") + 1] if "--mode" in argv else "units"
    group_who = int(argv[argv.index("--group-who") + 1]) if "--group-who" in argv else 0
    x0, y0, x1, y1, step = (int(v) for v in argv[argv.index("--search") + 1].split(","))
    s = Seat(install, packet, who)
    from concurrent.futures import ThreadPoolExecutor
    xs, ys = range(x0, x1 + 1, step), range(y0, y1 + 1, step)
    pixels = [(x, y) for y in ys for x in xs]
    # Eight `step4.py` at most, from the host budget (the pass of 2026-12-21).
    sys.path.append(os.path.dirname(HERE))
    import resource_budget
    with resource_budget.fanout(8, label=f"left_click seat {who} {packet}") as width, ThreadPoolExecutor(width) as ex:
        got = dict(zip(pixels, ex.map(lambda p: pick(s, who, *p, mode, group_who), pixels)))
    legend, lines, bad, stops = {}, [], 0, set()
    for y in ys:
        row = ""
        for x in xs:
            a, stop = got[(x, y)]
            if a is None:
                bad, row = bad + 1, row + "?"
                stops.add(stop)
            elif a[1] < 0:
                row += "."
            else:
                key = (a[0], a[1])
                if key not in legend:
                    legend[key] = (LETTERS[len(legend)], struct.unpack("<f", struct.pack("<I", a[2]))[0], (x, y))
                row += legend[key][0]
        lines.append(f"map\t{y}\t{row}")
    head = [f"# frame {s.snap.frame}, seat {who}, Console::left_click(0, 0) to {STOPS[mode]:#x} ({mode}), the press and"
            f" the release at the pixel, the select group empty with `who` {group_who};"
            f" x {x0}..{x1}, y {y0}..{y1}, step {step}"]
    head += [f"legend\t{c}\t{w}\t{o}\t# first at {p}, score {sc:.3f}" for (w, o), (c, sc, p) in legend.items()]
    with open(out, "w") as f:
        f.write("\n".join(head + lines) + "\n")
    print("\n".join(head + lines))
    print(f"{len(got)} pixels to {out}; stopped: {bad} run(s) that did not reach the walks' end {sorted(stops)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
