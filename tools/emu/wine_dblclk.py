#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""wine_dblclk.py — the oracle host's double-click decision, run (item 5356).

    uv run --locked --project tools/emu python tools/emu/wine_dblclk.py \
        <wine>/lib/wine/x86_64-unix/win32u.so [<prefix>/user.reg]

The original recognises no double click itself: `d3dgl.dll` registers its
window class with style 0x2b (`CS_DBLCLKS`) and its `window_proc` forwards
`WM_LBUTTONDBLCLK` as `OnLButtonDown(double = 1)` (`docs/CLIENT_INPUT.md`
§66.1). The decision is the host's. On the oracle that is Wine 11.0's
`win32u.so`, where it sits inline in `NtUserPeekMessage` (the mouse-message
path, listing `a716e`–`a7219`, x86_64 Mach-O). This script maps the dylib's
segments under unicorn, lays a candidate press and the stored one out where
the block reads them, and runs the block from `a716e` to the first of its
exits:

- `a7219` — the message becomes its double (`+2`): **1**;
- `a7238`, `a7524`, `a75fa` — it stays a plain press: **0**.

The block's two calls are answered from the prefix's own registry
(`DoubleClickSpeed`, `DoubleClickWidth`, `DoubleClickHeight` in
`user.reg`, default `~/wine-ron/user.reg`): `NtUserGetDoubleClickTime`
(`10b6f0`) and the system-metrics reader (`10a870`, asked 0x24 and 0x25).
The class-style test before `a716e` is passed, as the game's class has the
bit.

