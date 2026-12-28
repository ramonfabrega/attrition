//! The original's pivot tables against ours, off files kept outside git:
//! `get_position` under unicorn on run2906's packet, every cell. They ask
//! the fixture door (`testenv::experiment`), so a gate with
//! `--require-fixtures` runs them or names the missing table; as tests of
//! `sim` they read a variable nothing set and skipped on every gate.
use sim::data::pivot::{offset_at, release_node, release_offset_at};
use sim::units::anim::ATTACKWALK;

mod launch;
mod release;
mod turn;

/// The experiments' directory, which every table's name is under.
fn lab() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("ron-data/lab-experiments")
}

/// The kept table `name`, a path under the experiments' directory, or
/// `None` on a machine without it, which the audit records.
fn table(name: &str) -> Option<String> {
    let Some(path) = crate::testenv::experiment(&lab(), name) else {
        eprintln!("skipping: no {name}");
        return None;
    };
    Some(std::fs::read_to_string(path).expect("a kept table"))
}

/// The file names in the kept directory `dir`, or `None` where it is gone:
/// the directory's own name is asked of the door then, so the audit has its
/// missing row. Each file is asked by the [`table`] that reads it.
fn names(dir: &str) -> Option<Vec<String>> {
    let Ok(entries) = lab().join(dir).read_dir() else {
        assert_eq!(table(dir), None, "{dir}: a directory");
        return None;
    };
    Some(
        entries
            .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
            .collect(),
    )
}

/// The first `N` integers of a table's row.
fn row<const N: usize>(line: &str) -> [i32; N] {
    let mut cells = line.split_whitespace();
    std::array::from_fn(|_| {
        let cell = cells.next().and_then(|c| c.parse().ok());
        cell.unwrap_or_else(|| panic!("{N} integers: {line}"))
    })
}

/// **Piece 4234's walk agrees with the original on every cell** (item
/// 5570, `docs/RECGAME.md` §224): `get_position`'s pivot arm, 361 facings
/// × 256 turret steps, for the Armed Caravan's age-2 piece's eight
/// `CHAR_ATTACKWALK` keys, the ones parked 5007b, against
/// [`release_offset_at`] on each key's row. A line is `deg i t x y z ret`,
/// written by `pivot_measure.py` beside the tables. Seen red with no row,
/// and with one cell of one row moved.
#[test]
fn the_original_s_release_agrees_on_every_cell_for_piece_4234_s_walk() {
    let mut off = Vec::new();
    for time in [3, 9, 12, 17, 20, 22, 24, 29] {
        let name = format!("2026-12-23-item-5570/out/cells/pivot-4234-n0-a10-t{time}.txt");
        let Some(table) = table(&name) else {
            continue;
        };
        let r =
            release_node(4234, ATTACKWALK, time, 0).unwrap_or_else(|| panic!("no row for {name}"));
        assert_eq!((r.piece, r.node), (4234, 0), "{name}: the piece's own row");
        for line in table.lines() {
            let [d, _, t, x, y, z, ret] = row(line);
            assert_eq!(ret, 0, "get_position answered {ret}");
            if release_offset_at(&r, d, t) != (x, y, z) {
                off.push(format!("t{time} {d} {t}"));
            }
        }
        assert_eq!(table.lines().count(), 256 * 361, "{name}");
    }
    assert!(
        off.is_empty(),
        "{} cells disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The two nodes of item 5568 agree with the original on every degree**:
/// a line is the degree, the return, then the point truncated
/// (`get_position.py … sweep <piece> 4 0 0`). Seen red with one node moved.
#[test]
fn the_original_s_nodes_agree_on_every_degree_for_item_5568() {
    for piece in [575, 4234] {
        let name = format!("2026-12-23-item-5568/nodes/node-{piece}-n4.txt");
        let Some(table) = table(&name) else {
            continue;
        };
        for line in table.lines() {
            let [d, _, x, y] = row(line);
            assert_eq!(offset_at(piece, 4, d), (x, y), "{piece} at {d}");
        }
        assert_eq!(table.lines().count(), 361, "{piece}");
    }
}
