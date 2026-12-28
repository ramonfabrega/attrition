//! **An alliance asked** — item 4159's step VII-d (`docs/LEADERS.md` §7.2,
//! §8.2): the gates `Leader::diplomacy@006bc950`'s offers arm runs on a
//! committed proposal whose `treaty` is 2 (`6bf143` to `6bf4b6`), with the
//! counts they read (`LeaderData::num_allies@006d6250`,
//! `LeaderData::num_team_members@006ebf90`, `Game::is_victory_timer
//! @00594950`) and `Leader::action_respond@006d03c0`'s team gate on an
//! accepted alliance.
//!
//! Read from the listing (`6bf15a`–`6bf4b2`) as well as the decompile.
//! The gate either answers the proposal itself — a refusal, or at team
//! styles 0, 8 and 11 the automatic accept between two computers — or
//! hands the valuation a **price**, taken off `S` before the goods are
//! counted. The shortfall then runs on the `aggression[t]` arm it would
//! for any treaty; with no peace terms for a `treaty` of 2, the price is
//! what makes the need positive, and a positive need with no give of mine
//! is the counteroffer (`offers.rs`).

use super::Sim;
use crate::Player;

/// The two third parties the team-style arms note before the tail, which
/// only the alliance's price reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Rivals {
    /// `local_6c`: the elimination arm's holder of my capital, when it is
    /// neither the target nor the target's mutual ally (`6bdfb2` on).
    pub capital: Option<usize>,
    /// `local_58`: a live third party, neither my mutual ally nor the
    /// target's, running a territory or wonder clock (`LAB_006be372`,
    /// `VICTORY` 0): the last computer such, or the first human.
    pub racer: Option<usize>,
}

impl Sim {
    /// **`LeaderData::num_allies@006d6250(me)`**: the live leaders
    /// (`leader_flags & 3 == 3`) other than `me` allied with `me` both
    /// ways.
    pub(crate) fn num_allies(&self, me: usize) -> usize {
        let players = self.territory.players.len().min(8);
        (0..players)
            .filter(|&l| l != me && !self.leaders.defeated[l] && self.allied_both(me, l))
            .count()
    }

    /// **`LeaderData::is_neutral@006ebae0(l)`**: a seat on team 8 under team
    /// style 7. Under any other style no seat is neutral, whatever its team.
    pub(crate) fn is_neutral(&self, l: usize) -> bool {
        self.ai.lobby.team_style == 7 && self.leaders.team.get(l).copied().unwrap_or(8) == 8
    }

    /// **`LeaderData::is_team@006ebd30(me, l, live)`**: `me` itself; else
    /// under team style 7 a seat on team 8 is nobody's; else, in play
    /// without `live`, `is_ally`; else the same lobby team in 0..3 — and in
    /// play with `live` at team styles 0, 8 and 11 also allied both ways.
    pub fn is_team(&self, me: usize, l: usize, live: bool) -> bool {
        if me == l {
            return true;
        }
        let team = |p: usize| self.leaders.team.get(p).copied().unwrap_or(8);
        let style = self.ai.lobby.team_style;
        if self.is_neutral(me) || self.is_neutral(l) {
            return false;
        }
        if self.frame != 0 && !live {
            return self.allied_both(me, l);
        }
        if !(0..4).contains(&team(me)) || team(me) != team(l) {
            return false;
        }
        if self.frame != 0 && matches!(style, 0 | 8 | 11) {
            return self.allied_both(me, l);
        }
        true
    }

    /// **`LeaderData::num_team_members@006ebf90(me, live)`**: `me`, and
    /// each other slot in play (`leader_flags & 1`), live too when `live`
    /// (`& 2`), that [`Sim::is_team`] calls a teammate.
    pub(crate) fn num_team_members(&self, me: usize, live: bool) -> usize {
        let players = self.territory.players.len().min(8);
        1 + (0..players)
            .filter(|&l| {
                l != me && (!live || !self.leaders.defeated[l]) && self.is_team(me, l, live)
            })
            .count()
    }

    /// **`Game::is_victory_timer@00594950`**: under `VICTORY` 0, a live
    /// leader runs the wonder clock (`wonderwin_timer`) or the territory
    /// clock (`popwin_timer`).
    pub(crate) fn is_victory_timer(&self) -> bool {
        if self.ai.lobby.victory != 0 {
            return false;
        }
        let players = self.territory.players.len().min(8);
        (0..players).any(|l| {
            !self.leaders.defeated[l]
                && (self
                    .leaders
                    .endgame
                    .get(l)
                    .is_some_and(|e| e.wonderwin_timer != 0)
                    || self.ai.ai.get(l).is_some_and(|a| a.popwin_timer != 0))
        })
    }

    /// `action_respond`'s **team gate** on an accepted alliance: each
    /// party's allies must all be its teammates
    /// (`1 − num_team_members(·, 1) + num_allies(·) == 0`), the
    /// responder's asked first.
    pub(crate) fn alliance_open(&self, m: usize, x: usize) -> bool {
        let open = |p: usize| self.num_allies(p) + 1 == self.num_team_members(p, true);
        open(m) && open(x)
    }

