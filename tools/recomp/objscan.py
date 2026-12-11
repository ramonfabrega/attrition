#!/usr/bin/env python3
"""objscan.py — every live object in a packet, one line each.

    python3 tools/recomp/objscan.py <frame-snapshot.bin> [--types LO-HI] [--who N]

Walks the original's `objects` lists (`0xc0ab70 + who × 0x1c`: the count at
`+8`, the pointer array at `+0x14`), keeping an object when its flags byte
`+8` has bit 0 set, its owner byte `+9` is `who` and its short `+0xa` is its
own slot. Each line is `who o type flags addr`: the type is the
`TypeIndex` at `+0x18 → +4`, the flags the byte at `+8`, both in hex.
`--types` keeps the types in `[LO, HI]` (`0x19e-0x21e`, the build types).

The shape items 4853 and 4873 each wrote by hand; item 5174's is the third
use (CLAUDE.md, a probe shape graduates). A reading instrument: nothing
here is a source, and the packet never enters the repository.
"""
import struct
import sys

sys.path.insert(0, __file__.rsplit('/', 1)[0])

OBJECTS = 0xC0AB70
STRIDE = 0x1C
PLAYERS = 9


def walk(snap, who_only=None):
    """Yield `(who, o, type, flags, addr)` for every live object."""
    for who in range(PLAYERS):
        if who_only is not None and who != who_only:
            continue
        base = OBJECTS + who * STRIDE
        try:
            count = snap.u32(base + 8)
            array = snap.u32(base + 0x14)
        except KeyError:
            continue
        for o in range(count):
            try:
                addr = snap.u32(array + 4 * o)
                if not addr:
                    continue
                flags, owner = snap.read(addr + 8, 2)
                slot = struct.unpack('<h', snap.read(addr + 0xA, 2))[0]
                if not flags & 1 or owner != who or slot != o:
                    continue
                ty = snap.u32(snap.u32(addr + 0x18) + 4)
            except KeyError:
                continue
            yield who, o, ty, flags, addr


def parse(argv):
    if not argv:
        print(__doc__.strip().splitlines()[2].strip(), file=sys.stderr)
        raise SystemExit(64)
    path, lo, hi, who = argv[0], None, None, None
    rest = argv[1:]
    while rest:
        key = rest.pop(0)
        if key == '--types':
            a, b = rest.pop(0).split('-')
            lo, hi = int(a, 0), int(b, 0)
        elif key == '--who':
            who = int(rest.pop(0), 0)
        else:
            raise SystemExit(f'unknown argument {key}')
    return path, lo, hi, who


def main(argv=None):
    path, lo, hi, who = parse(sys.argv[1:] if argv is None else argv)
    from snapshot import Snapshot
    snap = Snapshot(path)
    for w, o, ty, flags, addr in walk(snap, who):
        if lo is not None and not lo <= ty <= hi:
            continue
        print(f'{w} {o} {ty:#x} {flags:#04x} {addr:08x}')


if __name__ == '__main__':
    main()
