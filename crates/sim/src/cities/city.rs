//! Cities and the building lifecycle — `docs/CITIES.md` §3–§5, §7–§9.
//!
//! A city is a building with a record behind it: who owns it, whose nation it
//! is assimilated to, which buildings belong to it, and the stamps that gate
//! capture and assimilation. This file holds the record, the lifecycle every
//! typed building goes through (placed → started → active → closed), the
//! level-up, the capture test and hand-over, the assimilation tick, the city
//! heal, plunder, and what losing the last city does. The arithmetic it leans
//! on is `build.rs`'s; the placement predicates are `place.rs`'s; the
//! garrison `garrison.rs`'s.

use crate::cities::build::{self, Ident, flags};
use crate::cities::capture_view::{SimCapture, capture_city_steps};
use crate::cities::place::Blocked;
use crate::combat::Obj;
use crate::economy::RESOURCES;
use crate::economy::cost;
use crate::territory;
use crate::world::{Pos, UNITS_PER_TILE, cell, tile};
use crate::{Building, Player, Sim};

/// `TypeIndex` 0x163, `THEPRESIDENT` — what The Senator becomes
/// (`docs/TECH.md`, the government patriot).
const PRESIDENT: i32 = 0x163;

/// The nation, wonder and tech inputs this mechanic reads per player — the
/// `has_tribe_bonus`, `has_wonder` and `has_preq` answers, as inputs until
/// the layers that produce them exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nation {
    /// `leader_flags & 4`: a human player. The 75-frame lost-city grace on
    /// city placement applies to humans only.
    pub human: bool,
    pub lakota: bool,
    pub dutch: bool,
    pub egyptians: bool,
    pub indians: bool,
    pub bantu: bool,
    pub turks: bool,
    pub chinese: bool,
    pub koreans: bool,
    pub russians: bool,
    pub aztecs: bool,
    pub germans: bool,
    pub maya: bool,
    pub romans: bool,
    pub british: bool,
    pub mongols: bool,
    pub nubians: bool,
    pub french: bool,
    pub inca: bool,
    /// The Pyramids, Versailles, the Taj Mahal, the Red Fort, Tikal.
    pub pyramids: bool,
    pub versailles: bool,
    pub taj_mahal: bool,
    pub red_fort: bool,
    pub tikal: bool,
    /// `BUILDINGS_CREATED_FASTER`; `GLOBAL_GOVERNMENT_BONUS`.
    /// `COLONIZE_BONUS` was here too until 2026-09-02 and is not a
    /// nation's at all — it is a technology's prerequisite, and lives in
    /// `Roles::colonize_preq`. **The Tobacco rare left on 2026-09-07**
    /// (item 261): it is not a nation flag at all, nothing ever wrote this
    /// field, and the clock reads [`crate::Sim::has_rare`] now.
    pub created_faster: bool,
    pub global_government: bool,
    /// `disable_building_attrition`.
    pub disable_building_attrition: bool,
    /// Whether the player has a Despot or Spitamenes patriot standing by the
    /// city — the hero cut on a *capture*'s plunder.
    ///
    /// SEAM: nothing writes it; `Cities::capture_city`'s hero search is not
    /// read. A building's death asks [`crate::Sim::hero_near`] instead
    /// ([`crate::Sim::plunder_kill`], `docs/AI.md` §261).
    pub plunder_hero: bool,
}

impl Default for Nation {
    fn default() -> Nation {
        Nation {
            human: true,
            lakota: false,
            dutch: false,
            egyptians: false,
            indians: false,
            bantu: false,
            turks: false,
            chinese: false,
            koreans: false,
            russians: false,
            aztecs: false,
            germans: false,
            maya: false,
            romans: false,
            british: false,
            mongols: false,
            nubians: false,
            french: false,
            inca: false,
            pyramids: false,
            versailles: false,
            taj_mahal: false,
            red_fort: false,
            tikal: false,
            created_faster: false,
            global_government: false,
            disable_building_attrition: false,
            plunder_hero: false,
        }
    }
}

/// `LeaderData::cities_built`, `cities_captured` and `cities_lost`. The
/// lost capital's stamp and timer are `crate::leaders::capital`'s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub built: i32,
    pub captured: i32,
    pub lost: i32,
    /// `leader_flags & 0x400000`: the first capital loss has been plundered.
    pub capital_plundered: bool,
    /// `LeaderData::buildings_built` (`+0x814`): `Build::init@00629740:62`
    /// adds one for a building placed and not restored (`Wall::swap_team`'s
    /// re-creation is not counted), so a cancelled site stays counted.
    /// Nothing else stores it but `Leader::reset_score`'s 0. Read only by
    /// the leaders line (`docs/CHECKSUM.md` §20).
    pub buildings_built: i32,
}

/// A city record — `CityData`, as far as this mechanic reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct City {
    /// `city_flags & 1`.
    pub alive: bool,
    pub owner: Player,
    /// `race`: the nation the city is assimilated to. `None` is the −1 of a
    /// record that has not been founded; `!= Some(owner)` is unassimilated.
    pub race: Option<Player>,
    pub founder: Player,
    /// The city building — the head of the member chain.
    pub building: usize,
    /// The other members, in the order they joined.
    pub members: Vec<usize>,
    pub reg: Option<u16>,
    pub pos: Pos,
    /// `city_flags & 0x10`, `0x4000`, `0x8000`, `0x100`, `0x2`, `0x40`.
    pub capital: bool,
    pub founding_capital: bool,
    pub was_founding_capital: bool,
    pub unassimilated: bool,
    /// `city_flags & 0x2`, the PDB's `CITY_UNDER_ATTACK`: the city heal's
    /// veto. Set with `0x4` and `0x8` by `Object::take_damage` when another
    /// player hits any building of the city, and cleared by the city
    /// building's 200-frame decay once `0x4` has gone (`docs/COMBAT.md`
    /// §69).
    pub no_heal: bool,
    /// `city_flags & 0x4`, `CITY_ATTACKING`: the decay's first stage — the
    /// 200-frame tick that finds it set clears it and leaves `0x2` (§69).
    pub attacking: bool,
    /// `city_flags & 0x8`, `CITY_EVER_ATTACKED`: set with the other two and
    /// cleared by nothing (§69).
    pub ever_attacked: bool,
    pub alarm: bool,
    /// `city_flags & 0x2000`: the army's "no muster spot here" mark —
    /// set when `find_muster_spot`'s ring search finds no cell at an
    /// active, untroubled city of the owner's own, cleared when it does
    /// (`docs/ARMY.md` §13); `find_target` divides the city's score by 20
    /// while it stands (§12).
    pub no_muster: bool,
    /// `was_capital_flags`, a bit per player.
    pub was_capital: u64,
    /// `capture_stamp`, `assimilation_timer`, `attack_stamp` — frames; zero
    /// on founding, the current frame on a transfer.
    pub capture_stamp: i64,
    pub assimilation_timer: i64,
    pub attack_stamp: i64,
    /// `CityData::reduce_stamp` (`+0x1c`): the frame a city building last
    /// took a hit at its hit-point ceiling from another player's object —
    /// `Object::do_damage@0064a480`'s tail, the one writer (`docs/AI.md`
    /// §142). Zero until then — and the frame on a transfer, which
    /// `City::init@00737050` stamps with the other four (item 2106).
    pub reduce_stamp: i64,
    /// `CityData::raid_stamp` (`+0x18`): stamped with the frame by
    /// `City::init` on a transfer and by `City::capture@00736c40` (item
    /// 2106). `Leader::raid`'s own stamp is not carried — a raided city
    /// reads zero here until it changes hands.
    pub raid_stamp: i64,
    /// `CityData::scouted` (`+0x4c`), a leader's walked-whole bit (`docs/SCOUT.md` §13 item 8).
    pub scouted: u16,
    pub capture_strength: i32,
    /// `CityData::pop` (+0x5d): 1 at init, copied on capture, not the pop
    /// value (`get_pop_value` is computed from the level) and not touched by
    /// a level-up.
    pub pop: i32,
    /// This city's entry in [`Sim::sources`], while it projects territory.
    pub source: Option<usize>,
    /// `trade_val` (+0x52): what the trade routes ending here add to the
    /// owner's **wealth** rate, in sixteenths.
    /// `City::compute_trade@00739640` is its only writer
    /// (`docs/CARAVAN.md` §7.2).
    pub trade_val: i32,
    /// `traded_with[8]` (+0x2c): a bit per partner city, per leader — the
    /// mark that stops `City::new_caravan`'s one-off being paid twice
    /// (`docs/CARAVAN.md` §7.3).
    pub traded_with: [u32; 8],
}

/// Why a placement order was refused — `Group::action_build`'s three gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceFail {
    Blocked(Blocked),
    CityLimit,
    Cost,
}

/// What a unit counts for in a capture — `UnitData::get_capture_value`: a
/// decoy or siege type counts nothing; anything else at least one.
pub const fn capture_value(siege: bool, squad: i32, figures: i32) -> i32 {
    if siege {
        return 0;
    }
    let v = if squad < figures { squad } else { figures };
    if v < 1 { 1 } else { v }
}

/// `ObjectData::health_level`: 0 at ≥ 90 %, 1 ≥ 75 %, 2 ≥ 50 %, 3 ≥ 25 %,
/// 4 ≥ 10 %, 5 ≥ 1 hit, 6 none left.
pub const fn health_level(hits: i32, damage: i32) -> i32 {
    let mut left = hits - damage;
    if left < 0 {
        left = 0;
    }
    if left > hits {
        left = hits;
    }
    if left >= hits * 90 / 100 {
        0
    } else if left >= hits * 75 / 100 {
        1
    } else if left >= hits * 50 / 100 {
        2
    } else if left >= hits * 25 / 100 {
        3
    } else if left >= hits * 10 / 100 {
        4
    } else if left >= 1 {
        5
    } else {
        6
    }
}

/// `LeaderData::get_radius` without the sim: the level's radius in tiles.
pub const fn radius_for_level(t: &crate::Tuning, level: i32, indians: bool) -> i32 {
    let mut r = t.city_center_radius + (level - 1) * t.city_center_pop_radius;
    if indians {
        r += t.indians_city_radius;
    }
    if r > 64 { 64 } else { r }
}

/// `CityData::get_pop_value`: 1, 3, 5 by level.
pub const fn pop_value(level: i32) -> i32 {
    match level {
        2 => 3,
        3 => 5,
        _ => 1,
    }
} // twin of CityData::get_pop_value

/// How close a builder must stand: its tile within one tile of the
/// footprint (on it counts too, since movement here does not path around
/// buildings) — `docs/CITIES.md` §11.
/// `CityData::can_upgrade@007383c0`'s count: the distinct completed
/// building kinds a city needs before it may become `next` — none for a
/// `VILLAGE` (0x19e, answered 1 without asking), `CITY_BUILDINGS + 1` for a
/// `TOWN` (0x19f), `METRO_BUILDINGS + 1` for anything else; the original
/// then asks `enough_kinds` of the count (item 2072).
#[must_use]
pub(crate) const fn upgrade_kinds(tuning: &crate::Tuning, next: Ident) -> Option<i32> {
    match next {
        Ident::Village => None,
        Ident::Town => Some(tuning.city_buildings + 1),
        _ => Some(tuning.metro_buildings + 1),
    }
}

/// `CityData::num_kinds_needed@00736640`: the kinds a city of type `ty` needs for its next level — 0 for a
/// `METROPOLIS` (0x1a0) or `FORBIDDENCITY` (0x213), at the top; otherwise the next level is `TOWN` (0x19f) from
/// a `VILLAGE` (0x19e) and `METROPOLIS` from anything else, 0 when `type_avail(next)` says the leader may not have it, and
/// [`upgrade_kinds`]' count when it may. Item 2112's sweep holds the order: the type test before the ask.
#[must_use]
pub fn kinds_needed_by(
    tuning: &crate::Tuning,
    ty: i32,
    type_avail: impl FnOnce(i32) -> bool,
) -> i32 {
    if ty == 0x1a0 || ty == 0x213 {
        return 0;
    }
    let (next, ident) = if ty == 0x19e {
        (0x19f, Ident::Town)
    } else {
        (0x1a0, Ident::Metropolis)
    };
    if !type_avail(next) {
        return 0;
    }
    upgrade_kinds(tuning, ident).unwrap_or(0)
}

impl Sim {
    // ------------------------------------------------------------------
    // Small accessors
    // ------------------------------------------------------------------

    /// The ident of a building's type, `Other` for the bare object.
    pub fn building_ident(&self, b: usize) -> Ident {
        self.buildings[b]
            .ty
            .map_or(Ident::Other, |t| self.tables.build_types[t].ident)
    }

    pub(crate) fn building_is(&self, b: usize, ident: Ident) -> bool {
        self.buildings[b]
            .ty
            .is_some_and(|t| build::is(&self.tables.build_types, t, ident))
    }

    /// Whether a building is a city — `flags & 0x20`.
    pub fn building_is_city(&self, b: usize) -> bool {
        self.building_is(b, Ident::Village)
    } // twin of WallData::can_capture

    /// `LeaderData::get_radius(who, type)`: in tiles, capped at 64.
    pub fn city_radius(&self, who: Player, ty: Option<usize>) -> i32 {
        let level = ty.map_or(1, |t| build::city_level(&self.tables.build_types, t).max(1));
        radius_for_level(
            &self.tables.tuning,
            level,
            self.cities.nation[who as usize].indians,
        )
    }

    /// `CityData::get_level`.
    pub fn city_level_of(&self, c: usize) -> i32 {
        self.buildings[self.cities.cities[c].building]
            .ty
            .map_or(1, |t| build::city_level(&self.tables.build_types, t).max(1))
    } // twin of CityData::get_level

    /// The city's radius, `CityData::get_radius`.
    pub fn radius_of(&self, c: usize) -> i32 {
        let city = &self.cities.cities[c];
        self.city_radius(city.owner, self.buildings[city.building].ty)
    } // twin of CityData::get_radius

    /// `CityData::count_buildings(t, exact = 0, active_only)`: members,
    /// including the city building, whose type `is(t, 0)`.
    pub fn count_buildings(&self, c: usize, ident: Ident, active_only: bool) -> i32 {
        let city = &self.cities.cities[c];
        count_typed(
            std::iter::once(city.building).chain(city.members.iter().copied()),
            |b| self.buildings[b].alive,
            active_only.then_some(|b: usize| self.buildings[b].active),
            |b| self.building_is(b, ident),
        )
    }

    /// `CityData::num_buildings`: alive, active members — the city building
    /// counts itself.
    pub fn num_buildings(&self, c: usize) -> i32 {
        let city = &self.cities.cities[c];
        live_members(
            std::iter::once(city.building).chain(city.members.iter().copied()),
            |b| self.buildings[b].alive && self.buildings[b].active,
        )
    }

    /// `CityData::num_wonders@007382b0(exclude_city)`: wonders on the chain,
    /// **finished or not**, never the Red Fort, and not the city building
    /// itself when asked. The test is `BuildData::is_wonder` (Build vslot
    /// `+0x2c`), a type range, and nothing reads `is_active`: a wonder site
    /// counts from the frame it joins the city (`docs/AI.md` §70). That is
    /// why `Wall::do_construct`'s bound is `<= 1 + egyptians` — the site
    /// counts itself — and `blocked_location`'s is `> egyptians`.
    pub fn num_wonders(&self, c: usize, exclude_city: bool) -> i32 {
        let city = &self.cities.cities[c];
        count_wonders(
            std::iter::once(city.building).chain(city.members.iter().copied()),
            |b| {
                let bd = &self.buildings[b];
                bd.alive && bd.ty.is_some_and(|t| self.tables.build_types[t].wonder)
            },
            |b| self.building_is(b, Ident::RedFort),
            |b| exclude_city && self.building_is_city(b),
        )
    }

    /// `CityData::get_farm_limit`.
    pub fn farm_limit(&self, c: usize) -> i32 {
        let n = &self.cities.nation[self.cities.cities[c].owner as usize];
        let base = if n.egyptians {
            self.tables.tuning.egyptian_farms_per_city_base
        } else {
            self.tables.tuning.farms_per_city_base
        };
        farm_limit_by(
            self.city_level_of(c),
            base,
            self.tables.tuning.farms_per_city_level,
        )
    } // twin of CityData::get_farm_limit

    /// Whether the city holds an active building of a kind — the
    /// `city_flags` bits `0x80`/`0x200`/`0x400`/`0x800`, derived.
    pub fn city_has(&self, c: usize, ident: Ident) -> bool {
        self.count_buildings(c, ident, true) > 0
    }

    /// `BuildData::is_unassimilated`: in a city whose race is not the owner,
    /// and either the city itself or a type that needs a city.
    pub fn building_unassimilated(&self, b: usize) -> bool {
        let bd = &self.buildings[b];
        let Some(c) = bd.city else {
            return false;
        };
        let city = &self.cities.cities[c];
        city.alive
            && city.race != Some(bd.owner)
            && (self.building_is_city(b)
                || bd
                    .ty
                    .is_some_and(|t| !self.tables.build_types[t].has(flags::NO_CITY)))
    } // twin of BuildData::is_unassimilated

    /// `CityData::is_unassimilated`.
    pub fn city_unassimilated(&self, c: usize) -> bool {
        let city = &self.cities.cities[c];
        city.race != Some(city.owner)
    } // twin of CityData::is_unassimilated

    // ------------------------------------------------------------------
    // The record
    // ------------------------------------------------------------------

    /// `Cities::init_city` → `City::init`: a record for a city building.
    pub(crate) fn init_city(
        &mut self,
        who: Player,
        b: usize,
        transfer: bool,
        capital: bool,
    ) -> usize {
        let pos = self.buildings[b].pos;
        let stamp = if transfer { self.frame } else { 0 };
        let reg = self.world.region_of(pos.cell());
        let city = City {
            alive: true,
            owner: who,
            race: None,
            founder: who,
            building: b,
            members: Vec::new(),
            reg,
            pos,
            capital,
            founding_capital: capital,
            was_founding_capital: false,
            unassimilated: false,
            no_heal: false,
            attacking: false,
            ever_attacked: false,
            alarm: false,
            no_muster: false,
            was_capital: 0,
            capture_stamp: stamp,
            assimilation_timer: stamp,
            attack_stamp: stamp,
            reduce_stamp: stamp,
            raid_stamp: stamp,
            scouted: 0,
            capture_strength: 0,
            pop: 0,
            source: None,
            trade_val: 0,
            traded_with: [0; 8],
        };
        // `Cities::init_city@007352c0` reuses the **owner's** first dead slot
        // — each leader has a list of its own in the original — and a dead
        // record keeps its owner, so the first dead record of `who`'s is the
        // same position in `who`'s sequence (twenty-fourth pass, group 20;
        // A5 #11). Another leader's dead slot is not taken.
        let c = match self
            .cities
            .cities
            .iter()
            .position(|c| !c.alive && c.owner == who)
        {
            Some(i) => {
                self.cities.cities[i] = city;
                i
            }
            None => {
                self.cities.cities.push(city);
                self.cities.cities.len() - 1
            }
        };
        self.cities.cities[c].pop = 1;
        // `City::init@00737050:104` zeroes the enhancer bytes (item 4875,
        // `docs/CITIES.md` §7.4); a start from a packet reads the live levels.
        if self.in_play {
            let e = &mut self.cities.enhancers;
            e.resize(e.len().max(c + 1), None);
            e[c] = Some([0; 3]);
        }
        self.sync_has_city(self.cities.cities[c].owner);
        self.buildings[b].city = Some(c);
        // **The AI half of the record, as `City::init` leaves it** (item
        // 2106): `free`, `busy`, `gatherers`, `peasant_dist`, `in_port`,
        // `bordering`, `ocean_filled`, `dock_tile`, `space` and `ter`
        // zeroed, and `*(this + 0x61) = 0x01090000` — `plundered` and
        // `ocean` 0, **`land` 9 and `filled` 1** — until the owner's next
        // sweep walks the circle. A reused slot kept the dead city's
        // picture here, and a captured city read 0/0 where Great Sahara's
        // Napata `1/2086` reads 9/1 on its capture frame.
        let rec = &mut self.ai.ai[who as usize].city_ai;
        if rec.len() <= c {
            rec.resize(c + 1, crate::ai::CityAi::default());
        }
        rec[c] = crate::ai::CityAi {
            land: 9,
            filled: 1,
            ..crate::ai::CityAi::default()
        };
        // `LeaderData::home_reg`: the capital's region, which the AI's
        // sweep reads (`docs/AI.md` §2.3 step 15) and nothing else wrote.
        if capital && let Some(r) = reg {
            self.ai.ai[who as usize].census.home_reg = i32::from(r);
        }
        // **`reg_cities[reg]` + 1** (`City::init@00737050`, beside `reg_pop`'s
        // add, on the city building's cell region below `0x40`): the count is
        // the city lifecycle's as well as the census sweep's recount, so a
        // city stands in its region's count on the frame it is made (item
        // 1106: East Indies' `1/2017` on tick 5517, and the AI citizen that
        // built it does not take the region for an empty one on 5518).
        self.bump_reg_cities(who, reg, 1);
        self.fix_world_vals(c);
        c
    }

