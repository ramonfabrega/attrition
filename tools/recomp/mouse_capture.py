#!/usr/bin/env python3
"""mouse_capture.py — who holds the mouse: the original's window routing run whole, on a packet.

    uv run --locked --project tools/emu python tools/recomp/mouse_capture.py <install> <frame-snapshot.bin> <out.tsv> [--scan]

Item 5474's oracle (`docs/CLIENT_INPUT.md` §107, `docs/CLIENT_FIDELITY.md`
F09). `tools/recomp/drag_form.py` calls `Console::down`, `on_left_up` and
`on_right_up` directly with `this` the console, so who receives a press or
a release, and how long a capture lasts, were outside it (reader C's C-4;
DECISIONS 205 §5). This run enters at the message handlers the window
procedure calls, `SysMessageHandler::OnLButtonDown@00549600`,
`OnLButtonUp@00549730`, `OnRButtonDown@005498f0` and `OnRButtonUp@00549970`,
and `OnMouseMove@00549540` between them: `Window::get_mouse_window@00a4ede0`
picks the window from `internal_capture`, `mouse_capture` and the hit test,
`Window::on_l_button_down` and its three siblings set and clear
`internal_capture` and call the window's own handler, and the handlers take
and drop `mouse_capture` where their own lines do. Nothing on that path is
answered.

**Answered, never run**: `SoundGlobal::play@0097f770` (the acknowledgement),
`Window::update_cursor@00a502e0` (the pointer's image, renderer state no
packet holds; as `drag_form.py`), and `GetKeyState` (no key held).

**The seat** is `right_drag.Seat`'s, slot 1 by default: the console's `who`
and `play`, and its select group poked to one land unit of the slot
(`counted`) or to none (`empty`). `dragging`, `clicking` and `moving_cam`/the
minimap's `dragging` start at 0 and every capture at none, each row from
the packet as loaded.

Rows, one an event of a chain:

    chain  step  event  at  receiver  mouse_capture  internal_capture  dragging  map_dragging  size

`receiver` is the window whose `Window::on_*_button_*` ran (`c` the
console, `m` the minimap, `-` none, else the vtable's class), and
`mouse_capture`/`internal_capture` the holders after the event, coded the
same way. `size` is the local package's size after the event, the orders
it issued. The lines printed last are the pin (`PINNED`, a chain that parts from
it is counted bad and the exit is 1): one a chain, each event's receiver
and the mouse capture after it, then the console's `dragging` and the
package's size after the chain. `D` and `K` are pokes, not events: `D` the
right stroke past its threshold (`clicking` 0, as `Console::on_mouse_move`
:150-167 writes it; the move itself faults on the packet in the
mouseover's lazy load), `K` `cursors.cursor` 14 (a target under the
pointer before the slop). Moves are not run: no handler a move reaches
writes a capture (the export's every writer is a press, a release, a
modal, a hide or a close), and `get_mouse_window` reads each event's own
pixel. A reading instrument:
nothing here is a source, and neither the packet nor the TSV enters the
repository.

`--scan` prints the hit test's window over a grid of pixels instead, with
every capture clear: the layout the chains' pixels are chosen from.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))

GET_MOUSE_WINDOW = 0xA4EDE0
ON_L_DOWN, ON_L_UP, ON_R_DOWN, ON_R_UP, ON_MOVE = 0x549600, 0x549730, 0x5498F0, 0x549970, 0x549540
WIN_L_DOWN, WIN_L_UP, WIN_R_DOWN, WIN_R_UP = 0xA54E20, 0xA54D40, 0xA54B40, 0xA54A60
STUBS = {
    0x97F770: ("SoundGlobal::play", 1, 0),
    0xA502E0: ("Window::update_cursor", 0, 0),
    # The minimap's own camera, renderer state (as `minimap_right.py`):
    # `BaseCamera::select` and the camera's jump, `update_world_map`.
    0x537C90: ("BaseCamera::select", 0, 0),
    0x8D2BA0: ("WorldMap::update_world_map", 0, 0),
    # The acknowledgements' sound refs (`GroupData::play_sound`'s callees).
    0x97FB30: ("SoundRef::play", 0, 0),
    0x97FB80: ("SoundRef::play", 2, 0),
    # The click's pick walk (`on_left_up` :171-177): F05's, recorded as
    # `click`. It loads graphics data lazily, which no packet holds.
    0x7C3BC0: ("Console::left_click", 2, 0),
}
GET_MOUSE_LOC = 0x8D26A0  # `WorldMap::get_mouse_loc`, thiscall, two pointers, `ret 8`
# The world point `get_mouse_loc` answers over the minimap's pixels, and
# off them a point off the map (§77.10's reading, not this tool's).
MAP_POINT, OFF_MAP = (12000, 12000), (-1, -1)
GLOBALS = {
    "mouse_capture": 0xE334F4, "nc_mouse_capture": 0xE334F0,
    "internal_capture": 0xE33384, "nc_internal_capture": 0xE333B4,
    "tracking_window": 0xE333B0, "last_mouse_move": 0xE33500,
    "modal": 0xE334D8, "graphsys": 0xE335A0, "video": 0xE335EC,
    "console": 0xC06210, "worldmap": 0xE399AC,
}
WINDOW_GLOBALS = (0xE33000, 0x1000)
DRAGGING, CLICKING = 0x2DC, 0x2F0
SCALE_X, SCALE_Y = None, None


def vtable_names(install):
    """vtable address -> class, from the map's `??_7Class@@6B@` symbols."""
    out = {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1].startswith("??_7") and parts[1].endswith("@@6B@"):
            name = parts[1][4:-5]
            if "@" not in name:
                out[int(parts[2], 16)] = name
    return out


