//! Diplomacy on the `Sim`: the players, war, alliance, treaties, and the
//! leader's age and epoch (`docs/STRUCTURE.md` §3, `leaders/`).
//!
//! Moved out of `lib.rs` unchanged by item 4014 (`docs/STRUCTURE.md` §5, move 6).

use crate::air::airbase::HELICOPTER;
use crate::combat::Obj;
use crate::orders::QueuePos;
use crate::territory::attrition::Domain;
use crate::*;

/// One lobby seat as `Leader::init`'s diplomacy reads it: `GameInfo`'s
/// `player[k]`, found by its `who` as `LeaderData::get_player` finds it —
/// the `PLAYER` row's `flags` and `team` (a signed byte; 8 is no team).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub who: Player,
    pub flags: u32,
    pub team: i32,
}

impl Sim {
    /// **A seat's lobby team**: `team` of the `PLAYER` row
    /// `LeaderData::get_team@006ec040` picks for `who`, 8 (none) for a row
    /// with no `flags & 1`. This is the one field that holds it, and
    /// [`Sim::get_team`] its reading (item 5510; until then a copy of the
    /// reading was kept beside it, and slot 0 on no team beside teamed seats
    /// opened as a defender). `Leader::init`'s readers in the tree ask
    /// [`crate::tech::PlayerTech::defender`], set here on every seat because a
    /// seat's team moves what a seat on none reads.
    pub fn set_team(&mut self, who: Player, flags: u32, team: i32) {
        let Some(t) = self.leaders.team.get_mut(usize::from(who)) else {
            return;
        };
        *t = if flags & 1 == 0 { 8 } else { team };
        for w in 0..self.tech.len() {
            self.tech[w].defender = self.get_team(w as Player) == 0;
        }
    }

    /// **`LeaderData::get_team@006ec040` in play** (item 5485): the seat's
    /// lobby team, and for a seat on team 8 (none) in a game with no teams
    /// ([`Sim::is_team_game`]) the lowest seated leader [`Sim::is_team`]
    /// pairs it with, itself among them. In a game with teams a seat on none
    /// reads 8.
    pub fn get_team(&self, who: Player) -> i32 {
        let w = usize::from(who);
        let team = self.leaders.team.get(w).copied().unwrap_or(8);
        if team != 8 || self.is_team_game() {
            return team;
        }
        (0..w)
            .find(|&l| self.is_team(w, l, false))
            .map_or(i32::from(who), |l| l as i32)
    }

    /// **`leader_flags & 2`, the leader in play**: a seated leader that
    /// `Leader::defeat@006ecb00` has not cleared it on. A defeated leader
    /// answers no whatever cities and units it still holds, which a live
    /// city or a live unit, the answer here before item 5532, said yes to:
    /// row 2015's who 5 on 1828.
    pub(crate) fn leader_in_play(&self, who: Player) -> bool {
        self.leaders
            .defeated
            .get(usize::from(who))
            .is_some_and(|defeated| !defeated)
    }

    /// Whether `who` is at war with `p` — false for an owner outside the
    /// player table (gaia's units path through territory too).
    pub fn at_war_with(&self, who: Player, p: Player) -> bool {
        self.leaders
            .at_war
            .get(who as usize)
            .and_then(|row| row.get(p as usize))
            .copied()
            .unwrap_or(false)
    }

    /// Sets two players as mutual allies — both `diplos` entries at 2.
    pub fn make_allies(&mut self, a: Player, b: Player) {
        self.leaders.allied[a as usize][b as usize] = true;
        self.leaders.allied[b as usize][a as usize] = true;
    }

    /// `Leader::treaty_on@006e1190` — or `param_2` into **both** leaders'
    /// `treaties` slot for the other. The original takes the bits as an
    /// argument and every live caller passes 1, the met bit, so that is
    /// what this takes.
    ///
    /// `Leader::treaty_off@006d0370` is its opposite and clears bit 0
    /// whatever it is passed; its only caller in the whole executable is
    /// the debug console's `run_cmd`, so **nothing in a game ever clears
    /// the met bit** and there is no `treaty_off` here.
    pub fn treaty_on(&mut self, a: Player, b: Player, bits: i32) {
        let (a, b) = (a as usize, b as usize);
        if let Some(x) = self.leaders.treaties.get_mut(a).and_then(|r| r.get_mut(b)) {
            *x |= bits;
        }
        if let Some(x) = self.leaders.treaties.get_mut(b).and_then(|r| r.get_mut(a)) {
            *x |= bits;
        }
    }