One row per case, `<dt> <dx> <dy> <same message> <same wparam> <same hwnd>
-> <double>`: every `dt` in 0..=1000 at no drift, every drift in -6..=6 on
both axes at `dt` 0, and the three identities each broken alone.
"""
import os
import re
import struct
import sys

from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_MODE_64, Uc
from unicorn.x86_const import UC_X86_REG_RAX, UC_X86_REG_RBP, UC_X86_REG_RIP, UC_X86_REG_RSP

START = 0xA716E
DOUBLE = 0xA7219
PLAIN = (0xA7238, 0xA7524, 0xA75FA)
GET_DOUBLE_CLICK_TIME = 0x10B6F0
GET_SYSTEM_METRICS = 0x10A870
# The stored press (`clk_msg`), read by the block.
CLK_HWND, CLK_MESSAGE, CLK_WPARAM, CLK_TIME, CLK_X, CLK_Y = (
    0x1B9D90, 0x1B9D98, 0x1B9DA0, 0x1B9DB0, 0x1B9DB4, 0x1B9DB8)
STACK = 0x7000_0000
RBP = STACK + 0x8000
# The candidate's frame slots, as the block reads them off `rbp`.
HWND, MESSAGE, WPARAM, TIME, X, Y = -0x88, -0x80, -0x78, -0x68, -0x64, -0x60

WM_LBUTTONDOWN, WM_RBUTTONDOWN = 0x201, 0x204
MK_LBUTTON, MK_SHIFT = 0x1, 0x4


def registry(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    def get(k):
        m = re.findall(r'"%s"="(\d+)"' % k, text)
        if not m:
            raise SystemExit(f"{path}: no {k}")
        return int(m[-1])
    return get("DoubleClickSpeed"), get("DoubleClickWidth"), get("DoubleClickHeight")


def segments(blob):
    magic, _, _, _, ncmds, _, _, _ = struct.unpack_from("<IiiIIIII", blob, 0)
    if magic != 0xFEEDFACF:
        raise SystemExit("not a thin x86_64 Mach-O")
    off = 32
    for _ in range(ncmds):
        cmd, size = struct.unpack_from("<II", blob, off)
        if cmd == 0x19:  # LC_SEGMENT_64
            name = blob[off + 8:off + 24].rstrip(b"\0").decode()
            vmaddr, vmsize, fileoff, filesize = struct.unpack_from("<QQQQ", blob, off + 24)
            yield name, vmaddr, vmsize, fileoff, filesize
        off += size


class Block:
    def __init__(self, dylib, speed, width, height):
        blob = open(dylib, "rb").read()
        self.uc = uc = Uc(UC_ARCH_X86, UC_MODE_64)
        for name, va, vs, fo, fs in segments(blob):
            if name == "__PAGEZERO" or vs == 0:
                continue
            uc.mem_map(va, (vs + 0xFFF) & ~0xFFF)
            uc.mem_write(va, blob[fo:fo + fs])
        uc.mem_map(STACK, 0x10000)
        self.speed, self.width, self.height = speed, width, height
        self.exit = None
        uc.hook_add(UC_HOOK_CODE, self.step)

    def step(self, uc, addr, _size, _data):
        if addr == DOUBLE or addr in PLAIN:
            self.exit = addr
            uc.emu_stop()
        elif addr in (GET_DOUBLE_CLICK_TIME, GET_SYSTEM_METRICS):
            if addr == GET_DOUBLE_CLICK_TIME:
                value = self.speed
            else:
                from unicorn.x86_const import UC_X86_REG_RDI
                which = uc.reg_read(UC_X86_REG_RDI) & 0xFFFFFFFF
                value = {0x24: self.width, 0x25: self.height}[which]
            uc.reg_write(UC_X86_REG_RAX, value)
            rsp = uc.reg_read(UC_X86_REG_RSP)
            ret = struct.unpack("<Q", bytes(uc.mem_read(rsp, 8)))[0]
            uc.reg_write(UC_X86_REG_RSP, rsp + 8)
            uc.reg_write(UC_X86_REG_RIP, ret)

    def run(self, stored, press):
        """`stored`, `press`: (hwnd, message, wparam, time, x, y). 1 if double."""
        uc = self.uc
        h, m, w, t, x, y = stored
        uc.mem_write(CLK_HWND, struct.pack("<Q", h))
        uc.mem_write(CLK_MESSAGE, struct.pack("<I", m))
        uc.mem_write(CLK_WPARAM, struct.pack("<Q", w))
        uc.mem_write(CLK_TIME, struct.pack("<I", t & 0xFFFFFFFF))
        uc.mem_write(CLK_X, struct.pack("<i", x))
        uc.mem_write(CLK_Y, struct.pack("<i", y))
        h, m, w, t, x, y = press
        uc.mem_write(RBP + HWND, struct.pack("<Q", h))
        uc.mem_write(RBP + MESSAGE, struct.pack("<I", m))
        uc.mem_write(RBP + WPARAM, struct.pack("<Q", w))
        uc.mem_write(RBP + TIME, struct.pack("<I", t & 0xFFFFFFFF))
        uc.mem_write(RBP + X, struct.pack("<i", x))
        uc.mem_write(RBP + Y, struct.pack("<i", y))
        # `-0x2c(%rbp)`: the caller's `remove` flag, which only decides
        # whether the stored press is cleared afterwards.
        uc.mem_write(RBP - 0x2C, struct.pack("<I", 1))
        uc.reg_write(UC_X86_REG_RBP, RBP)
        uc.reg_write(UC_X86_REG_RSP, RBP - 0x200)
        self.exit = None
        uc.emu_start(START, 0x17C000, count=400)
        if self.exit is None:
            raise SystemExit(f"no exit reached for {stored} {press}")
        return 1 if self.exit == DOUBLE else 0


def rows(block):
    hwnd, x0, y0, t0 = 0x10052, 400, 300, 1_000_000
    first = (hwnd, WM_LBUTTONDOWN, MK_LBUTTON, t0, x0, y0)
    out = []
    def case(dt, dx, dy, same_msg=1, same_wparam=1, same_hwnd=1):
        press = (hwnd if same_hwnd else hwnd + 2,
                 WM_LBUTTONDOWN if same_msg else WM_RBUTTONDOWN,
                 MK_LBUTTON if same_wparam else MK_LBUTTON | MK_SHIFT,
                 t0 + dt, x0 + dx, y0 + dy)
        r = block.run(first, press)
        out.append(f"{dt} {dx} {dy} {same_msg} {same_wparam} {same_hwnd} -> {r}")
    for dt in range(0, 1001):
        case(dt, 0, 0)
    for dx in range(-6, 7):
        for dy in range(-6, 7):
            case(0, dx, dy)
    case(0, 0, 0, same_msg=0)
    case(0, 0, 0, same_wparam=0)
    case(0, 0, 0, same_hwnd=0)
    return out


def main(argv):
    if len(argv) < 2:
        raise SystemExit(__doc__)
    reg = argv[2] if len(argv) > 2 else os.path.expanduser("~/wine-ron/user.reg")
    speed, width, height = registry(reg)
    print(f"# registry {speed} ms, {width} x {height} px")
    for r in rows(Block(argv[1], speed, width, height)):
        print(r)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
