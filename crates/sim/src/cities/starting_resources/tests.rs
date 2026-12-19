use super::*;

/// rules.xml's `startingresources`, as shipped.
const ROWS: [(i32, i32); 13] = [
    (0, 0),
    (1, 1),
    (2, 2),
    (3, 3),
    (5, 5),
    (10, 10),
    (20, 20),
    (100, 100),
    (100, 100),
    (1, 2),
    (3, 5),
    (5, 20),
    (1, 20),
];
const GOODS: [i32; 6] = [200, 200, 100, 100, 100, 100];

/// **The survey's s009** (row 9, seven seats, seed 12345): the original's
/// seven leader records each hold 235, 242, 117, 132 and 195 at state 0
/// (`ranges/s009.print.txt`, the `encrypt` ranges' low bytes `eb f2 75 84
/// c3` where `lo x base` reads `c8 c8 64 64 64`) — the stream's first five
/// draws, one a good, in good order.
#[test]
fn s009_s_row_draws_once_a_good() {
    let mut rng = Rng::new(12345);
    let w = walk(&mut rng, 9, &ROWS, GOODS);
    assert_eq!((w.index, w.row, w.draws), (9, (1, 2), 6));
    assert_eq!(w.spread, [35, 42, 17, 32, 95, 70]);
    // The tribes' roll is next on the same stream.
    assert_eq!(rng.roll(), 39849);
}

/// A row without a spread, and the halved row, spend nothing.
#[test]
fn a_flat_row_draws_nothing() {
    for index in 0..=8 {
        let mut rng = Rng::new(12345);
        let w = walk(&mut rng, index, &ROWS, GOODS);
        assert_eq!((w.draws, w.spread), (0, [0; 6]), "row {index}");
        assert_eq!(rng, Rng::new(12345), "row {index}");
    }
}

/// "Random" rolls its row first and writes it back: seed 12345 draws 7235,
/// `7235 % 12 = 11`, and the six goods take the next six draws over row
/// 11's spans (3000 and 1500).
#[test]
fn random_rolls_a_row_then_walks_it() {
    let mut rng = Rng::new(12345);
    let w = walk(&mut rng, RANDOM_ROW, &ROWS, GOODS);
    assert_eq!((w.index, w.row, w.draws), (11, (5, 20), 7));
    assert_eq!(
        w.spread,
        [
            31442 % 3000,
            16917 % 3000,
            4732 % 1500,
            45495 % 1500,
            18870 % 1500,
            39849 % 1500
        ]
    );
    // A roll that lands on a flat row spends the one draw.
    let seed = (0u32..)
        .find(|&s| Rng::new(s).roll() % RANDOM_ROW == 7)
        .unwrap();
    let mut rng = Rng::new(seed);
    let w = walk(&mut rng, RANDOM_ROW, &ROWS, GOODS);
    assert_eq!(
        (w.index, w.row, w.draws, w.spread),
        (7, (100, 100), 1, [0; 6])
    );
}

/// Row 7's base is food's for every good but knowledge, so a table whose
/// row 7 had a spread would span it; a span of one or less draws nothing.
#[test]
fn the_span_is_the_base_s() {
    let mut rows = ROWS;
    rows[7] = (1, 2);
    let mut rng = Rng::new(12345);
    let w = walk(&mut rng, 7, &rows, GOODS);
    assert_eq!(
        w.spread,
        [35, 42, 16917 % 200, 32, 45495 % 200, 18870 % 200]
    );
    let mut rng = Rng::new(12345);
    let w = walk(&mut rng, 9, &ROWS, [1, 0, 2, 1, 1, 1]);
    assert_eq!((w.draws, w.spread), (1, [0, 0, 7235 % 2, 0, 0, 0]));
}
