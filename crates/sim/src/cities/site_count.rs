//! `LeaderData::num_queued[t]` (`+0x5a22`) of a **building** type: the placed
//! sites, less those a city's close has taken out (item 5708,
//! `docs/RECGAME.md` §283, `docs/CITIES.md` §8.4).
//!
//! The original keeps a word a type, raised by `Wall::increment_stats@00643270`
//! where a site is laid or retyped, and lowered, never under 0, by
//! `Wall::set_type`, `Wall::activate`, `Wall::close` and **`City::close
//! @00737550`**, which lowers it for each unfinished member that is not
//! `NO_CITY` and leaves the site standing. The first three each go with a site
//! that leaves the count of live ones; the last does not, so the word and the
//! live sites part there and nowhere else.
//!
//! **So what is kept is the difference**, `CitiesState::sites_taken`: the word
//! is the live sites less it. That is the original's counter exactly, the guard
//! included. A site that leaves takes the live count down by one; where the
//! word stood above 0 the difference holds and the word falls with it, and where
//! it stood at 0 the difference was the live count itself and falls instead,
//! which is [`Sim::site_left`]'s clamp. A mark on the site could not say it: the
//! orphan's own close lowers the word for a site still standing.

use crate::{Player, Sim};

use super::build::{Ident, flags::NO_CITY};

impl Sim {
    /// `num_queued[t]` for a building: the placed sites not yet active, less
    /// those a city's close took out.
    pub fn num_sites_of(&self, who: Player, rec: usize) -> i32 {
        self.live_sites_of(who, rec) - self.sites_taken_of(who, rec)
    }

    /// Every live, unfinished building of the record.
    fn live_sites_of(&self, who: Player, rec: usize) -> i32 {
        self.buildings
            .iter()
            .filter(|b| b.alive && !b.active && b.owner == who && b.ty == Some(rec))
            .count() as i32
    }

    /// The live sites of the record that the leader's word leaves out.
    pub(crate) fn sites_taken_of(&self, who: Player, rec: usize) -> i32 {
        let taken = &self.cities.sites_taken;
        taken.get(&(who, rec)).copied().unwrap_or(0)
    }

    /// `City::close@00737550`'s `Wall::decrement_stats` on member `b`, asked at
    /// `737966` of a type that is not `NO_CITY`: an unfinished one leaves the
    /// word, guarded at 0, and stands. A finished one's arm is `num_buildings`,
    /// which [`Sim::leader_counts_building`] reads off the city.
    pub(super) fn city_close_takes(&mut self, b: usize) {
        let bd = &self.buildings[b];
        let (who, live) = (bd.owner, bd.alive && !bd.active);
        let Some(rec) = bd.ty.filter(|_| live) else {
            return;
        };
        if self.tables.build_types[rec].has(NO_CITY) || self.num_sites_of(who, rec) == 0 {
            return;
        }
        *self.cities.sites_taken.entry((who, rec)).or_insert(0) += 1;
    }

    /// A site of the record has left the live ones: closed, finished or made
    /// another type. The word's own guarded decrement.
    pub(crate) fn site_left(&mut self, who: Player, rec: Option<usize>) {
        let Some(key) = rec.map(|r| (who, r)) else {
            return;
        };
        let Some(&taken) = self.cities.sites_taken.get(&key) else {
            return;
        };
        match taken.min(self.live_sites_of(who, key.1)) {
            0 => self.cities.sites_taken.remove(&key),
            n => self.cities.sites_taken.insert(key, n),
        };
    }

    /// What `TypeData::get_cost@00664090` counts of a building that is no city
    /// and no wonder: `num_buildings + num_queued`, the two words and not the
    /// live buildings, so a site a city's close took out and a finished
    /// building in no city that wants one are in neither.
    ///
    /// An Oil Platform is counted with the leader's Oil Wells and an Oil Well
    /// with its Platforms (`0066598f`..`006659be`: the other type's pair,
    /// `+0x556c`/`+0x5d6c` and `+0x556e`/`+0x5d6e`).
    pub(super) fn ramp_count(&self, who: Player, ty: usize) -> i32 {
        let types = &self.tables.build_types;
        let twin = match types[ty].ident {
            Ident::OilWell => Some(Ident::OilPlatform),
            Ident::OilPlatform => Some(Ident::OilWell),
            _ => None,
        };
        if std::env::var("RON_5708_OLD").is_ok() {
            return (self.buildings.iter())
                .filter(|b| b.alive && b.owner == who)
                .filter(|b| {
                    b.ty.is_some_and(|k| k == ty || Some(types[k].ident) == twin)
                })
                .count() as i32;
        }
        let line = (0..types.len()).filter(|&k| k == ty || Some(types[k].ident) == twin);
        line.map(|k| self.num_buildings_of(who, k) + self.num_sites_of(who, k))
            .sum()
    }
}
