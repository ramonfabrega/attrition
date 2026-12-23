#!/usr/bin/env python3
"""minimap_quad.py — the minimap's hit-test quad on a map of any size, by the original.

    uv run --locked --project tools/emu python tools/recomp/minimap_quad.py <install> [<from> <to>]

Item 5576's oracle (`docs/CLIENT_INPUT.md` §130). `WorldMap::
compute_fog_destination_verts@008cbcd0` writes `mouse_check_verts` from
`MiscAccess::world_to_console@00583840` of the map's four corners under the
minimap's own camera at every layout. No packet is read: on
`camera_oracle.py`'s machine (its stubs, all device uploads and libm),
`World`'s two extents are poked, `WorldMap::init_camera@008cbb10` runs whole
on a zeroed `WorldMap`, then `Camera::update_transforms@008430a0`, and the
four corners are asked of `world_to_console` with the window's 317 by 159.

A line a size, `<from>` to `<to>` cells a side (default 30 to 120):

    <cells>  <zoom, the camera's, as bits>  <top> <right> <bottom> <left>

the corners in the window's own pixels. Set by hand, as the
layout and both packets hold them: `view_ratio` 1, `parallel` 1 and `parallel_distance` the zoom; and the
near and far planes, which reach depth alone, at 1 and 2. `column.Mem` on a packet holds the
same at `WorldMap +0x808 +0x2f0` and `+0xb90`: run1164 (60 cells) and
run2268 (90 cells) are the two sizes the archive has.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "render"))
import camera_oracle as co  # noqa: E402

INIT_CAMERA, WORLD_TO_CONSOLE = 0x8CBB10, 0x583840
WORLDC = 0xC061D0  # `GameAccessConst::worldc`, whose object starts with its cells each way
UPDATE_ARRAY = 0xC8D5F8  # `HierObj::update_array`: its count, its room and its list at +4, +8 and +0x10
TIME_GET_TIME = 0xac5460  # the import's slot
CAM, ZOOM = 0x808, 0x2F0
WINDOW = (317, 159)


def main(argv):
    if len(argv) not in (2, 4):
        print(__doc__)
        return 2
    lo, hi = map(int, argv[2:4]) if len(argv) == 4 else (30, 120)
    o = co.Oracle(os.path.join(argv[1], "riseofnations.exe"))
    h = o.h
    world = h.alloc(0x100)
    h.w32(WORLDC, world)
    # `Camera::clear` stamps its scroll clock.
    h.w32(TIME_GET_TIME, h.stub("timeGetTime", 0, 0))
    # The scale and the console's offset `update_transforms` reads.
    h.w32(co.CAMERA_SCALE, co.fbits(1.0))
    h.w32(UPDATE_ARRAY + 8, 0x100)
    h.w32(UPDATE_ARRAY + 0x10, h.alloc(0x400))
    for n in range(lo, hi + 1):
        h.w32(UPDATE_ARRAY + 4, 0)
        h.w32(world, n)
        h.w32(world + 4, n)
        wm = h.alloc(0x1400)
        h.m.uc.mem_write(wm, bytes(0x1400))
        cam = wm + CAM
        vt = h.alloc(0x40)
        for slot in range(16):
            h.w32(vt + 4 * slot, co.UPDATE_TRANSFORMS if slot == 2 else 0)
        h.w32(cam, vt)
        h.w32(co.MISC_CAMERA, cam)
        h.w32(co.ACTIVE_CAMERA, cam)
        h.w32(cam + 0x280, 1)
        h.w32(cam + 0x130, co.fbits(1.0))
        h.w32(cam + 0x134, co.fbits(2.0))
        h.w32(cam + 0x12C, co.fbits(45.0))
        h.w32(cam + 0x284, co.fbits(1.0))
        h.call(INIT_CAMERA, ecx=wm, max_insns=2_000_000)
        zoom = h.r32(cam + ZOOM)
        h.w32(cam + 0x284, zoom)
        # `init_camera` leaves the half; the layout writes 1 before it asks.
        h.w32(cam + 0x13C, co.fbits(1.0))
        h.call(co.UPDATE_TRANSFORMS, ecx=cam, max_insns=400_000)
        got = []
        for x, y in ((0, 0), (n * 768, 0), (n * 768, n * 768), (0, n * 768)):
            h.call(WORLD_TO_CONSOLE, (x, y, 0, *WINDOW), ecx=o.out, edx=o.out + 4)
            got.append(f"{h.r32(o.out)},{h.r32(o.out + 4)}")
        print(f"{n}  {zoom & 0xFFFFFFFF:#010x}  {' '.join(got)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
