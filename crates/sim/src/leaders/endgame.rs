//! **The end of the game** — item 4185, step V of the leaders line
//! (`docs/LEADERS.md` §10): `defeated_by`, `defeat_stamp`, `defeat_type`,
//! `victory_type` and the wonder clock, `wonderwin_stamp` and
//! `wonderwin_timer`.
//!
//! `Leader::defeat@006ecb00` opens with `Leader::defeat_by@006d1c80`, whose
//! head is the captor stamp ([`Sim::defeat_by_stamp`]); `Sim::defeat`
//! (`crate::cities::city`) and [`Sim::resign`] call it ahead of their own
//! guard. `Leader::victory@006ec9b0` is [`Sim::victory`], with its cascade;
//! the territory arm of `GameDaemon::process_victory@00730ef0`
//! (`crate::territory::victory`) is its plain-game caller, and
//! [`Sim::process_victory_wonder`] is the wonder arm of the same function.
//!
//! All six are printed by `LeaderData::log_data@006e5110`, so
//! `rondata::diff::leader` compares them on every dump that prints the
//! record. The lost capital's three (§11) are [`crate::leaders::capital`].

use crate::{Player, Sim};

/// `map_sizes` record 3's `+0x144`, the Standard map size every
/// `Game::*_timer` and `Game::retake_capital@00594530` divides by
/// (`docs/MAPGEN.md` §36; `rules.xml`'s `mapsizes`, which
/// `rondata::mapgen::standard_map_size` reads off the install).
pub const STANDARD_MAP_SIZE: i32 = 70;

/// `defeat_type` of a resign (`Player::leave_game@006ee010`, §10.2).
pub const DEFEAT_RESIGN: i32 = 6;
/// `defeat_type` of a musical chairs round (§10.2; `docs/RECGAME.md` §211).
pub const DEFEAT_CHAIRS: i32 = 4;
/// `defeat_type` of the victory cascade (§10.2).
pub const DEFEAT_CASCADE: i32 = 5;
/// `defeat_type` of the capital countdown, `Leader::process_elimination`
/// (§10.2), and of a resign under a running capital timer.
pub const DEFEAT_ELIMINATION: i32 = 1;
/// `defeat_type` of `Leader::lost_a_city`'s last-city arm (§10.2).
pub const DEFEAT_CONQUEST: i32 = 0;
/// `defeat_type` of a lost capital under `ELIMINATION` 2 (§10.2).
pub const DEFEAT_SUDDEN_DEATH_CAPITAL: i32 = 2;
/// `defeat_type` of a lost city of one's own race under `ELIMINATION` 3
/// (§10.2).
pub const DEFEAT_SUDDEN_DEATH: i32 = 3;
/// `defeat_type` of the world's end, `Game::defeat_all@00592aa0`'s
/// `Leader::defeat(8, -1, 0)` (item 5249, `docs/RECGAME.md` §128).
pub const DEFEAT_ARMAGEDDON: i32 = 8;

/// `victory_type` of `Game::check_victory@005926b0`'s conquest (§10.2).
pub const VICTORY_CONQUEST: i32 = 0;
/// `victory_type` of the wonder arm (§10.2).
pub const VICTORY_WONDER: i32 = 1;
/// `victory_type` of the territory arm (§10.2).
pub const VICTORY_TERRITORY: i32 = 2;
/// `victory_type` of the Tech Race, `Leader::gain_tech@006dcb60:1246`
/// (`docs/TECH.md` step 9).
pub const VICTORY_TECH_RACE: i32 = 3;
/// `victory_type` of the score goal's arm (`docs/RECGAME.md` §209).
pub const VICTORY_SCORE: i32 = 4;
/// `victory_type` of the income goal's arm (`docs/RECGAME.md` §209).
pub const VICTORY_INCOME: i32 = 5;
/// `victory_type` of the time limit's arm, both ways (`:542`, `:566`;
/// `docs/RECGAME.md` §210).
pub const VICTORY_TIME: i32 = 6;

/// `GameInfo.time_limit` from which the arm reads the custom scenario's
/// limit in place of a `timelimits` row (`:463`).
pub const CUSTOM_TIME_LIMIT: usize = 8;

