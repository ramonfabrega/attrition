#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["unicorn==2.1.4", "capstone==5.0.3"]
# ///
"""candidates.py — `Leader::produce_building`'s compare list, call by call, on one packet.

    uv run tools/recomp/candidates.py <exe> <frame-snapshot.bin> <calls.tsv> <theirs.tsv> [--max-insns N]

Item 5008 (`docs/RECGAME.md` §22). `step4.py --entry 6e1400 --hook 6e23e7`
for many calls on one load: each line of `calls.tsv` (`who t near escrow`,
written by `rondata`'s candidates test from our walk's state on the packet's
frame) enters `produce_building(t, near, escrow)` on seat `who`'s leader
(`leaders` is a static `Leader[9]` at `0xe3a390`, stride `0x6eec`, the
type's size; seat 2 is item 4999's `0xe48168`), and every pass over the
spiral's `cmp ebx, [ebp-0x3c]` at `006e23e7` — the candidate's score
against the best so far — is written as `cmp x y score` (the cell is
`[ebp-0x2c]`, `[ebp-0x14]`, held in `ecx` and `eax` there). Every byte a
call writes is put back before the next, so each call runs on the packet
as it was.

`theirs.tsv`: `# frame <logger frame> <snapshot sha-less name>`, then per call
`call who t near escrow ret stop` and its `cmp` lines, then a `site t x y`
line when the call reached `Objects::init_build` (`006e2ca3`; item 5011). A `stop` of
`before-tail:…` is a call that stopped before the spiral's common tail
(`006e25d9`): its list is not whole, and the test counts it apart. Nothing it
writes enters the repository.
"""
import os
import struct
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "emu"))
sys.path.insert(0, HERE)

PRODUCE_BUILDING = 0x006E1400
COMPARE = 0x006E23E7
TAIL = 0x006E25D9  # the spiral's and the oil arm's common tail: the list is whole
# `call Objects::init_build` (item 5011): the site, `(who, t, x, y, ..)` on the
# stack. The oil well's arm (`param_1 == 0x1a5`, `006e1730`–) walks the
# leader's oil patches, compares nothing and comes here without `TAIL`: the
# call has chosen, so its list is whole too.
INIT_BUILD = 0x006E2CA3
LEADERS, LEADER_SIZE = 0x00E3A390, 0x6EEC


