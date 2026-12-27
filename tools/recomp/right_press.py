#!/usr/bin/env python3
"""right_press.py — the order the original's right press and picks give on what the seat has not seen, on a packet.

    uv run tools/recomp/right_press.py <install> <frame-snapshot.bin> <out.tsv> --who N --case NAME:B:ID[,ID...] [--case ...] [--modes 0,1,3] [--keep K] [--hide] [--keys a] [--diplo MINE,THEIRS] [--whole] [--quiet] [--cursor] [--empty O] [--answer VA:N] [--only O,...] [--own] [--of W] [--name W/O[:carry]] [--hold B:U:TYPE] [--put O:X,Y]

Item 5578's oracle (`docs/CLIENT_INPUT.md` §132). `Console::right_click@007c4e70`
runs `Console::execute_at_cursor@007c6630(0, 0)`; `Options::picked_spot@00721c40`
runs it with mode 1 for `OPTION_ATTACK_TO` and 3 for `OPTION_MOVE_TO`. It is run
whole, on `box_walk.Rig`'s one machine, from slot `--who`'s seat
(`right_drag.Seat.seat`), the select group poked to a `--case`'s members (`B` 1
for buildings), the select box (`+0x328`) at the target's pixel and
`drag_x2`/`drag_y2` (`+0x310`) at its position, once a sight:

- `reveal`: `gamec->semaphore[0]`'s `0x42` set to 2, the display reveal;
- `fog`: both bits clear;
- `beaten`: both clear and the seat's `Player::flags | 0x40`.

**The targets** are every object of another slot, each at a pixel first proved:
`Console::find_target@007cba20(SEARCH_ALL, 3)` under the reveal must name it at
its position's pixel (height 0) or at one of `LIFTS` above it. `seen` is the
object's own `is_seen` (vslot `+0x48`) of `(who, 0)` under the fog; `--keep K`
keeps the first K of each class (unit or building) and `seen`. `--hide` pokes the
three `is_seen` bodies (`UnitData`, `WallData`, `BuildData`) to answer 0, so an
object the packet shows stands for one the fog hides.

**The keys and the two leaders** (item 5625, §128.5): `--keys` the modifiers held
(`s`, `c`, `a`), the profile's `0x400` cleared so alt is read; `--diplo` pokes
`LeaderData::diplos` (`+0x74`) of `--who` for the other slot and the other's for
it, 0 war, 1 peace, 2 allied (slots 0 and 1). `Console::tell_no_war@007cb6e0`,
whose message faults outside the game, returns at its entry under `--diplo`, and a
row whose press called it ends `tell_no_war`. `--whole` clears every other slot's
building's damage (`ObjectData +0x24`). `--quiet` (item 5647, §148) answers
`SubObjectData::play_sound@006624f0` 0 at its entry: the attack arm plays the
seen target's sound ahead of its order and reads no status back, and a unit's
faults in `SoundRef::localize_sound`, which reads the disk. `--cursor` (item 5659, §151) runs the handler in its preview,
`execute_at_cursor(1, mode)` as `Console::on_mouse_move@007cef20` calls it:
`Cursors::set@007d06e0` returns at its entry, and `data` is the numbers it was
given, comma-separated. `--empty O` pokes the seat's building `O` to hold nobody
(`inside_down`, `+0x28`, -1); it may be given more than once. `--answer VA:N` makes each call of the function at
`VA` answer `N`, written over `eax` where it returns; the calls are counted. `--only` looks at the
other slots' objects of those numbers alone, which is what a seat facing a long roster wants, and `--own`
looks at the seat's own objects instead. `--of W` makes the cases slot W's objects,
selected by the seat. `--name W/O` (item 5662, §148.1) answers
`Console::find_target` itself, for an object no pixel names: `O` of slot `W` to a search
over all or over the allies, nothing to one over the slots that are no ally, and to
`FILTER_CAN_CARRY` only with `:carry`, which says it has the room. `--hold B:U:TYPE` (item 5678,
§160) poses the seat's building `B` holding its unit `U` alone, given type `TYPE`: `inside_down` and its slot, the
unit's own chain ended and its type word; `--put O:X,Y` stands the seat's object `O` at a point. Rows:

    frame  who  case  mode  target  type  seen  pixel  sight  found  size  data  stop

`found` is that search's answer under the row's sight, `data`
`command_manager.local_package`'s bytes, hex. A reading instrument: nothing
here is a source, and neither the packet nor the TSV enters the repository.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from box_walk import PREFS, Rig  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import (FLAGS_AT, MASK, INIT_THREAD_NOTIFY, PLAYER_SIZE, PLAYERS_AT, RET, RETURNED, SELECT_X, SOUND_PLAY,  # noqa: E402
                        SOUND_STUB, Seat, objects_of, pixel, signed)

from recall_keys import LEADER_SIZE, LEADERS, symbol  # noqa: E402

TYPES = "?types@@3VTypes@@A"

EXECUTE_AT_CURSOR, FIND_TARGET, TELL_NO_WAR = 0x7C6630, 0x7CBA20, 0x7CB6E0
CURSORS_SET = 0x7D06E0
DIPLOS, DAMAGE, INSIDE_DOWN, INSIDE_WHO, TYPE_AT, AT_X = 0x74, 0x24, 0x28, 0x3E, 0x18, 0x10
SEARCH_ALL, SEARCH_ALLIED, UNITS_AND_BUILDINGS = 0, 4, 3
DRAG_X2, DRAG_FORM = 0x310, 0x2E0
LIFTS = range(0, 121, 6)
# `is_seen(who, 0)`'s bodies (thiscall, two stack words) and `xor eax, eax; ret 8`.
IS_SEEN = (0x607A60, 0x642BD0, 0x62E1A0)
# `SubObjectData::play_sound` (thiscall, four stack words): `xor eax, eax; ret 16`.
OBJECT_SOUND, SILENT = 0x6624F0, bytes([0x31, 0xC0, 0xC2, 0x10, 0x00])
HIDDEN = bytes([0x31, 0xC0, 0xC2, 0x08, 0x00])
SIGHTS = ("reveal", "fog", "beaten")


def sight(s, who, name):
    """The seat's pokes under one of [`SIGHTS`]; a later poke of a word stands."""
    pokes = s.seat(who)
    pokes.append((s.semaphore, bytes([s.held_semaphore & ~0x42 | (2 if name == "reveal" else 0)])))
    if name == "beaten":
        at = s.game + PLAYERS_AT + who * PLAYER_SIZE + FLAGS_AT
        flags = struct.unpack("<H", next(v for a, v in pokes if a == at))[0]
        pokes.append((at, struct.pack("<H", flags | 0x40)))
    return pokes + [(SOUND_PLAY, SOUND_STUB), (INIT_THREAD_NOTIFY, RET)]


