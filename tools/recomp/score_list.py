#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""score_list.py — the score list's page 0 as the original writes it, on any packet.

    uv run tools/recomp/score_list.py <install> <out.tsv> <frame-snapshot.bin>...

Item 5566's oracle (`docs/CLIENT_INPUT.md` §136, `docs/CLIENT_FIDELITY.md`
F09). `StatWin::on_redraw@007f0e70` runs whole on the packet's own state with
the profile's `stat_mode` poked to 0 and the list shown, so a packet whose
profile kept page 1 answers for page 0. Nothing is drawn: each string, each
picture and each spot is printed where the original hands it on,

    run  text  x  y  length  string        `Buffer::write_multi_font_raw_l`
    run  cent  x  y  width  string         `Buffer::write_cent_l`
    run  spot  who  kind  left  top  right  bottom     `Spot::add`, in the window's own pixels
    run  art   caller  w  h  colour        `IFaceRenderManager::add_smooth`

and before them what the page is written from,

    run  game    semaphore  team_style  starting  ending  victory  seat
    run  leader  who  flags  score  team_score  team  territory(%)  wonder_net  ages  researching  result  colour
                 offer  met  techs(military/civic/...)  name  dip (each other's `diplos` toward and back, `ab,ab,...`)

and after them, on a packet that stood at page 0, its own spots on the screen,

    run  held    who  kind  left  top  right  bottom

each of the leader's own calls run on the packet (`get_team_score`, `get_team`,
`get_team_terr`, `get_wonder_net`, `researching`). The window's surface and the
face are a library's, which no packet holds: a character is 8 px wide and a
line 16 high here, and the window 500 by 884.

    uv run tools/recomp/score_list.py --rules <install> <out.tsv> <frame-snapshot.bin>...

Item 5648's (§149): each packet once a case of `cases`, the lobby's `victory`
or a leader's land or end poked, under the run's name and the case's,
`run2886:victory 8`. Its `leader` rows carry four columns more,

    territory  team_terr  economic  team_economic

and its lines a row more,

    run  strike  x  y  x2  y2       the surface's own line, at 0x7ecae9

and behind them the same case's diplomacy page, `stat_mode` 7,

    run  diplomacy  text  x  y  length  string