    /// `Leader::meet@006e1250` — first contact. `treaty_on(other, 1)`, and
    /// then `LeaderOut::say_meet` for whichever side the console belongs to,
    /// which is the message in the corner of the screen and is not modelled.
    ///
    /// Its callers are `Wall::check_ever_seen@0063ce70` — the live one, and
    /// the reason this hangs off the fog (`docs/VISION.md` §6.2) — and
    /// `Unit::process_attrition@005e11a0`, at **three** sites — its war
    /// arm, its assassin arm, and the generic one under
    /// `get_attrition() != 0`, each after every exemption, wired in
    /// [`Sim::process_attrition`]'s refresh (item 5138: dead over run53's
    /// 24,000 frames by item 382, live on the Huge map's run2265, where
    /// seat 7's Citizen bleeding on seat 6's ground meets them on 5956).
    ///
    /// `RON_DEBUG_MEET` prints the frame each contact lands on, which is
    /// the only thing about this mechanic no capture on this disk pins:
    /// nothing dumps a leader between 7600 and 8174, so Great Lakes'
    /// original flip is bracketed to (7616, 8174] and this crate's 7944 is
    /// checked against the bracket rather than against a frame.
    pub fn meet(&mut self, a: Player, b: Player) {
        if std::env::var("RON_DEBUG_MEET").is_ok() {
            eprintln!("MEET frame {} {a} {b}", self.frame);
        }
        self.treaty_on(a, b, 1);
    }

    /// Whether `a` has allied `b` — false for an owner outside the player
    /// table, the same reading [`Sim::at_war_with`] gives.
    pub fn allied_with(&self, a: Player, b: Player) -> bool {
        self.leaders
            .allied
            .get(a as usize)
            .and_then(|row| row.get(b as usize))
            .copied()
            .unwrap_or(false)
    }

    /// `LeaderData::is_ally`: the same player, or allied both ways.
    ///
    /// Total in both arguments, like [`Sim::at_war_with`]. The original's
    /// `LeaderData::diplos` is `int[8]`, so `is_ally(8)` reads `treaties[0]`
    /// past the end of it — there is no faithful answer for a leader outside
    /// the table, and no caller asks for one ([`world::PLAYER_SLOTS`]). This
    /// is a guard, not a model: it keeps a gaia unit that reached a scan it
    /// should never have reached from taking the process down.
    pub fn is_ally(&self, a: Player, b: Player) -> bool {
        a == b || (self.allied_with(a, b) && self.allied_with(b, a))
    }

    /// `LeaderData::is_enemy`: different players with war declared either way.
    /// Total in both arguments; see [`Sim::is_ally`].
    pub fn is_enemy(&self, a: Player, b: Player) -> bool {
        a != b && (self.at_war_with(a, b) || self.at_war_with(b, a))
    }

    /// **Whether `who` sees by its allies**: `has_preq(ALLY_LOS) ||
    /// reveal_map != 0`, the one gate on an ally's bit in `ally_mask`
    /// (`LeaderData +0x6929`) at `Leader::init@006e3930`,
    /// `Leader::set_diplo@006ec6a0` and the census
    /// ([`Sim::census_meet`]; item 5623, `docs/LEADERS.md` §10.2).
    /// `REVEAL_MAP` 0 is the lobby's "No Ally LOS". `has_preq@006db810` of
    /// a bonus with one technology for its prerequisite is `has_tech` of it.
    pub(crate) fn ally_sight(&self, who: Player) -> bool {
        self.ai.lobby.reveal_map != 0
            || self.holds_bonus(who, self.tables.tech_tree.roles.ally_los_preq)
    }