    /// `LAB_006be372`'s third party ([`Rivals::racer`]), under `VICTORY` 0.
    pub(super) fn racing_third_party(&self, me: usize, t: usize) -> Option<usize> {
        if self.ai.lobby.victory != 0 {
            return None;
        }
        let players = self.territory.players.len().min(8);
        let mut racer = None;
        for l in 0..players {
            if l == me
                || l == t
                || self.leaders.defeated[l]
                || self.allied_both(me, l)
                || self.allied_both(t, l)
            {
                continue;
            }
            let racing = self.ai.ai.get(l).is_some_and(|a| a.popwin_timer != 0)
                || self
                    .leaders
                    .endgame
                    .get(l)
                    .is_some_and(|e| e.wonderwin_timer != 0);
            if racing {
                racer = Some(l);
                if self.cities.nation[l].human {
                    break;
                }
            }
        }
        racer
    }

    /// **The alliance asked** (`6bf143`, `t.dip[me]` committed with
    /// `treaty` 2): `Some(price)` for the valuation to take off `S`, or
    /// `None` when the gate answers the proposal itself.
    ///
    /// 1. **Refused** — withdrawn if I had committed, else rejected
    ///    (`LAB_006bf3a9`) — when another leader is my ally at team styles
    ///    0, 8 and 11 (`num_allies`); under style 7 with a team-8 leader on
    ///    either side, when I have an ally who is no teammate (`6bf185`,
    ///    `1 − num_team_members(me, 1) + num_allies(me) != 0`, item 5641); at
    ///    any other style or pair; or while a victory clock runs
    ///    ([`Sim::is_victory_timer`]).
    /// 2. **Accepted at once** between two computers with `aggression[t]`
    ///    0: `action_respond(me, t, 1)`, then `counteroffer[t] = 0`.
    /// 3. **The price**: `(epoch + 1) · 200` at peace, `· 400` at war, my
    ///    own Military epoch (`data_encrypted + 0xe8`); SEAM: halved under
    ///    `semaphore[0] & 4` (6bf45a, multiplayer), never set; +100 for a rusher,
    ///    else −100 for a boomer below epoch 4; −400 with
    ///    [`Rivals::capital`], −200 with [`Rivals::racer`].
    ///
    /// A racer runs a clock, so the victory gate refuses before its −200
    /// is reached; it is ported as the listing has it.
    ///
    /// SEAM: multiplayer (`semaphore[0] & 4`, which halves the price) is
    /// never set. The refusal's console message is the interface's.
    pub(super) fn alliance_asked(&mut self, me: usize, t: usize, rivals: Rivals) -> Option<i32> {
        let (mp, tp) = (me as Player, t as Player);
        let open = match self.ai.lobby.team_style {
            0 | 8 | 11 => self.num_allies(me) == 0,
            _ if self.may_treat(me, t) => {
                self.num_allies(me) + 1 == self.num_team_members(me, true)
            }
            _ => false,
        };
        if !open || self.is_victory_timer() {
            let code = if self.leaders.tribute[me].dip[t].agree == 1 {
                0
            } else {
                2
            };
            self.action_respond(mp, tp, code);
            return None;
        }
        if !self.cities.nation[me].human
            && !self.cities.nation[t].human
            && self.ai.ai[me].aggression[t] == 0
        {
            self.action_respond(mp, tp, 1);
            self.leaders.tribute[me].counteroffer[t] = 0;
            return None;
        }
        let military = crate::tech::Line::Military.index();
        let epoch = self.tech[me].epoch[military];
        let mut price = (epoch + 1) * if self.not_at_war(me, t) { 200 } else { 400 };
        let flags = self.ai.ai[me].player_flags;
        if flags >> 12 & 1 != 0 {
            price += 100;
        } else if flags >> 13 & 1 != 0 && epoch < 4 {
            price -= 100;
        }
        if rivals.capital.is_some() {
            price -= 400;
        }
        if rivals.racer.is_some() {
            price -= 200;
        }
        Some(price)
    }

    /// **The score's two words at `Leader::diplomacy`'s head** (`6bc9ed`
    /// to `6bca00`, `local_64` and `local_70`): over the leaders in play
    /// (`leader_flags & 3 == 3`), how many score above `me`, and the top
    /// scorer — the last slot at or above the running best, which starts
    /// at 0, so a tie goes to the later slot and no slot leads while every
    /// score is negative.
    pub(super) fn score_rank(&self, me: usize) -> (usize, Option<usize>) {
        let players = self.territory.players.len().min(8);
        let score = |l: usize| self.leaders.score.get(l).map_or(0, |s| s.score);
        let mine = score(me);
        let (mut above, mut top, mut best) = (0, None, 0);
        for l in (0..players).filter(|&l| !self.leaders.defeated[l]) {
            let s = score(l);
            if s > mine {
                above += 1;
            }
            if best <= s {
                best = s;
                top = Some(l);
            }
        }
        (above, top)
    }