A reading instrument: nothing here is a source, and no packet enters the repository.
"""
import multiprocessing
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
from box_walk import PREFS, Rig  # noqa: E402
import column  # noqa: E402
from resource_budget import fanout  # noqa: E402
from player_names import NAME  # noqa: E402
from right_drag import FLAGS_AT, PLAYERS_AT, PLAYER_SIZE, Seat  # noqa: E402

column.SYMBOLS["?worldc@GameAccessConst@@2ABVWorld@@B"] = "world"
symbols = column.symbols
LEADER, RESEARCHING = 0x6EEC, 0x6DB510

TERRITORY, TEAM_TERR, RESULT = 0x9D8, 0x6D62E0, 0x7DC
ECONOMIC, TEAM_ECONOMIC = 0x6D6490, 0x6D6400
STRIKE_RETURN = 0x7ECAEC  # behind the struck line's call of the surface

RETURNED = "stopped: the frame returned"
STAT_WIN = 0xE8F270  # `stat_win`, off `StatWin::init`'s `main_rect` (`+0x4a0`, 0xe8f710)
ON_REDRAW = 0x7F0E70
RAW, CENT, SPOT, ART, VISIBLE = 0x50F390, 0x50F780, 0x526470, 0x51B700, 0xA54740
STAT_MODE = PREFS + 0x10
WIDTH, HEIGHT = 0x50EF70, 0x50EF90  # `Buffer::text_width`, and 16 behind it
RET = {WIDTH: b"\x8b\x44\x24\x08\xc1\xe0\x03\xc2\x08\x00".ljust(32, b"\x90") + b"\xb8\x10\x00\x00\x00\xc3",
       RAW: b"\xc2\x10\x00", CENT: b"\xc2\x14\x00", ART: b"\xc2\x14\x00", VISIBLE: b"\xb8\x01\x00\x00\x00\xc3"}


def rows(rig, mode=0):
    """`(stop, [row])`: `on_redraw` run once at `stat_mode` 0, or another."""
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_READ_UNMAPPED
    from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_ESP
    uc, out = rig.uc, []

    def u32(a):
        return struct.unpack("<I", uc.mem_read(a, 4))[0]

    def string(a):
        data, _, off, n, flags = struct.unpack("<IHHHB", bytes(uc.mem_read(a, 11)))
        base = data if flags & 1 else u32(data) if n else 0
        return bytes(uc.mem_read(base + 2 * off, 2 * n)).decode("utf-16-le") if n else ""

    def seen(uc, at, _size, _):
        esp = uc.reg_read(UC_X86_REG_ESP)
        a = struct.unpack("<8i", uc.mem_read(esp + 4, 32))
        if at == RAW:
            out.append(("text", a[1], a[2], a[3], string(a[0])))
        elif at == CENT:
            out.append(("cent", a[1], a[2], a[3], string(a[0])))
        elif at == SPOT:
            rig.spot = uc.reg_read(UC_X86_REG_ECX)
            who, kind, x, y, w, h = a[:6]
            out.append(("spot", who, kind, x, y, x + w, y + h))
        elif at == HEIGHT and u32(esp) == STRIKE_RETURN:
            out.append(("strike", *a[:4]))
        elif at == ART:
            out.append(("art", f"{u32(esp):08x}", *struct.unpack("<ff", uc.mem_read(esp + 8, 8)), f"{a[3] & 0xFFFFFFFF:08x}"))

    # The face is a library's object, whose code no packet holds: its table is
    # answered, 16 px high, and a character is 8 px wide.
    def table(uc, _access, at, _size, _value, _):
        if at >> 12 in pages:
            return False
        pages.append(at >> 12)
        uc.mem_map(at & ~0xFFF, 0x1000)
        rig.write(at & ~0xFFF, struct.pack("<I", HEIGHT) * 0x400)
        return True

    pages = []
    hooks = [uc.hook_add(UC_HOOK_MEM_READ_UNMAPPED, table)] + [uc.hook_add(UC_HOOK_CODE, seen, begin=a, end=a) for a in (RAW, CENT, SPOT, ART, HEIGHT)]
    prefs = rig.s.mem.u32(PREFS)
    pokes = list(RET.items()) + [(PREFS, struct.pack("<I", prefs | 4)), (STAT_MODE, struct.pack("<I", mode))] + rig.poked
    stop, _ = rig.run(ON_REDRAW, STAT_WIN, [], pokes, (STAT_WIN, 4))
    for h in hooks:
        uc.hook_del(h)
    return stop, out


def cases(rig):
    """`(name, pokes)` a case: the lobby's `victory`, the leaders' own land
    under Territory, and a leader's end. `mates` are the first two seated
    leaders of one team, or the first two."""
    s, mem = rig.s, rig.s.mem
    options, leaders = s.game + 0xC + 0x18, mem.u32(rig.leaders)
    at = lambda w: leaders + w * LEADER  # noqa: E731
    word = lambda v: struct.pack("<I", v & 0xFFFFFFFF)  # noqa: E731
    seated = [w for w in range(8) if mem.u32(at(w)) & 1]
    ally = lambda a, b: mem.u32(at(a) + 0x74 + 4 * b) == 2 == mem.u32(at(b) + 0x74 + 4 * a)  # noqa: E731
    mates = next(((a, b) for a in seated for b in seated if a < b and ally(a, b)), seated[:2])
    victory = lambda v: (options + 0x14, bytes([v]))  # noqa: E731
    style = lambda v: (options, bytes([v]))  # noqa: E731
    beaten = lambda w, r: [(at(w), word(mem.u32(at(w)) & ~2 | 0x40)), (at(w) + RESULT, word(r))]  # noqa: E731
    for v in (0, 1, 6, 7, 8, 9):
        yield f"victory {v}", [victory(v)]
        yield f"victory {v} lettered", [style(0), victory(v)]
    land = mem.u32(mem.u32(rig.world) + 0x78) // 4
    for a, b in ((0, 1), (1, 0)):
        yield f"victory 7, land {a} {b}", [victory(7), (at(mates[0]) + TERRITORY, word(land + a)), (at(mates[1]) + TERRITORY, word(land + b))]
    for r in (0, 1, 5, 6, 7, 8, 9):
        yield f"beaten {r}", [style(0), *beaten(seated[1], r)]
    for v in (8, 9):
        yield f"victory {v}, beaten 6", [style(0), victory(v), *beaten(seated[1], 6)]
    yield "resigned, no letters", [style(1), *beaten(seated[1], 6)]
    yield "all beaten", [style(0), *(p for w in seated for p in beaten(w, 9))]


class Poked:
    """The packet's memory with a case's pokes over it."""

    def __init__(self, snap, poked):
        self.snap, self.poked = snap, poked

    def read(self, a, n):
        out = bytearray(self.snap.read(a, n))
        for at, v in self.poked:
            for k, b in enumerate(v):
                if a <= at + k < a + n:
                    out[at + k - a] = b
        return bytes(out)

    def u32(self, a):
        return struct.unpack("<I", self.read(a, 4))[0]


def inputs(rig):
    """The `game` row and a `leader` row a seated leader."""
    from unicorn.x86_const import UC_X86_REG_EAX
    s, poked = rig.s, getattr(rig, "poked", [])
    mem = Poked(s.snap, poked)
    options = s.game + 0xC + 0x18
    byte = lambda a: mem.read(a, 1)[0]  # noqa: E731
    world = mem.u32(rig.world)

    def call(entry, this, *args):
        stop, _ = rig.run(entry, this, args, poked, (STAT_WIN, 4))
        if stop != RETURNED:
            raise ValueError(f"{entry:08x}: {stop}")
        v = rig.uc.reg_read(UC_X86_REG_EAX)
        return v - (1 << 32) if v >> 31 else v

    def named(who):
        """`get_name`'s seat: the leader's first of no `0x50`, else its last."""
        at = [p for p in (s.game + PLAYERS_AT + k * PLAYER_SIZE for k in range(8))
              if mem.u32(p + FLAGS_AT) & 1 and byte(p + FLAGS_AT + 3) == who]
        p = next((p for p in at if not mem.u32(p + FLAGS_AT) & 0x50), at[-1]) + NAME
        data, _, off, n, flags = struct.unpack("<IHHHB", s.snap.read(p, 11))
        base = data if flags & 1 else mem.u32(data) if n else 0
        return s.snap.read(base + 2 * off, 2 * n).decode("utf-16-le") if n else ""

    total, seat = mem.u32(world + 0x78), mem.u32(s.console + 0x298)
    yield ("game", s.held_semaphore, *(byte(options + k) for k in (0, 0x10, 0x12, 0x14)), seat)
    leaders = mem.u32(rig.leaders)
    for who in range(8):
        p = leaders + who * LEADER
        flags = mem.u32(p)
        if not flags & 1:
            continue
        ages = mem.u32(mem.u32(p + 0x6EB8) + 0xDC) ^ 0x62766
        terr = call(TEAM_TERR, p)
        more = (mem.u32(p + TERRITORY), terr, call(ECONOMIC, p), call(TEAM_ECONOMIC, p)) if poked else ()
        yield ("leader", who, flags, struct.unpack("<i", s.snap.read(p + 0x18, 4))[0], call(0x6D6520, p), call(0x6EC040, p),
               terr * 100 // total if total else 0, call(0x6EBB10, p), ages, call(RESEARCHING, p, 0x220 + ages, -1, 0, 0, 0) if ages < 7 else 0,
               mem.u32(p + 0x7DC), byte(p + 0x6928), mem.u32(p + 0x692C + seat * 0x5C), mem.u32(leaders + seat * LEADER + 0x94 + who * 4) & 1,
               "/".join(str(mem.u32(mem.u32(p + 0x6EB8) + a) ^ 0x63187) for a in range(0xE8, 0xF8, 4)), named(who),
               ",".join(f"{mem.u32(p + 0x74 + 4 * k)}{mem.u32(leaders + k * LEADER + 0x74 + 4 * who)}" for k in range(8)), *more)


def held(rig):
    """`StatWin`'s own spots as the packet holds them, on the screen: the
    game's last frame drawn, under its own face. None at another page."""
    mem = rig.s.mem
    if mem.u32(STAT_MODE):
        return
    n, spots = mem.u32(rig.spot + 8), mem.u32(rig.spot + 4 + 0x10)
    left, top = 1920 - 500, 0
    for k in range(n):
        raw = rig.s.snap.read(spots + k * 0x24, 16)
        (x0, x1, y0, y1), (kind, who) = struct.unpack("<4h", raw[:8]), struct.unpack("<2i", raw[8:])
        yield "held", who, kind, x0 + left, y0 + top, x1 + left, y1 + top