    /// `Leader::set_diplo@006ec6a0(whom, level)` with `a` as `this`
    /// (`docs/LEADERS.md` §10.2). The table this crate keeps is two
    /// booleans, read as the original's three levels by [`Sim::diplos`]:
    /// 0 war, 1 peace, 2 allied; any other level is taken as 1.
    ///
    /// - **A same-value set does nothing**: the original compares
    ///   `this->diplos[whom]` (`a`'s view of `b`, one direction) with the
    ///   level and returns before every other step.
    /// - On a change it stores the level both ways, and then — **on every
    ///   level**, war, peace or alliance — runs `Armies::diplo_change
    ///   @006f30f0(this)`: `a`'s armies, never `b`'s (item 4207; before it
    ///   this crate ran it on a declaration alone, and run1575's French
    ///   accept of a peace parted on 1099).
    ///
    /// Its callers in the original are the console (`run_cmd` cases
    /// 0x2c–0x2e, `this` the console's leader), `Leader::action_declare`,
    /// `action_respond`'s treaty arm, `ally_diplo`, the peace's end in
    /// `Game::do_frame` ([`Sim::end_the_peace`]) and `gain_tech`'s war arm.
    /// `Leader::init` writes `diplos` directly and runs no army
    /// ([`Sim::init_diplos`]).
    ///
    /// - **An alliance that leaves nobody outside it ends the game**
    ///   (`:116`-`:137`, item 5529): over the eight slots, each live leader
    ///   (`leader_flags & 3 == 3`) that is neither of the two and allied
    ///   with neither is counted; at none, `victory(this, 0, 0)` and
    ///   `semaphore` bit 0x16, [`Sim::game_over`]'s, ahead of the armies.
    ///   Only `TEAM_STYLE` 0, 8 and 11 let an alliance be made in play.
    ///
    /// - **Leaving an alliance empties each side's hosts of the other's
    ///   units** ([`Sim::eject_from_ally`], both ways, `a`'s first; item
    ///   5688, `docs/RECGAME.md` §276), with the level not yet stored.
    ///
    /// SEAM: the rest of the body — the third-party message and
    /// `recalc_borders` — is not carried here (`docs/LEADERS.md` §10.2).
    pub fn set_diplo(&mut self, a: Player, b: Player, level: i32) {
        let (x, y) = (a as usize, b as usize);
        if x >= self.leaders.at_war.len() || y >= self.leaders.at_war.len() || x == y {
            return;
        }
        let level = match level {
            0 | 2 => level,
            _ => 1,
        };
        let was = self.diplos(x, y);
        if was == level {
            return;
        }
        // `Leader::set_diplo@006ec6a0:44`, `:108`: leaving an alliance
        // takes each leader's bit out of the other's `ally_mask`
        // (`+0x6929`); entering one puts it in, each side's under its own
        // [`Sim::ally_sight`] (`:105`-`:109`; item 4388: run1645's person,
        // allied with the French, finishes building 2017 with
        // `ever_seen_completed` 3).
        for (p, q) in [(x, y), (y, x)] {
            let sight = self.ally_sight(p as Player);
            if let Some(l) = self.ai.ai.get_mut(p) {
                if was == 2 {
                    l.census.ally_mask &= !(1u32 << (q & 0x1f));
                }
                if level == 2 && sight {
                    l.census.ally_mask |= 1u32 << (q & 0x1f);
                }
            }
        }
        if was == 2 {
            self.eject_from_ally(a, b);
            self.eject_from_ally(b, a);
        }
        for (p, q) in [(x, y), (y, x)] {
            self.leaders.at_war[p][q] = level == 0;
            self.leaders.allied[p][q] = level == 2;
        }
        if level == 2 {
            let outside = (0..self.leaders.defeated.len().min(8))
                .filter(|&k| k != x && k != y && self.leader_in_play(k as Player))
                .any(|k| !self.is_ally(k as Player, a) && !self.is_ally(k as Player, b));
            if !outside {
                self.victory(a, crate::leaders::endgame::VICTORY_CONQUEST, false);
                self.leaders.game_over = true;
            }
        }
        if x < self.ai.armies.len() {
            self.armies_diplo_change(a);
        }
    }

    /// **`Leader::eject_my_shit_from_his_ass@006d0220`** with `who` as
    /// `this` (item 5688, `docs/RECGAME.md` §276): every unit of `who`
    /// inside a building or a unit of `whom`'s, by number and not by the
    /// chain, takes `Unit::come_out(0)`, which brings its captain and squad.
    ///
    /// - One that comes out and is an aircraft, and not `is(0x136)`, takes
    ///   the strafe home, `add_strafe_order(−1, −1, −1, −1, 1, QUEUE_NEW,
    ///   0)`; the unit's type is asked, never the host's.
    /// - **One with no room outside is killed**: vslot `+0x158`,
    ///   `Unit::die(0, −1, 0)`, the unit alone and not its squad.
    fn eject_from_ally(&mut self, who: Player, whom: Player) {
        let mut mine: Vec<usize> = (0..self.units.len())
            .filter(|&u| self.units[u].owner == who && self.units[u].alive())
            .collect();
        mine.sort_by_key(|&u| self.units[u].index);
        for u in mine {
            // Read at its turn: a squad leaves with its captain.
            let boat = match self.inside_host(u) {
                Some(Obj::Building(b)) if self.buildings[b].owner == whom => None,
                Some(Obj::Unit(h)) if self.units[h].owner == whom => Some(h),
                _ => continue,
            };
            let out = match boat {
                None => self.come_out(u),
                Some(h) => self.rider_come_out(u, h, self.units[h].movement.heading),
            };
            if !out {
                self.die_rider(u, boat);
            } else if self.unit_domain_of(u) == Domain::Air && !self.air_line_is(u, HELICOPTER) {
                self.add_strafe_order(u, None, None, true, QueuePos::New, false);
            }
        }
    }

