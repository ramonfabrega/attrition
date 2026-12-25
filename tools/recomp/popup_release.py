#!/usr/bin/env python3
"""popup_release.py — a question left unanswered as the game ends: what its release issues, on a packet.

    uv run --locked --project tools/emu python tools/recomp/popup_release.py <install> <frame-snapshot.bin> <out.tsv>

Item 5667's oracle (`docs/CLIENT_INPUT.md` §154). `Game::process_end_game
@00591ce0` hides `popup` ahead of the end window, and `Window::hide
@00a54780` releases it as a modal window, which calls
`Popup::on_modal_end@007c13f0`. A row stands `popup` as the one modal window
with its `popup_id`, `extra_data` and `result`, and runs, whole:

- `hide`: `Window::hide(&popup)`, `process_end_game`'s call;
- `loop`: `EndGameWin::exec@0083bcc0`'s release loop, `0x83bd40` to
  `0x83bd77` (F10's way to the end window, with no `process_end_game`);
- `enter`: `Popup::on_key_click@007c1960(0, 0x0d)`, a person's own yes.

The ids: 0 a war, 1 an alliance broken, 2 a disband, 3 a resignation. `at`
is what the row pokes: `decided` is `semaphore[0] & 0x40`, `net` its bits 4
and 8 (`CommandManager::issue_resign@00941170` packs under either; clear in
every other row), `war`, `peace` and `allied` the pair's two diplo words 0, 1
and 2, `poor`
`LeaderData::afford_dow@006d5ce0` answering 0, `beaten` the console's leader
as `Leader::defeat@006ecb00` leaves its flags (bit 2 cleared, 0x40 set),
`they-beaten` the other's, `no-seat` the other's bit 1 cleared (the original
reports an error there, whose module the packet has not: it packs nothing).

Answered, never run: `Window::update_cursor`, `SoundGlobal::play` (its
category recorded). `Player::leave_game@006ee010` is answered in a solo
resignation's rows, and recorded. Everything else runs.

    how  id  result  at  package  sounds  calls  stop

A reading instrument: nothing here is a source, and neither the packet nor
the TSV enters the repository.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "emu")]

POPUP, HIDE, LOOP, LOOP_DONE, KEY = 0xEB4FD0, 0xA54780, 0x83BD40, 0x83BD77, 0x7C1960
MODAL, COUNT, STACK, CURRENT = 0xE334D8, 0xE33504, 0xE3339C, 0xE33530
RESULT, ID, EXTRA, WINDOW_FLAGS = 0x288, 0x18F8, 0x18FC, 0x8
OPTIONS = 0xC06204  # `MiscAccess::options`
LEADERS, LEADER, DIPLOS = 0xE3A390, 0x6EEC, 0x74
UPDATE_CURSOR, PLAY, LEAVE, AFFORD = 0xA502E0, 0x97F770, 0x6EE010, 0x6D5CE0
CALLS = {0x942200: "issue_declare", 0x6D4080: "LeaderOut::issue_declare", AFFORD: "afford_dow",
         0x941AD0: "issue_disband", 0x941170: "issue_resign", 0x6EDCB0: "Player::resign", LEAVE: "leave_game",
         0x7188C0: "Options::exec", 0x71DF20: "do_disband", 0x708290: "can_activate"}
WHOM = 1


def rows():
    for how in ("hide", "loop"):
        for pid in (0, 1, 2, 3):
            for result in (0, -1):
                for at in ("", "decided"):
                    yield how, pid, result, at
    for pid in (0, 1):
        for how in ("hide", "enter"):
            for at in ("war", "peace", "allied", "peace poor", "peace beaten", "peace they-beaten", "no-seat"):
                yield how, pid, 0, at
    for result in (0, -1):
        for at in ("net", "net decided"):
            yield "hide", 3, result, at


def main(argv):
    from box_walk import Rig
    from right_drag import Seat
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_ESP
    install, packet, out = argv
    s = Seat(install, packet, 0)
    rig, m, w = Rig(s), s.mem, lambda v: struct.pack("<I", v & 0xFFFFFFFF)
    calls, sounds = [], []
    for va, name in CALLS.items():
        rig.uc.hook_add(UC_HOOK_CODE, lambda _u, _a, _s, _d, n=name: calls.append(n), begin=va, end=va)

    def sound(uc, _a, _s, _d):
        sounds.append(struct.unpack("<I", uc.mem_read(uc.reg_read(UC_X86_REG_ESP) + 4, 4))[0])

    rig.uc.hook_add(UC_HOOK_CODE, sound, begin=PLAY, end=PLAY)
    leader = lambda p: LEADERS + p * LEADER
    assert [m.u32(leader(p) + 8) for p in (0, WHOM)] == [0, WHOM], "the leaders are not where they are read"
    print("flags", [hex(m.u32(leader(p))) for p in (0, WHOM)], "diplos", m.u32(leader(0) + DIPLOS + 4 * WHOM),
          m.u32(leader(WHOM) + DIPLOS))
    options = m.u32(OPTIONS)
    beaten = lambda p: (leader(p), w(m.u32(leader(p)) & ~2 | 0x40))
    lines = ["how\tid\tresult\tat\tpackage\tsounds\tcalls\tstop"]
    for how, pid, result, at in rows():
        calls.clear()
        sounds.clear()
        words = at.split()
        sem = s.held_semaphore & ~0x5C | (0x40 if "decided" in words else 0) | (0xC if "net" in words else 0)
        extra = 0 if pid in (2, 3) else WHOM
        pokes = s.seat(0) + [
            (UPDATE_CURSOR, b"\xc3"), (PLAY, b"\xc2\x04\x00"), (LOOP_DONE, b"\xc3"), (s.package + 0x10, bytes(2)),
            (POPUP + RESULT, w(result)), (POPUP + ID, w(pid)), (POPUP + EXTRA, w(extra)),
            (POPUP + WINDOW_FLAGS, w(m.u32(POPUP + WINDOW_FLAGS) | 1)), (MODAL, w(POPUP)), (COUNT, w(1)),
            (STACK, w(POPUP)), (CURRENT, w(0)), (s.semaphore, bytes([sem]))]
        if pid == 3:
            pokes.append((LEAVE, b"\xc2\x04\x00"))
        if pid == 2:
            # An option of the list carries the packet's last panel's
            # `disable`, on which `exec` returns: the list empty, 0.
            pokes.append((options + 0x20, w(0)))
        for word in words:
            pair = lambda v: [(leader(0) + DIPLOS + 4 * WHOM, w(v)), (leader(WHOM) + DIPLOS, w(v))]
            pokes += {"war": pair(0), "peace": pair(1), "allied": pair(2),
                      "poor": [(AFFORD, b"\x31\xc0\xc2\x0c\x00")],
                      "beaten": [beaten(0)], "they-beaten": [beaten(WHOM)],
                      "no-seat": [(leader(WHOM), w(m.u32(leader(WHOM)) & ~1))],
                      }.get(word, [])
        entry, this, args = {"hide": (HIDE, POPUP, []), "loop": (LOOP, 0, []), "enter": (KEY, POPUP, [0, 0x0D])}[how]
        stop, raw = rig.run(entry, this, args, pokes, [(s.package + 0x10, 0x80)])
        n = struct.unpack_from("<H", raw[0])[0]
        lines.append("\t".join([how, str(pid), str(result), at or "-", raw[0][2:2 + n].hex() or "-",
                                ",".join(map(hex, sounds)) or "-", " ".join(calls) or "-", stop]))
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(lines) - 1} rows", file=sys.stderr)
    bad = [ln for ln in lines[1:] if not ln.endswith("the frame returned")]
    print(f"{len(bad)} did not return", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
