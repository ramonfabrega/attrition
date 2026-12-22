#!/usr/bin/env python3
"""console_keys.py — the original's console window's own keys, run on a packet.

    uv run --locked --project tools/emu python tools/recomp/console_keys.py <install> <frame-snapshot.bin> <out.tsv>

Item 5467's oracle (`docs/CLIENT_INPUT.md` §102, `docs/CLIENT_FIDELITY.md`
F42). Item 5458's `key_window.py` asked which window a key reaches; this asks
what the console window does with it once it has it. A row is a sequence of
keys typed into the console window alone (`Window::key_capture` the console,
shown; `Window::modal` 0), each delivered as `SysMessageHandler::OnKey@00549450`
and `OnChar@00549510` deliver it, in their order: `get_key_window`, then
`Window::on_key(vk | mods, 1)` on the window it names, then — when the key has a
character — `get_key_window` again and `Window::on_char(ch)`. `OnKey` ORs shift
`0x10000`, ctrl `0x20000` and alt `0x40000` into the key from `GetKeyState`;
a row's keys carry them already. `MapVirtualKeyW(vk, 2)` (`*0xc8dc78`) is
answered as Windows answers `MAPVK_VK_TO_CHAR` for the keys used; the
character a row hands `on_char` is the `WM_CHAR` Windows sends for that key
and those modifiers.

Unlike `key_window.py`, every arm of `ConsoleWin::on_key_click@007d5fb0` runs:
the string pool's `malloc` and `free` are step4's bump allocator, and the
clipboard's Win32 calls (`OpenClipboard`, `EmptyClipboard`, `GlobalAlloc`,
`GlobalLock`, `GlobalUnlock`, `SetClipboardData`, `CloseClipboard`, and the
`IsClipboardFormatAvailable` and `GetClipboardData` pointers at `0xc8dc74` and
`0xc8dc6c`) are one Python cell, so `Clipboard::copy@00a426b0` and
`Clipboard::paste@00a42590` run as shipped. `ConsoleWin::parse_cmd@007d6470`
runs too, so the global `previous` (`0xe801bc`) is the original's own write.

Answered and recorded, never run:
`Console::on_key_down@007cc210` (1, `fwd(<key>)`: the game console, which
item 5458 read answers 1 on every path), `Console::on_key_click@007ccf60`
(1), `ConsoleWin::run_cmd@007d6a70` (0, `run(<index>,<word>)`: the command
itself, another question), `Window::hide@00a54780` (`hide`), and
`TerrainOut::get_mouse_coords@00864270` (`parse_cmd`'s first act, the
cursor's tile for a word that takes one; unrecorded).

A row whose name ends `_through` (item 5495) lets the game console's
`on_key_down` run to its `Console::exec_keymap@007c2ce0`, recorded as
`keymap(<entry>)`; entries 2 to 4, the debug console's toggle, run on, with
`Console::cheat_keys` 1 where the row's name holds `cheat` and 0 elsewhere.

Every byte a row writes is logged before the write and put back after the
row, so each row starts on the packet as taken.

Rows:

    row  keys  text  lines  history  at  previous  clip  calls  capture

`text` is the console's entry line (`text.current_node`'s string), `lines`
the text list's length, `history` the history list from its head along
`next`, `|`-separated, `at` the index of `history.current_node` in that walk
(`-` for none), `previous` the global, `clip` the clipboard, `capture`
`Window::key_capture` after (`console` or `0`). A reading instrument: nothing
here is a source, and neither the packet nor the TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
sys.path.insert(0, HERE)

GET_KEY_WINDOW, ON_KEY, ON_CHAR = 0xA4F5B0, 0xA54EF0, 0xA54EC0
GET_CLIPBOARD_DATA, IS_FORMAT, MAP_VIRTUAL_KEY = 0xC8DC6C, 0xC8DC74, 0xC8DC78
PREVIOUS = 0xE801BC
FLAGS = 0x8
TEXT, HISTORY = 0x4C0, 0x4EC  # `struct ConsoleWin`: two `ConsLinkList`s
COMMAND_OBJECTS, COMMANDS = 0x520, 0x53C
CUR_NODE, LENGTH, HEAD = 0x18, 0x1C, 0x20  # `LinkListBase`
SHIFT, CTRL, ALT = 0x10000, 0x20000, 0x40000
STUBS = {
    0x7CC210: ("fwd", 1, 1),
    0x7CCF60: ("click", 2, 1),
    0x7D6A70: ("run", 4, 0),
    0xA54780: ("hide", 0, 0),
    0x864270: ("mouse", 2, 0),
    0x7C2CE0: ("keymap", 2, 0),
}
CHEAT_KEYS = 0x1CF0  # `Console::cheat_keys`
SYMBOLS = {
    "key_capture": "?key_capture@Window@@2PAV1@A",
    "modal": "?modal@Window@@2PAV1@A",
    "focus": "?focus@Window@@2PAV1@A",
    "current_popup": "?current_popup@BasePop@@2PAV1@A",
    "console": "?console@MiscAccess@@2AAVConsole@@A",
    "console_win": "?console_win@MiscAccess@@2PAVConsoleWin@@A",
}

# A key: (name, virtual key with its modifier bits, the WM_CHAR or 0).
def letter(c, mods=0):
    vk = ord(c.upper())
    if mods & CTRL:
        ch = vk - 0x40
    elif mods & SHIFT:
        ch = vk
    else:
        ch = ord(c.lower())
    tag = ("shift+" if mods & SHIFT else "") + ("ctrl+" if mods & CTRL else "") + ("alt+" if mods & ALT else "")
    return (tag + c, vk | mods, ch)


def word(s):
    # `?` is shift `VK_OEM_2` (`0xbf`) on a US keyboard; the rest are their
    # own virtual keys.
    vk = {" ": 0x20, "?": 0xBF | SHIFT}
    return [("space" if c == " " else c, vk.get(c, ord(c.upper())), ord(c)) for c in s]


ENTER = ("enter", 0x0D, 0x0D)
SHIFT_ENTER = ("shift+enter", 0x0D | SHIFT, 0x0D)
BACK = ("back", 0x08, 0x08)
ESCAPE = ("escape", 0x1B, 0x1B)
SPACE = ("space", 0x20, 0x20)
UP, DOWN, LEFT, RIGHT = ("up", 0x26, 0), ("down", 0x28, 0), ("left", 0x25, 0), ("right", 0x27, 0)
HOME, END, DELETE = ("home", 0x24, 0), ("end", 0x23, 0), ("delete", 0x2E, 0)
F1, F2, F10 = ("f1", 0x70, 0), ("f2", 0x71, 0), ("f10", 0x79, 0)
SHIFT_UP = ("shift+up", 0x26 | SHIFT, 0)
CTRL_F2 = ("ctrl+f2", 0x71 | CTRL, 0)
SHIFT_BACK = ("shift+back", 0x08 | SHIFT, 0x08)
TAB = ("tab", 0x09, 0x09)
CTRL_BACK = ("ctrl+back", 0x08 | CTRL, 0x7F)
ALT_F1 = ("alt+f1", 0x70 | ALT, 0)

# (row, the clipboard before, keys)
ROWS = (
    ("type", "", word("ab")),
    ("shift_letter", "", [letter("a", SHIFT)]),
    ("back", "", word("ab") + [BACK]),
    ("back_empty", "", [BACK]),
    ("shift_back", "", word("ab") + [SHIFT_BACK]),
    ("enter_empty", "", [ENTER]),
    ("enter", "", word("ai") + [ENTER]),
    ("enter_unknown", "", word("zz") + [ENTER]),
    ("enter_upper", "", word("AI") + [ENTER]),
    ("enter_arg", "", word("ai on") + [ENTER]),
    ("enter_spaced", "", word(" ai") + [ENTER]),
    ("enter_query", "", word("?zz") + [ENTER]),
    ("shift_enter", "", word("ai") + [SHIFT_ENTER]),
    ("up", "", word("ai") + [ENTER, UP]),
    ("up_up", "", word("ai") + [ENTER, UP, UP]),
    ("up_three", "", word("ai") + [ENTER] + word("zz") + [ENTER, UP, UP, UP]),
    ("up_over_typed", "", word("ai") + [ENTER] + word("b") + [UP]),
    ("down", "", word("ai") + [ENTER] + word("zz") + [ENTER, DOWN]),
    ("up_down", "", word("ai") + [ENTER] + word("zz") + [ENTER, UP, UP, DOWN]),
    ("up_empty", "", [UP]),
    ("down_empty", "", [DOWN]),
    ("up_enter", "", word("ai") + [ENTER, UP, ENTER]),
    ("shift_up", "", word("ai") + [ENTER, SHIFT_UP]),
    ("f2", "", word("ai") + [ENTER, F2]),
    ("f2_unknown", "", word("ai") + [ENTER] + word("zz") + [ENTER, F2]),
    ("f2_over_typed", "", word("ai") + [ENTER] + word("b") + [F2]),
    ("ctrl_f2", "", word("ai") + [ENTER, CTRL_F2]),
    ("copy", "", word("abc") + [letter("c", CTRL)]),
    ("cut", "", word("abc") + [letter("x", CTRL)]),
    ("paste", "xy", word("a") + [letter("v", CTRL)]),
    ("paste_empty", "", word("a") + [letter("v", CTRL)]),
    ("ctrl_other", "", word("a") + [letter("a", CTRL)]),
    ("alt_letter", "", word("a") + [letter("b", ALT)]),
    ("space_empty", "", [SPACE]),
    ("space", "", word("a") + [SPACE]),
    ("forwarded", "", word("a") + [F1, F10, RIGHT, LEFT, HOME, END, DELETE, TAB]),
    ("escape", "", word("ab") + [ESCAPE]),
    # Item 5495: `previous` over other words, ctrl Backspace, the keys that
    # could hide the window, and a character key that sends no `WM_CHAR`.
    ("f2_first", "", [F2]),
    ("f2_word", "", word("ai") + [ENTER] + word("WAR x") + [ENTER, F2]),
    ("f2_claimed", "", word("ai") + [ENTER] + word("wireframe") + [ENTER, F2]),
    ("ctrl_back", "", word("ab") + [CTRL_BACK]),
    ("ctrl_back_empty", "", [CTRL_BACK]),
    ("f1", "", word("a") + [F1]),
    ("shift_f1", "", word("a") + [("shift+f1", 0x70 | SHIFT, 0)]),
    ("alt_f1", "", word("a") + [ALT_F1]),
    ("tilde", "", word("a") + [("~", 0xC0, 0x60)]),
    ("shift_tilde", "", word("a") + [("shift+~", 0xC0 | SHIFT, 0x7E)]),
    ("ctrl_tilde", "", word("a") + [("ctrl+~", 0xC0 | CTRL, 0)]),
    ("ctrl_digit", "", word("a") + [("ctrl+1", 0x31 | CTRL, 0)]),
    ("alt_f1_through", "", word("a") + [ALT_F1]),
    ("alt_f1_cheat_through", "", word("a") + [ALT_F1]),
    ("history_cap", "", sum((word(f"w{i:02d}") + [ENTER] for i in range(22)), []) + [UP]),
)


def map_vk(vk):
    vk &= 0xFFF8FFFF
    if 0x41 <= vk <= 0x5A or 0x30 <= vk <= 0x39 or vk in (0x08, 0x09, 0x0D, 0x1B, 0x20):
        return vk
    return {0xC0: 0x60, 0xBF: 0x2F}.get(vk, 0)


def symbols(install):
    want, out = {v: k for k, v in SYMBOLS.items()}, {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in want:
            out[want[parts[1]]] = int(parts[2], 16)
    missing = set(SYMBOLS) - set(out)
    if missing:
        sys.exit(f"console_keys.py: {sorted(missing)} not in the map")
    return out


def main(argv):
    if len(argv) != 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:]
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP

    import callfn
    import step4
    from difftest import STUBS as IMPORTS, EmuMachine, load_into_unicorn
    from image import Image
    from snapshot import Snapshot

    exe = os.path.join(install, "riseofnations.exe")
    g = symbols(install)
    snap = Snapshot(packet)
    m = EmuMachine(callfn.Image(exe), Image(exe).imports())
    load_into_unicorn(m, callfn.Image(exe), snap)
    m.patch_iat()
    uc = m.uc
    clip = {"text": None}

    def wide(p):
        s = b""
        while (c := bytes(uc.mem_read(p + len(s), 2))) != b"\0\0":
            s += c
        return s.decode("utf-16-le")

    class Stubs(step4.Stubs):
        def handle(self, name):
            if name in ("OpenClipboard", "GlobalUnlock"):
                self.ret(4, 1)
            elif name in ("EmptyClipboard", "CloseClipboard"):
                if name == "EmptyClipboard":
                    clip["text"] = None
                self.ret(0, 1)
            elif name == "GlobalAlloc":
                self.ret(8, self.alloc(self.arg(1)))
            elif name == "GlobalLock":
                self.ret(4, self.arg(0))
            elif name == "SetClipboardData":
                clip["text"] = wide(self.arg(1)) if self.arg(0) == 0xD else f"<format {self.arg(0)}>"
                self.ret(8, self.arg(1))
            elif name == "GetKeyState":
                self.ret(4, 0)
            elif name == "wcscspn":  # cdecl (s, reject) -> the first index of a rejected character
                s_, rej = wide(self.arg(0)), wide(self.arg(1))
                self.ret(0, next((i for i, c in enumerate(s_) if c in rej), len(s_)))
            else:
                return super().handle(name)
            return True

    stubs = Stubs(uc)
    (teb, _, _), _ = step4.find_teb(snap, snap.thread)
    step4.set_fs(uc, teb)
    uc.hook_del(m.stub_hook)
    uc.mem_map(step4.FRAME_STACK, step4.FRAME_STACK_SIZE)

    def on_import(uc, a, _s, _):
        n = m.stubs.get(a, "?")
        if not stubs.handle(n):
            uc.emu_stop()
            raise SystemExit(f"console_keys.py: unstubbed import {n}")

    uc.hook_add(UC_HOOK_CODE, on_import, begin=IMPORTS, end=IMPORTS + 0xFFF)

    # The three `user32` pointers the thunks call: a page of our own, one
    # stdcall cell each.
    PTRS = 0x5F00_0000
    uc.mem_map(PTRS, 0x1000)

    def u32(a):
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def w32(a, v):
        uc.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    def on_ptr(uc, a, _s, _):
        if a == PTRS:  # MapVirtualKeyW(vk, map)
            stubs.ret(8, map_vk(stubs.arg(0)))
        elif a == PTRS + 0x10:  # IsClipboardFormatAvailable(format)
            stubs.ret(4, 1 if clip["text"] is not None and stubs.arg(0) == 0xD else 0)
        elif a == PTRS + 0x20:  # GetClipboardData(format)
            if clip["text"] is None:
                stubs.ret(4, 0)
            else:
                h = stubs.alloc(2 * len(clip["text"]) + 2)
                uc.mem_write(h, clip["text"].encode("utf-16-le") + b"\0\0")
                stubs.ret(4, h)

    for k, cell in enumerate((MAP_VIRTUAL_KEY, IS_FORMAT, GET_CLIPBOARD_DATA)):
        w32(cell, PTRS + 0x10 * k)
    uc.hook_add(UC_HOOK_CODE, on_ptr, begin=PTRS, end=PTRS + 0x30)

    console = u32(g["console_win"])
    if not console:
        sys.exit("console_keys.py: the packet has no console window")

    def string(a):
        data, _const, offset, n, flags = struct.unpack("<IHHHB", uc.mem_read(a, 11))
        if not n:
            return ""
        try:
            base = data if flags & 1 else u32(data)
            return bytes(uc.mem_read(base + 2 * offset, 2 * n)).decode("utf-16-le")
        except Exception:
            # A constant string on a page the packet did not take (the
            # packet's own `previous`, six characters): its length alone.
            return f"<unread:{n}>"

    def walk(lst):
        head, cur = u32(lst + HEAD), u32(lst + CUR_NODE)
        items, at, node = [], "-", head
        while node:
            if node == cur:
                at = str(len(items))
            items.append(string(node + 8))
            node = u32(node)
            if node == head or len(items) > 64:
                break
        return items, at

    calls = []

    def on_stub(uc, address, size, _):
        name, nargs, answer = STUBS[address]
        if name == "fwd" and cur_row[0].endswith("_through"):
            return
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret = u32(esp)
        args = struct.unpack(f"<{nargs}I", uc.mem_read(esp + 4, 4 * nargs)) if nargs else ()
        if name == "run":
            calls.append(f"run({args[0]},{string(args[1])!r})")
        elif name == "hide":
            calls.append("hide")
        elif name == "mouse":
            pass
        elif name == "keymap":
            calls.append(f"keymap({args[0]})")
            if args[0] in (2, 3, 4):
                return
        else:
            calls.append(f"{name}({','.join(f'{x:x}' for x in args)})")
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    for a in STUBS:
        uc.hook_add(UC_HOOK_CODE, on_stub, begin=a, end=a)

    undo = {}
    heap_lo = 0x6000_0000

    def on_write(uc, _access, address, size, _value, _):
        if heap_lo <= address < heap_lo + 0x0400_0000 or PTRS <= address < PTRS + 0x1000:
            return
        for i in range(size):
            if address + i not in undo:
                undo[address + i] = bytes(uc.mem_read(address + i, 1))

    uc.hook_add(UC_HOOK_MEM_WRITE, on_write)

    def call(entry, args, ecx):
        try:
            return m.call(entry, args, ecx=ecx, max_insns=2_000_000)
        except RuntimeError as e:
            eip = uc.reg_read(UC_X86_REG_EIP)
            raise SystemExit(f"console_keys.py: {cur_row[0]}: {e} at eip {eip:08x}; calls {calls}")

    # `ConsoleWin::init@007e6550` leaves `previous` empty; the packet's six
    # characters are the capture's own line (`tracer.c`'s `parse_cmd`).
    uc.mem_write(PREVIOUS, b"\0" * 11)
    held_flags = u32(console + FLAGS)
    lines = []
    cur_row = [""]
    for row, before, keys in ROWS:
        cur_row[0] = row
        undo.clear()
        calls.clear()
        clip["text"] = before or None
        w32(console + FLAGS, (held_flags & ~0x19) | 1)
        w32(g["key_capture"], console)
        w32(u32(g["console"]) + CHEAT_KEYS, int("cheat" in row))
        for k in ("modal", "focus", "current_popup"):
            w32(g[k], 0)
        for _name, vk, ch in keys:
            first = call(GET_KEY_WINDOW, (), 0)
            if first:
                call(ON_KEY, (vk, 1), first)
            if ch:
                second = call(GET_KEY_WINDOW, (), 0)
                if second:
                    call(ON_CHAR, (ch,), second)
        text, _ = walk(console + TEXT)
        cur = u32(console + TEXT + CUR_NODE)
        history, at = walk(console + HISTORY)
        capture = u32(g["key_capture"])
        lines.append("\t".join([
            row,
            " ".join(k[0] for k in keys),
            repr(string(cur + 8)) if cur else "-",
            str(u32(console + TEXT + LENGTH)),
            "|".join(history) if history else "-",
            at,
            repr(string(PREVIOUS)),
            repr(clip["text"]) if clip["text"] is not None else "-",
            " ".join(calls) or "-",
            "console" if capture == console else f"{capture:x}",
        ]))
        for a, b in undo.items():
            uc.mem_write(a, b)
    with open(out, "w") as f:
        f.write("row\tkeys\ttext\tlines\thistory\tat\tprevious\tclip\tcalls\tcapture\n" + "\n".join(lines) + "\n")
    # The words `parse_cmd` matches (`commands`, `+0x53c`: an `ObjectArray`
    # of 0x28-byte `ConsCmd`s, the count at `+4`, the data at `+0x10`, the
    # word the entry's first `String`), and the parsers it asks first
    # (`command_objects`, `+0x520`).
    n, data = u32(console + COMMANDS + 4), u32(console + COMMANDS + 0x10)
    words = [string(data + 0x28 * i) for i in range(n)]
    parsers = u32(console + COMMAND_OBJECTS + 4)
    with open(out, "a") as f:
        f.write(f"# commands {n}: {' '.join(words)}\n# command_objects {parsers}\n")
    for line in lines:
        print(line)
    print(f"commands {n}: {' '.join(repr(w) for w in words)}")
    print(f"command_objects {parsers}")
    print(f"{len(lines)} rows -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