class Rig:
    def __init__(self, install, packet):
        import callfn
        import step4
        from difftest import EmuMachine, load_into_unicorn
        from image import Image
        from snapshot import Snapshot
        from unicorn import UC_HOOK_CODE

        exe = os.path.join(install, "riseofnations.exe")
        snap = Snapshot(packet)
        self.m = EmuMachine(callfn.Image(exe), Image(exe).imports())
        load_into_unicorn(self.m, callfn.Image(exe), snap)
        self.m.patch_iat()
        self.uc = uc = self.m.uc
        # Every import `step4.Stubs` answers: `GetKeyState` 0 (no key held),
        # the clock, the allocator.
        stubs = step4.Stubs(uc)
        (teb, _, _), _ = step4.find_teb(snap, snap.thread)
        step4.set_fs(uc, teb)
        uc.hook_del(self.m.stub_hook)
        uc.mem_map(step4.FRAME_STACK, step4.FRAME_STACK_SIZE)
        self.unstubbed = []

        def on_import(uc, a, _s, _):
            n = self.m.stubs.get(a, "?")
            if not stubs.handle(n):
                self.unstubbed.append(n)
                uc.emu_stop()

        uc.hook_add(UC_HOOK_CODE, on_import, begin=step4.STUBS, end=step4.STUBS + 0xFFF)
        self.names = vtable_names(install)
        self.console = self.u32(GLOBALS["console"])
        self.worldmap = self.u32(GLOBALS["worldmap"])
        self.received = []
        for a in STUBS:
            self.uc.hook_add(UC_HOOK_CODE, self._stub, begin=a, end=a)
        for a in (WIN_L_DOWN, WIN_L_UP, WIN_R_DOWN, WIN_R_UP):
            self.uc.hook_add(UC_HOOK_CODE, self._receive, begin=a, end=a)
        self.uc.hook_add(UC_HOOK_CODE, self._mouse_loc, begin=GET_MOUSE_LOC, end=GET_MOUSE_LOC)
        self.pointer = (0, 0)
        self.calls = []

    def page_in(self, a, n=4):
        pass  # the packet is loaded whole

    def u32(self, a):
        self.page_in(a)
        return struct.unpack("<I", self.uc.mem_read(a, 4))[0]

    def w32(self, a, v):
        self.page_in(a)
        self.uc.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    def _stub(self, uc, address, size, _):
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        name, nargs, answer = STUBS[address]
        if name == "WorldMap::update_world_map":
            self.calls.append("cam")
        elif name == "Console::left_click":
            self.calls.append("click")
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret = struct.unpack("<I", uc.mem_read(esp, 4))[0]
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    def _mouse_loc(self, uc, address, size, _):
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret, px, py = struct.unpack("<III", uc.mem_read(esp, 12))
        x, y = MAP_POINT if self.pointer == MAP else OFF_MAP
        uc.mem_write(px, struct.pack("<i", x))
        uc.mem_write(py, struct.pack("<i", y))
        uc.reg_write(UC_X86_REG_EAX, 1)
        uc.reg_write(UC_X86_REG_ESP, esp + 12)
        uc.reg_write(UC_X86_REG_EIP, ret)

    def _receive(self, uc, address, size, _):
        from unicorn.x86_const import UC_X86_REG_ECX
        self.received.append(uc.reg_read(UC_X86_REG_ECX))

    def code(self, w):
        if w == 0:
            return "-"
        if w == self.console:
            return "c"
        if w == self.worldmap:
            return "m"
        return self.names.get(self.u32(w), f"?{w:08x}")

    def hit(self, x, y, release=1):
        import step4
        at = step4.FRAME_STACK + 0x100
        self.w32(at, x)
        self.w32(at + 4, y)
        return self.m.call(GET_MOUSE_WINDOW, (at, at + 4, release), max_insns=200_000)


