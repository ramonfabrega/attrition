//! `ObjectsData::find_unit_with_radius@00659890` under the emulator against the port (item 3268; tools/sweep_gen.py, obj with windows).

#[allow(dead_code)]
fn rd(m: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(m[off..off + 4].try_into().expect("four bytes"))
}

#[allow(dead_code)]
fn wr(m: &mut [u8], off: usize, v: i32) {
    m[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

/// `ObjectsData::find_unit_with_radius@00659890`, run by `tools/emu/sweep_obj.py` on its row `objects_data_find_unit_with_radius` of
/// `tools/emu/sweep_obj.tsv` under unicorn (tools/emu): 1024 random bytes of object, 9 argument(s), `p` windows in order: p0..p7 sparse table 0 (8 rows × 1 slice(s), row-major), p8..p15 sparse table 1 (8 rows × 1 slice(s), row-major), p16..p23 sparse table 2 (8 rows × 1 slice(s), row-major), p24..p55 the place(s), in flag order; the global cell 0x00c0618c points at 520 random bytes; the global cell 0x00c061e8 points at 1760 random bytes; 8 random bytes at 0x00cbe330 (each word in 1000..2000); vtable slot +0x8 (0 args) stubbed; vtable slot +0xbc (0 args) stubbed; callee 0x0067dbb0 (4 args) stubbed; the word at `p0+0` points at 16 random bytes less `0` (placed); the word at `p1+0` points at 16 random bytes less `0` (placed); the word at `p2+0` points at 16 random bytes less `0` (placed); the word at `p3+0` points at 16 random bytes less `0` (placed); the word at `p8+0` points at 16 random bytes less `0` (placed); the word at `p9+0` points at 16 random bytes less `0` (placed); the word at `p10+0` points at 16 random bytes less `0` (placed); the word at `p11+0` points at 16 random bytes less `0` (placed); the word at `p24+0` points at 64 random bytes less `0` (placed); the word at `p24+4` points at 64 random bytes less `0` (placed); the word at `p25+0` points at 64 random bytes less `0` (placed); the word at `p25+4` points at 64 random bytes less `0` (placed); the word at `p26+0` points at 64 random bytes less `0` (placed); the word at `p26+4` points at 64 random bytes less `0` (placed); the word at `p27+0` points at 64 random bytes less `0` (placed); the word at `p27+4` points at 64 random bytes less `0` (placed); the word at `p28+0` points at 32 random bytes less `0` (placed); the word at `p28+4` points at 32 random bytes less `0` (placed); the word at `p29+0` points at 32 random bytes less `0` (placed); the word at `p29+4` points at 32 random bytes less `0` (placed); the word at `p30+0` points at 32 random bytes less `0` (placed); the word at `p30+4` points at 32 random bytes less `0` (placed); the word at `p31+0` points at 32 random bytes less `0` (placed); the word at `p31+4` points at 32 random bytes less `0` (placed); the word at `p40+0x18` points at 584 random bytes less `0` (placed); the word at `p41+0x18` points at 584 random bytes less `0` (placed); the word at `p42+0x18` points at 584 random bytes less `0` (placed); the word at `p43+0x18` points at 584 random bytes less `0` (placed); the word at `p44+0x18` points at 584 random bytes less `0` (placed); the word at `p45+0x18` points at 584 random bytes less `0` (placed); the word at `p46+0x18` points at 584 random bytes less `0` (placed); the word at `p47+0x18` points at 584 random bytes less `0` (placed); the stubbed vtable laid at `p32+0`; stub 2 answers 8 values in call order, printed after the answers; stub 2 answers 0..1 every row; stub 0 answers from its own `ecx`: the word at `+0x20`; stub 1 answers from its own `ecx`: the word at `+0x24`; 8 rows 0x1c apart at `@0xc0ab84`, slices +0x0:0x4 (`p` windows after the pointed buffers, before the places); 8 rows 0x1c apart at `@0xc0aec0`, slices +0x0:0x4 (`p` windows after the pointed buffers, before the places); 8 rows 0x6eec apart at `0xc061e0`, slices +0x0:0x4 (`p` windows after the pointed buffers, before the places); the stubbed vtable laid at `p33+0` as well as at `this`; the stubbed vtable laid at `p34+0` as well as at `this`; the stubbed vtable laid at `p35+0` as well as at `this`; the stubbed vtable laid at `p36+0` as well as at `this`; the stubbed vtable laid at `p37+0` as well as at `this`; the stubbed vtable laid at `p38+0` as well as at `this`; the stubbed vtable laid at `p39+0` as well as at `this`; `eax` and every byte of every window after held to the port (`c` the cells and tables, `p` the pointed buffers, the stubs' answers after the arguments). 3000 rows (an arm few rows reach).
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_obj("objects_data_find_unit_with_radius") else {
        return;
    };
    let mut n = 0;
    // Rows that missed, that found a body over the point, and one beside it.
    let mut found = [0; 3];
    for line in rows.lines().filter(|l| !l.trim().is_empty()) {
        let (lhs, rhs) = line
            .split_once(" -> ")
            .expect("a row is `<args…> | <windows> -> <eax> | <windows>`");
        let (args, before) = lhs.split_once(" | ").expect("`<args> | <before>`");
        let (eax, after) = rhs.split_once(" | ").expect("`<eax> | <after>`");
        let a: Vec<i32> = args
            .split_whitespace()
            .map(|s| s.parse().expect("an integer"))
            .collect();
        let mut wins: Vec<Vec<u8>> = before.trim().split(';').map(unhex).collect();
        let mut m = wins.remove(0);
        let mut p: Vec<Vec<u8>> = wins.split_off(3);
        let mut c: Vec<Vec<u8>> = wins;
        let want_eax: i64 = eax.trim().parse().expect("an integer");
        let got: i64 = {
            let (a, m, c, p) = (&a[..], &mut m[..], &mut c[..], &mut p[..]);
            let _ = (&a, &m, &c, &p);
            {
                // The port is the crate's own `Sim::nearest_unit_with_radius`, driven on a `Sim` built from the row's
                // windows (the array arm: `r < 0`, or the `circle_radius` draw above `total_units`), and
                // `Sim::find_unit_with_radius`, its yes or no. c0 the `objects` record (counts at `+0x15c + 4 * who`,
                // the nearest-so-far pair at `+0x1fc`/`+0x200`); p16..p23 the leaders' flag word (bit 0: the player is
                // in the game); p32.. the objects (is_active stub reads `+0x20`, is_on_map `+0x24`, the point is
                // `+0x10`/`+0x14` xor 0x63637), p48.. the types (`big_radius` `+0x244`). a[0], a[1] the point, a[3]
                // the asker, a[4] the radius (-1: unbounded), a[6] the filter, a[12..] valid_filter's answers.
                use crate::world::Pos;
                use crate::{Sim, Tuning, Unit, UnitType, World};
                let mut s = Sim::new(Tuning::RON, World::new(8, 8), 8);
                let filtered = (1..=0x17).contains(&a[6]);
                // Last first: a radius of 0 is one cell under the shipped `circle_radius`, so ours goes down that
                // cell's chain, newest first, where the row's own table sends the original down the array.
                for pl in (0..4usize).rev() {
                    if rd(&p[16 + pl], 0) & 1 == 0 {
                        continue;
                    }
                    let count = rd(&c[0], 0x15c + 4 * pl) as usize;
                    for j in (0..count).rev() {
                        let k = 2 * pl + j;
                        let obj = &p[32 + k];
                        let prof = &p[48 + k];
                        let t = s.add_unit_type(UnitType {
                            combat: crate::combat::Profile {
                                big_radius: rd(prof, 0x244),
                                ..Default::default()
                            },
                            ..UnitType::default()
                        });
                        let mut u = Unit::new(
                            pl as u8,
                            j as i16,
                            Pos::new(rd(obj, 0x10) ^ 0x63637, rd(obj, 0x14) ^ 0x63637),
                            i32::from(rd(obj, 0x20) != 0),
                        );
                        u.ty = Some(t);
                        u.on_map = rd(obj, 0x24) != 0;
                        s.add_unit(u);
                    }
                }
                let at = Pos::new(a[0], a[1]);
                // `valid_filter`'s answers, in the order the walk asks.
                let (mut calls, mut dropped) = (0usize, Vec::new());
                let hit = s.nearest_unit_with_radius(a[4], at, |o| {
                    if !filtered {
                        return true;
                    }
                    let yes = a[12 + calls.min(7)] != 0;
                    calls += 1;
                    if !yes {
                        dropped.push(o);
                    }
                    yes
                });
                // The yes or no, with the units the filter dropped taken off the map.
                for &o in &dropped {
                    s.units[o].on_map = false;
                }
                let r = if a[4] < 0 { 1 << 28 } else { a[4] };
                assert_eq!(
                    s.find_unit_with_radius(r, at, None),
                    hit.is_some(),
                    "find_unit_with_radius — the yes or no, row `{line}`"
                );
                // A miss leaves the pair as the original's head lays it: 99,999,999 and the asker.
                let (d, who) = hit.map_or((99_999_999, a[3]), |(d, o)| {
                    (d, i32::from(s.units[o].owner))
                });
                wr(&mut c[0], 0x1fc, d);
                wr(&mut c[0], 0x200, who);
                found[match hit {
                    None => 0,
                    Some((0, _)) => 1,
                    Some(_) => 2,
                }] += 1;
                hit.map_or(-1, |(_, o)| i64::from(s.units[o].index))
            }
        };
        assert_eq!(got, want_eax, "find_unit_with_radius — eax, row `{line}`");
        let want: Vec<Vec<u8>> = after.trim().split(';').map(unhex).collect();
        assert_eq!(
            m, want[0],
            "find_unit_with_radius — this's bytes, row `{line}`"
        );
        for (i, w) in c.iter().enumerate() {
            assert_eq!(
                w,
                &want[1 + i],
                "find_unit_with_radius — window c[{i}], row `{line}`"
            );
        }
        for (i, w) in p.iter().enumerate() {
            assert_eq!(
                w,
                &want[4 + i],
                "find_unit_with_radius — window p[{i}], row `{line}`"
            );
        }
        n += 1;
    }
    assert!(n >= 3000, "only {n} rows");
    assert!(
        found.iter().all(|&k| k > 0),
        "an arm no row takes: {found:?}"
    );
    eprintln!("ObjectsData::find_unit_with_radius@00659890: {n} rows agree");
}
