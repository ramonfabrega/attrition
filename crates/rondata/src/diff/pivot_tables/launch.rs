//! The original's launch bays against ours, every heading of the kept
//! sweeps (items 3813 to 5007).
use super::{names, table};
use sim::data::launch::{BAYS, bay, bay_offset, point};
use sim::movement::Angle;
use sim::world::Pos;

/// **Piece 77's rows agree with the original at every heading** (item 3813):
/// `get_position.py … sweep 77 0 <anim> <time>` on run1472's packet, one file
/// a row, `deg i x y z` at every whole degree 0..=360. The tables' directory
/// holds `sweep-77-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-03-item-3813/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_77() {
    let dir = "2026-11-03-item-3813/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 77) {
        let path = format!("{dir}/sweep-77-n0-a{a}-t{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 31 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Piece 384's bays agree with the original at every heading** (item 4277,
/// `docs/CLIENT_INPUT.md` §25): `get_position.py … sweep 384 0 <anim> <time>`
/// on run1615b's packet, one file a row, `deg i x y z` at every whole degree
/// 0..=360. The tables' directory holds `sweep-384-n0-a<anim>-t<time>.txt`,
/// outside git (`~/ron-data/lab-experiments/2026-11-15-item-4277/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_384() {
    let dir = "2026-11-15-item-4277/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 384) {
        let path = format!("{dir}/sweep-384-n0-a{a}-t{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **`MERCHANTDUTCH`'s bays agree with the original at every heading** (item
/// 4820, `docs/RECGAME.md` §14.3): the Armed Merchant's packed piece 6348
/// (`sweep_keys.py` on run1854's packet, its three stored rows; run1579's
/// `init_position` gives the same sweeps byte for byte) and the family's five
/// others on run1579's packet, 6686 through [`SAME_AS`], one file a key. The
/// tables' directory holds `sweep-<piece>-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-28-item-4820/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_merchantdutch() {
    let dir = "2026-11-28-item-4820/sweeps";
    let keys: Vec<(i32, i8, u32)> = [6348, 6686]
        .iter()
        .flat_map(|&p| [(p, 11, 12), (p, 12, 9), (p, 13, 15)])
        .chain(
            [8460, 8798]
                .iter()
                .flat_map(|&p| [(p, 11, 1), (p, 12, 7), (p, 13, 4)]),
        )
        .chain(
            [10572, 10910]
                .iter()
                .flat_map(|&p| [(p, 11, 12), (p, 12, 14), (p, 13, 12)]),
        )
        .collect();
    let (mut rows, mut off) = (0, Vec::new());
    for &(p, a, t) in &keys {
        let b = bay(p, a, t, 0).unwrap_or_else(|| panic!("{p} a{a} t{t}: no row"));
        let path = format!("{dir}/sweep-{p}-n0-a{a}-t{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{p} a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 18 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Mortar's bays agree with the original at every heading** (item 4841,
/// `docs/RECGAME.md` §7.1): piece 224's two keys that play, `CHAR_ATTACK1` and
/// `CHAR_ATTACK2` at frame 49 on node 0, swept on run1579's packet after
/// `init_position`. The tables' directory holds
/// `sweep-224-n0-a<anim>-t49.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-29-item-4841/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_mortar() {
    let dir = "2026-11-29-item-4841/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for a in [11, 12] {
        let b = bay(224, a, 49, 0).unwrap_or_else(|| panic!("224 a{a}: no row"));
        let path = format!("{dir}/sweep-224-n0-a{a}-t49.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 2 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Pieces 258 and 259 agree with the original at every heading** (item
/// 3829): `get_position.py … sweep <piece> <node> 12 <time>` on run1472's
/// packet, one file a node. The tables are kept outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3829/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_pieces_258_and_259() {
    let dir = "2026-11-04-item-3829/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (piece, node, time) in [(258, 0, 1), (258, 1, 1), (259, 0, 9), (259, 1, 4)] {
        let b = bay(piece, sim::units::anim::ATTACK2, 1, node).expect("a row");
        let path = format!("{dir}/sweep-{piece}-n{node}-a12-t{time}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!("{piece} n{node} deg {}: {x},{y}", f[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 4 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Piece 80's rows agree with the original at every heading** (item 3827,
/// `docs/GOLDEN.md` §152.11): `get_position.py … sweep 80 0 <anim> <time>` on
/// run1472's packet, as piece 77's. The tables' directory holds
/// `sweep-80-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3827/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_80() {
    let dir = "2026-11-04-item-3827/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 80) {
        let path = format!("{dir}/sweep-80-n0-a{a}-t{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 27 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Piece 94's rows agree with the original at every heading** (item 3834,
/// `docs/GOLDEN.md` §152.13): `get_position.py … sweep 94 0 <anim> <time>` on
/// run1472's packet, as piece 80's. The tables' directory holds
/// `sweep-94-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3834/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_94() {
    let dir = "2026-11-04-item-3834/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 94) {
        let path = format!("{dir}/sweep-94-n0-a{a}-t{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Item 4159r4's rows agree with the original at every heading**: the
/// tables' directory holds `sweep-<piece>-0-<anim>-<time>.txt` (`deg r x y z
/// …` at every whole degree 0..=360) for pieces 1814, 1837, 1851 and 81,
/// outside git (`~/ron-data/lab-experiments/2026-11-15-item-4159r4/sweeps/`),
/// written by `init_position` and then `get_position` on run1579's packet.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4159r4() {
    let dir = "2026-11-15-item-4159r4/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    let pieces = [1814, 1837, 1851, 81];
    for &(p, a, t, b) in BAYS.iter().filter(|r| pieces.contains(&r.0)) {
        let path = format!("{dir}/sweep-{p}-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{p} a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, (7 + 31 + 3 + 3) * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Slingers' rows agree with the original at every heading** (item 4507,
/// `docs/RECGAME.md` §11.1): the tables' directory holds
/// `sweep-32-0-<anim>-<time>.txt` (`deg r x y z …` at every whole degree
/// 0..=360) for piece 32's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-21-item-4507/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. run17's
/// centroids held 205, 324 and 345 of the 361 headings.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_slingers() {
    let dir = "2026-11-21-item-4507/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 32) {
        let path = format!("{dir}/sweep-32-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Crossbowmen's rows agree with the original at every heading** (item
/// 4517, `docs/RECGAME.md` §12): the tables' directory holds
/// `sweep-122-0-<anim>-<time>.txt` (`deg r x y z …` at every whole degree
/// 0..=360) for piece 122's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-21-item-4517/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. Until then
/// they were item 3347's planar one-shot rows in [`super::MEASURED`].
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_crossbowmen() {
    let dir = "2026-11-21-item-4517/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 122) {
        let path = format!("{dir}/sweep-122-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Musketeers' rows agree with the original at every heading** (item
/// 4591, `docs/RECGAME.md` §13): the tables' directory holds
/// `sweep-49-0-<anim>-<time>.txt` for piece 49's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-23-item-4591/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. Until then
/// they were item 3691's fit to the disk's rounds, which held 357, 361 and 329
/// of the 361 headings.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_musketeers() {
    let dir = "2026-11-23-item-4591/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 49) {
        let path = format!("{dir}/sweep-49-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Piece 1494's bays agree with the original at every heading** (item 4558):
/// `get_position.py … --init 0,<anim>,<time>,3 sweep 1494 0 <anim> <time>` on
/// run1579's packet, one file a key, `deg i x y z` at every whole degree
/// 0..=360. The tables' directory holds `sweep-1494-0-<anim>-<time>.txt`,
/// outside git (`~/ron-data/lab-experiments/2026-11-22-item-4558/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_fusiliers() {
    let dir = "2026-11-22-item-4558/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 1494) {
        let path = format!("{dir}/sweep-1494-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Item 4159r5's rows agree with the original at every heading**: the
/// tables' directory holds `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg r x
/// y z …` at every whole degree 0..=360) for the 43 plain pieces, the Armed
/// Supply Wagon and the pivot pieces' events past their restriction count,
/// outside git (`~/ron-data/lab-experiments/2026-11-15-item-4159r5/sweeps/`),
/// written by `init_position` and then `get_position` on run1579's packet.
/// Every file is read and each key is looked up the way [`launch_point`] looks
/// it up, so a [`GUNS`] row and the figure's own square (piece 15, whose rows
/// are zero) are checked as well as [`BAYS`]'.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4159r5() {
    let dir = "2026-11-15-item-4159r5/sweeps";
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`, the node possibly `-1`.
        let stem = &name["sweep-".len()..name.len() - ".txt".len()];
        let (piece, rest) = stem.split_once('-').expect("piece");
        let (node, rest) = match rest.strip_prefix('-') {
            Some(r) => {
                let (n, r) = r.split_once('-').expect("node");
                (-n.parse::<i8>().expect("node"), r)
            }
            None => {
                let (n, r) = rest.split_once('-').expect("node");
                (n.parse::<i8>().expect("node"), r)
            }
        };
        let (anim, time) = rest.split_once('-').expect("anim");
        let (piece, anim, time): (i32, i8, u32) = (
            piece.parse().expect("piece"),
            anim.parse().expect("anim"),
            time.parse().expect("time"),
        );
        let b = bay(piece, anim, time, node);
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y, z) = b.map_or((0, 0, 0), |b| {
                let (x, y) = b.offset((f[0] + 180) % 360);
                (x, y, i64::from(b.dz))
            });
            if (x, y, z) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{z} against {},{},{}",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    // 43 pieces' 120 distinct keys, the Armed Supply Wagon's four, and the
    // pivot pieces' nine past their restriction count (207, 232, 234).
    assert_eq!(files, 133, "{dir}");
    assert_eq!(rows, 133 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Piece 736's rows agree with the original at every heading** (item 4547):
/// the tables' directory holds `sweep-736-0-<anim>-<time>.txt` for the piece's
/// three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4547/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. `fit_bay.py`
/// finds piece 1440's regions to the point (534, 319 and 28 lattice points),
/// so the rows are 1440's centroids.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_736() {
    let dir = "2026-11-22-item-4547/sweeps";
    let (mut rows, mut off) = (0, Vec::new());
    for (a, t) in [
        (sim::units::anim::ATTACK1, 21),
        (sim::units::anim::ATTACK2, 22),
        (sim::units::anim::ATTACK3, 16),
    ] {
        let b = bay(736, a, t, 0).expect("piece 736's bay");
        let path = format!("{dir}/sweep-736-0-{a}-{t}.txt");
        let Some(table) = table(&path) else {
            return;
        };
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Item 4559's plain rows agree with the original at every heading**
/// (`docs/RECGAME.md` §12.3): the tables' directory holds
/// `sweep-<piece>-0-<anim>-<time>.txt` (`deg i x y z` at every whole degree
/// 0..=360) for the American Bombard (921), the Native American Bowmen (1528)
/// and the Machine Gun (73), 35 keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4559/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. Every file is
/// read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4559() {
    let dir = "2026-11-22-item-4559/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 35, "{dir}");
    assert_eq!(rows, 35 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 4618's rows agree with the original at every heading**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg i x y z` at every whole
/// degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-24-item-4618/sweeps/`): 75 keys,
/// written by `init_position` and then `get_position` on run1579's packet for
/// the Elite Longbowman (128, six), the Xopilli Atlatl (37, three), the Main
/// Battle Tank's node-1 tracers (206, four, two of them 4574's rows) and the
/// Albatross (238, sixteen, two [`GUNS`] rows), and on run1819's for the Asian
/// and Native American Advanced Machine Guns (1133 after `init_position`, 31;
/// 1485's stored rows, twelve) and the Native American TOW (1499, three).
/// Every file is read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4618() {
    let dir = "2026-11-24-item-4618/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 75, "{dir}");
    assert_eq!(rows, 75 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 4574's rows agree with the original at every heading**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg i x y z` at every whole
/// degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4574/sweeps/`): 87 written by
/// `init_position` and then `get_position` on run1579's packet for the seven
/// plain pieces (67, 222, 1131, 1133 and 1485 by frame; the Fighters 242 and
/// 243, sixteen a piece, by node), and four of the pivot pieces' node-1 events
/// off the packets that store them (206 on run785, 233 on run1416). Every file
/// is read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4574() {
    let dir = "2026-11-22-item-4574/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 91, "{dir}");
    assert_eq!(rows, 91 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The Carrack's nine release keys agree with the original at every
/// heading** (item 4625): `get_position.py … --init <node>,<anim>,<time>,3
/// sweep 292 <node> <anim> <time>` on run1579's packet, one file a key, under
/// the tables' directory
/// (`~/ron-data/lab-experiments/2026-11-23-item-4625/sweeps/`, outside git).
/// Every heading agrees: node 2's `CHAR_ATTACK2` frame 24 at heading 283,
/// which no lattice point reproduces with the other 360, is
/// [`BAY_FLOAT_LANDS`]' row since item 5136.
#[test]
fn the_carrack_s_release_agrees_at_every_heading() {
    let dir = "2026-11-23-item-4625/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = bay_offset(piece, anim, time, node, c[0] as i32).expect("the bay");
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 9, "{dir}");
    assert_eq!(rows, 9 * 361, "{dir}");
    assert_eq!(off, Vec::<String>::new());
}

/// **Item 4651's keys agree with the original at every heading**
/// (`docs/COMBAT.md` §55): the tables' directory holds
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg ret x y z …` at every whole
/// degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-25-item-4651/sweeps/`): 659 keys the
/// bays' lister named, written by `tools/recomp/sweep_keys.py`
/// (`init_position`, then `get_position`) on run1579's packet, and
/// `sweep-584-1-10-14.txt` on run1816's (run1579 lacks the walk). Each key is
/// looked up as [`launch_point`] looks it up: 561 through [`SAME_AS`], 66 by
/// their own [`BAYS`] rows and 32 by four [`GUNS`] rows.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4651() {
    let dir = "2026-11-25-item-4651/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 659, "{dir}");
    assert_eq!(rows, 659 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 5007's keys agree with the original at every heading**
/// (`docs/RECGAME.md` §21): the tables' directory holds the 434 bay-arm keys
/// of the pieces outside every held family that the bays' lister named at
/// `6055e4533` (`~/ron-data/lab-experiments/2026-12-03-item-5007/sweeps/`,
/// outside git), written by `tools/recomp/sweep_keys.py` on run1579's packet,
/// and fifteen on the first other packet on disk whose `init_position` answers
/// (run1164, run1224b, run1324c, run1001d, run1603, run985b, run1608): the
/// walks and the Spy's dart run1579 does not hold. Each key is looked up as
/// [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_5007() {
    let dir = "2026-12-03-item-5007/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!((files, rows), (434, 434 * 361), "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// The keys [`every_held_bay_arm_key_agrees_at_every_heading`] sweeps: 2,046
/// on run1579's packet and 33 on the first other packet whose
/// `init_position` answers (the walks run1579 does not hold, the Spy's dart,
/// and the Armed Supply Wagon's four node-`-1` keys, run1591's).
const HELD_KEYS_SWEPT: usize = 2079;

/// none since item 5136 pinned the Carrack's one float landing (item 4625:
/// heading 283, the original's `70.99998` truncated to 70, which no lattice
/// point holds with the other 360) in [`BAY_FLOAT_LANDS`]. 2,079 of 2,079
/// agree at 361 of 361.
const HELD_KEYS_OFF: &[&str] = &[];

/// **Every held bay-arm key of the install, against the original at every
/// heading** (item 5007, parked 4663a; `docs/RECGAME.md` §21): the tables'
/// directory holds `sweep_keys.py`'s sweeps of every `<RELEASEEVENT>` key the
/// bays' lister (`RON_LISTER_KEYS=all`) finds held on the bay arm — by a
/// [`BAYS`] or [`GUNS`] row, a planar [`MEASURED`] row, or a `pivot::RELEASES`
/// row of a node past the piece's restrictions, which leaves from its own
/// entry alone (`pivot::release_point`) — outside git
/// (`~/ron-data/lab-experiments/2026-12-03-item-5007/held-sweeps/`). Each key
/// is looked up the way `Sim::guy_release_events` looks it up, and the keys
/// whose 361 headings do not all agree are named.
#[test]
fn every_held_bay_arm_key_agrees_at_every_heading() {
    let dir = "2026-12-03-item-5007/held-sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut off) = (0, Vec::new());
    for name in names {
        // `sweep-15--1-10-1.txt`: a node of `-1` splits to an empty field.
        let stem = &name["sweep-".len()..name.len() - ".txt".len()];
        let f: Vec<String> = stem.split('-').fold(Vec::new(), |mut v, x| {
            match v.last_mut() {
                Some(last) if last.is_empty() => *last = format!("-{x}"),
                _ => v.push(x.to_string()),
            }
            v
        });
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[0].parse().expect("piece"),
            f[1].parse().expect("node"),
            f[2].parse().expect("anim"),
            f[3].parse().expect("time"),
        );
        let pivot = sim::data::pivot::release_node(piece, anim, time, node);
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        let mut bad = 0;
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let ours = if let Some(r) = pivot {
                let alone = sim::data::pivot::Release { pivot: [0; 3], ..r };
                let (x, y, z) = sim::data::pivot::release_offset_at(&alone, c[0] as i32, 0);
                (i64::from(x), i64::from(y), i64::from(z))
            } else if let Some(b) = bay(piece, anim, time, node) {
                let (x, y) = bay_offset(piece, anim, time, node, c[0] as i32).expect("the bay");
                (x, y, i64::from(b.dz))
            } else {
                let n = sim::data::launch::node(piece, anim, time)
                    .unwrap_or_else(|| panic!("{name}: no row holds it"));
                // The planar row at the whole degree's own angle.
                let facing = Angle((((c[0] + 180) % 360) * (1i64 << 32) / 360) as u32 as i32);
                let p = point(Pos::new(0, 0), facing, n);
                (i64::from(p.x), i64::from(p.y), i64::from(n.dz))
            };
            if ours != (c[2], c[3], c[4]) {
                bad += 1;
            }
        }
        if bad > 0 {
            off.push(format!("{name}: {bad}"));
        }
        files += 1;
    }
    eprintln!("held keys: {files} swept, {} off: {off:?}", off.len());
    assert_eq!(files, HELD_KEYS_SWEPT, "{dir}");
    assert_eq!(off, HELD_KEYS_OFF, "the held keys a heading parts");
}

/// **Every Explorer art set's dagger agrees with the original at every
/// heading** (item 4878): `sweep_keys.py` on run1579's packet, type 71's six
/// sets (21, 373, 725, 1077, 1429, 1781) at the one key `(0, CHAR_ATTACK2,
/// 23)`, under the tables' directory
/// (`~/ron-data/lab-experiments/2026-11-30-item-4878/sweeps/`, outside git): 6
/// × 361 headings, none off.
#[test]
fn every_explorer_s_dagger_agrees_at_every_heading() {
    let dir = "2026-11-30-item-4878/sweeps";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 6, "the six sets' sweeps");
    assert_eq!(rows, 6 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The desert Fighter's and the Culverin Mahout's releases agree with the
/// original at every heading** (item 4925, `docs/RECGAME.md` §17.4): the
/// sixteen `(node, CHAR_ATTACK2, frame)` keys of piece 241 (run1579's packet,
/// `init_position`) and the five node-2 keys of piece 214 (run1324c's packet,
/// its stored entries), under the tables' directory
/// (`~/ron-data/lab-experiments/2026-12-01-item-4925/oracle/`, outside git):
/// 21 × 361 headings, none off.
#[test]
fn the_desert_fighter_and_the_culverin_mahout_agree_at_every_heading() {
    let dir = "2026-12-01-item-4925/oracle";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 21, "sixteen of 241's and five of 214's");
    assert_eq!(rows, 21 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The Fighter's two guns agree with the original at every heading** (item
/// 4930, `docs/RECGAME.md` §17.4): piece 239's node-0 and node-1
/// `CHAR_ATTACK2` keys at frames 1 and 11, swept on run1579's packet
/// (`init_position`), under the tables' directory
/// (`~/ron-data/lab-experiments/2026-12-01-item-4930/oracle/`, outside git): 4
/// × 361 headings, none off. Item 853's rows held 349 and 337.
#[test]
fn the_fighter_s_two_guns_agree_at_every_heading() {
    let dir = "2026-12-01-item-4930/oracle";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 4, "piece 239's two nodes at frames 1 and 11");
    assert_eq!(rows, 4 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The ninth's launch keys agree with the original at every heading** (item
/// 4946): the tables' directory holds the seven sweeps above
/// (`~/ron-data/lab-experiments/2026-12-01-item-4946/oracle/`, outside git): 7
/// × 361 headings, none off.
#[test]
fn the_ninth_s_launch_keys_agree_at_every_heading() {
    let dir = "2026-12-01-item-4946/oracle";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 7, "three of 209's, two of 247's, two of 288's");
    assert_eq!(rows, 7 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The Brig's keys agree with the original at every heading** (item 4995):
/// the tables' directory holds the three sweeps above
/// (`~/ron-data/lab-experiments/2026-12-02-item-4995/sweeps-run1579/`, outside
/// git): 3 × 361 headings, none off.
#[test]
fn the_tenth_s_brig_keys_agree_at_every_heading() {
    let dir = "2026-12-02-item-4995/sweeps-run1579";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 3, "the Brig's three keys");
    assert_eq!(rows, 3 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The Bomber's keys agree with the original at every heading** (item 5001):
/// the tables' directory holds the ten sweeps
/// (`~/ron-data/lab-experiments/2026-12-02-item-5001/sweeps-run1968/`, outside
/// git): 10 × 361 headings, none off.
#[test]
fn the_tenth_s_bomber_keys_agree_at_every_heading() {
    let dir = "2026-12-02-item-5001/sweeps-run1968";
    let Some(names) = names(dir) else {
        return;
    };
    let mut names: Vec<_> = names
        .into_iter()
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let Some(table) = table(&format!("{dir}/{name}")) else {
            return;
        };
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 10, "the Bomber's ten keys");
    assert_eq!(rows, 10 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}
