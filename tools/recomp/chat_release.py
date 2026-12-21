#!/usr/bin/env python3
"""chat_release.py — the chat line open when another window releases the modal stack, on a packet.

    uv run --locked --project tools/emu python tools/recomp/chat_release.py <install> <frame-snapshot.bin> <out.tsv>

Item 5477's oracle (`docs/CLIENT_INPUT.md` §109, `docs/CLIENT_FIDELITY.md`
F41). `ChatBox::on_modal_end@0093d560` sends the edit box's text when
`ChatBox::result` (`+0x590`) is 0, and `result` is written only by
`ChatBox::on_key_click@0093d760` (Enter 0, Escape and F10 −1). This runs the
whole path through the windows' own routing, never the handler alone
(DECISIONS 205 §5).

**A row.** Each starts on the packet as taken: `Window::modal`,
`modal_count`, `focus`, `key_capture` and `BasePop::current_popup` 0.

1. *The earlier line* (`none`, `enter`, `escape`): for `enter` and
   `escape`, the box is opened, `a` typed and the line closed with that key,
   all as below. `none` leaves `result` as the packet holds it.
2. *The line*: `ChatBox::exec@0093cf80(0)` is run whole on `chat_box` (the
   entry line's `OPTION_CHAT`, `Options::exec@007188c0`'s `ChatBox::exec(0)`),
   which ends `set_modal(2)`. Then the row's text is typed: each key as
   `SysMessageHandler::OnKey@00549450` and `OnChar@00549510` deliver it,
   `get_key_window`, `Window::on_key(vk, 1)` on the window named, then
   `get_key_window` again and `Window::on_char(ch)`.
3. *The release*, by the row's window:
   - `end`: `EndGameWin::exec@0083bcc0`'s release loop, run from its head
     at `0x83bd40` (the `modal == &end_game_win` test, then
     `while (modal) { modal->release_modal(); if (modal) modal->+0x1c(); }`)
     and stopped at `0x83bd77`, the instruction after it. The loop reads
     only `Window::modal`; what precedes it builds a local `XML` through
     COM, and what follows lays `ENDGAMEWIN` out from disk, neither of
     which step4 has.
   - `close`: `Console::on_sys_close@007d0080` whole on `MiscAccess::console`,
     with `quit` 1: the second close, after the quit popup's yes
     (`Popup::on_modal_end@007c13f0` case 5 sets `quit` before it asks the
     console again). Its loop is `while (modal) modal->release_modal()`.
   - `enter`, `escape`: the line's own key, as above. The controls: the
     instrument sees a send where the line's own Enter makes one.

**Answered and recorded, never run**: the three send arms of
`on_modal_end` — `LeaderOut::issue_chat@006d2c50` (`chat(text,flags)`),
`CommandManager::issue_chat@00942b10` (`cheat(text)`) and
`ConsoleWin::parse_cmd@007d6470` (`parse(text)`) — and the game console's
key handlers `Console::on_key_down@007cc210` and `Console::on_key_click
@007ccf60` (answered 1, `fwd(vk)`: a key no window of the box took), and
`Window::update_cursor@00a502e0` (the pointer's shape; it writes neither the
focus nor the stack, read, and item 5475's `end_focus.py` answers it too),
`flush_input@005388d0` (the input queue, answered there too), and
`EditBox::text_fits@00532420` (answered 1: whether a typed character fits
the box's width, which the fonts in a module the packet did not take
measure; every row's line is a few characters of a 0x80 limit).
Everything else runs, the allocator being step4's bump allocator. Every byte
a row writes is logged before the write and put back after the row.

Rows:

    release  earlier  text  sent  result  modal  calls

`sent` is what the release phase alone sends (`-` none), `result` the
field after the row, `modal` `Window::modal` after (`0`, `chat`, or the
address). The last line printed is the pin, one code a row: the release's
send (`c` a chat, `k` the cheat arm, `p` parse, `0` none). A reading
instrument: nothing here is a source, and neither the packet nor the TSV
enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
sys.path.insert(0, HERE)

GET_KEY_WINDOW, ON_KEY, ON_CHAR = 0xA4F5B0, 0xA54EF0, 0xA54EC0
MAP_VIRTUAL_KEY, MULTI_BYTE_TO_WIDE = 0xC8DC78, 0xC8DC44
CHAT_EXEC, END_LOOP, END_LOOP_DONE, SYS_CLOSE = 0x93CF80, 0x83BD40, 0x83BD77, 0x7D0080
RESULT, FLAGS = 0x590, 0x8  # `struct ChatBox`
STUBS = {
    0x6D2C50: ("chat", 2, 0),
    0x942B10: ("cheat", 5, 0),
    0x7D6470: ("parse", 3, 0),
    0x7CC210: ("fwd", 1, 1),
    0x7CCF60: ("click", 2, 1),
    0xA502E0: ("cursor", 0, 0),
    0x5388D0: ("flush", 0, 0),
    0x532420: ("fits", 0, 1),
}
SYMBOLS = {
    "key_capture": "?key_capture@Window@@2PAV1@A",
    "modal": "?modal@Window@@2PAV1@A",
    "modal_count": "?modal_count@Window@@2HA",
    "focus": "?focus@Window@@2PAV1@A",
    "current_popup": "?current_popup@BasePop@@2PAV1@A",
    "chat_box": "?chat_box@@3VChatBox@@A",
    "end_game_win": "?end_game_win@@3VEndGameWin@@A",
    "console": "?console@MiscAccess@@2AAVConsole@@A",
    "quit": "?quit@@3HA",
    "graphsys": "?graphsys@@3PAVGraphSys@@A",
}
# `graphsys`'s slots the path calls: (offset, (name, stack arguments)).
# `+0x38` is `Window::init@00a52f70`'s `(&x, &y)`, the mouse's point into
# `last_mouse_x`/`_y`; answered with nothing written.
# `+0x98` is `Buffer::init_to_screen@0050d450`'s `(buffer, 0)`, a surface
# for the window's buffer, answered with a stand-in whose slots are
# `SURFACE`'s: `+0x10` its `(w, h)`, answered `LIBERR_OK`.
# `+0xd0` is `Buffer::close@0050d350`'s `(surface)`, its release.
GRAPHSYS = {0x38: ("mouse", 2, 0), 0x98: ("surface", 2, "surface"), 0xD0: ("free", 1, 0)}
# `+0xd4` is the surface's width, which `EditBox::text_fits@00532420`
# compares with the text's: answered 1024, wider than any row's line.
SURFACE = {0x10: ("init", 2, 0), 0xD4: ("width", 0, 1024)}
# `GraphSys::ime` (`+0x370`, `types.txt`), when the packet holds one: every
# slot `EditBox`'s methods call, each answered 0, an IME composing nothing
# (`+0x18` is `EditBox::show@00530ae0`'s `(scaled_screen_xs, _ys)`, `+0x10`
# `EditBox::on_focus@00532280`'s `(shown)`, `+0x38` its "composing", 0).
GRAPHSYS_IME = 0x370
IME = {0x10: ("visible", 1, 0), 0x18: ("show", 2, 0), 0x1C: ("at", 2, 0), 0x20: ("q20", 0, 0),
       0x34: ("q34", 0, 0), 0x38: ("composing", 0, 0), 0x3C: ("q3c", 0, 0)}
ENTER, ESCAPE = ("enter", 0x0D, 0x0D), ("escape", 0x1B, 0x1B)
RELEASES = ("end", "close", "enter", "escape")
EARLIER = ("none", "enter", "escape")
TEXTS = ("hi", "", "cheat hi")
CODE = {"chat": "c", "cheat": "k", "parse": "p"}


def word(s):
    return [("space" if c == " " else c, 0x20 if c == " " else ord(c.upper()), ord(c)) for c in s]


def map_vk(vk):
    vk &= 0xFFF8FFFF
    if 0x41 <= vk <= 0x5A or 0x30 <= vk <= 0x39 or vk in (0x08, 0x09, 0x0D, 0x1B, 0x20):
        return vk
    return 0


def symbols(install):
    want, out = {v: k for k, v in SYMBOLS.items()}, {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in want:
            out[want[parts[1]]] = int(parts[2], 16)
    missing = set(SYMBOLS) - set(out)
    if missing:
        sys.exit(f"chat_release.py: {sorted(missing)} not in the map")
    return out


def main(argv):
    if len(argv) != 4:
        print(__doc__)
        return 2
    install, packet, out = argv[1:]
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP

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

    def wide(p):
        out = b""
        while (c := bytes(uc.mem_read(p + len(out), 2))) != b"\0\0":
            out += c
        return out.decode("utf-16-le")

    class Stubs(step4.Stubs):
        def handle(self, name):
            if name == "GetKeyState":
                self.ret(4, 0)
                return True
            if name == "wcsstr":  # cdecl (haystack, needle) -> the first match or 0
                hay, needle = wide(self.arg(0)), wide(self.arg(1))
                at = hay.find(needle)
                self.ret(0, 0 if at < 0 else self.arg(0) + 2 * at)
                return True
            return super().handle(name)

    stubs = Stubs(uc)
    (teb, _, _), _ = step4.find_teb(snap, snap.thread)
    step4.set_fs(uc, teb)
    uc.hook_del(m.stub_hook)
    uc.mem_map(step4.FRAME_STACK, step4.FRAME_STACK_SIZE)

    def on_import(uc, a, _s, _):
        n = m.stubs.get(a, "?")
        if not stubs.handle(n):
            uc.emu_stop()
            raise SystemExit(f"chat_release.py: {cur_row[0]}: unstubbed import {n}; calls {calls}")

    uc.hook_add(UC_HOOK_CODE, on_import, begin=IMPORTS, end=IMPORTS + 0xFFF)

    PTRS = 0x5F00_0000
    uc.mem_map(PTRS, 0x4000)

    def u32(a):
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def w32(a, v):
        uc.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    def on_ptr(uc, a, _s, _):
        if a == PTRS:  # MapVirtualKeyW(vk, map), stdcall
            stubs.ret(8, map_vk(stubs.arg(0)))
            return
        # MultiByteToWideChar(page, flags, src, n, dst, cap), stdcall: n −1
        # counts the terminator; a zero `cap` asks the length alone.
        src, n, dst, cap = stubs.arg(2), stubs.arg(3), stubs.arg(4), stubs.arg(5)
        if n == 0xFFFFFFFF:
            raw = b""
            while (c := bytes(uc.mem_read(src + len(raw), 1))) != b"\0":
                raw += c
            text = raw.decode("utf-8") + "\0"
        else:
            text = bytes(uc.mem_read(src, n)).decode("utf-8")
        if cap:
            uc.mem_write(dst, text[:cap].encode("utf-16-le"))
        stubs.ret(24, min(len(text), cap) if cap else len(text))

    w32(MAP_VIRTUAL_KEY, PTRS)
    w32(MULTI_BYTE_TO_WIDE, PTRS + 0x10)
    uc.hook_add(UC_HOOK_CODE, on_ptr, begin=PTRS, end=PTRS + 0x10)

    # `graphsys`'s vtable lives in a module the packet did not take, and so
    # does the surface its `+0x98` makes: a table of our own for each, one
    # cell a slot, each answered by `GRAPHSYS`'s or `SURFACE`'s count.
    tables = {}
    for t, (kind, slots) in enumerate((("graphsys", GRAPHSYS), ("surface", SURFACE), ("ime", IME))):
        vt, cells = PTRS + 0x1000 + 0x400 * t, PTRS + 0x2000 + 0x100 * t
        for k in range(0x100):
            w32(vt + 4 * k, cells + k)
        tables[t] = (kind, slots, cells)
    SURFACE_OBJ, IME_OBJ = PTRS + 0x3000, PTRS + 0x3010
    w32(SURFACE_OBJ, PTRS + 0x1400)
    w32(IME_OBJ, PTRS + 0x1800)

    def on_cell(uc, a, _s, _):
        t = (a - (PTRS + 0x2000)) // 0x100
        kind, slots, cells = tables[t]
        slot = 4 * (a - cells)
        if slot not in slots:
            uc.emu_stop()
            back = u32(uc.reg_read(UC_X86_REG_ESP))
            raise SystemExit(f"chat_release.py: {cur_row[0]}: {kind} slot {slot:#x} not answered "
                             f"(called from {back:08x}); calls {calls}")
        name, nargs, answer = slots[slot]
        calls.append(f"{kind}.{name}")
        stubs.ret(4 * nargs, SURFACE_OBJ if answer == "surface" else answer)

    uc.hook_add(UC_HOOK_CODE, on_cell, begin=PTRS + 0x2000, end=PTRS + 0x22FF)
    graphsys = u32(g["graphsys"])
    if graphsys:
        w32(graphsys, PTRS + 0x1000)
        if u32(graphsys + GRAPHSYS_IME):
            w32(graphsys + GRAPHSYS_IME, IME_OBJ)

    def string(a):
        data, _const, offset, n, flags = struct.unpack("<IHHHB", uc.mem_read(a, 11))
        if not n:
            return ""
        try:
            base = data if flags & 1 else u32(data)
            return bytes(uc.mem_read(base + 2 * offset, 2 * n)).decode("utf-16-le")
        except Exception:
            return f"<unread:{n}>"

    calls, sent = [], []

    def on_stub(uc, address, size, _):
        name, nargs, answer = STUBS[address]
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret = u32(esp)
        args = struct.unpack(f"<{nargs}I", uc.mem_read(esp + 4, 4 * nargs)) if nargs else ()
        if name == "chat":
            what = f"chat({string(args[0])!r},{args[1]})"
        elif name == "cheat":
            what = f"cheat({string(args[1])!r})"
        elif name == "parse":
            what = f"parse({string(args[0])!r})"
        elif args:
            what = f"{name}({args[0]:x})"
        else:
            what = name
        calls.append(what)
        if name in CODE:
            sent.append((name, what))
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    for a in STUBS:
        uc.hook_add(UC_HOOK_CODE, on_stub, begin=a, end=a)

    # `EndGameWin::exec`'s release loop, entered at its head and stopped
    # after it: the stack the entry had, and a return to the caller.
    entry_esp = [0]

    def on_entry(uc, a, _s, _):
        entry_esp[0] = uc.reg_read(UC_X86_REG_ESP)

    def on_loop_done(uc, a, _s, _):
        esp = entry_esp[0]
        uc.reg_write(UC_X86_REG_ESP, esp + 4)
        uc.reg_write(UC_X86_REG_EIP, u32(esp))

    uc.hook_add(UC_HOOK_CODE, on_entry, begin=END_LOOP, end=END_LOOP)
    uc.hook_add(UC_HOOK_CODE, on_loop_done, begin=END_LOOP_DONE, end=END_LOOP_DONE)

    undo = {}
    heap_lo = 0x6000_0000

    def on_write(uc, _access, address, size, _value, _):
        if heap_lo <= address < heap_lo + 0x0400_0000 or PTRS <= address < PTRS + 0x4000:
            return
        for i in range(size):
            if address + i not in undo:
                undo[address + i] = bytes(uc.mem_read(address + i, 1))

    uc.hook_add(UC_HOOK_MEM_WRITE, on_write)
    cur_row = [""]

    def call(entry, args, ecx):
        try:
            return m.call(entry, args, ecx=ecx, max_insns=4_000_000)
        except RuntimeError as e:
            eip = uc.reg_read(UC_X86_REG_EIP)
            back = u32(uc.reg_read(UC_X86_REG_ESP))
            raise SystemExit(f"chat_release.py: {cur_row[0]}: {e} at eip {eip:08x} "
                             f"(the stack's top {back:08x}); calls {calls}")

    def key(_name, vk, ch):
        first = call(GET_KEY_WINDOW, (), 0)
        if first:
            call(ON_KEY, (vk, 1), first)
        if ch:
            second = call(GET_KEY_WINDOW, (), 0)
            if second:
                call(ON_CHAR, (ch,), second)

    chat, console = g["chat_box"], u32(g["console"])
    found = {"result": u32(chat + RESULT), "flags": u32(chat + FLAGS), "quit": u32(g["quit"]),
             "modal": u32(g["modal"]), "console": console}
    lines, pin = [], []
    for release in RELEASES:
        for earlier in EARLIER:
            for text in TEXTS:
                row = f"{release}/{earlier}/{text!r}"
                cur_row[0] = row
                undo.clear()
                calls.clear()
                for k in ("modal", "modal_count", "focus", "key_capture", "current_popup"):
                    w32(g[k], 0)
                if earlier != "none":
                    call(CHAT_EXEC, (0,), chat)
                    for k in word("a"):
                        key(*k)
                    key(*(ENTER if earlier == "enter" else ESCAPE))
                call(CHAT_EXEC, (0,), chat)
                opened = u32(g["modal"]) == chat
                for k in word(text):
                    key(*k)
                calls.append("|")
                sent.clear()
                if release == "end":
                    call(END_LOOP, (), g["end_game_win"])
                elif release == "close":
                    w32(g["quit"], 1)
                    call(SYS_CLOSE, (), console)
                else:
                    key(*(ENTER if release == "enter" else ESCAPE))
                modal = u32(g["modal"])
                result = struct.unpack("<i", uc.mem_read(chat + RESULT, 4))[0]
                lines.append("\t".join([
                    release, earlier, repr(text),
                    " ".join(w for _, w in sent) or "-",
                    str(result),
                    "chat" if modal == chat else f"{modal:x}",
                    ("" if opened else "NOT-OPENED ") + (" ".join(calls) or "-"),
                ]))
                pin.append("".join(CODE[n] for n, _ in sent) or "0")
                for a, b in undo.items():
                    uc.mem_write(a, b)
    with open(out, "w") as f:
        f.write("release\tearlier\ttext\tsent\tresult\tmodal\tcalls\n" + "\n".join(lines) + "\n")
    print("found: " + " ".join(f"{k} {v:#x}" for k, v in found.items()))
    for line in lines:
        print(line)
    print(f"{len(lines)} rows -> {out}")
    print(" ".join(pin))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
