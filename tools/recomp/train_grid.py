#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4"]
# ///
"""train_grid.py — the cells of a building's own options window, in every age.

    RON_TRAIN_CASES=<new.inputs> zsh tools/check.sh test --release -p client --bins -- the_window_s_cells_are
    uv run --locked --project tools/emu python tools/recomp/train_grid.py <install> <frame-snapshot.bin> <new.inputs> <new.tsv>

Item 5676's oracle (`docs/CLIENT_INPUT.md` §158): `BuildOut::make_options@
00629ed0` run whole for the nine types `IFaceMain::update_visibility@00809980`
gives `iface_options_building`, on slot 1's buildings of run1164's packet given
the type, finished and not, with nothing queued in any of the slot's (its own
Airbase holds three Bombers, which `researching` answers for). An input line is an age, its
`LeaderData::tribe` and the types had, a bit each by `TypeIndex`, as ours' test
poses them, then the lobby's `starting_technology` and `ending_technology`
(run1164's is held at the Modern Age); all are poked from it. A row:

    age type active option x y of disable

in the order of the adds, and a run that does not return is a row of option -1.
A reading instrument: nothing here is a source.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import recall_keys as rk  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from window_keys import Original, word  # noqa: E402

MAKE_OPTIONS = 0x629ED0
# `LeaderData`: `tribe`, the bytes of `tech` and `obs_flags`, `data_encrypted`
# (`ages` at `+0xdc`, under its mask).
TRIBE, HAD, OBS, SECRET, AGES, MASK = 0xC, 0x6C18, 0x6D00, 0x6EB8, 0xDC, 0x62766
# `Game::info` (`+0xc`), its `+0x18`: the lobby's first and last ages.
STARTING, ENDING = 0xC + 0x18 + 0x10, 0xC + 0x18 + 0x12
TYPES = (0x1AB, 0x1AC, 0x1AD, 0x1AE, 0x1AF, 0x1B0, 0x1B1, 0x1B2, 0x1BF)
BODY = 2013  # slot 1's Barracks
QUEUED = 0x82  # `BuildData`'s count of its queue


def main(argv):
    if len(argv) != 4:
        sys.exit(__doc__)
    install, packet, cases, out = argv
    r = Original(install, packet)
    s, m = r.s, r.s.mem
    opt, leader = r.options, r.leader + rk.LEADER_SIZE
    adds, group = m.u32(opt + 0x10), s.groups + GROUP_SIZE
    mine = rk.objects_of(m, s.g["objects"], 1)
    at = {o[0]: o for o in mine}[BODY][2]
    idle = [(o[2] + QUEUED, bytes(1)) for o in mine if o[0] >= 2000]
    flags = m.u32(at + 8)
    live = (s.semaphore, bytes([s.held_semaphore & ~0x56]))
    print("the packet's lobby, first and last age:", *(m.u32(s.game + a) & 0xFF for a in (STARTING, ENDING)))
    failed = 0
    with open(cases) as f, open(out, "x") as o:
        for line in f:
            age, tribe, had, first, last = line.split()
            had = bytes.fromhex(had)
            for ty in TYPES:
                for active in (1, 0):
                    pokes = r.base + s.seat(1) + idle + [
                        (group + 0xC, word(1)), (group + 0x49, bytes([1, 1])), (group + 0x8CC, struct.pack("<h", BODY)), live,
                        (opt + 0x74, word(0)), (opt + 0x20, word(0)), (opt + 0x90, word(1)),
                        (at + 0x18, word(m.u32(r.types + 4 * ty))), (at + 8, word(flags & ~4 | 4 * active)),
                        (leader + TRIBE, word(int(tribe))), (leader + HAD, had), (leader + OBS, bytes(len(had))),
                        (m.u32(leader + SECRET) + AGES, word(int(age) ^ MASK)),
                        (s.game + STARTING, bytes([int(first)])), (s.game + ENDING, bytes([int(last)]))]
                    stop, (n, rows) = r.rig.run(MAKE_OPTIONS, at, [], pokes, [(opt + 0x20, 4), (adds, 2000)])
                    if stop != "stopped: the frame returned":
                        failed += 1
                        print(f"{age}\t{ty}\t{active}\t-1\t0\t0\t-1\t0", file=o)
                        print(age, hex(ty), active, stop)
                        continue
                    for i in range(struct.unpack("<i", n)[0]):
                        option, of, _count, disable, x, y = struct.unpack_from("<iiiibb", rows, 20 * i)
                        print(age, ty, active, option, x, y, of, disable, sep="\t", file=o)
    sys.exit(failed != 0)


if __name__ == "__main__":
    main(sys.argv[1:])