def scan(rig, step=40):
    for k in ("mouse_capture", "nc_mouse_capture", "internal_capture", "nc_internal_capture"):
        rig.w32(GLOBALS[k], 0)
    gs = rig.u32(GLOBALS["graphsys"])
    print(f"console {rig.console:08x} worldmap {rig.worldmap:08x} graphsys {gs:08x} "
          f"video {rig.u32(GLOBALS['video']):08x} modal {rig.u32(GLOBALS['modal']):08x}")
    legend, rows = {}, []
    for y in range(0, 1080, step):
        line = []
        for x in range(0, 1920, step):
            w = rig.hit(x, y)
            c = rig.code(w)
            if len(c) > 1:
                c = legend.setdefault(c, chr(ord("A") + len(legend)))
            line.append(c)
        rows.append(f"{y:5d} " + "".join(line))
    print("\n".join(rows))
    print(" ".join(f"{v}={k}" for k, v in legend.items()))


# The main view's pixels and the minimap's, off `--scan` on run1164's packet
# (frame 4528): `c` over the whole field above y 900, `m` at (480, 1000).
MAIN, MAIN2, MAIN3, MAP = (500, 400), (560, 440), (600, 450), (480, 1000)
# (chain, the select group counted or empty, events). An event is a button
# (`L`/`R`) and `+` a press or `-` a release, or `~` a move, at a pixel.
CHAINS = (
    # C-1: the right drag, a left press that cycles, its release, the right
    # released over the minimap; and over the main view, the control.
    ("cycle_release_on_map", 1, (("R+", MAIN), ("D", MAIN2), ("L+", MAIN2), ("L-", MAIN2),
                                 ("R-", MAP))),
    # C-1's sequel: the console never saw the right release, so `dragging`
    # stays 2 and the next left press on the main view cycles again.
    ("cycle_release_on_map_then_click", 1, (("R+", MAIN), ("D", MAIN2), ("L+", MAIN2), ("L-", MAIN2),
                                            ("R-", MAP), ("L+", MAIN), ("L-", MAIN))),
    ("cycle_release_on_main", 1, (("R+", MAIN), ("D", MAIN2), ("L+", MAIN2), ("L-", MAIN2),
                                  ("R-", MAIN3))),
    # C-1's second input: the right pressed still, a left click under 3.
    ("still_click_release_on_map", 1, (("K", MAIN), ("R+", MAIN), ("L+", MAIN), ("L-", MAIN),
                                       ("R-", MAP))),
    # C-3: nothing selected; the right held on the main view, a left click on
    # the minimap; the left held, a right click on the minimap.
    ("empty_right_held_left_on_map", 0, (("R+", MAIN), ("L+", MAP), ("L-", MAP),
                                         ("R-", MAP))),
    ("empty_left_held_right_on_map", 0, (("L+", MAIN), ("R+", MAP), ("R-", MAP),
                                         ("L-", MAP))),
    # The minimap's own captures, and a press of the other button under them.
    ("map_right_release_on_main", 1, (("R+", MAP), ("R-", MAIN))),
    ("main_right_release_on_map", 1, (("R+", MAIN), ("R-", MAP))),
    ("map_right_left_on_main", 1, (("R+", MAP), ("L+", MAIN), ("L-", MAIN),
                                   ("R-", MAIN))),
    ("map_left_right_on_main", 1, (("L+", MAP), ("R+", MAIN), ("R-", MAIN),
                                   ("L-", MAIN))),
)
# The pin: each event's receiver and the mouse capture after it, and the
# console's `dragging` and the package's size after the chain (run1164,
# frame 4528, slot 1). A chain that parts from it is counted bad.
PINNED = {
    "cycle_release_on_map": "R+cc L+cc L-c- R-m- 2/27",
    "cycle_release_on_map_then_click": "R+cc L+cc L-c- R-m- L+cc L-c- 2/27",
    "cycle_release_on_main": "R+cc L+cc L-c- R-c- 0/27",
    "still_click_release_on_map": "R+cc L+cc L-cclick- R-m- 0/27",
    "empty_right_held_left_on_map": "R+cc L+cc L-cclick- R-m- 0/0",
    "empty_left_held_right_on_map": "L+cc R+cc R-c- L-m- 0/0",
    "map_right_release_on_main": "R+mm R-m- 0/0",
    "main_right_release_on_map": "R+cc R-c- 0/27",
    "map_right_left_on_main": "R+mm L+mcamm L-m- R-c- 0/0",
    "map_left_right_on_main": "L+mcamm R+mm R-m- L-c- 0/0",
}
ENTRY = {"L+": ON_L_DOWN, "L-": ON_L_UP, "R+": ON_R_DOWN, "R-": ON_R_UP, "~": ON_MOVE}
MAP_DRAGGING, MAP_MOVING_CAM = 0x1324, 0x1320
RETURNED = "returned"
CURSOR = 0xE8A760 + 0x18  # `?cursors@@3VCursors@@A` `+0x18`
PREFS = 0xECD030 + 0x34  # `?player_profile@@3UPlayerProfile@@A` `+0x34`