/// One leader's §10 and §11 words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndGame {
    /// `defeated_by` (`+0x10`): the captor's slot, −1 when none.
    pub defeated_by: i32,
    /// `defeat_stamp` (`+0x6924`): the frame of the last `defeat_by` entry
    /// while `defeated_by` was −1.
    pub defeat_stamp: i64,
    /// `defeat_type` (`+0x7dc`): the first defeat's type, write-once.
    pub defeat_type: i32,
    /// `victory_type` (`+0x7d8`).
    pub victory_type: i32,
    /// `leader_flags & 0x20`: won. `Leader::victory`'s own guard reads it.
    pub won: bool,
    /// `leader_flags2 & 0x100`: the victory was World Government's, "at
    /// once" ([`Sim::victory`]'s `instant`; item 5615).
    pub won_at_once: bool,
    /// `leader_flags2 & 0x200`: so was the defeat ([`Sim::defeat`]'s).
    pub defeated_at_once: bool,
    /// `wonderwin_stamp` (`+0x448`): the start frame while running, minus
    /// the banked time while stopped.
    pub wonderwin_stamp: i64,
    /// `wonderwin_timer` (`+0x44c`): the wonder clock's running flag.
    pub wonderwin_timer: i32,
    /// `lost_capital_stamp` (`+0x414`, §11): the start frame while the
    /// timer runs, a debt (`≤ 0`) while it is stopped.
    pub lost_capital_stamp: i64,
    /// `lost_capital_timer` (`+0x418`, §11): 0 or 1.
    pub lost_capital_timer: i32,
    /// `lost_capital_modifier` (`+0x41c`, §11): 8.8, `0x100` = ×1; kept
    /// stale after a stop.
    pub lost_capital_modifier: i32,
}

impl Default for EndGame {
    /// `Leader::init@006e3930`'s image: `defeated_by` −1, the rest 0.
    fn default() -> Self {
        Self {
            defeated_by: -1,
            defeat_stamp: 0,
            defeat_type: 0,
            victory_type: 0,
            won: false,
            won_at_once: false,
            defeated_at_once: false,
            wonderwin_stamp: 0,
            wonderwin_timer: 0,
            lost_capital_stamp: 0,
            lost_capital_timer: 0,
            lost_capital_modifier: 0,
        }
    }
}

/// The leaves [`Sim::leader_endgame_leaf`] answers, in the record's order.
pub const ENDGAME_LEAVES: [&str; 9] = [
    "defeated_by",
    "lost_capital_stamp",
    "lost_capital_timer",
    "lost_capital_modifier",
    "wonderwin_stamp",
    "wonderwin_timer",
    "victory_type",
    "defeat_type",
    "defeat_stamp",
];

/// `max(1, (S/2 + xs·t) / S)` for `t ≥ 1`, else 0: the map-size scaling
/// `Game::popwin_timer@005944b0`, `Game::wonder_timer@005944f0` and
/// `Game::retake_capital@00594530` share, `xs` the map's width in cells
/// (`World+0x0`) and `S` [`STANDARD_MAP_SIZE`]. Every division truncates.
pub fn scaled_timer(t: i32, xs: i32) -> i64 {
    if t < 1 {
        return 0;
    }
    let s = i64::from(STANDARD_MAP_SIZE);
    ((s / 2 + i64::from(xs) * i64::from(t)) / s).max(1)
}

impl Sim {
    /// One leader's §10 and §11 words, or the init image for a slot this
    /// crate does not seat.
    pub fn leader_endgame(&self, who: Player) -> EndGame {
        self.leaders
            .endgame
            .get(usize::from(who))
            .cloned()
            .unwrap_or_default()
    }

    /// One of [`ENDGAME_LEAVES`] as the record holds it.
    pub fn leader_endgame_leaf(&self, who: Player, name: &str) -> Option<i64> {
        let e = self.leader_endgame(who);
        Some(match name {
            "defeated_by" => i64::from(e.defeated_by),
            "defeat_stamp" => e.defeat_stamp,
            "defeat_type" => i64::from(e.defeat_type),
            "victory_type" => i64::from(e.victory_type),
            "wonderwin_stamp" => e.wonderwin_stamp,
            "wonderwin_timer" => i64::from(e.wonderwin_timer),
            "lost_capital_stamp" => e.lost_capital_stamp,
            "lost_capital_timer" => i64::from(e.lost_capital_timer),
            "lost_capital_modifier" => i64::from(e.lost_capital_modifier),
            _ => return None,
        })
    }

    pub(crate) fn endgame_mut(&mut self, who: Player) -> Option<&mut EndGame> {
        self.leaders.endgame.get_mut(usize::from(who))
    }

    /// **`Leader::defeat_by@006d1c80`'s captor stamp**, the first thing
    /// `Leader::defeat@006ecb00` does, ahead of its defeated guard
    /// (§10.2 step 1). While `defeated_by` is −1 the call stamps the frame
    /// and, with a captor, records it; the answer is whether it did, which
    /// is the gate of the captor arm. So a defeated leader is re-stamped by
    /// every later call until a captor is recorded.
    pub(crate) fn defeat_by_stamp(&mut self, who: Player, by: Option<Player>) -> bool {
        let frame = self.frame;
        let Some(e) = self.endgame_mut(who) else {
            return false;
        };
        if e.defeated_by >= 0 {
            return false;
        }
        e.defeat_stamp = frame;
        if let Some(by) = by {
            e.defeated_by = i32::from(by);
        }
        true
    }