    /// `LeaderData::reg_cities` (`+0x125e`) by one city: `City::init`'s
    /// `+1`, `City::close`'s `−1`, on the leader's own array from the
    /// setup's first city: a census its first sweep has not sized is sized
    /// here (item 4340: run1578's setup `check_all`, `reg_cities[1]` 1).
    fn bump_reg_cities(&mut self, who: Player, reg: Option<u16>, by: i32) {
        let (regions, players) = (self.world.region_count(), self.territory.players.len());
        if let Some(r) = reg.filter(|&r| r < 0x40).map(usize::from)
            && let Some(a) = self.ai.ai.get_mut(who as usize)
        {
            if a.census.reg_cities.len() <= r {
                a.census.resize(regions, players);
            }
            if let Some(n) = a.census.reg_cities.get_mut(r) {
                *n += by;
            }
        }
    }

    /// `City::fix_world_vals@00735aa0`, the last thing `City::init` does,
    /// on every city it records — a founding and a capture alike
    /// (`docs/AI.md` §67). The site value byte `WData.val` of every cell
    /// in the circle round the centre is **quartered** out to ring `k`
    /// and **halved** on the three rings beyond it, where `k` is the
    /// city's radius in tiles, capped at 64, plus three, over four (the
    /// circle's `radius[r]` counts rings `0..=r`) — so a spiral
    /// or a site score read after a city stands sees the map maker's value
    /// worn down round it, and a second city on the same ground wears it
    /// down again. `City::close` gives nothing back.
    fn fix_world_vals(&mut self, c: usize) {
        let centre = self.cities.cities[c].pos.cell();
        let r = self.radius_of(c);
        let circle = crate::ai::ai_place::circle();
        wear_site_vals(
            &mut self.world,
            centre,
            r,
            &circle.radius,
            &circle.x,
            &circle.y,
        );
    }

    /// `City::close`: the record dies; members re-home.
    fn close_city(&mut self, c: usize, captor: Option<Player>) {
        let owner = self.cities.cities[c].owner;
        let building = self.cities.cities[c].building;
        self.armies_city_closed(c, building);
        let was_capital = self.cities.cities[c].capital;
        // `:89`: `race` (`+0x5f`) is `who` (`+0x5e`), a city assimilated to
        // its owner; a taken one is not until it assimilates.
        let own = self.cities.cities[c].race == Some(owner);
        // `City::close@00737550`'s `reg_cities[reg] − 1`, the region of the
        // city building's cell as `City::init` counted it.
        let reg = self.world.region_of(self.buildings[building].pos.cell());
        self.bump_reg_cities(owner, reg, -1);
        self.cities.cities[c].alive = false;
        self.sync_has_city(owner);
        self.cities.lost_city_stamp[owner as usize] = Some(self.frame);
        self.remove_source_of_city(c);
        // **`lost_a_city` runs before the member walk** (item 5232,
        // `docs/RECGAME.md` §111): `City::close@00737550` clears the alive
        // bit (`:87`), calls `Leader::lost_a_city` (`:88`), and only then
        // walks the member chain writing each member's `+0x72` −1 (`:97`).
        // A defeat that call reaches closes the loser's buildings while they
        // still hold this city, so each close's ring arm ("otherwise, and in
        // a city", `docs/ROADS.md` §3) takes its widened ring away (row 103's
        // 15424: who 7's fall strips 14 cells' `ROAD` in theirs). The walk
        // below re-homes what the defeat left attached.
        self.lost_a_city(owner, was_capital, own, captor);
        let members = std::mem::take(&mut self.cities.cities[c].members);
        for m in members {
            self.buildings[m].city = None;
            if self.buildings[m].alive && !self.building_is_city(m) {
                self.find_city(m);
            }
        }
        self.close_city_caravans(c);
        self.sync_pop_cities();
        self.sync_territory();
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
    /// SEAM: the Global Government arm ahead of them (type 1 at once under
    /// `ELIMINATION` 1, a holder of `GLOBAL_GOVERNMENT_BONUS` on the captor's
    /// side) is not built, and `leader_flags2 & 1`, which keeps a leader with
    /// no city in, is the scenario loader's alone.
    pub(crate) fn lost_a_city(
        &mut self,
        who: Player,
        was_capital: bool,
        own: bool,
        captor: Option<Player>,
    ) {
        use crate::leaders::endgame::{
            DEFEAT_CONQUEST, DEFEAT_SUDDEN_DEATH, DEFEAT_SUDDEN_DEATH_CAPITAL,
        };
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
            self.defeat(who, ty, captor);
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
            self.defeat(who, crate::leaders::endgame::DEFEAT_CONQUEST, None);
        }
    }

    /// `Leader::defeat(type, by, 0)@006ecb00` → `defeat_by@006d1c80`: the
    /// captor stamp ([`Sim::defeat_by_stamp`], §10.2) and, when it stamped with
    /// a captor under any elimination but 3, the captor arm (cities to the
    /// captor or a live allied founder, then the building walk: a fort, a
    /// Tower, a Lookout and a city centre stand, a trainer in the captor's
    /// cities is handed over, the rest die) — **all ahead of the defeated
    /// guard** (item 4867, `docs/LEADERS.md` §10.3). So the last city's
    /// capture re-enters through `lost_a_city` and its `defeat(0)` writes the
    /// type and the tail; the outer call then returns at the guard. SEAM: a
    /// captor that is the loser takes none.
    pub fn defeat(&mut self, who: Player, ty: i32, by: Option<Player>) {
        let fresh = self.defeat_by_stamp(who, by);
        let by = by.filter(|&b| fresh && b != who && self.ai.lobby.elimination != 3);
        self.defeat_captor_arm(who, by);
        if self.leaders.defeated[who as usize] {
            return;
        }
        self.leaders.defeated[who as usize] = true;
        self.note_defeat_type(who, ty);
        self.armies_leader_defeated(who);
        self.defeat_clean_queues(who);
        // The unit walk: planes die, the rest lose their orders, and every
        // live unit its AI bit (item 5242, `docs/RECGAME.md` §121).
        self.defeat_unit_walk(who);
        // `Leader::defeat@006ecb00`'s tail: `Game::check_victory` while
        // `semaphore[0] & 0x40` is clear (`docs/LEADERS.md` §10.2).
        self.check_victory();
    }

    // ------------------------------------------------------------------
    // Membership
    // ------------------------------------------------------------------

    /// `Build::find_city`: a non-city building joins its owner's nearest
    /// covering city, through `get_town`.
    ///
    /// The steps are [`find_city_steps`]'s, swept against the original
    /// (`sweep::build_find_city`). The port's town index *is* a city index,
    /// so the original's `objects[who][r]->slot 0xac ->city` is the identity
    /// here, and a building with no type asks no town.
    pub fn find_city(&mut self, b: usize) -> Option<usize> {
        let centre = self
            .building_is_city(b)
            .then(|| self.buildings[b].city.map_or(-1, |c| c as i32));
        let in_city = self.buildings[b].city.is_some();
        let r = find_city_steps(
            self,
            centre,
            in_city,
            |s| s.remove_from_city(b),
            |s| {
                let bd = &s.buildings[b];
                let (who, pos) = (bd.owner, bd.pos);
                bd.ty
                    .and_then(|ty| s.get_town(who, ty, pos))
                    .map_or(-1, |c| c as i32)
            },
            |_, r| r,
            |s, c| s.add_to_city(b, c as usize),
        );
        usize::try_from(r).ok()
    }

    /// `Build::add_to_city`.
    pub fn add_to_city(&mut self, b: usize, c: usize) {
        self.buildings[b].city = Some(c);
        if self.building_is_city(b) {
            return;
        }
        if !self.cities.cities[c].members.contains(&b) {
            self.cities.cities[c].members.push(b);
        }
        if self.buildings[b].active && self.building_is(b, Ident::Temple) {
            self.sync_territory();
        }
    }

    /// `Build::remove_from_city@00622030`.
    ///
    /// The whole body sits under one gate — `(flags & 0x20) == 0 && city >=
    /// 0`, a city centre and an unattached building do nothing — and both
    /// callers here already hold it, so it is the caller's.
    ///
    /// **`City::regen_roads` is called from here too** (`crate::movement::roads` §1),
    /// and it is the writer Great Lakes 10230 reaches: the building is
    /// unlinked from the `city_down` chain *first*, so what gets flagged is
    /// the city's **remaining** buildings, and each of them then replans on
    /// its own `(frame + o) % 16` slot over the sixteen frames that follow.
    /// The original clears `city` after the call rather than before; the
    /// order is immaterial because the flag goes on the survivors either
    /// way, and taking it first is what keeps the borrow local here.
    pub fn remove_from_city(&mut self, b: usize) {
        if let Some(c) = self.buildings[b].city.take() {
            self.cities.cities[c].members.retain(|&m| m != b);
            if self.buildings[b].active && self.building_is(b, Ident::Temple) {
                self.sync_territory();
            }
            self.city_regen_roads(c);
        }
    }

    /// `City::find_buildings@007384c0`: the radius sweep — own city-bound
    /// buildings inside the radius join; foreign ones that need a city are
    /// converted. Ends in `check_upgrade`. The steps are
    /// [`find_buildings_steps`], run over the live state.
    pub fn find_buildings(&mut self, c: usize) {
        let (who, pos) = (self.cities.cities[c].owner, self.cities.cities[c].pos);
        let mut order: Vec<usize> = (0..self.buildings.len()).collect();
        order.sort_by_key(|&b| (self.buildings[b].owner, self.buildings[b].index));
        find_buildings_steps(&mut SimFind {
            sim: self,
            c,
            who,
            ct: pos.tile(),
            order,
            k: usize::MAX,
            at: usize::MAX,
            swapped: None,
        });
    }

    /// `Leader::gain_tech@006dcb60:1324–1356`, the Civic library level's
    /// arm: every live city of `who`, in slot order, is re-masked
    /// (`Wall::mask_city` at `CityData::get_radius`) and then swept by
    /// [`Sim::find_buildings`]. The gate is the gained type's
    /// `is_epoch_type` (vslot `+0x38`) and `TechTypeData +0x14 == 1`, the
    /// line the same function reads as `0` for Military's `calc_pop_cap`
    /// and `3` for Science's library re-price.
    ///
    /// The radius itself does not read the Civic level
    /// (`LeaderData::get_radius@006db790` is the city's level and the
    /// Indian bonus), so what the arm buys is the **sweep**: placement's
    /// `get_town` wants every footprint tile inside the city mask, and
    /// `find_buildings` only the centre tile within the radius. A building
    /// that straddled the mask's edge when it was placed stands cityless
    /// until a sweep runs, and a Civic level is the sweep a settled
    /// leader meets most. Great Lakes' who=1 Barracks and Stable stood
    /// so from their placing until block 8734, when a Civic level swept
    /// both into Norwich — and a trade route's worth is that chain's
    /// length (`docs/AI.md` §63).
    pub(crate) fn civic_epoch_sweep(&mut self, who: Player) {
        for c in self.cities_of(who) {
            self.mask_city(c, true);
            self.find_buildings(c);
        }
    }

    /// `CityData::enough_kinds(n)`: at least `n` distinct completed building
    /// types on the chain, the city itself first.
    pub fn enough_kinds(&self, c: usize, n: i32) -> bool {
        self.kinds_on_chain(c, n.min(24)).1
    }

    /// `CityData::num_kinds`: the same count, unbounded.
    pub fn num_kinds(&self, c: usize) -> i32 {
        self.kinds_on_chain(c, i32::MAX).0
    }

    fn kinds_on_chain(&self, c: usize, cap: i32) -> (i32, bool) {
        let city = &self.cities.cities[c];
        distinct_kinds(
            std::iter::once(city.building).chain(city.members.iter().copied()),
            |b| self.buildings[b].alive && self.buildings[b].active,
            |b| self.buildings[b].ty,
            cap,
        )
    }

    /// `CityData::ready_to_upgrade`: not at the top, the next level
    /// available to the owner, and enough kinds.
    pub fn ready_to_upgrade(&self, c: usize) -> Option<usize> {
        let city = &self.cities.cities[c];
        let t = self.buildings[city.building].ty?;
        let next = build::upgrades_to(&self.tables.build_types, t)?;
        if let Some(id) = self.tables.build_types[next].tree
            && self.type_avail(city.owner, id) != crate::tech::AVAILABLE
        {
            return None;
        }
        match upgrade_kinds(&self.tables.tuning, self.tables.build_types[next].ident) {
            Some(needed) => self.enough_kinds(c, needed).then_some(next),
            None => Some(next),
        }
    } // twin of CityData::can_upgrade

    /// `City::check_upgrade`: the automatic level-up, [`check_upgrade_steps`]
    /// over this simulation.
    pub fn check_upgrade(&mut self, c: usize) {
        check_upgrade_steps(&mut SimUpgrade {
            sim: self,
            c,
            next: None,
            set: 0,
        });
    }

    /// `Wall::set_type@00640da0`: the building becomes another type of the
    /// same lineage; its damage is kept. Its hits are not re-rated here —
    /// neither `SubObject::set_type@00662450` nor `Wall::increment_stats`
    /// calls `update_hits`; the new figure arrives through the caller's
    /// wall-stats flag on the next `calc_wall_stats` (item 3336: run967g's
    /// who=1 cities on block 20036, ours 12000 a frame early).
    pub(crate) fn set_type(&mut self, b: usize, ty: usize) {
        self.mil_trainer_set_type(b, ty);
        self.buildings[b].combat = Some(self.tables.build_types[ty].combat.unwrap_or_default());
    }

    // ------------------------------------------------------------------
    // Territory and the population cap
    // ------------------------------------------------------------------

    /// The territory sources the cities and forts project, rebuilt from the
    /// records — a border fix (`Regions::fix_all_borders@0067f7d0`). The
    /// owners the new sources claim are computed here and reach the map at
    /// the daemon's pace, 256 cells a frame ([`crate::territory::border_pass`], item
    /// 1106); [`Sim::settle_borders`] is setup's wholesale pass.
    pub fn sync_territory(&mut self) {
        self.fix_borders();
        if !self.in_play && !self.cities.walks_setup {
            self.analyze_player_regions();
        }
        let before = self.world.owners();
        // `World::compute_reg_territory` rebuilds its whole per-player table
        // at the top of every region pass (`006b0bb0` lines 125–260) rather
        // than caching it, so the Civic level a leader holds *now* is what
        // its cities project. This crate cached the table at `add_player`
        // and never rewrote it, which cost the AI its `CIVIC_UPGRADE_TERR`
        // step for the whole of a game (item 113).
        for w in 0..self.territory.players.len() {
            self.territory.borders[w] = self.player_borders(w as Player);
        }
        // Drop every source a city or fort owns, keep the ones tests put in
        // by hand, then add the live ones back.
        let mut owned: Vec<usize> = self
            .cities
            .cities
            .iter()
            .filter_map(|c| c.source)
            .chain(self.buildings.iter().filter_map(|b| b.fort_source))
            .collect();
        owned.sort_unstable();
        owned.dedup();
        for i in owned.into_iter().rev() {
            self.territory.sources.remove(i);
        }
        for c in &mut self.cities.cities {
            c.source = None;
        }
        for b in &mut self.buildings {
            b.fort_source = None;
        }
        for c in 0..self.cities.cities.len() {
            if !self.cities.cities[c].alive {
                continue;
            }
            let city = &self.cities.cities[c];
            let owner = city.owner;
            let level = (self.city_level_of(c) - 1).clamp(0, 2) as usize;
            let src = territory::city_source_by_race(
                &self.tables.tuning,
                owner,
                &self.territory.borders,
                city.race,
                &territory::City {
                    pos: city.pos,
                    level,
                    // `compute_reg_territory:445`–`:464`: the capital bonus is
                    // `city_flags & 0x4000` — the **founding** capital — or a
                    // Forbidden City (`is(0x213)`), never `0x10` alone: the
                    // Persians' second capital and a Senate's both set `0x10`
                    // and nothing else (`Build::activate:274`, `:518`).
                    capital: city.founding_capital
                        || self.building_is(city.building, Ident::ForbiddenCity),
                    temple: self.city_has(c, Ident::Temple),
                    owner_agrees: true,
                },
            );
            self.territory.sources.push(src);
            self.cities.cities[c].source = Some(self.territory.sources.len() - 1);
        }
        for b in 0..self.buildings.len() {
            let bd = &self.buildings[b];
            if !bd.alive
                || !bd.active
                || !bd
                    .ty
                    .is_some_and(|t| build::is_fort(&self.tables.build_types, t))
            {
                continue;
            }
            let src = territory::fort_source(
                &self.tables.tuning,
                bd.owner,
                &self.territory.borders[bd.owner as usize],
                &territory::Fort {
                    pos: bd.pos,
                    red_fort: self.building_ident(b) == Ident::RedFort,
                },
            );
            self.territory.sources.push(src);
            self.buildings[b].fort_source = Some(self.territory.sources.len() - 1);
        }
        self.recompute_territory();
        self.start_border_pass(before);
    }

    /// **`World::analyze_map@006b58b0`'s player-region arm** (item 3963,
    /// `docs/AI.md` §407): every land region in which some active leader
    /// has a city (`LeaderData::reg_cities[r] != 0`, `leaders[p] & 1`)
    /// takes [`crate::world::REGION_PLAYER`], the bit
    /// `compute_reg_territory:114` reads to give the region the style's
    /// player territory limits rather than its colonized ones. The
    /// original runs it once, in `Setup::build_game` just before the
    /// setup's `compute_all_territory` (`:881`), after every `build_empire`;
    /// here a dump-built world's setup fixes run it (the bit only grows);
    /// the walked setup's do not (item 4534, `docs/RECGAME.md` §12.6).
    /// The whole function, tallies, bit `8` and sea class with it, is
    /// [`Sim::analyze_map`] (item 4147), which the composed chain's setup
    /// runs once at its step; this arm alone serves a world built from a
    /// dump, whose sea class the harness takes from the dump
    /// ([`crate::world::World::sea_map`]).
    fn analyze_player_regions(&mut self) {
        let players = self.territory.players.len();
        let lands: Vec<u16> = self
            .world
            .regions()
            .filter(|&(_, t)| t == crate::world::Terrain::Land)
            .map(|(r, _)| r)
            .collect();
        for r in lands {
            if (0..players).any(|p| self.leader_reg_cities(p as Player, r) != 0) {
                self.world.or_region_flags(r, crate::world::REGION_PLAYER);
            }
        }
    }

