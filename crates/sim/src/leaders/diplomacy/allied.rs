//! **The allied arm** (item 5547, `docs/LEADERS.md` §8.7):
//! `Leader::diplomacy@006bc950` at a mutual ally, `6bd47c`–`6bd6c8`, and the
//! arms after it that read the alliance. The arm clears `aggression[t]`, asks
//! whether the last other leader makes the ally the next one to fight, and
//! goes on into every arm a stranger's pass runs: the coins, the hires, the
//! team-style arms, the quiet coin and the offers arm, which answers what the
//! ally has committed to. It draws nothing of its own.

use super::Sim;

/// The hire an ally left (`0x2328`): 9,001 frames and older is forgotten.
const HIRE_LEFT: i64 = 0x2328;

impl Sim {
    /// **The last other leader** (`6bd583`–`6bd6c8`), team styles 0, 8 and
    /// 11: exactly one leader in play besides `me` and its ally `t`. Then the
    /// war on `t` is wanted at difficulty 4 and up against a human, or when
    /// that leader's team scores under mine (`get_team_score`) and `t` scores
    /// under me (`+0x18`). Then `6bdb8f`: at difficulty 2 and under it is
    /// never wanted of a human, which a team-8 `me` passes over. Under team
    /// style 7 a team-8 leader on either side enters it too
    /// (`6bd4d8`–`6bd57e`, item 5641).
    pub(super) fn ally_wants_war(&self, me: usize, t: usize) -> bool {
        if !self.may_treat(me, t) {
            return false;
        }
        let players = self.territory.players.len().min(8);
        let mut others = (0..players).filter(|&l| l != me && l != t && !self.leaders.defeated[l]);
        let (Some(k), None) = (others.next(), others.next()) else {
            return false;
        };
        let human = self.cities.nation[t].human;
        let diff = self.ai_difficulty();
        let (mp, tp) = (me as crate::Player, t as crate::Player);
        let under = self.team_score(k as crate::Player) < self.team_score(mp)
            && self.leader_score(tp).score < self.leader_score(mp).score;
        (diff > 3 && human || under) && (self.is_neutral(me) || !(diff < 3 && human))
    }

    /// **The top scorer** (`6bd94d`–`6bd98a`, `6bdbbd`), from difficulty 2:
    /// `t` is the top scorer ([`Sim::score_rank`]); past frame 45 · 900, or
    /// 30 · 900 from difficulty 3; fewer than two leaders score over `me`, or
    /// four where `t` is human and no ally of mine.
    pub(super) fn top_scorer_wanted(&self, me: usize, t: usize) -> bool {
        let diff = self.ai_difficulty();
        let (above, top) = self.score_rank(me);
        let minutes = if diff > 2 { 30 } else { 45 };
        let most = if self.cities.nation[t].human { 4 } else { 2 };
        diff > 1
            && top == Some(t)
            && (!self.allied_both(me, t) || above < 2)
            && self.frame >= minutes * 900
            && above < most
    }

    /// **The hire an ally left** (`6bdd87`–`6bddec`): a third leader in play
    /// that `me` is at war with and `t` is not, against which `t` hired me
    /// (`hire_who`) inside 9,001 frames, `t` being my ally.
    pub(super) fn ally_left_the_hire(&self, me: usize, t: usize) -> bool {
        let players = self.territory.players.len().min(8);
        let d = &self.leaders.declare[me];
        self.allied_both(me, t)
            && (0..players).any(|l| {
                l != me
                    && l != t
                    && !self.leaders.defeated[l]
                    && self.not_at_war(t, l)
                    && !self.not_at_war(me, l)
                    && d.hire_who[l] == t as i32
                    && self.frame - d.hire_stamp[l] <= HIRE_LEFT
            })
    }
}

#[cfg(test)]
mod tests;
