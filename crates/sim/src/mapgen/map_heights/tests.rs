use super::*;
use crate::mapgen::MapGrid;

/// `LineState`'s walk: both ends, one tile a step along the longer axis,
/// a point for a zero-length line.
#[test]
fn a_line_walks_its_longer_axis_end_to_end() {
    assert_eq!(line(3, 3, 3, 3), vec![(3, 3)]);
    assert_eq!(line(0, 0, 3, 0), vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
    assert_eq!(line(0, 0, 0, -2), vec![(0, 0), (0, -1), (0, -2)]);
    assert_eq!(
        line(0, 0, 4, 2),
        vec![(0, 0), (1, 1), (2, 1), (3, 2), (4, 2)]
    );
    assert_eq!(line(0, 0, 1, 3), vec![(0, 0), (0, 1), (1, 2), (1, 3)]);
    assert_eq!(line(0, 0, 2, 2), vec![(0, 0), (1, 1), (2, 2)]);
}

/// `create_doobers` flattens an oil cell that carries the rock bit,
/// box and border as `terraform_for_building` draws them, and leaves
/// an oil cell without it, and every vertex outside the box, alone.
#[test]
fn an_oil_cell_with_rock_is_flattened_and_nothing_else_moves() {
    let mut g = MapGrid::new(8, 8);
    g.cells[3 * 8 + 3].flags |= OIL | ROCK;
    g.cells[6 * 8 + 1].flags |= OIL;
    let w = VERTS * g.xs + 1;
    let before: Vec<Single> = (0..w * w)
        .map(|i| Single::from_i32(10 + (i % w) * 3 + (i / w) * 7))
        .collect();
    let mut z = before.clone();
    create_doobers(&g, &mut z);
    let (x0, x1) = (11, 18);
    let inner = z[(14 * w + 14) as usize];
    for y in 0..w {
        for x in 0..w {
            let (b, a) = (before[(y * w + x) as usize], z[(y * w + x) as usize]);
            let inside = (x0..x1).contains(&x) && (x0..x1).contains(&y);
            if !inside {
                assert_eq!(a, b, "({x}, {y}) outside the box moved");
            } else if x == x0 || y == x0 || x == x1 - 1 || y == x1 - 1 {
                assert_eq!(a, b.addss(inner).mulss(Single::HALF), "({x}, {y}) border");
            } else {
                assert_eq!(a, inner, "({x}, {y}) interior");
            }
        }
    }
    assert_ne!(inner, before[(14 * w + 14) as usize]);
}

/// The clamped single-vertex inner evaluation in `find_closest_coordinfo`
/// matches the original 25-vertex inner loop bit-for-bit across coastal cells.
#[test]
fn find_closest_coordinfo_clamped_matches_full_25_vertex_scan() {
    let g = MapGrid::new(16, 16);
    let mut coord = vec![0u16; (g.xs * g.ys) as usize];
    for &(u, v) in &[(0, 0), (3, 5), (7, 7), (10, 2), (14, 15)] {
        coord[(v * g.xs + u) as usize] = coord::COASTAL;
    }
    let reference = |x: i32, y: i32| -> Single {
        let (fx, fy) = (
            Single::from_i32(x).mulss(POLY),
            Single::from_i32(y).mulss(POLY),
        );
        let (cx, cy) = (x >> 2, y >> 2);
        let mut best = FAR;
        let mut found = false;
        let mut more = 0;
        let mut start = 0;
        for &end in &RADIUS {
            if found && more == 0 {
                break;
            }
            more = if more == 0 { 0 } else { more - 1 };
            let was = found;
            for &(dx, dy) in &MOVE[start..end] {
                let (u, v) = (cx + dx, cy + dy);
                if u < 0 || v < 0 || u >= g.xs || v >= g.ys {
                    continue;
                }
                if coord[(v * g.xs + u) as usize] & coord::COASTAL == 0 {
                    continue;
                }
                for j in 0..=VERTS {
                    let ey = Single::from_i32(VERTS * v + j).mulss(POLY).subss(fy);
                    let ey = ey.mulss(ey);
                    for i in 0..=VERTS {
                        let ex = Single::from_i32(VERTS * u + i).mulss(POLY).subss(fx);
                        let d = ex.mulss(ex).addss(ey);
                        if best.gt(d) {
                            best = d;
                            found = true;
                        }
                    }
                }
            }
            if found && !was {
                more = 2;
            }
            start = end;
        }
        if found {
            best.sqrtss().mulss(OO_WCOORD)
        } else {
            NONE_NEAR
        }
    };
    for y in (0..=VERTS * g.ys).step_by(3) {
        for x in (0..=VERTS * g.xs).step_by(3) {
            assert_eq!(
                find_closest_coordinfo(&g, &coord, x, y),
                reference(x, y),
                "vertex ({x}, {y})"
            );
        }
    }
}
