#!/usr/bin/env python3
"""mouse_capture.py — who holds the mouse: the original's window routing run whole, on a packet.

    uv run --locked --project tools/emu python tools/recomp/mouse_capture.py <install> <frame-snapshot.bin> <out.tsv> [--scan | --grid <step> [--box X0,Y0,X1,Y1] | --at X,Y]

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

**Item 5494's chains** (`MORE`, `docs/CLIENT_INPUT.md` §115) enter at the
middle's, the extra buttons' and the wheel's own message handlers, a key at
`get_key_window` and `on_key` (`OnKey`'s own two calls), and open and close
the diplomacy screen by `IFaceDiploBase::update_visibility@00801d00`, its
`set_modal` and `find_button` running. Answered beside the above:
`Console::map_click@007c3b30` (recorded as `map<n>`, its button code),
`TerrainOut::convert_mouse_to_terrain`, `IFaceDiplo::init` (its layout: the
packet's stands), `Window::show` (the shown bit alone), `flush_input` and
`MapVirtualKeyW`. `GetKeyState(4)` answers held while a chain's middle is.
`H` is the hit test a move runs (`get_mouse_window`, `param_3` 1). One
machine serves every chain, its stores undone between them.

**Item 5511's chains** (`panels()`, `docs/CLIENT_INPUT.md` §115.8): the bar's
windows, the resources strip and the chat box, reader D's D1 to D5 and D10.
`N` is `Window::set_modal(2)` run whole on `chat_box`, its visible bit set by
hand (`ChatBox::exec@0093cf80` ends in it), and `n` its closing, `modal` and
its count poked to 0. `S` prints where the left stroke's `select_x` stands,
from `MAIN`. A panel's own children that are buttons are `IFaceButton`: their
presses take `mouse_capture` and are not in a chain.

`--scan` prints the hit test's window over a grid of pixels instead, with
every capture clear: the layout the chains' pixels are chosen from.

`--grid <step>` (item 5527, `docs/CLIENT_INPUT.md` §118) asks the same hit
test at every `step`th pixel both ways over 1920 x 1080, from (0, 0), and
writes `<out.tsv>`: a row a rectangle of cells that one window takes, with
the window's class, its parent's, its own rectangle on the screen (left,
top, right, bottom, the last two not in), its `id`, and a button's
`option`, `index` and `flags`. Every capture is clear and every hit is asked
of the packet as loaded. The rectangles are disjoint and cover the grid, so
`cells` sums to it. Nothing is named ahead of the run. The output is
`~/ron-data/mouse-capture/grid-<run>.tsv`, generated on demand, never in git:

    ... mouse_capture.py <install> ~/ron-golden/run1164/map-7/frame-snapshot.bin \
        ~/ron-data/mouse-capture/grid-1164.tsv --grid 4

`--box X0,Y0,X1,Y1` (item 5576, §130) holds the grid to a rectangle, its
right and bottom not in, so that a step of 1 can stand on an edge: the
minimap's own is 324,908,647,1072, two pixels round the map's window, and
its table is `~/ron-data/mouse-capture/map-<run>.tsv`.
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
# The middle and the extra buttons, the wheel and a key (item 5494).
ON_M_DOWN, ON_M_UP, ON_X_DOWN, ON_X_UP, ON_WHEEL = 0x5497D0, 0x549850, 0x549A10, 0x549A90, 0x5493E0
WIN_M_DOWN, WIN_M_UP, WIN_X_DOWN, WIN_X_UP = 0xA54CB0, 0xA54BD0, 0xA549E0, 0xA54900
GET_KEY_WINDOW, ON_KEY = 0xA4F5B0, 0xA54EF0
MAP_VIRTUAL_KEY = 0xC8DC78  # the lazily found `MapVirtualKeyW`, answered 0
# The diplomacy screen: its class's vtable, its opening, its closing.
DIPLO_VTABLE, DIPLO_UPDATE, DIPLO_OPEN = 0xB29BF8, 0x801D00, 0x468
# The chat box: `?chat_box@@3VChatBox@@A`, `Window::set_modal`, its count.
CHAT_BOX, SET_MODAL, MODAL_COUNT = 0xEB0900, 0xA55460, 0xE33380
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
    # The wheel's and the other buttons' ground point (terrain the packet's
    # graphics hold) and what they ask of the keymap, recorded as `map<n>`.
    0x874840: ("TerrainOut::convert_mouse_to_terrain", 4, 0),
    0x7C3B30: ("Console::map_click", 3, 0),
    # The diplomacy screen's layout, its shown bit's redraw, the input
    # queue's flush: the bit is written by the stub, the captures by the
    # original's own `set_modal`.
    0x800CA0: ("IFaceDiplo::init", 1, 0),
    0xA55B30: ("Window::show", 1, 0),
    0x5388D0: ("flush_input", 0, 0),
    # A button's timer stopped: it asks `graphsys`, whose vtable is a
    # library's no packet holds (item 5514).
    0x5382E0: ("Time::stop", 0, 0),
    # What a button's click and right click run, recorded (item 5514).
    0x8164F0: ("IFaceOptions::on_button_clicked", 1, 0),
    0x8164A0: ("IFaceOptions::on_button_right_clicked", 1, 0),
    # The right click's of the other parents, vslot +0x2d8 (item 5538).
    0x811320: ("IFaceMainBase::on_button_right_clicked", 1, 0),
    0x41D760: ("Window::on_button_right_clicked", 1, 0),
}
# `Button::on_mouse_move` :23, the button's picture asked its rectangle
# (left, right, top, bottom), renderer state: answered with a grid cell's.
PICTURE_RECT, PICTURE_RECT_AFTER, CELL_RECT = 0x52562B, 0x525631, (0, 60, 0, 40)
# `IFaceSelected::check_mouse_accept@00826d30`'s call of the same slot, run under
# a closed bar alone (item 5554). `d3dgl.dll` is not in a packet, and its slot
# +0xcc, 0x1000cc80, is `*out = this[+0x28..+0x30]`: the picture's own rectangle,
# which the packet holds, so it is copied from there and nothing is answered.
ACCEPT_RECT, ACCEPT_RECT_AFTER, PICTURE_OWN = 0x826D93, 0x826D99, 0x28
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
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE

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
            if n.split("!")[-1] == "Sleep":
                # `Button::on_up` holds a press down for its `timing`.
                from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP
                esp = uc.reg_read(UC_X86_REG_ESP)
                uc.reg_write(UC_X86_REG_EIP, self.u32(esp))
                uc.reg_write(UC_X86_REG_ESP, esp + 8)
            elif not stubs.handle(n):
                self.unstubbed.append(n)
                uc.emu_stop()

        uc.hook_add(UC_HOOK_CODE, on_import, begin=step4.STUBS, end=step4.STUBS + 0xFFF)
        self.names = vtable_names(install)
        self.console = self.u32(GLOBALS["console"])
        self.worldmap = self.u32(GLOBALS["worldmap"])
        self.received = []
        for a in STUBS:
            self.uc.hook_add(UC_HOOK_CODE, self._stub, begin=a, end=a)
        for a in (WIN_L_DOWN, WIN_L_UP, WIN_R_DOWN, WIN_R_UP, WIN_M_DOWN, WIN_M_UP, WIN_X_DOWN, WIN_X_UP):
            self.uc.hook_add(UC_HOOK_CODE, self._receive, begin=a, end=a)
        self.uc.hook_add(UC_HOOK_CODE, self._mouse_loc, begin=GET_MOUSE_LOC, end=GET_MOUSE_LOC)
        self.uc.hook_add(UC_HOOK_CODE, self._picture_rect, begin=PICTURE_RECT, end=PICTURE_RECT)
        self.uc.hook_add(UC_HOOK_CODE, self._own_rect, begin=ACCEPT_RECT, end=ACCEPT_RECT)
        self.pointer = (0, 0)
        self.calls = []
        # Every store after this line is undone by `reset`: one machine
        # serves every chain, each from the packet as loaded.
        self.undo, write = [], uc.mem_write

        def logged(at, data):
            self.undo.append((at, bytes(uc.mem_read(at, len(data)))))
            write(at, bytes(data))

        def on_store(uc, _access, at, size, _value, _):
            self.undo.append((at, bytes(uc.mem_read(at, size))))

        self.write, uc.mem_write = write, logged
        self.on_store = on_store
        self.store_hook = uc.hook_add(UC_HOOK_MEM_WRITE, on_store)
        self.diplo = None
        # `mov eax, 0; ret 8`, past the stack's own use of its page.
        self.vk_stub = step4.FRAME_STACK + 0x200
        write(self.vk_stub, bytes([0x31, 0xC0, 0xC2, 0x08, 0x00]))

    def reset(self):
        for at, old in reversed(self.undo):
            self.write(at, old)
        self.undo.clear()

    def find_diplo(self, snap):
        """The one `IFaceDiplo`: the window whose first word is its vtable."""
        if self.diplo is None:
            want, found = struct.pack("<I", DIPLO_VTABLE), []
            for lo, hi, _ in list(self.uc.mem_regions()):
                data = bytes(self.uc.mem_read(lo, hi - lo + 1))
                i = data.find(want)
                while i >= 0:
                    if (lo + i) % 4 == 0 and not 0x401000 <= lo + i < 0xB00000:
                        found.append(lo + i)
                    i = data.find(want, i + 1)
            if len(found) != 1:
                raise RuntimeError(f"IFaceDiplo: {[hex(a) for a in found]}")
            self.diplo = found[0]
        return self.diplo

    def page_in(self, a, n=4):
        pass  # the packet is loaded whole

    def u32(self, a):
        self.page_in(a)
        return struct.unpack("<I", self.uc.mem_read(a, 4))[0]

    def i32(self, a):
        return struct.unpack("<i", self.uc.mem_read(a, 4))[0]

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
        elif name == "IFaceOptions::on_button_clicked":
            self.calls.append("press")
        elif name.endswith("::on_button_right_clicked"):
            self.calls.append("rpress")
        esp = uc.reg_read(UC_X86_REG_ESP)
        if name == "Console::map_click":
            self.calls.append(f"map{self.u32(esp + 4)}")
        elif name == "Window::show":
            from unicorn.x86_const import UC_X86_REG_ECX
            w = uc.reg_read(UC_X86_REG_ECX)
            self.w32(w + 8, self.u32(w + 8) | 1)
        ret = struct.unpack("<I", uc.mem_read(esp, 4))[0]
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    def _picture_rect(self, uc, address, size, _):
        from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP
        esp = uc.reg_read(UC_X86_REG_ESP)
        uc.mem_write(self.u32(esp), struct.pack("<4h", *CELL_RECT))
        uc.reg_write(UC_X86_REG_ESP, esp + 4)
        uc.reg_write(UC_X86_REG_EIP, PICTURE_RECT_AFTER)

    def _own_rect(self, uc, address, size, _):
        from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP
        esp, picture = uc.reg_read(UC_X86_REG_ESP), uc.reg_read(UC_X86_REG_ECX)
        uc.mem_write(self.u32(esp), bytes(uc.mem_read(picture + PICTURE_OWN, 8)))
        uc.reg_write(UC_X86_REG_ESP, esp + 4)
        uc.reg_write(UC_X86_REG_EIP, ACCEPT_RECT_AFTER)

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


# `Window::parent`, `rect_client` (left, right, top, bottom, in the parent's),
# `id`; `IFaceButton::option`, `index` and `flags` (the export's `types.txt`).
PARENT, RECT_CLIENT, WINDOW_ID = 0x74, 0x126, 0xC
BUTTON_OPTION, BUTTON_INDEX, BUTTON_FLAGS = 0x330, 0x358, 0x3BC
SCREEN = (1920, 1080)
GRID_COLUMNS = ("x0", "y0", "x1", "y1", "cells", "class", "parent", "left", "top", "right", "bottom",
                "id", "option", "index", "flags", "window")


def window_row(rig, w):
    """What the table says of a window: read off the packet, never named here."""
    if w == 0:
        return ("-",) + ("",) * 10
    left, right, top, bottom = struct.unpack("<4h", rig.uc.mem_read(w + RECT_CLIENT, 8))
    parent = up = rig.u32(w + PARENT)
    while up:
        dx, _, dy, _ = struct.unpack("<4h", rig.uc.mem_read(up + RECT_CLIENT, 8))
        left, right, top, bottom = left + dx, right + dx, top + dy, bottom + dy
        up = rig.u32(up + PARENT)
    # The two whose vtable the map's plain names do not hold, as `code`.
    names = {rig.console: "Console", rig.worldmap: "WorldMap", 0: "-"}
    cls, over = (names.get(a) or rig.names.get(rig.u32(a), "?") for a in (w, parent))
    button = ("", "", "")
    if cls == "IFaceButton":
        flags = struct.unpack("<H", rig.uc.mem_read(w + BUTTON_FLAGS, 2))[0]
        button = (rig.i32(w + BUTTON_OPTION), rig.i32(w + BUTTON_INDEX), f"{flags:#x}")
    return (cls, over, left, top, right, bottom,
            rig.i32(w + WINDOW_ID), *button, f"{w:08x}")


def grid(rig, step, out, box=(0, 0) + SCREEN):
    from unicorn import UC_HOOK_MEM_WRITE

    import callfn
    for k in ("mouse_capture", "nc_mouse_capture", "internal_capture", "nc_internal_capture"):
        rig.w32(GLOBALS[k], 0)
    rig.undo.clear()
    # The stack's stores need no undoing, and are all but a few of a hit's.
    rig.uc.hook_del(rig.store_hook)
    for lo, hi in ((0, callfn.STACK_BASE - 1), (callfn.STACK_BASE + callfn.STACK_SIZE, 0xFFFFFFFF)):
        rig.uc.hook_add(UC_HOOK_MEM_WRITE, rig.on_store, begin=lo, end=hi)
    done, open_ = [], {}  # (x0, x1, window) -> [y0, y1]
    for y in range(box[1], box[3], step):
        runs = []
        for x in range(box[0], box[2], step):
            w = rig.hit(x, y)
            rig.reset()
            if runs and runs[-1][2] == w:
                runs[-1][1] = x
            else:
                runs.append([x, x, w])
        now = {}
        for x0, x1, w in runs:
            now[(x0, x1, w)] = [open_.pop((x0, x1, w), [y])[0], y]
        done += [(k, v) for k, v in open_.items()]
        open_ = now
    done += list(open_.items())
    done.sort(key=lambda r: (r[1][0], r[0][0]))
    told, total, by = {}, 0, {}
    with open(out, "w") as f:
        f.write("\t".join(GRID_COLUMNS) + "\n")
        for (x0, x1, w), (y0, y1) in done:
            row = told.setdefault(w, window_row(rig, w))
            cells = ((x1 - x0) // step + 1) * ((y1 - y0) // step + 1)
            total += cells
            by[w] = by.get(w, 0) + cells
            f.write("\t".join(map(str, (x0, y0, x1, y1, cells) + row)) + "\n")
    want = len(range(box[0], box[2], step)) * len(range(box[1], box[3], step))
    print(f"grid {step} px: {total} cells of {want}, {len(done)} rectangles, {len(by)} windows, "
          f"modal {rig.u32(GLOBALS['modal']):08x} -> {out}")
    for w, n in sorted(by.items(), key=lambda t: -t[1]):
        print(f"{n:7d} " + " ".join(map(str, told[w])))
    return 0 if total == want else 1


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
# frame 4528, slot 1), then `moving_cam` after it (item 5494); beside the
# ten, `w` the drag's width and how far a key moved its ground anchor. A
# chain that parts from it is counted bad.
PINNED = {
    "cycle_release_on_map": "R+cc L+cc L-c- R-m- 2/27/0",
    "cycle_release_on_map_then_click": "R+cc L+cc L-c- R-m- L+cc L-c- 2/27/0",
    "cycle_release_on_main": "R+cc L+cc L-c- R-c- 0/27/0",
    "still_click_release_on_map": "R+cc L+cc L-cclick- R-m- 0/27/0",
    "empty_right_held_left_on_map": "R+cc L+cc L-cclick- R-m- 0/0/0",
    "empty_left_held_right_on_map": "L+cc R+cc R-c- L-m- 0/0/0",
    "map_right_release_on_main": "R+mm R-m- 0/0/0",
    "main_right_release_on_map": "R+cc R-c- 0/27/0",
    "map_right_left_on_main": "R+mm L+mcamm L-m- R-c- 0/0/0",
    "map_left_right_on_main": "L+mcamm R+mm R-m- L-c- 0/0/1",
    "mid_map_left_main": "M+m- L+mcamm L-m- M-m- 0/0/0",
    "mid_main_left_map": "M+c- L+cc L-cclick- M-c- 0/0/0",
    "mid_map_right_main": "M+m- R+mm R-m- M-m- 0/0/0",
    "mid_main_release_map": "M+c- M-m- 0/0/0",
    "mid_main": "M+c- M-cmap3- 0/0/0",
    "mid_map": "M+m- M-mmap3- 0/0/0",
    "right_held_mid_map_left_main": "R+cc M+cc L+cc L-c- M-m- R-c- 0/27/0",
    "right_freed_mid_map_left_main": "R+cc L+cc L-c- M+m- L+mcamm L-m- M-m- R-c- 0/27/0",
    "right_freed_mid_main_left_map": "R+cc L+cc L-c- M+c- L+cc L-c- M-c- R-c- 0/27/0",
    "map_left_mid_click": "L+mcamm M+mm M-mmap3- L-c- 0/0/1",
    "map_left_mid_click_map": "L+mcamm M+mm M-mmap3- L-m- 0/0/0",
    "main_left_mid_map": "L+cc M+cc M-cmap3c L-cclick- 0/0/0",
    "extra_map_left_main": "X+m- L+mcamm L-m- X-mmap4- 0/0/0",
    "extra_main_left_map": "X+c- L+cc L-cclick- X-cmap4- 0/0/0",
    "extra_main_release_map": "X+c- X-mmap4- 0/0/0",
    "map_left_extra": "L+mcamm X+mm X-mmap4m L-m- 0/0/0",
    "decided_cycle": "R+cc L+cc L-cclick- R-c- 0/0/0",
    "decided_drag": "R+cc R-c- 0/0/0",
    "decided_still": "R+cc R-c- 0/0/0",
    "decided_under_drag": "R+cc L+cc L-cclick- R-c- 0/0/0",
    "decided_map_right": "R+mm R-m- 0/0/0",
    "map_right": "R+mm R-m- 0/27/0",
    "decided_left": "L+cc L-cclick- 0/0/0",
    "decided_map_left": "L+mcamm L-m- 0/0/0",
    "diplo_right": "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    "diplo_left": "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    "diplo_mid": "O-- M+IFaceDiplo- M-IFaceDiplo- 0/0/0",
    "diplo_extra": "O-- X+IFaceDiplo- X-IFaceDiplo- 0/0/0",
    "diplo_map_left": "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    "diplo_map_right": "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    "diplo_wheel": "O-- W+-- W--- 0/0/0",
    "diplo_under_drag": "R+cc O-- R-IFaceDiplo- 2/0/0",
    "diplo_under_drag_then_click": "R+cc O-- R-IFaceDiplo- C-- L+cc L-c- R+cc R-c- 0/27/0",
    "diplo_under_left": "L+cc O-- L-IFaceDiplo- C-- L+cc L-cclick- 0/0/0",
    "diplo_under_map_left": "L+mcamm O-- L-IFaceDiplo- 0/0/1",
    "follow_main": "L+mcamm R+mm R-m- L-c- Hc- 0/0/1",
    "follow_frame": "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/1",
    "follow_map": "L+mcamm R+mm R-m- L-c- Hm- 0/0/1",
    "follow_corner": "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/0",
    "follow_main_click": "L+mcamm R+mm R-m- L-c- L+cc L-cclick- R+cc R-c- 0/27/1",
    "follow_map_release": "L+mcamm R+mm R-m- L-c- L+cc L-cclick- 0/0/1",
    "follow_diplo": "L+mcamm R+mm R-m- L-c- O-- HIFaceDiplo- L+IFaceDiplo- L-IFaceDiplo- 0/0/1",
    "mid_wheel": "M+c- W-map3- M-cmap3- 0/0/0",
    "wheel": "W+map1- W-map2- 0/0/0",
    "wheel_drag": "R+cc W--c W--c W+-c R-c- 0/27/0 w55 0,0",
    "wheel_drag_top": "R+cc W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c R-c- 0/27/0 w100 0,0",
    "wheel_drag_foot": "R+cc W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c R-c- 0/27/0 w0 0,0",
    "wheel_still": "R+cc W--c R-c- 0/27/0",
    "wheel_still_target": "R+cc W-map2c R-c- 0/27/0",
    "wheel_empty": "R+cc W-map2c R-c- 0/0/0 w-1 0,0",
    "wheel_left": "L+cc W-map2c L-cclick- 0/0/0",
    "wheel_both": "R+cc L+cc W-map2c R-c- 0/0/0",
    "wheel_drag_over_map": "R+cc W--c R-c- 0/27/0 w55 0,0",
    "wheel_over_map": "W--- 0/0/0",
    "wheel_decided": "R+cc W-map2c R-c- 0/0/0 w50 0,0",
    "key_21": "R+cc V21c=1c R-c- 0/27/0 w50 0,-96",
    "key_22": "R+cc V22c=1c R-c- 0/27/0 w50 96,0",
    "key_23": "R+cc V23c=1c R-c- 0/27/0 w50 0,96",
    "key_24": "R+cc V24c=1c R-c- 0/27/0 w50 -96,0",
    "key_25": "R+cc V25c=1c R-c- 0/27/0 w50 -69,69",
    "key_26": "R+cc V26c=1c R-c- 0/27/0 w50 -69,-68",
    "key_27": "R+cc V27c=1c R-c- 0/27/0 w50 96,0",
    "key_28": "R+cc V28c=1c R-c- 0/27/0 w50 68,69",
    "key_61": "R+cc V61c=1c R-c- 0/0/0 w50 0,0",
    "key_62": "R+cc V62c=1c R-c- 0/0/0 w50 0,0",
    "key_63": "R+cc V63c=1c R-c- 0/0/0 w50 0,0",
    "key_64": "R+cc V64c=1c R-c- 0/0/0 w50 0,0",
    "key_65": "R+cc V65c=1c R-c- 0/0/0 w50 0,0",
    "key_66": "R+cc V66c=1c R-c- 0/0/0 w50 0,0",
    "key_67": "R+cc V67c=1c R-c- 0/0/0 w50 0,0",
    "key_68": "R+cc V68c=1c R-c- 0/0/0 w50 0,0",
    "key_69": "R+cc V69c=1c R-c- 0/0/0 w50 0,0",
    "sel_right_click": "R+IFaceSelected- R-IFaceSelected- 0/0/0",
    "sel_right_to_main": "R+IFaceSelected- R-c- 0/0/0",
    "sel_right_left_main": "R+IFaceSelected- L+IFaceSelected- L-c- R-c- 0/0/0",
    "sel_left_click": "L+IFaceSelected- L-IFaceSelected- 0/0/0",
    "sel_left_to_main": "L+IFaceSelected- L-c- 0/0/0",
    "sel_left_right_main": "L+IFaceSelected- R+IFaceSelected- R-c- L-IFaceSelected- 0/0/0",
    "sel_mid_click": "M+IFaceSelected- M-IFaceSelected- 0/0/0",
    "sel_mid_left_main": "M+IFaceSelected- L+IFaceSelected- L-c- M-IFaceSelected- 0/0/0",
    "sel_extra_click": "X+IFaceSelected- X-IFaceSelected- 0/0/0",
    "sel_wheel": "W--- 0/0/0",
    "main_left_to_sel": "L+cc L-cclick- 0/0/0",
    "drag_to_sel": "R+cc R-c- 0/27/0",
    "drag_click_sel": "R+cc L+cc L-c- R-c- 0/27/0",
    "drag_cycle_to_sel": "R+cc L+cc L-c- R-IFaceSelected- L+cc L-c- 2/0/0",
    "gar_right_click": "R+IFaceGarrison- R-IFaceGarrison- 0/0/0",
    "gar_right_to_main": "R+IFaceGarrison- R-c- 0/0/0",
    "gar_right_left_main": "R+IFaceGarrison- L+IFaceGarrison- L-c- R-c- 0/0/0",
    "gar_left_click": "L+IFaceGarrison- L-IFaceGarrison- 0/0/0",
    "gar_left_to_main": "L+IFaceGarrison- L-c- 0/0/0",
    "gar_left_right_main": "L+IFaceGarrison- R+IFaceGarrison- R-c- L-IFaceGarrison- 0/0/0",
    "gar_mid_click": "M+IFaceGarrison- M-IFaceGarrison- 0/0/0",
    "gar_mid_left_main": "M+IFaceGarrison- L+IFaceGarrison- L-c- M-IFaceGarrison- 0/0/0",
    "gar_extra_click": "X+IFaceGarrison- X-IFaceGarrison- 0/0/0",
    "gar_wheel": "W--- 0/0/0",
    "main_left_to_gar": "L+cc L-cclick- 0/0/0",
    "drag_to_gar": "R+cc R-c- 0/27/0",
    "drag_click_gar": "R+cc L+cc L-c- R-c- 0/27/0",
    "drag_cycle_to_gar": "R+cc L+cc L-c- R-IFaceGarrison- L+cc L-c- 2/0/0",
    "opt_right_click": "R+IFaceOptions- R-IFaceOptions- 0/0/0",
    "opt_right_to_main": "R+IFaceOptions- R-c- 0/0/0",
    "opt_right_left_main": "R+IFaceOptions- L+IFaceOptions- L-c- R-c- 0/0/0",
    "opt_left_click": "L+IFaceOptions- L-IFaceOptions- 0/0/0",
    "opt_left_to_main": "L+IFaceOptions- L-c- 0/0/0",
    "opt_left_right_main": "L+IFaceOptions- R+IFaceOptions- R-c- L-IFaceOptions- 0/0/0",
    "opt_mid_click": "M+IFaceOptions- M-IFaceOptions- 0/0/0",
    "opt_mid_left_main": "M+IFaceOptions- L+IFaceOptions- L-c- M-IFaceOptions- 0/0/0",
    "opt_extra_click": "X+IFaceOptions- X-IFaceOptions- 0/0/0",
    "opt_wheel": "W--- 0/0/0",
    "main_left_to_opt": "L+cc L-cclick- 0/0/0",
    "drag_to_opt": "R+cc R-c- 0/27/0",
    "drag_click_opt": "R+cc L+cc L-c- R-c- 0/27/0",
    "drag_cycle_to_opt": "R+cc L+cc L-c- R-IFaceOptions- L+cc L-c- 2/0/0",
    "res_right_click": "R+IFaceResources- R-IFaceResources- 0/0/0",
    "res_right_to_main": "R+IFaceResources- R-c- 0/0/0",
    "res_right_left_main": "R+IFaceResources- L+IFaceResources- L-c- R-c- 0/0/0",
    "res_left_click": "L+IFaceResources- L-IFaceResources- 0/0/0",
    "res_left_to_main": "L+IFaceResources- L-c- 0/0/0",
    "res_left_right_main": "L+IFaceResources- R+IFaceResources- R-c- L-IFaceResources- 0/0/0",
    "res_mid_click": "M+IFaceResources- M-IFaceResources- 0/0/0",
    "res_mid_left_main": "M+IFaceResources- L+IFaceResources- L-c- M-IFaceResources- 0/0/0",
    "res_extra_click": "X+IFaceResources- X-IFaceResources- 0/0/0",
    "res_wheel": "W--- 0/0/0",
    "main_left_to_res": "L+cc L-cclick- 0/0/0",
    "drag_to_res": "R+cc R-c- 0/27/0",
    "drag_click_res": "R+cc L+cc L-c- R-c- 0/27/0",
    "drag_cycle_to_res": "R+cc L+cc L-c- R-IFaceResources- L+cc L-c- 2/0/0",
    "frame_right_click": "R+IFaceMiniMap- R-IFaceMiniMap- 0/0/0",
    "frame_right_to_main": "R+IFaceMiniMap- R-c- 0/0/0",
    "frame_right_left_main": "R+IFaceMiniMap- L+IFaceMiniMap- L-c- R-c- 0/0/0",
    "frame_left_click": "L+IFaceMiniMap- L-IFaceMiniMap- 0/0/0",
    "frame_left_to_main": "L+IFaceMiniMap- L-c- 0/0/0",
    "frame_left_right_main": "L+IFaceMiniMap- R+IFaceMiniMap- R-c- L-IFaceMiniMap- 0/0/0",
    "frame_mid_click": "M+IFaceMiniMap- M-IFaceMiniMap- 0/0/0",
    "frame_mid_left_main": "M+IFaceMiniMap- L+IFaceMiniMap- L-c- M-IFaceMiniMap- 0/0/0",
    "frame_extra_click": "X+IFaceMiniMap- X-IFaceMiniMap- 0/0/0",
    "frame_wheel": "W--- 0/0/0",
    "main_left_to_frame": "L+cc L-cclick- 0/0/0",
    "drag_to_frame": "R+cc R-c- 0/27/0",
    "drag_click_frame": "R+cc L+cc L-c- R-c- 0/27/0",
    "drag_cycle_to_frame": "R+cc L+cc L-c- R-IFaceMiniMap- L+cc L-c- 2/0/0",
    "chat_main": "N-- R+ChatBox- R-ChatBox- L+ChatBox- L-ChatBox- W--- 0/0/0",
    "chat_map": "N-- L+ChatBox- L-ChatBox- R+ChatBox- R-ChatBox- W--- 0/0/0",
    "chat_panel": "N-- L+ChatBox- L-ChatBox- R+ChatBox- R-ChatBox- 0/0/0",
    "chat_mid": "N-- M+ChatBox- M-ChatBox- X+ChatBox- X-ChatBox- 0/0/0",
    "chat_under_drag": "R+cc N-- R-ChatBox- L+cc L-c- R+cc R-c- 0/27/0",
    "chat_under_left": "L+cc N-- L-ChatBox- L+cc L-cclick- 0/0/0",
    "chat_under_left_moved": "L+cc N-- L-ChatBox- L+cc 1/0/0 s0,0",
    "chat_under_map_left": "L+mcamm N-- L-ChatBox- Hm- 0/0/1",
    "map_left_wheel": "L+mcamm W--m W+-m 0/0/1",
    "drag_cycle_map_left": "R+cc L+cc L-c- L+mcamm L-m- R-c- 0/27/0",
    "btn_click": "L+IFaceButtonIFaceButton L-IFaceButtonpress- 0/0/0",
    "btn_to_main": "L+IFaceButtonIFaceButton m-IFaceButton L-IFaceButton- 0/0/0",
    "btn_to_main_no_move": "L+IFaceButtonIFaceButton L-IFaceButton- 0/0/0",
    "btn_to_panel": "L+IFaceButtonIFaceButton m-IFaceButton L-IFaceButton- 0/0/0",
    "btn_leave_return": "L+IFaceButtonIFaceButton m-IFaceButton m-IFaceButton L-IFaceButtonpress- 0/0/0",
    "btn_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "btn_right_to_main": "R+IFaceButtonIFaceButton m-IFaceButton R-IFaceButton- 0/0/0",
    "btn_left_right_main": "L+IFaceButtonIFaceButton R+IFaceButtonIFaceButton R-IFaceButton- L-IFaceButton- 0/0/0",
    "btn_mid_click": "M+IFaceButton- M-IFaceButton- 0/0/0",
    "btn_extra_click": "X+IFaceButton- X-IFaceButton- 0/0/0",
    "btn_wheel": "W--- 0/0/0",
    "btn_chat": "L+IFaceButtonIFaceButton N-- L-ChatBox- L+cc L-cclick- 0/0/0",
    "panel_left_to_btn": "L+IFaceOptions- L-IFaceButton- 0/0/0",
    "main_left_to_btn": "L+cc L-cclick- 0/0/0",
    "drag_to_btn": "R+cc R-c- 0/27/0",
    "drag_click_btn": "R+cc L+cc L-c- R-c- 0/27/0",
    "greyed_click": "L+IFaceButton- L-IFaceButton- 0/0/0",
    "greyed_right_click": "R+IFaceButton- R-IFaceButton- 0/0/0",
    "greyed_to_main": "L+IFaceButton- L-c- 0/0/0",
    "greyed_right_to_main": "R+IFaceButton- R-c- 0/0/0",
    "greyed_left_right_main": "L+IFaceButton- R+cc R-c- L-IFaceButton- 0/27/0",
    "help_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_help": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "menu_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_menu": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "display_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_display": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "minilib_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_minilib": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "strip_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_strip": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "mapbtn_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_mapbtn": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    "object_right_click": "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    "drag_cycle_to_object": "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
}
ENTRY = {"L+": ON_L_DOWN, "L-": ON_L_UP, "R+": ON_R_DOWN, "R-": ON_R_UP, "~": ON_MOVE,
         "M+": ON_M_DOWN, "M-": ON_M_UP, "X+": ON_X_DOWN, "X-": ON_X_UP,
         "m": ON_MOVE}
KEYPAD = (0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
          0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69)
# What `d3dgl.dll`'s window procedure makes of a key before `OnKey` (`0x10012750`, run by item 5525): a
# `V` event is a key at the message, so the console is handed the folded one.
FOLD = {0x60 + d: 0x30 + d for d in range(10)} | {0x6E: 0xBE}
DRAG = (("R+", MAIN), ("D", MAIN2))
FOLLOW = (("L+", MAP), ("R+", MAIN), ("R-", MAIN), ("L-", MAIN))
# The minimap's window is (326, 910) to (643, 1069) on this packet, the
# bounding box of its quad; a corner of it off the quad, and its parent's frame.
CORNER, FRAME = (330, 914), (318, 886)
# Item 5494's chains (`docs/CLIENT_INPUT.md` §115), beside the ten: `M` the
# middle button, `X` the first extra one, `W+`/`W-` one step of the wheel
# away from the person or toward them, `V<vk>` a key down, `G` the game
# decided (`semaphore[0] |= 0x40`, `Game::check_victory`'s store), `O` the
# diplomacy screen opened and `C` closed (`IFaceDiploBase::update_visibility`).
MORE = (
    ("mid_map_left_main", 1, (("M+", MAP), ("L+", MAIN), ("L-", MAIN), ("M-", MAP))),
    ("mid_main_left_map", 1, (("M+", MAIN), ("L+", MAP), ("L-", MAP), ("M-", MAIN))),
    ("mid_map_right_main", 1, (("M+", MAP), ("R+", MAIN), ("R-", MAIN), ("M-", MAP))),
    ("mid_main_release_map", 1, (("M+", MAIN), ("M-", MAP))),
    ("mid_main", 1, (("M+", MAIN), ("M-", MAIN))),
    ("mid_map", 1, (("M+", MAP), ("M-", MAP))),
    # The ratified row's own counterexample, and the one whose right press
    # lost both captures to a left release first.
    ("right_held_mid_map_left_main", 1, DRAG + (("M+", MAP), ("L+", MAIN), ("L-", MAIN), ("M-", MAP),
                                               ("R-", MAIN3))),
    ("right_freed_mid_map_left_main", 1, DRAG + (("L+", MAIN2), ("L-", MAIN2), ("M+", MAP), ("L+", MAIN),
                                                ("L-", MAIN), ("M-", MAP), ("R-", MAIN3))),
    ("right_freed_mid_main_left_map", 1, DRAG + (("L+", MAIN2), ("L-", MAIN2), ("M+", MAIN), ("L+", MAP),
                                                ("L-", MAP), ("M-", MAIN), ("R-", MAIN3))),
    ("map_left_mid_click", 1, (("L+", MAP), ("M+", MAP), ("M-", MAP), ("L-", MAIN))),
    ("map_left_mid_click_map", 1, (("L+", MAP), ("M+", MAP), ("M-", MAP), ("L-", MAP))),
    ("main_left_mid_map", 1, (("L+", MAIN), ("M+", MAP), ("M-", MAP), ("L-", MAIN))),
    ("extra_map_left_main", 1, (("X+", MAP), ("L+", MAIN), ("L-", MAIN), ("X-", MAP))),
    ("extra_main_left_map", 1, (("X+", MAIN), ("L+", MAP), ("L-", MAP), ("X-", MAIN))),
    ("extra_main_release_map", 1, (("X+", MAIN), ("X-", MAP))),
    ("map_left_extra", 1, (("L+", MAP), ("X+", MAP), ("X-", MAP), ("L-", MAIN))),
    ("decided_cycle", 1, (("G", MAIN),) + DRAG + (("L+", MAIN2), ("L-", MAIN2), ("R-", MAIN3))),
    ("decided_drag", 1, (("G", MAIN),) + DRAG + (("R-", MAIN3),)),
    ("decided_still", 1, (("G", MAIN), ("R+", MAIN), ("R-", MAIN))),
    ("decided_under_drag", 1, DRAG + (("G", MAIN2), ("L+", MAIN2), ("L-", MAIN2), ("R-", MAIN3))),
    ("decided_map_right", 1, (("G", MAIN), ("R+", MAP), ("R-", MAP))),
    ("map_right", 1, (("R+", MAP), ("R-", MAP))),
    ("decided_left", 1, (("G", MAIN), ("L+", MAIN), ("L-", MAIN))),
    ("decided_map_left", 1, (("G", MAIN), ("L+", MAP), ("L-", MAP))),
    ("diplo_right", 1, (("O", MAIN), ("R+", MAIN), ("R-", MAIN))),
    ("diplo_left", 1, (("O", MAIN), ("L+", MAIN), ("L-", MAIN))),
    ("diplo_mid", 1, (("O", MAIN), ("M+", MAIN), ("M-", MAIN))),
    ("diplo_extra", 1, (("O", MAIN), ("X+", MAIN), ("X-", MAIN))),
    ("diplo_map_left", 1, (("O", MAIN), ("L+", MAP), ("L-", MAP))),
    ("diplo_map_right", 1, (("O", MAIN), ("R+", MAP), ("R-", MAP))),
    ("diplo_wheel", 1, (("O", MAIN), ("W+", MAIN), ("W-", MAIN))),
    ("diplo_under_drag", 1, DRAG + (("O", MAIN2), ("R-", MAIN))),
    ("diplo_under_drag_then_click", 1, DRAG + (("O", MAIN2), ("R-", MAIN), ("C", MAIN), ("L+", MAIN),
                                              ("L-", MAIN), ("R+", MAIN), ("R-", MAIN))),
    ("diplo_under_left", 1, (("L+", MAIN), ("O", MAIN), ("L-", MAIN), ("C", MAIN), ("L+", MAIN), ("L-", MAIN))),
    ("diplo_under_map_left", 1, (("L+", MAP), ("O", MAP), ("L-", MAP))),
    # The follow after chain 10's release: the hit test a move runs, over
    # the main view, the minimap's own frame, its quad, and the corner of
    # its window's rect off the quad.
    ("follow_main", 1, FOLLOW + (("H", MAIN),)),
    ("follow_frame", 1, FOLLOW + (("H", FRAME),)),
    ("follow_map", 1, FOLLOW + (("H", MAP),)),
    ("follow_corner", 1, FOLLOW + (("H", CORNER),)),
    ("follow_main_click", 1, FOLLOW + (("L+", MAIN), ("L-", MAIN), ("R+", MAIN), ("R-", MAIN))),
    ("follow_map_release", 1, FOLLOW + (("L+", MAIN), ("L-", MAP))),
    ("follow_diplo", 1, FOLLOW + (("O", MAIN), ("H", CORNER), ("L+", MAP), ("L-", MAP))),
    ("mid_wheel", 1, (("M+", MAIN), ("W-", MAIN), ("M-", MAIN))),
    ("wheel", 1, (("W+", MAIN), ("W-", MAIN))),
    ("wheel_drag", 1, DRAG + (("W-", MAIN2), ("W-", MAIN2), ("W+", MAIN2), ("R-", MAIN3))),
    ("wheel_drag_top", 1, DRAG + (("W-", MAIN2),) * 12 + (("R-", MAIN3),)),
    ("wheel_drag_foot", 1, DRAG + (("W+", MAIN2),) * 12 + (("R-", MAIN3),)),
    ("wheel_still", 1, (("R+", MAIN), ("W-", MAIN), ("R-", MAIN))),
    ("wheel_still_target", 1, (("K", MAIN), ("R+", MAIN), ("W-", MAIN), ("R-", MAIN))),
    ("wheel_empty", 0, DRAG + (("W-", MAIN2), ("R-", MAIN3))),
    ("wheel_left", 1, (("L+", MAIN), ("W-", MAIN), ("L-", MAIN))),
    ("wheel_both", 1, (("K", MAIN), ("R+", MAIN), ("L+", MAIN), ("W-", MAIN), ("R-", MAIN))),
    ("wheel_drag_over_map", 1, DRAG + (("W-", MAP), ("R-", MAIN3))),
    ("wheel_over_map", 1, (("W-", MAP),)),
    ("wheel_decided", 1, DRAG + (("G", MAIN2), ("W-", MAIN2), ("R-", MAIN3))),
) + tuple((f"key_{k:02x}", 1, DRAG + ((f"V{k:02x}", MAIN2), ("R-", MAIN3))) for k in KEYPAD)
# A pixel of each window over the main view, off its buttons (`--scan`).
PANELS = (("sel", (840, 1000)), ("gar", (1240, 1000)), ("opt", (120, 1000)), ("res", (60, 60)),
          ("frame", FRAME))


def panels():
    """Item 5511's chains: each window's own presses, releases and notches,
    a drag that starts or ends on it, and the chat box over all of them."""
    out = []
    for n, at in PANELS:
        out += [
            (f"{n}_right_click", 1, (("R+", at), ("R-", at))),
            (f"{n}_right_to_main", 1, (("R+", at), ("D", MAIN), ("R-", MAIN))),
            (f"{n}_right_left_main", 1, (("R+", at), ("D", MAIN), ("L+", MAIN), ("L-", MAIN), ("R-", MAIN))),
            (f"{n}_left_click", 1, (("L+", at), ("L-", at))),
            (f"{n}_left_to_main", 1, (("L+", at), ("D", MAIN), ("L-", MAIN))),
            (f"{n}_left_right_main", 1, (("L+", at), ("R+", MAIN), ("R-", MAIN), ("L-", at))),
            (f"{n}_mid_click", 1, (("M+", at), ("M-", at))),
            (f"{n}_mid_left_main", 1, (("M+", at), ("L+", MAIN), ("L-", MAIN), ("M-", at))),
            (f"{n}_extra_click", 1, (("X+", at), ("X-", at))),
            (f"{n}_wheel", 1, (("W-", at),)),
            (f"main_left_to_{n}", 1, (("L+", MAIN), ("L-", at))),
            (f"drag_to_{n}", 1, DRAG + (("R-", at),)),
            (f"drag_click_{n}", 1, DRAG + (("L+", at), ("L-", at), ("R-", MAIN3))),
            (f"drag_cycle_to_{n}", 1, DRAG + (("L+", MAIN2), ("L-", MAIN2), ("R-", at), ("L+", MAIN),
                                              ("L-", MAIN))),
        ]
    out += [
        ("chat_main", 1, (("N", MAIN), ("R+", MAIN), ("R-", MAIN), ("L+", MAIN), ("L-", MAIN), ("W-", MAIN))),
        ("chat_map", 1, (("N", MAIN), ("L+", MAP), ("L-", MAP), ("R+", MAP), ("R-", MAP), ("W-", MAP))),
        ("chat_panel", 1, (("N", MAIN), ("L+", PANELS[2][1]), ("L-", PANELS[2][1]), ("R+", PANELS[0][1]),
                           ("R-", PANELS[0][1]))),
        ("chat_mid", 1, (("N", MAIN), ("M+", MAIN), ("M-", MAIN), ("X+", MAIN), ("X-", MAIN))),
        ("chat_under_drag", 1, DRAG + (("N", MAIN2), ("R-", MAIN), ("n", MAIN), ("L+", MAIN), ("L-", MAIN),
                                       ("R+", MAIN), ("R-", MAIN))),
        ("chat_under_left", 1, (("L+", MAIN), ("N", MAIN), ("L-", MAIN), ("n", MAIN), ("L+", MAIN),
                                ("L-", MAIN))),
        # The next press elsewhere: the old press's `select_x` stands.
        ("chat_under_left_moved", 1, (("L+", MAIN), ("N", MAIN), ("L-", MAIN), ("n", MAIN), ("L+", MAIN2),
                                      ("S", MAIN2))),
        ("chat_under_map_left", 1, (("L+", MAP), ("N", MAP), ("L-", MAP), ("n", MAP), ("H", MAP))),
        ("map_left_wheel", 1, (("L+", MAP), ("W-", MAIN), ("W+", MAP))),
        ("drag_cycle_map_left", 1, DRAG + (("L+", MAIN2), ("L-", MAIN2), ("L+", MAP), ("L-", MAP),
                                           ("R-", MAIN3))),
    ]
    return tuple(out)


# Two buttons of the options' grid: its first cell, clear, and its first
# column's last, greyed (`flags & 8`, `Window::is_enabled` 0).
BUTTON, GREYED = (32, 936), (32, 1058)


def buttons():
    """Item 5514's chains: a button of the bar pressed, left, come back to
    and let go, `m` a move run whole (the button's own, under its capture)."""
    b, g, opt = BUTTON, GREYED, PANELS[2][1]
    return (
        ("btn_click", 1, (("L+", b), ("L-", b))),
        ("btn_to_main", 1, (("L+", b), ("m", MAIN), ("L-", MAIN))),
        ("btn_to_main_no_move", 1, (("L+", b), ("L-", MAIN))),
        ("btn_to_panel", 1, (("L+", b), ("m", opt), ("L-", opt))),
        ("btn_leave_return", 1, (("L+", b), ("m", MAIN), ("m", b), ("L-", b))),
        ("btn_right_click", 1, (("R+", b), ("R-", b))),
        ("btn_right_to_main", 1, (("R+", b), ("m", MAIN), ("R-", MAIN))),
        ("btn_left_right_main", 1, (("L+", b), ("R+", MAIN), ("R-", MAIN), ("L-", b))),
        ("btn_mid_click", 1, (("M+", b), ("M-", b))),
        ("btn_extra_click", 1, (("X+", b), ("X-", b))),
        ("btn_wheel", 1, (("W-", b),)),
        ("btn_chat", 1, (("L+", b), ("N", b), ("L-", b), ("n", b), ("L+", MAIN), ("L-", MAIN))),
        ("panel_left_to_btn", 1, (("L+", opt), ("L-", b))),
        ("main_left_to_btn", 1, (("L+", MAIN), ("L-", b))),
        ("drag_to_btn", 1, DRAG + (("R-", b),)),
        ("drag_click_btn", 1, DRAG + (("L+", b), ("L-", b), ("R-", MAIN3))),
        ("greyed_click", 1, (("L+", g), ("L-", g))),
        ("greyed_right_click", 1, (("R+", g), ("R-", g))),
        ("greyed_to_main", 1, (("L+", g), ("L-", MAIN))),
        ("greyed_right_to_main", 1, (("R+", g), ("R-", MAIN))),
        ("greyed_left_right_main", 1, (("L+", g), ("R+", MAIN), ("R-", MAIN), ("L-", g))),
    )


# Item 5538: a pixel of each button §118.2's grid found ours without, but
# the queue column's; `strip` is the resources strip's first of three.
LAID = (("help", (1883, 12)), ("menu", (1905, 12)), ("display", (1910, 960)), ("minilib", (960, 30)),
        ("strip", (8, 50)), ("mapbtn", (350, 1045)), ("object", (718, 955)))


def laid():
    """Item 5538's chains: a right click on each, and the cycling right drag
    let go there."""
    out = []
    for n, at in LAID:
        out += [
            (f"{n}_right_click", 1, (("R+", at), ("R-", at))),
            (f"drag_cycle_to_{n}", 1, DRAG + (("L+", MAIN2), ("L-", MAIN2), ("R-", at), ("L+", MAIN),
                                              ("L-", MAIN))),
        ]
    return tuple(out)


WHEEL_STEP = 1  # a notch: `mouse_wheel_sensitivity` is 1 on the packet
MAP_DRAGGING, MAP_MOVING_CAM = 0x1324, 0x1320
RETURNED = "returned"
CURSOR = 0xE8A760 + 0x18  # `?cursors@@3VCursors@@A` `+0x18`
PREFS = 0xECD030 + 0x34  # `?player_profile@@3UPlayerProfile@@A` `+0x34`


FORM, FORM_MOD, SELECT_X, DRAG_X = 0x2E0, 0x2E4, 0x328, 0x308
SEMAPHORE = 0x820  # `Game::semaphore`, the byte `can_activate` tests (708366)
# The press's ground point under a drag, poked at `D` (the press's own ray
# is answered, not run), and the profile's option the width comes from.
ANCHOR = (12000, 12000)


def key(rig, vk):
    """A key down as `OnKey@00549450` hands it on, no modifier held."""
    w = rig.m.call(GET_KEY_WINDOW, (), max_insns=100_000)
    if w == 0:
        return "-"
    return f"{rig.code(w)}={rig.m.call(ON_KEY, (vk, 1), ecx=w, max_insns=20_000_000)}"


def chain(rig, s, member, counted, events, more=False):
    from panels import GROUP_SIZE
    rig.reset()
    who = s.who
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
    game, held = rig.u32(0xC061EC), False
    if more:
        rig.w32(MAP_VIRTUAL_KEY, rig.vk_stub)
        rig.w32(GLOBALS["modal"], 0)
        rig.w32(MODAL_COUNT, 0)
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
            if more:
                rig.w32(rig.console + DRAG_X, ANCHOR[0])
                rig.w32(rig.console + DRAG_X + 4, ANCHOR[1])
            continue
        if ev == "S":
            continue
        if ev == "n":
            rig.w32(GLOBALS["modal"], 0)
            rig.w32(MODAL_COUNT, 0)
            continue
        if ev == "G":
            rig.w32(game + SEMAPHORE, rig.u32(game + SEMAPHORE) | 0x40)
            continue
        os.environ["STEP4_KEYS"] = "04" if held else ""
        held = ev == "M+" or held and ev != "M-"
        entry, this = ENTRY.get(ev), 0
        if ev in "OC":
            entry, this = DIPLO_UPDATE, rig.find_diplo(s.snap)
            rig.w32(this + DIPLO_OPEN, int(ev == "O"))
        elif ev == "N":
            entry, this = SET_MODAL, CHAT_BOX
            rig.w32(this + 8, rig.u32(this + 8) | 1)
        elif ev[0] == "W":
            entry = ON_WHEEL
        if ev in "OC":
            args = ()
        elif ev == "N":
            args = (2,) + (0,) * 11
        elif ev[0] == "W":
            args = (WHEEL_STEP if ev == "W+" else -WHEEL_STEP, x, y)
        elif ev[0] == "X":
            args = (1, x, y)  # the first extra button, `map_click(1 + 3)`
        else:
            args = (x, y) if ev in ("L-", "R-", "M-", "~", "m") else (0, x, y)
        try:
            if ev == "H":
                rig.received.append(rig.hit(x, y))
            elif ev[0] == "V":
                vk = int(ev[1:], 16)
                rig.calls.append(key(rig, FOLD.get(vk, vk)))
            else:
                rig.m.call(entry, args, ecx=this, max_insns=20_000_000)
            stop = RETURNED
        except RuntimeError as e:
            stop = f"fault: {e}"
        if rig.unstubbed:
            stop = f"import not stubbed: {rig.unstubbed}"
            rig.unstubbed.clear()
        size = struct.unpack("<h", bytes(rig.uc.mem_read(s.package + 0x10, 2)))[0]
        rows.append((ev, (x, y), "".join(rig.code(w) for w in rig.received) + "".join(rig.calls) or "-",
                     rig.code(rig.u32(GLOBALS["mouse_capture"])), rig.code(rig.u32(GLOBALS["internal_capture"])),
                     rig.u32(rig.console + DRAGGING), rig.u32(rig.worldmap + MAP_DRAGGING), size, stop,
                     rig.u32(rig.worldmap + MAP_MOVING_CAM),
                     tuple(rig.i32(rig.console + a) for a in (FORM, FORM_MOD, DRAG_X, DRAG_X + 4,
                                                              SELECT_X, SELECT_X + 4))))
        if stop != RETURNED:
            break
    return rows


def at_a_pixel(rig, s, member, at, out):
    """`--at X,Y` (item 5555): the right button's chains at one pixel, for a
    window a packet holds and the pinned tables do not, beside the same
    chains at `MAIN3`. Printed, never pinned: the packet is the caller's."""
    bad, lines = 0, []
    cycled = DRAG + (("L+", MAIN2), ("L-", MAIN2))
    for where, p in (("main", MAIN3), ("at", at)):
        for name, events in (("click", (("R+", p), ("R-", p))), ("drag_to", DRAG + (("R-", p),)),
                             ("cycled_drag_to", cycled + (("R-", p),)), ("left_click", (("L+", p), ("L-", p)))):
            rows = chain(rig, s, member, 1, events, True)
            bad += any(q[8] != RETURNED for q in rows)
            for q in rows:
                lines.append("\t".join(map(str, (f"{where}_{name}", q[0], f"{q[1][0]},{q[1][1]}", *q[2:9]))))
    with open(out, "w") as f:
        f.write("chain\tevent\tat\treceiver\tmouse_capture\tinternal_capture\tdragging\tmap_dragging\tsize\tstop\n"
                + "\n".join(lines) + "\n")
    print("\n".join(lines))
    return 1 if bad else 0


def main(argv):
    if len(argv) < 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:4]
    if "--scan" in argv:
        scan(Rig(install, packet))
        return 0
    if "--grid" in argv:
        box = tuple(map(int, argv[argv.index("--box") + 1].split(","))) if "--box" in argv else (0, 0) + SCREEN
        return grid(Rig(install, packet), int(argv[argv.index("--grid") + 1]), out, box)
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
    rig = Rig(install, packet)
    if "--at" in argv:
        return at_a_pixel(rig, s, member, tuple(map(int, argv[argv.index("--at") + 1].split(","))), out)
    for table, more in ((CHAINS, False), (MORE, True), (panels(), True), (buttons(), True), (laid(), True)):
        for name, counted, events in table:
            rows = chain(rig, s, member, counted, events, more)
            trail = []
            for i, (ev, at, recv, cap, internal, dragging, mdrag, size, stop, cam, form) in enumerate(rows):
                lines.append("\t".join(map(str, (name, i, ev, f"{at[0]},{at[1]}", recv, cap, internal, dragging,
                                                  mdrag, size, stop, cam, ",".join(map(str, form))))))
                if stop != RETURNED:
                    print(lines[-1], flush=True)
                if ev != "~":
                    trail.append(f"{ev}{recv}{cap}")
            last = rows[-1]
            # The last word: `dragging`, the package's size, `moving_cam`;
            # beside the ten, the width and where the anchor went.
            got = " ".join(trail) + f" {last[5]}/{last[7]}/{last[9]}"
            if more and any(e[0] == "D" for e in events) and any(e[0][0] in "WV" for e in events):
                w = [q for q in rows if q[0][0] in "WV"][-1][10]
                got += f" w{w[1]} {w[2] - ANCHOR[0]},{w[3] - ANCHOR[1]}"
            if events[-1][0] == "S":
                got += f" s{last[10][4] - MAIN[0]},{last[10][5] - MAIN[1]}"
            # A chain is an answer only when every run in it returned.
            if any(q[8] != RETURNED for q in rows) or PINNED.get(name) != got:
                bad += 1
                print(f"{name}: parts from its pin: {got!r} against {PINNED.get(name)!r}", flush=True)
            pin.append(f"{name}={got}")
    with open(out, "w") as f:
        f.write("chain\tstep\tevent\tat\treceiver\tmouse_capture\tinternal_capture\tdragging\t"
                "map_dragging\tsize\tstop\tmoving_cam\tform,mod,drag_x,drag_y,select_x,select_y\n" + "\n".join(lines) + "\n")
    print(f"{len(lines)} rows -> {out}; {bad} bad (a run that did not return, or a chain off its pin)")
    for p in pin:
        print(p)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
