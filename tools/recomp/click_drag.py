#!/usr/bin/env python3
"""click_drag.py — the original's four mouse thresholds, varied one at a time, on a packet.

    uv run --locked --project tools/emu python tools/recomp/click_drag.py <install> <frame-snapshot.bin> <out.tsv>
    uv run --locked --project tools/emu python tools/recomp/click_drag.py <install> <frame-snapshot.bin> --held

Item 5420's oracle (`docs/CLIENT_INPUT.md` §83, `docs/CLIENT_FIDELITY.md`
F04). `System::init@00599700` reads four keys of `rise2.ini`'s
`[RISE OF NATIONS]` through `prefs2_get@00a2b2a0` (listing 599807–5998ab)
into the console's `click_drag_timing`, `click_drag_low_sensitive`,
`click_drag_high_sensitive` and `click_drag_right_sensitive` (`+0x1cf4` on),
and `Console::on_mouse_move@007cef20` tests a move against them. No logger
dumps any of it, so both ends are run under unicorn on a packet's own state.

**The value** (rows `int`): `Prefs::get@00a2ab50` hands the string it read
to `String::convert_int@00a15fc0` (`ecx` the characters, `edx` their count)
and keeps what it answers. Each row is one string, run once.

**The move** (rows `move`): the slice of `on_mouse_move` from `7cf111` (the
read of `dragging`) to `7cf1a1` (past the write of `clicking`), on the
packet's own console and game, with the frame's `[ebp−0x14]` the console,
as `client_controls.py` runs it on a bare image. A row pokes the four
fields, `dragging` (1 the left button, 2 the right), `clicking` 1,
`select_x`/`select_y` the press at (500, 500), `select_x2`/`select_y2` the
move, and `gamec->graphic_tick` `drag_stamp` plus the elapsed ticks; its
answer is `clicking` after the slice, 0 once the move crossed. The profile
is the fallbacks (5, 20, 64, 6), then each field alone set to each of five
values (`VARIED`), the other three at their fallbacks.

Rows:

    int   <string>   <answer>
    move  timing low high right  button  elapsed  dx dy  clicking

The last two lines printed are the pins: the `int` answers, comma-joined,
and the `move` rows' `clicking` as hex digits, four rows a digit, the
first row the digit's bit 3 (`crates/client/src/input.rs`,
`ORIGINAL_INT_ANSWERS` and `ORIGINAL_CLICK_DRAG`). A reading instrument:
nothing here is a source, and neither the packet nor the TSV enters the
repository.

**`--held`** (item 5422, §83.5) prints only what the packet's console holds
at `+0x1cf4`, the four as `System::init` loaded them from the take's own
`rise2.ini`, one line `timing low high right`, and runs nothing.

**`--both`** (item 5430, reader D's D12) runs the move slice with
`dragging` 3, a left press under a held right drag that did not cycle the
formation (`Console::down@007cd8f0`), over `BOTH_PROFILES`, the left button
at each of `BOTH_ELAPSED` ticks, over `DISTANCES` along x. It prints one
line per row to stderr (`both timing low high right elapsed dx clicking`)
and the pin on stdout, the `clicking` bits as hex, four rows a digit
(`ORIGINAL_BOTH_DOWN` in `crates/client/src/input.rs`).
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))

CONSOLE_AT, GAME_AT = 0xC06210, 0xC061E8
CONVERT_INT = 0xA15FC0
SLICE = (0x7CF111, 0x7CF1A1)
THRESHOLDS, DRAGGING, DRAG_STAMP, CLICKING = 0x1CF4, 0x2DC, 0x2E8, 0x2F0
SELECT_X, SELECT_X2, GRAPHIC_TICK = 0x328, 0x330, 0x844
FALLBACKS = (5, 20, 64, 6)
# Each field's five values: below zero, zero, either side of its fallback,
# and far past it.
VARIED = ((-1, 0, 2, 9, 100), (-1, 0, 10, 35, 200), (-1, 0, 30, 100, 300), (-1, 0, 2, 15, 40))
ELAPSED = (0, 1, 2, 3, 5, 6, 9, 10, 100, 101)
# `--both`: the fallbacks, a right threshold past both left ones, and one
# below both, so that each threshold the slice could read parts from the
# others somewhere along `DISTANCES`; at an elapsed tick inside the timing
# (the high threshold's) and past it (the low's).
BOTH_PROFILES = ((5, 20, 64, 6), (5, 10, 30, 40), (5, 100, 200, 2))
BOTH_ELAPSED = (0, 100)
DISTANCES = (0, 1, 2, 3, 6, 7, 10, 11, 15, 16, 20, 21, 30, 31, 35, 36, 40, 41, 64, 65, 100, 101, 200, 201, 300, 301)
STRINGS = ("20", "0", "-1", "+7", "  12", "12abc", "abc", "", "0x1f", "0X40", "0b101", "0B11", "0d42", "0D9",
           "007", "2147483647", "99999999999", "-2147483648", "1e3", "0x", "0b", "0d", "0xg", "\t9", "-0x10",
           "0xffffffff", "0x100000005", "0b1012", "0x1F2G", "0d-5", "0d0x10")


WTOI_IAT, ISXDIGIT_IAT, ISDIGIT_IAT, TOWUPPER_IAT = 0xAC54AC, 0xAC5650, 0xAC5670, 0xAC565C


def wtoi(s):
    """The host's `_wtoi` as the UCRT documents it: leading white space,
    one sign, decimal digits to the first other character, 0 when there
    are none, `INT_MAX`/`INT_MIN` past the range. A stub, not a reading
    of the original."""
    s = s.lstrip(" \t\n\v\f\r")
    sign = -1 if s[:1] == "-" else 1
    if s[:1] in "+-" and s[:1]:
        s = s[1:]
    n = 0
    for c in s:
        if not "0" <= c <= "9":
            break
        n = n * 10 + int(c)
    return max(-2**31, min(2**31 - 1, sign * n))


def profiles():
    yield FALLBACKS
    for field, values in enumerate(VARIED):
        for v in values:
            p = list(FALLBACKS)
            p[field] = v
            yield tuple(p)


def move_rows():
    """The sweep, in the pin's order: per profile, the left button over
    every elapsed tick, then the right at elapsed 0; each over every
    distance, along x and then the diagonal (−d, d)."""
    for p in profiles():
        for button, elapsed in [(1, e) for e in ELAPSED] + [(2, 0)]:
            for d in DISTANCES:
                for dx, dy in ((d, 0), (-d, d)):
                    yield p, button, elapsed, dx, dy


def main(argv):
    if len(argv) != 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:]
    from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_EBX, UC_X86_REG_EIP, UC_X86_REG_ESP

    from callfn import STACK_BASE, STACK_SIZE, Image
    from packet_points import SCRATCH, PacketMachine
    from snapshot import Snapshot

    snap = Snapshot(packet)
    m = PacketMachine(Image(os.path.join(install, "riseofnations.exe")), snap)
    uc = m.uc

    def page_in(a, n=4):
        for p in range(a & ~0xFFF, a + n, 0x1000):
            try:
                uc.mem_read(p, 1)
            except Exception:
                if not m._on_unmapped(uc, 0, p, 1, 0, None):
                    sys.exit(f"click_drag.py: {p:08x} is not in the packet")

    def u32(a):
        page_in(a)
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def poke(a, data):
        page_in(a, len(data))
        uc.mem_write(a, data)

    console, game = u32(CONSOLE_AT), u32(GAME_AT)
    page_in(console + THRESHOLDS, 16)
    held = struct.unpack("<4i", bytes(uc.mem_read(console + THRESHOLDS, 16)))
    page_in(console + DRAG_STAMP)
    stamp = struct.unpack("<i", uc.mem_read(console + DRAG_STAMP, 4))[0]
    page_in(game + GRAPHIC_TICK)
    print(f"packet frame {snap.frame}: console {console:08x} holds {held}, drag_stamp {stamp}", file=sys.stderr)
    if out == "--held":
        print(" ".join(map(str, held)))
        return 0

    # `_wtoi` is the host's (`api-ms-win-crt-convert-l1-1-0.dll`, the IAT
    # slot `call`ed at `a16002`): answered here by `wtoi` below, so its
    # rows are this stub's, and only the prefix branches are the game's.
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX
    def wide(p):
        chars = []
        while len(chars) < 64:
            c = struct.unpack("<H", uc.mem_read(p + 2 * len(chars), 2))[0]
            if c == 0:
                break
            chars.append(chr(c))
        return "".join(chars)

    # `String::hex@00a16060` asks the host's ctype too: ASCII answers, the
    # C locale's, for the characters these rows hold.
    answers_of = {
        WTOI_IAT: lambda a: wtoi(wide(a)),
        ISXDIGIT_IAT: lambda c: int(chr(c) in "0123456789abcdefABCDEF"),
        ISDIGIT_IAT: lambda c: int(chr(c) in "0123456789"),
        TOWUPPER_IAT: lambda c: ord(chr(c).upper()) if c < 128 else c,
    }
    stubs = {}
    for k, (iat, fn) in enumerate(answers_of.items()):
        stub = SCRATCH + 0x800 + k
        uc.mem_write(stub, b"\xc3")
        poke(iat, struct.pack("<I", stub))
        stubs[stub] = fn

    def on_stub(uc, address, size, _):
        arg = struct.unpack("<I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0]
        uc.reg_write(UC_X86_REG_EAX, stubs[address](arg) & 0xFFFFFFFF)

    uc.hook_add(UC_HOOK_CODE, on_stub, begin=SCRATCH + 0x800, end=SCRATCH + 0x800 + len(stubs) - 1)

    sp = STACK_BASE + STACK_SIZE - 0x1000
    ebp = sp + 0x100
    poke(ebp - 0x14, struct.pack("<I", console))

    def slice_clicking(p, dragging, elapsed, dx, dy):
        poke(console + THRESHOLDS, struct.pack("<4i", *p))
        poke(console + DRAGGING, struct.pack("<I", dragging))
        poke(console + CLICKING, struct.pack("<I", 1))
        poke(console + SELECT_X, struct.pack("<2i", 500, 500))
        poke(console + SELECT_X2, struct.pack("<2i", 500 + dx, 500 + dy))
        poke(game + GRAPHIC_TICK, struct.pack("<i", stamp + elapsed))
        uc.reg_write(UC_X86_REG_ESP, sp)
        uc.reg_write(UC_X86_REG_EBP, ebp)
        uc.reg_write(UC_X86_REG_EBX, console)
        uc.emu_start(SLICE[0], SLICE[1], count=2000)
        if uc.reg_read(UC_X86_REG_EIP) != SLICE[1]:
            sys.exit(f"click_drag.py: the slice stopped at {uc.reg_read(UC_X86_REG_EIP):08x}")
        return struct.unpack("<I", uc.mem_read(console + CLICKING, 4))[0]

    def hex_pin(bits):
        return "".join(f"{(bits[i] << 3) | (bits[i + 1] << 2) | (bits[i + 2] << 1) | bits[i + 3]:x}"
                       for i in range(0, len(bits), 4))

    if out == "--both":
        bits = []
        for p in BOTH_PROFILES:
            for elapsed in BOTH_ELAPSED:
                for d in DISTANCES:
                    clicking = slice_clicking(p, 3, elapsed, d, 0)
                    bits.append(clicking)
                    print("both\t" + "\t".join(map(str, (*p, elapsed, d, clicking))), file=sys.stderr)
        poke(console + THRESHOLDS, struct.pack("<4i", *held))
        print(f"{len(bits)} moves under dragging 3, {sum(1 for b in bits if b == 0)} crossed", file=sys.stderr)
        print(hex_pin(bits))
        return 0

    lines, answers = [], []
    text = SCRATCH + 0x400
    for s in STRINGS:
        uc.mem_write(text, s.encode("utf-16-le") + b"\0\0")
        got = m.call(CONVERT_INT, (), ecx=text, edx=len(s))
        got = struct.unpack("<i", struct.pack("<I", got & 0xFFFFFFFF))[0]
        answers.append(got)
        lines.append(f"int\t{s!r}\t{got}")

    bits = []
    for p, button, elapsed, dx, dy in move_rows():
        clicking = slice_clicking(p, button, elapsed, dx, dy)
        bits.append(clicking)
        lines.append("move\t" + "\t".join(map(str, (*p, button, elapsed, dx, dy, clicking))))
    poke(console + THRESHOLDS, struct.pack("<4i", *held))

    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    pin = hex_pin(bits)
    print(f"{len(answers)} strings, {len(bits)} moves, {sum(1 for b in bits if b == 0)} crossed", file=sys.stderr)
    print(",".join(map(str, answers)))
    print(pin)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
