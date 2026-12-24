#!/usr/bin/env python3
"""A building's queue and garrison as the original lays them: its own two functions run on a packet (item 5596, CLIENT_INPUT §140).

    uv run --locked --project tools/emu python tools/recomp/panel_buttons.py <install> <out.tsv> <frame-snapshot.bin>...

`IFaceSelected::update_visibility@008277c0` runs with the selected building's queue poked to each of `QUEUES`, and
`IFaceGarrison::update_visibility@00806170` with its chain of units inside poked to each of `INSIDES`, the packet's own
selection standing. A row a button shown after it, by its parent's rectangle:

    run opened window case | id left top right bottom type t who o number small done takes live

`case` is the queue's types (`university`, `wraps`, `infinite` and `blink` poke the type, the line, the bit and the clock), or `<count>x<types>/<fold>` for the garrison, `fold` the profile's `prefs & 0x20000`. `takes` whether the hit test gives the button its centre (a poked garrison's
is a copy the window never drew, and is 0). The
packet's own state is the case `held`. Answered, never run: `Window::show` and `hide` (the shown bit alone), the texts
and fonts of the progress line, and a pool button's own surface. Each poked case is asked the
rule of §140, and one that parts from it, or a function that did not return, is printed and the exit is 1.
"""
import multiprocessing
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mouse_capture as mc  # noqa: E402
import step4  # noqa: E402
from panels import LOCAL_PACKAGE_AT  # noqa: E402
from resource_budget import fanout  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP  # noqa: E402

SELECTED, GARRISON, OPENED, PREFS = 0x8277C0, 0x806170, 0x470, 0x34
CONSOLE_WHO, CLICKED = 0x298, 0x805F30
CLONE, ROOM, BUTTON_SIZE = 0x800, 0x200000, 0x3C8
WINDOW_FLAGS, DISABLED = 8, 8  # `Window::set_enabled@00a54110`
BUTTON = "IFaceButton"
CITIZEN, UNIVERSITY, GRAPHIC_TICK, UNIT = 0x32, 0x1A4, 0x844, 3
QUEUES = [(), (50,), (50, 50), (50, 60), (50, 50, 50), (50, 60, 60, 50), tuple(range(50, 61)), tuple(range(50, 62)),
          (50,) + (60,) * 12, (50,) + (60, 61) * 6, (50, 60, 60, 50, 50, 50, 60),
          "university 52,52,52", "university 52,52,60,60", "university 52", "wraps 50,60,60", "wraps 50,60,60,60,50,60,61",
          "infinite 50", "infinite,blink 50"]
INSIDES = [(n, kinds, fold) for n, kinds in ((1, 1), (19, 1), (90, 3), (91, 1), (91, 3), (200, 20), (361, 3))
           for fold in (0, 1)]
ALLIED, PRESSED, WATCHING = 3, 7, 0x40  # `WATCHING`: the semaphore's bit that shows any leader's garrison
# Item 5619: every `ALLIED`th unit another slot's, the console the building's or the third slot; and a window as narrow as another
# screen makes it, 42 wide the open one at 1024.
WIDTHS = (42, 100, 613)
INSIDES += [(*c, seat, 0) for c in ((7, 1, 0), (91, 3, 1), (91, 3, 0)) for seat in ("ally", "other", "third")]
INSIDES += [(*c, "own", w) for c in ((1, 1, 0), (5, 1, 0), (11, 1, 1), (4, 2, 1), (19, 3, 1)) for w in WIDTHS]
SYMBOLS = {
    "objects": "?objects@@3VObjects@@A", "iface": "?iface_current@MiscAccess@@2PAVIFaceMainBase@@A",
    "game": "?gamec@GameAccessConst@@2ABVGame@@B", "types": "?types@@3VTypes@@A", "profile": "?player_profile@@3UPlayerProfile@@A",
    "units": "?units@@3VUnits@@A", "commands": "?command_manager@@3VCommandManager@@A",
    "taken": "?taken_buttons@IFaceButtonPool@@2V?$Stack@PAVIFaceButton@@@@A",
}


