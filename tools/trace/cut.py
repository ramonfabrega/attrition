#!/usr/bin/env python3
"""cut.py — a `rontrace.log` cut to a window of frames, read cold or warm
(item 5267; the shape items 5254, 5259 and 5264 each wrote by hand).

    python3 tools/trace/cut.py TAKE_DIR LO HI OUT_DIR

`report.py` loads a whole log as tuples, so an 8 GB take's log is too large
for it. The log is 32-byte records after a 32-byte header, and a record's
word 7 is its frame; records run in frame order. This writes `OUT_DIR/
rontrace.log`, the header and every record whose frame falls in `LO..=HI`,
and links the take's `rontrace.funcs` beside it, so `report.py
OUT_DIR/rontrace.log draws …` reads the window at once.

A frozen log (`freeze.py --logs`) is read from `rontrace.log.zst` through
`zstd -dc --long=31`, never thawed; a warm one is read in place. The read
stops at the first record past `HI`.
"""
import os
import struct
import subprocess
import sys


def s32(u):
    return u - (1 << 32) if u >= (1 << 31) else u


def records(take):
    plain = os.path.join(take, "rontrace.log")
    if os.path.isfile(plain):
        with open(plain, "rb") as f:
            yield from chunks(f)
        return
    cold = plain + ".zst"
    if not os.path.isfile(cold):
        sys.exit(f"no {plain} or {cold}")
    p = subprocess.Popen(["zstd", "-dc", "--long=31", cold], stdout=subprocess.PIPE)
    try:
        yield from chunks(p.stdout)
    finally:
        p.stdout.close()
        p.kill()
        p.wait()


def chunks(f, size=32 << 16):
    tail = b""
    while True:
        buf = f.read(size)
        if not buf:
            return
        buf = tail + buf
        whole = len(buf) - len(buf) % 32
        for i in range(0, whole, 32):
            yield buf[i:i + 32]
        tail = buf[whole:]


def main():
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    take, lo, hi, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    os.makedirs(out, exist_ok=True)
    it = records(take)
    head = next(it)
    if struct.unpack_from("<I", head)[0] != 0x544E4F52:
        sys.exit(f"{take}: not a rontrace.log")
    kept = 0
    with open(os.path.join(out, "rontrace.log"), "wb") as w:
        w.write(head)
        for rec in it:
            f = s32(struct.unpack_from("<I", rec, 28)[0])
            if f > hi:
                break
            if f >= lo:
                w.write(rec)
                kept += 1
    funcs = os.path.join(take, "rontrace.funcs")
    dst = os.path.join(out, "rontrace.funcs")
    if os.path.isfile(funcs) and not os.path.exists(dst):
        os.link(funcs, dst)
    print(f"{kept} records on frames {lo}..={hi} -> {out}/rontrace.log")


if __name__ == "__main__":
    main()
