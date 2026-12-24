//! **A building's queue and its garrison, laid** (item 5605,
//! `docs/CLIENT_INPUT.md` §140): where `IFaceSelected::update_queue
//! @00824200` and `IFaceGarrison::update_visibility@00806170` stand each
//! button, what it stands for and the number on it. Both are functions of
//! plain values, compared whole with `panels-5619.tsv`, the original's two
//! functions run on a packet.

use super::left::Span;

/// The queue's places in the selected panel, past the progress button's:
/// ten, 30 by 32 (interface.xml's `queue` and `queue_streamlined`).
const PLACES: usize = 10;

/// **One of the queue's buttons** in the selected panel's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Queued {
    /// The queue's slot its click cancels: a run's first.
    pub slot: usize,
    pub span: Span,
    /// The run's length, or 0 where the button writes none.
    pub number: usize,
}

/// The progress button's rectangle, slot 0's, as `update_queue` leaves it.
/// An open bar's first redraw moves it to (139, 37), its line's left and two
/// under it, and a wrapped line's height down (`IFaceSelected::draw_progress
/// @00823080`; run2939's photograph, §140.1).
pub fn progress_place(closed: bool) -> Span {
    if closed {
        (38, 125, 99, 164)
    } else {
        (136, 36, 197, 75)
    }
}

fn place(closed: bool, i: usize) -> Span {
    let i = i as i32;
    let (x, y) = if closed {
        (258 + 33 * i, 130)
    } else {
        (136 + 31 * (i % 5), 92 + 33 * (i / 5))
    };
    (x, y, x + 30, y + 32)
}

/// **The queue's buttons** for a queue of `types`, the progress button
/// first (§140.1). `folds` is a University's, whose runs are one button at
/// any length; `wraps` that the panel's progress line takes two, which an
/// open bar gives its first row for.
pub fn queue<T: PartialEq>(types: &[T], closed: bool, folds: bool, wraps: bool) -> Vec<Queued> {
    let Some(head) = types.first() else {
        return Vec::new();
    };
    let wraps = wraps && !closed;
    let run = types.iter().take_while(|t| folds && *t == head).count();
    let mut v = vec![Queued {
        slot: 0,
        span: progress_place(closed),
        number: if run > 1 { run } else { 0 },
    }];
    let folds = folds || types.len() > if wraps { 6 } else { 11 };
    let mut at = if wraps { 5 } else { 0 };
    let mut slot = run.max(1);
    while slot < types.len() && at < PLACES {
        let same = types[slot..].iter().take_while(|t| **t == types[slot]);
        let n = if folds { same.count() } else { 1 };
        v.push(Queued {
            slot,
            span: place(closed, at),
            number: if n > 1 { n } else { 0 },
        });
        at += 1;
        slot += n;
    }
    v
}

/// **The infinite queue's button**, laid beside any queue whose first entry
/// is no disband; `wrapped` the height of a progress line that takes two,
/// else 0, which moves an open bar's down.
pub fn infinite(closed: bool, wrapped: i32) -> Span {
    if closed {
        (241, 150, 255, 164)
    } else {
        (277, 80 + wrapped, 291, 94 + wrapped)
    }
}

/// A garrison's cell and the gap between two (`IFACEGARRISON`'s `spacing`).
const CELL: (i32, i32) = (50, 30);
const GAP: i32 = 2;

/// **One of the garrison's buttons** in its window's own coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inside {
    pub span: Span,
    /// The units it stands for, by their place in the chain, in its order.
    pub units: Vec<usize>,
    /// Whether it stands for its type: the count is then written on it.
    pub by_type: bool,
    /// Whether the cell was divided to fit (`use_small_icon`).
    pub small: bool,
}