    /// `Region::fix_borders@00680f60` (and `Regions::fix_all_borders`,
    /// the same loop): every region's resume index (`Region::borders`,
    /// `+0x2c`) goes to 0. Its one effect this crate keeps beyond the
    /// wholesale recompute is the **zero of `reg_known_rares`**:
    /// `GameDaemon::check_borders@00732060` runs every frame and calls
    /// `World::compute_reg_territory@006b0bb0` on each unfinished region,
    /// and that call, when the region's index is 0, zeroes `reg_terr[r]`
    /// and `reg_known_rares[r]` for every live leader **before** its
    /// 256-cell budget test (`:76–105`). So the first `check_borders`
    /// after a fix zeroes the whole array, and only the census's step 9
    /// counts it again. A `calc_gather` recompute in between sums 0 into
    /// `known_rares`, and `create_units`' Merchant arm reads that sum
    /// (`docs/AI.md` §76). `reg_terr`'s zero is the transient this crate
    /// does not model (parked 568): the cells themselves reach the map at the
    /// pass's pace since item 1106 ([`crate::territory::border_pass`]), and `reg_terr`
    /// is read off them.
    ///
    /// Every [`Sim::sync_territory`] is a fix: its call sites are the
    /// original's (`Build::activate`, `Build::finished`, `Build::close`,
    /// `City::check_upgrade`, `City::assimilate`, `gain_tech`'s Civic arm,
    /// `calc_gather`'s rare arm). The fix only raises
    /// [`Sim::borders_fixed`]; the zero is [`Sim::check_borders`]', at the
    /// daemon's point in the tick. A fix raised by an object therefore
    /// zeroes on the next frame, after that frame's `calc_gather` and
    /// census, and East Indies' run227 shows it there: the original's
    /// `reg_known_rares[7]` and `[11]` go to 0 on block 16529, one after
    /// the fix's own.
    ///
    /// **A fix made before the first frame marks nothing** (item 3170,
    /// `docs/AI.md` §250). Setup's fixes — the starting buildings'
    /// `Build::activate` — are each followed by
    /// `World::compute_all_territory@006b5700`, from
    /// `Setup::build_cities@005ab910` and twice more at the end of
    /// `Setup::build_game@005ac190`, which runs every region's
    /// `compute_reg_territory(r, 1)` to completion and leaves no region
    /// with `borders < size`. Frame 0's `check_borders` therefore zeroes
    /// nothing, and frame 0's census count stands: run923's who=1 holds
    /// `reg_known_rares[1] = 1` (the Silk at (40320, 14208)) from block 1.
    pub(crate) fn fix_borders(&mut self) {
        if !self.in_play {
            return;
        }
        self.territory.borders_fixed = true;
    } // twin of Regions::fix_all_borders

    /// `GameDaemon::check_borders@00732060`'s one modelled effect: after
    /// a fix, every leader's `reg_known_rares` is zeroed. The original
    /// zeroes a region again on every frame its pass has not yet reached
    /// under the 256-cell budget; this crate zeroes once (§76.5).
    pub(crate) fn check_borders(&mut self) {
        if self.territory.borders_fixed {
            self.territory.borders_fixed = false;
            for a in &mut self.ai.ai {
                a.census.reg_known_rares.iter_mut().for_each(|s| *s = 0);
            }
        }
        self.advance_border_pass();
    }

    fn remove_source_of_city(&mut self, c: usize) {
        // Rebuilt wholesale by `sync_territory`; nothing to do here beyond
        // marking, which the `alive` flag already does.
        let _ = c;
    }

    /// `Leader::calc_pop_cap`'s city term: every live city's level into the
    /// owner's [`cost::PopBonuses::cities`] — and, on the same walk,
    /// [`Sim::sync_leader_pop`], because the original updates the two
    /// together.
    pub fn sync_pop_cities(&mut self) {
        for m in &mut self.roster.muster {
            m.bonuses.cities.clear();
        }
        for c in 0..self.cities.cities.len() {
            if !self.cities.cities[c].alive {
                continue;
            }
            let level = match self.city_level_of(c) {
                2 => cost::CityLevel::Town,
                3 => cost::CityLevel::Metropolis,
                _ => cost::CityLevel::Village,
            };
            let owner = self.cities.cities[c].owner as usize;
            self.roster.muster[owner].bonuses.cities.push(level);
            // `City::init@00737050` calls its owner's `calc_pop_cap`.
            self.roster.muster[owner].cap_unset = false;
        }
        self.sync_leader_pop();
        self.recompute_pop_caps();
    }

    /// `LeaderData::pop` (`+0x95c`) and `reg_pop` (`+0xe62`), which
    /// `docs/AI.md` §2.3 records as kept by the city lifecycle and which
    /// nothing here wrote — so `create_units`' `base` and `research_techs`'
    /// were identically zero (`docs/AI.md` §27).
    ///
    /// Both are the sum of `CityData::get_pop_value@00738450` over the
    /// leader's live cities: **1** for a Small City, **3** for a Large City
    /// (`TOWN`, `0x19f`) and **5** for a Major City or the Forbidden City
    /// (`0x1a0`, `0x213`) — `2 · city_level − 1`. The original keeps the
    /// running sum incrementally and every writer is that function of one
    /// city (`City::init@00737050`, `City::close@00737550`,
    /// `City::capture@00736c40`, `City::check_upgrade@00738b20` and
    /// `Build::finished@00628490`'s upgrade delta), so a recount over the
    /// live cities is the same number, and every one of those five writers
    /// is a call site of [`Sim::sync_pop_cities`] here.
    ///
    /// `reg_pop` is written only for a region below `0x40`, which is the
    /// original's own bound on the array; a city off the region table
    /// contributes to `pop` and to no region.
    /// A type change none of them saw is [`crate::ai::Census::pop_unwritten`].
    pub(crate) fn sync_leader_pop(&mut self) {
        let regions = self.world.region_count();
        for a in &mut self.ai.ai {
            let c = &mut a.census;
            c.pop = c.pop_unwritten;
            c.reg_pop.clone_from(&c.reg_pop_unwritten);
            c.reg_pop.resize(regions, 0);
        }
        for c in 0..self.cities.cities.len() {
            if !self.cities.cities[c].alive {
                continue;
            }
            let owner = self.cities.cities[c].owner as usize;
            let value = 2 * self.city_level_of(c) - 1;
            // The city building's cell, not `CityData::reg` — the same
            // source step 8's `reg_cities` recount reads, and the one that
            // is already there when a city is stood up from a dump.
            let reg = self
                .world
                .region_of(self.buildings[self.cities.cities[c].building].pos.cell());
            let Some(a) = self.ai.ai.get_mut(owner) else {
                continue;
            };
            a.census.pop += value;
            if let Some(r) = reg
                && r < 0x40
                && let Some(slot) = a.census.reg_pop.get_mut(r as usize)
            {
                *slot += value;
            }
        }
    }

    // ------------------------------------------------------------------
    // Placement and construction
    // ------------------------------------------------------------------

    /// What a building of a type costs a player now — `get_cost` through
    /// `docs/COSTS.md`'s ramp, with the count of this type the player has
    /// placed.
    ///
    /// **A city is ramped by every city of the line** (item 1286):
    /// `TypeData::get_cost@00664090`'s building arm asks the type's vslot
    /// `+0x64` (`is_city`) after the wonder test, and on a city sums
    /// `num_buildings` and `num_queued` over `VILLAGE`, `TOWN` and
    /// `METROPOLIS` — six `movzwl`s at `+0x555e`..`+0x5562` and
    /// `+0x5d5e`..`+0x5d62`, listing `0x66580c`–`0x665837` — where every
    /// other building reads its own type's pair (`0x665966`). A Small City
    /// offered beside two Large Cities is priced as the third city, not the
    /// first Small one.
    pub fn building_price(&self, who: Player, ty: usize) -> [i32; RESOURCES] {
        if self.iroquois_free_senate(who, ty) {
            return [0; RESOURCES];
        }
        let wonder = self.tables.build_types[ty].wonder;
        let is_city = !wonder && build::is_city(&self.tables.build_types, ty);
        let of_type = if wonder {
            self.wonder_ramp_count(who, ty)
        } else if is_city {
            let line = |k: usize| {
                matches!(
                    self.tables.build_types[k].ident,
                    Ident::Village | Ident::Town | Ident::Metropolis
                )
            };
            self.buildings
                .iter()
                .filter(|b| b.alive && b.owner == who && b.ty.is_some_and(line))
                .count() as i32
        } else {
            // An Oil Platform is counted with the leader's Oil Wells and an
            // Oil Well with its Platforms (`get_cost@00664090`,
            // `0066598f`..`006659be`: the other type's `num_buildings +
            // num_queued`, `+0x556c`/`+0x5d6c` and `+0x556e`/`+0x5d6e`).
            let sibling = match self.tables.build_types[ty].ident {
                Ident::OilWell => Some(Ident::OilPlatform),
                Ident::OilPlatform => Some(Ident::OilWell),
                _ => None,
            };
            let n = self
                .buildings
                .iter()
                .filter(|b| {
                    b.alive
                        && b.owner == who
                        && (b.ty == Some(ty)
                            || sibling.is_some_and(|s| {
                                b.ty.is_some_and(|k| self.tables.build_types[k].ident == s)
                            }))
                })
                .count() as i32;
            self.tables.build_types[ty]
                .tree
                .map_or(n, |t| cost::building_family_count(t, n))
        };
        let holdings = &self.economy.holdings[who as usize];
        let (rare_goods, gypsum) = self.rare_goods_discounts(who);
        let (marble, egyptian_wonders) = self.wonder_tail_discounts(who, wonder);
        cost::charges(
            &self.tables.tuning,
            &self.tables.build_types[ty].price,
            cost::Counts {
                of_type,
                of_group: 0,
            },
            &cost::Modifiers {
                wonder,
                marble,
                egyptian_wonders,
                city: if is_city {
                    self.city_discounts(who)
                } else {
                    [0; 2]
                },
                korean_tower: self.korean_tower_discount(who, ty),
                fort: self.fort_discounts(who, ty),
                nubian_market: self.nubian_market_discount(who, ty),
                greek_library: self.greek_library_discount(who, ty),
                maya_timber: self.maya_timber_discount(who, ty),
                british_aa_building: self.british_aa_building_discount(who, ty),
                japanese_farms: self.japanese_farm_discount(who, ty),
                liberty_air_defense: self.liberty_air_defense_discount(who, ty),
                indian_ramp: if is_city {
                    cost::IndianRamp::Off
                } else {
                    self.indian_ramp(who, ty)
                },
                rare_goods,
                gypsum,
                ..cost::Modifiers::default()
            },
            &holdings.available,
            &holdings.discovered,
            &self.economy.redirects,
        )
    }

    /// **An Iroquois leader's first Senate is free** (item 3231,
    /// `docs/AI.md` §254): `TypeData::get_cost@00664090`'s building arm,
    /// after the scenario's `buildings_free` test (`006656f5`..`00665713`),
    /// returns 0 for every good when the leader has tribe bonus `0x12`, the
    /// type is the Senate by lineage (vslot `+0x60`, `is(0x1b6, 0)`),
    /// `IROQUOIS_QUICK_SENATE` is set (`constantsc +0x834`), and the
    /// leader's `high_buildings` short for the type is zero — `cmpw $0,
    /// 0x5324(%eax,%ecx,2)` at `00665762`, `0x5324 + type × 2` being
    /// `+0x5660`'s slot `type − 414`. The listing indexes it by the type
    /// itself; [`Sim::building_high`] is written at the lineage root, which
    /// for the Senate is the Senate.
    pub(crate) fn iroquois_free_senate(&self, who: Player, ty: usize) -> bool {
        let w = who as usize;
        if self.tables.tuning.iroquois_quick_senate == 0
            || w >= self.tech.len()
            || !build::is(&self.tables.build_types, ty, Ident::Senate)
        {
            return false;
        }
        if !self.tables.tech_tree.has_tribe_bonus(
            &self.tables.setup,
            &self.tech[w],
            crate::ai::tribe::IROQUOIS,
        ) {
            return false;
        }
        self.cities
            .building_high
            .get(w)
            .and_then(|h| h.get(ty))
            .copied()
            .unwrap_or(0)
            == 0
    }

    /// `get_cost`'s **Greek Library arm** (`:966`–`972`): the Library or
    /// the University by type equality — their `TypeIndex`, or their idents
    /// where a type stands outside the tree — for a Greek leader
    /// ([`cost::Modifiers::greek_library`]). run961b's block 1977: who=1's
    /// University `1/2013` is placed on 1976 at timber 27, wealth 17 —
    /// a third of 80 and 50 — where ours could not pay the whole price
    /// (item 3326, `docs/AI.md` §266).
    /// `get_cost:958`–`963`, [`cost::Modifiers::nubian_market`]: a Market
    /// (`0x1b4`, by type equality, or its ident outside the tree) for a
    /// Nubian leader (`has_tribe_bonus(4)`) takes `NUBIAN_MERCHANTS` off the
    /// whole price. run1859's packet, the bonus poked on: who=2's Market 110
    /// → 99 timber (item 4865).
    fn nubian_market_discount(&self, who: Player, ty: usize) -> i32 {
        let market = self.tables.build_types[ty].tree == Some(crate::cities::nations::ty::MARKET)
            || self.tables.build_types[ty].ident == Ident::Market;
        if market
            && self.tables.tech_tree.has_tribe_bonus(
                &self.tables.setup,
                &self.tech[who as usize],
                crate::ids::tribe::NUBIANS,
            )
        {
            self.tables.tuning.nubian_merchants
        } else {
            0
        }
    }

    fn greek_library_discount(&self, who: Player, ty: usize) -> i32 {
        let library = matches!(
            self.tables.build_types[ty].tree,
            Some(crate::cities::nations::ty::LIBRARY | crate::cities::nations::ty::UNIVERSITY)
        ) || matches!(
            self.tables.build_types[ty].ident,
            Ident::Library | Ident::University
        );
        if library
            && self.tables.tech_tree.has_tribe_bonus(
                &self.tables.setup,
                &self.tech[who as usize],
                crate::cities::nations::power::GREEKS,
            )
        {
            self.tables.tuning.greek_library_cost
        } else {
            0
        }
    }

    /// `get_cost`'s **Maya arm** (`:973`–`987`): a building that is no
    /// wonder and none of `MAYA_FULL_TIMBER` by type equality — or, for a
    /// type outside the tree, none of their idents — for a Maya leader
    /// ([`cost::Modifiers::maya_timber`], timber alone). run966b's 776:
    /// theirs' who=1 places a building where ours, with 21 timber, could
    /// not pay one (item 3338, `docs/AI.md` §273).
    fn maya_timber_discount(&self, who: Player, ty: usize) -> i32 {
        let types = &self.tables.build_types;
        if types[ty].wonder || !self.cities.nation[who as usize].maya {
            return 0;
        }
        let full = match types[ty].tree {
            Some(t) => crate::cities::nations::ty::MAYA_FULL_TIMBER.contains(&t),
            None => matches!(
                types[ty].ident,
                Ident::Barracks
                    | Ident::Stable
                    | Ident::AutoPlant
                    | Ident::SiegeFactory
                    | Ident::Factory
                    | Ident::Airbase
                    | Ident::Dock
                    | Ident::Fort
                    | Ident::RedFort
                    | Ident::MissileSilo
                    | Ident::Tower
                    | Ident::Lookout
                    | Ident::AirDefense
            ),
        };
        if full {
            0
        } else {
            self.tables.tuning.maya_building_timber
        }
    }

    /// `get_cost`'s **Indian ramp arm** (`:843`–`876`) for a building that
    /// is not a city ([`cost::Modifiers::indian_ramp`]): an Indian leader's
    /// support term is zeroed, or halved rounding up for a wonder and the
    /// defences the listing names by type (`00665baf`..`00665c1f`). run970's
    /// block 37: who=1's timber 29 ours against 41 — the Farm `1/2006`
    /// placed on frame 0 charged 52 (40 and three Farms' 4) where theirs
    /// charged 40 (item 3335, `docs/AI.md` §271).
    pub(crate) fn indian_ramp(&self, who: Player, ty: usize) -> cost::IndianRamp {
        if !self.tables.tech_tree.has_tribe_bonus(
            &self.tables.setup,
            &self.tech[who as usize],
            crate::cities::nations::power::INDIANS,
        ) {
            return cost::IndianRamp::Off;
        }
        let halved = self.tables.build_types[ty].wonder
            || self.tables.build_types[ty]
                .tree
                .is_some_and(|t| matches!(t, 0x1b7..=0x1be | 0x209..=0x20d));
        if halved {
            cost::IndianRamp::Half
        } else {
            cost::IndianRamp::Zero
        }
    }

    /// `get_cost`'s **Japanese Farm arm** (`:1003`–`1008`): a Farm by type
    /// equality — its `TypeIndex`, or its ident where a type stands outside
    /// the tree — for a Japanese leader ([`cost::Modifiers::japanese_farms`]).
    /// run965's block 570: who=1's timber 52 against theirs 78 (item 3331,
    /// `docs/AI.md` §268).
    fn japanese_farm_discount(&self, who: Player, ty: usize) -> i32 {
        let farm = self.tables.build_types[ty].tree == Some(crate::cities::nations::ty::FARM)
            || self.tables.build_types[ty].ident == Ident::Farm;
        if farm
            && self.tables.tech_tree.has_tribe_bonus(
                &self.tables.setup,
                &self.tech[who as usize],
                crate::cities::nations::power::JAPANESE,
            )
        {
            self.tables.tuning.japanese_farms_cheaper
        } else {
            0
        }
    }

    /// `get_cost`'s city tail (`00665c46`..`00665c9b`): `BANTU_CITY_COST`
    /// when the leader has the Bantu bonus (`has_tribe_bonus(3)`), then
    /// `PYRAMIDS_CITY_DISCOUNT` when it holds the Pyramids
    /// (`has_wonder(0x20e)`, [`Sim::wonders_held`]). `docs/COSTS.md`,
    /// "The Pyramids take a third off a city".
    fn city_discounts(&self, who: Player) -> [i32; 2] {
        let bantu = if self.cities.nation[who as usize].bantu {
            self.tables.tuning.bantu_city_cost
        } else {
            0
        };
        let pyramids = if self.wonders_held(who) & (1 << crate::tech::wonder::PYRAMIDS) != 0 {
            self.tables.tuning.pyramids_city_discount
        } else {
            0
        };
        [bantu, pyramids]
    }

    /// `get_cost`'s fort arm (`00665e0f`..`00665e8a`, [`cost::Modifiers::fort`]):
    /// a fort or a Tower-line building that is not a wonder takes
    /// `COLOSSEUM_FORT_COST` with the Colosseum held, then `ROMAN_FORT_COST`
    /// for a Roman leader (item 3314, `docs/AI.md` §263).
    fn fort_discounts(&self, who: Player, ty: usize) -> [i32; 2] {
        let types = &self.tables.build_types;
        if types[ty].wonder || !(build::is_fort(types, ty) || build::is_tower(types, ty)) {
            return [0; 2];
        }
        let colosseum = if self.wonders_held(who) & (1 << crate::tech::wonder::COLOSSEUM) != 0 {
            self.tables.tuning.colosseum_fort_cost
        } else {
            0
        };
        let roman = if self.cities.nation[who as usize].romans {
            self.tables.tuning.roman_fort_cost
        } else {
            0
        };
        [colosseum, roman]
    }

    /// `Group::action_build`: the player's order — the site, the city limit,
    /// the price, then the building. Returns its index.
    pub fn place_building(&mut self, who: Player, ty: usize, pos: Pos) -> Result<usize, PlaceFail> {
        let r = self.blocked_site(Some(who), ty, pos, None);
        if r != Blocked::Clear {
            return Err(PlaceFail::Blocked(r));
        }
        if build::is_city(&self.tables.build_types, ty)
            && self.tables.build_types[ty].ident != Ident::ForbiddenCity
            && self.at_city_limit(who)
        {
            return Err(PlaceFail::CityLimit);
        }
        let charges = self.building_price(who, ty);
        let available = self.economy.holdings[who as usize].available;
        if !cost::can_pay(&charges, &self.economy.ledgers[who as usize], &available, 1) {
            return Err(PlaceFail::Cost);
        }
        cost::pay(
            &charges,
            &mut self.economy.ledgers[who as usize],
            &available,
            false,
        );
        self.economy_changed(who);
        Ok(self.init_build(who, ty, pos, false))
    }

