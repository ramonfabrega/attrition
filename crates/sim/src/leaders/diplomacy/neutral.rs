//! **A team-8 leader under team style 7** (item 5641, `docs/RECGAME.md`
//! §261): the walk `Leader::diplomacy@006bc950` runs for one,
//! `6bd6d4`–`6bd820`, in the place of the arms a target at peace or an ally
//! runs, and the pairs that take the arms of team styles 0, 8 and 11.

use super::Sim;

impl Sim {
    /// Whether `me` and `t` treat with each other as they like: team style 0,
    /// 8 or 11, or a team-8 leader on either side under style 7
    /// ([`Sim::is_neutral`]).
    pub(super) fn may_treat(&self, me: usize, t: usize) -> bool {
        matches!(self.ai.lobby.team_style, 0 | 8 | 11) || self.is_neutral(me) || self.is_neutral(t)
    }

    /// **The walk of a team-8 `me`** at `t`: `aggression[t]` as the arms ahead
    /// of it left it, and each clause in turn over the one before.
    ///
    /// 1. My team's score is the highest of the leaders in play: 1. At two
    ///    thirds of the highest or under: 0.
    /// 2. `t` no mutual ally, and I am at war with nobody in play: 1.
    /// 3. Nobody in play but the team-8 leaders is at peace or allied with
    ///    me: 0.
    /// 4. `t` is on team 8 too: 0.
    pub(super) fn neutral_wants_war(&self, me: usize, t: usize, aggression: i32) -> i32 {
        let players = self.territory.players.len().min(8);
        let live = || (0..players).filter(|&l| !self.leaders.defeated[l]);
        let score = |l: usize| self.team_score(l as crate::Player);
        let (mine, top) = (score(me), live().map(score).fold(0, i32::max));
        let at_war = live().any(|l| !self.not_at_war(me, l));
        let at_peace = live().any(|l| l != me && self.not_at_war(me, l) && !self.is_neutral(l));
        let mut wanted = aggression;
        if mine == top {
            wanted = 1;
        } else if mine <= top * 2 / 3 {
            wanted = 0;
        }
        if !self.allied_both(me, t) && !at_war {
            wanted = 1;
        }
        if !at_peace || self.is_neutral(t) {
            wanted = 0;
        }
        wanted
    }
}

#[cfg(test)]
pub(in crate::leaders) mod tests;