def main(argv):
    if len(argv) < 3 or "--who" not in argv or "--case" not in argv:
        sys.exit(__doc__)
    from unicorn.x86_const import UC_X86_REG_EAX
    install, packet, out = argv[:3]

    def opts(name):
        return [argv[i + 1] for i, a in enumerate(argv) if a == name]
    who, keep = int(opts("--who")[0]), int((opts("--keep") or ["1000"])[0])
    modes = [int(m) for m in (opts("--modes") or ["0"])[0].split(",")]
    s = Seat(install, packet, who)
    rig = Rig(s)
    hide = [(va, HIDDEN) for va in IS_SEEN] if "--hide" in argv else []
    keys, told = (opts("--keys") or [""])[0], []
    if keys:
        hide.append((PREFS, struct.pack("<I", s.mem.u32(PREFS) & ~0x400)))
    if "--quiet" in argv:
        hide.append((OBJECT_SOUND, SILENT))
    if "--diplo" in argv:
        from unicorn import UC_HOOK_CODE
        mine, theirs = (int(d) for d in opts("--diplo")[0].split(","))
        leaders = s.mem.u32(symbol(install, LEADERS))
        for w, v, level in ((who, 1 - who, mine), (1 - who, who, theirs)):
            hide.append((leaders + w * LEADER_SIZE + DIPLOS + 4 * v, struct.pack("<i", level)))
        hide.append((TELL_NO_WAR, RET))
        rig.uc.hook_add(UC_HOOK_CODE, lambda *_: told.append(1), None, TELL_NO_WAR, TELL_NO_WAR)
    if "--whole" in argv:
        hide += [(a + DAMAGE, bytes(4)) for w in range(8) if w != who
                 for o, _, a, _, _ in objects_of(s.mem, s.g["objects"], w) if o >= 2000]
    for o in map(int, opts("--empty")):
        hide += [(a + INSIDE_DOWN, struct.pack("<h", -1)) for n, _, a, _, _ in objects_of(s.mem, s.g["objects"], who)
                 if n == o]
    mine_at = {o: a for o, _, a, _, _ in objects_of(s.mem, s.g["objects"], who)}
    for b, u, t in (map(lambda n: int(n, 0), a.split(":")) for a in opts("--hold")):
        kind = s.mem.u32(s.mem.u32(symbol(install, TYPES) + 0x14) + 4 * t)
        hide += [(mine_at[b] + INSIDE_DOWN, struct.pack("<h", u)), (mine_at[b] + INSIDE_WHO, bytes([who])),
                 (mine_at[u] + INSIDE_DOWN, struct.pack("<h", -1)), (mine_at[u] + TYPE_AT, struct.pack("<I", kind))]
    for o, x, y in (map(int, a.replace(":", ",").split(",")) for a in opts("--put")):
        hide.append((mine_at[o] + AT_X, struct.pack("<II", (x & 0xFFFFFFFF) ^ MASK, (y & 0xFFFFFFFF) ^ MASK)))
    answered = []
    preview, shown = "--cursor" in argv, []
    if preview:
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP

        def cursor_set(uc, *_):
            """Thiscall, one stack word: the number kept, and back to the caller."""
            esp = uc.reg_read(UC_X86_REG_ESP)
            ret, n = struct.unpack("<Ii", uc.mem_read(esp, 8))
            shown.append(n)
            uc.reg_write(UC_X86_REG_ESP, esp + 8)
            uc.reg_write(UC_X86_REG_EIP, ret)
        rig.uc.hook_add(UC_HOOK_CODE, cursor_set, None, CURSORS_SET, CURSORS_SET)
    for va, n in (map(lambda t: int(t, 0), a.split(":")) for a in opts("--answer")):
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP
        back = {}

        def leave(uc, *_, n=n):
            uc.reg_write(UC_X86_REG_EAX, n)

        def enter(uc, *_, back=back, leave=leave):
            ret = struct.unpack("<I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP), 4))[0]
            if ret not in back:
                back[ret] = uc.hook_add(UC_HOOK_CODE, leave, None, ret, ret)
            answered.append(ret)
        rig.uc.hook_add(UC_HOOK_CODE, enter, None, va, va)
    if "--name" in argv:
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP
        obj, _, carry = opts("--name")[0].partition(":")
        slot, number = map(int, obj.split("/"))

        def name(uc, *_):
            """Thiscall, nine stack words: the slot written, the object in eax."""
            esp = uc.reg_read(UC_X86_REG_ESP)
            ret, to, search, _, filt = struct.unpack("<IIiii", uc.mem_read(esp, 20))
            hit = search in (SEARCH_ALL, SEARCH_ALLIED) and (filt == 0 or bool(carry))
            uc.mem_write(to, struct.pack("<i", slot if hit else -1))
            uc.reg_write(UC_X86_REG_EAX, (number if hit else -1) & 0xFFFFFFFF)
            uc.reg_write(UC_X86_REG_ESP, esp + 40)
            uc.reg_write(UC_X86_REG_EIP, ret)
        rig.uc.hook_add(UC_HOOK_CODE, name, None, FIND_TARGET, FIND_TARGET)
    word = s.console + 0x2EC  # dragged_stamp: the search writes the slot here

    def box(px, py):
        return [(s.console + SELECT_X, struct.pack("<iiii", px, py, px, py))]

    def found(name, px, py):
        pokes = sight(s, who, name) + hide + box(px, py) + [(word, struct.pack("<i", -7))]
        stop, raw = rig.run(FIND_TARGET, s.console, [word, SEARCH_ALL, UNITS_AND_BUILDINGS] + [0] * 6, pokes, (word, 4))
        o = signed(rig.uc.reg_read(UC_X86_REG_EAX))
        return (struct.unpack("<i", raw)[0], o) if stop == RETURNED and o >= 0 else None if stop == RETURNED else stop

    only = {int(o) for a in opts("--only") for o in a.split(",")}
    targets, kept, unproved = [], {}, 0
    for w in (w for w in range(8) if (w == who) == ("--own" in argv)):
        for o, ttype, addr, x, y in objects_of(s.mem, s.g["objects"], w):
            if only and o not in only:
                continue
            px, py = pixel(rig.m, x, y)
            at = next((py - d for d in LIFTS if found("reveal", px, py - d) == (w, o)), None)
            if at is None:
                unproved += 1
                continue
            stop, _ = rig.run(s.mem.u32(s.mem.u32(addr) + 0x48), addr, [who, 0], sight(s, who, "fog") + hide, (word, 4))
            seen = rig.uc.reg_read(UC_X86_REG_EAX) if stop == RETURNED else stop
            k = (o >= 2000, seen)
            kept[k] = kept.get(k, 0) + 1
            if kept[k] <= keep:
                targets.append((w, o, ttype, x, y, px, at, seen))
    print(f"proved, by (building, seen): {kept}; {unproved} object(s) no pixel names")
    rows, bad, of = [], 0, int((opts("--of") or [who])[0])
    for case in opts("--case"):
        name, b, ids = case.split(":")
        ids = [int(i) for i in ids.split(",")]
        group = s.groups + who * GROUP_SIZE
        for mode in modes:
            for w, o, ttype, x, y, px, py, seen in targets:
                for g in SIGHTS:
                    pokes = sight(s, who, g) + hide + box(px, py) + [
                        (group + 0xC, struct.pack("<I", len(ids))), (group + 0x49, bytes([int(b), of])),
                        (group + 0x8CC, b"".join(struct.pack("<h", m) for m in ids)),
                        (s.console + DRAG_X2, struct.pack("<ii", x, y)),
                        (s.console + DRAG_FORM, struct.pack("<ii", 0, 50)), (s.package + 0x10, struct.pack("<h", 0))]
                    told.clear()
                    shown.clear()
                    stop, raw = rig.run(EXECUTE_AT_CURSOR, s.console, [int(preview), mode], pokes, (s.package + 0x10, 128), keys)
                    size = struct.unpack("<h", raw[:2])[0] if stop == RETURNED else None
                    bad += size is None
                    f = found(g, px, py)
                    rows.append(f"{s.snap.frame}\t{who}\t{name}\t{mode}\t{w}/{o}\t{ttype:#x}\t{seen}\t{px},{py}\t{g}\t"
                                f"{'-' if f is None else '/'.join(map(str, f)) if isinstance(f, tuple) else f}\t{size}\t"
                                f"{','.join(map(str, shown)) if preview else raw[2:2 + max(size or 0, 0)].hex()}\t# {stop}{' tell_no_war' if told else ''}")
    with open(out, "w") as f:
        f.write("# frame\twho\tcase\tmode\ttarget\ttype\tseen\tpixel\tsight\tfound\tsize\tdata\tstop\n")
        f.write("\n".join(rows) + "\n")
    print("\n".join(rows[:60]))
    if "--answer" in argv:
        print(f"answered {len(answered)} call(s), back at {sorted(set(map(hex, answered)))}")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