    /// **`Leader::lost_a_city@006dc6d0`** by the lobby's `ELIMINATION`
    /// (`docs/LEADERS.md` §10.2; `docs/RECGAME.md` §213):
    ///
    /// - 2, Sudden Death Capital: a lost capital is the defeat, type 2,
    ///   unless a Persian (tribe bonus `0x17`) still holds one of its own;
    ///   any other city goes to the last arm;
    /// - 3, Sudden Death: a lost city of the loser's own race (`own`) is the
    ///   defeat, type 3. Any other is nothing, the last one too;
    /// - 0 and 1: a leader with no city left is defeated, type 0.
    ///
    /// The arms of 2 and 3 are one reading: no game against the original has
    /// closed on them.
    ///
    /// **Global Government, ahead of them** (`6dc72c`–`6dc793`, item 5600):
    /// under `ELIMINATION` 1 a capital taken by a captor who holds the bonus,
    /// or whose live ally does, is the defeat at once, type 1, unless the
    /// loser holds the Forbidden City. One reading: no game has closed on it.
    ///
    /// SEAM: `leader_flags2 & 1`, which keeps a leader with
    /// no city in, is the scenario loader's alone.
    pub(crate) fn lost_a_city(
        &mut self,
        who: Player,
        was_capital: bool,
        own: bool,
        captor: Option<Player>,
    ) {
        if let Some(by) = captor
            && was_capital
            && self.ai.lobby.elimination == 1
            && !self.holds_forbidden_city(who)
            && (0..self.territory.players.len().min(8) as Player).any(|l| {
                self.leader_in_play(l)
                    && (l == by || self.is_ally(by, l))
                    && self.holds_global_government(l)
            })
        {
            self.defeat(who, DEFEAT_ELIMINATION, captor, true);
            return;
        }
        let ty = match self.ai.lobby.elimination {
            2 if was_capital => {
                let persian = self.tables.tech_tree.has_tribe_bonus(
                    &self.tables.setup,
                    &self.tech[usize::from(who)],
                    0x17,
                );
                (!persian || !self.holds_own_capital(who, None))
                    .then_some(DEFEAT_SUDDEN_DEATH_CAPITAL)
            }
            3 => own.then_some(DEFEAT_SUDDEN_DEATH),
            _ => (self.city_num(who) == 0).then_some(DEFEAT_CONQUEST),
        };
        if let Some(ty) = ty {
            self.defeat(who, ty, captor, false);
        }
    }

    /// **`Unit::close@0060ee50:246`**: a counted unit's close, once the count
    /// is down, defeats an owner left with no unit (`+0x93c`, the census's
    /// `active`) and no city, type 0 and no captor. It asks nothing of a
    /// leader already defeated, so a later close re-stamps one no captor took
    /// ([`Sim::defeat_by_stamp`]). A decoy's close asks it too: the decoy bit
    /// gates the count and not this.
    pub(crate) fn last_unit_closed(&mut self, who: Player) {
        let w = usize::from(who);
        if w < self.leaders.endgame.len().min(8)
            && self.ai.ai.get(w).is_some_and(|a| a.census.active == 0)
            && self.city_num(who) == 0
        {
            self.defeat(who, DEFEAT_CONQUEST, None, false);
        }
    }

    /// `Leader::defeat`'s two stores past its guards (`:68`–`:69`):
    /// `Game::musical_chairs = frame`, so **every defeat restarts the
    /// chairs' round**, whatever its type; and `defeat_type = type`.
    pub(crate) fn note_defeat_type(&mut self, who: Player, ty: i32) {
        self.leaders.musical_chairs = self.frame;
        if let Some(e) = self.endgame_mut(who) {
            e.defeat_type = ty;
        }
    }

    /// **`Leader::defeat@006ecb00`'s building walk** (item 4875,
    /// `docs/LEADERS.md` §10.2): ahead of the units, every live object of the
    /// loser's from 2000 whose vslot `+0x20` answers (a `Build` 1, a `Wall`
    /// 0) has its queue cleaned through `Build::clean_queue(this, 0)` —
    /// **no refund** (`iVar6 = 0` at the call). The walk runs inside the
    /// last capture's re-entered `defeat`, so the outer captor arm's
    /// `Build::swap_team` finds the handed-over trainers' queues already
    /// empty and its own `clean_queue(1)` repays nothing: the 2017 sample's
    /// Stable `0/2017` and Barracks `0/2025` on 18138 keep leader 0's
    /// `bucket` where a refund put 58 food, 130 timber, 94 metal and 40
    /// knowledge back. A wall holds no queue, so every live building of
    /// `who`'s is taken, as [`Sim::victory`]'s walk does.
    pub(crate) fn defeat_clean_queues(&mut self, who: Player) {
        for b in 0..self.buildings.len() {
            if self.buildings[b].alive && self.buildings[b].owner == who {
                self.clean_queue(b, false);
            }
        }
    }