    /// `Build::init` → `Wall::init` at a final position, the plain snap:
    /// [`Sim::init_build`] less `Objects::init_build`'s owner snap, and the
    /// harness's door for a dumped building (item 4881). The building
    /// exists, placed and unstarted; its footprint is reserved, its
    /// construction time frozen, its hit points at the site's first frame,
    /// and — if it is not a city — its city chosen. `restore` is the
    /// "re-creating, not building" flag `Wall::swap_team` passes; besides the
    /// build particle and the `buildings_built` tally the original skips, it
    /// is the gate on [`Sim::farms_add`] (`Build::init` line 247), so a farm
    /// changing hands keeps the record it already had.
    pub fn stand_build(&mut self, who: Player, ty: usize, pos: Pos, restore: bool) -> usize {
        let pos = self.snap_center(ty, pos);
        let bt = self.tables.build_types[ty].clone();
        let capacity = crate::cities::build::queue_capacity(&self.tables.build_types, ty);
        let b = self.buildings.len();
        let index = self
            .find_free(who, crate::BUILD_BASE, crate::WALL_BASE)
            .expect("a player's building band is full");
        let z = self.world.object_z(pos.tile());
        let uid = self.next_uid(who);
        let (chain, gather_from_capacity) = self.building_slot_state(who, index);
        if !restore && let Some(t) = self.cities.city_tally.get_mut(who as usize) {
            t.buildings_built += 1;
        }
        self.buildings.push(Building {
            owner: who,
            index,
            pos,
            z,
            queue: crate::cities::production::Queue::new(capacity),
            is_library: bt.ident == Ident::Library,
            combat: Some(bt.combat.unwrap_or_default()),
            hits: 0,
            health: 0,
            damage_frac: 0,
            active: false,
            garrison_attack: 0,
            recharging: 0,
            target: None,
            ordered: false,
            near: None,
            targeted: 0,
            ty: Some(ty),
            orig_ty: Some(ty),
            infiltrated: 0,
            alive: true,
            started: false,
            activated: false,
            // `Build::init@00629740:280`: `can_carry(AIR)` → `|= 0x88`.
            repeat_air: self.is_hangar(ty),
            gather: Vec::new(),
            regen_roads: false,
            damage: 0,
            damage_marked: false,
            job_counter: 0,
            job_counter_2: 0,
            constr_time: 0,
            construct_hits: 0,
            helpers: 0,
            under_attack: 0,
            eject_pending: false,
            jammed: false,
            no_builder: false,
            hold_frames: 0,
            stance_set: None,
            fort_slot: None,
            oil_slot: None,
            city: None,
            garrison: Vec::new(),
            launch_frames: 0,
            launching: crate::cities::building::Launching::default(),
            founder: who,
            // `Wall::init@0063e9b0` → `Object::init@00647750`: the owner's
            // next uid; `frame_started` −1 until `Wall::start`.
            uid,
            frame_started: -1,
            had_helpers: false,
            chain,
            clock: build::ClockMods::default(),
            hit_frame: None,
            fort_source: None,
            gather_head: None,
            gather_max: None,
            gather_from: Vec::new(),
            gather_from_capacity,
            mtn: -1,
            cliff: -1,
            gather_bumped: false,
            dock_slot: None,
            farm: crate::Farm::default(),
            ever_seen: 0,
            ever_seen_completed: 0,
            max_age_floor: 0,
            mylos: 0,
            healing: 0,
            visible: 0,
            attacking: false,
        });
        // `Wall::init@0063e9b0` → `Object::init@00647750` → `add_to_world`:
        // the building is threaded on its own point's cell, on the head
        // (`docs/COLLISION.md` §3.2).
        self.building_born(b);
        // `Build::init@00629740` line 74: a type with arrows (`+0x1e8`)
        // counts in its owner's `defense` the moment it is placed, ungated;
        // the sweep's recount replaces the tally (`docs/AI.md` §2, step 11).
        if bt.attack != 0 {
            self.defense_add(who, 1);
        }
        // `start_me(1)`: reserve the footprint.
        let corner = self.tile_corner(ty, pos);
        for t in self.footprint(ty, corner) {
            if self.world.tile_mask(t) & tile::PLACED != 0 {
                self.world.set_tile_bits(t, tile::PLACED_TWICE);
            } else {
                self.world.set_tile_bits(t, tile::PLACED);
            }
        }
        // The clock — baked now, and again on every `calc_wall_stats`.
        let mods = self.build_mods(who);
        self.buildings[b].constr_time =
            build::construct_base(&self.tables.tuning, &self.tables.build_types, ty, &mods);
        self.update_hits(b);
        self.update_build_los(b);
        // `Wall::init@0063e9b0`'s `check_ever_seen(0)`, after `update_los`:
        // an unstarted site takes the owner's (and allies') bits of the
        // current plane over its footprint at once, rather than at the
        // owner's next eighth frame. run610's site `1/2024` read 2 on its
        // first three blocks in the original and 0 here (item 1446).
        self.check_ever_seen(b, false);
        // **The flattening, at placement** — `Wall::init@0063e9b0:70`,
        // after `check_ever_seen` and under `param_6 == 0`, which is
        // `restore`. It moved here from `Wall::start` on run72
        // (`docs/ROADS.md` §7.6): the two calls land on the same frame for
        // a building placed and started at once — run32's two cheat-channel
        // enhancers, which is why no capture before could tell them apart —
        // and **226 frames apart** for one the AI builds. The AI's Market
        // `1/2015` is placed on Great Lakes' frame 4577 and finishes on
        // 4803, and the original's height grid is already flat under it at
        // 4802 where this crate's was still the map generator's on 62
        // tiles.
        //
        // **A farm never terraforms.** `Wall::init`'s test is
        // `TVar10 != FARM`, an identity on the type rather than a lineage,
        // and it takes `Terrain::refresh_good_z` and
        // `Farms::recalc_heights` out with it. run64's frame 6166 is the
        // measurement: the AI's three farms had moved 182 tiles of height
        // that the original leaves exactly where the map generator put
        // them.
        let mut heights = None;
        if !restore && self.tables.build_types[ty].ident != Ident::Farm {
            heights = Some(self.height_snapshot());
            let (bw, bh) = (
                self.tables.build_types[ty].x_size,
                self.tables.build_types[ty].y_size,
            );
            self.terraform_for_building(corner, bw, bh);
            // `Farms::recalc_heights`, after `Terrain::refresh_good_z`: the
            // owner's farms near the new ground sample it again (item 4048).
            self.farms_recalc_heights(corner, who);
            // The building's own `z_internal` is the ground after its own
            // terraform (item 4035; `Building::z`).
            self.buildings[b].z = self.world.object_z(self.buildings[b].pos.tile());
        }
        // `Wall::init`'s tail (`0063eb70`..`0063ec43`): `Unit::update_z` on
        // the chained land units round the building; every other stored
        // height stays where the new ground left it (item 4660,
        // `crate::units::stored_z`).
        self.wall_init_z(b, heights);
        // Membership is decided at placement, restoring or not.
        if !build::is_city(&self.tables.build_types, ty) {
            self.find_city(b);
        }
        // `Build::init` line 249, after `find_city` and before the gather
        // survey: a farm's record is created with the *site*, and the city
        // it just joined is what `Farms::add` counts.
        if !restore && self.tables.build_types[ty].ident == Ident::Farm {
            self.farms_add(b);
        }
        // `Build::init@00629740` line 256 onwards, and the order is the
        // whole of it: the mining list is cleared, and a gather type that is
        // **not flat and not the university** goes to
        // `Build::find_gather_tiles` — which fills the list, marks its
        // tiles, shuffles it off the sync stream and only then computes
        // `gather_max` from it. Everything else takes the plain survey at
        // line 275, where a flat type answers 1 without looking at the map.
        //
        // Until this branch existed every building took the second path, so
        // a camp placed during a run surveyed its own still-empty list and
        // activated with **zero** slots (`docs/QUEUE.md` item 85). A camp
        // stood up from a dump was fine only because the dump handed it a
        // list.
        // No `restore` guard: `Build::init`'s farm arm is the one gated on
        // its sixth argument, and this arm is not. A captured camp runs the
        // walk again and finds every candidate cell already carrying
        // `0x1000` — its own former tiles — so it costs no draw and lands an
        // empty list. The ownership transfer then appends the old camp's
        // ordered list before the old building closes (CITIES §7.5).
        let t = &self.tables.build_types[ty];
        if t.has(build::flags::GATHERER)
            && !t.has(build::flags::FLAT)
            && t.ident != Ident::University
        {
            self.find_gather_tiles(b);
        } else {
            self.buildings[b].gather_max = Some(self.max_gatherers(b));
        }
        b
    }

    /// `LeaderData::defense` (`+0x954`) moved by one of the building
    /// lifecycle's three writers — `Build::init`, `Build::activate`,
    /// `Build::close` — between the sweeps that recount it.
    ///
    /// **A human's too** (item 4340): the original's writers are ungated,
    /// and its sweep recounts every leader (`strategy_all`'s gate is
    /// `leader_flags & 3 == 3`), as this crate's does since
    /// `Sim::plan_strategy_human` (`ai/ai_drive.rs`). run346's who=0 reads `defense 2` at
    /// the start dump (its city, placed and activated), and run1578's
    /// setup `check_all` leader 0's `+0x954` 2: the gate this replaced held
    /// it at 0 there (`docs/CHECKSUM.md` §25.4).
    fn defense_add(&mut self, who: Player, n: i32) {
        if let Some(l) = self.ai.ai.get_mut(who as usize) {
            l.census.defense += n;
        }
    }

    /// **`BuildData::construct_time`'s clause (c)**, `ObjectData::has_general(
    /// 0, 0x163) >= 0` (`00646b00`) asked of a building: one of the owner's
    /// heroes of type THEPRESIDENT, active and on the map, within
    /// `get_radius × 0xc0` of the building's centre less the footprint's own
    /// reach — `(x_size + y_size) × 0x60`, the building arm of
    /// `HeroesData::find_hero@0073a1b0`'s `param_6` (vslot `+0x20` is nonzero
    /// for a building). Great Sahara at Toughest's Smelter `1/2053` is
    /// finished on 14363 at a clock of 75187, `100000 × 100 / 133`, where its
    /// `job_counter` is 75221 and the dump's `constr_time` still prints
    /// 100000 (item 1503; `construct_hits` 997 on 14363 is
    /// `site_hits` over that clock). The clause is a per-call one, so the
    /// reach is read at each call.
    ///
    /// SEAM: the leader's per-type count at `+0x56fe` (`has_general`'s early
    /// `return -1` on a zero) is not read; `find_hero` finds none either
    /// without a live President.
    pub(crate) fn president_near_building(&self, b: usize) -> bool {
        self.hero_near_building(b, PRESIDENT)
    }

    /// `HeroesData::find_hero@0073a1b0(x, y, who, 0, ty, (x_size + y_size)
    /// × 0x60)` on building `b`: one of its owner's heroes of type `ty`,
    /// active and on the map, whose `get_radius × 0xc0` covers the
    /// building's centre less its footprint's reach. The President's clause
    /// above and `WallData::armor@0063fa60`'s Senator term (item 3986) ask
    /// it. The same SEAM: the leader's per-type count is not read.
    pub(crate) fn hero_near_building(&self, b: usize, hero: i32) -> bool {
        let bd = &self.buildings[b];
        let Some(ty) = bd.ty else {
            return false;
        };
        let reach =
            (self.tables.build_types[ty].x_size + self.tables.build_types[ty].y_size) * 0x60;
        self.any_hero_unit_of(bd.owner, |h| {
            let x = &self.units[h];
            x.owner == bd.owner
                && x.type_index == hero
                && x.alive()
                && x.on_map
                && self.is_hero_unit(h)
                && crate::world::vector_dist((x.pos.x - bd.pos.x).abs(), (x.pos.y - bd.pos.y).abs())
                    - reach
                    <= self.hero_radius(h) * 0xc0
        })
    }

    /// `BuildData::construct_time(0)` for a building.
    pub fn construct_time_of(&self, b: usize) -> i32 {
        let bd = &self.buildings[b];
        match bd.ty {
            Some(t) => build::construct_time(
                &self.tables.tuning,
                &self.tables.build_types[t],
                bd.constr_time,
                &build::ClockMods {
                    president: self.president_near_building(b),
                    // `construct_time@0062d5c0`'s last arm (`0062d8b8`
                    // the constant, `0062d8d8` the `high_buildings` short):
                    // get_cost's predicate, read live (item 3231).
                    iroquois_first_senate: self.iroquois_free_senate(bd.owner, t),
                    free_first_wonder: self.american_free_wonder(b, t),
                    ..bd.clock
                },
            ),
            None => 1,
        }
    }

    /// `construct_time@0062d5c0`'s first arm (`docs/CITIES.md` §3.2 (a)),
    /// read live (item 3374): an American leader's wonder — not the
    /// Supercollider or the Space Program — while the leader holds and has
    /// built none (`get_wonders() == 0 && wonders_built == 0`; since item
    /// 4167 the second is the kept counter, and the first is read as the
    /// census's `wonder_mark`, a high-water mark that
    /// only an activation raises, at zero and no active wonder of its own
    /// standing — the census is the sweep's, a frame behind an activation,
    /// and a human leader's is never swept) and no other player has the same wonder unfinished
    /// (`WallData::is_active`, flag 4, clear). run999c's who=1 held its
    /// Pyramids site `1/2031` at `construct_hits` 2200 on block 17209,
    /// ours at 1101, and finished it on 17214.
    pub(crate) fn american_free_wonder(&self, b: usize, t: usize) -> bool {
        let who = self.buildings[b].owner;
        if !self.tables.build_types[t].wonder
            || !self.tech.get(who as usize).is_some_and(|p| {
                self.tables.tech_tree.has_tribe_bonus(
                    &self.tables.setup,
                    p,
                    crate::ai::tribe::AMERICANS,
                )
            })
        {
            return false;
        }
        let k = self.tables.build_types[t].tree.and_then(|tr| {
            self.tables
                .tech_tree
                .roles
                .wonder_line
                .iter()
                .position(|&w| w == tr)
        });
        if k.is_some_and(|k| {
            k == crate::tech::wonder::SUPERCOLLIDER || k == crate::tech::wonder::SPACE_PROGRAM
        }) {
            return false;
        }
        // `wonders_built == 0` (`docs/LEADERS.md` §13.2, item 4167): a
        // leader that ever activated a wonder and now holds none is refused,
        // where the mark alone trims back to 0 and grants it.
        let none_yet = self.leader_wonders_built(who) == 0
            && self
                .ai
                .ai
                .get(who as usize)
                .is_none_or(|a| a.census.wonder_mark == 0)
            && !self.buildings.iter().any(|x| {
                x.alive
                    && x.active
                    && x.owner == who
                    && x.ty.is_some_and(|k| self.tables.build_types[k].wonder)
            });
        none_yet
            && !self
                .buildings
                .iter()
                .any(|x| x.alive && !x.active && x.owner != who && x.ty == Some(t))
    }

    /// The temple's hit-point level, 1..4: `has_preq(TEMPLEHP4)` is 4, else
    /// `get_temple_hp@006db470` — `TEMPLEHP3` 3, else 1 plus `TEMPLEHP2`.
    /// `Nation::temple_level` held this and nothing wrote it, so a City with
    /// a Temple never took its bonus (item 1497: run683's City `1/2000`
    /// holds `myhits` 16250 from 1673, ours 6500).
    pub(crate) fn temple_hp_level(&self, who: Player) -> i32 {
        let p = &self.tech[who as usize];
        let [l2, l3, l4] = self.tables.tech_tree.roles.temple_hp_preq;
        let has = |t: Option<crate::tech::TypeId>| {
            t.is_some_and(|t| self.tables.tech_tree.has_tech(&self.tables.setup, p, t))
        };
        if has(l4) {
            4
        } else if has(l3) {
            3
        } else {
            1 + i32::from(has(l2))
        }
    }

    /// `Wall::update_hits`: the full figure and the site's growing one.
    pub fn update_hits(&mut self, b: usize) {
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        let bd = &self.buildings[b];
        let owner = bd.owner as usize;
        let n = &self.cities.nation[owner];
        let (city_level, has_temple) = match bd.city {
            Some(c) if self.cities.cities[c].alive => {
                (self.city_level_of(c), self.city_has(c, Ident::Temple))
            }
            _ => (0, false),
        };
        // `Wall::update_hits@0063f0d0` asks `LeaderData::has_wonder` for
        // the Taj Mahal (`0x21b`), the Red Fort (`0x216`) and Tikal
        // (`0x214`) on every call. `Nation`'s three flags had no writer,
        // so a held Tikal never took its temple bonus (item 2106: Great
        // Sahara's six templed cities `myhits` 16250/3900 here against
        // 21125/5070 from the frame `1/2048` finished).
        let held = self.wonders_held(bd.owner);
        let has = |w: usize| held & (1 << w) != 0;
        let m = build::HitsMods {
            maya: n.maya,
            romans: n.romans,
            // `get_building_hp_upgrade` (item 1476): run636's Smelter
            // `1/2047` holds `myhits` 1100 on 14085, Construction's +10 %.
            hp_upgrade: self
                .speed_upgrade_level(bd.owner, &self.tables.tech_tree.roles.buildings_hp_preq),
            taj_mahal: has(crate::tech::wonder::TAJ_MAHAL),
            red_fort: has(crate::tech::wonder::RED_FORT),
            nubians: n.nubians,
            tikal: has(crate::tech::wonder::TIKAL),
            temple_level: self.temple_hp_level(bd.owner),
        };
        let ct = self.construct_time_of(b);
        let bd = &self.buildings[b];
        let mut q = build::PortAsk {
            types: &self.tables.build_types,
            ty,
            active: bd.active,
            city_level,
            has_temple,
            m: &m,
            construct_time: ct as u32,
            ejects: false,
        };
        let me = build::HitsSelf {
            city_flag: build::is_city(&self.tables.build_types, ty),
            job_counter: bd.job_counter as u32,
            taken: bd.damage,
            // `+0x28` is not carried: a building ejects whenever it holds a
            // garrison (`eject_pending` below).
            slot28_nonneg: true,
            param: 0,
        };
        let out =
            build::update_hits_steps(&build::HitsConsts::of(&self.tables.tuning), &me, &mut q);
        let ejects = q.ejects;
        let bd = &mut self.buildings[b];
        bd.hits = out.full;
        bd.construct_hits = out.current;
        bd.sync_health();
        if ejects && !bd.garrison.is_empty() {
            bd.eject_pending = true;
        }
    }

    /// `Leader::calc_wall_stats`, the `leader_flags & 0x8000000` answer: every
    /// unfinished building of the player has its clock re-baked
    /// (`update_construct_time`) and every building its hit points refreshed.
    pub(crate) fn calc_wall_stats(&mut self, who: Player) {
        self.cities.wall_stats_dirty[who as usize] = false;
        for b in 0..self.buildings.len() {
            if !self.buildings[b].alive || self.buildings[b].owner != who {
                continue;
            }
            if !self.buildings[b].active
                && let Some(ty) = self.buildings[b].ty
            {
                let mods = self.build_mods(who);
                self.buildings[b].constr_time =
                    build::construct_base(&self.tables.tuning, &self.tables.build_types, ty, &mods);
            }
            self.update_hits(b);
            self.update_build_los(b);
        }
    }

    /// The nation, wonder and tech layer of `update_construct_time`, read off
    /// the player's inputs and their city count now.
    fn build_mods(&self, who: Player) -> build::BuildMods {
        let n = &self.cities.nation[who as usize];
        build::BuildMods {
            maya: n.maya,
            created_faster: n.created_faster,
            versailles: n.versailles,
            // **The rare, not a nation flag** — `Nation::tobacco` was
            // never written by anything, so this term was dead until item
            // 261. Great Lakes' AI collects Tobacco before it places its
            // Tower, and the original's `constr_time` for that Tower is
            // **90909** where `job_time * 100` is 100000: exactly
            // `× 100 / (10 + 100)`. Every earlier building of the same
            // game carries a round number, because the clock is baked at
            // placement and re-baked only for the **unfinished**
            // (`calc_wall_stats`).
            tobacco: self.has_rare(who, crate::economy::TOBACCO),
            british: n.british,
            dutch: n.dutch,
            romans: n.romans,
            no_city: self.city_num(who) == 0,
            // `get_building_speed_upgrade` (item 1476): who=1 gains
            // Construction on 13782, and run636's five sites under way
            // hold `constr_time` 90000 where `job_time × 100` is 100000.
            speed_upgrade: self
                .speed_upgrade_level(who, &self.tables.tech_tree.roles.buildings_speed_preq),
        }
    }

