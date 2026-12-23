#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""sweep_leader_set_diplo.py — an alliance's `Leader::set_diplo@006ec6a0`, whole (item 5549, on hooks.py; the rig is
reader B's of the pass of 2026-12-22, its B6).

    uv run tools/emu/sweep_leader_set_diplo.py <install>/riseofnations.exe

`__thiscall` on leader `a` with `(b, 2)`: `Leader::victory`, `Leader::defeat`, `Game::check_victory` and
`LeaderData::is_ally` run as they stand, every other direct callee answers 0 at its own `ret` (`STUBS`, read off the
listing by `hooks.retimm`). `defeat_by` is one of them, so `defeated_by` is not in a row. Rows: four seats, every
alliance graph, every mask of the living, no human, human 0 and human 2, every ordered pair of living leaders not yet
allied (4,608); then 4,000 random ones of eight seats. A dead leader is seated and defeated (`flags` 0x41).
Row: `<n> <a> <b> <alive mask> <human mask> <ally row mask>×n -> <over> <won|fell<<1|(victory+16)<<2|(defeat+16)<<8>×n`,
the two types −9 where nothing wrote them.
"""
import itertools
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hooks import Harness  # noqa: E402

SET_DIPLO, BIT_SET = 0x6EC6A0, 0x450360  # `BitMask<256>::set`, which `semaphore` bit 0x16 goes through
LEADERS, LEADER = 0xE3A390, 0x6EEC
STUBS = {
    0x43ED10: 2, BIT_SET: 2, 0x5833E0: 0, 0x583430: 0, 0x591CE0: 0, 0x5E3860: 0, 0x620B60: 1, 0x6D0220: 1,
    0x6D1C80: 2, 0x6D5240: 1, 0x6DAA70: 1, 0x6DB810: 1, 0x6E11E0: 2, 0x6E33A0: 2, 0x6EBE90: 1, 0x6EE1D0: 1,
    0x6EE250: 0, 0x6EE290: 0, 0x6F2F90: 1, 0x6F30F0: 1, 0x7AF660: 3, 0x7E9A50: 3, 0x7E9FB0: 10, 0x8107D0: 5,
    0x957AB0: 1, 0x97F770: 1, 0x9B7D30: 0, 0x9B7DE0: 0, 0x9B8AC0: 0, 0xA1B010: 4, 0xA1B260: 3, 0xA1CD60: 2,
    0xA1CF40: 0, 0xA1EE30: 0, 0xA1EEB0: 1, 0xA54740: 0, 0xA54780: 0, 0xA552C0: 0,
}


def main(argv):
    h = Harness(argv[1], {a: (f"{a:06x}", n) for a, n in STUBS.items()})
    uc = h.m.uc
    game, console, objects, script, consts = (h.alloc(n) for n in (0x4000, 0x400, 0x400, 0x400, 0x2000))
    for at, v in ((0xC061EC, game), (0xC061E8, game), (0xC061E0, LEADERS), (0xC06210, console), (0xC0618C, objects),
                  (0xC061F0, consts), (0xC0620C, script)):
        h.w32(at, v)
    h.w32(consts + 0xD14, 1000)

    def row(n, ally, alive, human, a, b):
        uc.mem_write(LEADERS, b"\0" * (LEADER * 8))
        uc.mem_write(game, b"\0" * 0x1000)
        for w in range(8):
            p = LEADERS + w * LEADER
            h.w32(p + 8, w)
            h.w32(p + 0x7D8, -9)
            h.w32(p + 0x7DC, -9)
            h.w32(p, 0 if w >= n else 3 if alive >> w & 1 else 0x41)
            for k in range(8):
                h.w32(p + 0x74 + 4 * k, 0 if k == w else 2 if w < n and ally[w] >> k & 1 else 1)
            if w < n:
                seat = game + 0x74 + 0x8C * w
                h.w16(seat, 1 | (human >> w & 1) << 2)
                h.w8(seat + 3, w)
        h.w32(console + 0x298, a)
        h.calls.clear()
        h.edxs.clear()
        h.call(SET_DIPLO, (b, 2), ecx=LEADERS + a * LEADER, max_insns=2_000_000)
        out = []
        for w in range(n):
            p = LEADERS + w * LEADER
            f = h.r32(p)
            out.append(f >> 5 & 1 | (f >> 6 & 1) << 1 | (h.r32(p + 0x7D8) + 16) << 2 | (h.r32(p + 0x7DC) + 16) << 8)
        over = uc.mem_read(game + 0x822, 1)[0] & 0x40 or any(
            c[0] == f"{BIT_SET:06x}" and c[2][0] == 0x16 for c in h.calls)
        print(n, a, b, alive, human, *ally, "->", int(bool(over)), *out)

    def graph(n, bits):
        rows = [0] * n
        for (i, j), v in zip(itertools.combinations(range(n), 2), bits):
            rows[i] |= v << j
            rows[j] |= v << i
        return rows

    def asked(n, ally, alive, a, b):
        return alive >> a & 1 and alive >> b & 1 and not ally[a] >> b & 1

    for bits in itertools.product((0, 1), repeat=6):
        ally = graph(4, bits)
        for alive in range(16):
            for human in (0, 1, 4):
                for a, b in itertools.permutations(range(4), 2):
                    if asked(4, ally, alive, a, b):
                        row(4, ally, alive, human, a, b)
    rng, left = random.Random(5549), 4000
    while left:
        p = rng.choice((0.3, 0.6, 0.85))
        ally = graph(8, [int(rng.random() < p) for _ in range(28)])
        a, b = rng.sample(range(8), 2)
        alive = sum((rng.random() < 0.75) << w for w in range(8))
        human = sum((rng.random() < 0.2) << w for w in range(8))
        if asked(8, ally, alive, a, b):
            row(8, ally, alive, human, a, b)
            left -= 1


if __name__ == "__main__":
    main(sys.argv)
