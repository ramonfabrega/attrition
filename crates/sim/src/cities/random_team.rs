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
//! - **The row.** A leader's row is the first active slot naming it whose
//!   `flags & 0x50` is clear, else the last slot naming it.
//! - **Team style 3.** That row's team becomes 0 for the console's own slot
//!   and 1 for every other, ahead of the count, so no seat is dealt.
//! - **The count.** Each leader's row adds to `on_team[team]` when its
//!   team is under 4; `max_on` is the largest of those. `nations` is
//!   `info.players + 1`, not the rows'.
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
//! draw a seat ahead of the sort), and the multiplayer path's skip of team
//! style 3's rewrite (item 5414 built the rewrite and the row).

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

/// One active `info.player[]` row: the leader it names (`who`), its team
/// and its `flags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub who: usize,
    pub team: i32,
    pub flags: u32,
}

/// What `init_teams` reads beside the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lobby {
    /// `info.team_style`.
    pub team_style: i32,
    /// `Game::num_nations`: `info.players + 1` on the single-player path
    /// (`init_rules_and_teams@00589bb0` :172-:174), whatever the rows say.
    pub nations: i32,
    /// `console->play`: the local seat's slot.
    pub console: usize,
}

/// `Game::init_teams` over the lobby's slots (`None` an inactive slot):
/// team style 3's rewrite, the count, and the deal.
pub fn init_teams(rng: &mut Rng, slots: &[Option<Row>], lobby: Lobby) -> Dealt {
    let mut teams: Vec<Option<i32>> = slots.iter().map(|s| s.map(|r| r.team)).collect();
    let mut draws = 0;
    let mut whos: Vec<usize> = Vec::new();
    for r in slots.iter().flatten() {
        if !whos.contains(&r.who) {
            whos.push(r.who);
        }
    }
    let mut on_team = [0i32; 8];
    let mut max_on = 0;
    let mut any = false;
    for &who in &whos {
        let row = chosen_row(slots, who);
        // Team style 3 on the single-player path (`:130`-`:135`; the
        // multiplayer semaphore's bit 4 is no lobby field here): the
        // counted row is the console's own or the other side's.
        if lobby.team_style == 3 {
            teams[row] = Some(i32::from(row != lobby.console));
        }
        let Some(team) = teams[row] else { continue };
        if team == DEALT {
            any = true;
        } else if (0..4).contains(&team) {
            on_team[team as usize] += 1;
            max_on = max_on.max(on_team[team as usize]);
        }
    }
    let nations = lobby.nations;
    let team_style = lobby.team_style;
    if !any || nations <= 0 {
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
        // The row as it stands: another row of the same leader may have
        // been dealt first, and the count's rewrite has been written.
        let Some(who) = slots[slot].map(|r| r.who) else {
            continue;
        };
        if teams[slot] != Some(DEALT) {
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
            if s.is_some_and(|r| r.who == who) {
                teams[k] = Some(t);
            }
        }
    }
    Dealt { teams, draws }
}

/// The row the count reads for a leader (`init_teams@0058ae70` :123-:129):
/// the first active slot naming it whose `flags & 0x50` is clear, else the
/// last slot naming it (slot 0 when none does, as the scan's index starts).
fn chosen_row(slots: &[Option<Row>], who: usize) -> usize {
    let mut chosen = 0;
    for (k, r) in slots.iter().enumerate() {
        if let Some(r) = r
            && r.who == who
        {
            chosen = k;
            if r.flags & 0x50 == 0 {
                break;
            }
        }
    }
    chosen
}

#[cfg(test)]
mod tests;
