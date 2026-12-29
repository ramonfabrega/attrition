#!/usr/bin/env python3
"""scroll_gate.py — the original's scroll check over its key states, on a packet.

    uv run --locked --project tools/emu python tools/recomp/scroll_gate.py <install> <frame-snapshot.bin> <out.tsv> [--rate]

Item 5384's oracle (`docs/CLIENT_INPUT.md` §77, `docs/CLIENT_FIDELITY.md`
F15). `Camera::check_scroll@008440f0` decides each present whether a held
key pans, and no logger dumps that decision. So it is run under unicorn on
a packet's own camera, once a row, and `Camera::scroll_dir@00842f60` is
hooked at its entry: the row's answer is the directions it was entered
with, in order (its one stack argument, `push 4`/`2`/`1`/`3` in the
listing at `844350` on).

A row's state is poked, each field at the address the listing reads it:

    ctrl, alt, shift   `gamec->keystate[0x11]`, `[0x12]`, `[0x10]` (`+0xaf0`), `0x80` when held
    modal              `Window::modal_count`, 0 or 1
    capture            `Window::key_capture`: `null`, `console` (`MiscAccess::console`), or `other`
                       (a pointer that is neither: the camera's own address)
    keys               the virtual keys held, `0x80` each, the rest of the row's swept keys 0
    pointer            what `graphsys`'s slot `+0x38` answers: `mid`, the middle of the screen, where
                       no edge scrolls, or `left`, x 0 at mid height, the left edge

What a packet cannot answer is answered here, and a stubbed call answers
what the stub says, not what Windows said: `graphsys`'s vtable is in a
library no packet's code can run, so its slot `+0x48` (asked before
anything else; a zero ends the check) answers 1 and its slot `+0x38` (the
pointer, two `int *`) answers the row's pointer on `scaled_screen_xs`/`_ys`;
`timeGetTime` (the import at `0xac5460`) answers the
camera's `scroll_clock` plus 16. The camera's `panning`, `follow` and bit 0
of `scroll_lock_flags`, and the console's `dragging`, are poked to 0, so a
row asks the keys and nothing else. The camera and the check's two statics
are restored before every row.

Rows:

    pointer  ctrl  alt  shift  modal  capture  keys  dirs  moved

The first 768 rows are the keys' (`mid`, every state, 16 key sets); the
last 48 the edges' (`left`, every state, no key).

`keys` is the held virtual keys in hex, `+`-joined, `-` for none; `dirs`
the directions in call order, `-` for none; `moved` is 1 when `loc_x` or
`loc_y` changed. The last line printed is the pin: one hex digit a row,
bit 0 direction 1, bit 1 direction 2, bit 2 direction 3, bit 3 direction 4
(`crates/client/src/playfeel.rs`, `ORIGINAL_SCROLL_GATE`). A reading
instrument: nothing here is a source, and neither the packet nor the TSV
enters the repository.

`--rate` asks the same machine how FAR a step goes (item 5752, §77.11): the
profile's `scroll_speed` (`player_profile` `+0x68`) poked 0 to 12, 13 and
-1, the clock's step 4 to 268 ms, right held (and down, and the left edge,
at two steps); then the camera's `zoom_level` 0 to 6 at 16 ms; then
`panning` 1; then the console's `dragging` 0 to 7 with `MiscAccess::options`'
`selecting_spot` (`+0x24`) 0 and 1. Its rows are `speed ms key level panning dragging option dx
dy`, the last two `loc_x`'s and `loc_y`'s change.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))

CHECK_SCROLL, SCROLL_DIR = 0x8440F0, 0x842F60
TIME_IAT = 0xAC5460  # `call dword ptr [0xac5460]` at 844145
KEYSTATE = 0xAF0
PANNING, FOLLOW, LAST_SCROLL, SCROLL_CLOCK, LOC, LOCK, CAMERA_SIZE = 0x2A0, 0x2B4, 0x2E8, 0x2EC, 0x304, 0x35C, 0x370
# `Camera::zoom_level`, and `scroll_speed` in `player_profile`.
ZOOM_LEVEL, SCROLL_SPEED = 0x294, 0x68
# `RenderWindow::mouse_to_xy_plane`, and `Options::selecting_spot`, which
# `8442d8` compares with 0.
MOUSE_TO_XY_PLANE, OPTION = 0x7F16A0, 0x24
DRAGGING = 0x2DC
SCREEN = 0x360
SYMBOLS = {
    "camera": "?camera@MiscAccess@@2AAVCamera@@A",
    "console": "?console@MiscAccess@@2AAVConsole@@A",
    "game": "?gamec@GameAccessConst@@2ABVGame@@B",
    "key_capture": "?key_capture@Window@@2PAV1@A",
    "modal_count": "?modal_count@Window@@2HA",
    "graphsys": "?graphsys@@3PAVGraphSys@@A",
    "iface_current": "?iface_current@MiscAccess@@2PAVIFaceMainBase@@A",
    "last_frame": "?last_frame@?1??check_scroll@Camera@@QAEXXZ@4HA",
    "options": "?options@MiscAccess@@2AAVOptions@@A",
    "player_profile": "?player_profile@@3UPlayerProfile@@A",
    "last_edge": "?last_edge@?1??check_scroll@Camera@@QAEXXZ@4HA",
}
ARROWS, KEYPAD = (0x25, 0x27, 0x26, 0x28), (0x64, 0x66, 0x68, 0x62)
# The keypad's other digits: no row of the listing reads them.
OTHERS = (0x61, 0x63, 0x65, 0x67, 0x69)
SWEPT = ARROWS + KEYPAD + OTHERS
# The key states, in the pin's order (`playfeel.rs` enumerates the same).
KEYS = [()] + [(k,) for k in SWEPT] + [ARROWS, KEYPAD]
CAPTURES = ("null", "console", "other")


def symbols(install):
    want, out = {v: k for k, v in SYMBOLS.items()}, {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in want:
            out[want[parts[1]]] = int(parts[2], 16)
    missing = set(SYMBOLS) - set(out)
    if missing:
        sys.exit(f"scroll_gate.py: {sorted(missing)} not in the map")
    return out


def rows():
    """Every row's state, in the pin's order."""
    for modal in (0, 1):
        for capture in CAPTURES:
            for ctrl in (0, 1):
                for alt in (0, 1):
                    for shift in (0, 1):
                        for keys in KEYS:
                            yield "mid", ctrl, alt, shift, modal, capture, keys
    for modal in (0, 1):
        for capture in CAPTURES:
            for ctrl in (0, 1):
                for alt in (0, 1):
                    for shift in (0, 1):
                        yield "left", ctrl, alt, shift, modal, capture, ()


def main(argv):
    rate = "--rate" in argv
    argv = [a for a in argv if a != "--rate"]
    if len(argv) != 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:]
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_ESP

    from callfn import Image
    from packet_points import SCRATCH, PacketMachine
    from snapshot import Snapshot

    g = symbols(install)
    snap = Snapshot(packet)
    m = PacketMachine(Image(os.path.join(install, "riseofnations.exe")), snap)
    uc = m.uc

    def page_in(a, n=4):
        for p in range(a & ~0xFFF, a + n, 0x1000):
            try:
                uc.mem_read(p, 1)
            except Exception:
                if not m._on_unmapped(uc, 0, p, 1, 0, None):
                    sys.exit(f"scroll_gate.py: {p:08x} is not in the packet")

    def u32(a):
        page_in(a)
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def poke(a, data):
        page_in(a, len(data))
        uc.mem_write(a, data)

    camera, console, game = u32(g["camera"]), u32(g["console"]), u32(g["game"])
    graphsys = u32(g["graphsys"])
    if not u32(g["iface_current"]):
        sys.exit("scroll_gate.py: the packet has no `iface_current`; the check returns at once")
    xs, ys = u32(graphsys + SCREEN), u32(graphsys + SCREEN + 4)

    # The stubs, in the scratch page: a vtable whose two slots the check
    # calls, and the clock.
    vtable, active, pointer, clock = SCRATCH + 0x100, SCRATCH + 0x200, SCRATCH + 0x210, SCRATCH + 0x240
    uc.mem_write(active, bytes([0xB8, 1, 0, 0, 0, 0xC3]))
    # The pointer is read from data each call: a stub rewritten between
    # calls is not retranslated (unicorn keeps the block it compiled).
    at = SCRATCH + 0x300
    uc.mem_write(pointer, bytes([0x8B, 0x44, 0x24, 0x04, 0x8B, 0x0D]) + struct.pack("<I", at) + bytes([0x89, 0x08])
                 + bytes([0x8B, 0x44, 0x24, 0x08, 0x8B, 0x0D]) + struct.pack("<I", at + 4) + bytes([0x89, 0x08])
                 + bytes([0xC2, 0x08, 0x00]))

    def point(x, y):
        uc.mem_write(at, struct.pack("<ii", x, y))

    # The clock is read from data too, for `--rate`'s steps.
    uc.mem_write(clock, bytes([0xA1]) + struct.pack("<I", at + 8) + bytes([0xC3]))
    since = u32(camera + SCROLL_CLOCK)

    def step(ms):
        uc.mem_write(at + 8, struct.pack("<I", (since + ms) & 0xFFFFFFFF))

    step(16)
    uc.mem_write(vtable + 0x48, struct.pack("<I", active))
    uc.mem_write(vtable + 0x38, struct.pack("<I", pointer))
    poke(graphsys, struct.pack("<I", vtable))
    poke(TIME_IAT, struct.pack("<I", clock))
    poke(camera + PANNING, bytes(4))
    poke(camera + FOLLOW, bytes(4))
    poke(camera + LAST_SCROLL, bytes(4))
    poke(camera + LOCK, struct.pack("<I", u32(camera + LOCK) & ~1))
    poke(console + DRAGGING, bytes(4))
    page_in(camera, CAMERA_SIZE)
    page_in(game + KEYSTATE, 0x100)
    held_camera = bytes(uc.mem_read(camera, CAMERA_SIZE))
    held_statics = [(g[k], bytes(uc.mem_read(g[k], 4))) for k in ("last_frame", "last_edge")]

    dirs = []

    def on_dir(uc, address, size, _):
        dirs.append(struct.unpack("<i", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0])

    uc.hook_add(UC_HOOK_CODE, on_dir, begin=SCROLL_DIR, end=SCROLL_DIR)

    if rate:
        speed_at = g["player_profile"] + SCROLL_SPEED
        page_in(speed_at)
        states = [(s, ms, key, None, 0, 0, 0) for s in (*range(13), 13, -1) for ms in (4, 8, 16, 33, 67, 134, 268)
                  for key in (("right", "down", "left edge") if ms in (16, 67) else ("right",))]
        states += [(6, 16, "right", z, 0, 0, 0) for z in range(7)] + [(6, 16, "right", None, 1, 0, 0)]
        states += [(6, 16, key, None, 0, drag, armed) for key in ("right", "left edge") for drag in range(8)
                   for armed in (0, 1)]
        lines = []
        options = u32(g["options"])
        # Under `dragging` the check asks the ground under the middle of
        # the screen, whose answer it leaves unread; the renderer's code is
        # a library's, so it returns at once (`ret 0x14`).
        poke(MOUSE_TO_XY_PLANE, bytes([0xC2, 0x14, 0x00]))
        for speed, ms, key, level, panning, drag, armed in states:
            poke(console + DRAGGING, struct.pack("<i", drag))
            poke(options + OPTION, struct.pack("<i", armed))
            uc.mem_write(camera, held_camera)
            for a, b in held_statics:
                uc.mem_write(a, b)
            for vk in SWEPT + (0x10, 0x11, 0x12):
                uc.mem_write(game + KEYSTATE + vk, bytes(1))
            if key != "left edge":
                uc.mem_write(game + KEYSTATE + {"right": 0x27, "down": 0x28}[key], bytes([0x80]))
            point(0 if key == "left edge" else xs // 2, ys // 2)
            uc.mem_write(g["modal_count"], bytes(4))
            uc.mem_write(g["key_capture"], bytes(4))
            uc.mem_write(camera + PANNING, struct.pack("<i", panning))
            if level is not None:
                uc.mem_write(camera + ZOOM_LEVEL, struct.pack("<i", level))
            level = struct.unpack("<i", uc.mem_read(camera + ZOOM_LEVEL, 4))[0]
            uc.mem_write(speed_at, struct.pack("<i", speed))
            step(ms)
            m.call(CHECK_SCROLL, (), ecx=camera, max_insns=200_000)
            was = struct.unpack("<ff", held_camera[LOC:LOC + 8])
            now = struct.unpack("<ff", uc.mem_read(camera + LOC, 8))
            lines.append(f"{speed}\t{ms}\t{key}\t{level}\t{panning}\t{drag}\t{armed}\t{now[0] - was[0]:.3f}\t{now[1] - was[1]:.3f}")
        with open(out, "w") as f:
            f.write("speed\tms\tkey\tlevel\tpanning\tdragging\toption\tdx\tdy\n" + "\n".join(lines) + "\n")
        print(f"{len(lines)} rows -> {out}")
        return 0

    lines, pin = [], []
    for where, ctrl, alt, shift, modal, capture, keys in rows():
        point(xs // 2 if where == "mid" else 0, ys // 2)
        uc.mem_write(camera, held_camera)
        for a, b in held_statics:
            uc.mem_write(a, b)
        for vk in SWEPT + (0x10, 0x11, 0x12):
            uc.mem_write(game + KEYSTATE + vk, bytes(1))
        for vk, down in ((0x11, ctrl), (0x12, alt), (0x10, shift)):
            uc.mem_write(game + KEYSTATE + vk, bytes([0x80 if down else 0]))
        for vk in keys:
            uc.mem_write(game + KEYSTATE + vk, bytes([0x80]))
        uc.mem_write(g["modal_count"], struct.pack("<i", modal))
        uc.mem_write(g["key_capture"], struct.pack("<I", {"null": 0, "console": console, "other": camera}[capture]))
        dirs.clear()
        m.call(CHECK_SCROLL, (), ecx=camera, max_insns=200_000)
        moved = int(bytes(uc.mem_read(camera + LOC, 8)) != held_camera[LOC:LOC + 8])
        lines.append("\t".join([where, str(ctrl), str(alt), str(shift), str(modal), capture,
                                "+".join(f"{k:x}" for k in keys) or "-", ",".join(map(str, dirs)) or "-", str(moved)]))
        pin.append(f"{sum(1 << (d - 1) for d in set(dirs)):x}")
    with open(out, "w") as f:
        f.write("pointer\tctrl\talt\tshift\tmodal\tcapture\tkeys\tdirs\tmoved\n" + "\n".join(lines) + "\n")
    print(f"{len(lines)} rows -> {out}")
    print("".join(pin))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