    /// **`Leader::init@006e3930`'s diplomacy row** for a leader with a
    /// nation (`param_2 >= 0`, the call `Setup::build_game` makes for every
    /// active player; item 4046, `docs/START.md` §2 step 6). For each other
    /// leader `u`, `diplos[u]` (`+0x74`, written as `puVar23[-0x18]` off
    /// `good_deeds` at `+0xd4`, lines 199–227 of the decompile) is
    ///
    /// - left alone in a Conquer-the-World or scenario game
    ///   (`semaphore[2] & 2`, [`crate::ai::Lobby::conquest`]);
    /// - else **2** when `LeaderData::is_team@006ebd30(u, 0)` at frame 0 — the same `team`
    ///   in `0..4`, refused under `team_style 7` to a seat on team 8;
    /// - else **1**, peace, when `RUSH_RULES` is set above the leader's
    ///   `starting_age`;
    /// - else **0**, war, when `Game::teams_locked@00594880` (team style
    ///   neither 0, 8 nor 11), and 1 otherwise.
    ///
    /// **`aggression[i] = (diplos[i] == 0)`** (`+0x210`, `puVar23[0x4f]`) is
    /// the same loop's, over all eight slots: a slot no player takes has no
    /// team, so it reads war under locked teams, as the original's does
    /// (`docs/CHECKSUM.md` §20; item 4124). `Leader::diplomacy` is its one
    /// other writer ([`crate::leaders::diplomacy`]'s `store_view`).
    ///
    /// Only this leader's row is written; the other's own `Leader::init`
    /// writes the mirror. The diagonal is the crate's untouched `false`.
    /// **`treaties[u]`** (`+0x94`, `puVar23[-0x10]`, `:191`, `:239`) is the
    /// same loop's too: `reveal_map == 3`, or'd with the team bit, on every
    /// slot (item 5361; the unseated slots' in `unseated_treaties`).
    ///
    /// SEAM: the arm after it, `semaphore[1] & 2` forcing war with every
    /// other leader, is not a lobby field and is not carried.
    pub fn init_diplos(&mut self, who: Player, seats: &[Seat]) {
        let w = who as usize;
        let seat = |p: usize| seats.iter().find(|s| s.who as usize == p);
        // `Leader::init@006e3930:178`: `ally_mask` (`+0x6929`) is the
        // leader's own bit, whatever the game, before the diplomacy row
        // (item 4340: run1578's setup `check_all` reads 1 and 2 on leaders
        // 0 and 1, where the census sweep had not yet written it).
        if let Some(l) = self.ai.ai.get_mut(w) {
            l.census.ally_mask = 1u32 << (w & 0x1f);
        }
        let lobby = &self.ai.lobby;
        if lobby.conquest {
            return;
        }
        // `LeaderData::get_player@006ec0f0` walks the lobby's records for
        // an active one on the leader's `who`, and falls back to record 0
        // when none is: a slot no player takes is read as the lobby's first
        // record (item 4388: on the 2017 sample that is the person, team
        // 0, so the person's row calls slots 5 to 7 teammates, `diplos` 2,
        // `treaties` 1, `aggression` 0, and the computers' call them war).
        let record = |p: usize| seat(p).or(seats.first());
        let is_team = |a: usize, b: usize| -> bool {
            if a == b {
                return true;
            }
            let (Some(sa), Some(sb)) = (record(a), record(b)) else {
                return false;
            };
            if lobby.team_style == 7 && [sa, sb].iter().any(|s| s.flags & 1 != 0 && s.team == 8) {
                return false;
            }
            (0..4).contains(&sa.team) && sa.team == sb.team
        };
        let starting_age = match self.tech.get(w) {
            Some(p) => self.tables.tech_tree.starting_age(&self.tables.setup, p),
            None => lobby.starting_technology.min(7),
        };
        let teams_locked = !matches!(lobby.team_style, 0 | 8 | 11);
        let n = self.leaders.at_war.len();
        if w >= n {
            return;
        }
        let mut aggression = [0i32; 8];
        let mut unseated_diplos = [0i32; 8];
        let mut unseated_treaties = [0i32; 8];
        let reveal_all = i32::from(lobby.reveal_map == 3);
        for (u, slot) in aggression.iter_mut().enumerate() {
            let d = if is_team(w, u) {
                2
            } else if lobby.rush_rules != 0 && starting_age < lobby.rush_rules {
                1
            } else if teams_locked {
                0
            } else {
                1
            };
            *slot = i32::from(d == 0);
            if u >= n {
                // `treaties[u]` is `reveal_map == 3`, or'd with the team bit.
                unseated_diplos[u] = d;
                unseated_treaties[u] = reveal_all | i32::from(is_team(w, u));
            }
            if u != w && u < n {
                self.leaders.at_war[w][u] = d == 0;
                self.leaders.allied[w][u] = d == 2;
                // `:191`, `:239`: a seated slot's `treaties[u]` (`+0x94`)
                // starts as `reveal_map == 3`, or'd with the team bit
                // (item 5361, `docs/RECGAME.md` §188): under a revealed
                // map every leader has met every other from `Leader::init`
                // on, where `meet` would otherwise write the bit on the
                // first frame (row 160's state 0).
                let t = reveal_all | i32::from(is_team(w, u));
                if let Some(x) = self.leaders.treaties.get_mut(w).and_then(|r| r.get_mut(u)) {
                    *x |= t;
                }
            }
        }
        // `:229`–`:235`: each other slot `LeaderData::is_ally@006edb50`
        // names joins the mask under `has_preq(ALLY_LOS) || reveal_map`.
        // `is_ally` reads **both** rows (`diplos[u] == 2` and `u`'s own
        // `diplos[who] == 2`), so a teammate whose own `Leader::init` has
        // not yet run is left out: `Setup::build_game` calls this in the
        // start permutation's order, and on the 2017 sample (order 1, 0,
        // 2, 3, 4; four computers on team 1) the masks are 2, 3, 7 and
        // 0x17 (item 4388, run1678's state 0).
        let sight = self.ally_sight(who);
        let mut allies = 0u32;
        for u in 0..n.min(8) {
            if u != w && sight && self.leaders.allied[w][u] && self.leaders.allied[u][w] {
                allies |= 1 << u;
            }
        }
        if let Some(l) = self.ai.ai.get_mut(w) {
            l.aggression = aggression;
            l.unseated_diplos = unseated_diplos;
            l.unseated_treaties = unseated_treaties;
            l.census.ally_mask |= allies;
        }
    }

