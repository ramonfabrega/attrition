//! `Map::set_map@006a1340` — **a random lobby style made a map**, and the
//! random age drawn just before it (item 5386, `docs/MAPGEN.md` §38,
//! `docs/START.md` §2 step 2).
//!
//! `Game::init_rules_and_teams@00589bb0` runs both on `game_random`'s
//! **first** walk of `info.seed`, the walk `Setup::build_game` re-seeds
//! away afterwards: so the map a random style makes is a function of the
//! seed, the lobby's style, its team style and whether the age was random,
//! and of nothing the map's own stream holds. In order (the listing,
//! 0x589c91..0x589cf0):
//!
//! 1. **the age**: `starting_technology == 9` is `Random::get(0, 0xffff) %
//!    (ending_technology + 1)`, with no draw when `ending_technology` is 0;
//!    the defenders' `starting_technology2` is then held to `age - 1`, and
//!    to 0 from below;
//! 2. **the style**: `set_map(info.map_style)`, whose answer goes to
//!    `World+0x30`. `info.map_style` keeps the lobby's value, and the
//!    readers of each are different functions ([`Made`]).
//!
//! `set_map` leaves a style of 6 or more as it is. Below 6 it draws
//! `Random::get(0, 0xffff) % 17 + 6` until its arm takes the candidate. The
//! arm reads a byte a style from a table built on the stack ([`KIND`]: 2 a
//! land map, 1 a water map) and turns some styles down by number:
//!
//! | lobby style | takes | turns down |
//! |---|---|---|
//! | 0, 3 | any byte but 0 | 16, 17 |
//! | 1, 4 | byte 2 | — |
//! | 2, 5 | byte 1 | 17 |
//!
//! and under `team_style == 2` every arm turns 15 down as well.
//!
//! The loop ends: `Random::get`'s answer is the low word of an LCG modulo
//! 2³², whose low sixteen bits run through all 65,536 values, so every
//! candidate comes up inside one period and each arm takes at least six.

use crate::combat::Rng;

/// `set_map`'s stack table, by style 6..=22 (`[esp + style + 8]` after its
/// one push; the bytes at 0x6a1374..0x6a1394): 2 a land map, 1 a water map.
/// No style of the seventeen holds 0.
pub const KIND: [u8; 17] = [2, 2, 2, 2, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1];

/// The first concrete style, and the count `set_map` draws over.
pub const FIRST: i32 = 6;
const STYLES: i32 = 17;

/// `style < 6`: the lobby asks `set_map` for a map.
pub const fn is_random(style: i32) -> bool {
    matches!(style, 0..=5)
}

/// **`Map::set_map@006a1340`**: the map `World+0x30` holds for the lobby's
/// `style` under `team_style`, drawn on `rng`. A concrete style draws
/// nothing.
pub fn set_map(style: i32, team_style: i32, rng: &mut Rng) -> i32 {
    if !is_random(style) {
        return style;
    }
    loop {
        let made = rng.get(0, 0xffff) % STYLES + FIRST;
        let kind = KIND[(made - FIRST) as usize];
        let taken = match style % 3 {
            0 => kind != 0 && made != 16 && made != 17,
            1 => kind == 2,
            _ => kind == 1 && made != 17,
        };
        if taken && !(team_style == 2 && made == 15) {
            return made;
        }
    }
}

/// **The random age** (`init_rules_and_teams`, 0x589c91..0x589ce1):
/// `(starting_technology, starting_technology2)` as the game holds them
/// after it. An age that is not 9 is left, and so are the defenders'.
pub fn random_age(start: i32, defenders: i32, ending: i32, rng: &mut Rng) -> (i32, i32) {
    if start != 9 {
        return (start, defenders);
    }
    let age = if ending != 0 {
        rng.get(0, 0xffff) % (ending + 1)
    } else {
        0
    };
    (age, defenders.min(age - 1).max(0))
}

/// What `init_rules_and_teams` leaves of the three settings its draws
/// rewrite, and the stream after them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    /// `info.starting_technology`.
    pub age: i32,
    /// `info.starting_technology2`.
    pub defenders: i32,
    /// **`World+0x30`**: the map made. `Map::new_map`, `Map::make`, the
    /// start permutation's `0x16`, `get_mapstyle()` and
    /// `compute_site_stats`' map-edge tests read this one.
    pub map: i32,
    /// **`info.map_style`**, the lobby's own, which stays 0..=5 under a
    /// random style. `Game::init`'s extent (`== 16`),
    /// `TerrainGroups::place_all` (`!= 9`), `LeaderData::can_see_borders`
    /// (16, 17), `Leader::found_cities` and `compute_site_stats` (20) read
    /// this one: none of their style arms is taken on a random map.
    pub lobby: i32,
    /// `game_random` after the two, where `init_starting_resources`
    /// takes it up.
    pub rng: Rng,
}

/// The age and the style in the original's order, on the first walk of
/// `seed`.
pub fn first_walk(
    seed: u32,
    start: i32,
    defenders: i32,
    ending: i32,
    style: i32,
    team_style: i32,
) -> Made {
    let mut rng = Rng::new(seed);
    let (age, defenders) = random_age(start, defenders, ending, &mut rng);
    let map = set_map(style, team_style, &mut rng);
    Made {
        age,
        defenders,
        map,
        lobby: style,
        rng,
    }
}

#[cfg(test)]
mod tests;
