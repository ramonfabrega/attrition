"""Compare client gestures with two bounded input decisions in the owned EE image.

uv run --locked --project tools/emu python tools/recomp/client_controls.py <exe> [packets...]
See docs/CLIENT_FIDELITY.md for scope. No live process and no writes to the install.
"""
import hashlib
from itertools import product
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'emu'))
from callfn import Image, Machine, STACK_BASE
from unicorn.x86_const import (UC_X86_REG_EBP, UC_X86_REG_EBX, UC_X86_REG_ECX,
                               UC_X86_REG_EDI, UC_X86_REG_EIP, UC_X86_REG_ESP,
                               UC_X86_REG_XMM2)

BUILD = '30478a44b577cb11ebcbbbf53d3e93ba02fd2aacf3bdefa6552c9b6449625079'
CONSOLE, GAME, CAMERA, WORLD, IFACE = [STACK_BASE + i * 0x4000 for i in range(5)]
SP = STACK_BASE + 0x80000
THRESHOLDS = (5, 20, 64, 6)
EDGE = 2


def check_settings(packet):
    from panels import Mem, Snapshot
    with Snapshot(packet) as s:
        mem = Mem(s)
        con, cam = mem.u32(0xc06210), mem.u32(0xc06200)
        drag = tuple(mem.u32(con + off) for off in range(0x1cf4, 0x1d04, 4))
        edge = mem.u32(cam + 0x2e4)
        print(packet, s.frame, drag, edge, file=sys.stderr)
        if (drag, edge) != (THRESHOLDS, EDGE):
            raise ValueError('packet settings differ from the test profile')


def run(uc, start, end):
    uc.reg_write(UC_X86_REG_ESP, SP)
    uc.emu_start(start, end, count=2000)
    if uc.reg_read(UC_X86_REG_EIP) != end:
        raise RuntimeError(f'input slice {start:x} did not finish')


def word(uc, addr, value):
    uc.mem_write(addr, struct.pack('<I', value))


def drags(uc):
    # Console::on_mouse_move after GetKeyState, stopping before cursor selection.
    word(uc, SP + 0x100 - 0x14, CONSOLE)
    uc.reg_write(UC_X86_REG_EBP, SP + 0x100)
    uc.mem_write(CONSOLE + 0x1cf4, struct.pack('<4i', *THRESHOLDS))
    uc.mem_write(CONSOLE + 0x328, struct.pack('<2i', 500, 500))
    for button, tick, delta in product((1, 2), (0, 5, 6), (6, 7, 20, 21, 64, 65)):
        for dx, dy in ((delta, 0), (0, -delta), (-delta, delta)):
            word(uc, CONSOLE + 0x2dc, button)
            word(uc, CONSOLE + 0x2f0, 1)
            word(uc, GAME + 0x844, tick)
            flags = []
            for x, y in ((500 + dx, 500 + dy), (500, 500)):
                uc.mem_write(CONSOLE + 0x330, struct.pack('<2i', x, y))
                uc.reg_write(UC_X86_REG_EBX, CONSOLE)
                run(uc, 0x7cf111, 0x7cf1a1)
                flags.append(int.from_bytes(uc.mem_read(CONSOLE + 0x2f0, 4), 'little'))
            print('drag', button, tick, dx, dy, *flags)


def pans(uc):
    # Camera::check_scroll at the keyboard checks through the last edge check.
    # Actual scroll_dir and loc_bounds. Fix the incoming scalar and zoom speed
    # to give a 100-unit step, so only composition and dispatch are tested.
    word(uc, 0xc061d0, WORLD)
    word(uc, 0xe39964, IFACE)
    word(uc, IFACE + 0x12a, 900)
    word(uc, WORLD, 32)
    word(uc, WORLD + 4, 32)
    word(uc, CAMERA + 0x2e4, EDGE)
    # Already scrolling. Starting from rest over the bottom HUD has its
    # own frame delay (see the ledger). Do not infer that from this sweep.
    word(uc, CAMERA + 0x2e8, 1)
    uc.mem_write(CAMERA + 0x2c4, struct.pack('<f', 100))
    uc.mem_write(CAMERA + 0x2fc, struct.pack('<ff', 2**-0.5, 2**-0.5))
    word(uc, CONSOLE + 0x2dc, 0)
    word(uc, SP + 0x20, 1920)
    word(uc, SP + 0x18, 1080)
    for mask, x, y in product(range(16), (0, 2, 3, 960, 1917, 1918), (2, 3, 540, 1077, 1078)):
        for bit, key in enumerate((0x25, 0x27, 0x26, 0x28)):
            uc.mem_write(GAME + 0xaf0 + key, bytes([128 if mask & (1 << bit) else 0]))
        word(uc, SP + 0x24, x)
        word(uc, SP + 0x14, y)
        uc.mem_write(CAMERA + 0x304, struct.pack('<ff', 10000, 10000))
        uc.reg_write(UC_X86_REG_EBX, 0)
        uc.reg_write(UC_X86_REG_ECX, CONSOLE)
        uc.reg_write(UC_X86_REG_EDI, CAMERA)
        uc.reg_write(UC_X86_REG_XMM2, 0x3f800000)
        run(uc, 0x8442e5, 0x8444dc)
        print('pan', mask, x, y, *struct.unpack('<ff', uc.mem_read(CAMERA + 0x304, 8)))


if __name__ == '__main__':
    exe = Path(sys.argv[1])
    if hashlib.sha256(exe.read_bytes()).hexdigest() != BUILD:
        sys.exit('unsupported executable for the input slices')
    for packet in sys.argv[2:]:
        check_settings(packet)
    machine = Machine(Image(exe))
    word(machine.uc, 0xc061e8, GAME)
    word(machine.uc, 0xc06210, CONSOLE)
    drags(machine.uc)
    pans(machine.uc)
