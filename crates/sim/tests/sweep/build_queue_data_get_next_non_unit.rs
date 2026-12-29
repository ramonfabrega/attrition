//! `BuildQueueData::get_next_non_unit@00630b10` under the emulator against the port (item 2837; tools/sweep_gen.py, obj with windows).

#[allow(dead_code)]
fn rd(m: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(m[off..off + 4].try_into().expect("four bytes"))
}

#[allow(dead_code)]
fn wr(m: &mut [u8], off: usize, v: i32) {
    m[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// `BuildQueueData::get_next_non_unit@00630b10`, run by `tools/emu/sweep_obj.py` on its row `build_queue_data_get_next_non_unit` of
/// `tools/emu/sweep_obj.tsv` under unicorn (tools/emu): 16 random bytes of object, 2 argument(s), vtable slot +0xc (0 args) stubbed; callee 0x006e0c80 (1 args) stubbed; the word at `0xe85ddc` points at 16 random bytes less `0` (placed); the word at `p0+0` points at 8 random bytes less `0` (placed); the word at `p0+4` points at 8 random bytes less `0` (placed); the word at `p0+8` points at 8 random bytes less `0` (placed); the word at `p0+12` points at 8 random bytes less `0` (placed); the word at `m+4` points at 200 random bytes less `0` (placed); slot +0xc laid as 0x004707e0 or its stub, a flag after the answers; stub 0 answered from [0, 1] (90%); stub 1 answered from [1, 1, 1, 0] (90%); stub 0 records its `ecx` and arguments, a window's pointer by its name, after ` # `; the recorded calls one token a call, in call order, each headed `sIDX:` (the callee); the stubbed vtable laid at `p1+0` as well as at `this`; the stubbed vtable laid at `p2+0` as well as at `this`; the stubbed vtable laid at `p3+0` as well as at `this`; the stubbed vtable laid at `p4+0` as well as at `this`; `eax` and every byte of every window after held to the port (`c` the cells and tables, `p` the pointed buffers, the stubs' answers after the arguments).
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_obj("build_queue_data_get_next_non_unit") else {
        return;
    };
    let obj = super::Obj {
        name: "get_next_non_unit",
        full: "BuildQueueData::get_next_non_unit@00630b10",
        cells: 0,
        calls: true,
        eax: true,
        min_rows: 200,
    };
    super::obj_rows(&rows, &obj, |a, m, c, p, log| {
        let _ = (&a, &m, &c, &p);
        // The first queue entry from the second up to `min(a[0], size)` (size the word at `m+0`,
        // entry `k` at `+0x14·k` of the queue behind `m+4`, window p5) whose type (the short at
        // `+4` indexes the table of record pointers, records p1..p4) is not a unit type of ids
        // `0x32..0x19d` (slot +0xc laid as `TypeData::is_unit_type` is inlined, a[4] set; else
        // its stub answers a[2]) or whose owner does not have the tech (callee `0x6e0c80`, a[3]);
        // -1 when every entry holds (item 2837).
        //
        // The crate's `Queue::next_research` over the row's own entries (item 5747): a unit type
        // is its record and `research` answers for the leader's bit; one that is none is a
        // technology in an odd slot and a Disband (0x29a) in an even one.
        let limit = a[0].min(rd(m, 0));
        let idx = |k: usize| {
            let at = 4 + 0x14 * k;
            i16::from_le_bytes([p[5][at], p[5][at + 1]]) as usize
        };
        let is_unit = |k: usize| {
            if a[4] != 0 {
                (0x32..0x19e).contains(&rd(&p[1 + idx(k)], 4))
            } else {
                a[2] != 0
            }
        };
        let mut q = sim::cities::production::Queue::new(0);
        for k in 0..limit.max(0) as usize {
            // The head is asked nothing, and its type is not read.
            if k == 0 || is_unit(k) {
                q.push(k, &[0; sim::economy::RESOURCES]);
            } else if k % 2 == 1 {
                q.push_tech(k, &[0; sim::economy::RESOURCES]);
            } else {
                q.push_disband();
            }
        }
        let next = q.next_research(|_| a[3] == 0);
        if a[4] == 0 {
            // Every entry walked asks its type once, the one found last.
            for k in 1..next.map_or(q.items.len(), |k| k + 1) {
                log.push(format!("s0:p{}+0x0", 1 + idx(k)));
            }
        }
        let found = next.map_or(-1, |k| k as i32);
        if log.is_empty() {
            log.push("-".into());
        }
        i64::from(found)
    });
}
