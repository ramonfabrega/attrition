//! **`Object::update_seen_ally@006537a0`** for a building — the reveal
//! `Setup::build_cities@005ab910` makes for each player's starting city,
//! after `Build::activate` and the `+0x174` whole disc (`docs/START.md`
//! §7.2). It is the start's own fog: a city founded by the setup walk sees
//! its whole territory radius, not only its line of sight, and that is
//! what the scouts' first `think_scout` reads on frame 0.

use crate::Sim;
use crate::ai::ai_place::circle;
use crate::vision::fog_of;

impl Sim {
    /// The leaders an object of `who`'s reveal reaches, as a mask: `who`
    /// itself; every leader allied with it both ways (`diplos` 2 each
    /// way); and when `who` is human, every other human (the original
    /// gates that arm on `semaphore[0] & 4` clear, which no lobby field
    /// sets). **And under Barbarians at the Gates (`game_rules == 8`) a
    /// defender's object, `get_team` 0, reaches every leader** (`:68`,
    /// `:107`; item 5405, `docs/RECGAME.md` §196): run2791's state 1
    /// reads `ever_seen` 255 on who 0's city and its cells' `+0x14` `0xff`.
    pub(crate) fn seen_ally_reach(&self, who: crate::Player) -> u8 {
        let n = self.territory.players.len().min(8);
        let human = |p: usize| self.cities.nation.get(p).is_some_and(|x| x.human);
        let defender = self.ai.lobby.game_rules == 8
            && self.tech.get(who as usize).is_some_and(|p| p.team == 0);
        let mut m = 0u8;
        for u in 0..n {
            let w = who as usize;
            let allied = w < n
                && self.leaders.allied.get(w).and_then(|r| r.get(u)) == Some(&true)
                && self.leaders.allied.get(u).and_then(|r| r.get(w)) == Some(&true);
            if u == w || allied || (human(w) && human(u)) || defender {
                m |= 1 << u;
            }
        }
        m
    }

    /// **`GameDaemon::update_all_seen@00732840`'s frame-0 tail** (item
    /// 4394, `docs/RECGAME.md` §7): once the planes are relit, on frame 0
    /// alone, each live leader's team — its own bit, every leader allied
    /// both ways (`diplos` 2 each way), and the bits of its stored
    /// `+0x6929` ([`Sim::stored_ally_mask`]) — shares `seen2`: a byte that
    /// holds any of the team's bits takes them all. A team already shared
    /// (every bit in the running union) is skipped, and the share needs
    /// `starting_resources != 0 || reveal_map != 0` (`GameInfo`). It is
    /// what `Game::run@00584590:722` does to a start before its first
    /// frame: a building whose disc reaches past its city's radius gives
    /// the cells past it to the team, not to its owner alone.
    pub(crate) fn share_team_seen2(&mut self) {
        let lobby = &self.ai.lobby;
        if lobby.starting_resources == 0 && lobby.reveal_map == 0 {
            return;
        }
        let n = self.territory.players.len().min(8);
        let mut done = 0u8;
        for i in 0..n {
            let stored = self.stored_ally_mask(i as crate::Player);
            let mut team = 1u8 << i;
            for u in 0..n {
                let allied = self.leaders.allied.get(i).and_then(|r| r.get(u)) == Some(&true)
                    && self.leaders.allied.get(u).and_then(|r| r.get(i)) == Some(&true);
                if u != i && (allied || stored & (1 << u) != 0) {
                    team |= 1 << u;
                }
            }
            if team & done != team {
                self.world.share_seen2(team);
                done |= team;
            }
        }
    }

    /// **`Object::update_seen_ally`** on building `b`: the radius is the
    /// building's line of sight (vslot `+0x128`, `WallData::los`, the
    /// cached [`crate::Building::mylos`]), or for a city's own building
    /// (`flags & 0x20`, [`Sim::building_is_city`]) `LeaderData::get_radius`
    /// of its type capped at 64 and halved into fog cells (`r × 2 / 4`).
    /// The building's `ever_seen` takes every reached leader's bit; then
    /// each of the first `circle_radius[r]` points round its fog cell, on
    /// the grid, takes them in `seen2` alone (`World +0x160`; the current
    /// plane is not written), and the cell's `WData.was_seen` with it
    /// (`docs/VISION.md` §12). Answers the fog cells it changed.
    pub fn update_seen_ally_build(&mut self, b: usize) -> usize {
        if !self.world.has_fog() || !self.buildings[b].alive {
            return 0;
        }
        let who = self.buildings[b].owner;
        let mut r = self.buildings[b].mylos;
        if self.building_is_city(b) {
            let rad = self.city_radius(who, self.buildings[b].ty).min(0x40);
            r = (rad * 2) / 4;
        }
        if r <= 0 {
            return 0;
        }
        let r = r.min(0x40) as usize;
        let mask = self.seen_ally_reach(who);
        self.buildings[b].ever_seen |= mask;
        let pos = self.buildings[b].pos;
        let (cx, cy) = (fog_of(pos.x), fog_of(pos.y));
        let c = circle();
        let mut changed = 0;
        for i in 0..c.radius[r] {
            if self.world.set_seen2_only(cx + c.x[i], cy + c.y[i], mask) {
                changed += 1;
            }
        }
        changed
    }
}