    /// `Build::start@006273a0`: the site is committed — [`build_start_steps`] over this building.
    pub fn start_building(&mut self, b: usize) {
        self.start_building_announced(b, false);
    }

    /// [`Sim::start_building`] with `Build::start`'s argument:
    /// `Wall::do_construct`'s call passes 1 (vslot `0x1a4`), which raises
    /// the begun-a-wonder alert (item 4605).
    pub(crate) fn start_building_announced(&mut self, b: usize, announce: bool) {
        build_start_steps(&mut StartSite { sim: self, b }, announce);
    }

    /// `Wall::start@0063e810`: answers whether it had already run (the original returns nonzero).
    pub(crate) fn wall_start(&mut self, b: usize) -> bool {
        if self.buildings[b].started {
            return true;
        }
        // `this->frame_started = game->frame`, beside `flags |= 2`.
        self.buildings[b].frame_started = self.frame as i32;
        let Some(ty) = self.buildings[b].ty else {
            self.buildings[b].started = true;
            return false;
        };
        self.buildings[b].started = true;
        let corner = self.tile_corner(ty, self.buildings[b].pos);
        self.kill_competing_buildings(b, ty, corner);
        // **The flattening is not here.** `Wall::start@0063e810`'s own
        // statement at this point is `Terrain::object_placed@00850c40`,
        // which moves no height; the terraform belongs to
        // `Wall::init@0063e9b0:70`, which runs when the *site* is created
        // ([`Sim::init_build`], `docs/ROADS.md` §7.4). What it does move is
        // the ground's `land_sub` under the footprint: every `BASELAND`
        // cell takes the tileset's `weatherbase` (item 4136,
        // `docs/MAPGEN.md` §35).
        {
            let t = &self.tables.build_types[ty];
            let (w, h) = (t.x_size, t.y_size);
            self.object_placed(corner, w, h);
        }
        self.mask_building(b, true);
        // `Wall::start@0063e810` passes **`REGEN_FORCE`** to `mask_me`, and
        // `BuildType::mask_me@006312a0`'s tail is `place_roads` — so a
        // building lays its ring and plans its road the moment it *starts*,
        // not only when `Build::process` comes round to its flag. run32 is
        // the capture: two enhancers dropped at sim-frame 100 spend 2,913
        // road-cost draws in that frame, before phase 1, and the roads are
        // on the map four frames before their scheduled replans
        // (`docs/ROADS.md` §1).
        self.place_roads(b);
        // **The owner's own bit over the footprint** (`Wall::start@0063e810`,
        // the loop between `mask_me` and `check_ever_seen`): every tile of
        // the `x_size × y_size` rectangle — not grown, as
        // `update_local_seen`'s is — on the map ors `1 << who` into
        // `seen2` at its half-cell, `tile >> 1`, and into the cell's `WData
        // +0x14` at `tile >> 2` (`docs/VISION.md` §12). A raw byte write, so no
        // `set_seen` side effect follows. It matters where the owner's line
        // of sight does not reach: the AI places a city out of its own
        // sight, and its scout's search then prices that footprint as seen
        // ground (run157's 1076, `docs/VISION.md` §6.1, `docs/SCOUT.md`
        // §14).
        let who = self.buildings[b].owner;
        if who < 8 && self.world.has_fog() {
            let t = &self.tables.build_types[ty];
            let steps = wall_start_seen_steps(
                (corner.x, corner.y),
                t.x_size,
                t.y_size,
                self.world.width() * crate::world::TILES_PER_CELL,
                self.world.height() * crate::world::TILES_PER_CELL,
            );
            for (fx, fy) in steps {
                self.world.set_seen2_only(fx, fy, 1 << who);
            }
        }
        // `Wall::start@0063e810`'s own last-but-one statement.
        self.check_ever_seen(b, false);
        // And its last: the tiles the building hides (item 4136).
        self.mark_behind_tiles(b, true);
        false
    }

    /// `Wall::mask_me` → `BuildType::mask_me`: the footprint marked (or
    /// unmarked) and, for a city, its radius.
    pub(crate) fn mask_building(&mut self, b: usize, on: bool) {
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        // `mask_me@006312a0`'s **first** write, before the footprint walk:
        // the flag on the cell holding the building's own position
        // (`cells[y / 0x300 * xs + x / 0x300].flags |= 0x4000`, and
        // `&= 0xbfff` on the unmask). `docs/CITIES.md` §3.6 named it at the
        // first reading and nothing set it until item 352 —
        // `Army::find_muster_spot`'s ring score is its one reader in the
        // export, and with the flag missing every cell of the AI's own town
        // scored as open ground (`docs/ARMY.md` §13).
        let centre = self.buildings[b].pos.cell();
        let mut d = self.world.cell_data(centre);
        if on {
            d.flags |= crate::world::cell::BUILDING;
        } else {
            d.flags &= !crate::world::cell::BUILDING;
        }
        self.world.set_cell_data(centre, d);
        let corner = self.tile_corner(ty, self.buildings[b].pos);
        // `set_blocked_at` runs only where the type's per-tile mask
        // template byte is 1 (`mask_me@006312a0`), and **clears** the bit
        // everywhere else on the footprint — so the object field covers the
        // whole rectangle while the blocked bit covers only what the
        // graphic's mask says. `BuildType::blocks` is that template
        // (`masks.txt`, `docs/DATALAYER.md`); without one loaded it falls
        // back on the old flat/non-flat line.
        let (xs, ys) = (
            self.tables.build_types[ty].x_size,
            self.tables.build_types[ty].y_size,
        );
        // `is_city || connects_to_roads` — the one predicate both of
        // `mask_me`'s road arms read, from opposite sides.
        let lays = build::is_city(&self.tables.build_types, ty)
            || crate::movement::roads::connects_to_roads(&self.tables.build_types, ty);
        // Column by column, as `mask_me` loops: the order shows in `BAD_PATH` (PATHFINDER, `tcost`).
        let walk = (0..xs).flat_map(|u| (0..ys).map(move |v| (u, v)));
        for (u, v) in walk {
            let t = Pos::new(corner.x + u, corner.y + v);
            if on {
                self.world
                    .clear_tile_bits(t, tile::PLACED | tile::PLACED_TWICE);
                self.world
                    .set_tile_field(t, tile::OBJECT, tile::OBJECT_BUILDING);
                // **`mask_me`'s two road arms, and they are one arm.** A
                // footprint tile of a type that does not connect to roads
                // has its road **taken away** (`006312a0`'s
                // `set_road_at(…, 0, 0, 0)`, gated on
                // `!is_city && (is_gather_type || NO_CITY) && !is(UNIVERSITY)`
                // — which is exactly `!lays`); a tile of one that does, and
                // whose template byte is not 1, has one **laid**. Both go
                // through the mesh door, `param_5 = 0`.
                if !lays {
                    self.world_set_road_at(t, false, 0, 0);
                }
                // Through `set_blocked_at`, never by hand: the bit is only
                // half of it — the containing cell's `blocked`/`solid`
                // counts are the pathfinder's terrain cost
                // (`docs/PATHFINDER.md` §5), and they move nowhere else —
                // and a tile it blocks loses its road (`docs/ROADS.md` §9.5).
                let blocks = self.tables.build_types[ty].blocks(u, v);
                self.set_blocked_at(t, blocks);
                if !blocks && lays {
                    self.world_set_road_at(t, true, 0, 0);
                }
            } else {
                self.world.set_tile_field(t, tile::OBJECT, 0);
                // The unmask unblocks the template's 1-bytes **alone**
                // (`mask_me@006312a0`: the `== 1` arm passes `param_4`
                // through; the other arm's `set_blocked_at(…, 0)` runs only
                // under `param_4 != 0`). An unblock clears every neighbour's
                // `BAD_PATH` that has no blocked neighbour left, so a
                // non-blocking edge row unblocked here wiped a dock's apron
                // beside it (item 5216, RECGAME §96).
                if self.tables.build_types[ty].blocks(u, v) {
                    self.set_blocked_at(t, false);
                }
                self.world
                    .clear_tile_bits(t, tile::PLACED | tile::PLACED_TWICE);
            }
        }
        if build::is_dock(&self.tables.build_types, ty) {
            self.mask_dock_water(b, on);
            if !on {
                // `Docks::remask_docks@00740c90`: every other live dock,
                // every player's, lays its margin again, so an overlap
                // survives the unmask.
                for o in 0..self.buildings.len() {
                    let other = &self.buildings[o];
                    if o != b
                        && other.alive
                        && other.started
                        && other
                            .ty
                            .is_some_and(|t| build::is_dock(&self.tables.build_types, t))
                    {
                        self.mask_dock_water(o, true);
                    }
                }
            }
        }
        if build::is_city(&self.tables.build_types, ty) {
            let r = match self.buildings[b].city {
                Some(c) if self.cities.cities[c].alive => self.radius_of(c),
                _ => self.city_radius(self.buildings[b].owner, Some(ty)),
            };
            let pos = self.buildings[b].pos;
            for t in self.city_mask_tiles(pos, r) {
                if on {
                    self.world.set_tile_bits(t, tile::CITY_RADIUS);
                } else {
                    self.world.clear_tile_bits(t, tile::CITY_RADIUS);
                }
            }
            // The unmask clears this city's circle alone (`Wall::mask_city`
            // from `mask_me@006312a0:253`); the other cities lay theirs
            // again in `Build::close`'s city arm, the whole `mask_me`
            // ([`Sim::remask_other_cities`], item 5111).
        }
        // `mask_me`'s last statement on the unmask: `place_roads(…, 0,
        // REGEN_SIMPLE)` takes the ring road away (`docs/ROADS.md` §13).
        if !on {
            self.unplace_roads(b);
        }
    } // twin of BuildType::mask_me

    /// **A dock marks the water around it bad** — `BuildType::mask_me@
    /// 006312a0`'s `is(DOCK)` arm, after the footprint walk: every
    /// **ocean** tile (`mask & 0x30 == 0x20`) of the footprint grown by
    /// three tiles on every side takes [`tile::BAD_PATH`] through
    /// `World::set_bad_path`, and loses it on the unmask. A warship may not
    /// be placed on such a tile (`find_nearby_spot`'s `0x2400` test), so a
    /// dock's own warships are born at least three tiles out: East Indies'
    /// Trireme `1/32` lands due east of Dock `1/2010`, the first bearing of
    /// its ring that clears the margin (`docs/ORDERS.md` §25).
    pub(crate) fn mask_dock_water(&mut self, b: usize, on: bool) {
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        let corner = self.tile_corner(ty, self.buildings[b].pos);
        let (xs, ys) = (
            self.tables.build_types[ty].x_size,
            self.tables.build_types[ty].y_size,
        );
        for dx in -3..xs + 3 {
            for dy in -3..ys + 3 {
                let t = Pos::new(corner.x + dx, corner.y + dy);
                if !self.world.tile_in_bounds(t) {
                    continue;
                }
                if self.world.tile_mask(t) & tile::SURFACE == tile::SURFACE_OCEAN {
                    self.world.set_bad_path(t, on);
                }
            }
        }
    }

    /// `Wall::mask_city` for a city record.
    pub(crate) fn mask_city(&mut self, c: usize, on: bool) {
        let r = self.radius_of(c);
        let pos = self.cities.cities[c].pos;
        for t in self.city_mask_tiles(pos, r) {
            if on {
                self.world.set_tile_bits(t, tile::CITY_RADIUS);
            } else {
                self.world.clear_tile_bits(t, tile::CITY_RADIUS);
            }
        }
    }

    /// `Wall::do_construct@006434d0(amount)`: one builder's contribution this frame.
    /// Returns whether the building finished.
    pub fn do_construct(&mut self, b: usize, amount: i32) -> bool {
        if !self.buildings[b].alive {
            return false;
        }
        crate::cities::construct::do_construct_steps(
            &mut crate::cities::construct::SimConstruct { sim: self, b },
            amount,
        )
    }

    /// **The Persians' second capital** — `Build::activate@00623e20`'s city
    /// arm, lines 463–475 and 513–518 (`docs/AI.md` §149): a city that is
    /// not the leader's first, of a leader with tribe bonus `0x17`, takes
    /// `city_flags |= 0x10` alone — a capital, never the founding one
    /// (`0x4000`) — when `LeaderData::find_capital(−1, −1)` answers one of
    /// the leader's own cities and a second `find_capital` that skips it
    /// answers nothing: exactly one own capital, and no other leader holds
    /// a city that was one of mine (the search's second arm, as
    /// [`Sim::capital_lost`] reads it). Asked before `init_city`, so the
    /// new record is not among the cities searched.
    ///
    /// SEAM: the grant's last factor, `~leader_flags2 & 1`, is read as 1:
    /// no field here carries `leader_flags2`, and every dump prints it 0.
    fn persian_second_capital(&self, who: Player) -> bool {
        if !self.tables.tech_tree.has_tribe_bonus(
            &self.tables.setup,
            &self.tech[who as usize],
            0x17,
        ) {
            return false;
        }
        let own = self
            .cities
            .cities
            .iter()
            .filter(|c| c.alive && c.owner == who && c.capital)
            .count();
        own == 1
            && !self
                .cities
                .cities
                .iter()
                .any(|c| c.alive && c.owner != who && c.was_capital & (1u64 << (who as u32)) != 0)
    }

    /// The console's `finish` on one selected building —
    /// `Console::hurry_action@007c3810`'s building arm with `this != 0`
    /// (item 2474, `docs/GOLDEN.md` §90): a building whose `BuildData` is
    /// not active takes vslot `0x1a8`, `Build::activate(0, 1, 1)`; then
    /// `job_counter += 10000`.
    ///
    /// **The queue arm** (item 2500, `docs/GOLDEN.md` §91; listing
    /// `7c39c9`..`7c3a4b`): between the two, a building the console has
    /// finished and whose queue (a library's is the owner's first library's,
    /// `get_first_library`) is not empty adds to one entry. The head, unless
    /// its counter already equals its own train time — a done head the
    /// original holds — and `get_next_non_unit` finds an entry behind it,
    /// which takes the **head's** train time. The console's form
    /// (`this != 0`, `run_cmd` case `0x51`: `cmpl $0, this; cmovne`) adds
    /// that train time; only the keymap's `this == 0` form adds 10000.
    /// Then `do_queue(0)` on the selected building, at once.
    ///
    /// SEAM: the unit arm (`is(0x15f)`, an Aircraft Carrier, `+0x64 +=
    /// 10000` when its `+0xa0` is set): this crate holds no carrier
    /// production counter. A train that `do_queue(0)` completes is placed
    /// here and its `Produced` dropped, as the original's `do_queue` return
    /// is.
    pub fn cheat_finish(&mut self, b: usize) {
        self.finish_arm(b, false);
    }

    /// The console's **`finish`** — `run_cmd` case `0x4f`, not `hurry`'s
    /// `0x51` (item 2543, `docs/GOLDEN.md` §94; the help string's order is
    /// `finish`, `next objtype`, `hurry`, `bird`: `0x4f`..`0x52`). The same
    /// two arms as [`Sim::cheat_finish`], paid **500000**: the chosen
    /// queue entry's counter takes `+ 500000` (`BuildQueue::set_job_counter`,
    /// `iVar + 500000`) where `hurry` adds a train time, and the building's
    /// own counter takes `+ 500000` where `hurry` adds 10000. Run868's
    /// `0/2007` prints `job_counter 500000` on the frame after, and its
    /// held Special Forces entry completes from 600 as from 5700.
    pub fn cheat_finish_all(&mut self, b: usize) {
        self.finish_arm(b, true);
    }

    fn finish_arm(&mut self, b: usize, all: bool) {
        if !self.buildings[b].active {
            self.activate(b, false, true);
            self.note_wonders(); // `Wonders::init_wonder`, inside the command (§10.2)
        }
        let home = self.queue_home(b);
        if !self.buildings[home].queue.items.is_empty() {
            let target = self.queue_target(home, 0);
            let who = self.buildings[home].owner;
            let q = &self.buildings[home].queue;
            let slot = if q.items[0].job_counter == target {
                let researched = &self.roster.muster[who as usize].researched;
                q.next_research(|ty| !researched[ty]).unwrap_or(0)
            } else {
                0
            };
            self.buildings[home].queue.items[slot].job_counter +=
                if all { 500_000 } else { target };
        }
        self.buildings[b].job_counter += if all { 500_000 } else { 10_000 };
        let mut out = Vec::new();
        self.process_queue(b, &mut out);
    }

    /// `ObjectsData::find_unit(…FILTER_GOV_HERO…)`: a government patriot of
    /// `who` stands somewhere.
    pub(crate) fn gov_hero_exists(&self, who: Player) -> bool {
        (0..self.units.len()).any(|u| {
            self.units[u].alive()
                && self.units[u].owner == who
                && self.unit_tree(u).is_some_and(|t| {
                    self.tables
                        .tech_tree
                        .kind(t)
                        .unit()
                        .is_some_and(|x| x.patriot)
                })
        })
    }

    /// `Build::activate(captured, announce, counted)` — `docs/CITIES.md` §4.
    /// A building type the tree files as a wonder — the test
    /// `Build::activate` and `Build::close` gate the unit-stats flag on.
    pub fn is_wonder_building(&self, ty: usize) -> bool {
        self.tables.build_types[ty].tree.is_some_and(|t| {
            matches!(
                self.tables.tech_tree.kind(t),
                crate::tech::Kind::Building { wonder: true, .. }
            )
        })
    }

