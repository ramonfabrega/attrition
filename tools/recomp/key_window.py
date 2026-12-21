#!/usr/bin/env python3
"""key_window.py — which window the original's keys reach, the console over the end window, on a packet.

    uv run --locked --project tools/emu python tools/recomp/key_window.py <install> <frame-snapshot.bin> <out.tsv>

Item 5458's oracle (`docs/CLIENT_INPUT.md` §98, `docs/CLIENT_FIDELITY.md`
F38). A key reaches a window by `SysMessageHandler::OnKey@00549450` and
`OnChar@00549510`: each asks `Window::get_key_window@00a4f5b0` and calls the
window's slot `+0x3ec` (`Window::on_key@00a54ef0`, the key down) or `+0x3f0`
(`Window::on_char@00a54ec0`, the character). The two handlers themselves call
`GetKeyState` and `Video::current`, which no packet can run, so a row runs
what they call, in their order: `get_key_window`, then `on_key(vk, 1)` on the
window it names, then (when the key has a character) `get_key_window` again
and `on_char(ch)` on that window — the second ask is the original's, and it is
what lets a key that shut the console on its down send its character to the
window under it.

A row's state is poked, each field at the address the listing reads it:

    capture   `Window::key_capture`: `-`, or `console` (`MiscAccess::console_win`, shown)
    modal     `Window::modal`: `-`, or `end` (`end_game_win`, shown)

`focus` and `BasePop::current_popup` are 0, and a window's shown bit
(`flags & 1`, `is_visible@00a54740`) is set when it is a row's and cleared
when not; its enabled bits (`flags & 0x18`, `is_enabled@0042a390`) are
cleared. `MapVirtualKeyW` (the pointer at `0xc8dc78`) answers the row's
character, 0 for a key with none, as Windows' `MAPVK_VK_TO_CHAR` does for
these seven keys.

These callees are answered and recorded, never run (`name(args)` in `calls`;
`=1` marks a traced handler answered at its entry):
`EndGameWin::on_key_click@0083ac10` (1, which `docs/CLIENT_INPUT.md` §81.1
reads: it answers 1 for every key), `Console::on_key_down@007cc210` and
`Console::on_key_click@007ccf60` (1: the game's own keys, not this
question), `Window::hide@00a54780` (the bit it would clear, recorded), and
`ConsoleWin::parse_cmd@007d6470` (Enter's command), and `ConsoleWin::on_key_click`
itself for Enter and A, whose arms reach an allocator (`ANSWERED_CLICKS`).
The console window's bytes are restored before every row. Everything else runs:
`get_key_window`, `key_down_event`, `key_click_event`, `ConsoleWin::on_key_down`,
`ConsoleWin::on_key_click` and `ConsoleWin::hide`.

Rows:

    capture  modal  key  first  second  calls  after

`first` and `second` name the window each ask returned (`console`, `end`,
`game` for `Window::input_window`, `-` for none); `after` names
`key_capture` when the row ends. The last line printed is the pin
(`crates/client/src/driven/endwin.rs`, `ORIGINAL_KEY_WINDOW`). A reading
instrument: nothing here is a source, and neither the packet nor the TSV
enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))

GET_KEY_WINDOW, ON_KEY, ON_CHAR = 0xA4F5B0, 0xA54EF0, 0xA54EC0
MAP_VIRTUAL_KEY = 0xC8DC78
FLAGS, PARENT = 0x8, 0x74
# The callees answered, never run: address -> (name, stack arguments, answer).
STUBS = {
    0x83AC10: ("EndGameWin::on_key_click", 2, 1),
    0x7CC210: ("Console::on_key_down", 1, 1),
    0x7CCF60: ("Console::on_key_click", 2, 1),
    0xA54780: ("Window::hide", 0, 0),
    0x7D6470: ("ConsoleWin::parse_cmd", 3, 0),
}
# The handlers that run, recorded on entry.
TRACED = {
    0x7D5F50: "ConsoleWin::on_key_down",
    0x7D5FB0: "ConsoleWin::on_key_click",
    0x7D6450: "ConsoleWin::hide",
}
# `ConsoleWin::on_key_click`'s virtual keys whose arms are answered, never
# run: Enter's (case `0xd`: the history and `parse_cmd`) and a letter's
# (`String::operator+=`), each reaching an allocator no packet can run.
ANSWERED_CLICKS = (0x0D, 0x41)
CONSOLE_WIN_SIZE = 0x554  # `types.txt`, `struct ConsoleWin`
SYMBOLS = {
    "key_capture": "?key_capture@Window@@2PAV1@A",
    "modal": "?modal@Window@@2PAV1@A",
    "focus": "?focus@Window@@2PAV1@A",
    "input_window": "?input_window@Window@@2PAV1@A",
    "current_popup": "?current_popup@BasePop@@2PAV1@A",
    "console_win": "?console_win@MiscAccess@@2PAVConsoleWin@@A",
    "end_game_win": "?end_game_win@@3VEndGameWin@@A",
}
# (name, virtual key, character or 0): Escape, Enter, A, `~`, F1, F10, Right.
KEYS = (("escape", 0x1B, 0x1B), ("enter", 0x0D, 0x0D), ("a", 0x41, 0x61),
        ("tilde", 0xC0, 0x60), ("f1", 0x70, 0), ("f10", 0x79, 0), ("right", 0x27, 0))
STATES = (("-", "-"), ("console", "-"), ("-", "end"), ("console", "end"))
# The pin's letters: the window each ask named, then `key_capture` after.
LETTER = {"-": "0", "console": "c", "end": "e", "game": "g"}


def symbols(install):
    want, out = {v: k for k, v in SYMBOLS.items()}, {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in want:
            out[want[parts[1]]] = int(parts[2], 16)
    missing = set(SYMBOLS) - set(out)
    if missing:
        sys.exit(f"key_window.py: {sorted(missing)} not in the map")
    return out


def main(argv):
    if len(argv) != 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:]
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP

    from callfn import Image
    from packet_points import SCRATCH, PacketMachine
    from snapshot import Snapshot

    g = symbols(install)
    m = PacketMachine(Image(os.path.join(install, "riseofnations.exe")), Snapshot(packet))
    uc = m.uc
    # Page 0 for the SEH chain's `fs:0`, which every handler with a frame
    # of its own reads first (`hooks.py`).
    uc.mem_map(0, 0x1000)

    def page_in(a, n=4):
        for p in range(a & ~0xFFF, a + n, 0x1000):
            try:
                uc.mem_read(p, 1)
            except Exception:
                if not m._on_unmapped(uc, 0, p, 1, 0, None):
                    sys.exit(f"key_window.py: {p:08x} is not in the packet")

    def u32(a):
        page_in(a)
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def w32(a, v):
        page_in(a)
        uc.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    console, end, game = u32(g["console_win"]), g["end_game_win"], u32(g["input_window"])
    if not console or not game:
        sys.exit("key_window.py: the packet has no console window or no input window")
    names = {0: "-", console: "console", end: "end", game: "game"}
    for w in (console, end):
        if u32(w + PARENT):
            sys.exit(f"key_window.py: {names[w]} has a parent; the rows assume a top-level window")
    held = {w: u32(w + FLAGS) for w in (console, end)}
    page_in(console, CONSOLE_WIN_SIZE)
    held_console = bytes(uc.mem_read(console, CONSOLE_WIN_SIZE))

    # `MapVirtualKeyW(vk, 2)`, stdcall: the row's character from a cell.
    cell, stub = SCRATCH + 0x400, SCRATCH + 0x410
    uc.mem_write(stub, bytes([0xA1]) + struct.pack("<I", cell) + bytes([0xC2, 0x08, 0x00]))
    w32(MAP_VIRTUAL_KEY, stub)

    calls = []

    def on_code(uc, address, size, _):
        if address in TRACED:
            esp = uc.reg_read(UC_X86_REG_ESP)
            a = struct.unpack("<2i", uc.mem_read(esp + 4, 8))
            n = 1 if address == 0x7D5F50 else 2 if address == 0x7D5FB0 else 0
            calls.append(f"{TRACED[address]}({','.join(f'{x:x}' for x in a[:n])})")
            if address != 0x7D5FB0 or a[1] not in ANSWERED_CLICKS:
                return
            # Enter's and a letter's arms allocate: answered 1, as read.
            calls[-1] += "=1"
            ret = struct.unpack("<I", uc.mem_read(esp, 4))[0]
            uc.reg_write(UC_X86_REG_EAX, 1)
            uc.reg_write(UC_X86_REG_ESP, esp + 4 + 8)
            uc.reg_write(UC_X86_REG_EIP, ret)
            return
        name, nargs, answer = STUBS[address]
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret = struct.unpack("<I", uc.mem_read(esp, 4))[0]
        args = struct.unpack(f"<{nargs}i", uc.mem_read(esp + 4, 4 * nargs)) if nargs else ()
        this = names.get(uc.reg_read(UC_X86_REG_ECX), "?")
        if name == "Window::hide":
            calls.append(f"{name}[{this}]")
        else:
            calls.append(f"{name}({','.join(f'{x:x}' for x in args[:2])})")
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    for a in list(STUBS) + list(TRACED):
        uc.hook_add(UC_HOOK_CODE, on_code, begin=a, end=a)

    lines, pin = [], []
    for capture, modal in STATES:
        for key, vk, ch in KEYS:
            uc.mem_write(console, held_console)
            for w in (console, end):
                shown = (w == console and capture == "console") or (w == end and modal == "end")
                w32(w + FLAGS, (held[w] & ~0x19) | (1 if shown else 0))
            w32(g["key_capture"], console if capture == "console" else 0)
            w32(g["modal"], end if modal == "end" else 0)
            w32(g["focus"], 0)
            w32(g["current_popup"], 0)
            w32(cell, ch)
            calls.clear()
            def run(entry, args, ecx):
                try:
                    m.call(entry, args, ecx=ecx, max_insns=200_000)
                except RuntimeError as e:
                    eip = uc.reg_read(UC_X86_REG_EIP)
                    sys.exit(f"key_window.py: {capture}/{modal}/{key}: {e} at eip {eip:08x}; calls {calls}")

            first = m.call(GET_KEY_WINDOW, (), max_insns=100_000)
            if first:
                run(ON_KEY, (vk, 1), first)
            second = 0
            if ch:
                second = m.call(GET_KEY_WINDOW, (), max_insns=100_000)
                if second:
                    run(ON_CHAR, (ch,), second)
            after = names.get(u32(g["key_capture"]), "?")
            row = [capture, modal, key, names.get(first, "?"), names.get(second, "?") if ch else "-",
                   " ".join(calls) or "-", after]
            lines.append("\t".join(row))
            pin.append(LETTER[row[3]] + LETTER[row[4]] + LETTER[after])
    for w in (console, end):
        w32(w + FLAGS, held[w])
    with open(out, "w") as f:
        f.write("capture\tmodal\tkey\tfirst\tsecond\tcalls\tafter\n" + "\n".join(lines) + "\n")
    print(f"{len(lines)} rows -> {out}")
    print(" ".join(pin))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
