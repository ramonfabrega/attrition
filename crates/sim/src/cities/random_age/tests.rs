use super::*;

#[test]
fn a_fixed_age_spends_nothing() {
    let mut rng = Rng::new(12345);
    assert_eq!(roll(&mut rng, 3, 2, 7), ((3, 2), 0));
    assert_eq!(rng, Rng::new(12345));
}

/// Seed 12345 draws 7235: `7235 % 8 = 3`, and the defenders' ages are held
/// under it.
#[test]
fn a_random_age_is_one_draw_over_the_ages_to_the_end() {
    let mut rng = Rng::new(12345);
    assert_eq!(roll(&mut rng, RANDOM_AGE, 5, 7), ((3, 2), 1));
    assert_eq!(rng.roll(), 31442);
    assert_eq!(roll(&mut Rng::new(12345), RANDOM_AGE, 1, 7), ((3, 1), 1));
    // `7235 % 4 = 3`, `7235 % 5 = 0`: an age of 0 leaves the defenders 0.
    assert_eq!(roll(&mut Rng::new(12345), RANDOM_AGE, 2, 4), ((0, 0), 1));
}

#[test]
fn an_end_at_zero_is_ancient_with_no_draw() {
    let mut rng = Rng::new(12345);
    assert_eq!(roll(&mut rng, RANDOM_AGE, 4, 0), ((0, 0), 0));
    assert_eq!(rng, Rng::new(12345));
}
