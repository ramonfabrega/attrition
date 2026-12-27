#!/usr/bin/env python3
"""end_focus.py — the end window's focus as its own opening sets it, and Space, Tab and the rest on it, on a packet.

    uv run --locked --project tools/emu python tools/recomp/end_focus.py <install> <frame-snapshot.bin> <out.tsv>

Item 5475's oracle (`docs/CLIENT_INPUT.md` §108, `docs/CLIENT_FIDELITY.md`
F38). `tools/recomp/key_window.py` (item 5458, §98.2) poked `Window::focus`
to 0, so its end-window rows named the end window where the original names
a focused button (DECISIONS 205 §5; reader C's C-8, C-9). This run sets
nothing the opening sets: it runs the opening.

**The window.** No packet holds the end window laid out: `EndGameWin::exec`
lays `ENDGAMEWIN` out from `Data/interface.xml` when the game ends, and
step4 has no disk. Its four `BUTTON`s are built here as
`GraphicWinXML::process_element@005145a0` and `Button::init@00524e60`
build them: a `Button` (`0x328` bytes, `Button::vftable`), style `0x90120`,
`parent` the end window, in the element's order (Examine Map, Game Stats,
View Playback, Quit), created (`flags & 4`, `Window::init@00a52f70`'s last
write) and shown, and enabled or not as `exec` and
`EndGameWin::update_visibility@0083abb0` leave each (`flags & 8`, what
`Window::set_enabled@00a54110` writes). They are the window's `children`
(`+0x9c`; the count at `+0xa0` and the list at `+0xac`, read at
`ConstArray::operator[]@0046d480` and `0046c1e0`). The end window itself
is as `exec`'s `GraphicWinXML::close` and init leave it: `flags` 4, created
and not shown, so `set_modal`'s `Window::show` (`+0x18`) shows it. Each button's
`id_string` (`+0x10`) is left as the packet has it: the run names a
button by the address `Button::on_key_click` hands its parent
(`leal 0x10(%esi)` at `5254f6`), never by the string.

**The opening.** `exec`'s last call, `set_modal(2)` (`+0x3c0`,
`Window::set_modal@00a55460`), is run whole on the end window, with
`Window::modal` 0 and `modal_count` 0 (the release loop above it empties
the stack) and every other field as the packet holds it: `focus`, the
window's `default_focus`, `mouse_capture`. It is what sets the focus
(:57–59, `Window::set_focus@00a53ac0`). These are answered, never run:
`flush_input@005388d0` and `Window::update_cursor@00a502e0` (the input
queue and the cursor; neither writes the focus, read).

**The keys.** Each row runs a sequence of keys from the opened window, each
as `key_window.py` runs one (the order of `SysMessageHandler::OnKey` and
`OnChar`): `get_key_window`, `on_key(vk, 1)` on the window named, then, for
a key with a character, `get_key_window` again and `on_char(ch)`. Shift is
`0x10000` on the virtual key, as `OnKey` composes it. `MapVirtualKeyW`
answers the row's character. These are answered and recorded, never run:
`EndGameWin::on_button_clicked@0083ac70` (the arm: `x` Examine Map, `s`
Game Stats, `p` View Playback, `q` Quit, named by the button's address or
by the `int_str_array` offset `EndGameWin::on_key_click` passes) and
`SoundGlobal::play@0097f770`. Everything else runs: `set_modal`,
`set_focus`, `Window::show`, `on_bring_to_top`, `get_key_window`,
`on_key`, `on_char`, `key_down_event`, `key_click_event`,
`Button::on_key_click`, `Window::pass_focus` (both), `Window::on_focus`,
`Window::on_key_down`, `Window::on_button_clicked` (the three) and
`EndGameWin::on_key_click`. A row stops at the first arm, since the arm
shuts or covers the window.

Rows, three enabled sets (`stats` and `playback`: Game Stats is disabled
under `semaphore[2] & 0x88`, View Playback enabled only under the profile's
`record_games`) over each sequence:

    stats  playback  console  keys  focus  arm  calls

**The console's rows** (item 5492, §111). `WHOLE_KEYS`' sequences run under
the default profile's enabled set alone (`DEFAULT_PREFS & 0x1000000`: View
Playback enabled), first with no console and then, `CONSOLE_KEYS`', with the
console's line holding the keys as the window opens: `Window::key_capture`
is `MiscAccess::console_win`, shown and enabled, as `ConsoleWin::show`
leaves it, poked before `set_modal(2)` runs. Its `on_key_down`,
`on_key_click` and `hide`, and `Window::hide`, run whole; the game's own
`Console::on_key_down@007cc210` and `on_key_click@007ccf60`, which it
forwards to, are answered 1. No row types a letter or Enter to the console,
whose arms allocate. A whole key is composed as `OnKey` composes it:
`0x10000` shift, `0x20000` ctrl, `0x40000` alt. Each row's character is the
bare key's, the case that asks most of the window: a key Windows gives no
character reaches no `on_char`.

**The mouse's rows** (item 5497, §117.4). [`MOUSE`]'s chains run under the
default profile's enabled set, through the message handlers whole
(`SysMessageHandler::OnLButtonDown@00549600`, `OnLButtonUp@00549730`,
`OnMouseMove@00549540`, the right button's two), which ask
`Window::get_mouse_window@00a4ede0` for the window. The window stands at
(100, 100), 248 by 308, its buttons at the element's `POSITIONING`. A step
is `L+`, `L-`, `R+`, `R-` or `~` at a letter: a button's middle, `o` the
map off the window, `w` the window off its buttons. The row's arms are
written by the step that ran them: `L+x L-x` with `0x` ran `x`'s arm at the
release.

**The question's rows** (item 5684, §81.6). [`QUESTION`]'s chains add three
steps to the mouse's: `?` opens ctrl Q's question over the end window
(`popup`, `Window::set_modal(2)` run on it), `!` shuts it
(`Window::release_modal@00a552c0`), and the letter `k` is its middle. **The
popup is poked**: no packet holds it laid out, so it has no children, a
rectangle off the end window and no parent, and its `on_modal_begin` (a
sound) and `on_modal_end` (the answer's act) are answered. With no children
the question's own opening finds no focus to set, so these rows say who has
the mouse and nothing of who has the keys.

`focus` is the focused button after the opening and after each key
(`-` none, `e` the end window itself). The last line printed is the pin
(`crates/client/src/driven/endwin.rs`, `ORIGINAL_END_FOCUS`): one code a
row, the focus trail, then `=` and the arm (`0` none); the line after it is
the pin of the whole keys' and the console's rows (`ORIGINAL_WHOLE_KEYS`).
A reading instrument: nothing here is a source, and neither the packet nor the TSV
enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "render"))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))

SET_MODAL, GET_KEY_WINDOW, ON_KEY, ON_CHAR = 0xA55460, 0xA4F5B0, 0xA54EF0, 0xA54EC0
RELEASE_MODAL = 0xA552C0
MAP_VIRTUAL_KEY = 0xC8DC78
BUTTON_VFTABLE = 0xB65198  # `vtables.txt`, `vtable Button::vftable`
BUTTON_SIZE = 0x328  # `process_element`'s `_eh_vector_constructor_iterator_(…, 0x328, …)`
BUTTON_STYLE = 0x90120  # `Button::init@00524e60`, no `0x4000`
STYLE, FLAGS, ID, ID_STRING, PARENT, DEFAULT_FOCUS = 0x4, 0x8, 0xC, 0x10, 0x74, 0x7C
# `Window::init@00a52f70`'s last write: the window is created. `Window::show`
# shows only a created window.
CREATED = 4
CHILDREN_COUNT, CHILDREN_LIST = 0x9C + 0x4, 0x9C + 0x10
END_GAME_WIN_SIZE = 0x4C4  # `types.txt`, `struct EndGameWin`
WINDOW_GLOBALS = (0xE33000, 0x1000)  # `window.obj`'s statics: modal, focus, the stack, the captures
# (letter, `BUTTON` name, `int_str_array` offsets `EndGameWin::on_button_clicked` compares).
BUTTONS = (("x", "examine_map", (0x72B0,)), ("s", "achievements", (0x729C,)),
           ("p", "view_playback", (0xCF30,)), ("q", "quit", (0x57E4, 0xD098)))
STUBS = {
    0x5388D0: ("flush_input", 0, 0),
    0xA502E0: ("Window::update_cursor", 0, 0),
    0x83AC70: ("EndGameWin::on_button_clicked", 1, 0),
    0x97F770: ("SoundGlobal::play", 1, 0),
    0x83F1B0: ("HelpBoxWin::on_button_move", 1, 0),  # the tip's text
    0x5382E0: ("Time::stop", 0, 0),  # the button's repeat timer, the host's
    0x538110: ("Time::init", 5, 0),
    0x538190: ("Time::pulse", 0, 0),
    0x538250: ("Time::pulse", 0, 0),
    0x7C1930: ("Popup::on_modal_begin", 0, 0),
    0x7C13F0: ("Popup::on_modal_end", 0, 0),
    0x7CC210: ("Console::on_key_down", 1, 1),
    0x7CCF60: ("Console::on_key_click", 2, 1),
}
POPUP_SIZE = 0x1900  # past every `Window` field poked, `popup`'s own
CONSOLE_WIN_SIZE = 0x554  # `types.txt`, `struct ConsoleWin`
SYMBOLS = {
    "key_capture": "?key_capture@Window@@2PAV1@A",
    "modal": "?modal@Window@@2PAV1@A",
    "modal_count": "?modal_count@Window@@2HA",
    "focus": "?focus@Window@@2PAV1@A",
    "mouse_capture": "?mouse_capture@Window@@2PAV1@A",
    "current_popup": "?current_popup@BasePop@@2PAV1@A",
    "end_game_win": "?end_game_win@@3VEndGameWin@@A",
    "console_win": "?console_win@MiscAccess@@2PAVConsoleWin@@A",
    "popup": "?popup@@3VPopup@@A",
    "int_str_array": "?int_str_array@@3PAVStringTable@@A",
}
# (name, virtual key, character or 0).
KEYS = {"space": (0x20, 0x20), "enter": (0x0D, 0x0D), "escape": (0x1B, 0x1B), "a": (0x41, 0x61),
        "f1": (0x70, 0), "tab": (0x09, 0x09), "shift_tab": (0x10009, 0x09),
        "tilde": (0xC0, 0x60),
        "shift_space": (0x10020, 0x20), "ctrl_space": (0x20020, 0x20), "alt_space": (0x40020, 0x20),
        "ctrl_tab": (0x20009, 0x09), "alt_tab": (0x40009, 0x09), "ctrl_shift_tab": (0x30009, 0x09),
        "shift_enter": (0x1000D, 0x0D), "ctrl_enter": (0x2000D, 0x0D), "alt_enter": (0x4000D, 0x0D),
        "shift_escape": (0x1001B, 0x1B), "ctrl_escape": (0x2001B, 0x1B), "alt_escape": (0x4001B, 0x1B)}
SEQUENCES = ("space", "enter", "escape", "a", "f1 space", "a space", "tab space", "tab tab space",
             "tab tab tab space", "tab tab tab tab space", "shift_tab space", "shift_tab shift_tab space",
             "tab shift_tab space", "tab enter", "tab escape")
WHOLE_KEYS = ("shift_space space", "ctrl_space space", "alt_space space", "ctrl_tab space", "alt_tab space",
              "ctrl_shift_tab space", "tab ctrl_tab space", "shift_enter space", "ctrl_enter space",
              "alt_enter space", "shift_escape space", "ctrl_escape space", "alt_escape space")
# The console's line open at the opening: the first key is the console's.
CONSOLE_KEYS = ("escape space", "escape tab space", "escape shift_tab space", "escape shift_space",
                "escape ctrl_tab space", "escape enter", "escape escape", "tilde space", "f1 escape space",
                "escape f1 tab tab space")
ON_L_DOWN, ON_L_UP, ON_R_DOWN, ON_R_UP, ON_MOVE = 0x549600, 0x549730, 0x5498F0, 0x549970, 0x549540
# A step's handler, and whether it takes the double click's flag first.
MOUSE_ENTRY = {"L+": (ON_L_DOWN, 1), "L-": (ON_L_UP, 0), "R+": (ON_R_DOWN, 1), "R-": (ON_R_UP, 0), "~": (ON_MOVE, 0)}
# Off the map's edge, on the window above its buttons, and each button's middle.
POINTS = {"o": (20, 20), "w": (110, 110), **{c: (225, 284 + 35 * i) for i, (c, _, _) in enumerate(BUTTONS)}}
# `RectTemplate<short>`: x0, x1, y0, y1.
RECT_CLIENT, RECT_NONCLIENT, ORDER = 0x126, 0x12E, 0x80
MOUSE = ("L+x L-x", "L+q L-q", "L+p L-p", "L+x L-o", "L+x ~o L-o", "L+x ~w L-w", "L+x ~o ~x L-x", "L+x ~q L-q",
         "L+x L-q", "L+w L-x", "L+w ~x L-x", "L+o ~x L-x", "L+x R+o R-o L-x", "L+s L-s", "~x L-x")
# The question's steps: `?` opens it, `!` shuts it, `k` is a point on it.
QUESTION = ("? L+x L-x", "? L+q L-q", "? L+p L-p", "? L+k L-x", "L+x ? L-x", "L+x ? L-k", "? L+x ! L-x", "? L+k ! L-x",
            "L+x ? ! L-x", "L+x ? L-x ! L+o L-x", "L+x ? L-x ! L+x L-x", "? L+x L-x ! L+x L-x", "? L+q L-q ! L+q L-q")
POINTS["k"] = (800, 750)
# (Game Stats enabled, View Playback enabled): `record_games` off, on, and
# Game Stats off under `semaphore[2] & 0x88`.
ENABLED = ((1, 0), (1, 1), (0, 0))
BUTTONS_AT = 0x7E10_0000


def symbols(install):
    want, out = {v: k for k, v in SYMBOLS.items()}, {}
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        parts = line.split()
        if len(parts) >= 3 and parts[1] in want:
            out[want[parts[1]]] = int(parts[2], 16)
    missing = set(SYMBOLS) - set(out)
    if missing:
        sys.exit(f"end_focus.py: {sorted(missing)} not in the map")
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
    uc.mem_map(0, 0x1000)  # the SEH chain's `fs:0` (`hooks.py`)
    uc.mem_map(BUTTONS_AT, 0x2000)

    def page_in(a, n=4):
        for p in range(a & ~0xFFF, a + n, 0x1000):
            try:
                uc.mem_read(p, 1)
            except Exception:
                if not m._on_unmapped(uc, 0, p, 1, 0, None):
                    sys.exit(f"end_focus.py: {p:08x} is not in the packet")

    def u32(a):
        page_in(a)
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def w32(a, v):
        page_in(a)
        uc.mem_write(a, struct.pack("<I", v & 0xFFFFFFFF))

    end = g["end_game_win"]
    page_in(end, END_GAME_WIN_SIZE)
    page_in(*WINDOW_GLOBALS)
    held = [(a, n, bytes(uc.mem_read(a, n))) for a, n in ((end, END_GAME_WIN_SIZE), WINDOW_GLOBALS)]
    found = {k: u32(g[k]) for k in ("focus", "modal", "modal_count", "mouse_capture", "key_capture")}
    found["default_focus"] = u32(end + DEFAULT_FOCUS)
    found["parent"] = u32(end + PARENT)
    found["children"] = u32(end + CHILDREN_COUNT)
    if found["parent"]:
        sys.exit("end_focus.py: the end window has a parent; the rows assume a top-level window")
    strings = u32(u32(g["int_str_array"]) + 0x10)
    buttons = [BUTTONS_AT + i * BUTTON_SIZE for i in range(len(BUTTONS))]
    list_at = BUTTONS_AT + 0x1000
    letter = {0: "-", end: "e"}
    arm_of = {}
    for (code, _, offsets), b in zip(BUTTONS, buttons):
        letter[b] = code
        arm_of[b + ID_STRING] = code
        for o in offsets:
            arm_of[strings + o] = code

    # `MapVirtualKeyW(vk, 2)`, stdcall: the row's character from a cell.
    cell, stub = SCRATCH + 0x400, SCRATCH + 0x410
    uc.mem_write(stub, bytes([0xA1]) + struct.pack("<I", cell) + bytes([0xC2, 0x08, 0x00]))
    w32(MAP_VIRTUAL_KEY, stub)

    # `timeGetTime`, the import `Button::on_up@00525330` calls at 0x52537c
    # (and `on_mouse_move`): answered 1000. A zeroed `timing` never sleeps.
    page_in(0x525000, 0x1000)
    uc.mem_write(stub + 0x10, bytes([0xB8]) + struct.pack("<I", 1000) + bytes([0xC3]))
    w32(struct.unpack("<I", uc.mem_read(0x52537E, 4))[0], stub + 0x10)

    # `memmove`, the import `Window::bring_to_top` moves its parent's
    # children with (the call before 0xa4f8a0).
    def on_move(uc, _a, _s, _):
        dst, src, n = struct.unpack("<3I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 12))
        uc.mem_write(dst, bytes(uc.mem_read(src, n)))

    page_in(0xA4F000, 0x1000)
    uc.mem_write(stub + 0x20, bytes([0xC3]))
    uc.hook_add(UC_HOOK_CODE, on_move, begin=stub + 0x20, end=stub + 0x20)
    w32(struct.unpack("<I", uc.mem_read(0xA4F89C, 4))[0], stub + 0x20)

    console = u32(g["console_win"])
    if not console or u32(console + PARENT):
        sys.exit("end_focus.py: the packet has no top-level console window")
    page_in(console, CONSOLE_WIN_SIZE)
    held.append((console, CONSOLE_WIN_SIZE, bytes(uc.mem_read(console, CONSOLE_WIN_SIZE))))
    letter[console] = "c"
    popup = g["popup"]
    page_in(popup, POPUP_SIZE)
    held.append((popup, POPUP_SIZE, bytes(uc.mem_read(popup, POPUP_SIZE))))
    letter[popup] = "k"

    calls, arms = [], []

    def on_code(uc, address, size, _):
        name, nargs, answer = STUBS[address]
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret = struct.unpack("<I", uc.mem_read(esp, 4))[0]
        args = struct.unpack(f"<{nargs}I", uc.mem_read(esp + 4, 4 * nargs)) if nargs else ()
        if name == "EndGameWin::on_button_clicked":
            arm = arm_of.get(args[0], "?")
            arms.append(arm)
            calls.append(f"{name}({arm})")
        elif name not in ("SoundGlobal::play", "Time::stop", "Time::init", "Time::pulse", "HelpBoxWin::on_button_move"):
            calls.append(name)
        uc.reg_write(UC_X86_REG_EAX, answer)
        uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * nargs)
        uc.reg_write(UC_X86_REG_EIP, ret)

    for a in STUBS:
        uc.hook_add(UC_HOOK_CODE, on_code, begin=a, end=a)

    def run(entry, args, ecx, row):
        try:
            return m.call(entry, args, ecx=ecx, max_insns=400_000)
        except RuntimeError as e:
            eip = uc.reg_read(UC_X86_REG_EIP)
            sys.exit(f"end_focus.py: {row}: {e} at eip {eip:08x}; calls {calls}; stack {uc.mem_read(uc.reg_read(UC_X86_REG_ESP), 32).hex(" ", 4)}")

    def focus():
        return letter.get(u32(g["focus"]), "?")

    def opened(stats, playback, by_console):
        for a, n, data in held:
            uc.mem_write(a, data)
        uc.mem_write(BUTTONS_AT, bytes(0x2000))
        for (code, _, _), b in zip(BUTTONS, buttons):
            enabled = {"s": stats, "p": playback}.get(code, 1)
            w32(b, BUTTON_VFTABLE)
            w32(b + STYLE, BUTTON_STYLE)
            w32(b + FLAGS, CREATED | 1 | (0 if enabled else 8))
            w32(b + PARENT, end)
        for i, b in enumerate(buttons):
            w32(list_at + 4 * i, b)
        w32(end + CHILDREN_COUNT, len(buttons))
        w32(end + CHILDREN_LIST, list_at)
        w32(end + FLAGS, CREATED)
        w32(g["modal"], 0)
        w32(g["modal_count"], 0)
        w32(g["key_capture"], console if by_console else 0)
        if by_console:
            w32(console + FLAGS, (u32(console + FLAGS) & ~0x19) | 1)
        w32(g["current_popup"], 0)
        w32(end + ORDER + 0x4, len(buttons))
        w32(end + ORDER + 0x10, list_at)
        for w, r in [(end, (100, 348, 100, 408))] + [
                (b, (0, 250, 168 + 35 * i, 200 + 35 * i)) for i, b in enumerate(buttons)]:
            # `Window::screen_to_client@00a539c0` takes off both origins: the
            # border's is 0, and the window's own is in its parent.
            uc.mem_write(w + RECT_NONCLIENT, bytes(8))
            uc.mem_write(w + RECT_CLIENT, struct.pack("<4h", *r))
        for field in (CHILDREN_COUNT, CHILDREN_LIST, PARENT, DEFAULT_FOCUS):
            w32(popup + field, 0)
        w32(popup + FLAGS, CREATED)
        uc.mem_write(popup + RECT_NONCLIENT, bytes(8))
        uc.mem_write(popup + RECT_CLIENT, struct.pack("<4h", 700, 900, 700, 800))
        calls.clear()
        arms.clear()

    lines, pin, whole = [], [], []
    sets = [(ENABLED, 0, SEQUENCES, pin), (((1, 1),), 0, WHOLE_KEYS, whole), (((1, 1),), 1, CONSOLE_KEYS, whole)]
    rows = [(s, p, held_by, seq, to) for sets_, held_by, seqs, to in sets for s, p in sets_ for seq in seqs]
    for stats, playback, by_console, seq, to in rows:
        row = f"{stats}/{playback}/{by_console}/{seq}"
        opened(stats, playback, by_console)
        # `set_modal(2, std::function<int()>{}, 0)`: the function's 0x28
        # bytes by value, empty (its `_Impl` at +0x24 is 0).
        run(SET_MODAL, (2,) + (0,) * 10 + (0,), end, row)
        trail = [focus()]
        for key in seq.split():
            vk, ch = KEYS[key]
            w32(cell, ch)
            first = run(GET_KEY_WINDOW, (), 0, row)
            if first:
                run(ON_KEY, (vk, 1), first, row)
            if ch:
                second = run(GET_KEY_WINDOW, (), 0, row)
                if second:
                    run(ON_CHAR, (ch,), second, row)
            trail.append(focus())
            if arms:
                break
        arm = "".join(arms) or "0"
        lines.append("\t".join([str(stats), str(playback), str(by_console), seq, "".join(trail), arm,
                                " ".join(calls) or "-"]))
        to.append("".join(trail) + "=" + arm)
    # The mouse's chains, each on the window opened anew.
    mouse, question = [], []
    for chain, to in [(c, mouse) for c in MOUSE] + [(c, question) for c in QUESTION]:
        opened(1, 1, 0)
        run(SET_MODAL, (2,) + (0,) * 10 + (0,), end, chain)
        got = []
        for step in chain.split():
            arms.clear()
            if step == "?":
                run(SET_MODAL, (2,) + (0,) * 10 + (0,), popup, chain)
                if u32(g["modal"]) != popup:
                    sys.exit(f"end_focus.py: {chain}: the question is not modal")
                continue
            if step == "!":
                run(RELEASE_MODAL, (), popup, chain)
                w32(popup + FLAGS, CREATED)
                if u32(g["modal"]) != end:
                    sys.exit(f"end_focus.py: {chain}: the end window is not modal again")
                continue
            x, y = POINTS[step[-1]]
            entry, state = MOUSE_ENTRY[step[:-1]]
            run(entry, (0, x, y) if state else (x, y), 0, chain)
            got.append("".join(arms) or "0")
        to.append("".join(got))
        lines.append("\t".join(["1", "1", "0", chain, "-", "".join(got), " ".join(calls) or "-"]))
    for a, n, data in held:
        uc.mem_write(a, data)
    with open(out, "w") as f:
        f.write("stats\tplayback\tconsole\tkeys\tfocus\tarm\tcalls\n" + "\n".join(lines) + "\n")
    print("found: " + " ".join(f"{k} {v:#x}" for k, v in found.items()))
    print(f"{len(lines)} rows -> {out}")
    print(" ".join(pin))
    print(" ".join(whole))
    print(" ".join(mouse))
    print(" ; ".join(f"{c}={a}" for c, a in zip(QUESTION, question)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