    /// **`Leader::victory@006ec9b0`** (§10.2): nothing for a leader that has
    /// won or been defeated; else the won flag and `victory_type`, then
    /// every other live seated slot either wins with it (it counts `who` as
    /// an ally) or is defeated by the cascade, `defeat(5, −1, 0)`.
    ///
    /// Between the two, **every building of the winner's has its queue
    /// cleaned with no refund**: the walk over `objects[who]` from 2000
    /// asks vslot `+0x20` (a `Build` answers 1, a `Wall` 0) and calls
    /// `Build::clean_queue(0)` (item 4189). A wall holds no queue, so the
    /// walk here takes every live building of the winner's.
    ///
    /// `instant` is the original's `param_2`, written past the guard: 1
    /// from either race's arm where the side holds World Government, and
    /// handed to every ally that wins with `who` (item 5615).
    ///
    /// SEAM: the `0x80` mark, the messages, `Player::win` and the
    /// achievement are not carried; nothing this crate holds reads them.
    pub fn victory(&mut self, who: Player, ty: i32, instant: bool) {
        let w = usize::from(who);
        if w >= self.leaders.endgame.len()
            || self.leaders.endgame[w].won
            || self.leaders.defeated.get(w).copied().unwrap_or(true)
        {
            return;
        }
        self.leaders.endgame[w].won = true;
        self.leaders.endgame[w].won_at_once = instant;
        self.leaders.endgame[w].victory_type = ty;
        for b in 0..self.buildings.len() {
            if self.buildings[b].alive && self.buildings[b].owner == who {
                self.clean_queue(b, false);
            }
        }
        for j in 0..self.leaders.endgame.len().min(8) {
            if j == w || self.leaders.defeated[j] {
                continue;
            }
            let j = j as Player;
            if self.is_ally(j, who) {
                self.victory(j, ty, instant);
            } else {
                self.defeat(j, DEFEAT_CASCADE, None, false);
            }
        }
    }

    /// **`Game::check_victory@005926b0`** (§10.2), asked at the tail of
    /// every `Leader::defeat@006ecb00` that passes the defeated guard while
    /// `semaphore[0] & 0x40` is clear ([`Sim::defeat`], [`Sim::resign`]).
    ///
    /// While a seated human still lives, or no human is seated, it answers
    /// only if every live leader is mutually allied with the first live
    /// one. Past that it latches `semaphore[0] |= 0x40`
    /// ([`LeadersState::victory_checked`](crate::leaders::LeadersState)),
    /// walks the live slots — the first is the candidate; a later live one
    /// that has not won and is not mutually allied with it means no winner
    /// — and else `victory(candidate, 0)`. Either way the game is over,
    /// `semaphore[2] |= 0x40` ([`Sim::game_over`]).
    ///
    /// So the human's quit decides a two-leader game for the computer at
    /// once, by conquest, and the won flag that sets is what keeps the
    /// territory arm from winning later that frame (run667's 17379:
    /// `victory_type` 0, the winner's queues cleaned; item 4189).
    ///
    /// **Past the latch the winner walk runs only while `game.armageddon <
    /// A`** (`A` is [`Sim::get_armageddon`] inlined): after the world's end
    /// nobody wins, and the store at `0x59299a` (`semaphore[2] |= 0x40`,
    /// byte `+0x822`) still ends the game (item 5249, `docs/RECGAME.md`
    /// §128; run2428's 7474).
    ///
    /// SEAM: balance mode (`semaphore[1] & 2`), the `0x80` mark, the
    /// latch's `recalc_borders`, the drop window and the GameSpy tail are
    /// not carried.
    pub(crate) fn check_victory(&mut self) {
        if self.leaders.victory_checked {
            return;
        }
        let n = self.leaders.endgame.len().min(8);
        let live: Vec<usize> = (0..n).filter(|&j| !self.leaders.defeated[j]).collect();
        let human = |s: &Sim, j: usize| s.cities.nation.get(j).is_some_and(|x| x.human);
        let seated = (0..n).filter(|&j| human(self, j)).count();
        let living = live.iter().filter(|&&j| human(self, j)).count();
        if living != 0 || seated == 0 {
            let all_allied = live
                .iter()
                .all(|&j| self.is_ally(j as Player, live[0] as Player));
            if !all_allied {
                return;
            }
        }
        self.leaders.victory_checked = true;
        if self.armageddon_reached() {
            self.leaders.game_over = true;
            return;
        }
        if let Some(&c) = live.first() {
            for &j in &live[1..] {
                if !self.leaders.endgame[j].won && !self.is_ally(j as Player, c as Player) {
                    self.leaders.game_over = true;
                    return;
                }
            }
            self.victory(c as Player, VICTORY_CONQUEST, false);
        }
        self.leaders.game_over = true;
    }