    pub fn activate(&mut self, b: usize, captured: bool, counted: bool) {
        let who = self.buildings[b].owner;
        // `Wall::activate@0063e4b0`, ahead of its start test:
        // `ever_seen_completed |= LeaderData +0x6929`, the owner's own ally
        // mask — the finished building has been seen finished by its own
        // side at once, not at the owner's next eighth-frame scan. run622's
        // wonder `1/2022` reads 2 on the block it finishes (item 1452).
        // The stored byte, not the alliance (item 4388: 3, 2, 7 on the sample's start, team 0x17).
        if who < 8 {
            self.buildings[b].ever_seen_completed |= self.stored_ally_mask(who);
        }
        if !self.buildings[b].started {
            self.start_building(b);
        }
        // `Build::activate@00623e20` lines 398/402/443: the economy's dirty
        // flag, so a finished farm pays within eight frames, not 512.
        self.economy_changed(who);
        // `Build::activate@00623e20:132`, ahead of every type's own: the
        // `recharging` a site counted up while it was built (`Wall::
        // do_construct`'s `+0x7a += 1`) starts again from nothing.
        self.buildings[b].recharging = 0;
        let Some(ty) = self.buildings[b].ty else {
            self.buildings[b].active = true;
            self.buildings[b].activated = true;
            self.update_seen_build(b);
            return;
        };
        // `Build::activate@00623e20` line 1240, ungated: `defense += 1` again
        // for a type with arrows, until the next sweep recounts.
        if self.tables.build_types[ty].attack != 0 {
            self.defense_add(who, 1);
        }
        // `Build::activate@00623e20`, entry to `Wall::activate`: the library
        // hand-down and the Chinese Large City founding (`crate::cities::activate`,
        // item 3364). `Wall::activate` is the rest of this function.
        crate::cities::activate::activate_head_steps(
            &mut crate::cities::activate::SimHead { sim: self, b, who },
            i32::from(captured),
            0,
            i32::from(counted),
        );
        // The `Farms` list is joined at *placement* (`Sim::farms_add`), not
        // here — `Farms::add` runs from `Build::init`. This catches a farm
        // the harness stood up from a dump without going through it.
        if self.tables.build_types[ty].ident == Ident::Farm && !self.cities.farm_order.contains(&b)
        {
            self.cities.farm_order.push(b);
        }
        {
            let bd = &mut self.buildings[b];
            bd.active = true;
            bd.activated = true;
            bd.job_counter = 0;
            bd.job_counter_2 = 0;
        }
        self.activate_air_defense_counter(b);
        self.activate_enhancer_byte(b);
        self.terra_cotta_activate(b);
        self.kremlin_activate(b, captured);
        self.forbidden_city_activate(b);
        // `Wall::activate@0063e4b0` line 62, immediately after the active
        // flag: an active military trainer joins the leader's own list
        // (`docs/AI.md` §29). The guard the original spells at the call site
        // — `NO_CITY`, or complete and in a city — is inside.
        self.mil_trainer_open(b);
        // `leader_flags |= 0x2000000 | 0x8000000`: the wall stats go stale —
        // which is how a nomad's other sites lose the ×3 once the first city
        // stands.
        self.cities.wall_stats_dirty[who as usize] = true;
        // `Build::activate@00623e20:1970`: a **wonder** (`TypeIndex`
        // `0x20e..0x21e`, else the type's own test) raises `0x4000000` too,
        // so every unit's line of sight is refreshed at the next
        // `Leader::process`; any other building jumps past it to `00626f11`
        // (`docs/VISION.md` §2).
        if self.is_wonder_building(ty) {
            self.roster.unit_stats_dirty[who as usize] = true;
        }
        // `Build::activate@00623e20:1795`: a finished Colossus (`is(0x20f,
        // 0)`) recomputes its owner's cap, whose last term is
        // `COLOSSUS_POP_CAP` (item 3326, `docs/AI.md` §266).
        if self.is_colossus(ty) {
            self.recompute_pop_caps();
        }
        // `Build::activate`'s wonder count and record, its fort record and
        // `Fort::init`'s count, and the oil-well record — ahead of the city
        // split, captured or not (`crate::leaders::marks`, item 4167).
        self.note_activation_marks(b, ty);
        // `Build::activate` line 560: a dock (not a fort) joins the docks
        // registry — `reg_docks`, the gull's two draws (`docs/TRANSPORT.md`
        // §5.1–§5.2).
        let dock = build::is_dock(&self.tables.build_types, ty);
        if dock && !build::is_fort(&self.tables.build_types, ty) {
            self.dock_open(b);
        }
        if self.building_is_city(b) {
            let capital = !captured && self.city_num(who) == 0;
            let second = !capital && self.persian_second_capital(who);
            let c = self.init_city(who, b, captured, capital);
            // `City::init` → `City::generate_name@00735c90` when
            // `activate`'s first argument is 0: the start city and a city
            // built, never a capture (`docs/LEADERS.md` §1.2).
            if !captured {
                self.generate_city_name(b, c);
            }
            if second {
                self.cities.cities[c].capital = true;
            }
            if !captured {
                self.cities.cities[c].race = Some(who);
                self.cities.cities[c].founder = who;
            }
            if counted {
                self.cities.city_tally[who as usize].built += 1;
            }
            // No `mask_city` here: the city arm goes from `Cities::init_city`
            // to `City::find_buildings` (`00623e20:482`), and the disk is the
            // site's own, laid by `Wall::start`'s `mask_me` at its radius
            // then (`Wall::mask_city`'s callers are `BuildType::mask_me` and
            // `Leader::gain_tech`'s Civic arm alone). A lens an unmask
            // cleared out of that disk stays clear when the city finishes:
            // who 1's city `1/2044` on run2348's 6286 (item 5188,
            // `docs/RECGAME.md` §70).
            self.find_buildings(c);
            self.sync_pop_cities();
            self.sync_territory();
        } else {
            // `Build::activate@00623e20`, lines 160-445: the arm the type's
            // lineage takes after `Wall::activate` — the Temple's border
            // fix, the Senate's capital move (`crate::cities::activate`, item 3364).
            crate::cities::activate::activate_arms_steps(
                &mut crate::cities::activate::SimArms::new(self, b, who),
                i32::from(captured),
                0,
            );
            if build::is_fort(&self.tables.build_types, ty) {
                self.sync_territory();
            }
            // `Build::activate@00623e20`, `LAB_00626ac1`: a finished
            // Colosseum, Eiffel Tower or Tikal zeroes every region's border
            // stamp, as a fort does — the three wonders
            // `compute_reg_territory` asks `has_wonder` for (item 2106).
            if self.is_border_wonder(Some(ty)) {
                self.sync_territory();
            }
        }
        // `Build::activate@00623e20+0x744`: the city's roads want
        // replanning, which is what flags every one of its buildings
        // (`crate::movement::roads` §1). `Build::remove_from_city` is the
        // other writer: Great Lakes 10230's farm (`docs/ROADS.md` §1.2, item
        // 478), run1646 3037's wonder site (item 4322).
        if let Some(c) = self.buildings[b].city
            && self.cities.cities[c].alive
        {
            self.city_regen_roads(c);
        }
        // `Build::activate@00623e20` line 590, and it comes *before* the
        // gather block: a dock, a market or a temple is a wealth slot
        // (`docs/ECONOMY.md`, "The wealth slot, and the thirty it pays").
        self.claim_commerce_slot(b, captured, counted);
        // `Build::activate@00623e20` lines 603–1150, between the two: the
        // building high-water mark, and the nation's free units for a
        // first-of-its-kind building (`crate::cities::nations`, §4.3).
        self.claim_building_high(b, captured, counted);
        // `Build::activate@00623e20` lines 1151–1205: the gather slots, and
        // the bonus for the ones the player has never held.
        self.claim_gather_slots(b, captured, counted);
        self.disband_rival_wonder_sites(b, ty); // lines 1294–1356
        // **The wonder's alert** (item 4605, line 1782, inside `param_2`,
        // `announce`): `ping` -8 at the building, `ping_times` -3, told
        // every console — white to its owner, the owner's neon to the
        // rest. `announce` is not carried; it is taken to be `counted`,
        // the construction's and the cheat's finish (parked 4605b).
        if counted && self.is_wonder_building(ty) {
            use crate::observe::alerts::{EVERYONE, Tint};
            let at = self.buildings[b].pos;
            self.alert(-8, at, 1 << who, Tint::White, -3);
            self.alert(-8, at, EVERYONE & !(1 << who), Tint::Neon(who), -3);
        }
        self.wonder_activation_grants(b, ty); // lines 1803–1951 (item 5021)
        if dock {
            self.check_transport(who); // line 1978 (`docs/TRANSPORT.md` §4)
        }
        // Lines 2024–2025: hits and sight after the wonder's free techs (5021).
        self.update_hits(b);
        self.update_build_los(b);
        // Activation flags the old city's roads before its final upgrade
        // sweep can attach buildings inside the enlarged radius (AI §176).
        if !self.building_is_city(b)
            && let Some(c) = self.buildings[b].city
            && self.cities.cities[c].alive
        {
            self.check_upgrade(c);
        }
        // The function's **last** statement, vtable `+0x174` with `ring =
        // 0`: the finished building lights its whole fog disc
        // (`docs/VISION.md` §2.1, §6).
        self.update_seen_build(b);
    }

    /// **`Build::activate@00623e20` line 590 — the wealth slot, and the
    /// thirty it pays.** This is the block `docs/ECONOMY.md` used to call a
    /// third `do_bonus` "off a separate pair of counters at `+0x8ac` and
    /// `+0x8dc`". They are not a separate pair: `LeaderData +0x8a4` is
    /// `gather_slots` and `+0x8d4` is `gather_slots_high`, so `+0x8ac` is
    /// `gather_slots[2]` and `+0x8dc` its high-water mark. **The wealth slot
    /// nothing here wrote and the thirty wealth nobody paid are one line.**
    ///
    /// The kinds are three, and the first is a vtable call the decompiler
    /// leaves as `(**(code **)(**(int **)&this->field_0x18 + 0x108))()`:
    /// `ObjectData::is_dock@004711e0` is that call and nothing else, so slot
    /// `+0x108` on the type is `is_dock`. Then `is(MARKET)` and
    /// `is(TEMPLE)`, spelled out.
    ///
    /// The shape is the gather block's exactly — claim always, pay only past
    /// the mark and only away from frame 0 — and `Build::close@00628980`
    /// line 107 is the mirror, inside the same guard as the gather slots'.
    fn claim_commerce_slot(&mut self, b: usize, captured: bool, counted: bool) {
        if !self.commerce_slot(b) {
            return;
        }
        let who = self.buildings[b].owner as usize;
        let i = crate::economy::Resource::Wealth.index();
        let ledger = &mut self.economy.ledgers[who];
        ledger.gather_slots[i] += 1;
        if ledger.gather_slots[i] > ledger.gather_slots_high[i] {
            ledger.gather_slots_high[i] = ledger.gather_slots[i];
            if self.frame != 0 && !captured && counted {
                // `do_bonus(this, 2, 0x1e)` — a literal thirty, not a
                // `Constants` slot, through the same German multiplier the
                // gather bonuses take.
                let mut amount = 30;
                if self.cities.nation[who].germans {
                    amount = (self.tables.tuning.german_completion_bonus + 100) * amount / 100;
                }
                self.economy.ledgers[who].bucket[i] += amount;
            }
        }
    }

    /// The three kinds `claim_commerce_slot` counts: a dock, a market or a
    /// temple.
    fn commerce_slot(&self, b: usize) -> bool {
        let Some(ty) = self.buildings[b].ty else {
            return false;
        };
        build::is_dock(&self.tables.build_types, ty)
            || matches!(
                self.tables.build_types[ty].ident,
                Ident::Market | Ident::Temple
            )
    }

    /// `Build::activate`'s tail: a finished gather building's slots join the
    /// leader's running count, and whatever part of them is past the
    /// high-water mark is paid for — `Build::do_bonus`
    /// (`docs/ECONOMY.md`, "What a finished gather building pays").
    ///
    /// The slots are claimed whatever the frame and whoever asked, because
    /// the counter is the player's inventory; only the *payment* is gated,
    /// on `frame != 0`, on the building not arriving by capture, and on the
    /// caller counting it — which is what keeps a dump's own buildings and
    /// the frame-0 setup from paying.
    fn claim_gather_slots(&mut self, b: usize, captured: bool, counted: bool) {
        let Some(r) = self.gather_good(b) else { return };
        let who = self.buildings[b].owner as usize;
        let slots = self.buildings[b].gather_max.unwrap_or(0);
        let i = r.index();
        let ledger = &mut self.economy.ledgers[who];
        ledger.gather_slots[i] += slots;
        let fresh = ledger.gather_slots[i] - ledger.gather_slots_high[i];
        if fresh > 0 {
            ledger.gather_slots_high[i] = ledger.gather_slots[i];
            if self.frame != 0 && !captured && counted {
                let mut amount = crate::economy::completion_bonus(&self.tables.tuning, r, fresh);
                if self.cities.nation[who].germans {
                    amount = (self.tables.tuning.german_completion_bonus + 100) * amount / 100;
                }
                self.economy.ledgers[who].bucket[i] += amount;
            }
        }
        // **And the pasture is stocked.** `LAB_00625a36` — the fall-through
        // from `do_bonus(0, FOOD_BONUS_FOR_FARM)` — and the `iVar18 == 0`
        // arm of `switchD_006259b5_caseD_2`, the label every *un*paid exit
        // above jumps to, are the same call: whatever the bonus did or did
        // not do, a finished **food** gather building runs
        // `Farms::add_animals`, and there a pasture costs twenty draws
        // (`crate::cities::farms::Sim::farm_stock_pasture`).
        //
        // **Not at frame 0**, which is where this crate parts from the
        // original and does so knowingly: the original's starting farms are
        // stood up inside `Setup::build_empire` with `Game::frame` still 0 —
        // the same test the bonus is gated on one line above — and they do
        // stock there. The harness does not replay the setup stream, so a
        // pasture that already exists at frame 0 is stood up from the
        // capture's own trace instead (`Sim::farm_add_animals`, `docs/SYNC.md`
        // §3.11) and this call would double it. A start *built* from the
        // lobby walks that stream (`CitiesState::walks_setup`, `docs/START.md` §2
        // step 7), and there the five are drawn where the original draws
        // them.
        if matches!(r, crate::economy::Resource::Food)
            && (self.frame != 0 || self.cities.walks_setup)
        {
            self.farm_stock_pasture(b);
        }
    }

    /// `Object::disband(full)`: the building goes back; the refund is the
    /// fraction not yet built, or the whole price. The steps are
    /// [`crate::units::disband::disband_steps`], swept against the original
    /// (item 3346), and the prices are read inside them, after the close,
    /// as the original reads them (item 3516).
    pub fn disband_building(&mut self, b: usize, full: bool) {
        if !self.buildings[b].alive {
            return;
        }
        crate::units::disband::disband_steps(
            &mut crate::units::disband::SimDisband { sim: self, b },
            i32::from(full),
        );
    }

    /// `Object::die` on a building: close it and keep the slot while the
    /// garrison streams out, and while its rounds fly
    /// ([`Sim::hold_dead_building`]).
    pub fn die_building(&mut self, b: usize) {
        self.close_building(b, false);
        self.hold_dead_building(b);
    } // twin of Wall::die

    /// `Build::close@00628980:183-187`: for any reason but 5 the cell under
    /// the building's position takes [`cell::CLOSED`], which the AI's
    /// placement reads (`docs/AI.md` §168). The cell is the position's own,
    /// `div_3_table[(pos ^ 0x63637) >> 8]` on each axis.
    pub(crate) fn mark_closed_cell(&mut self, b: usize) {
        let c = self.buildings[b].pos.cell();
        let mut d = self.world.cell_data(c);
        d.flags |= cell::CLOSED;
        self.world.set_cell_data(c, d);
    }

    /// Whether a building type is the Colossus (`is(0x20f, 0)`), by the
    /// wonder line's own type id.
    /// `is(0x21e, 0)`, the Space Program's line (`SPACEPROGRAM`).
    fn is_space_program(&self, ty: usize) -> bool {
        let line = &self.tables.tech_tree.roles.wonder_line;
        self.tables.build_types[ty]
            .tree
            .is_some_and(|t| line.get(crate::tech::wonder::SPACE_PROGRAM) == Some(&t))
    }

    fn is_colossus(&self, ty: usize) -> bool {
        let line = &self.tables.tech_tree.roles.wonder_line;
        self.tables.build_types[ty]
            .tree
            .is_some_and(|t| line.get(crate::tech::wonder::COLOSSUS) == Some(&t))
    }

    /// `Build::clean_queue@00620b60` on a building's own queue: every entry
    /// off, each refunded when `refund` is set, and each one's queued count
    /// taken down — a technology's under its own type
    /// ([`Sim::untrack_item`]; item 3969).
    pub(crate) fn clean_queue(&mut self, b: usize, refund: bool) {
        let who = self.buildings[b].owner;
        let mut ledger = std::mem::take(&mut self.economy.ledgers[who as usize]);
        while !self.buildings[b].queue.items.is_empty() {
            if let Some(item) = self.buildings[b].queue.unqueue(0, refund, &mut ledger) {
                self.untrack_item(who, &item);
            }
        }
        self.economy.ledgers[who as usize] = ledger;
    }

    /// **A closing first library hands its queue to the next**
    /// (`Build::close@00628980:468`–`:521`, item 3969, `docs/GOLDEN.md`
    /// §175). The building is already out of its city, so
    /// `get_first_library` names the owner's next library: with none, the
    /// queue is cleaned with a refund (`clean_queue(1)`); with one, every
    /// entry is appended to that library's queue as it stood — progress,
    /// price and all — and no count moves. A Disband at the head stays
    /// behind (`0x29a` at index 0) and closes with the building.
    fn hand_off_library_queue(&mut self, b: usize) {
        let who = self.buildings[b].owner;
        let Some(next) = self.first_library(who) else {
            self.clean_queue(b, true);
            return;
        };
        // The closing library's own array is left as it stood: `queued`
        // drops, the slots keep their bytes ([`Queue::vacated`]).
        let items = std::mem::take(&mut self.buildings[b].queue.items);
        let keep = usize::from(items.first().is_some_and(|i| i.disband));
        let q = &mut self.buildings[b].queue;
        let mut raw: Vec<_> = items[keep..].to_vec();
        raw.append(&mut q.vacated);
        q.vacated = raw;
        q.items.extend(items[..keep].iter().cloned());
        for item in items.into_iter().skip(keep) {
            self.buildings[next].queue.lay(item);
        }
    }

    /// `Build::close` / `Wall::close`. `silent` is reason 5, a transfer:
    /// the footprint stays marked for the copy that replaces it; otherwise
    /// reason 1, a building's ordinary close. [`Sim::close_building_for`]
    /// takes the reason itself.
    pub fn close_building(&mut self, b: usize, silent: bool) {
        self.close_building_for(b, if silent { 5 } else { 1 });
    }

