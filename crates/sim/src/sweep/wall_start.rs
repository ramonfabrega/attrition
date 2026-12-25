//! `Wall::start@0063e810` under the emulator against the port (item 2400; tools/sweep_gen.py, obj with windows).

#[allow(dead_code)]
fn rd(m: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(m[off..off + 4].try_into().expect("four bytes"))
}

#[allow(dead_code)]
fn wr(m: &mut [u8], off: usize, v: i32) {
    m[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// `Wall::start@0063e810`, run by `tools/emu/sweep_obj.py` on its row `wall_start` of
/// `tools/emu/sweep_obj.tsv` under unicorn (tools/emu): 128 random bytes of object, 1 argument(s), the global cell 0x00c06188 points at 512 random bytes; the global cell 0x00c061ec points at 1536 random bytes; callee 0x0063d3a0 (0 args) stubbed; callee 0x00643440 (2 args) stubbed; callee 0x00850c40 (5 args) stubbed; callee 0x00642fc0 (2 args) stubbed; callee 0x0063ce70 (1 args) stubbed; callee 0x0063d230 (1 args) stubbed; the word at `m+0x18` points at 576 random bytes less `0` (placed); the word at `c0+0x134` points at 2048 random bytes less `0` (placed); the word at `c0+0x160` points at 1024 random bytes less `0` (placed); stub 0 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 1 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 2 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 3 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 4 records its `ecx` and arguments, a window's pointer by its name, after ` # `; stub 5 records its `ecx` and arguments, a window's pointer by its name, after ` # `; the recorded calls one token a call, in call order, each headed `sIDX:` (the callee); stub 1 writes a value in -3..9 through its argument 0, printed after the answers (`o` in a place); stub 1 writes a value in -3..9 through its argument 1, printed after the answers (`o` in a place); `eax` and every byte of every window after held to the port (`c` the cells and tables, `p` the pointed buffers, the stubs' answers after the arguments). 1500 rows (an arm few rows reach).
/// `MiscAccess::terrain` (`[0xc06218]`), the image's own word: the `ecx` of `Terrain::object_placed`.
const TERRAIN: i32 = 12_628_208;

#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_obj("wall_start") else {
        return;
    };
    let obj = super::Obj {
        name: "start",
        full: "Wall::start@0063e810",
        cells: 2,
        calls: true,
        eax: false,
        min_rows: 1500,
    };
    super::obj_rows(&rows, &obj, |a, m, c, p, log| {
        let _ = (&a, &m, &c, &p);
        // The calls, in the order `start` makes them (the sim's
        // `Sim::start_building` holds each in its own module; only the
        // footprint walk is a helper). `a[0]` is the unused stack
        // argument, `a[1..7]` the six stubs' answers, `a[7]`/`a[8]`
        // what `tile_corner` wrote through its two out-pointers.
        // port: Sim::wall_start: +0x8 -- `started`
        m[8] |= 2;
        let frame = rd(&c[1], 0x550);
        // port: Sim::wall_start: +0x5c -- `frame_started`
        wr(m, 0x5c, frame);
        let (x, y) = (a[7], a[8]);
        let (xs, ys) = (rd(&p[0], 0x234), rd(&p[0], 0x238));
        log.push("s0:m+0x0".into());
        log.push("s1:m+0x0,sp-0x24,sp-0x20".into());
        log.push(format!("s2:{TERRAIN},{x},{y},{xs},{ys},1"));
        log.push("s3:m+0x0,1,3".into());
        let who = m[9];
        let bit = (1u32 << (who & 31)) as u8;
        let (w0, stride) = (rd(&c[0], 0), rd(&c[0], 0xc));
        let steps = crate::cities::city::wall_start_seen_steps(
            (x, y),
            xs,
            ys,
            rd(&c[0], 0x18),
            rd(&c[0], 0x1c),
        );
        for (hx, hy) in steps {
            // `+0x14` of the cell's `WData` (28 bytes, `(y >> 2) * w0 +
            // (x >> 2)`) and the half-cell byte of `seen2`.
            let wd = ((hy >> 1) * w0 + (hx >> 1)) as usize * 0x1c + 0x14;
            // port: World::set_seen2_only: +wd
            p[1][wd] |= bit;
            let si = (stride * hy + hx) as usize;
            // port: World::set_seen2_only: +si
            p[2][si] |= bit;
        }
        log.push("s4:m+0x0,0".into());
        log.push("s5:m+0x0,1".into());
        0
    });
}