    /// `Game::get_armageddon() <= game.armageddon`: the world's count has
    /// reached its end (`GameDaemon::process_victory@00730ef0`'s head,
    /// `Leader::compute_score@006ec560`, `check_victory`'s gate).
    pub fn armageddon_reached(&self) -> bool {
        self.get_armageddon() <= self.combat.nukes.armageddon
    }

    /// **The head of `GameDaemon::process_victory@00730ef0`**: when the
    /// world's count has reached [`Sim::get_armageddon`], `Game::defeat_all`
    /// runs, every frame from then on (item 5249, `docs/RECGAME.md` §128).
    /// Ahead of the wonder and territory arms.
    pub(crate) fn process_victory_armageddon(&mut self) {
        if self.armageddon_reached() {
            self.defeat_all();
        }
    }

    /// **`Game::defeat_all@00592aa0`**, the world's end: over the eight
    /// slots in order, every seated one (`flags & 1`) that is live and not
    /// yet defeated (`flags & 0x42 == 2`) is marked `0x80` and given
    /// `Leader::defeat(8, -1, 0)`, and every seated one then takes
    /// `compute_score(1)`, which after Armageddon zeroes the record (§18.2).
    /// The first defeat's tail reaches [`Sim::check_victory`], whose latch
    /// declares no winner past the gate and ends the game; the later slots
    /// are defeated all the same. So run2428 (row 93) closes on 7474 with
    /// every seat defeated by type 8 and none won.
    ///
    /// SEAM: `recalc_borders` and the `0x80` mark are not carried; a defeated
    /// leader's borders are read by nothing ours steps past the end.
    pub(crate) fn defeat_all(&mut self) {
        let n = self.leaders.endgame.len().min(8);
        for j in 0..n {
            if !self.leaders.defeated[j] {
                self.defeat(j as Player, DEFEAT_ARMAGEDDON, None, false);
            }
            self.compute_score(j as Player, true);
        }
    }

    /// `Game::semaphore[2] & 0x40`: the game is over, decided by
    /// [`Sim::check_victory`]. A human who quits after this frame quits
    /// from the end window, past the frame's body (item 4189).
    pub fn game_over(&self) -> bool {
        self.leaders.game_over
    }

    /// `Game::wonder_timer@005944f0`: [`scaled_timer`] of `WONDER_TIMER`.
    pub fn wonder_timer(&self) -> i64 {
        scaled_timer(self.tables.tuning.wonder_timer, self.world.width())
    }

    /// `Game::popwin_timer@005944b0`: [`scaled_timer`] of `POPWIN_TIMER`.
    pub fn popwin_timer(&self) -> i64 {
        scaled_timer(self.tables.tuning.popwin_timer, self.world.width())
    }

    /// **The wonder arm of `GameDaemon::process_victory@00730ef0`** (§10.2),
    /// every frame under `VICTORY` 0, 1 or 6, ahead of the territory arm.
    /// `W = Game::wonder_winning@005948a0` is read once. Each live seated
    /// slot in order is off side (`W < 0`, or neither `W` nor mutually
    /// allied with it: a running clock stops and banks, `stamp −= frame`)
    /// or on side: under `VICTORY` 0 with two or more nations the clock
    /// starts (`stamp += frame`), or, already running and no earlier on-side
    /// slot handled this frame, wins when `wonder_timer() − (frame − stamp)`
    /// is **exactly** 0; under any other lobby the first on-side slot wins
    /// at once.
    ///
    /// A side that holds Global Government ([`Sim::side_holds_global_government`])
    /// wins at once under `VICTORY` 0 too (item 5600; one reading).
    /// Multiplayer (`semaphore[0] & 4`) is read as clear. SEAM scan:
    /// `grep -h '^ *victory_type 1$' gamelog-*.txt | wc -l` — 0 over the
    /// 1,196 kept dumps, so no capture holds the immediate wonder victory
    /// it would give.
    pub(crate) fn process_victory_wonder(&mut self) {
        let victory = self.ai.lobby.victory;
        if !matches!(victory, 0 | 1 | 6) {
            return;
        }
        let win = self.wonder_winning();
        let n = self.leaders.endgame.len().min(8);
        let nations = self.territory.players.len();
        let frame = self.frame;
        let mut handled = false;
        for i in 0..n {
            if self.leaders.defeated.get(i).copied().unwrap_or(true) {
                continue;
            }
            let p = i as Player;
            let on = win >= 0 && (i as i32 == win || self.is_ally(p, win as Player));
            if !on {
                let e = &mut self.leaders.endgame[i];
                if e.wonderwin_timer != 0 {
                    e.wonderwin_timer = 0;
                    e.wonderwin_stamp -= frame;
                }
                continue;
            }
            let held = self.side_holds_global_government(i);
            if victory != 0 || nations <= 1 || held {
                if !handled {
                    self.victory(p, VICTORY_WONDER, held);
                }
            } else if self.leaders.endgame[i].wonderwin_timer == 0 {
                let e = &mut self.leaders.endgame[i];
                e.wonderwin_timer = 1;
                e.wonderwin_stamp += frame;
            } else if !handled {
                let remaining =
                    self.wonder_timer() - (frame - self.leaders.endgame[i].wonderwin_stamp);
                if remaining == 0 {
                    self.victory(p, VICTORY_WONDER, false);
                }
            }
            handled = true;
        }
    }