# What no packet holds is the renderer's module: a text's width and height, a font, a window's surface.
TEXT_WIDTH, WRAP_HEIGHT, SET_FONT, RESIZE = 0x50EF70, 0x50E940, 0x50DAB0, 0x51A550
OWN_WIDTH, OWN_HEIGHT = 0x80629C, 0x8062D9  # the garrison's `call [eax+0xd4]`, `call [edx+0xd8]`
GET_BUTTON = 0x7FE870  # `IFaceButtonPool::get_button`, whose new button is the renderer's to make
LINE_FITS, LINE_WRAPS, WRAPPED = 100, 400, 24
RETURNED = "ok"


# The rule (CLIENT_INPUT §140), by the bar's state: the queue's places and the garrison's window.
PLACES = {1: [(136, 36, 197, 75)] + [(136 + 31 * (i % 5), 92 + 33 * (i // 5), 166 + 31 * (i % 5), 124 + 33 * (i // 5))
                                     for i in range(10)],
          0: [(38, 125, 99, 164)] + [(258 + 33 * i, 130, 288 + 33 * i, 162) for i in range(10)]}
INSIDE_SIZE = {1: (938, 161), 0: (613, 161)}  # at 1920 wide, off both packets' picture


def queue_rule(case, opened):
    """(slot, rectangle, type, number) a button, the progress button first."""
    words, _, types = case.rpartition(" ")
    types = [int(t) for t in types.split(",") if t.isdigit()]
    if not types:
        return []
    university, wraps = "university" in words, "wraps" in words and opened
    first = 1
    while university and first < len(types) and types[first] == types[0]:
        first += 1
    at, most = (6, 6) if wraps else (1, 11)
    out = [[0, *PLACES[opened][0], types[0], first if first > 1 else 0]]
    for i in range(first, len(types)):
        if i > first and types[i] == out[-1][5] and (len(types) > most or university):
            out[-1][6] = max(out[-1][6], 1) + 1
        elif at > 10:
            break
        else:
            out.append([i, *PLACES[opened][at], types[i], 0])
            at += 1
    return [tuple(b) for b in out]


def garrison_rule(case, opened):
    """(rectangle, unit or -1, type or -1, number, small, owner's step, live) a button, in the chain's order or the owners' types'."""
    n, kinds, fold, seat, wide = (*case.split("/"), "own", "0")[:5] if case.count("/") == 2 else case.split("/")
    n, kinds, fold, wide = int(n), int(kinds), int(fold), int(wide)
    cols, rows, by = max(1, ((wide or INSIDE_SIZE[opened][0]) + 4) // 52), (INSIDE_SIZE[opened][1] + 4) // 32, 1
    while by * by * cols * rows < n:
        by += 1
    chain = [(int(seat != "own" and i % ALLIED == 0), i % kinds) for i in range(n)]
    types = sorted(set(chain))
    folds = by > 1 and fold and 1 < len(types) <= cols * rows
    live = {"own": (1, 1), "ally": (1, 1), "other": (0, 1), "third": (0, 0)}[seat]
    w, h, gap = (50, 30, 2) if folds else (50 // by, 30 // by, 2 // by)
    cols, rows = (cols, rows) if folds else (cols * by, rows * by)
    out = []
    for i, (step, kind) in enumerate(types if folds else chain):
        c, r = divmod(i, rows) if folds else divmod(i, cols)[::-1]
        if not opened:
            c, r = cols - 1 - c, rows - 1 - r
        x, y = c * (w + gap), r * (h + gap)
        last = (-1, CITIZEN + kind, chain.count((step, kind)), 0) if folds else (1000 + i, -1, 0, int(by > 1))
        out.append((x, y, x + w, y + h, *last, step, live[step]))
    return out


def parts(opened, window, case, rows):
    if case == "held":
        return False
    if window == "queue":
        return sorted((r[0], *r[1:5], r[6], r[9]) for r in rows if r[5] == UNIT) != sorted(queue_rule(case, opened))
    steps = {who: i for i, who in enumerate(sorted({r[7] for r in rows}))}
    if "/" in case and case.split("/")[3:4] not in ([], ["own"]):
        assert len(steps) == 2, steps
    return [(*r[1:5], r[8], r[6], r[9], r[10], steps[r[7]], r[13]) for r in rows] != garrison_rule(case, opened)


def symbol(install, name):
    for line in open(os.path.join(install, "sbl", "rise_z.map"), encoding="latin-1"):
        p = line.split()
        if len(p) > 2 and p[1] == name:
            return int(p[2], 16)
    raise KeyError(name)


def windows(rig, cls):
    """Every live window of a class: a word that is its vtable, on four."""
    want = struct.pack("<I", next(a for a, n in rig.names.items() if n == cls))
    out = []
    for lo, hi, _ in list(rig.uc.mem_regions()):
        data, i = bytes(rig.uc.mem_read(lo, hi - lo + 1)), -1
        while (i := data.find(want, i + 1)) >= 0:
            if (lo + i) % 4 == 0 and not 0x401000 <= lo + i < 0xB00000:
                out.append(lo + i)
    return out


def row(rig, b):
    left, right, top, bottom = struct.unpack("<4h", rig.uc.mem_read(b + mc.RECT_CLIENT, 8))
    kind, done = struct.unpack("<i4xf", rig.uc.mem_read(b + 0x32C, 12))
    number, _, small = struct.unpack("<hbb", rig.uc.mem_read(b + 0x3BE, 4))
    at, up = [(left + right) // 2, (top + bottom) // 2], rig.u32(b + mc.PARENT)
    while up:
        dx, _, dy, _ = struct.unpack("<4h", rig.uc.mem_read(up + mc.RECT_CLIENT, 8))
        at, up = [at[0] + dx, at[1] + dy], rig.u32(up + mc.PARENT)
    ident = rig.i32(b + mc.WINDOW_ID)
    return (ident if 0 <= ident < 99 else "-", left, top, right, bottom, kind, rig.i32(b + 0x370),
            rig.i32(b + 0x360), rig.i32(b + 0x35C), number, small, round(done, 4), int(rig.hit(*at) == b),
            int(not rig.u32(b + WINDOW_FLAGS) & DISABLED))


class Panel:
    def __init__(self, install, packet):
        self.rig = rig = mc.Rig(install, packet)
        self.g = {k: symbol(install, n) for k, n in SYMBOLS.items()}
        self.selected, self.garrison = (windows(rig, c)[0] for c in ("IFaceSelected", "IFaceGarrison"))
        self.buttons = windows(rig, BUTTON)
        self.opened = rig.uc.mem_read(rig.u32(self.g["iface"]) + OPENED, 1)[0]
        self.o, self.who = rig.i32(self.selected + 0x47C), rig.i32(self.selected + 0x480)
        self.types = rig.u32(self.g["types"] + 0x14)
        for k in ("mouse_capture", "nc_mouse_capture", "internal_capture", "nc_internal_capture"):
            rig.w32(mc.GLOBALS[k], 0)
        self.line, self.made, self.wide = LINE_FITS, 0, 0
        self.blank = bytes(rig.uc.mem_read(self.buttons[0], BUTTON_SIZE))
        self.answer(TEXT_WIDTH, 2, lambda ecx, args: self.line)
        self.answer(WRAP_HEIGHT, 4, lambda ecx, args: WRAPPED)
        self.answer(SET_FONT, 3, lambda ecx, args: 0)
        self.answer(RESIZE, 4, self.resize)
        self.answer(GET_BUTTON, 0, self.button)
        self.answer(OWN_WIDTH, None, lambda ecx, args: self.surface(ecx, 0))
        self.answer(OWN_HEIGHT, None, lambda ecx, args: self.surface(ecx, 2))
        rig.undo.clear()
        ends = sorted((lo, hi) for lo, hi, _ in rig.uc.mem_regions())
        gaps = ((hi + 0x10000) & ~0xFFFF for (_, hi), (lo, _) in zip(ends, ends[1:]) if lo - hi > 2 * ROOM)
        self.clones = next(gaps)
        rig.uc.mem_map(self.clones, ROOM)

    def answer(self, at, args, value):
        """`at` answered: a function that pops `args`, or with None a six-byte call, stepped over."""
        def on(uc, *_):
            esp = uc.reg_read(UC_X86_REG_ESP)
            given = [self.rig.i32(esp + 4 + 4 * i) for i in range(args or 0)]
            uc.reg_write(UC_X86_REG_EAX, value(uc.reg_read(UC_X86_REG_ECX), given) & 0xFFFFFFFF)
            uc.reg_write(UC_X86_REG_EIP, at + 6 if args is None else self.rig.u32(esp))
            if args is not None:
                uc.reg_write(UC_X86_REG_ESP, esp + 4 + 4 * args)
        self.rig.uc.hook_add(UC_HOOK_CODE, on, begin=at, end=at)

    def button(self, _ecx, _args):
        """A copy of one of the pool's own, no window's child, its last use's figures kept until the function writes them."""
        at = self.clones + ROOM // 2 + BUTTON_SIZE * self.made
        self.made += 1
        self.rig.uc.mem_write(at, self.blank)
        self.rig.w32(at + mc.PARENT, self.rig.console)
        self.buttons.append(at)
        return at

    def surface(self, picture, axis):
        if axis == 0 and self.wide:
            return self.wide
        near, far = struct.unpack_from("<2h", self.rig.uc.mem_read(picture + mc.PICTURE_OWN, 8), 2 * axis)
        return far - near

    def resize(self, window, size):
        left, _, top, _ = struct.unpack("<4h", self.rig.uc.mem_read(window + mc.RECT_CLIENT, 8))
        self.rig.uc.mem_write(window + mc.RECT_CLIENT, struct.pack("<4h", left, left + size[0], top, top + size[1]))
        return 0

    def object(self, o):
        return self.rig.u32(self.rig.u32(self.g["objects"] + 0x14 + self.who * 0x1C) + 4 * o)

    def queue(self, case):
        """The types, or after a space: the building's type, the line's width, the infinite bit and the clock poked."""
        words, _, types = case.rpartition(" ") if isinstance(case, str) else ("", "", ",".join(map(str, case)))
        types = [int(t) for t in types.split(",") if t]
        at, items = self.object(self.o), step4.FRAME_STACK + 0x400
        self.rig.uc.mem_write(items, b"".join(struct.pack("<ih14x", 600, t) for t in types) or bytes(20))
        self.rig.uc.mem_write(at + 0x82, bytes([len(types)]))
        self.rig.w32(at + 0x88, len(types))
        self.rig.w32(at + 0x8C, items)
        if "university" in words:
            self.rig.w32(at + 0x18, self.rig.u32(self.types + 4 * UNIVERSITY))
        if "wraps" in words:
            self.line = LINE_WRAPS
        tick = self.rig.u32(self.g["game"]) + GRAPHIC_TICK
        self.rig.w32(tick, self.rig.u32(tick) & ~8 | (8 if "blink" in words else 0))
        bits = self.rig.u32(at + 0x60) & ~0x40
        self.rig.w32(at + 0x60, bits | (0x40 if "infinite" in words else 0))

    def inside(self, count, kinds, fold, seat="own", wide=0):
        """A chain of the slot's own units, clones of its first live one, each with its type poked; with a `seat` not
        `own` every `ALLIED`th is the next slot's, and the console's `who` is the building's, that slot or the one after."""
        self.wide = wide
        rig, prefs, first = self.rig, self.g["profile"] + PREFS, self.object(self.o)
        rig.w32(prefs, rig.u32(prefs) & ~0x20000 | (0x20000 if fold else 0))
        at = next(a for a in map(self.object, range(1, 200)) if a and rig.u32(rig.u32(a + 0x18) + 4) < 0x192)
        unit = bytes(rig.uc.mem_read(at, CLONE))
        whose = [self.who + (seat != "own" and i % ALLIED == 0) for i in range(count)] + [self.who]
        if seat in ("other", "third"):
            rig.w32(rig.console + CONSOLE_WHO, self.who + (1 if seat == "other" else 2))
            game = rig.u32(self.g["game"]) + mc.SEMAPHORE
            rig.w32(game, rig.u32(game) | WATCHING)
        names = [1000 + i for i in range(count)] + [-1]
        rig.uc.mem_write(first + 0x28, struct.pack("<h", names[0]) )
        rig.uc.mem_write(first + 0x3E, bytes([whose[0]]))
        for i in range(count):
            clone = self.clones + i * CLONE
            rig.uc.mem_write(clone, unit)
            rig.w32(clone + 0x18, rig.u32(self.types + 4 * (CITIZEN + i % kinds)))
            rig.uc.mem_write(clone + 0x28, struct.pack("<h", names[i + 1]))
            rig.uc.mem_write(clone + 0x3E, bytes([whose[i + 1]]))
            rig.uc.mem_write(clone + 9, bytes([whose[i]]))
            rig.uc.mem_write(clone + 0xA, struct.pack("<h", names[i]))
            rig.uc.mem_write(clone + 0x82, struct.pack("<h", self.o))
            rig.uc.mem_write(clone + 0xB4, bytes([self.who]))
            for lists in (self.g["objects"] + 0x14, self.g["units"] + 0x10):
                rig.w32(rig.u32(lists + whose[i] * 0x1C) + 4 * names[i], clone)

    def shown(self, entry, window):
        stop = RETURNED
        try:
            self.rig.m.call(entry, (), ecx=window, max_insns=2_000_000)
        except RuntimeError as e:
            stop = str(e)
        flag = lambda b: self.rig.uc.mem_read(b + mc.BUTTON_FLAGS, 1)[0] & 1 and self.rig.u32(b + mc.PARENT) == window  # noqa: E731
        pool, _, n, _ = struct.unpack("<4I", self.rig.uc.mem_read(self.g["taken"], 16))
        taken = struct.unpack(f"<{n}I", self.rig.uc.mem_read(pool, 4 * n))
        self.laid = [b for b in dict.fromkeys((*self.buttons, *taken)) if flag(b)]
        return [row(self.rig, b) for b in self.laid], stop

    def click(self, button):
        """What the garrison's own handler puts in the package for a left click on `button`, as hex."""
        rig, package = self.rig, self.g["commands"] + LOCAL_PACKAGE_AT
        rig.uc.mem_write(package + 0x10, bytes(2))
        semaphore = rig.u32(self.g["game"]) + mc.SEMAPHORE
        rig.w32(semaphore, rig.u32(semaphore) & ~(0x814 | WATCHING))
        try:
            rig.m.call(CLICKED, (button,), ecx=self.garrison, max_insns=2_000_000)
        except RuntimeError as e:
            return str(e)[:60].replace("\t", " ")
        n = struct.unpack("<h", rig.uc.mem_read(package + 0x10, 2))[0]
        return bytes(rig.uc.mem_read(package + 0x12, n)).hex() or "-"


def one(job):
    """`case_of`, an error as its text: `UcError` does not pickle, and a pool waits for ever on one that does not."""
    try:
        return case_of(job)
    except Exception as e:
        return job[1].split(os.sep)[-3], "?", job[2], str(job[3]), f"{type(e).__name__}: {e}", []


def case_of(job):
    """One case on a machine of its own: the packet loads in three seconds, and no case waits on another."""
    install, path, window, case = job
    p = Panel(install, path)
    head = (path.split(os.sep)[-3], p.opened, window)
    if case is not None and p.o < 2000:
        return None
    if window == "queue":
        if case is not None:
            p.queue(case)
        rows, stop = p.shown(SELECTED, p.selected)
        name = "held" if case is None else case if isinstance(case, str) else ",".join(map(str, case)) or "-"
    else:
        if case is not None:
            p.inside(*case)
        rows, stop = p.shown(GARRISON, p.garrison)
        name = "held" if case is None else "/".join(map(str, case))
        if case and case[0] == PRESSED:
            rows = [(*r, p.click(b)) for r, b in zip(rows, p.laid)]
    return *head, name, stop, rows


def main(install, out, *packets):
    jobs = [(install, p, w, c) for p in packets for w, cases in (("queue", QUEUES), ("garrison", INSIDES)) for c in [None, *cases]]
    asked = bad = 0
    with fanout(min(8, len(jobs)), label="panel_buttons") as width, multiprocessing.Pool(width) as pool, open(out, "w") as f:
        for r in pool.imap(one, jobs):
            if r is None:
                continue
            run, opened, window, case, stop, rows = r
            asked += case != "held"
            if stop != RETURNED or parts(opened, window, case, rows):
                bad += 1
                print(run, window, case, stop, "parts from the rule", flush=True)
            for r in rows or [("none",)]:
                print(run, opened, window, case, *r, sep="\t", file=f, flush=True)
    print(f"{asked} cases poked, {bad} bad -> {out}")
    return 1 if bad or not asked else 0


if __name__ == "__main__":
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
