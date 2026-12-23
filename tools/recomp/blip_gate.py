#!/usr/bin/env python3
"""blip_gate.py — which blips the original's minimap lays, by who may see all, on a packet.

    uv run tools/recomp/blip_gate.py <install> <frame-snapshot.bin> [--who N]

Item 5556's oracle (`docs/CLIENT_INPUT.md` §126.1). `WorldMap::render_blips
@008cc700` runs whole on the packet's state from seat `who`, the scene's
`recalc_minimap` set so every layer is laid again, and each call of
`WorldMap::add_blip@008ce500` is counted and answered (`ret 0x24`) in the
hook: its nine arguments are the row. The map's surface (`+0x184`, a
Direct3D object whose module the packet lacks) is nulled, so the function
takes its own arm for none; it only sizes the frame. One case is one poke of the words the
blips' gate reads, `semaphore[0] & 0x42` and `Player::flags`, over a game
with neither (a lobby's under fog). A case prints its count by fill colour, and whether its blips
are the reveal's, argument for argument. A reading instrument: nothing here
is a source.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
import collections
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "emu")]
sys.path.append(os.path.dirname(HERE))
import resource_budget  # noqa: E402
from advance_keys import symbol  # noqa: E402
from box_walk import Rig  # noqa: E402
from minimap_right import WORLDMAP  # noqa: E402
from right_drag import FLAGS_AT, PLAYER_SIZE, PLAYERS_AT, Seat  # noqa: E402

RENDER_BLIPS, ADD_BLIP = 0x8CC700, 0x8CE500
SCENE = "?scene@MiscAccess@@2AAVScene@@A"
RECALC_MINIMAP, SURFACE_AT = 0x22E, 0x184
OVER = 0x1D0  # `Player::is_over@0043e220`: `& 0x100` or `& 0xd0`
CASES = [("fog, a live game", 0, 0, 0), ("the reveal (0x02)", 2, 0, 0), ("decided (0x40)", 0x40, 0, 0)] + [
    (f"the seat's flags {f:#x}", 0, f, 0) for f in (0x10, 0x40, 0x80, 0x100)] + [("another player's flags 0x40", 0, 0, 0x40)]


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EIP, UC_X86_REG_ESP
    install, packet = argv[:2]
    who = int(argv[argv.index("--who") + 1]) if "--who" in argv else 0
    s = Seat(install, packet, 0)
    rig = Rig(s)
    this, scene = (s.mem.u32(symbol(install, n)) for n in (WORLDMAP, SCENE))
    laid = []

    def on_add(uc, _at, _size, _):
        esp = uc.reg_read(UC_X86_REG_ESP)
        ret, *args = struct.unpack("<10I", uc.mem_read(esp, 40))
        laid.append(tuple(args))
        uc.reg_write(UC_X86_REG_ESP, esp + 40)
        uc.reg_write(UC_X86_REG_EIP, ret)

    rig.uc.hook_add(UC_HOOK_CODE, on_add, begin=ADD_BLIP, end=ADD_BLIP)
    print(f"# blip_gate.py: {'/'.join(os.path.abspath(packet).split('/')[-3:-1])}, frame {s.snap.frame}, seat {who}")

    def flags(p, v):
        at = s.game + PLAYERS_AT + p * PLAYER_SIZE + FLAGS_AT
        # The seat's word is player 0's, as `Seat.seat` pokes it.
        return at, struct.pack("<H", s.mem.u32(s.game + PLAYERS_AT + FLAGS_AT) & 0xFFFF & ~OVER | v)

    got = {}
    for name, sem, mine, theirs in CASES:
        laid.clear()
        pokes = s.seat(who) + [flags(who, mine), flags(who ^ 1, theirs), (scene + RECALC_MINIMAP, b"\x01"),
                               (this + SURFACE_AT, bytes(4)),
                               (s.semaphore, bytes([s.held_semaphore & ~0x42 | sem]))]
        stop, _ = rig.run(RENDER_BLIPS, this, [], pokes, (s.semaphore, 1))
        got[name] = list(laid)
        by = collections.Counter(f"{a[2] & 0xFFFFFF:06x}" for a in laid)
        print(f"{name}: {len(laid)} blips {dict(sorted(by.items()))} ({stop})")
    live, reveal = got[CASES[0][0]], got[CASES[1][0]]
    if not live or live == reveal:
        sys.exit("blip_gate.py: the fog hides nothing here, or no blip was laid; the cases cannot part")
    for name, *_ in CASES:
        side = "the reveal's" if got[name] == reveal else "the live game's" if got[name] == live else "neither's"
        print(f"{name}: {side}")
    return 0


if __name__ == "__main__":
    with resource_budget.fanout(1, label="blip_gate", memory_mib_each=3072):
        sys.exit(main(sys.argv[1:]))
