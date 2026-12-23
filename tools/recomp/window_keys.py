#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""Generate the P21/P32 reference from run1164 map 7. See CLIENT_INPUT §113.7.

    RON_INSTALL=<install> RON_KEY_CASES=<new.inputs> zsh tools/check.sh test --release -p client --bin client packet_key_stimuli
    uv run --locked --project tools/emu python tools/recomp/window_keys.py <install> <frame-snapshot.bin> <new.inputs> <new.tsv>

Run the two images separately. Run the DLL to the
handler's virtual call. Pass that argument to the executable's handler
in a restored packet, with GetKeyState answered by Rig. Trace the first
visit to each site, even if a later allocator or host call stops the run.
One row per press, including the character for the console when present. The columns are tab separated:

    state stimulus raw whole entry arm exec selection buildings xy zoom pan
    package panel capture stop trace

Entry -2 means no exec_keymap call, -1 its unbound argument. Positions,
selection and package belong to the packet. Keep both files out of git.
"""
import os
import struct
import sys

from collections import Counter

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_ECX
import recall_keys as rk
import key_window as kw
from callfn import Image, Machine, STACK_BASE, SENTINEL
from panel_keys import EXEC, PANEL, NUM, MODE, SPOT, OPT, POPUP_INIT
from console_keys import CHEAT_KEYS, IS_FORMAT


def word(x):
    return struct.pack("<I", x & 0xffffffff)


def arguments(uc, n):
    return struct.unpack(f"<{n}i", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4 * n))


def fold(install):
    """Run WM_KEYDOWN and WM_SYSKEYDOWN to the handler vslot. No GUI."""
    machine = Machine(Image(os.path.join(install, "d3dgl.dll")))
    u = machine.uc
    u.mem_map(0, 4096)
    obj = STACK_BASE
    u.mem_write(0x100f896c, word(0))  # no pending UI initialization
    u.mem_write(0x100fb370, word(obj))
    u.mem_write(obj, word(obj + 16))
    u.mem_write(obj + 28, word(SENTINEL))
    # External message prefilter, and the system-key Tab window activation.
    u.mem_write(0x1004ec50, b"\x31\xc0\xc3")
    u.mem_write(0x100c41c8, word(obj + 64))
    u.mem_write(obj + 64, b"\xc2\x08\x00")
    table = {}
    for msg in (0x100, 0x104):
        for vk in range(256):
            u.mem_write(0, word(-1))
            machine.call(0x100120b0, (0, msg, vk, 1))
            key, down = arguments(u, 2)
            if down != 1 or u.reg_read(UC_X86_REG_ECX) != obj:
                raise ValueError((msg, vk, key, down))
            table[msg, vk] = key
    return table


UNITS = (1, 2, 5, 6, 7, 8, 10)
ON_KEY, ON_CHAR, EXEC_KEYMAP, KEY_TYPE = 0x549450, 0x549510, 0x7c2ce0, 0x6d6ac0


def body(addr, members):
    return [(addr + 0xc, word(len(members))), (addr + 0x18, bytes(8)),
            (addr + 0x49, bytes([int(bool(members and members[0] >= 2000)), 0]))] + [
        (addr + 0x8cc + 2 * i, struct.pack("<h", obj)) for i, obj in enumerate(members)]


US = dict(zip(range(0x30, 0x3a), zip("0123456789", ")!@#$%^&*(")))
US.update(dict(zip(range(0xba, 0xc1), zip(";=,-./`", ":+<_>?~"))))
US.update(dict(zip(range(0xdb, 0xdf), zip("[\\]'", '{|}"'))))
US.update({k: (ch, ch) for k, ch in zip((106, 107, 109, 111), "*+-/")})


def characters(vk, mods):
    """MapVirtualKeyW (unshifted) and the supplied character (§104.5)."""
    if vk in (8, 9, 13, 27, 32):
        return vk, 127 if vk == 8 and "c" in mods else vk
    if 65 <= vk <= 90:
        return vk, vk - 64 if "c" in mods else vk if "s" in mods else vk + 32
    if vk in US:
        normal, shifted = map(ord, US[vk])
        if "c" in mods:
            return normal, normal & 31 if 91 <= normal <= 93 else 0
        return normal, shifted if "s" in mods else normal
    return 0, 0


class Original:
    def __init__(self, install, packet):
        self.fold = fold(install)
        s = self.s = rk.Seat(install, packet, 0)
        self.rig = rk.Rig(s)
        m = s.mem
        self.mine = {o[0]: o for o in rk.objects_of(m, s.g["objects"], 0)}
        self.group = s.groups
        self.hot = m.u32(rk.symbol(install, rk.HOT) + 0x10)
        self.camera = m.u32(rk.symbol(install, rk.CAMERA))
        self.options = opt = m.u32(rk.symbol(install, rk.OPTIONS))
        leaders = m.u32(rk.symbol(install, rk.LEADERS))
        self.leader = leaders
        self.types = m.u32(rk.symbol(install, "?types@@3VTypes@@A") + 0x14)
        self.keymap = rk.symbol(install, "?keymap_options@KeyMap@@2PAY01FA")
        self.globals = g = kw.symbols(install)
        self.console = m.u32(g["console_win"])
        self.scratch = self.rig.step4.FRAME_STACK + 0x100
        # UI, logging, sound and renderer returns follow recall_keys.
        # Window::hide is answered as in key_window. No key handler,
        # lookup, option dispatch or package writer is replaced.
        self.base = s.seat(0) + rk.STUBS + [
            (rk.SOUND_PLAY, rk.SOUND_STUB), (rk.INIT_THREAD_NOTIFY, rk.RET),
            (rk.SELECTION_SOUND, rk.RET), (rk.SOUND_GLOBAL_PLAY, rk.RET4),
            (s.console + rk.DRAGGING, word(0)), (s.console + CHEAT_KEYS, word(0)),
            (opt + NUM, bytes(8)), (s.package + 0x10, bytes(2)),
            (rk.UPDATE_TRANSFORMS, rk.RET), (rk.STRING_NEW, b"\x89\xc8" + rk.RET4),
            (rk.STRING_CLOSE, rk.RET), (rk.symbol(install, rk.LOG_SAY), b"\xc2\x28\x00"),
            (rk.symbol(install, rk.ADD_MESSAGE), b"\xc2\x28\x00"),
            (g["focus"], word(0)), (g["current_popup"], word(0)), (g["modal"], word(0)),
            (kw.MAP_VIRTUAL_KEY, word(self.scratch)), (0xa54780, rk.RET),
        ] + [(addr, word(m.u32(addr) & ~4 | (4 if addr == self.leader else 0)))
             for addr in range(leaders, leaders + 8 * rk.LEADER_SIZE, rk.LEADER_SIZE)]
        trace = {ON_CHAR: ("char", 1), kw.ON_KEY: ("window", 2), rk.ON_KEY_DOWN: ("down", 1), rk.LOOKUP: ("lookup", 3),
                 EXEC_KEYMAP: ("entry", 2), KEY_TYPE: ("type", 2), EXEC: ("exec", 3),
                 0x7d5f50: ("console", 1), 0x7d5fb0: ("click", 2), rk.SOUND_GLOBAL_PLAY: ("sound", 1),
                 0x708c90: ("queue", 2), 0x719d3d: ("gate", 0), 0x708290: ("activate", 2),
                 0x7c2e53: ("shot", 0), 0x7c357c: ("hilite", 0), 0x7c35d6: ("hilite", 0),
                 0x5a3590: ("save", 0), 0x5a3770: ("load", 0), 0x7e9190: ("event", 1),
                 0x843e50: ("zoom_to", 2), 0x844a60: ("loc", 2), 0x720930: ("general", 4),
                 POPUP_INIT: ("popup", 0), 0x72c040: ("reset", 0), 0x71f8a0: ("cycle", 6)}

        def record(uc, address, size, data):
            tag, n = trace[address]
            self.calls.setdefault(tag, arguments(uc, n))

        for addr in trace:
            self.rig.uc.hook_add(UC_HOOK_CODE, record, begin=addr, end=addr)

    def press(self, key, state="live", held=(1,), mode=0, extra=()):
        s, g, c = self.s, self.globals, self.console
        msg = 0x104 if key & rk.A else 0x100
        vk = self.fold[msg, key & 255]
        mods = "".join(k for k in "sca" if key & rk.MODS[k])
        flags = s.held_semaphore & ~0x56 | (0x40 if state == "decided" else 0)
        mapped, char = characters(vk, mods)
        entry, args = ON_KEY, [vk, 1]
        if char and state == "console":
            # Call OnKey(vk, 1) then OnChar(char) on the same packet,
            # allowing the first handler to change the second's window.
            entry, args = self.scratch + 16, []

            def call(address):
                return b"\xb8" + word(address) + b"\xff\xd0"

            pair = (b"\x6a\x01\x68" + word(vk) + call(ON_KEY) +
                    b"\x68" + word(char) + call(ON_CHAR) + rk.RET)
            extra = [*extra, (entry, pair)]
        pokes = self.base + body(self.group, held) + [
            (s.semaphore, bytes([flags])), (self.options + MODE, word(mode)),
            (c + kw.FLAGS, word(s.mem.u32(c + kw.FLAGS) & ~0x19 | int(state == "console"))),
            (g["key_capture"], word(c if state == "console" else 0)),
            (IS_FORMAT, word(self.scratch + 8)),  # empty clipboard
            (self.scratch + 8, b"\x31\xc0" + rk.RET4),
            (self.scratch, b"\xb8" + word(mapped) + b"\xc2\x08\x00")] + list(extra)
        self.calls = {}
        stop, (group, cam, package, opt, cap) = self.rig.run(
            entry, 0, args, pokes, [(self.group, rk.GROUP_SIZE), (self.camera, 0x370),
            (s.package + 0x10, 0x200), (self.options, 0x90), (g["key_capture"], 4)], mods)
        n = struct.unpack_from("<i", group, 12)[0]
        selection = struct.unpack_from(f"<{n}h", group, 0x8cc)
        xy = struct.unpack_from("<ff", cam, rk.LOC)
        zoom = struct.unpack_from("<i", cam, rk.ZOOM)[0]
        pan = struct.unpack_from("<iii", cam, rk.PAN)
        length = struct.unpack_from("<H", package)[0]
        if length > len(package) - 2:
            raise ValueError(length)
        if (char and state == "console" and stop == "stopped: the frame returned"
                and self.calls.get("char") != (char,)):
            raise ValueError(("character not delivered", key, char))
        return (vk, self.calls, selection, group[0x49], xy, zoom, pan, package[2:2 + length].hex(),
                [struct.unpack_from("<i", opt, i)[0] for i in (SPOT, MODE, MODE + 4, OPT)],
                int.from_bytes(cap, "little"), stop)

    def staged(self, state, line):
        """Match one driven::press precondition, never its answer."""
        entry, key, ty, mode, page, armed, tribe, age, epoch, bits, panel, point = line.split()
        key, ty, mode, page, armed, tribe, age = map(int, (key, ty, mode, page, armed, tribe, age))
        bits = bytes.fromhex(bits)
        epoch = list(map(int, epoch.split(",")))
        panel = [] if panel == "-" else list(map(int, panel.split(",")))
        if len(bits) != 101 or len(epoch) != 4 or len(panel) > 64:
            raise ValueError(entry)
        s = self.s
        types = self.types
        entry = int(entry)
        held = []
        extra = [(self.options + MODE + 4, word(max(0, page))), (self.options + SPOT, word(armed))]
        if ty >= 0:
            obj = (2000 if ty == 414 else 2001) if ty >= 414 else 1
            if point != "-":
                obj = 5  # An idle citizen. A gathering one is culled by the move.
                x, y, angle = map(int, point.split(","))
                at = self.mine[obj][2]
                extra += [(at + 0x10, word(x ^ 0x63637) + word(y ^ 0x63637)), (at + 0x50, word(angle))]
            if entry == 150:
                # The driver's transport is already on.
                at = self.mine[obj][2]
                extra += [(at + 0x68, word(s.mem.u32(at + 0x68) | 0x800000)),
                          (at + 0x6c, word(s.mem.u32(at + 0x6c) & ~0x2000))]
            held = [obj]
            extra.append((self.mine[obj][2] + 24, word(s.mem.u32(types + 4 * ty))))
        # Match the driver's candidate counts. Only seven live units are
        # available. Exercise the different walks on separate casts.
        cast = {}
        if entry in (252, 253, 254, 258, 259, 260, 437, 438):
            cast = dict(zip(UNITS, (54, 66, 82, 265, 352, 351, 287)))
        elif 261 <= entry <= 266:
            cast = dict(zip(UNITS, (69, 69, 73, 58, 50, 50, 50)))
        elif 255 <= entry <= 257:
            # Of the three idle citizens (5, 8, 10) one stays a citizen.
            cast = {8: 69, 10: 58}
        elif entry in (220, 270, 271, 272):
            cast = {7: 69}
        elif 222 <= entry <= 251 or entry in (445, 446):
            what = s.mem.s16(self.keymap + 4 * entry + 2)
            cast = {2001: what} if what != 414 else {}
            if what in (435, 436):
                cast[2000] = what
        extra += [(self.mine[o][2] + 24, word(s.mem.u32(types + 4 * t))) for o, t in cast.items()]
        data = s.mem.u32(self.leader + 0x6eb8)
        extra += [(self.leader + 12, word(tribe)), (self.leader + 0x6c18, bits),
                  (data + 0xdc, word(age ^ 0x62766)),
                  (data + 0xe8, b"".join(word(k ^ 0x63187) for k in epoch))]
        if panel:
            addr = self.scratch + 64
            extra += [(self.options + PANEL, word(addr)), (self.options + NUM, word(len(panel))),
                      (addr, b"".join(struct.pack("<5i", 48, p, 0, 0, -1) for p in panel))]
        answer = self.press(key, state, held, mode, extra)
        if cast or 222 <= entry <= 224:
            answer[1]["selected_types"] = tuple(cast.get(o, self.mine[o][1]) for o in answer[2])
        return answer

    def hotkey(self, case, k):
        """Slot zero's human, including the unmodified starting F1 group."""
        key = 0x30 + k if k < 10 else 0x70 + k - 10
        slot = self.hot + k * rk.HOT_SIZE
        held, members, off = [1], [], None
        if case == "pad":
            key += 48
        elif case == "store_screen":
            held = []
        elif case in ("group", "add", "other", "squads", "point", "near", "far", "pan"):
            members = [1, 2]
            held = [5]
            if case == "other":
                held = [2000]
            elif case == "squads":
                members = [1, 2, 6, 7, 8, 10]  # Six slot members. Citizen 5 starts selected.
            elif case in ("point", "near", "far", "pan"):
                held = members
                off = dict(point=0, near=1152, far=1153, pan=1153)[case]
        if case in ("store", "store_screen", "clear", "alt", "pad"):
            key |= rk.C
        if case in ("clear", "add", "other", "shift_empty", "shift_screen"):
            key |= rk.S
        if case == "alt":
            key |= rk.A
        screen = case in ("screen", "shift_screen")
        extra = [] if case == "start" else body(slot, members) + [
            (slot + 0x9d0, struct.pack("<ffii", 4000, 5000, int(screen), 5))]
        x, y = self.mine[1][3:]
        if off is None:
            x, y = 9000, 9000
        else:
            x += off
        extra += [(self.camera + rk.LOC, struct.pack("<ff", x, y)),
                  (self.camera + rk.PAN, struct.pack("<iii", int(case == "pan"), 1, 1)),
                  (self.camera + rk.ZOOM, word(4)), (self.options + SPOT, word(1))]
        return key, self.press(key, "live", held, 1, extra)


