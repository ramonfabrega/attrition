//! The original's pivot branch and its pivot nodes against ours, every cell
//! and every degree of the kept sweeps (items 602 to 5176).
use super::{names, table};
use sim::data::pivot::{Release, offset_at, release, release_node, release_offset_at};

/// **The original's pivot branch on every cell, for piece 190** (item 3683):
/// `tools/recomp/get_position.py … pivot 190 0 11 4 1` on run1355's packet,
/// one sweep for the three rows (their entries are the same bits). The tables'
/// directory holds `pivot-190-n0-a11-t4.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-26-item-3683/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_190() {
    let dir = "2026-10-26-item-3683/sweeps";
    let path = format!("{dir}/pivot-190-n0-a11-t4.txt");
    let Some(table) = table(&path) else {
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 4),
        (sim::units::anim::ATTACK2, 21),
        (sim::units::anim::ATTACK3, 1),
    ] {
        let r = release(190, slot, time).expect("the row");
        assert_eq!(r.node, 0);
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "a{slot} ({}, {}, {}, {}) z {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **Every cell of piece 223's eight rows against the original** (item 3975):
/// `get_position.py … sweep 223 1 12 <time>` on run883b's packet, the
/// non-pivot arm at every whole degree. The tables' directory holds
/// `sweep-223-n1-a12-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-07-item-3975/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_223() {
    let dir = "2026-11-07-item-3975/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for time in [5, 8, 11, 14, 17, 20, 23, 26] {
        let path = format!("{dir}/sweep-223-n1-a12-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release_node(223, sim::units::anim::ATTACK2, time, 1).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let want = release_offset_at(&Release { pivot: [0; 3], ..r }, f[0], 0);
            if want != (f[2], f[3], f[4]) {
                off.push(format!(
                    "t{time} ({}, 0, {}, {}) z {}",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 8 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **Piece 201's three rows agree with the original on every cell** (item
/// 3810): `get_position.py … pivot 201 0 <anim> <time> 1` on run1472's packet,
/// one sweep a row (the muzzle's entries differ by anim). The tables'
/// directory holds `pivot-201-n0-a11-t11.txt`, `-a12-t23` and `-a13-t27`,
/// outside git (`~/ron-data/lab-experiments/2026-11-03-item-3810/sweeps-2/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_201() {
    let dir = "2026-11-03-item-3810/sweeps-2";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 11),
        (sim::units::anim::ATTACK2, 23),
        (sim::units::anim::ATTACK3, 27),
    ] {
        let path = format!("{dir}/pivot-201-n0-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(201, slot, time).expect("the row");
        assert_eq!(r.node, 0);
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "a{slot} ({}, {}, {}, {}) z {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 1545** (item 3255):
/// `tools/recomp/get_position.py … pivot 1545 0 <anim> <time> 1` on run943c's
/// packet for its four rows. The tables' directory holds
/// `pivot-1545-a<anim>-t<time>.txt` (`d₁ i t x y z`), outside git
/// (`~/ron-data/lab-experiments/2026-10-18-item-3255/`). The nine cells that
/// part are the rows' `float_lands`; made to fail by emptying one.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_1545() {
    let dir = "2026-10-18-item-3255";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/pivot-1545-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(1545, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **Piece 143, the Camel Raider: the original's release on every cell** (item
/// 3770): `tools/recomp/get_position.py … pivot 143 0 <anim> <time> 1` on
/// run1440's packet, 361 facings × 256 turret steps for each of the four rows,
/// agrees with [`release_offset_at`] on every cell, its
/// [`Release::float_lands`] included; and its pivot node's `sweep 143 4 0 0`
/// with [`offset_at`] on every degree. The tables stay outside git
/// (`~/ron-data/lab-experiments/2026-10-29-item-3770/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_143() {
    let dir = "2026-10-29-item-3770";
    let read = |name: &str, cols: usize| -> Option<Vec<Vec<i32>>> {
        let table = table(&format!("{dir}/{name}"))?;
        let cells = |line: &str| {
            line.split_whitespace()
                .take(cols)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect()
        };
        Some(table.lines().map(cells).collect())
    };
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 12),
        (sim::units::anim::ATTACK1, 12),
        (sim::units::anim::ATTACK2, 13),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let r = release(143, slot, time).expect("the row");
        let Some(cells) = read(&format!("pivot-143-a{slot}-t{time}.txt"), 6) else {
            return;
        };
        for f in cells {
            let (x, y, z) = release_offset_at(&r, f[0], f[2]);
            if (x, y, z) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} ({}, {}, {}, {}) z {z}",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    let Some(cells) = read("sweep-143-4-0-0.txt", 5) else {
        return;
    };
    for f in cells {
        if offset_at(143, 4, f[0]) != (f[2], f[3]) {
            off.push(format!("node {} ({}, {})", f[0], f[2], f[3]));
        }
    }
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **Piece 141, the Camel Archer: the original's release on every cell** (item
/// 3785): `tools/recomp/get_position.py … pivot 141 0 <anim> <time> 1` on
/// run1457's packet, 361 facings × 256 turret steps for each of the four rows,
/// agrees with [`release_offset_at`] on every cell, its
/// [`Release::float_lands`] included; and its pivot node's `sweep 141 4 0 0`
/// with [`offset_at`] on every degree. The tables stay outside git
/// (`~/ron-data/lab-experiments/2026-10-29-item-3785/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_141() {
    let dir = "2026-10-29-item-3785";
    let read = |name: &str, cols: usize| -> Option<Vec<Vec<i32>>> {
        let table = table(&format!("{dir}/{name}"))?;
        let cells = |line: &str| {
            line.split_whitespace()
                .take(cols)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect()
        };
        Some(table.lines().map(cells).collect())
    };
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 13),
        (sim::units::anim::ATTACK1, 13),
        (sim::units::anim::ATTACK2, 13),
        (sim::units::anim::ATTACK3, 10),
    ] {
        let r = release(141, slot, time).expect("the row");
        let Some(cells) = read(&format!("pivot-141-a{slot}-t{time}.txt"), 6) else {
            return;
        };
        for f in cells {
            let (x, y, z) = release_offset_at(&r, f[0], f[2]);
            if (x, y, z) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} ({}, {}, {}, {}) z {z}",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    let Some(cells) = read("sweep-141-4-0-0.txt", 5) else {
        return;
    };
    for f in cells {
        if offset_at(141, 4, f[0]) != (f[2], f[3]) {
            off.push(format!("node {} ({}, {})", f[0], f[2], f[3]));
        }
    }
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 299** (item 3736):
/// `tools/recomp/get_position.py … pivot 299 <node> <anim> <time> 3` on
/// run1165's packet, one sweep a row (the two anims' entries differ in their
/// bits). The tables' directory holds `pivot-299-n<node>-a<anim>-t<time>.txt`,
/// outside git (`~/ron-data/lab-experiments/2026-10-27-item-3736/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_299() {
    let dir = "2026-10-27-item-3736";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [sim::units::anim::ATTACK1, sim::units::anim::ATTACK2] {
        for (node, time) in [(0, 1), (2, 7), (1, 12)] {
            let path = format!("{dir}/pivot-299-n{node}-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release(299, slot, time).expect("the row");
            assert_eq!(r.node, node);
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "a{slot} n{node} ({}, {}, {}, {}) z {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 200** (item 3737):
/// `tools/recomp/get_position.py … pivot 200 0 <anim> <time> 1` on run1416's
/// packet, one sweep a row. The tables' directory holds
/// `pivot-200-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-27-item-3737/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_200() {
    let dir = "2026-10-27-item-3737/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 4),
        (sim::units::anim::ATTACK2, 21),
        (sim::units::anim::ATTACK3, 1),
    ] {
        let path = format!("{dir}/pivot-200-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(200, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "a{slot} ({}, {}, {}, {}) z {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 298** (item 3523):
/// `tools/recomp/get_position.py … pivot 298 <node> <anim> <time> 2` on
/// run1169's packet, one sweep a row (the two anims' entries differ). The
/// tables' directory holds `pivot-298-n<node>-a<anim>-t<time>.txt`, outside
/// git (`~/ron-data/lab-experiments/2026-10-23-item-3523/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_298() {
    let dir = "2026-10-23-item-3523/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, node, time) in [
        (sim::units::anim::ATTACK1, 0, 1),
        (sim::units::anim::ATTACK1, 1, 4),
        (sim::units::anim::ATTACK2, 0, 1),
        (sim::units::anim::ATTACK2, 1, 4),
    ] {
        let path = format!("{dir}/pivot-298-n{node}-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(298, slot, time).expect("the row");
        assert_eq!(r.node, node);
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "a{slot} n{node} ({}, {}, {}, {}) z {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 278** (item 3525):
/// `tools/recomp/get_position.py … pivot 278 <node> 10 <time> 3` on run1169's
/// packet, one sweep a turret (the three anims' entries are the same bits),
/// checked against all nine rows. The tables' directory holds
/// `pivot-278-n<node>-a10-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-23-item-3525/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_278() {
    let dir = "2026-10-23-item-3525/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (node, time) in [(0, 10), (1, 12), (2, 15)] {
        let path = format!("{dir}/pivot-278-n{node}-a10-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for slot in [
            sim::units::anim::ATTACKWALK,
            sim::units::anim::ATTACK1,
            sim::units::anim::ATTACK2,
        ] {
            let r = release(278, slot, time).expect("the row");
            assert_eq!(r.node, node);
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "n{node} a{slot} ({}, {}, {}, {}) z {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 9 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 189** (item 3529):
/// `tools/recomp/get_position.py … pivot 189 8 <anim> <time> 1` on run1169's
/// packet, one sweep a row (the three anims' entries differ). The tables'
/// directory holds `pivot-189-n8-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-23-item-3529/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_189() {
    let dir = "2026-10-23-item-3529/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 4),
        (sim::units::anim::ATTACK2, 21),
        (sim::units::anim::ATTACK3, 14),
    ] {
        let path = format!("{dir}/pivot-189-n8-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(189, slot, time).expect("the row");
        assert_eq!(r.node, 8);
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "a{slot} ({}, {}, {}, {}) z {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 280** (item 5142,
/// parked 3849c): `tools/recomp/get_position.py … pivot 280 <node> <anim>
/// <time> 4` on run1484's packet, one sweep a row — the Missile Cruiser's four
/// launch cells, nodes 0 and 1 at frame 10 and 2 and 3 at 14 of anims 10, 11
/// and 12, the twelve rows item 3849 read off the same packet's entries. The
/// tables' directory holds `pivot-280-n<node>-a<anim>-t<time>.txt`, outside
/// git (`~/ron-data/lab-experiments/2026-12-09-item-5142/sweeps/`).
/// `RON_RELEASE_PRINT=280` prints each row's disagreeing cells as its
/// `float_lands` list.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_280() {
    let dir = "2026-12-09-item-5142/sweeps";
    let print = std::env::var("RON_RELEASE_PRINT").is_ok_and(|v| v == "280");
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [10, sim::units::anim::ATTACK1, sim::units::anim::ATTACK2] {
        for (node, time) in [(0, 10), (1, 10), (2, 14), (3, 14)] {
            let path = format!("{dir}/pivot-280-n{node}-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release_node(280, slot, time, node).expect("the row");
            assert_eq!(r.node, i32::from(node));
            let mut lands = Vec::new();
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "a{slot} n{node} ({}, {}, {}, {}) z {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                    lands.push((f[0], f[2], f[3], f[4]));
                }
                rows += 1;
            }
            if print {
                lands.sort_unstable();
                lands.dedup();
                println!(
                    "const FLOAT_LANDS_280_A{slot}_N{node}: &[(i32, i32, i32, i32)] = &{lands:?};"
                );
            }
        }
    }
    assert!(rows >= 12 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 300, the Advanced
/// Battleship** (item 5161, parked 5142a and 3849c's other half):
/// `tools/recomp/get_position.py … pivot 300 <node> <anim> <time> 1` on
/// run1484's packet, one sweep a row — the twelve rows item 3849 read off the
/// same packet's entries, six release nodes on each of `CHAR_ATTACK1` and
/// `CHAR_ATTACK2`. The piece carries one restriction: nodes 0 and 8 turn on
/// turret 4, and nodes 1, 2, 3 and 9 are the release node alone, one point at
/// every turret step ([`release_point`]). The tables' directory holds
/// `pivot-300-n<node>-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-12-10-item-5161/sweeps/`).
/// `RON_RELEASE_PRINT=300` prints each row's disagreeing cells as its
/// `float_lands` list.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_300() {
    let dir = "2026-12-10-item-5161/sweeps";
    let print = std::env::var("RON_RELEASE_PRINT").is_ok_and(|v| v == "300");
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, cells) in [
        (
            sim::units::anim::ATTACK1,
            [(0, 19), (3, 20), (1, 21), (8, 22), (2, 23), (9, 23)],
        ),
        (
            sim::units::anim::ATTACK2,
            [(0, 26), (3, 27), (1, 28), (8, 29), (2, 30), (9, 31)],
        ),
    ] {
        for (node, time) in cells {
            let path = format!("{dir}/pivot-300-n{node}-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release_node(300, slot, time, node).expect("the row");
            assert_eq!(r.node, i32::from(node));
            // One restriction: a node past it reads neither the pivot nor
            // a turret, as `release_point` takes it.
            let turned = (node & 3) < 1;
            let r = if turned {
                r
            } else {
                Release { pivot: [0; 3], ..r }
            };
            let mut lands = Vec::new();
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                let t = if turned { f[2] } else { 0 };
                if release_offset_at(&r, f[0], t) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "a{slot} n{node} ({}, {t}, {}, {}) z {}",
                        f[0], f[3], f[4], f[5]
                    ));
                    lands.push((f[0], t, f[3], f[4]));
                }
                rows += 1;
            }
            if print {
                lands.sort_unstable();
                lands.dedup();
                println!(
                    "const FLOAT_LANDS_300_A{slot}_N{node}: &[(i32, i32, i32, i32)] = &{lands:?};"
                );
            }
        }
    }
    assert!(rows >= 12 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 279** (item 3519):
/// `tools/recomp/get_position.py … pivot 279 <node> 10 <time> 3` on run1165's
/// packet, one sweep a turret (the three anims' entries are the same bits),
/// checked against all nine rows. The tables' directory holds
/// `pivot-279-n<node>-a10-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-23-item-3519/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_279() {
    let dir = "2026-10-23-item-3519";
    let (mut rows, mut off) = (0, Vec::new());
    for (node, time) in [(0, 10), (1, 12), (2, 15)] {
        let path = format!("{dir}/pivot-279-n{node}-a10-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for slot in [
            sim::units::anim::ATTACKWALK,
            sim::units::anim::ATTACK1,
            sim::units::anim::ATTACK2,
        ] {
            let r = release(279, slot, time).expect("the row");
            assert_eq!(r.node, node);
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "n{node} a{slot} ({}, {}, {}, {}) z {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 9 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 168** (item 3518):
/// `tools/recomp/get_position.py … pivot 168 0 <anim> <time> 1` on run1164's
/// packet for its four rows. The tables' directory holds
/// `pivot-168-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-23-item-3518/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_168() {
    let dir = "2026-10-23-item-3518";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 1),
        (sim::units::anim::ATTACK1, 1),
        (sim::units::anim::ATTACK2, 11),
        (sim::units::anim::ATTACK3, 12),
    ] {
        let path = format!("{dir}/pivot-168-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(168, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} {} {} {} {} {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 138, the Cavalry
/// Archer** (item 3633): `tools/recomp/get_position.py … pivot 138 0 <anim>
/// <time> 1` on run1293's packet for its four rows. The tables' directory
/// holds `pivot-138-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-25-item-3633/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_138() {
    let dir = "2026-10-25-item-3633";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 20),
    ] {
        let path = format!("{dir}/pivot-138-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(138, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} {} {} {} {} {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 169, the German
/// Armored Scout Car** (item 3738): `tools/recomp/get_position.py … pivot 169
/// 0 <anim> <time> 1` on run1417's packet for its sixteen rows. The tables'
/// directory holds `pivot-169-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-27-item-3738/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_169() {
    let dir = "2026-10-27-item-3738/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [sim::units::anim::ATTACKWALK, sim::units::anim::ATTACK2] {
        for time in [3, 9, 12, 17, 20, 22, 24, 29] {
            let path = format!("{dir}/pivot-169-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release(169, slot, time).expect("the row");
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "{slot} {time} {} {} {} {} {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 16 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 170, the Armored
/// Cavalry** (item 3756): `tools/recomp/get_position.py … pivot 170 0 <anim>
/// <time> 1` on run854's packet for its eight rows. The tables' directory
/// holds `pivot-170-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3756/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_170() {
    let dir = "2026-10-28-item-3756/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [
        sim::units::anim::ATTACKWALK,
        sim::units::anim::ATTACK1,
        sim::units::anim::ATTACK2,
        sim::units::anim::ATTACK3,
    ] {
        for time in [4, 19] {
            let path = format!("{dir}/pivot-170-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release(170, slot, time).expect("the row");
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "A{slot}_T{time} ({}, {}, {}, {})",
                        f[0], f[2], f[3], f[4]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 8 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 204, the `ABRAM`**
/// (item 3758): `tools/recomp/get_position.py … pivot 204 0 <anim> <time> 1`
/// on run1437's packet for its three gun rows. The tables' directory holds
/// `pivot-204-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3758/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_204() {
    let dir = "2026-10-28-item-3758/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 11),
        (sim::units::anim::ATTACK2, 23),
        (sim::units::anim::ATTACK3, 27),
    ] {
        let path = format!("{dir}/pivot-204-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(204, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "A{slot}_T{time} ({}, {}, {}, {})",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's `get_position` on every cell, for piece 204's four
/// tracers** (item 3760): `tools/recomp/get_position.py … pivot 204 1 <anim>
/// <time> 1` on run1437's packet — the call `execute_game_events` makes, the
/// count 1 — reads one point per facing at all 256 turret steps, and
/// [`release_point`] reproduces it. The tables' directory holds
/// `pivot-204-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3760/sweeps/`).
#[test]
fn the_original_s_tracer_agrees_on_every_cell_for_piece_204() {
    let dir = "2026-10-28-item-3760/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK2, 1),
        (sim::units::anim::ATTACK2, 7),
        (sim::units::anim::ATTACK3, 1),
        (sim::units::anim::ATTACK3, 7),
    ] {
        let path = format!("{dir}/pivot-204-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(204, slot, time).expect("the row");
        let alone = Release { pivot: [0; 3], ..r };
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&alone, f[0], 0) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "A{slot}_T{time} ({}, {}, {}, {})",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 199, the Chi-Ha**
/// (item 3745): `tools/recomp/get_position.py … pivot 199 0 <anim> <time> 1`
/// on run1424's packet for its three rows. The tables' directory holds
/// `pivot-199-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3745/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_199() {
    let dir = "2026-10-28-item-3745/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 4),
        (sim::units::anim::ATTACK2, 21),
        (sim::units::anim::ATTACK3, 1),
    ] {
        let path = format!("{dir}/pivot-199-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(199, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "199 {slot} ({}, {}, {}, {})",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 207, the T80DES**
/// (item 3743): `tools/recomp/get_position.py … pivot 207 0 <anim> <time> 1`
/// on run1419b's packet for its three rows. The tables' directory holds
/// `pivot-<piece>-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3743/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_207() {
    let dir = "2026-10-28-item-3743/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for piece in [207] {
        for (slot, time) in [
            (sim::units::anim::ATTACK1, 11),
            (sim::units::anim::ATTACK2, 23),
            (sim::units::anim::ATTACK3, 27),
        ] {
            let path = format!("{dir}/pivot-{piece}-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release(piece, slot, time).expect("the row");
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "{piece} {slot} ({}, {}, {}, {})",
                        f[0], f[2], f[3], f[4]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 196, the Sherman**
/// (item 3766): `tools/recomp/get_position.py … pivot 196 0 <anim> <time> 1`
/// on run1164's packet for its three rows. The tables' directory holds
/// `pivot-196-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-28-item-3766/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_196() {
    let dir = "2026-10-28-item-3766/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACK1, 4),
        (sim::units::anim::ATTACK2, 21),
        (sim::units::anim::ATTACK3, 1),
    ] {
        let path = format!("{dir}/pivot-196-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(196, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} {} {} {} {} {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 208, the Tiger
/// Tank** (item 3738): `tools/recomp/get_position.py … pivot 208 0 <anim> 3 1`
/// on run1417's packet for its three rows. The tables' directory holds
/// `pivot-208-a<anim>-t3.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-27-item-3738/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_208() {
    let dir = "2026-10-27-item-3738/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [
        sim::units::anim::ATTACK1,
        sim::units::anim::ATTACK2,
        sim::units::anim::ATTACK3,
    ] {
        let path = format!("{dir}/pivot-208-a{slot}-t3.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(208, slot, 3).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} {} {} {} {} {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 150, the Steppe
/// Nomad** (item 3714): `tools/recomp/get_position.py … pivot 150 0 <anim>
/// <time> 1` on run1391's packet for its four rows. The tables' directory
/// holds `pivot-150-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-27-item-3714/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_150() {
    let dir = "2026-10-27-item-3714/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 19),
    ] {
        let path = format!("{dir}/pivot-150-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(150, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!(
                    "{slot} {} {} {} {} {}",
                    f[0], f[2], f[3], f[4], f[5]
                ));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 166** (item 3511):
/// `tools/recomp/get_position.py … pivot 166 0 <anim> <time> 1` on run1155c's
/// packet for its thirty-two rows — four anims, eight release frames each. The
/// tables' directory holds `pivot-166-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-23-item-3511/sweeps/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_166() {
    let dir = "2026-10-23-item-3511/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [
        sim::units::anim::ATTACKWALK,
        sim::units::anim::ATTACK1,
        sim::units::anim::ATTACK2,
        sim::units::anim::ATTACK3,
    ] {
        for time in [3, 9, 12, 17, 20, 22, 24, 29] {
            let path = format!("{dir}/pivot-166-a{slot}-t{time}.txt");
            let Some(table) = table(&path) else {
                return;
            };
            let r = release(166, slot, time).expect("the row");
            for line in table.lines() {
                let f: Vec<i32> = line
                    .split_whitespace()
                    .take(6)
                    .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                    .collect();
                if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                    off.push(format!(
                        "a{slot} t{time}: ({}, {}, {}, {}) z {}",
                        f[0], f[2], f[3], f[4], f[5]
                    ));
                }
                rows += 1;
            }
        }
    }
    assert!(rows >= 32 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:#?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 1546** (item 3375):
/// `tools/recomp/get_position.py … pivot 1546 0 <anim> <time> 1` on run1001d's
/// packet for its four rows. The tables' directory holds
/// `pivot-1546-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-20-item-3375/`). The three rows 1545
/// shares agree with 1545's `float_lands`; `CHAR_ATTACK3`'s two cells are its
/// own. Made to fail by emptying them.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_1546() {
    let dir = "2026-10-20-item-3375";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 20),
    ] {
        let path = format!("{dir}/pivot-1546-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(1546, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **run1001c's Cavalry Archers `1/43` and `1/44`** (item 3375, `docs/AI.md`
/// §288): every round of the window, the figure's `x, y`, `angle` and
/// `turret_angles[0]` on the block the round is first printed — the release
/// block, which for the three walking rounds is a step on from the block
/// before — against the round's `sx, sy`. **The original's pivot branch on
/// every cell, for piece 1898** (item 3383): `tools/recomp/get_position.py …
/// pivot 1898 0 <anim> <time> 1` on run1007b's packet for its four rows. The
/// tables' directory holds `pivot-1898-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-20-item-3383/`). No row has a
/// `float_lands`: every cell agrees with the integer form.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_1898() {
    let dir = "2026-10-20-item-3383";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 20),
    ] {
        let path = format!("{dir}/pivot-1898-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(1898, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 841** (item 3385):
/// `tools/recomp/get_position.py … pivot 841 0 <anim> <time> 1` on run1011b's
/// packet for its four rows. The tables' directory holds
/// `pivot-841-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-20-item-3385/`). Nine cells of the
/// four rows land on the float's side, and are the rows' `float_lands`.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_841() {
    let dir = "2026-10-20-item-3385";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/pivot-841-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(841, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 156** (item 3588):
/// `tools/recomp/get_position.py … pivot 156 0 <anim> <time> 1` on run1235b's
/// packet for its four rows. The tables' directory holds
/// `pivot-156-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-24-item-3588/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_156() {
    let dir = "2026-10-24-item-3588";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/pivot-156-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(156, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} ({}, {}, {}, {})", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 157** (item 3645):
/// `tools/recomp/get_position.py … pivot 157 0 <anim> <time> 1` on run1305b's
/// packet for its four rows. The tables' directory holds
/// `pivot-157-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-26-item-3645/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_157() {
    let dir = "2026-10-26-item-3645";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 12),
        (sim::units::anim::ATTACK1, 12),
        (sim::units::anim::ATTACK2, 13),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/pivot-157-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(157, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} ({}, {}, {}, {})", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 297** (item 3655):
/// `tools/recomp/get_position.py … pivot 297 <node> <anim> 3 2` on run1185's
/// packet for its three rows. The tables' directory holds
/// `pivot-297-a<anim>-t3.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-26-item-3655/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_297() {
    let dir = "2026-10-26-item-3655";
    let (mut rows, mut off) = (0, Vec::new());
    for slot in [
        sim::units::anim::ATTACK1,
        sim::units::anim::ATTACK2,
        sim::units::anim::ATTACK3,
    ] {
        let path = format!("{dir}/pivot-297-a{slot}-t3.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(297, slot, 3).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} ({}, {}, {}, {})", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 3 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every cell, for piece 153** (item 3632):
/// `tools/recomp/get_position.py … pivot 153 0 <anim> <time> 1` on run1294's
/// packet for its four rows. The tables' directory holds
/// `pivot-153-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-10-25-item-3632/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_153() {
    let dir = "2026-10-25-item-3632";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 19),
    ] {
        let path = format!("{dir}/pivot-153-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(153, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} ({}, {}, {}, {})", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
}

/// **The original's pivot branch on every reachable cell.** `get_position(145,
/// node 0, anim, time, d₁, pivot_angles = [t], count 1)` under unicorn on
/// run147's packet, for all four rows, `d₁ = 0..=360` and `t` each of
/// `fast_angle_to_degrees`' 256 steps (the packet's own table): 369,664 cells,
/// 23 s. The exact form misses six, each pinned in its row's
/// [`Release::float_lands`]; made to fail by emptying one. The table is `slot
/// d₁ t ret x y z …`, outside git
/// (`~/ron-data/lab-experiments/2026-09-23-item-602-release-oracle.txt`).
#[test]
fn the_original_s_release_agrees_on_every_cell() {
    let path = "2026-09-23-item-602-release-oracle.txt";
    let Some(table) = table(path) else {
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for line in table.lines() {
        let f: Vec<i32> = line
            .split_whitespace()
            .take(7)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        let slot = i8::try_from(f[0]).expect("a slot");
        let frame = if slot == sim::units::anim::ATTACK2 {
            17
        } else {
            18
        };
        let r = release(145, slot, frame).expect("the row");
        if release_offset_at(&r, f[1], f[2]) != (f[4], f[5], f[6]) {
            off.push(line.to_string());
        }
        rows += 1;
    }
    assert!(rows >= 369_664, "{path}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
    eprintln!("{rows} cells agree");
}

/// **The original's pivot branch on every reachable cell, for the Bomb
/// Vessel** (item 1257): `tools/recomp/get_position.py … pivot 296 0 <anim> 3
/// 1` on run486's packet, for its three rows, `d₁ = 0..=360` and each of the
/// 256 turret steps: 277,248 cells. The table is `slot d₁ t 0 x y z`, outside
/// git
/// (`~/ron-data/lab-experiments/2026-09-30-item-1257/release-oracle-296.txt`).
/// Every cell agrees, so the rows carry no `float_lands`; made to fail by
/// scaling the piece at 1.0.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_the_bomb_vessel() {
    let path = "2026-09-30-item-1257/release-oracle-296.txt";
    let Some(table) = table(path) else {
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for line in table.lines() {
        let f: Vec<i32> = line
            .split_whitespace()
            .take(7)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        let slot = i8::try_from(f[0]).expect("a slot");
        let r = release(296, slot, 3).expect("the row");
        if release_offset_at(&r, f[1], f[2]) != (f[4], f[5], f[6]) {
            off.push(line.to_string());
        }
        rows += 1;
    }
    assert!(rows >= 277_248, "{path}: {rows} rows");
    assert!(
        off.is_empty(),
        "{} cells disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
    eprintln!("{rows} cells agree");
}

/// **The original's pivot branch on every reachable cell, for the Dragoon**
/// (item 1776): `tools/recomp/get_position.py … pivot 491 0 <anim> <time> 1`
/// on run773's packet for its four rows, `d₁ = 0..=360` and each of the 256
/// turret steps. The tables' directory holds `release-oracle-491-a<anim>.txt`,
/// `d₁ i t x y z` a line, outside git
/// (`~/ron-data/lab-experiments/2026-10-13-item-1776/`). Every cell agrees,
/// `float_lands` aside.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_the_dragoon() {
    let dir = "2026-10-13-item-1776";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 12),
        (sim::units::anim::ATTACK1, 12),
        (sim::units::anim::ATTACK2, 13),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/release-oracle-491-a{slot}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(491, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
    eprintln!("{rows} cells agree");
}

/// **The original's pivot branch on every reachable cell, for the Horse
/// Archer** (item 2997): `tools/recomp/get_position.py … pivot 137 0 <anim>
/// <time> 1` on run912e's packet for its four rows, `d₁ = 0..=360` and each of
/// the 256 turret steps; and its non-pivot sweep of node 4 at `(anim 0, time
/// 0)`, which [`offset_at`] reproduces. The tables' directory holds
/// `pivot-137-a<anim>-t<time>.txt` (`d₁ i t x y z`) and `node-137-n4.txt` (`d
/// 0 x y z …`), outside git
/// (`~/ron-data/lab-experiments/2026-10-17-item-2997/`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_the_horse_archer() {
    let dir = "2026-10-17-item-2997";
    let (mut rows, mut off) = (0, Vec::new());
    for (slot, time) in [
        (sim::units::anim::ATTACKWALK, 18),
        (sim::units::anim::ATTACK1, 18),
        (sim::units::anim::ATTACK2, 16),
        (sim::units::anim::ATTACK3, 18),
    ] {
        let path = format!("{dir}/pivot-137-a{slot}-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        let r = release(137, slot, time).expect("the row");
        for line in table.lines() {
            let f: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, f[0], f[2]) != (f[3], f[4], f[5]) {
                off.push(format!("{slot} {} {} {} {}", f[0], f[2], f[3], f[4]));
            }
            rows += 1;
        }
    }
    assert!(rows >= 4 * 92_000, "{dir}: {rows} rows");
    assert!(off.is_empty(), "{} cells disagree: {off:?}", off.len());
    let Some(table) = table(&format!("{dir}/node-137-n4.txt")) else {
        return;
    };
    let mut degrees = 0;
    for line in table.lines() {
        let f: Vec<i32> = line
            .split_whitespace()
            .take(4)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        // The sweep's argument is the degree `get_position` is handed,
        // which is [`rotation`]'s answer.
        assert_eq!(offset_at(137, 4, f[0]), (f[2], f[3]), "node 4 at {}", f[0]);
        degrees += 1;
    }
    assert_eq!(degrees, 361);
    eprintln!("{rows} cells and {degrees} degrees agree");
}

/// **The original on every degree.** `get_position(145, node 4, anim 0, time
/// 0, d)` for `d = 0..=360`, called under unicorn on run147's packet,
/// `cvttss2si` of each component; the table is `get_position <piece> <node>
/// <deg> -> <v0> <v1> …`, outside git
/// (`~/ron-data/lab-experiments/2026-09-23-item-603/`). A machine without it
/// says so.
#[test]
fn the_original_s_node_agrees_on_every_degree() {
    let path = "2026-09-23-item-603/pivot-table.txt";
    let Some(table) = table(path) else {
        return;
    };
    let mut rows = 0;
    for line in table.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        assert!(
            f.len() >= 7 && f[0] == "get_position" && f[4] == "->",
            "{line}"
        );
        let v = |i: usize| f[i].parse::<i32>().unwrap_or_else(|_| panic!("{line}"));
        let (piece, n, d) = (v(1), v(2), v(3));
        assert_eq!(offset_at(piece, n, d), (v(5), v(6)), "{line}");
        rows += 1;
    }
    assert!(rows >= 360, "{path}: {rows} rows");
    eprintln!("{rows} degrees agree");
}

/// **The MLRS's pivot node on every degree** (item 4536, `docs/RECGAME.md`
/// §12.5): `get_position(223, node 4, anim 0, time 0, d)` for `d = 0..=360`,
/// the original's under unicorn on run883b's packet (`get_position.py … sweep
/// 223 4 0 0`), `cvttss2si` of each component. The table is kept outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4536/node-223-n4.txt`). A
/// machine without it says so.
#[test]
fn the_original_s_mlrs_node_agrees_on_every_degree() {
    let path = "2026-11-22-item-4536/node-223-n4.txt";
    let Some(table) = table(path) else {
        return;
    };
    let mut degrees = 0;
    for line in table.lines() {
        let f: Vec<i32> = line
            .split_whitespace()
            .take(4)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        assert_eq!(offset_at(223, 4, f[0]), (f[2], f[3]), "node 4 at {}", f[0]);
        degrees += 1;
    }
    assert_eq!(degrees, 361);
}

/// **The Culverin Mahout's pivot node on every degree** (item 4922,
/// `docs/RECGAME.md` §17.3): `get_position(214, node 4, anim 0, time 0, d)`
/// for `d = 0..=360`, the original's under unicorn on run1324c's packet
/// (`get_position.py … sweep 214 4 0 0`), `cvttss2si` of each component. The
/// table is kept outside git
/// (`~/ron-data/lab-experiments/2026-12-01-item-4922/node-214-n4.txt`). A
/// machine without it says so.
#[test]
fn the_original_s_culverin_mahout_node_agrees_on_every_degree() {
    let path = "2026-12-01-item-4922/node-214-n4.txt";
    let Some(table) = table(path) else {
        return;
    };
    let mut degrees = 0;
    for line in table.lines() {
        let f: Vec<i32> = line
            .split_whitespace()
            .take(4)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        assert_eq!(offset_at(214, 4, f[0]), (f[2], f[3]), "node 4 at {}", f[0]);
        degrees += 1;
    }
    assert_eq!(degrees, 361);
}

/// **Item 4159r5's pivot rows agree with the original on every cell**: the
/// tables' directory holds `pivot-<piece>-n0-a<anim>-t<time>.txt` (`deg i t x
/// y z`, 361 facings × 256 turret steps), outside git
/// (`~/ron-data/lab-experiments/2026-11-15-item-4159r5/pivots/`): the
/// original's `get_position` pivot arm under unicorn on the packet that holds
/// each piece's rows — run1487 for the BMP (173), run1164 for the Flak Gun
/// (232), run1323b for the American Carbineer (844), and run1579 after
/// `init_position` for the Rifle Horse (158) and the India Dragoon (1899),
/// which read piece 139's rows ([`SAME_AS`]). Every file is read; each
/// disagreement prints as the `float_lands` cell it would be.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4159r5() {
    let dir = "2026-11-15-item-4159r5/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.node, i32::from(node), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    assert_eq!(files, 22, "{dir}");
    assert_eq!(rows, 22 * 256 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **Item 4559's pivot rows agree with the original on every cell**
/// (`docs/RECGAME.md` §12.3): the tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z`, every facing
/// degree × every turret step), outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4559/pivots/`), written by
/// `get_position.py … pivot <piece> 0 <anim> <time> 1`: the Tank (198) on
/// run1165's packet, the Anti-Aircraft Gun (231) on run1155c's, the Asian
/// Horse Archer (1193) on run991d's, and the Royal Mameluke (148) and the
/// Asian Armored Scout Car (1224, piece 169's rows by `SAME_AS`) on run1579's
/// after `init_position` (`--init`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4559() {
    let dir = "2026-11-22-item-4559/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.node, i32::from(node), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    // 198's three keys, 231's two, 1193's four, 148's six and 1224's eight.
    assert_eq!(files, 23, "{dir}");
    assert_eq!(rows, 23 * 256 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **The Royal Mameluke's walk agrees with the original on every cell** (item
/// 5134, parked 4559a): the tables' directory holds `pivot-148-n0-a10-t7.txt`
/// and `…-t21.txt` (`deg i t x y z`, every facing degree × every turret step),
/// outside git (`~/ron-data/lab-experiments/2026-12-09-item-5134/pivots/`),
/// written by `get_position.py … pivot 148 0 10 <time> 1` on run2283's packet,
/// the first on disk to store piece 148. Red with no rows (`no row for`).
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_5134() {
    let dir = "2026-12-09-item-5134/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!((r.piece, r.node), (piece, i32::from(node)), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "LAND a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("{o}");
    }
    assert_eq!((files, rows), (2, 2 * 256 * 361), "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **Item 4574's pivot rows agree with the original on every cell**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z`, every facing
/// degree × every turret step), outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4574/pivots/`), written by
/// `get_position.py … pivot <piece> 0 <anim> <time> 1` on the packet that
/// stores each piece: the Carabineer (140, piece 139's rows by `SAME_AS`) on
/// run1185's, the Anti-Aircraft Battery (233) on run1416's, the Anti-Aircraft
/// Missile (234) on run1419b's, and the Main Battle Tank (206, piece 207's
/// rows by `SAME_AS`) on run785's. Red before 139's walking row carried its
/// `float_lands`: 7 cells, four there and three on 140's own `CHAR_ATTACK1`
/// rows before they were 139's.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4574() {
    let dir = "2026-11-22-item-4574/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.node, i32::from(node), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    // 140's four keys, 233's two, 234's three and 206's two.
    assert_eq!(files, 11, "{dir}");
    assert_eq!(rows, 11 * 256 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **Item 4618's pivot rows agree with the original on every cell**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z`, every facing
/// degree × every turret step), outside git
/// (`~/ron-data/lab-experiments/2026-11-24-item-4618/pivots/`), written by
/// `get_position.py … pivot 10 0 <anim> 22 1` on run1819's packet, which
/// stores the Armed Caravan's (10) entries: its three keys.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4618() {
    let dir = "2026-11-24-item-4618/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.node, i32::from(node), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    // The Armed Caravan's three keys.
    assert_eq!(files, 3, "{dir}");
    assert_eq!(rows, 3 * 256 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **Item 4651's pivot copies agree with the original on every cell**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z`), outside git
/// (`~/ron-data/lab-experiments/2026-11-25-item-4651/pivot-cells/`), written
/// by `get_position.py --init 4,… --init 0,… pivot <piece> 0 <anim> <time> 1`:
/// the Arab Flak Gun (584, piece 232's rows by `SAME_AS`) on run1579's packet
/// and, for its `CHAR_ATTACKWALK`, run1816's; the Arab Avenger (586, 234's) on
/// run1579's.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4651() {
    let dir = "2026-11-25-item-4651/pivot-cells";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, 0);
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, c[0], c[2]) != (c[3], c[4], c[5]) {
                off += 1;
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 6, "{dir}");
    assert_eq!(rows, 6 * 256 * 361, "{dir}");
    assert_eq!(off, 0, "cells disagree");
}

/// **Item 5007's pivot keys agree with the original on every cell**
/// (`docs/RECGAME.md` §21): the tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z ret`), outside
/// git (`~/ron-data/lab-experiments/2026-12-03-item-5007/pivot-out/cells/`):
/// the 201 pivot-arm keys of the bays' lister's census that a packet on disk
/// answers, each by `init_position` of its pivot and release nodes and
/// `get_position`'s pivot arm at 361 facings and 256 turret steps, on
/// run1579's packet or the first other that holds the key. Each is looked up
/// as `Sim::guy_release_events` looks it up: [`SAME_AS`]'s source or the
/// piece's own [`RELEASES`] row.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_5007() {
    let dir = "2026-12-03-item-5007/pivot-out/cells";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.node, i32::from(node), "{name}: another node's row");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(7)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[6], 0, "{name}: get_position answered {}", c[6]);
            if release_offset_at(&r, c[0], c[2]) != (c[3], c[4], c[5]) {
                off.push(format!("{name} {} {}", c[0], c[2]));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!((files, rows), (201, 201 * 256 * 361), "{dir}");
    assert!(
        off.is_empty(),
        "{} cells disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Piece 2122's walk agrees with the original on every cell** (item
/// 5056): `get_position`'s pivot arm under unicorn on run2031's packet
/// (`~/ron-data/lab-experiments/2026-12-05-item-5056/cells`, item 5007's
/// `pivot_measure.py`), 361 facings × 256 turret steps, against
/// [`release_offset_at`] on the `(2122, CHAR_ATTACKWALK, 12)` row. Its two
/// float landings are the only cells the exact form would miss.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_2122_s_walk() {
    let dir = "2026-12-05-item-5056/cells";
    let Some(table) = table(&format!("{dir}/pivot-2122-n0-a10-t12.txt")) else {
        return;
    };
    let r = release_node(2122, sim::units::anim::ATTACKWALK, 12, 0).expect("the walk's row");
    assert_eq!((r.piece, r.node), (2122, 0));
    let (mut rows, mut off) = (0, Vec::new());
    for line in table.lines() {
        let c: Vec<i32> = line
            .split_whitespace()
            .take(7)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        assert_eq!(c[6], 0, "get_position answered {}", c[6]);
        if release_offset_at(&r, c[0], c[2]) != (c[3], c[4], c[5]) {
            off.push(format!("{} {}", c[0], c[2]));
        }
        rows += 1;
    }
    assert_eq!(rows, 256 * 361);
    assert!(
        off.is_empty(),
        "{} cells disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 4801's pivot rows agree with the original on every cell**: the
/// tables' directory holds `pivot-1196-n0-a<anim>-t<time>.txt` (`deg i t x y
/// z`, 361 facings × 256 turret steps), outside git
/// (`~/ron-data/lab-experiments/2026-11-28-item-4801/pivots/`), written by
/// `get_position.py … --init 4,<anim>,<time>,3 --init 0,<anim>,<time>,3 pivot
/// 1196 0 <anim> <time> 1` on run1579's packet.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4801() {
    let dir = "2026-11-28-item-4801/pivots";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!(r.piece, piece, "{name}: the piece's own row");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    assert_eq!(files, 3, "{dir}");
    assert_eq!(rows, 3 * 256 * 361, "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}

/// **Item 4946's pivot rows agree with the original on every cell**: the
/// tables' directory holds `pivot-1900-n0-a<anim>-t<time>.txt` (`deg i t x y
/// z`, 361 facings × 256 turret steps) and `node-1900-n4.txt`
/// (`get_position.py … sweep 1900 4 0 0`), outside git
/// (`~/ron-data/lab-experiments/2026-12-01-item-4946/pivots/`), off run1324c's
/// packet, which stores the piece's rows.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_4946() {
    let dir = "2026-12-01-item-4946/pivots";
    let (mut rows, mut off) = (0, Vec::new());
    for (anim, time) in [(10, 12), (11, 12), (12, 13), (13, 18)] {
        let name = format!("pivot-1900-n0-a{anim}-t{time}.txt");
        let r = release_node(1900, anim, time, 0).unwrap_or_else(|| panic!("no row for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            if release_offset_at(&r, c[0], c[2]) != (c[3], c[4], c[5]) {
                off.push(format!("{name} {line}"));
            }
            rows += 1;
        }
    }
    let Some(table) = table(&format!("{dir}/node-1900-n4.txt")) else {
        return;
    };
    for line in table.lines() {
        let c: Vec<i32> = line
            .split_whitespace()
            .take(4)
            .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
            .collect();
        if offset_at(1900, 4, c[0]) != (c[2], c[3]) {
            off.push(format!("node {line}"));
        }
        rows += 1;
    }
    assert_eq!(rows, 4 * 256 * 361 + 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} cells disagree: {:?}",
        off.len(),
        &off[..off.len().min(10)]
    );
}

/// **Item 5176's pivot rows agree with the original on every cell**: the seven
/// inline rows no every-cell test read before it, the Tank's (piece 194, item
/// 3244, run938b's packet) and the Mongol Nomad's (piece 149, item 3581,
/// run1224b's). The tables' directory holds
/// `pivot-<piece>-n<node>-a<anim>-t<time>.txt` (`deg i t x y z`), outside git
/// (`~/ron-data/lab-experiments/2026-12-10-item-5176/sweeps/`), written by
/// `get_position.py … pivot <piece> 0 <anim> <time> 1` on the packet each row
/// was read from; `entries` there gives each row's two points bit for bit, and
/// one restriction.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_item_5176() {
    let dir = "2026-12-10-item-5176/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("pivot-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `pivot-<piece>-n<node>-a<anim>-t<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let piece: i32 = f[1].parse().expect("piece");
        let node: i8 = f[2][1..].parse().expect("node");
        let anim: i8 = f[3][1..].parse().expect("anim");
        let time: u32 = f[4][1..].parse().expect("time");
        let r =
            release_node(piece, anim, time, node).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!((r.piece, r.node), (piece, i32::from(node)), "{name}");
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i32> = line
                .split_whitespace()
                .take(6)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let got = release_offset_at(&r, c[0], c[2]);
            if got != (c[3], c[4], c[5]) {
                off.push(format!(
                    "{piece} a{anim} t{time} ({}, {}, {}, {}) ours {got:?} z {}",
                    c[0], c[2], c[3], c[4], c[5]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    for o in &off {
        eprintln!("LAND {o}");
    }
    assert_eq!((files, rows), (7, 7 * 256 * 361), "{dir}");
    assert!(off.is_empty(), "{} cells disagree", off.len());
}