def chain(install, packet, who, member, counted, events):
    from right_drag import Seat
    from panels import GROUP_SIZE
    rig = Rig(install, packet)
    s = Seat(install, packet, who)
    group = s.groups + who * GROUP_SIZE
    pokes = s.seat(who) + [
        (group + 0xC, struct.pack("<I", counted)), (group + 0x49, bytes([0, who])),
        (group + 0x8CC, struct.pack("<h", member)),
        (rig.console + DRAGGING, struct.pack("<I", 0)), (rig.console + CLICKING, struct.pack("<I", 0)),
        (rig.worldmap + MAP_MOVING_CAM, struct.pack("<ii", 0, 0)),
        (s.package + 0x10, struct.pack("<h", 0)),
    ]
    # `player_profile.prefs` with `0x400` clear: the formation drag on
    # (`is_dragging_formation` :13-16), as `drag_form.py`'s rows.
    prefs = rig.u32(PREFS)
    pokes.append((PREFS, struct.pack("<I", prefs & ~0x400)))
    for a, v in pokes:
        rig.page_in(a, len(v))
        rig.uc.mem_write(a, v)
    for k in ("mouse_capture", "nc_mouse_capture", "internal_capture", "nc_internal_capture",
              "tracking_window", "last_mouse_move"):
        rig.w32(GLOBALS[k], 0)
    rows = []
    for ev, (x, y) in events:
        rig.received.clear()
        rig.calls.clear()
        rig.pointer = (x, y)
        if ev == "K":
            # `cursors.cursor` not −1: a press over a target before the slop,
            # so `is_dragging_formation` :23 answers no (drag_form's
            # `clicking_cursor_14`).
            rig.w32(CURSOR, 14)
            continue
        if ev == "D":
            # The right stroke past `click_drag_right_sensitive`:
            # `Console::on_mouse_move` :150-167 writes `clicking` 0 (F04's
            # run). Poked, since the move's mouseover faults on the packet.
            rig.w32(rig.console + CLICKING, 0)
            continue
        args = (x, y) if ev in ("L-", "R-", "~") else (0, x, y)
        try:
            rig.m.call(ENTRY[ev], args, ecx=0, max_insns=20_000_000)
            stop = RETURNED
        except RuntimeError as e:
            stop = f"fault: {e}"
        if rig.unstubbed:
            stop = f"import not stubbed: {rig.unstubbed}"
            rig.unstubbed.clear()
        size = struct.unpack("<h", bytes(rig.uc.mem_read(s.package + 0x10, 2)))[0]
        rows.append((ev, (x, y), "".join(rig.code(w) for w in rig.received) + "".join(rig.calls) or "-",
                     rig.code(rig.u32(GLOBALS["mouse_capture"])), rig.code(rig.u32(GLOBALS["internal_capture"])),
                     rig.u32(rig.console + DRAGGING), rig.u32(rig.worldmap + MAP_DRAGGING), size, stop))
        if stop != RETURNED:
            break
    return rows