    /// `process_victory@00730ef0:116`–`:137` and `:321`–`:338`: a seated
    /// slot (`leader_flags & 1`, so a defeated one counts) that is `who` or
    /// its mutual ally holds the Global Government bonus.
    pub(crate) fn side_holds_global_government(&self, who: usize) -> bool {
        (0..self.territory.players.len().min(8)).any(|l| {
            (l == who || self.is_ally(who as Player, l as Player))
                && self.holds_global_government(l as Player)
        })
    }

    /// **`Leader::gain_tech@006dcb60:476`–`:499`** (item 5600): the Global
    /// Government bonus's tech gained assimilates every live city of `who`'s
    /// that is another race's, then, under `ELIMINATION` 1 (`has_capital`
    /// answers yes under any other), defeats each other leader whose capital
    /// `who` or its ally holds, type 1.
    pub(crate) fn global_government_gained(&mut self, who: Player) {
        for c in self.cities_of(who) {
            if self.cities.cities[c].alive && self.cities.cities[c].race != Some(who) {
                self.assimilate(c);
            }
        }
        if self.ai.lobby.elimination != 1 {
            return;
        }
        for l in 0..self.territory.players.len().min(8) as Player {
            let holder = self.capital_holder(l);
            if l != who && holder != l && (holder == who || self.is_ally(who, holder)) {
                self.defeat(l, DEFEAT_ELIMINATION, Some(who), true);
            }
        }
    }

    /// `Game::semaphore[0] & 0x80`, the game's team bit:
    /// `Game::init_teams@0058ae70`'s tail (`:718`–`:759`) clears it, then
    /// raises it on the first seated leader `LeaderData::is_team(·, 0)` gives
    /// a teammate. That runs on frame 0, where `is_team` is the lobby's team
    /// alone, and nothing in play writes the bit, so it is two seats on one
    /// of the teams 0 to 3 whatever is allied since.
    pub fn is_team_game(&self) -> bool {
        let seats = self.leaders.endgame.len().min(8);
        let team = |p: usize| self.leaders.team.get(p).copied().unwrap_or(8);
        (0..seats)
            .any(|i| (0..4).contains(&team(i)) && (0..seats).any(|j| j != i && team(j) == team(i)))
    }

    /// The mean of `value` over `who` and every seated slot
    /// [`Sim::is_team`] calls its teammate, truncated: the walk
    /// `get_team_score` and `get_team_economic` share. The gate is
    /// `leader_flags & 1` alone, so a **defeated** teammate counts.
    fn team_mean(&self, who: Player, value: impl Fn(Player) -> i32) -> i32 {
        let w = usize::from(who);
        let (sum, n) = (0..self.leaders.endgame.len().min(8))
            .filter(|&l| self.is_team(w, l, false))
            .fold((0i32, 0i32), |(s, n), l| {
                (s.wrapping_add(value(l as Player)), n + 1)
            });
        sum / n.max(1)
    }

    /// **`LeaderData::get_team_score@006d6520`**: the leader's own `score`
    /// (`+0x18`) while the game has no teams ([`Sim::is_team_game`]), allies
    /// or not; else the team's mean.
    pub fn team_score(&self, who: Player) -> i32 {
        if !self.is_team_game() {
            return self.leader_score(who).score;
        }
        self.team_mean(who, |p| self.leader_score(p).score)
    }

    /// **`LeaderData::get_economic@006d6490`**: `income` in whole goods
    /// (`/ 16`, truncated) summed over the goods the leader has available,
    /// Knowledge (`3`) passed over, then divided by **five** and rounded up
    /// — a good not yet available adds nothing and still counts.
    pub fn mean_income(&self, who: Player) -> i32 {
        let w = usize::from(who);
        let (Some(l), Some(h)) = (self.economy.ledgers.get(w), self.economy.holdings.get(w)) else {
            return 0;
        };
        let (sum, n) = crate::economy::Resource::ALL
            .into_iter()
            .filter(|&g| g != crate::economy::Resource::Knowledge)
            .map(|g| {
                if h.available[g.index()] {
                    l.income[g.index()] / 16
                } else {
                    0
                }
            })
            .fold((0i32, 0i32), |(s, n), v| (s.wrapping_add(v), n + 1));
        (sum - 1 + n) / n
    }

