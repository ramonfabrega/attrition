#!/usr/bin/env python3
"""right_pick.py — the original's right button on the main view with a pick armed or a ping held, on a packet.

    uv run --locked --project tools/emu python tools/recomp/right_pick.py <install> <frame-snapshot.bin> <out.tsv>

Item 5645's oracle (`docs/CLIENT_INPUT.md` §147), slot 1 seated, on
`two_presses.Presses`. The right press is `Console::down@007cd8f0(x, y, 1)`,
its release `Console::on_right_up@007cd3c0(x, y)`, with `right_click@007c4e70`,
`execute_at_cursor`, `picked_spot` and `Options::reset` run under them.
**Answered**: `TerrainOut::convert_mouse_to_terrain`, which writes nothing, so
the ground points are the pokes' (`PRESS`, `RELEASE`); `left_click@007c3bc0`
where no pick is armed (its pick walk loads art no packet holds), recorded, and
run where one is; the sound and the message window. Three tables:

- `pick`: each pick by the profile's `prefs & 0x20`, clear and set, by the
  event: `click` (press and release), `drag` (`clicking` 0 between them, what
  `on_mouse_move` :166 writes past the slop), `call` (`right_click` entered
  itself), and by the selection, the pick's own or `empty`.
- `ping`: the left press with `OPTION_PING` armed (`dragging` 4), then the
  right press and the two releases in either order; `moved` is `clicking` 0
  before the first release, `Escape` `selecting_spot` 0 before it.

    table  pick  prefs20  event  selection  data  armed  option  mode  drop_type  dragging  calls  stop

- `move` (item 5666, §153): one `Console::on_mouse_move@007cef20` with each
  pick armed, by `dragging` as it stood and by the selection: the pick's own,
  `empty`, `dead` (its members' live bit, `+8 & 1`, clear) and `dead+1` (the
  same with a live member of `BESIDE` with them). `num` is the group's
  count after.

`armed` is `selecting_spot` after. The object under the pointer is none: the
select box is put off the view after the press. A reading instrument: nothing
here is a source, and neither the packet nor the TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import mouse_capture as mc  # noqa: E402
from two_presses import OPTION_PING, SEAT, Presses, word  # noqa: E402
from box_walk import PREFS  # noqa: E402
from map_pick import ARMS, OPTION, SELECTING  # noqa: E402
from panels import GROUP_SIZE  # noqa: E402
from right_drag import CLICKING, DRAGGING, SELECT_X  # noqa: E402

DOWN, LEFT_UP, RIGHT_UP, RIGHT_CLICK, LEFT_CLICK = 0x7CD8F0, 0x7CDE90, 0x7CD3C0, 0x7C4E70, 0x7C3BC0
MOVE = 0x7CEF20
MODE, DROP_TYPE = 0x74, 0xB0
DRAG_X, DRAG_X2 = 0x308, 0x310
PIXEL, PRESS, RELEASE = (500, 400), (24990, 24845), (25990, 24845)
OFF_VIEW = (-4000, -4000)
WATCHED = {0x72C040: "reset", 0x721C40: "picked_spot", 0x7C6630: "execute_at_cursor", RIGHT_CLICK: "right_click",
           LEFT_CLICK: "left_click"}
# The site: option 0 with a type to drop, a Citizen selected.
PICKS = [(n, o, obj, b, m, -1) for n, o, obj, b, m in ARMS] + [
    ("garrison", 26, 0, 0, [88], -1), ("site", 0, 0, 0, [1], 0x1A2), ("ping", OPTION_PING, 0, 0, [88], -1)]


OBJECTS = 0xC0AB70
# Live members of slot 1 to stand beside the dead ones: a unit's group's and a building's.
BESIDE = [(1, 88), (2000, 2001)]


def live_bit(p, o):
    """The poke that clears object `o` of the seat's live bit."""
    at = p.r.u32(p.r.u32(OBJECTS + 0x14 + SEAT * 0x1C) + 4 * o) + 8
    return at, bytes([p.r.u32(at) & 0xFE])


class Buttons(Presses):
    def __init__(self, install, packet):
        mc.STUBS.pop(LEFT_CLICK)
        super().__init__(install, packet)
        self.seen = []
        for va, name in WATCHED.items():
            self.hook(va, lambda _uc, n=name: self.seen.append(n))
        self.hook(LEFT_CLICK, lambda uc: self.r.i32(self.options + SELECTING) or self.ret(uc, 2))

    def go(self, pokes, steps):
        """`steps`: `(function, this, arguments)` calls and `(address, bytes)` pokes."""
        r, s = self.r, self.seat
        r.reset()
        self.seen.clear()
        for a, v in s.seat(SEAT) + [(s.package + 0x10, bytes(2))] + pokes:
            r.page_in(a, len(v))
            r.uc.mem_write(a, v)
        stop = "returned"
        try:
            for step in steps:
                if len(step) == 2:
                    r.uc.mem_write(*step)
                else:
                    r.m.call(step[0], step[2], ecx=step[1], max_insns=20_000_000)
        except RuntimeError as e:
            stop = str(e)[:90]
        n = struct.unpack("<h", r.uc.mem_read(s.package + 0x10, 2))[0]
        data = bytes(r.uc.mem_read(s.package + 0x12, max(0, min(n, 120)))).hex() or "-"
        after = [r.i32(self.options + at) for at in (SELECTING, OPTION, MODE, DROP_TYPE)]
        return [data, *after, r.i32(s.console + DRAGGING), " ".join(self.seen) or "-", stop]


