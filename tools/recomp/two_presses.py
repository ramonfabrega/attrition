#!/usr/bin/env python3
"""The overview's status button and the minimap under an armed ping, on a packet.

    uv run --locked --project tools/emu python tools/recomp/two_presses.py <install> <frame-snapshot.bin> 

Item 5592's oracle (`docs/CLIENT_INPUT.md` §138), slot 1 seated. Three tables:

- `key`: Insert through the original's key handler (`window_keys.py`'s rig),
  then `selecting_spot`, the mode and `opt.option`.
- `status`: `IFaceDiplo::on_button_clicked@00800160` on a button of our own
  whose id is `whom`; `String::operator==` answers the fourth comparison
  alone, the status button's caption. By the word `chat_status[whom]`.
- `map`: `WorldMap::on_left_down`, `on_mouse_move` and `on_left_up` with
  `OPTION_PING` armed. `get_mouse_loc` answers the chosen point; `add_event`
  is a stub, and the sounds are the rig's.

Each row ends with the package's bytes. Keep the output out of git.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for d in ("../emu", "../render", "."):
    sys.path.insert(0, os.path.join(HERE, d))

import mouse_capture as mc  # noqa: E402
from callfn import STACK_BASE  # noqa: E402
from right_drag import Seat  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP  # noqa: E402

CLICKED, EQUALS = 0x800160, 0xA1F140
DOWN, MOVE, UP = 0x8C79B0, 0x8C6F00, 0x8C7B40
OPTIONS, LEADERS = 0xC06204, 0xC061E0
LEADER_SIZE, CHAT_STATUS, OPTION_PING, SEAT = 0x6EEC, 0x54, 0x56, 1


def word(v):
    return struct.pack("<I", v & 0xFFFFFFFF)


class Presses:
    def __init__(self, install, packet):
        self.point, self.asked = (0, 0), 0
        outer = self
        mc.Rig._mouse_loc = lambda _rig, uc, *_a: outer.loc(uc)
        self.seat = Seat(install, packet, SEAT)
        self.r = mc.Rig(install, packet)
        self.options, self.leaders = self.r.u32(OPTIONS), self.r.u32(LEADERS)
        self.hook(0x7E9B70, lambda uc: self.ret(uc, 9))  # MessageWin::add_event
        self.hook(EQUALS, self.equals)

    def hook(self, va, f):
        self.r.uc.hook_add(UC_HOOK_CODE, lambda uc, *_: f(uc), begin=va, end=va)

    def ret(self, uc, n, eax=0):
        esp = uc.reg_read(UC_X86_REG_ESP)
        uc.reg_write(UC_X86_REG_EAX, eax)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * n)
        uc.reg_write(UC_X86_REG_EIP, self.r.u32(esp))

    def loc(self, uc):
        _, a, b = struct.unpack("<3I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP), 12))
        self.r.write(a, struct.pack("<i", self.point[0]))
        self.r.write(b, struct.pack("<i", self.point[1]))
        self.ret(uc, 2, 1)

    def equals(self, uc):
        self.asked += 1
        self.ret(uc, 1, int(self.asked == 4))

    def run(self, pokes, calls):
        """`calls` as `(function, this, arguments, the map's point)`."""
        r, s = self.r, self.seat
        r.reset()
        self.asked = 0
        empty = [(s.package + 0x10, bytes(2))]
        for a, v in s.seat(SEAT) + empty + pokes:
            r.page_in(a, len(v))
            r.uc.mem_write(a, v)
        stop = "returned"
        try:
            for va, this, args, point in calls:
                self.point = point or self.point
                r.m.call(va, args, ecx=this, max_insns=20_000_000)
        except RuntimeError as e:
            stop = str(e)[:90]
        n = struct.unpack("<h", r.uc.mem_read(s.package + 0x10, 2))[0]
        spot, option = r.i32(self.options + 0x24), r.i32(self.options + 0x7C)
        return bytes(r.uc.mem_read(s.package + 0x12, max(0, min(n, 80)))).hex() or "-", spot, option, stop

    def status(self):
        button = STACK_BASE + 0x100
        for whom in (0, 2):
            for w in (-1, 0, 1, 2, 3, 5, 254, 255):
                words = [0, 1, 2, 3, 4, 5, 6, 7]
                words[whom] = w
                at = self.leaders + SEAT * LEADER_SIZE + CHAT_STATUS
                pokes = [(at, b"".join(map(word, words))), (button + 0xC, word(whom))]
                print("status", whom, w, *self.run(pokes, [(CLICKED, button, (button,), None)]), sep="\t")

    def map(self):
        (x, y), this = (12000, 12000), self.r.worldmap
        rows = (
            ("click", [(x, y)], (x, y)), ("let go elsewhere, no move", [(x, y)], (15000, 9000)),
            ("one move", [(x, y), (12400, 12000)], (12400, 12000)),
            ("one move, back", [(x, y), (15000, 12000)], (x, y)),
            ("moves of 143", [(x + 143 * (i % 2), y) for i in range(6)], (x + 143, y)),
            ("a move of 144 and one of 143", [(x, y), (x + 144, y), (x + 287, y)], (x + 287, y)),
            ("two moves of 144", [(x, y), (x + 144, y), (x + 288, y)], (x + 288, y)),
            ("two moves of 102 by 102", [(x, y), (x + 102, y + 102), (x + 204, y + 204)], (x + 204, y + 204)),
            ("five moves", [(x + 500 * i, y) for i in range(6)], (x + 2500, y)),
            ("out and back over the same point", [(x, y), (x + 500, y), (x, y)], (x, y)),
            ("pressed off the map", [(-500, y)], (x, y)), ("let go off the map", [(x, y)], (-1, y)),
            ("two moves off the map, clamped to one point", [(x, y), (-500, y), (-900, y)], (x, y)),
            ("the corners", [(0, 0)], (0, 0)),
        )
        for state in ("live", "decided"):
            for name, points, last in rows:
                flags = self.seat.held_semaphore & ~0x56 | (0x40 if state == "decided" else 0)
                pokes = [(self.options + 0x24, word(1)), (self.options + 0x7C, word(OPTION_PING)),
                         (self.r.worldmap + mc.MAP_DRAGGING, bytes(4)), (self.seat.semaphore, bytes([flags]))]
                calls = [(DOWN, this, (0, 0), points[0])]
                calls += [(MOVE, this, (0, 0), p) for p in points[1:]]
                calls += [(UP, this, (0, 0), last)]
                print("map", state, name, *self.run(pokes, calls), sep="\t")


def key(install, packet):
    from window_keys import Original

    r = Original(install, packet)
    for vk in (0x2D, 0x7E):
        for held in ((), (1,), (2000,)):
            for state in ("live", "decided"):
                a = r.press(vk, state, held, 0, [])
                print("key", f"{vk:#x}", len(held), state, a[1].get("entry", (-2,))[0], a[7] or "-", *a[8], a[-1], sep="\t")


def main(install, packet, only=""):
    if only in ("", "key"):
        key(install, packet)
    if only != "key":
        p = Presses(install, packet)
        p.status()
        p.map()


if __name__ == "__main__":
    main(*sys.argv[1:])