def packet(job):
    """`[(run, stop, rows)]`: the packet as it stands, or once a case."""
    install, path, poked = job
    run, got = path.split("/")[-3], []
    try:
        rig = Rig(Seat(install, path, 0))
        rig.leaders, rig.world = (symbols(install)[k] for k in ("leaders", "world"))
        for name, rig.poked in cases(rig) if poked else [("", [])]:
            stop, out = rows(rig)
            if poked:
                other, page = rows(rig, 7)
                out += [("diplomacy", *r) for r in page if r[0] == "text"]
                got.append((f"{run}:{name}", stop if other == RETURNED else other, list(inputs(rig)) + out))
            else:
                out = [r for r in out if r[0] != "strike"]
                got.append((run, stop, list(inputs(rig)) + out + list(held(rig))))
    except (KeyError, ValueError, struct.error) as e:
        got.append((run, f"not read: {e}", []))
    return got


def main(argv):
    poked = argv[:1] == ["--rules"]
    argv = argv[poked:]
    if len(argv) < 3:
        sys.exit(__doc__)
    bad = 0
    with open(argv[1], "w") as f, fanout(4, label="score_list", memory_mib_each=3072) as width, multiprocessing.Pool(width) as pool:
        for run, stop, out in (r for got in pool.imap(packet, [(argv[0], p, poked) for p in argv[2:]]) for r in got):
            if stop != RETURNED:
                bad += 1
                print(f"{run}: {stop}")
            for r in out:
                f.write("\t".join([run, *map(str, r)]) + "\n")
    print(f"{len(argv) - 2} packets, {bad} not read")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
