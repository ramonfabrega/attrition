//! `Objects::add_ammo@00658b10` under the emulator against the port (item 2400; tools/sweep_gen.py, obj with windows).

#[allow(dead_code)]
fn rd(m: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(m[off..off + 4].try_into().expect("four bytes"))
}

#[allow(dead_code)]
fn wr(m: &mut [u8], off: usize, v: i32) {
    m[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// `Objects::add_ammo@00658b10`, run by `tools/emu/sweep_obj.py` on its row `objects_add_ammo` of
/// `tools/emu/sweep_obj.tsv` under unicorn (tools/emu): 16 random bytes of object, 1 argument(s), the global cell 0x00c0618c points at 512 random bytes; argument 0 names 16 random bytes; vtable slot +0x0 (1 args) stubbed; the import cell 0x00ac54f0 holds a stub (1 args); callee 0x0055d1b3 (5 args) stubbed; callee 0x00422300 (1 args) stubbed; callee 0x0067bbf0 (3 args) stubbed; the word at `c0+0x12c` points at 64 random bytes less `0` (placed); the word at `p1+0x0` points at 8 random bytes less `0` (placed); the word at `p1+0x4` points at 8 random bytes less `0` (placed); the word at `p1+0x8` points at 8 random bytes less `0` (placed); the word at `p1+0xc` points at 8 random bytes less `0` (placed); the word at `p1+0x10` points at 8 random bytes less `0` (placed); the word at `p1+0x14` points at 8 random bytes less `0` (placed); the word at `p1+0x18` points at 8 random bytes less `0` (placed); the word at `p1+0x1c` points at 8 random bytes less `0` (placed); stub 1 answers the address of 128 random bytes, a `p` window after the places; the stubbed vtable laid at `c0+0x11c`; stub 0 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 2 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 3 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 4 records its `ecx` and arguments, a window's pointer by its name, after ` # `; the recorded calls one token a call, in call order, each headed `sIDX:` (the callee); stub 1 is `__cdecl`: the caller pops its arguments; `eax` and every byte of every window after held to the port (`c` the cells and tables, `p` the pointed buffers, the stubs' answers after the arguments). 500 rows (an arm few rows reach).
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_obj("objects_add_ammo") else {
        return;
    };
    let obj = super::Obj {
        name: "add_ammo",
        full: "Objects::add_ammo@00658b10",
        cells: 1,
        calls: true,
        eax: true,
        min_rows: 500,
    };
    super::obj_rows(&rows, &obj, |a, m, c, p, log| {
        let _ = (&a, &m, &c, &p);
        {
            // The pool (`c0+0x12c` -> p1, `c0+0x120` entries, each `p(2+i)`), whose
            // entries in use (`flags & 3`, `+4`; every one, not a prefix: a gap is found) are the slots `lowest_free_slot`
            // is handed; a full pool is grown by one `Ammo` (malloc, stub 1's
            // answer `a[2]`, handed `+4`), and `Ammo::init` is run on the slot.
            let n = rd(&c[0], 0x120);
            let live: Vec<u32> = (0..n.max(0) as usize)
                .filter(|i| p[2 + i][4] & 3 != 0)
                .map(|i| i as u32)
                .collect();
            let slot = crate::combat::fight::lowest_free_slot(&live) as usize;
            let at = if slot as i32 == n {
                log.push("s0:c0+0x11c,1".into());
                let ptr = a[2].wrapping_add(4);
                log.push("s2:c0+0x11c,p10+0x4,120,1,6797104,6797088".into());
                // port: none: +4*slot +0x0 -- the `Ammo` array's own growth; the port's rounds are
                // a `Vec`
                wr(&mut p[1], 4 * slot, ptr);
                wr(&mut p[10], 0, 1); // the array-new count word
                let cap = rd(&c[0], 0x124);
                if cap < slot as i32 + 1 {
                    let diff = slot as i32 + 1 - cap;
                    let s = i32::from(i16::from_le_bytes([c[0][0x128], c[0][0x129]]));
                    let local = if s < 0 { cap } else { s };
                    let arg = if diff > local {
                        diff
                    } else if s >= 0 {
                        s
                    } else {
                        cap
                    };
                    log.push(format!("s3:c0+0x11c,{arg}"));
                }
                // port: Sim::add_ammo_to_slot: +0x120 -- the count, by the insert
                wr(&mut c[0], 0x120, n.max(slot as i32 + 1));
                "p10+0x4".to_string()
            } else {
                format!("p{}+0x0", 2 + slot)
            };
            let counter = rd(&c[0], 0x1f8);
            log.push(format!("s4:{at},p0+0x0,{slot},{counter}"));
            // port: Sim::add_ammo_to_slot: +0x1f8 -- `next_ammo_graph_index`
            wr(&mut c[0], 0x1f8, counter.wrapping_add(1));
            slot as i64
        }
    });
}