    /// `Leader::set_age(n)` on one leader, which is all the `age` cheat
    /// does — the four epochs stay where they were (`docs/INPUT.md` §11).
    pub fn set_leader_age(&mut self, who: Player, n: i32) -> Vec<tech::Gained> {
        let row = self.tables.tech_tree.ages;
        self.set_leader_levels(who, &row, n)
    }

    /// `Leader::set_epoch(line, level)` — the `military`, `civic`,
    /// `commerce` and `science` cheats, and the four `library` spends.
    pub fn set_leader_epoch(&mut self, who: Player, cat: i32, level: i32) -> Vec<tech::Gained> {
        let Some(line) = tech::Line::of(cat) else {
            return Vec::new();
        };
        let row = self.tables.tech_tree.epochs[line.index()];
        self.set_leader_levels(who, &row, level)
    }

    /// The body `Leader::set_age@006d25a0` and `Leader::set_epoch@006d26f0`
    /// share: lose every level of the row at or above `n`, highest first,
    /// then raise the rest through **a whole `Leader::gain_tech` per step**
    /// (`gain_tech(this, t, 0, 0, ·, 1)`), then drop what no longer
    /// follows.
    ///
    /// The whole call is the point (item 644). Each step carries
    /// `gain_tech`'s tail: the starting grant of a good whose prerequisite
    /// is the step ([`Sim::pay_arriving_goods`] — the Classical age pays
    /// knowledge and metal), the unit upgrades, the Science re-pricing, the
    /// age's snap, and the economy flag `0x2000000`. This crate raised the
    /// levels in the tree alone, so `library who=1 2` left who=1 holding
    /// knowledge 0 and metal 0 where the original held 100 of each; on
    /// run157's 1018 the goody lottery then paid metal, the good at 0, where
    /// the original's paid food, and on 1176 a Woodcutter's Camp at 70 food
    /// was one this crate's AI could not afford. Item 552 had wired the
    /// border half of the tail on the epoch path, and the age path had
    /// none of it.
    pub(crate) fn set_leader_levels(
        &mut self,
        who: Player,
        row: &[Option<tech::TypeId>; tech::LEVELS],
        n: i32,
    ) -> Vec<tech::Gained> {
        let w = who as usize;
        if w >= self.tech.len() {
            return Vec::new();
        }
        let n = n.clamp(0, tech::LEVELS as i32) as usize;
        let ages = self.tech[w].ages;
        let mut lost = false;
        for &t in row[n..].iter().rev().flatten() {
            if self
                .tables
                .tech_tree
                .has_tech(&self.tables.setup, &self.tech[w], t)
            {
                self.tables
                    .tech_tree
                    .lose_tech(&self.tables.setup, &mut self.tech[w], t);
                lost = true;
            }
        }
        if lost {
            self.fix_tech_flags(who);
            // `lose_tech@006d2850`'s age arm writes the ages left into
            // `max_age` (`+0x83`) of every building of the leader's, so one
            // taken from a player further on keeps nothing of it.
            if self.tech[w].ages != ages {
                for b in &mut self.buildings {
                    if b.alive && b.owner == who {
                        b.max_age_floor = 0;
                    }
                }
            }
        }
        let mut events = Vec::new();
        for &t in row[..n].iter().flatten() {
            if !self
                .tables
                .tech_tree
                .has_tech(&self.tables.setup, &self.tech[w], t)
            {
                events.extend(self.gain_tech(who, t));
            }
        }
        if self
            .tables
            .tech_tree
            .drop_unfollowed(&self.tables.setup, &mut self.tech[w])
        {
            self.fix_tech_flags(who);
        }
        self.apply_gained(who);
        events
    }

