#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""sweep_leader_ally_mask.py — the three gates of `ally_mask` (`LeaderData +0x6929`), item 5623, on hooks.py.

    uv run tools/emu/sweep_leader_ally_mask.py <install>/riseofnations.exe

`LeaderData::has_preq@006db810` is answered per leader off the row, and every row is one of the four corners of it and
`reveal_map` (`game +0x30`). Eight slots, slots 4 to 7 empty.

- `C`: `Leader::plan_strategy@006b9620` on frame 0 from its entry to `6b9b79`, the meeting loop's end, every object
  list empty. `is_ally` is inline there. `C <who> <preq> <reveal> <mine> <theirs> <alive> -> <mask>`: `mine` the slots
  `who` counts as allies, `theirs` those that count `who`; a dead slot's `flags` are 0x41.
- `I`: `Leader::init@006e3930`, a nation of 0, to `6e3da1`, its diplomacy loop's end; `is_ally` real, `is_team` answered
  off `mine`. The same row.
- `D`: `Leader::set_diplo@006ec6a0`, whole, on `(a, b, level)`; every direct callee answers 0.
  `D <a> <b> <was> <level> <preq> <reveal> <mask a> <mask b> -> <mask a> <mask b>`.
"""
import itertools
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hooks import Harness  # noqa: E402
from callfn import SENTINEL  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402
from unicorn.x86_const import UC_X86_REG_EIP  # noqa: E402

CENSUS, CENSUS_END = 0x6B9620, 0x6B9B79
INIT, INIT_END = 0x6E3930, 0x6E3DA1
SET_DIPLO = 0x6EC6A0
LEADERS, LEADER, MASK = 0xE3A390, 0x6EEC, 0x6929
HAS_PREQ, IS_TEAM = 0x6DB810, 0x6EBD30
# Each callee's stack arguments, read off its own `ret` (`hooks.retimm`).
STUBS = {
    HAS_PREQ: 1, IS_TEAM: 2, 0x6D62E0: 0, 0x6D7320: 0, 0x594880: 0, 0xA1D660: 1, 0x930B30: 3, 0xA1CF40: 0,
    0x47CD10: 0, 0x6D8650: 0, 0x47D860: 1, 0x6E37F0: 0,
    # `set_diplo`'s: eject_my_shit_from_his_ass, victory, BitMask<256>::set, Armies::diplo_change
    0x6EBE90: 1, 0x6EC9B0: 2, 0x450360: 2, 0x6F30F0: 1,
}


def main(argv):
    h = Harness(argv[1], {a: (f"{a:06x}", n) for a, n in STUBS.items()})
    uc = h.m.uc
    game, console, objects, scene, speed, cannon, zeros = (
        h.alloc(n) for n in (0x4000, 0x400, 0x400, 0x4000, 0x10, 0x400, 0x100))
    for at, v in ((0xC061EC, game), (0xC061E8, game), (0xC061E0, LEADERS), (0xC06210, console), (0xC0618C, objects),
                  (0xC061C0, speed)):
        h.w32(at, v)
    h.w32(speed, 1)
    for k in range(4):
        h.w32(objects + 0x1E8 + 4 * k, zeros)  # each list's count a leader: none
    for end in (CENSUS_END, INIT_END):
        uc.hook_add(UC_HOOK_CODE, lambda uc, a, s, _: uc.reg_write(UC_X86_REG_EIP, SENTINEL), begin=end, end=end)

    state = {"preq": 0, "team": 0}
    who_of = lambda ecx: (ecx - LEADERS) // LEADER  # noqa: E731
    h.answers[f"{HAS_PREQ:06x}"] = lambda ecx, a: int(a[0] == 0x2B0 and state["preq"] >> who_of(ecx) & 1)
    h.answers[f"{IS_TEAM:06x}"] = lambda ecx, a: state["team"] >> a[0] & 1

    def lay(preq, reveal, alive):
        uc.mem_write(LEADERS, b"\0" * (LEADER * 8))
        uc.mem_write(game, b"\0" * 0x1000)
        h.w8(game + 0x30, reveal)
        state["preq"] = preq
        for w in range(8):
            p = LEADERS + w * LEADER
            h.w32(p + 8, w)
            h.w32(p, 0 if w >= 4 else 3 if alive >> w & 1 else 0x41)
            for k in range(8):
                h.w32(p + 0x74 + 4 * k, 0 if k == w else 1)
                h.w32(p + 0x94 + 4 * k, 1)  # met: no object is asked

    def mask(w):
        return uc.mem_read(LEADERS + w * LEADER + MASK, 1)[0]

    # The two loops: one leader, each other slot an ally by neither, either or both, alive or fallen.
    who = 1
    others = [w for w in range(4) if w != who]
    subsets = [sum(1 << w for w in c) for r in range(4) for c in itertools.combinations(others, r)]
    for site, preq, reveal in itertools.product("CI", (0, 1 << who, 0xF ^ 1 << who, 0xF), (0, 1, 3)):
        for mine, theirs, dead in itertools.product(subsets, subsets, subsets):
            alive = 0xF ^ dead
            lay(preq, reveal, alive)
            state["team"] = mine | 1 << who
            for w in others:
                if site == "C" and mine >> w & 1:
                    h.w32(LEADERS + who * LEADER + 0x74 + 4 * w, 2)
                if theirs >> w & 1:
                    h.w32(LEADERS + w * LEADER + 0x74 + 4 * who, 2)
            this = LEADERS + who * LEADER
            if site == "C":
                h.call(CENSUS, (), ecx=this)
            else:
                h.w32(0xC0618C, objects)
                h.call(INIT, (who, 0, 0), ecx=this)
            print(site, who, preq, reveal, mine, theirs, alive, "->", mask(who))
    # `set_diplo`: every change of level, each side's corner its own, over three prior masks a side.
    a, b = 1, 2
    for was, level, preq, reveal in itertools.product(range(3), range(3), (0, 2, 4, 6), (0, 1)):
        for ma, mb in itertools.product((2, 6, 0x8F), (4, 6, 0xF8)):
            lay(preq, reveal, 0xF)
            h.w32(console + 0x298, a)
            for p, q, m in ((a, b, ma), (b, a, mb)):
                h.w32(LEADERS + p * LEADER + 0x74 + 4 * q, was)
                h.w8(LEADERS + p * LEADER + MASK, m)
            h.call(SET_DIPLO, (b, level), ecx=LEADERS + a * LEADER)
            print("D", a, b, was, level, preq, reveal, ma, mb, "->", mask(a), mask(b))


if __name__ == "__main__":
    main(sys.argv)