    /// **`Build::close@00628980(reason, -1, 0)`, the reason kept** (item
    /// 4572, `docs/RECGAME.md` §12.3). Reason 5 is a transfer
    /// (`silent`). Reason 0 is the one an unstarted building's disband
    /// (`disband_steps`' `close(0, -1, 0)`) and the scripts'
    /// `destroy_building@009f6fc0` (`Build::close`, vslot `0x150`, with
    /// `(0, -1, 0)`) pass. It differs from an ordinary close in the sim at
    /// one place, `Wall::close@0063f6e0:156`: no `refresh_nearby_tiles`. The
    /// other reason-0 tests are the destroy particle (`:27`, drawn only)
    /// and `Object::close@00647160:34`, whose arm gives a building
    /// `remove_from_world` on every reason.
    pub fn close_building_for(&mut self, b: usize, reason: u8) {
        let silent = reason == 5;
        if !self.buildings[b].alive {
            return;
        }
        let who = self.buildings[b].owner;
        // `Build::close@00628980`'s entry (`0x628a2d`, the listing; the
        // decompile's `pLStack_38`): whether this building is the owner's
        // first library, asked before anything closes. Only that one hands
        // its queue on below.
        let was_first_library = self.buildings[b].is_library && self.first_library(who) == Some(b);
        // `Build::close@00628980` line 59, its first act: `defense -= 1`
        // for a type with arrows.
        if self.buildings[b]
            .ty
            .is_some_and(|t| self.tables.build_types[t].attack != 0)
        {
            self.defense_add(who, -1);
        }
        // `Build::close@00628980` line 95: the economy's dirty flag.
        self.economy_changed(who);
        // `clean_queue(refund)` — `Build::close@00628980:78`–`:87`, for
        // anything but a library; a library's queue waits for the hand-off
        // at the close's end.
        if !self.buildings[b].is_library {
            self.clean_queue(b, !silent);
        }
        // `Wall::close@0063f6e0:40`: a started building's hidden tiles
        // clear on every reason; `refresh_nearby_tiles` below gives the
        // neighbours theirs back (item 4136).
        if self.buildings[b].started {
            self.mark_behind_tiles(b, false);
        }
        if self.buildings[b].started && !silent {
            self.mask_building(b, false);
        } else {
            self.start_me_release(b);
        }
        // `Object::close@00647160:24`–`:31`: an occupied building that is
        // no hangar defers its ejection (`eject_contents(1, −1, 0, 1)`);
        // **a hangar kills what it holds** (`kill_contents`; item 4873,
        // ledger A-8). run1853's packet (logger frame 5182): `close` on
        // who=1's Airbase `1/2011` (TI 447) reaches `kill_contents` from
        // `close+0x61` and `die_uber` once, on the MiG `1/36` (TI 299)
        // parked inside, and never `eject_contents`.
        if !self.buildings[b].garrison.is_empty() {
            if self.buildings[b].ty.is_some_and(|t| self.is_hangar(t)) {
                self.kill_garrison(b);
            } else {
                self.buildings[b].eject_pending = true;
            }
        }
        // `Build::close`'s `close_fort` and `close_oil_well`: the records
        // the activation took, given back (`crate::leaders::marks`).
        self.give_back_marks(b);
        // `Build::close` line 227: a dock leaves the registry while the
        // object is still flagged in use (`docs/TRANSPORT.md` §5.3).
        self.dock_close(b);
        // `Build::close@00628980` line 99, inside the same `flags & 4` guard:
        // an active military trainer leaves the leader's list
        // (`docs/AI.md` §29).
        if self.buildings[b].active {
            self.mil_trainer_close(b);
        }
        // `Build::close@00628980` line 104, inside the same `flags & 4`
        // guard that gates the wall stats: an **active** gather building
        // gives its slots back. The high-water mark does not follow it
        // down, which is what makes a rebuild free of bonus.
        if self.buildings[b].active
            && let Some(r) = self.gather_good(b)
        {
            let slots = self.buildings[b].gather_max.unwrap_or(0);
            self.economy.ledgers[who as usize].gather_slots[r.index()] -= slots;
        }
        // `Build::close@00628980` line 107, three lines below the gather
        // slots and inside the same guard: a dock, a market or a temple
        // gives its wealth slot back too, and the mark stays where it is.
        if self.buildings[b].active && self.commerce_slot(b) {
            let i = crate::economy::Resource::Wealth.index();
            self.economy.ledgers[who as usize].gather_slots[i] -= 1;
        }
        if !silent {
            self.mark_closed_cell(b);
        }
        self.give_back_gather_tiles(b);
        if self.building_is(b, Ident::Farm) {
            self.close_pasture_animals(b);
        }
        self.buildings[b].alive = false;
        // `Object::close@00647160` → `remove_from_world`: a building's type
        // never blocks while dead (`blocks_while_dead`, type slot `+0x120`,
        // is `UnitTypeData`'s alone), so it leaves its cell's chain here
        // (`docs/COLLISION.md` §3.2).
        self.object_chain_remove(crate::combat::Obj::Building(b));
        // `Wall::close@0063f6e0:156`, after `Object::close`, for a reason
        // other than 0 and 5: the active neighbours mark what they hide
        // again (item 4136). Reason 0, a foundation's disband or a script's
        // `destroy_building`, refreshes nothing (item 4572: run1796's 4989,
        // who=2's Barracks foundation o 2014 disbanded beside who=1's 2016).
        if reason != 0 && reason != 5 {
            self.refresh_nearby_tiles(b);
        }
        // `Wall::close:155` → `Object::close@00647160`: an active object's
        // close ends with `hold_frames = 0x1e`, so the number is not
        // `find_free`'s for thirty frames (`docs/COMBAT.md` §59.3). The
        // script's probe-and-destroy of a Woodcutter's Camp on run970b's
        // 1176 leaves 2009 held, and the replacement is 2010.
        self.buildings[b].hold_frames = Self::CLOSE_HOLD;
        self.buildings[b].damage = 0; // `Object::close`'s `+0x24 = 0` (`docs/ORDERS.md` §5.6)
        self.buildings[b].health = 0;
        self.cities.wall_stats_dirty[who as usize] = true;
        // `Build::close@00628980:319`: a wonder's close raises `0x4000000`
        // beside `Wonders::close_wonder` (`docs/VISION.md` §2) — **only for
        // a wonder that holds its slot** (item 4540). The arm is gated on
        // `BuildData::wonder` (`+0x76`) `>= 0` (`close:315`), which
        // `Build::init@00629740:53` writes −1 and only `Build::activate`'s
        // `Wonders::init_wonder` (`activate:1269`) makes a slot; `close:369`
        // puts −1 back. So an unfinished wonder site's close — the losing
        // seat's, when another finishes the same wonder — raises nothing:
        // run1742's 5408, who=1's site closes as who=2's activates, and
        // theirs' `leader_flags` byte 3 reads `0a` where this read `0e`.
        // `active` is that slot here, as `forbidden_city_close` reads it.
        let holds_slot = self.buildings[b].active
            && self.buildings[b]
                .ty
                .is_some_and(|t| self.is_wonder_building(t));
        if holds_slot {
            self.roster.unit_stats_dirty[who as usize] = true;
        }
        // `close:316`, the same arm: `Wonders::close_wonder` clears the
        // entry and walks the owner's `wonder_mark` down now, not at the
        // objects' pass end (item 4692).
        self.close_wonder(who, b);
        // `close:330`–`367`, the same arm: a border wonder on a cell with a
        // region fixes the borders (`0x628f80`; item 5066, `docs/ATTRITION.md`,
        // "What restarts the border pass": row 97's Tikal `2/2030` on 5028).
        if holds_slot && self.is_border_wonder(self.buildings[b].ty) {
            let cell = self.buildings[b].pos.cell();
            if self.world.region_of(cell).is_some() {
                self.sync_territory();
            }
        }
        // **A finished Space Program's close resyncs the fog** (item 5234,
        // `docs/RECGAME.md` §113): `Build::close@00628980:376`–`:395`, in the
        // wonder-type arm and past the slot's, gated on `is_active` (the
        // `flags & 4` local at `0x6289e5`, tested at `0x628fce`; its zero arm
        // is `remove_unbuilt_wonder`). When the building is the Space Program
        // (`is(0x21e, 0)`), and its owner holds no `REVEAL_ENEMY_BONUS` and no
        // Fouché (`LeaderData +0x59e4`), the owner's `leader_flags & 0x800`
        // clears (derived here, [`Sim::sees_every_unit`]) and
        // `GameDaemon::update_all_seen` runs at once, mid-close: the
        // building is already closed (`Wall::close` above), and what the
        // closes after it hand over is still its old owner's. Row 103's
        // `7/2003`, a capture's member, closes so on 15424, after its copy
        // `6/2067` activated.
        if self.buildings[b].active
            && self.buildings[b]
                .ty
                .is_some_and(|t| self.is_space_program(t))
            && !self.holds_bonus(who, self.tables.tech_tree.roles.reveal_enemy_preq)
            && !self.fouche_stands(who)
        {
            self.update_all_seen();
        }
        self.forbidden_city_close(b);
        // `Build::close@00628980:326`–`328`: so does a Colossus closed, in
        // the same `wonder >= 0` arm; `0x20f` is inside the arm's type range,
        // so its slot is its activation alone.
        if self.buildings[b].active && self.buildings[b].ty.is_some_and(|t| self.is_colossus(t)) {
            self.recompute_pop_caps();
        }
        self.trace.removed.push(b);
        self.forget(Obj::Building(b));
        let mut temple_fixed = false;
        if self.building_is_city(b) {
            if let Some(c) = self.buildings[b].city
                && self.cities.cities[c].alive
                && self.cities.cities[c].building == b
            {
                self.close_city(c, self.cities.capturing);
            } else {
                // **The `is a city` arm fixes the borders, built or not**
                // (item 4561, `docs/RECGAME.md` §12.3): `Build::close@00628980`
                // at `0x628b97` tests `SubObjectData::flags & 0x20`, which
                // `SubObject::init` sets on the whole `VILLAGE` lineage from
                // placement, and its arm calls `Region::fix_borders` at
                // `0x628bd3` after the optional `close_city` (`city >= 0`,
                // `0x628bbe`) — unconditionally. So an unbuilt site's close
                // restarts the border pass from every region's first cell,
                // and the next frame's `check_borders` zeroes each leader's
                // `reg_terr` and every city's `bordering` there. Row 43's
                // who=2 Village site at (27, 25) closes on frame 3221
                // (state 3222); theirs' who=1 `reg_terr[1]` reads 130 on 3223,
                // the restarted pass's first frame. `close_city` ends in its
                // own fix, so the arm above needs no second.
                self.sync_territory();
            }
            self.remask_other_cities(b);
        } else {
            // An active Temple in a city fixes the borders there already.
            temple_fixed = self.buildings[b].active && self.buildings[b].city.is_some();
            self.remove_from_city(b);
        }
        // `Build::close@00628980:211`–`:222`: a fort's close fixes the
        // borders through `Forts::close_fort`, called only when its fort
        // index (`+0x78`) is set — and `Build::activate`'s `init_fort` is
        // that index's one writer, so an unbuilt site
        // (`remove_unbuilt_fort`) fixes nothing (item 3901, `docs/GOLDEN.md`
        // §157). `close_fort`'s own gate, a region under the fort's cell,
        // is every land cell's.
        if self.buildings[b].active
            && self.buildings[b]
                .ty
                .is_some_and(|t| build::is_fort(&self.tables.build_types, t))
        {
            self.sync_territory();
        }
        // **Every Temple's close fixes the borders, built or not** (item
        // 4607, `docs/RECGAME.md` §13.5): `Build::close@00628980` at
        // `0x628d28`..`0x628d5b` tests `is(0x1b5)` (TEMPLE) after the fort
        // and dock arms and zeroes every region's resume index inline,
        // `fix_all_borders`' own loop. Nothing else gates it. Row 133's
        // who=2 Temple site `2/2009`, razed on frame 2295, restarts theirs'
        // pass, and on 2297 who=0's `reg_terr[1]` reads 0 there.
        if !temple_fixed && self.building_is(b, Ident::Temple) {
            self.sync_territory();
        }
        if was_first_library && !self.buildings[b].queue.items.is_empty() {
            self.hand_off_library_queue(b);
        }
        self.economy_changed(who);
        // `Build::close` line 562: the last dock lost revokes the level
        // (`docs/TRANSPORT.md` §4).
        if self.buildings[b]
            .ty
            .is_some_and(|t| build::is_dock(&self.tables.build_types, t))
        {
            self.check_transport(who);
        }
    }

    // ------------------------------------------------------------------
    // Every frame
    // ------------------------------------------------------------------

    /// `Wall::process` and the head of `Build::process` this mechanic owns:
    /// the under-attack decay, the helpers reset, the building's own
    /// attrition, deferred ejection and a hangar's launch. Returns whether
    /// the building goes on to [`Sim::process_building_tail`].
    ///
    /// **`Build::process@0061edf0`'s order** (twenty-fourth pass, group 18;
    /// A8 rows 20–22): this head, then the tower's attack
    /// ([`Sim::process_building_combat`]), then `do_queue`, then the gather
    /// re-entries, then the tail — the city block and the road replan. `Sim::tick`
    /// runs the five per building.
    pub(crate) fn process_building(&mut self, b: usize, frame: i64) -> bool {
        // `Objects::process_all@0065dce0`'s building band: a dead building
        // whose hold is not zero lets a squad out when it is ejecting
        // (`build_masks & 0x4000`), then loses one frame of the hold.
        if !self.buildings[b].alive {
            if self.buildings[b].hold_frames != 0 {
                if self.buildings[b].eject_pending {
                    self.process_ejection(b);
                }
                self.buildings[b].hold_frames -= 1;
            }
            return false;
        }
        // **`Wall::process@00640450`'s first statement**, on the game's own
        // frame and not the building's phase: every eighth frame, on the one
        // whose low three bits are the owner's player number, a building
        // asks who has looked at it (`docs/VISION.md` §6.1), and first
        // quarters its `targeted` count (`ObjectData +0x3d`, signed toward
        // zero; `docs/COMBAT.md` §68.3). run368's packet holds the human's
        // city at 0 on logger frame 4688, where a count that never decayed
        // read 31.
        if frame != 0 && frame & 7 == i64::from(self.buildings[b].owner) {
            self.buildings[b].targeted /= 4;
            self.check_ever_seen(b, false);
        }
        let phase = self.buildings[b].phase(frame);
        if phase & 31 == 0 {
            let bd = &mut self.buildings[b];
            if bd.under_attack & 0x1 != 0 {
                bd.under_attack &= !0x1;
            } else {
                bd.under_attack &= !0x2;
            }
        }
        // The site recruiter (`crate::cities::site_recruit`, `docs/AI.md` §69), in
        // the same 32-frame block as the decay and **ahead of** the helpers
        // reset below, so it reads the builders the site had last frame.
        if phase & 31 == 0
            && !self.buildings[b].active
            && !self.cities.nation[self.buildings[b].owner as usize].human
        {
            if self.oil_platform_abandoned(b, frame) {
                return false;
            }
            self.site_recruit(b);
        }
        // `Wall::process@00640450`: `helpers` nonzero sets `build_masks
        // |= 0x400`, zero clears it, and `helpers` is zeroed.
        self.buildings[b].had_helpers = self.buildings[b].helpers != 0;
        self.buildings[b].helpers = 0;
        // A building in enemy territory bleeds.
        let who = self.buildings[b].owner;
        if self.enemy_territory_step(phase)
            && !self.cities.nation[who as usize].disable_building_attrition
            && self.enemy_land_revealed(b)
        {
            // `attrition_stamp3` (`Wall::process@00640450`, `docs/LEADERS.md`
            // §5.2): an unstarted site's disband re-stamps every time; a
            // started building stamps a zero word only when it survives.
            if !self.buildings[b].started {
                self.disband_building(b, false);
                self.note_building_bleed(who, frame, true);
                return false;
            }
            self.building_attrition(b, frame);
            if !self.buildings[b].alive {
                return false;
            }
            self.note_building_bleed(who, frame, false);
        }
        if !self.buildings[b].active {
            return false;
        }
        // `Build::process@0061edf0`'s first statement past the gate: the
        // heal's clock (`ObjectData::healing`) loses a frame.
        if self.buildings[b].healing != 0 {
            self.buildings[b].healing -= 1;
        }
        if self.buildings[b].eject_pending {
            self.process_ejection(b);
        }
        // `Build::process@0061edf0`'s `build_masks & 8`: a hangar launches
        // (`crate::air`, `docs/ORDERS.md` §38.3, item 836).
        if self.buildings[b].ty.is_some_and(|t| self.is_hangar(t)) {
            self.do_launch(b);
        }
        true
    }

    /// The head and the tail with no queue or tower between — what a test
    /// that watches only the building's own block wants.
    #[cfg(test)]
    pub(crate) fn process_building_whole(&mut self, b: usize, frame: i64) {
        if self.process_building(b, frame) {
            self.process_building_tail(b, frame);
        }
    }

    /// The tail of `Build::process@0061edf0`, **after** the building's own
    /// `do_queue` (group 18; A8 row 22): the city block — the 200-frame
    /// attack decay, the capture re-test, the assimilation tick and the
    /// heal — and the road replan, the function's last statement.
    pub(crate) fn process_building_tail(&mut self, b: usize, frame: i64) {
        const CITY_ATTACK_DECAY: i64 = 200;
        let phase = self.buildings[b].phase(frame);
        if !self.buildings[b].alive {
            return;
        }
        // **The city's under-attack decay** (`Build::process@0061edf0`,
        // `docs/COMBAT.md` §69): on a city building with a city, every 200
        // frames of its own phase, `CITY_ATTACKING` goes first and
        // `CITY_UNDER_ATTACK` — the heal's veto — on the tick after, so a
        // city heals from 200 to 400 frames after its last hit.
        if phase % CITY_ATTACK_DECAY == 0
            && self.building_is_city(b)
            && let Some(c) = self.buildings[b].city
        {
            let cd = &mut self.cities.cities[c];
            if cd.attacking {
                cd.attacking = false;
            } else {
                cd.no_heal = false;
            }
        }
        // The capture re-test, twice a second, with the nearest enemy land
        // unit `find_unit` walks to within sixteen tiles.
        let mut enemy_near = false;
        if phase & 63 == 0 && self.capture_eligible(b) {
            let best = self.capture_enemy_near(b);
            enemy_near = best.is_some();
            if let Some(u) = best
                && self.check_capture(b, u)
            {
                return;
            }
        }
        if phase & 63 == 0 && !enemy_near {
            self.city_repair_recruit(b);
        }
        if self.building_is_city(b)
            && let Some(c) = self.buildings[b].city
            && self.cities.cities[c].alive
        {
            self.assimilation_tick(c, frame);
            // The city heal.
            let bd = &self.buildings[b];
            if bd.damage != 0
                && self.cities.cities[c].race == Some(bd.owner)
                && !self.cities.cities[c].no_heal
                && self.tables.tuning.city_heal_rate > 0
                && phase % i64::from(self.tables.tuning.city_heal_rate) == 0
            {
                let level = self.city_level_of(c);
                self.repair_building(b, level);
            }
            // The bell's all-clear, under the same veto (item 4560).
            self.city_all_clear_due(b, c, frame);
        }
        // **`Build::process@0061edf0`'s last statement**, and it is below
        // the `is_active` gate — which is the function's *second*, inlined
        // as `field_0x8 & 4` (`WallData::is_active@00472350` is exactly
        // that expression) and taken the moment `Wall::process` returns. A
        // building that is still a site therefore never replans its roads,
        // however the flag was set; the flag simply stays until the site
        // finishes. This crate ran the replan beside the helpers reset,
        // above the gate, and East Indies 8193 is the frame that says so
        // (`crate::movement::roads` §1, `docs/ROADS.md` §1.1).
        self.regen_roads_due(b, frame);
    }

    /// `Wall::process`'s enemy-territory hit: eight hits through
    /// `take_damage` with the attrition flag.
    fn building_attrition(&mut self, b: usize, frame: i64) {
        let hit = crate::combat::Sixteenths {
            whole: build::ENEMY_TERRITORY_DAMAGE,
            frac: 0,
        };
        self.damage_building(b, hit, None, frame, true);
    }

    /// `Build::repair_damage(amount)`.
    pub fn repair_building(&mut self, b: usize, amount: i32) {
        let bd = &mut self.buildings[b];
        let hits = bd.hits_now();
        bd.damage = bd.damage.clamp(0, hits);
        bd.damage_frac = 0;
        bd.damage = (bd.damage - amount).max(0);
        bd.sync_health();
    }

    // ------------------------------------------------------------------
    // Capture
    // ------------------------------------------------------------------

    /// The capture re-test's search (`Build::process@0061edf0:649`):
    /// `find_unit(building, SEARCH_ENEMY, who, 0xc00, 0, FILTER_DOMAIN 0)`,
    /// the nearest enemy land unit by [`Sim::find_unit_walk`] (item 5177):
    /// the last of a tie in walk order, and while `total_units` reaches
    /// ring 4's count, only the ring's cells, which miss the disc's cell
    /// (3, 4) off. Gaia is out of `find_unit`'s space, so a sheep cannot
    /// capture.
    pub(crate) fn capture_enemy_near(&self, b: usize) -> Option<usize> {
        let who = self.buildings[b].owner;
        self.find_unit_walk(self.buildings[b].pos, 16 * UNITS_PER_TILE, |i| {
            let u = &self.units[i];
            u.alive()
                && u.on_map
                && self.is_enemy(who, u.owner)
                && matches!(u.kind.domain, crate::territory::attrition::Domain::Land)
        })
        .map(|(_, u)| u)
    }

    /// `BuildData::check_capture_eligible`: a city building, active, at zero.
    ///
    /// The original asks `level > 5` with `flags & 0x20` set and `> 4` with
    /// it clear. No building passes the lineage test with it clear: the bit
    /// is set at `SubObject::init` from that same test and never cleared on
    /// a live building, and 1,528 of 1,528 lineage buildings on the 196
    /// readable packets hold it (item 5174, ledger A-10, `docs/CITIES.md`
    /// §7.1). So `> 5` of every lineage building is the whole predicate.
    pub fn capture_eligible(&self, b: usize) -> bool {
        let bd = &self.buildings[b];
        bd.alive
            && bd.active
            && self.building_is_city(b)
            && health_level(bd.hits_now(), bd.damage) > 5
    }