    /// **The computer's own alliance to the top scorer** (item 4496;
    /// `Leader::diplomacy@006bc950` `6c0926`–`6c09d6`, then `6c0d4b`–
    /// `6c0d81`): with nothing committed to me and no proposal standing
    /// (the caller's `any_proposals`), a target that is not my mutual ally,
    /// is the top scorer, and with four or more leaders outscoring me,
    /// draws the game's random (`6c0980`, [`super::SITE_ALLY_COIN`])
    /// **before** it asks whether the target is human. An odd draw, a
    /// human target, neither side with an ally, and team style 0, 8 or 11:
    /// `leaders[t].got_diplo_message = frame`, `action_clear_all(me, t)`,
    /// `action_treaty(me, t, 2)`, `agendas[me][t] |= 8`, `action_respond(me,
    /// t, 1)`, and the target is done (`6c0d86`). `true` when it emits.
    ///
    /// `6c0966`'s `leaders[t].dow[t] < 2` reads the diagonal (stride
    /// `0x6ef0`), which nothing writes for a non-self target: always true,
    /// not carried. Style 7's team-8 tests (`6c09ca` on) read the style
    /// already refused. The console's message (`6c0c58` on, to the console
    /// player) draws only from the interface's stream (`0xeb697c`).
    pub(super) fn top_scorer_alliance(&mut self, me: usize, t: usize) -> bool {
        let (above, top) = self.score_rank(me);
        if t == me || self.allied_both(me, t) || top != Some(t) || above < 4 {
            return false;
        }
        self.mark(super::SITE_ALLY_COIN);
        if self.rng.roll() & 1 == 0 {
            return false;
        }
        if !self.cities.nation[t].human
            || self.num_allies(me) != 0
            || self.num_allies(t) != 0
            || !matches!(self.ai.lobby.team_style, 0 | 8 | 11)
        {
            return false;
        }
        self.propose_alliance(me, t, None);
        true
    }

    /// **The alliance I ask of my own**, and commit to: `t` told this frame,
    /// the deal cleared both ways, `treaty` 2, with the attack on `against`
    /// where one is asked, `agendas[t] |= 8`. No good, no price and no draw.
    /// The commit forces `t`'s pass, which answers.
    pub(super) fn propose_alliance(&mut self, me: usize, t: usize, against: Option<usize>) {
        let (mp, tp) = (me as Player, t as Player);
        self.ai.ai[t].got_diplo_message = self.frame;
        self.action_clear_all(mp, tp);
        self.action_treaty(mp, tp, 2);
        if let Some(k) = against {
            self.action_attack(mp, tp, k as i32, 1);
        }
        self.leaders.agendas[me][t] |= 8;
        self.action_respond(mp, tp, 1);
    }

    /// **Whom `t` is asked to attack with me** (`6c0bd4`–`6c0e2f`; item 5699,
    /// `docs/RECGAME.md` §280): of the leaders in play that are neither of
    /// us nor a mutual ally of either, my capital's holder, who ends the
    /// walk; else the heaviest, a tie to the lower slot.
    ///
    /// - The racing third party weighs 9,999 at any score.
    /// - Any other scores at least both of us, and weighs 100: twice that
    ///   from three halves of my score and twice again from twice it, three
    ///   times my enemy, three halves where `t` is not at war with it, and
    ///   twice a person.
    ///
    /// **The top scorer weighs no more.** The listing gives 200 where the
    /// candidate's *score* equals the top scorer's *slot* (`6c0da2`), which
    /// takes a score of 0 to 7; not carried.
    pub(super) fn attack_asked_on(&self, me: usize, t: usize, rivals: Rivals) -> Option<usize> {
        let score = |l: usize| self.leaders.score.get(l).map_or(0, |s| s.score);
        let mine = score(me);
        let players = self.territory.players.len().min(8);
        let (mut best, mut chosen) = (0, None);
        for k in 0..players {
            if k == me
                || k == t
                || self.leaders.defeated[k]
                || self.allied_both(k, me)
                || self.allied_both(k, t)
            {
                continue;
            }
            if rivals.capital == Some(k) {
                return Some(k);
            }
            let weight = if rivals.racer == Some(k) {
                9_999
            } else if score(k) >= mine.max(score(t)) {
                let mut w = 100;
                if score(k) >= mine * 3 / 2 {
                    w *= 2;
                }
                if score(k) >= mine * 2 {
                    w *= 2;
                }
                if !self.not_at_war(me, k) {
                    w *= 3;
                }
                if self.not_at_war(t, k) {
                    w = w * 3 / 2;
                }
                if self.cities.nation[k].human {
                    w *= 2;
                }
                w
            } else {
                continue;
            };
            if best < weight {
                (best, chosen) = (weight, Some(k));
            }
        }
        chosen
    }
}

#[cfg(test)]
mod tests;