    /// **`LeaderData::get_team_economic@006d6400`**: the team's mean of
    /// [`Sim::mean_income`]. It asks no team bit, so allies count in a game
    /// without teams, where [`Sim::team_score`] leaves them out.
    pub fn team_income(&self, who: Player) -> i32 {
        self.team_mean(who, |p| self.mean_income(p))
    }

    /// The walk the score's, the time limit's and the income's arms open
    /// with: the best positive `value` over the live seated slots
    /// (`leader_flags & 3 == 3`) and who holds it. The compare is strict, so
    /// **the lowest slot keeps a tie**, and with none positive it is slot 0
    /// on 0.
    pub(crate) fn best_live(&self, value: impl Fn(Player) -> i32) -> (Player, i32) {
        (0..self.leaders.endgame.len().min(8))
            .filter(|&i| !self.leaders.defeated.get(i).copied().unwrap_or(true))
            .fold((0, 0), |(best, top), i| {
                let v = value(i as Player);
                if v > top {
                    (i as Player, v)
                } else {
                    (best, top)
                }
            })
    }

    /// **The score goal's arm of `GameDaemon::process_victory@00730ef0`**
    /// (`0x73194d`–`0x7319ba`, `docs/RECGAME.md` §209), every frame under
    /// `VICTORY` 3: once the best [`Sim::team_score`] reaches the lobby's
    /// goal its holder wins, at once and with no timer.
    pub(crate) fn process_victory_score(&mut self) {
        if self.ai.lobby.victory != 3 {
            return;
        }
        let (who, best) = self.best_live(|p| self.team_score(p));
        if self.ai.lobby.score_goal.is_some_and(|goal| goal <= best) {
            self.victory(who, VICTORY_SCORE, false);
        }
    }

    /// `Game::tick`: the game's seconds. `Game::do_frame@00591ef0:294`–`:298`
    /// steps `frame` at its tail and then `tick` on every fifteenth, so all
    /// through a frame it is the frame over fifteen.
    pub(crate) fn game_tick(&self) -> i64 {
        self.frame / crate::ai::ai_host::FRAMES_PER_TICK
    }

    /// **The time limit's arm of `GameDaemon::process_victory@00730ef0`**
    /// (`:461`–`:569`, `docs/RECGAME.md` §210), every frame under `VICTORY`
    /// 4. Short of `minutes × 60` ticks it changes nothing. At the limit:
    ///
    /// - under `GAME_RULES` 8 (Barbarians at the Gates) the first live seat
    ///   whose [`Sim::get_team`] is 0 wins, the defenders having held. With
    ///   none living nobody does, and the game plays on;
    /// - else the holder of the best [`Sim::team_score`] wins, with no
    ///   threshold: slot 0 where no score is positive.
    ///
    /// SEAM: entry [`CUSTOM_TIME_LIMIT`] and past reads
    /// `ScenarioData::custom_time_limit` under `semaphore[1] & 0x10` or
    /// `semaphore[2] & 2`, and is −1 without either, a limit already past on
    /// frame 0. Neither is built: the arm refuses (item 5487). The warnings
    /// at 600, 300 and 120 seconds left are the window's, a message and a
    /// sound with no state.
    pub(crate) fn process_victory_time(&mut self) {
        if self.ai.lobby.victory != 4 {
            return;
        }
        let Some(minutes) = self.ai.lobby.time_limit else {
            crate::seam!("custom_time_limit");
            return;
        };
        if self.game_tick() < i64::from(minutes) * 60 {
            return;
        }
        let winner = if self.ai.lobby.game_rules == 8 {
            (0..self.leaders.endgame.len().min(8))
                .filter(|&j| !self.leaders.defeated.get(j).copied().unwrap_or(true))
                .map(|j| j as Player)
                .find(|&p| self.get_team(p) == 0)
        } else {
            Some(self.best_live(|p| self.team_score(p)).0)
        };
        if let Some(p) = winner {
            self.victory(p, VICTORY_TIME, false);
        }
    }