def main(argv):
    if len(argv) != 3:
        sys.exit(__doc__)
    install, packet, out = argv
    p = Buttons(install, packet)
    con, held = p.seat.console, p.r.u32(PREFS)
    print(f"the packet's prefs {held:#x}, its 0x20 {held & 0x20:#x}")
    group = p.seat.groups + SEAT * GROUP_SIZE
    off = (con + SELECT_X, struct.pack("<iiii", *OFF_VIEW * 2))
    points = (con + DRAG_X, struct.pack("<iiii", *PRESS, *PRESS))
    release = (con + DRAG_X2, struct.pack("<ii", *RELEASE))
    right_down, right_up = (DOWN, con, (*PIXEL, 1)), (RIGHT_UP, con, PIXEL)
    left_down, left_up = (DOWN, con, (*PIXEL, 0)), (LEFT_UP, con, PIXEL)
    moved, escape = (con + CLICKING, word(0)), (p.options + SELECTING, word(0))
    rows, bad = [], 0

    def base(option, obj, b, members, drop, prefs20):
        return [(group + 0xC, word(len(members))), (group + 0x49, bytes([b, SEAT])),
                (group + 0x8CC, b"".join(struct.pack("<h", m) for m in members)),
                (p.options + SELECTING, word(int(option is not None))), (p.options + OPTION, struct.pack("<ii", option or 0, obj)),
                (p.options + MODE, word(1)), (p.options + DROP_TYPE, word(drop)), (con + DRAGGING, word(0)), (con + CLICKING, word(0)),
                (PREFS, word(held & ~0x20 | (0x20 if prefs20 else 0))),
                (p.seat.semaphore, bytes([p.seat.held_semaphore & ~0x56])), points, off]

    def row(*head, pokes, steps):
        nonlocal bad
        got = p.go(pokes, steps)
        bad += got[-1] != "returned"
        rows.append("\t".join(map(str, (*head, *got))))
        print(rows[-1], flush=True)

    events = {"click": [right_down, off, right_up],
              "drag": [right_down, off, moved, release, right_up],
              "call": [(RIGHT_CLICK, con, ())]}
    for name, option, obj, b, members, drop in PICKS:
        for prefs20 in (0, 1):
            for event, steps in events.items():
                for sel, m in (("own", members), ("empty", [])):
                    row("pick", name, prefs20, event, sel, pokes=base(option, obj, b, m, drop, prefs20), steps=steps)
    orders = {"left up": [left_down, left_up],
              "right down, right up, left up": [left_down, right_down, off, right_up, left_up],
              "right down, left up, right up": [left_down, right_down, off, left_up, right_up],
              "right down, moved, left up, right up": [left_down, right_down, off, moved, left_up, right_up],
              "right down, moved, right up, left up": [left_down, right_down, off, moved, right_up, left_up],
              "right down, Escape, left up, right up": [left_down, right_down, off, escape, left_up, right_up],
              "right down, Escape, right up, left up": [left_down, right_down, off, escape, right_up, left_up],
              "left down, armed, left up": [escape, left_down, off, (p.options + SELECTING, word(1)), left_up],
              "right first: left down, left up, right up": [right_down, left_down, off, left_up, right_up],
              "right first: left down, right up, left up": [right_down, left_down, off, right_up, left_up]}
    for prefs20 in (0, 1):
        for event, steps in orders.items():
            for sel, m in (("own", [88]), ("empty", [])):
                row("ping", "ping", prefs20, event, sel, pokes=base(OPTION_PING, 0, 0, m, -1, prefs20), steps=steps)
    for name, option, obj, b, members, drop in PICKS:
        if option is None:
            continue
        for dragging in (0, 1, 2, 3, 4):
            for sel, m in (("own", members), ("empty", []), ("dead", members), ("dead+1", members + [o for o in BESIDE[b] if o not in members][:1])):
                gone = [live_bit(p, o) for o in members] if sel.startswith("dead") else []
                row("move", name, 0, f"dragging {dragging}", sel, pokes=base(option, obj, b, m, drop, 0)
                    + [(con + DRAGGING, word(dragging))] + gone, steps=[(MOVE, con, PIXEL)])
                rows[-1] += f"\tnum {p.r.i32(group + 0xC)}"
    with open(out, "w") as f:
        f.write("# table\tpick\tprefs20\tevent\tselection\tdata\tarmed\toption\tmode\tdrop_type\tdragging\tcalls\tstop\n")
        f.write("\n".join(rows) + "\n")
    print(f"{len(rows)} rows to {out}; {bad} run(s) that did not return")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