def joined(values):
    return ",".join(map(str, values)) or "-"


def generate(install, packet, inputs, out):
    r = Original(install, packet)
    counts = Counter()

    def emit(kind, name, key, result):
        vk, calls, selected, building, loc, zoom, pan, data, options, capture, stop = result
        whole = vk | (key & 0x70000)
        if calls.get("window") != (whole, 1):
            raise ValueError((name, key, calls))
        if "lookup" in calls and calls["lookup"][1] != whole:
            raise ValueError((name, key, calls))
        done = stop == "stopped: the frame returned"
        counts[kind, done] += 1
        entry = calls.get("entry", (-2,))[0]
        action = next((t for t in ("shot", "hilite", "save", "load", "event", "exec") if t in calls), "-")
        print(kind, name, key, whole, entry, action, joined(calls.get("exec", ())), joined(selected),
              building, joined(loc), zoom, joined(pan), data or "-", joined(options), int(bool(capture)),
              "ok" if done else stop, " ".join(t + "=" + joined(a) for t, a in calls.items()), sep="\t", file=out)

    for state in ("live", "decided", "console"):
        for mask in range(8):
            for vk in range(256):
                key = mask << 16 | vk
                emit(state, str(key), key, r.press(key, state))
    by_entry = {}
    for line in inputs:
        line = line.strip()
        by_entry[int(line.split()[0])] = line.split()
        for state in ("live", "decided", "console"):
            emit("p21-" + state, line, int(line.split()[1]), r.staged(state, line))
    # Four extra presses from §113.6. For the decimal key, keep only
    # citizen 5 idle, already selected, and start the camera elsewhere.
    cast = [(r.mine[o][2] + 24, word(r.s.mem.u32(r.types + 4 * ty)))
            for o, ty in ((8, 69), (10, 58))]
    for key in (0x6e, rk.C | 0x6e):
        emit("extra", str(key), key, r.press(key, "live", [5], 0, cast))
    for stage, key, mode, page in ((151, rk.C | 69, 1, 0), (301, rk.C | rk.S | 77, 0, -1)):
        line = by_entry[stage].copy()
        line[1], line[3], line[4] = str(key), str(mode), str(page)
        emit("extra", str(key), key, r.staged("live", " ".join(line)))

    for k in range(18):
        for case in ("start store store_screen clear alt pad empty shift_empty screen shift_screen "
                     "squads group add other point near far pan").split():
            if (case == "start" and k != 10) or (case == "pad" and k >= 10):
                continue
            key, result = r.hotkey(case, k)
            emit("p32", f"{case} {k}", key, result)
    print(counts)


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    with open(sys.argv[3]) as inputs, open(sys.argv[4], "x") as out:
        generate(sys.argv[1], sys.argv[2], inputs, out)