    /// `Cities::capture_city(A, c, O)`: the hand-over. Returns the new city's
    /// index. `docs/CITIES.md` §7.3.
    pub fn capture_city(&mut self, a: Player, c: usize, o: Player) -> Option<usize> {
        if !self.cities.cities[c].alive {
            return None;
        }
        let was_capital = self.cities.cities[c].capital;
        // `capture_city@00733380:1157`: the old record's building (`+8`),
        // which `:1170` unhooks from its city below.
        let centre = self.cities.cities[c].building;
        // The head — entry to `City::find_buildings` — is
        // `capture_view::capture_city_steps`, swept against the original
        // (item 3362); the failed-swap arm below is not.
        let (head, to_close, masks) = {
            let members = self.cities.cities[c].members.clone();
            let mut view = SimCapture {
                sim: self,
                members,
                to_close: Vec::new(),
                masks: Vec::new(),
            };
            let head = capture_city_steps(&mut view, a, c, o);
            (head, view.to_close, view.masks)
        };
        let (newcity, mut base) = (head.newcity, head.base);
        let mut to_close: Vec<usize> = to_close;
        if newcity.is_none() {
            base = 0;
            for m in self.cities.cities[c].members.clone() {
                if self.buildings[m]
                    .ty
                    .is_some_and(|t| !self.tables.build_types[t].has(flags::NO_CITY))
                {
                    to_close.push(m);
                    base += 25;
                }
            }
        }
        self.plunder_on_capture(a, o, c, base, was_capital);
        // The two capital calls (`docs/LEADERS.md` §11), before the old record closes.
        self.capture_capital_calls(o, a, c, was_capital, newcity);
        // The closes carry the captor to `Leader::lost_a_city` (§10.2).
        // The loop skips a city centre (`flags & 0x20`): members close while
        // the old city is open, so a library still its city's cleans or hands
        // on its queue (CITIES §7.3 step 6, item 4466); the centre closes last.
        self.cities.capturing = Some(a);
        let mut old_centre = None;
        for b in to_close {
            if self.building_is_city(b) {
                old_centre = Some(b);
                continue;
            }
            if self.buildings[b].alive {
                if !self.buildings[b].active {
                    self.disband_building(b, false);
                } else {
                    self.close_building_for(b, self.capture_close_reason(a, b));
                }
            }
        }
        // The old record, with the members that stayed in its chain
        // (item 4568, `docs/RECGAME.md` §12.3): `capture_city@00733380:1157`
        // calls `City::close@00737550` on the chain as the closes above left
        // it, each `Build::close` having unlinked its own building, and
        // `City::close` walks what remains by `city_down` (`+0x74`) and sends
        // every live non-centre one to `Build::find_city`. Row 83's who=2
        // Barracks `2/2036` stays its owner's when city `2/2020` falls on
        // frame 3644, and theirs' state 3645 has it at the tail of who=2's
        // city 1, `2/2029`'s `city_down` 2036, where a cleared list left it
        // on the dead slot 2.
        self.remask_swapped(masks);
        if self.cities.cities[c].alive {
            self.close_city(c, Some(a));
        }
        // **`capture_city@00733380:1170`: the old centre's city is −1
        // before it closes** (`+0x72 = 0xffff`, item 5197, `docs/RECGAME.md`
        // §84). A round it fired lands priced on the closed slot (COMBAT
        // §7.1), and `BuildData::attack@0062e610`'s garrison terms are
        // gated on `flags & 0x20 && city >= 0`: row 45's captured Town
        // `6/2062` (type 415, Obsidian held) strikes the Light Horse
        // `5/128` on 7966 at 90, not 100 — 5 where the kept city made 6.
        self.buildings[centre].city = None;
        // `:1171`–`:1172`: the old centre's `close(5)`.
        if let Some(b) = old_centre
            && self.buildings[b].alive
        {
            self.close_building(b, true);
        }
        self.cities.capturing = None;
        if let Some(nc) = newcity {
            let nb = self.cities.cities[nc].building;
            self.update_hits(nb);
            let bd = &mut self.buildings[nb];
            bd.damage = bd.hits_now() - 10;
            bd.sync_health();
            // `capture_city:1186`, after the damage: the `+0x160`.
            self.update_build_los(nb);
            self.sync_pop_cities();
            self.sync_territory();
        }
        newcity
    }

    /// `City::capture(new, old, c, A, o)`: the record hand-over.
    pub(crate) fn city_capture_record(&mut self, newcity: usize, old: usize, a: Player, n: usize) {
        let o = self.cities.cities[old].owner;
        let oldc = self.cities.cities[old].clone();
        let friendly = o == a || self.is_ally(a, o);
        let assimilate_now = friendly || self.cities.nation[a as usize].global_government;
        self.capture_carry_flags(newcity, old, a);
        let nc = &mut self.cities.cities[newcity];
        nc.owner = a;
        nc.building = n;
        nc.attack_stamp = self.frame;
        nc.raid_stamp = self.frame;
        nc.scouted = oldc.scouted;
        nc.reg = oldc.reg;
        nc.founder = oldc.founder;
        nc.race = if assimilate_now { Some(a) } else { oldc.race };
        nc.was_capital = oldc.was_capital;
        nc.pop = oldc.pop;
        // **A friendly capture carries the old bit** (item 4873, ledger
        // A-9): `City::capture@00736c40`'s listing at `736e27`..`736e6d`
        // writes the old `flags & 0xf13f` — `0x100` among the bits kept —
        // and ORs `0x100` only when the previous owner is neither the
        // captor nor a mutual ally. run1853's packet (logger frame 5182):
        // who=1's city 6 (building 2067, race 2) holds `0x1109`; the
        // original's `capture` into a spare record with the captor 1
        // writes `0x1109`, and `0x1009` with the bit poked off.
        nc.unassimilated = oldc.unassimilated || !friendly;
        // `City::capture@00736c40:77`–`84`: the eight `traded_with` words
        // come across (item 4463: run1724's Inca capital, taken on 3887,
        // `traded_with[4]` 2 in the original's new record and 0 here).
        nc.traded_with = oldc.traded_with;
        if oldc.capital {
            nc.was_capital |= 1 << o;
            if oldc.founding_capital {
                nc.was_founding_capital = true;
            }
        }
        nc.capital = false;
        nc.founding_capital = false;
        if nc.was_capital & (1 << a) != 0 {
            nc.capital = true;
            nc.was_capital &= !(1 << a);
            if nc.was_founding_capital && a == nc.founder {
                nc.founding_capital = true;
                nc.was_founding_capital = false;
            }
            nc.race = Some(a);
        }
        if oldc.capital {
            self.capital_lost_disbands_senate_sites(o, oldc.founding_capital);
        }
    }

    /// **A taken capital disbands its loser's unfinished Senates** (item
    /// 5270, `docs/RECGAME.md` §149): `City::capture@00736c40:96`–`:140`.
    /// Inside the new record's `flags & 0x10` arm (the old record's
    /// capital bit, which `& 0xf13f` keeps), unless the loser
    /// `has_tribe_bonus(0x17)` (the Persians) **and** the old record was
    /// its founding capital (`flags & 0x4000`), the loser's objects from
    /// 2000 up are walked: one with `+8 & 1` that is not active (`Build`'s
    /// `flags & 4`, else vslot `+0x4c`) and `is(0x1b6, 0)` — a Senate by
    /// lineage — is `Object::disband(o, 1)`, a full refund. Row 106's who=4
    /// loses its capital `4/2000` to who=2 on the tick from 10408, and
    /// theirs' state 10409 has no `4/2019` (TI 438, 33,900 of 45,000 built,
    /// a member of who=4's other city); its builder `4/47` pops the order.
    ///
    /// The rest of `City::capture` reads and writes the new record only, so
    /// the walk runs at the end of [`Sim::city_capture_record`].
    fn capital_lost_disbands_senate_sites(&mut self, o: Player, founding: bool) {
        let w = o as usize;
        let persian = w < self.tech.len()
            && self.tables.tech_tree.has_tribe_bonus(
                &self.tables.setup,
                &self.tech[w],
                crate::ids::tribe::PERSIANS,
            );
        if persian && founding {
            return;
        }
        let mut sites: Vec<(i16, usize)> = self
            .buildings
            .iter()
            .enumerate()
            .filter(|&(_, b)| {
                b.alive
                    && !b.active
                    && b.owner == o
                    && b.ty
                        .is_some_and(|t| build::is(&self.tables.build_types, t, Ident::Senate))
            })
            .map(|(x, b)| (b.index, x))
            .collect();
        sites.sort_unstable();
        for (_, x) in sites {
            self.disband_building(x, true);
        }
    }

    /// `Build::swap_team(B, A)` → `Wall::swap_team`: the garrison out, the
    /// queue cleared, a copy of the building under the new owner with the
    /// progress and damage carried over. Returns the new index; the old one
    /// is the caller's to close.
    pub fn swap_team(&mut self, b: usize, a: Player) -> Option<usize> {
        let ty = self.buildings[b].ty?;
        // **A silo's occupants die first** (item 4873, ledger A-8):
        // `Build::swap_team@00628210:21`–`:26` asks the type `is(0x208)`
        // — the Missile Silo by lineage — and runs `kill_contents` ahead
        // of the eject. run1853's packet: `swap_team(2)` on who=1's silo
        // `1/2010` (TI 520) enters `kill_contents` from its head; the
        // Airbase `1/2011` beside it never does.
        if self.tables.build_types[ty].ident == crate::cities::build::Ident::MissileSilo {
            self.kill_garrison(b);
        }
        self.eject_contents(b, true);
        if !self.buildings[b].is_library {
            let who = self.buildings[b].owner;
            let mut ledger = std::mem::take(&mut self.economy.ledgers[who as usize]);
            while !self.buildings[b].queue.items.is_empty() {
                if let Some(item) = self.buildings[b].queue.unqueue(0, true, &mut ledger) {
                    self.untrack_item(who, &item);
                }
            }
            self.economy.ledgers[who as usize] = ledger;
        }
        let pos = self.buildings[b].pos;
        let n = self.init_build(a, ty, pos, true);
        self.swap_team_copy(b, n);
        self.update_hits(n);
        self.update_build_los(n);
        Some(n)
    }

    // ------------------------------------------------------------------
    // Assimilation, plunder
    // ------------------------------------------------------------------

    /// The assimilation tick of `Build::process` for an unassimilated city
    /// (`docs/CITIES.md` §8.1).
    ///
    /// **The Citizen is asked of the city building** (item 4570,
    /// `docs/RECGAME.md` §12.3): `Build::process@0061edf0:698` calls
    /// `ObjectData::has_general(this, 0, 0x164)` — `HeroesData::find_hero`
    /// from the building's point, its footprint's `(x_size + y_size) ×
    /// 0x60` allowed, [`Sim::hero_near_building`] — and walks the stamp
    /// back `THECITIZEN_ASSIMILATION_SPEED − 1` a frame while one of the
    /// owner's Citizens is in reach. run1784's city `1/2043`, taken from
    /// who=2 on 3644, reads 3644 then 3641 on 3656 as who=1's Citizen
    /// `1/15` (TI 356) walks in. The same SEAM as there: the leader's
    /// per-type count at `+0x56fe` is not read.
    fn assimilation_tick(&mut self, c: usize, frame: i64) {
        let owner = self.cities.cities[c].owner;
        if self.cities.cities[c].race == Some(owner) {
            return;
        }
        if self.hero_near_building(self.cities.cities[c].building, 0x164) {
            self.cities.cities[c].assimilation_timer +=
                1 - i64::from(self.tables.tuning.thecitizen_assimilation_speed);
        }
        let mut e = frame - self.cities.cities[c].assimilation_timer;
        if self.cities.nation[owner as usize].turks {
            e = i64::from(self.tables.tuning.turk_assimilate + 100) * e / 100;
        }
        if self.cities.cities[c].founder == owner {
            e = i64::from(self.tables.tuning.reassimilation + 100) * e / 100;
        }
        if e >= i64::from(self.tables.tuning.assimilation_timer) {
            self.assimilate(c);
        }
    }

    /// `City::assimilate@00738e90`: [`crate::cities::city_views::assimilate`].
    pub fn assimilate(&mut self, c: usize) {
        crate::cities::city_views::assimilate(self, c);
    }

    /// `Build::plunder(B, o, who)` on a building's death by `killer`.
    pub(crate) fn plunder_kill(&mut self, b: usize, killer: Player) {
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        let owner = self.buildings[b].owner;
        let no = &self.cities.nation[owner as usize];
        if killer == owner && no.lakota && self.tables.tuning.lakota_raze_price != 0 {
            return;
        }
        let bt = &self.tables.build_types[ty];
        let mut v = bt.plunder_value;
        let Some(g) = bt.plunder_good else { return };
        if v == 0 || !self.economy.holdings[killer as usize].available[g] {
            return;
        }
        if no.germans && bt.ident == Ident::Mine {
            v = (100 - self.tables.tuning.german_mine_cost) * v / 100;
            if v == 0 {
                return;
            }
        }
        let bd = &self.buildings[b];
        if killer == owner {
            if !bd.activated {
                return;
            }
            if bt.ident == Ident::Temple && no.tikal {
                v = (100 - self.tables.tuning.tikal_temple_cost) * v / 100;
            }
        }
        if !bd.activated {
            let ct = self.construct_time_of(b).max(1);
            let jc2 = bd.job_counter_2.min(ct);
            v = ((i64::from(v) * i64::from(jc2)) / i64::from(ct)) as i32;
        } else if killer == owner {
            let foreign = bd.city.is_some_and(|c| {
                self.cities.cities[c].alive && self.cities.cities[c].race != Some(owner)
            });
            if foreign {
                v = self.tables.tuning.plunder * v / 100;
            }
        } else {
            v = self.tables.tuning.plunder * v / 100;
        }
        if v == 0 {
            return;
        }
        if self.tables.tuning.aztec_plunder != 0
            && killer != owner
            && self.cities.nation[killer as usize].aztecs
        {
            v = (self.tables.tuning.aztec_plunder + 100) * v / 100;
        }
        // `Build::plunder@00623660:136`..`:161`: `find_hero` for THEDESPOT
        // (`0x160`), then SPITAMENES (`0x16d`), around the building's
        // position with its footprint, `(y_size / 2 + x_size) × 0xc0`, as
        // the slack (`docs/AI.md` §261).
        let slack = (bt.y_size / 2 + bt.x_size) * 0xc0;
        let at = self.buildings[b].pos;
        let hero = if killer != owner
            && (self.hero_near(killer, 0x160, at, slack)
                || self.hero_near(killer, 0x16d, at, slack))
        {
            self.tables.tuning.thedespot_plunder * v / 100
        } else {
            0
        };
        if no.russians && self.tables.tuning.russian_plunder_steal != 0 && killer != owner {
            self.economy.ledgers[owner as usize].bucket[g] += v;
            self.economy.ledgers[killer as usize].bucket[g] += hero;
        } else {
            self.economy.ledgers[killer as usize].bucket[g] += v + hero;
        }
    }
}

/// `CityData::get_farm_limit@00738230`'s arithmetic: the leader's `get_farm_limit` plus `(level − 1) ·
/// FARMS_PER_CITY_LEVEL`, the multiply and the add wrapping (item 2090's sweep holds it).
pub fn farm_limit_by(level: i32, leader: i32, per_level: i32) -> i32 {
    leader.wrapping_add((level - 1).wrapping_mul(per_level))
}

/// [`Sim::fix_world_vals`]' walk over the circle tables, for a city of
/// radius `r` at `centre`: `WData.val` quartered on the circle's first
/// `radius[k]` entries and halved on the rest of its first `radius[k + 3]`,
/// `k = min((min(r, 0x40) + 3) / 4, 0x3d)`, cells off the map skipped.
pub(crate) fn wear_site_vals(
    world: &mut crate::World,
    centre: crate::world::Cell,
    r: i32,
    radius: &[usize],
    x: &[i32],
    y: &[i32],
) {
    let k = ((r.min(0x40) + 3) / 4).min(0x3d) as usize;
    for i in 0..radius[k + 3] {
        let cell = crate::world::Cell::new(centre.x + x[i], centre.y + y[i]);
        if !world.contains(cell) {
            continue;
        }
        let mut d = world.cell_data(cell);
        d.val >>= if i < radius[k] { 2 } else { 1 };
        world.set_cell_data(cell, d);
    }
}

/// **`CityData::num_buildings@00738190`**'s count: the members of the
/// city's chain (`+8`, then each building's `+0x74`) whose slot is in use
/// (`flags & 1`) and which answer `+0x20` and `+0x4c` — on a `Build`, 1 and
/// `flags & 4`, its active bit — so `live`. Item 2276's sweep holds it.
pub(crate) fn live_members(
    chain: impl IntoIterator<Item = usize>,
    live: impl Fn(usize) -> bool,
) -> i32 {
    chain.into_iter().filter(|&b| live(b)).count() as i32
}

/// **`CityData::num_kinds@007366c0`** and **`CityData::enough_kinds@00736540`**:
/// the distinct kinds (the type record's `+4`) of the chain's `live`
/// members (`num_buildings`'s test), in chain order; `None` is no kind.
/// Answers the count and whether a new kind brought it to `cap` —
/// `enough_kinds` returns there, so `cap <= 0` still wants one live kind.
/// Item 2276's sweeps hold it.
pub(crate) fn distinct_kinds<K: PartialEq>(
    chain: impl IntoIterator<Item = usize>,
    live: impl Fn(usize) -> bool,
    kind: impl Fn(usize) -> Option<K>,
    cap: i32,
) -> (i32, bool) {
    let mut kinds: Vec<K> = Vec::new();
    for b in chain {
        if !live(b) {
            continue;
        }
        let Some(k) = kind(b) else { continue };
        if !kinds.contains(&k) {
            kinds.push(k);
            if kinds.len() as i32 >= cap {
                return (kinds.len() as i32, true);
            }
        }
    }
    (kinds.len() as i32, false)
}

/// **`CityData::num_wonders@007382b0`**'s count: the chain's members that
/// are a `wonder` (`BuildData::is_wonder`, vslot `+0x2c`), then not the
/// Red Fort (`is(0x216)`, asked only of a wonder), and not `skip_city`
/// (`exclude_city` and the object's `flags & 0x20`). Item 2276's sweep
/// holds it.
pub(crate) fn count_wonders(
    chain: impl IntoIterator<Item = usize>,
    mut wonder: impl FnMut(usize) -> bool,
    mut red_fort: impl FnMut(usize) -> bool,
    skip_city: impl Fn(usize) -> bool,
) -> i32 {
    chain
        .into_iter()
        .filter(|&b| wonder(b) && !red_fort(b) && !skip_city(b))
        .count() as i32
}

/// **`CityData::count_buildings@00739390`**'s count: the chain's members
/// whose slot is in use (`flags & 1`), then — when `active` is given, the
/// original's `active_only` — active (a `Build`'s `flags & 4`), then of the
/// type: `is(t, 0)`, or with `exact` the type record's `+4`, which the
/// caller folds into `is`. Item 2276's sweep holds it.
pub(crate) fn count_typed(
    chain: impl IntoIterator<Item = usize>,
    used: impl Fn(usize) -> bool,
    active: Option<impl Fn(usize) -> bool>,
    mut is: impl FnMut(usize) -> bool,
) -> i32 {
    chain
        .into_iter()
        .filter(|&b| used(b) && active.as_ref().is_none_or(|f| f(b)) && is(b))
        .count() as i32
}

/// `Build::find_city@00628180`'s steps, over whatever holds the building.
///
/// A city centre (`flags & 0x20`) answers `centre`, its own `+0xa`, and does
/// nothing else. Otherwise a building already in a city (`+0x72 >= 0`)
/// leaves it first; the town is asked (`get_town`, an object index of the
/// owner's, `-1` for none); a town found has its city asked (`city_of`, the
/// object's slot `0xac` and that record's `+0x72`) and the building joins it.
/// The answer is the town's object index, never the city's.
pub(crate) fn find_city_steps<C: ?Sized>(
    cx: &mut C,
    centre: Option<i32>,
    in_city: bool,
    remove: impl FnOnce(&mut C),
    town: impl FnOnce(&mut C) -> i32,
    city_of: impl FnOnce(&mut C, i32) -> i32,
    add: impl FnOnce(&mut C, i32),
) -> i32 {
    if let Some(id) = centre {
        return id;
    }
    if in_city {
        remove(cx);
    }
    let r = town(cx);
    if r < 0 {
        return -1;
    }
    let c = city_of(cx, r);
    add(cx, c);
    r
}

// The walk views and their steps, from `Build::start` on, are `city_views.rs`'s (item 4031).
#[cfg(test)]
pub(crate) use crate::cities::city_views::BuildStartView;
pub use crate::cities::city_views::{
    AssimilateView, CheckUpgradeView, FindBuildingsView, NewLibraryView, assimilate_steps,
    check_upgrade_steps, find_buildings_steps, new_library_steps,
};
use crate::cities::city_views::{SimFind, SimUpgrade, StartSite};
pub(crate) use crate::cities::city_views::{build_start_steps, wall_start_seen_steps};