def main(argv):
    if len(argv) < 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:4]
    if "--scan" in argv:
        scan(Rig(install, packet))
        return 0
    from right_drag import PLANES, CARAVAN, Seat, objects_of
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 1
    s = Seat(install, packet, who)
    land = [o for o in objects_of(s.mem, s.g["objects"], who)
            if o[1] < 0x192 and o[1] not in PLANES + (CARAVAN, 0x13E, 0x32, 0x33)]
    if not land:
        sys.exit("mouse_capture.py: no land unit of the slot on this packet")
    member = land[0][0]
    print(f"packet {packet}: frame {s.snap.frame}, who {who}, member {member} type {land[0][1]:#x}", flush=True)
    lines, pin, bad = [], [], 0
    for name, counted, events in CHAINS:
        rows = chain(install, packet, who, member, counted, events)
        trail = []
        for i, (ev, at, recv, cap, internal, dragging, mdrag, size, stop) in enumerate(rows):
            lines.append("\t".join(map(str, (name, i, ev, f"{at[0]},{at[1]}", recv, cap, internal, dragging,
                                              mdrag, size, stop))))
            print(lines[-1], flush=True)
            if ev != "~":
                trail.append(f"{ev}{recv}{cap}")
        last = rows[-1]
        got = " ".join(trail) + f" {last[5]}/{last[7]}"
        # A chain is an answer only when every run in it returned.
        if any(r[-1] != RETURNED for r in rows) or PINNED.get(name) != got:
            bad += 1
            print(f"{name}: parts from its pin: {got!r} against {PINNED.get(name)!r}", flush=True)
        pin.append(f"{name}={got}")
    with open(out, "w") as f:
        f.write("chain\tstep\tevent\tat\treceiver\tmouse_capture\tinternal_capture\tdragging\t"
                "map_dragging\tsize\tstop\n" + "\n".join(lines) + "\n")
    print(f"{len(lines)} rows -> {out}; {bad} bad (a run that did not return, or a chain off its pin)")
    for p in pin:
        print(p)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
