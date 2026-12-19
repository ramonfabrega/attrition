//! `Game::init_rules_and_teams@00589bb0`'s **random starting age**
//! (`:108`–`:131`; item 5385, `docs/START.md` §8): the first thing the
//! function takes from `game_random` as `info.seed` seeded it, ahead of
//! `Map::set_map` and `Game::init_starting_resources`.
//!
//! `starting_technology == 9`: the age is `Random::get(0, 0xffff) %
//! (ending_technology + 1)`, or 0 **with no draw** when
//! `ending_technology` is 0; it is written back, and
//! `starting_technology2` is held to `age - 1`, never under 0.

use crate::combat::Rng;

/// `starting_technology == 9`: the lobby's random age.
pub const RANDOM_AGE: i32 = 9;

/// The roll: `(starting_technology, starting_technology2)` after it and
/// the draws spent. Any other setting comes back as it went in.
pub fn roll(rng: &mut Rng, starting: i32, starting2: i32, ending: i32) -> ((i32, i32), u32) {
    if starting != RANDOM_AGE {
        return ((starting, starting2), 0);
    }
    let (age, draws) = if ending != 0 {
        (rng.roll() % (ending + 1), 1)
    } else {
        (0, 0)
    };
    ((age, starting2.min(age - 1).max(0)), draws)
}

#[cfg(test)]
mod tests;