    /// `Leader::fix_tech_flags@006d2480`, from every technology
    /// `Leader::lose_tech` takes (item 5707, `docs/RECGAME.md` §282): the
    /// border pass is owed again (`Regions::fix_all_borders`, its first
    /// call), and `ally_mask` (`LeaderData +0x6929`) is written over — the
    /// own bit, then, **under `ALLY_LOS`'s technology alone**, each seated
    /// leader `is_ally` names. The lobby's `REVEAL_MAP` is not asked here,
    /// where [`Sim::ally_sight`] asks it everywhere else, and a seat is
    /// `leader_flags & 1`: a fallen ally's bit comes back. Run on 114 cells
    /// (`docs/audit/2026-11-28-readings-1128.md`, the A-23 row).
    ///
    /// **Its last call is `check_transport`** (`:62`, item 5724, §287): a
    /// leader left without the transport's technology loses its level's
    /// three bits and every live unit's `0x800000`.
    ///
    /// **The nation's map goes** (item 5745, §192): `0x1000` is written from
    /// Electronics alone, so a Spaniard's falls here until the next city
    /// ([`crate::leaders::LeadersState::spanish_map`]). The rest of the
    /// three bonus bits, `0x800`, `0x1000` and `0x2000`, are read live
    /// ([`Sim::holds_bonus`]).
    fn fix_tech_flags(&mut self, who: Player) {
        self.territory.gain_fix_owed = true;
        let w = who as usize;
        let mut mask = 1u32 << w;
        if self.holds_bonus(who, self.tables.tech_tree.roles.ally_los_preq) {
            for u in 0..self.territory.players.len().min(8) {
                if u != w && self.leaders.allied[w][u] && self.leaders.allied[u][w] {
                    mask |= 1 << u;
                }
            }
        }
        if let Some(l) = self.ai.ai.get_mut(w) {
            l.census.ally_mask = mask;
        }
        self.leaders.spanish_map[w] = false;
        self.check_transport(who);
    }

    /// `a` declares war on `b`: [`Sim::set_diplo`] at level 0, so the
    /// alliance is broken both ways and `a`'s armies run on a change
    /// (`docs/ARMY.md` §15.9).
    pub fn declare_war(&mut self, a: Player, b: Player) {
        self.set_diplo(a, b, 0);
    }
}

#[cfg(test)]
mod tests;