def main(argv):
    if len(argv) < 5:
        print(__doc__)
        return 2
    exe, snap_path, calls_path, out_path = argv[1:5]
    max_insns = 20_000_000
    if "--max-insns" in argv:
        max_insns = int(argv[argv.index("--max-insns") + 1])
    import callfn
    from difftest import EmuMachine, load_into_unicorn
    from image import Image
    from snapshot import Snapshot
    from step4 import FRAME_STACK, FRAME_STACK_SIZE, Stubs, find_teb, set_fs
    from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE, UcError
    from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP

    calls = []
    with open(calls_path) as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            who, t, near, escrow = (int(x) for x in line.split()[:4])
            calls.append((who, t, near, escrow))

    pe = Image(exe)
    image = callfn.Image(exe)
    snap = Snapshot(snap_path)
    m = EmuMachine(image, pe.imports())
    load_into_unicorn(m, image, snap)
    m.patch_iat()
    uc = m.uc
    stubs = Stubs(uc)
    (teb, _pid, _tid), _ = find_teb(snap, snap.thread)
    if teb is not None:
        set_fs(uc, teb)
        # The packet's TEBs sit inside `callfn`'s own stack mapping
        # (`0x7ff00000`, 1 MiB), so `load_into_unicorn` skips their range and
        # `fs:` read zeros: `BuildTypeData::calc_gather`'s function-local
        # static guard (`mov edx, fs:[0x2c]; mov eax, [edx]` at `0063aff7`)
        # faulted at `0063affe` on address 0 (parked 5008a; item 5011). This
        # tool never runs on that stack, so the thread's TEB page is written
        # over it from the packet.
        if callfn.STACK_BASE <= teb < callfn.STACK_BASE + callfn.STACK_SIZE:
            uc.mem_write(teb, snap.read(teb, 0x1000))
    uc.mem_map(FRAME_STACK, FRAME_STACK_SIZE)
    state = dict(stop=None, insns=0)

    from step4 import STUBS

    def on_stub(uc, address, size, _):
        name = m.stubs.get(address, "?")
        if not stubs.handle(name):
            state["stop"] = f"import:{name}"
            uc.emu_stop()

    uc.hook_del(m.stub_hook)
    uc.hook_add(UC_HOOK_CODE, on_stub, begin=STUBS, end=STUBS + 0xFFF)

    undo = []

    def on_write(uc, access, address, size, value, _):
        undo.append((address, bytes(uc.mem_read(address, size))))

    uc.hook_add(UC_HOOK_MEM_WRITE, on_write)

    seen = []

    def on_compare(uc, address, size, _):
        seen.append((uc.reg_read(UC_X86_REG_ECX), uc.reg_read(UC_X86_REG_EAX), uc.reg_read(UC_X86_REG_EBX)))

    uc.hook_add(UC_HOOK_CODE, on_compare, begin=COMPARE, end=COMPARE)
    tail = [False]

    def on_tail(uc, address, size, _):
        tail[0] = True

    uc.hook_add(UC_HOOK_CODE, on_tail, begin=TAIL, end=TAIL)
    site = []

    def on_init_build(uc, address, size, _):
        tail[0] = True
        sp = uc.reg_read(UC_X86_REG_ESP)
        _who, t, x, y = struct.unpack("<IIII", bytes(uc.mem_read(sp, 16)))
        site.append((t, x, y))

    uc.hook_add(UC_HOOK_CODE, on_init_build, begin=INIT_BUILD, end=INIT_BUILD)

    def s32(v):
        return v - (1 << 32) if v & 0x8000_0000 else v

    t0 = time.perf_counter()
    with open(out_path + ".part", "w") as out:
        out.write(f"# frame {snap.frame} {os.path.basename(os.path.dirname(os.path.dirname(snap_path)))}\n")
        for k, (who, t, near, escrow) in enumerate(calls):
            this = LEADERS + who * LEADER_SIZE
            esp = FRAME_STACK + FRAME_STACK_SIZE - 0x100
            uc.mem_write(esp, struct.pack("<IIII", callfn.SENTINEL, t, near, escrow))
            del undo[:]  # the stack's own write above is not the packet's
            seen.clear()
            site.clear()
            tail[0] = False
            uc.reg_write(UC_X86_REG_ESP, esp)
            uc.reg_write(UC_X86_REG_ECX, this)
            state["stop"] = None
            try:
                uc.emu_start(PRODUCE_BUILDING, callfn.SENTINEL, count=max_insns)
                eip = uc.reg_read(UC_X86_REG_EIP)
                stop = state["stop"] or ("returned" if eip == callfn.SENTINEL else f"cap@{eip:08x}")
            except UcError as e:
                stop = f"fault:{e}".replace(" ", "_")
            ret = s32(uc.reg_read(UC_X86_REG_EAX))
            if not tail[0] and stop != "returned":
                stop = f"before-tail:{stop}:{uc.reg_read(UC_X86_REG_EIP):08x}"
            out.write(f"call\t{who}\t{t}\t{near}\t{escrow}\t{ret}\t{stop}\n")
            for x, y, score in seen:
                out.write(f"cmp\t{s32(x)}\t{s32(y)}\t{s32(score)}\n")
            for st, x, y in site:
                out.write(f"site\t{s32(st)}\t{s32(x)}\t{s32(y)}\n")
            for address, old in reversed(undo):
                uc.mem_write(address, old)
            del undo[:]
            if (k + 1) % 50 == 0:
                print(f"{k + 1} of {len(calls)} calls, {time.perf_counter() - t0:.0f}s", flush=True)
    os.replace(out_path + ".part", out_path)
    print(f"{len(calls)} calls in {time.perf_counter() - t0:.1f}s -> {out_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