/// **The garrison's buttons** for a chain of units, each its owner and its
/// type, in a window of `size` (§140.2): a type's button is one owner's.
/// `by_type` is the profile's `prefs & 0x20000`.
pub fn garrison(types: &[(u8, i32)], size: (i32, i32), closed: bool, by_type: bool) -> Vec<Inside> {
    let (cols, rows) = (
        (size.0 + 2 * GAP) / (CELL.0 + GAP),
        (size.1 + 2 * GAP) / (CELL.1 + GAP),
    );
    if cols <= 0 || rows <= 0 {
        return Vec::new();
    }
    let n = types.len() as i32;
    let by = (1..).find(|k| k * k * cols * rows >= n).unwrap_or(1);
    let mut kinds = types.to_vec();
    kinds.sort_unstable();
    kinds.dedup();
    let by_type = by_type && by > 1 && (2..=cols * rows).contains(&(kinds.len() as i32));
    let units: Vec<Vec<usize>> = if by_type {
        let of = |k: &(u8, i32)| (0..types.len()).filter(|&i| types[i] == *k).collect();
        kinds.iter().map(of).collect()
    } else {
        (0..types.len()).map(|i| vec![i]).collect()
    };
    let by = if by_type { 1 } else { by };
    let (w, h, gap) = (CELL.0 / by, CELL.1 / by, GAP / by);
    let (cols, rows) = (cols * by, rows * by);
    let lay = |(i, units): (usize, Vec<usize>)| {
        let i = i as i32;
        // By type down the columns, else along the rows; a closed bar's from
        // the window's far corner.
        let (c, r) = if by_type {
            (i / rows, i % rows)
        } else {
            (i % cols, i / cols)
        };
        let (c, r) = if closed {
            (cols - 1 - c, rows - 1 - r)
        } else {
            (c, r)
        };
        let (x, y) = (c * (w + gap), r * (h + gap));
        Inside {
            span: (x, y, x + w, y + h),
            units,
            by_type,
            small: by > 1,
        }
    };
    units.into_iter().enumerate().map(lay).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The poked text's height, `panel_buttons.py`'s `WRAPPED`.
    const WRAPPED: i32 = 24;
    const BUILDING: &str = "4";
    /// The garrison's window at 1920 wide, by the bar.
    const SIZE: [(i32, i32); 2] = [(938, 161), (613, 161)];
    /// Every which unit of a posed chain is another slot's.
    const ALLIED: usize = 3;

    /// A button as the table has it: id, rectangle, type, unit, number,
    /// small, the owner's step past the building's. The table's −1 is none.
    type Row = (i32, Span, i32, i32, i32, i32, i32);

    fn ours(window: &str, case: &str, closed: bool) -> Vec<Row> {
        if window == "queue" {
            let (words, types) = case.rsplit_once(' ').unwrap_or(("", case));
            let types: Vec<i32> = types.split(',').filter_map(|t| t.parse().ok()).collect();
            if types.is_empty() {
                return Vec::new();
            }
            let wraps = words.contains("wraps");
            let v = queue(&types, closed, words.contains("university"), wraps);
            let mut v: Vec<Row> = v
                .iter()
                .map(|q| {
                    (
                        q.slot as i32,
                        q.span,
                        types[q.slot],
                        -1,
                        q.number as i32,
                        0,
                        0,
                    )
                })
                .collect();
            let wrapped = if wraps { WRAPPED } else { 0 };
            v.push((0, infinite(closed, wrapped), -1, -1, 0, 0, 0));
            return v;
        }
        let words: Vec<&str> = case.split('/').collect();
        let n = |k: usize| words.get(k).map_or(0, |f| f.parse().expect("a count"));
        let allied = words.get(3).is_some_and(|seat| *seat != "own");
        let types: Vec<(u8, i32)> = (0..n(0))
            .map(|i| {
                let owner = allied && (i as usize).is_multiple_of(ALLIED);
                (owner.into(), 50 + i % n(1))
            })
            .collect();
        let mut size = SIZE[usize::from(closed)];
        if n(4) != 0 {
            size.0 = n(4);
        }
        garrison(&types, size, closed, n(2) != 0)
            .iter()
            .map(|b| {
                let first = b.units[0];
                let (ty, unit, n) = if b.by_type {
                    (types[first].1, -1, b.units.len() as i32)
                } else {
                    (-1, 1000 + first as i32, 0)
                };
                (
                    -1,
                    b.span,
                    ty,
                    unit,
                    n,
                    b.small.into(),
                    types[first].0.into(),
                )
            })
            .collect()
    }

    /// **Every button of every poked case** (§140): 112 cases of the queue
    /// and the garrison, under an open bar (run1164) and a closed one
    /// (run2883b), the original's two functions run by
    /// `tools/recomp/panel_buttons.py`.
    #[test]
    fn every_button_of_the_table() {
        let home = std::env::var_os("HOME").unwrap_or_default();
        let path = std::path::Path::new(&home).join("ron-data/mouse-capture/panels-5619.tsv");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                let why = format!("{}: {e}; `tools/recomp/panel_buttons.py`", path.display());
                assert!(std::env::var_os("RON_FIXTURE_AUDIT_DIR").is_none(), "{why}");
                return println!("skipping: {why}");
            }
        };
        let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
        let (mut cases, mut buttons) = (0, 0);
        for case in rows.chunk_by(|a, b| a[..4] == b[..4]) {
            let (closed, window, name) = (case[0][1] == "0", case[0][2], case[0][3]);
            if name == "held" {
                continue;
            }
            let n = |f: &str| f.parse::<i32>().unwrap_or(-1);
            let whose = case.iter().filter_map(|f| f.get(11)).map(|f| n(f)).min();
            let whose = whose.unwrap_or(0);
            let mut theirs: Vec<Row> = case
                .iter()
                .filter(|f| f[4] != "none" && f[9] != BUILDING)
                .map(|f| {
                    let span = (n(f[5]), n(f[6]), n(f[7]), n(f[8]));
                    let step = if window == "queue" {
                        0
                    } else {
                        n(f[11]) - whose
                    };
                    (n(f[4]), span, n(f[10]), n(f[12]), n(f[13]), n(f[14]), step)
                })
                .collect();
            let mut ours = ours(window, name, closed);
            theirs.sort_unstable();
            ours.sort_unstable();
            assert_eq!(theirs, ours, "closed {closed}, {window} {name}");
            cases += 1;
            buttons += ours.len();
        }
        println!("{cases} cases, {buttons} buttons");
        assert_eq!(cases, 112);
    }
}
