#!/usr/bin/env python3
"""Every train key under every modifier, on the building its entry names.

    uv run --locked --project tools/emu python tools/recomp/shift_train.py <install> <frame-snapshot.bin> <inputs>

`window_keys.py`'s rig and its stimuli (`<inputs>`, that file's own), one row
a press, run live: the binding's entry, the modifiers, the entry `KeyMap::lookup`
found (-1 none), its option, and `issue_queue_up`'s type and number. See
CLIENT_INPUT §121. Keep the output out of git.
"""
import sys

from window_keys import Original

TRAIN = 0x2F


def main(install, packet, inputs):
    r = Original(install, packet)
    for line in open(inputs):
        f = line.split()
        entry, key = int(f[0]), int(f[1])
        option = r.s.mem.s16(r.keymap + 4 * entry)
        if option != TRAIN:
            continue
        for mods in range(8):
            f[1] = str(key & 0xFFFF | mods << 16)
            calls, stop = (a := r.staged("live", " ".join(f)))[1], a[-1]
            found = calls.get("entry", (-2,))[0]
            of = r.s.mem.s16(r.keymap + 4 * found) if found >= 0 else -1
            queue = ",".join(map(str, calls.get("queue", ()))) or "-"
            print(entry, "".join(c for b, c in enumerate("sca") if mods >> b & 1) or "-",
                  found, of, queue, stop.replace(" ", "_"), sep="\t")


if __name__ == "__main__":
    main(*sys.argv[1:])
