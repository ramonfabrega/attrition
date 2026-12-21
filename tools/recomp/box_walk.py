#!/usr/bin/env python3
"""box_walk.py — which objects the original's box takes, on a packet.

    python3 tools/recomp/box_walk.py <install> <frame-snapshot.bin> <out> --boxes X0,Y0,X1,Y1,STEP,W,H[;...] [--who N]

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


def take(s, who, x0, y0, x1, y1):
    """`(owner, [o, ...])` the box `(x0, y0)`-`(x1, y1)` leaves in `who`'s
    select group, or `(None, stop)` where the run did not reach [`MEET`]."""
    group = s.groups + who * GROUP_SIZE
    pokes = s.seat(who) + [
        (s.console + DRAGGING, struct.pack("<I", 1)),
        (s.console + CLICKING, struct.pack("<I", 0)),
        (s.console + SUPPRESS_CLICK, struct.pack("<I", 0)),
        (s.console + SELECT_X, struct.pack("<iiii", x0, y0, x1, y1)),
        (INIT_THREAD_NOTIFY, RET),
        (SOUND_PLAY, SOUND_STUB),
        (MEET, EPILOGUE),
    ]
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
    s = Seat(install, packet, who)
    from concurrent.futures import ThreadPoolExecutor
    todo = list(boxes(argv[argv.index("--boxes") + 1]))
    with ThreadPoolExecutor(8) as ex:
        got = list(ex.map(lambda b: take(s, who, *b), todo))
    lines, bad, stops = [f"# frame {s.snap.frame}, seat {who}, Console::on_left_up to {MEET:#x}, {len(todo)} boxes"], 0, set()
    for b, (a, stop) in zip(todo, got):
        if a is None or "the frame returned" not in stop:
            bad += 1
            stops.add(stop)
            lines.append(f"box\t{b[0]}\t{b[1]}\t{b[2]}\t{b[3]}\t?\t?")
        else:
            lines.append(f"box\t{b[0]}\t{b[1]}\t{b[2]}\t{b[3]}\t{a[0]}\t{','.join(map(str, a[1])) or '-'}")
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines[:40]))
    print(f"{len(todo)} boxes to {out}; {bad} run(s) that did not reach the meet {sorted(stops)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