    /// The chairs' walk (`:638`–`:656` and `:673`–`:696`, one rule twice):
    /// the lowest `score` (`+0x18`, the leader's own) over the live seated
    /// slots `sits` admits, and `None` where the walk ends on a tie. The
    /// compare is `<=`: an equal score from another slot takes the place and
    /// spares both, and a lower one after it takes the place alone. So the
    /// tie that spares is at the bottom.
    fn last_chair(&self, sits: impl Fn(usize) -> bool) -> Option<Player> {
        let mut lowest = 99_999_999;
        let mut last = None;
        for i in 0..self.leaders.endgame.len().min(8) {
            let live = !self.leaders.defeated.get(i).copied().unwrap_or(true);
            let score = self.leader_score(i as Player).score;
            if live && sits(i) && score <= lowest {
                last = (score < lowest).then_some(i as Player);
                lowest = score;
            }
        }
        last
    }

    /// **The chairs' arm of `GameDaemon::process_victory@00730ef0`**
    /// (`0x731cb8`–`0x731f07`, `docs/RECGAME.md` §211), every frame but 0
    /// under `VICTORY` 5: a round is over once `minutes × 900` frames have
    /// passed since the last round or the last defeat
    /// ([`Sim::note_defeat_type`]), and the lowest score leaves by
    /// `defeat(4, −1, 0)`:
    ///
    /// - **one of each team**, 0 to 3 in order, while every team the lobby
    ///   seated (`Game::on_team`, counted by `Game::init_teams@0058ae70`)
    ///   keeps two live seats, and `team_style` is none of 0, 8 and 11;
    /// - else **one of all the live seats**.
    ///
    /// The four defeats are the loop's own: one that decides the game does
    /// not stop the teams after it.
    ///
    /// The original asks [`Sim::get_team`] who sits on a team. The lobby's
    /// byte is that answer wherever the team way is open: it needs a team of
    /// two, so the game has teams and a seat on none reads 8. It also starts
    /// its smallest team at `max(1, on_team[0..=3])`, which is the seat way
    /// for a lobby with no seat on a team or one on each; `on_team[4..=7]`,
    /// which it tests too, nothing raises.
    ///
    /// SEAM: under `semaphore[0] & 4` (multiplayer) `Leader::defeat_by`
    /// blows the loser's buildings and units up under this `VICTORY`
    /// (`:65`–`:70`), for a game that goes on. The crate keeps no such bit.
    pub(crate) fn process_victory_chairs(&mut self) {
        if self.ai.lobby.victory != 5 || self.frame == 0 {
            return;
        }
        let Some(minutes) = self.ai.lobby.chairs else {
            return;
        };
        if self.frame - self.leaders.musical_chairs < i64::from(minutes) * 900 {
            return;
        }
        self.leaders.musical_chairs = self.frame;
        let seats = self.leaders.endgame.len().min(8);
        let team = |s: &Sim, i: usize| s.leaders.team.get(i).copied().unwrap_or(8);
        let live = |i: usize| !self.leaders.defeated.get(i).copied().unwrap_or(true);
        let fewest = (0..4)
            .filter(|&t| (0..seats).any(|i| team(self, i) == t))
            .map(|t| {
                (0..seats)
                    .filter(|&i| live(i) && team(self, i) == t)
                    .count()
            })
            .min()
            .unwrap_or(1);
        if matches!(self.ai.lobby.team_style, 0 | 8 | 11) || fewest < 2 {
            if let Some(p) = self.last_chair(|_| true) {
                self.defeat(p, DEFEAT_CHAIRS, None, false);
            }
            return;
        }
        for t in 0..4 {
            if let Some(p) = self.last_chair(|i| team(self, i) == t) {
                self.defeat(p, DEFEAT_CHAIRS, None, false);
            }
        }
    }

    /// **The income goal's arm of `GameDaemon::process_victory@00730ef0`**
    /// (`0x731f0d`–`0x731f7c`, `docs/RECGAME.md` §209), every frame under
    /// `VICTORY` 8 and the function's last act: once the best
    /// [`Sim::team_income`] reaches the lobby's goal its holder wins, at
    /// once and with no timer.
    pub(crate) fn process_victory_income(&mut self) {
        if self.ai.lobby.victory != 8 {
            return;
        }
        let (who, best) = self.best_live(|p| self.team_income(p));
        if self.ai.lobby.income_goal.is_some_and(|goal| goal <= best) {
            self.victory(who, VICTORY_INCOME, false);
        }
    }

    /// The wonder clock's pay-back, inlined in `Leaders::process_all@006ed2a0`
    /// inside its live-slot gate (§10.2): every `TIMER_REFRESH_RATIO` frames a
    /// stopped clock's negative stamp gains one.
    pub(crate) fn refresh_wonder_timer(&mut self, who: usize) {
        let r = i64::from(self.tables.tuning.timer_refresh_ratio);
        if r == 0 || self.frame % r != 0 {
            return;
        }
        if let Some(e) = self.leaders.endgame.get_mut(who)
            && e.wonderwin_stamp < 0
            && e.wonderwin_timer == 0
        {
            e.wonderwin_stamp += 1;
        }
    }
}

#[cfg(test)]
mod tests;
