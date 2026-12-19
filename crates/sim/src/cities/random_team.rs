//! `Game::init_teams@0058ae70` — **a seat on team 5 is dealt a team** (item
//! 5391, `docs/START.md` §10).
//!
//! `info.player[].team` holds 0..=3 for the four teams, 5 for a seat that
//! asks to be dealt one, and anything else for a seat on none.
//! `Game::init_rules_and_teams@00589bb0` calls the function once (`:361`),
//! on `game_random` as `info.seed` seeded it, after the starting
//! resources' draws and before `Game::init_tribes`; the team it deals is
//! written back to `info.player[].team`, and everything that asks who is
//! whose ally reads it from there.
//!
//! The unranked path, without the multiplayer handicap:
//!
//! - **The count.** Each leader's row adds to `on_team[team]` when its
//!   team is under 4; `max_on` is the largest of those.
//! - **The team size.** Team styles 4, 5 and 6 name 2, 3 and 4; any other
//!   style takes `(nations + 1) / 2`. A named size comes down until twice
//!   it fits in `nations + 1`, and the size is never under the largest
//!   team already seated.
//! - **The teams wanted**: `nations` over the size, rounded up.
//! - **The deal**, each team-5 seat in slot order (`sort@0092d680` over
//!   keys that are all 0 is stable). While fewer teams are seated than
//!   wanted the candidate is `r % wanted` (0 with no draw when one is
//!   wanted); once enough are seated it is `r & 3`, drawn again while it
//!   names an empty team. A candidate is refused, and the whole pick
//!   repeated, while its team is full, or while it is one of the largest
//!   and the count of largest teams is under the teams wanted. The seat
//!   takes it; that count then steps up, or falls back to 1 once it has
//!   reached the teams wanted.
//!
//! Not built: the ranked path (ELO), the multiplayer handicap's keys (a
//! draw a seat ahead of the sort), and team style 3's rewrite of every
//! row's team ahead of the count.

use crate::combat::Rng;

/// `team == 5`: the seat asks to be dealt a team.
pub const DEALT: i32 = 5;

/// How many picks one seat may take before the deal gives up on it: the
/// original loops until a team admits the seat, which a lobby whose teams
/// are all full never does.
const PICKS: u32 = 4096;

/// What the deal leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dealt {
    /// Each slot's team after the deal (`None` an inactive slot).
    pub teams: Vec<Option<i32>>,
    /// How many draws the stream took.
    pub draws: u32,
}

/// `Game::init_teams`' deal over the lobby's slots — `(who, team)`, `None`
/// an inactive slot — under `team_style`.
pub fn deal(rng: &mut Rng, slots: &[Option<(usize, i32)>], team_style: i32) -> Dealt {
    let mut teams: Vec<Option<i32>> = slots.iter().map(|s| s.map(|(_, t)| t)).collect();
    let mut draws = 0;
    // One row a leader: the first slot that names it.
    let mut whos: Vec<usize> = Vec::new();
    let mut on_team = [0i32; 8];
    let mut max_on = 0;
    let mut any = false;
    for (who, team) in slots.iter().flatten().copied() {
        if whos.contains(&who) {
            continue;
        }
        whos.push(who);
        if team == DEALT {
            any = true;
        } else if (0..4).contains(&team) {
            on_team[team as usize] += 1;
            max_on = max_on.max(on_team[team as usize]);
        }
    }
    let nations = whos.len() as i32;
    if !any || nations == 0 {
        return Dealt { teams, draws };
    }
    let mut size = match team_style {
        4 => 2,
        5 => 3,
        6 => 4,
        _ => (nations + 1) / 2,
    };
    while size > 1 && size * 2 > nations + 1 {
        size -= 1;
    }
    let mut num_teams = 0;
    let mut at_max = 0;
    for &n in &on_team[..4] {
        if n != 0 {
            num_teams += 1;
            size = size.max(n);
        }
        if n >= max_on {
            at_max += 1;
        }
    }
    let wanted = (nations - 1 + size) / size.max(1);
    let mut roll = |draws: &mut u32| {
        *draws += 1;
        rng.roll()
    };
    for slot in 0..slots.len() {
        let Some((who, DEALT)) = slots[slot] else {
            continue;
        };
        if teams[slot] != Some(DEALT) {
            // Another row of the same leader was dealt first.
            continue;
        }
        let mut picked = None;
        for _ in 0..PICKS {
            let mut t = if wanted <= num_teams {
                roll(&mut draws) & 3
            } else if wanted <= 1 {
                0
            } else {
                roll(&mut draws) % wanted
            };
            while on_team[t as usize] == 0 && wanted <= num_teams {
                t = roll(&mut draws) & 3;
            }
            let n = on_team[t as usize];
            if !(size <= n || (max_on <= n && at_max < wanted)) {
                picked = Some(t);
                break;
            }
        }
        let Some(t) = picked else { continue };
        if on_team[t as usize] == 0 {
            num_teams += 1;
        }
        on_team[t as usize] += 1;
        max_on = max_on.max(on_team[t as usize]);
        at_max = if at_max < wanted { at_max + 1 } else { 1 };
        for (k, s) in slots.iter().enumerate() {
            if s.is_some_and(|(w, _)| w == who) {
                teams[k] = Some(t);
            }
        }
    }
    Dealt { teams, draws }
}

#[cfg(test)]
mod tests;
