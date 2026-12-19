//! `Game::init_starting_resources@0058a500` — **the opening grant per
//! good, and the draws a row with a spread spends** (item 5385,
//! `docs/START.md` §8).
//!
//! `Game::init_rules_and_teams@00589bb0` calls it once (`:134`), on
//! `game_random` as `info.seed` seeded it: after the random age's draw and
//! `Map::set_map`'s, before `Leaders::init` and `Game::init_tribes`.
//! `Setup::build_game` re-seeds the stream next, so the draws move nothing
//! after them but the tribes' roll; what survives is `Game::starting[6]`
//! (`+0x600`), which `Leader::init` and `Leader::gain_tech` pay every
//! leader from, and the row written back to `info.starting_resources`.
//!
//! - `starting_resources == 12` ("Random"): one draw, `Random::get(0,
//!   0xffff) % 12`, **written back** — every later reader of the setting
//!   sees the rolled row, and the table's own row 12 is never read.
//! - Then each good 0..6 in order: `base` is `STARTING_GOODS[g]`, or
//!   `STARTING_GOODS[0]` for every good but knowledge (3) under row 7;
//!   `lo`, `hi` are the row's two `DATA`. `lo == 0` is `base / 2` with no
//!   draw. Else `spread = (hi - lo) * base`, and when `spread > 1` one draw
//!   `Random::get(0, 0xffff) % spread`; the grant is `lo * base` plus it.
//!   Row 8 assigns 99,999 after the draw is spent.
//!
//! **One array for the game, not one a seat**: at most seven draws
//! whatever the seat count, and every leader is paid the same amounts.

use crate::combat::Rng;
use crate::economy::RESOURCES;

/// `starting_resources == 12`: the lobby's "Random", rolled to a row.
pub const RANDOM_ROW: i32 = 12;

/// The row a setting past the table keeps: Standard.
pub const STANDARD_ROW: (i32, i32) = (1, 1);

/// What the walk leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walked {
    /// `info.starting_resources` after the walk: the rolled row for 12.
    pub index: i32,
    /// That row's `lo` and `hi`.
    pub row: (i32, i32),
    /// Per good, what the draw added past `lo * base` (0 without one).
    pub spread: [i32; RESOURCES],
    /// How many draws the stream took.
    pub draws: u32,
}

/// `Game::init_starting_resources` on `rng`: the lobby's setting `index`
/// over the `startingresources` table `rows`, `goods` the constants'
/// `STARTING_GOODS`.
pub fn walk(rng: &mut Rng, index: i32, rows: &[(i32, i32)], goods: [i32; RESOURCES]) -> Walked {
    let mut draws = 0;
    let index = if index == RANDOM_ROW {
        draws += 1;
        rng.roll() % RANDOM_ROW
    } else {
        index
    };
    let row = usize::try_from(index)
        .ok()
        .and_then(|i| rows.get(i).copied())
        .unwrap_or(STANDARD_ROW);
    let (lo, hi) = row;
    let mut spread = [0; RESOURCES];
    if lo != 0 {
        for (g, out) in spread.iter_mut().enumerate() {
            let base = if index == 7 && g != 3 {
                goods[0]
            } else {
                goods[g]
            };
            let span = (hi - lo).wrapping_mul(base);
            if span > 1 {
                draws += 1;
                *out = rng.roll() % span;
            }
        }
    }
    Walked {
        index,
        row,
        spread,
        draws,
    }
}

#[cfg(test)]
mod tests;
