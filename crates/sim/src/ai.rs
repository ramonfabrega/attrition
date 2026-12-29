//! The production AI's driver — `docs/AI.md` §2.
//!
//! What the original calls the "production AI" is one `Leader` per computer
//! player taking stock of everything it owns (`plan_strategy`, the census),
//! filling an eleven-slot shopping list (`MakeList`) from a handful of
//! producers, and spending from it (`make_stuff`). This module holds the
//! parts that are pure state and arithmetic — the personality roll, the
//! make list, the goods picture, the cadence and the step machine — so each
//! can be pinned on its own before the producers that read them land.
//!
//! Everything here is integer arithmetic at the original's own scales and
//! draws, where it draws, from the sync stream (`combat::Rng`), in the
//! original's order. A draw out of order is a desync, so the order is the
//! specification and the tests count draws.

use crate::combat::Rng;
use crate::economy::{Ledger, RESOURCES};

/// The nation roster's indices, defined in [`crate::ids::tribe`].
pub use crate::ids::tribe;

/// `Personality` — `LeaderData+0x6dd4`, 24 ints, each −1/0/1 unless a
/// nation pins it. Rolled once per computer leader by
/// [`Personality::roll`] inside `Leader::init` (`docs/AI.md` §6); the
/// producers read them as biases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Personality {
    pub rush: i32,
    pub cities: i32,
    pub upgrades: i32,
    pub arms: i32,
    pub army: i32,
    pub army_size: i32,
    pub raid: i32,
    pub invade: i32,
    pub target: i32,
    pub strategy: i32,
    pub raze: i32,
    pub spells: i32,
    pub forts: i32,
    pub nukes: i32,
    pub air: i32,
    pub naval: i32,
    pub market: i32,
    pub scouts: i32,
    pub civilians: i32,
    /// Set by `Leader::init` when the leader gets the `defensive` script.
    pub early_army: i32,
    pub friendly_human: i32,
    pub alliance_human: i32,
    pub friendly_ai: i32,
    pub alliance_ai: i32,
}

/// What [`Personality::roll`] reads about the other leaders: each other
/// leader with `leader_flags & 3 == 3` (active and alive — **the human
/// too**; the first reading's "computer leader" was wrong, corrected
/// 2026-08-24 against `random_personality`'s loop), not allied with the
/// roller and not flagged `leader_flags & 0x10`, by tribe. Order is leader
/// order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rival {
    pub tribe: usize,
}

/// The lobby facts the roll reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollSetup {
    /// `world+0x34` — the map style's sea class (`World::sea_map`; 0 land
    /// maps … 4 Colonial Powers), which the roll reads as "small map" when
    /// `< 3` and "sea map" when `> 2`.
    pub sea_map: i32,
    /// `info.rush_rules == 8`.
    pub rush_rules_off: bool,
}

/// A three-way roll: `Random::get(0, 0xffff) % 3 − 1`.
fn tri(rng: &mut Rng) -> i32 {
    rng.roll() % 3 - 1
}

impl Personality {
    /// `Leader::random_personality@006cfd00`, read whole (`docs/AI.md` §6).
    /// The draw order is the specification.
    pub fn roll(rng: &mut Rng, tribe: usize, rivals: &[Rival], setup: &RollSetup) -> Personality {
        use tribe::*;
        // `early_army` starts at 0; `Leader::init` sets it for `defensive`.
        let mut p = Personality {
            rush: tri(rng),
            ..Personality::default()
        };
        // The rush roll, bent by the nation. Each guard's draw happens
        // only when the pattern and the first test hold, as in the original.
        match tribe {
            // Boomers: a rush roll reverts four times in five.
            CHINESE | INCA | EGYPTIANS | NUBIANS | GREEKS if p.rush == 1 && rng.roll() % 5 != 0 => {
                p.rush = -1;
            }
            GERMANS | TURKS if p.rush == 1 && rng.roll() % 3 != 0 => {
                p.rush = 0;
            }
            // Rushers: a boom roll becomes a rush on a small map, two times
            // in three.
            AZTECS | BANTU | MONGOLS | ROMANS | JAPANESE if p.rush < 0 && rng.roll() % 3 != 0 => {
                p.rush = i32::from(setup.sea_map < 3);
            }
            _ => {}
        }
        // Then bent again by who is across the map.
        for r in rivals {
            match r.tribe {
                CHINESE | RUSSIANS | MAYA if p.rush == 1 && rng.roll() & 3 != 0 => {
                    p.rush = 0;
                }
                AZTECS | JAPANESE if p.rush == -1 && rng.roll() & 1 != 0 => {
                    p.rush = 0;
                }
                _ => {}
            }
        }
        if p.rush == 1 && setup.sea_map > 2 && rng.roll() % 3 != 0 {
            p.rush = 0;
        }
        p.cities = tri(rng);
        // `arms` has a two-stage roll: a coin picks a five-way or a
        // three-way. `upgrades` is not rolled here.
        p.arms = if rng.roll() & 1 == 0 {
            rng.roll() % 5 - 2
        } else {
            tri(rng)
        };
        p.army = tri(rng);
        p.army_size = tri(rng);
        p.raid = tri(rng);
        if (tribe == MONGOLS || tribe == AZTECS) && rng.roll() % 3 != 0 {
            p.raid = 1;
        }
        if setup.rush_rules_off {
            p.raid = -1;
        }
        p.invade = tri(rng);
        p.target = tri(rng);
        p.raze = 0;
        p.strategy = tri(rng);
        p.spells = tri(rng);
        p.forts = tri(rng);
        if tribe == ROMANS {
            p.forts = 1;
        }
        p.nukes = tri(rng);
        p.air = tri(rng);
        if tribe == GERMANS {
            p.air = 1;
        }
        let naval_roll = rng.roll();
        p.naval = naval_roll % 3 - 1;
        if (tribe == JAPANESE || tribe == BRITISH || tribe == SPANISH) && p.naval < 1 {
            p.naval = naval_roll % 3;
        }
        p.market = tri(rng);
        p.scouts = tri(rng);
        if tribe == SPANISH {
            p.scouts = 1;
        }
        p.civilians = tri(rng);
        p.friendly_human = tri(rng);
        let alliance = tri(rng);
        p.friendly_ai = p.friendly_human;
        p.alliance_human = alliance;
        p.alliance_ai = alliance;
        p
    }
}

/// One entry of the make list — `MakeObject`, 0x28 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MakeObject {
    /// The type to make; `-1` is an empty slot.
    pub t: i32,
    pub val: i32,
    pub escrow: i32,
    pub city: i32,
    pub up: i32,
    pub o: i32,
    pub num: i32,
    pub cat: i32,
    pub wx: i32,
    pub wy: i32,
}

impl MakeObject {
    /// The record `MakeList::clear@006c9db0` writes into every slot — all
    /// ten fields, not `t` alone: `t −1, val −1, escrow 0, city −1, up 0,
    /// o −1, num 1, cat 0, wx 0, wy 0`. It is also what a `LEADERS=9` dump
    /// prints for a slot nothing has touched (run9's frame 1) and for every
    /// slot after step 2's clear (run18b's dump-frame 6577, run19's 8177).
    ///
    /// `val −1` is load-bearing: `make_me` inserts on `list[k].val < val`,
    /// so an entry offered at `val 0` lands in a cleared slot (run18b's
    /// citizen at dump-frame 6382) and would not in one left at `val 0`.
    pub const EMPTY: MakeObject = MakeObject {
        t: -1,
        val: -1,
        escrow: 0,
        city: -1,
        up: 0,
        o: -1,
        num: 1,
        cat: 0,
        wx: 0,
        wy: 0,
    };
}

/// The number of slots — `MakeList::init` allocates eleven, and
/// `make_stuff` walks `0x1b8 / 0x28`.
pub const MAKE_SLOTS: usize = 11;

/// The leader's shopping list: slot 0 the best, slots 1–3 a ranked list of
/// runners-up, slots 4–10 one per category. `docs/AI.md` §2.11.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MakeList {
    pub list: [MakeObject; MAKE_SLOTS],
}

impl Default for MakeList {
    fn default() -> MakeList {
        MakeList::new()
    }
}

impl MakeList {
    pub const fn new() -> MakeList {
        MakeList {
            list: [MakeObject::EMPTY; MAKE_SLOTS],
        }
    }

    /// `MakeList::clear@006c9db0` — every slot to [`MakeObject::EMPTY`],
    /// whole. Only the *expiry* in `make_stuff` (`ai_make.rs`) clears `t`
    /// alone and leaves the other nine fields standing; the two are told
    /// apart in a dump by whether a `t −1` slot still carries its old
    /// `val`.
    pub fn clear(&mut self) {
        self.list.fill(MakeObject::EMPTY);
    }

    pub const fn head(&self) -> &MakeObject {
        &self.list[0]
    }

    /// `MakeList::make_me@006c9be0`, read whole. `cat` is the entry's
    /// category *and* the slot index it competes for (4..=10; a producer
    /// passing 0..=3 double-writes the ranked list, which none does).
    #[allow(clippy::too_many_arguments)]
    pub fn make_me(
        &mut self,
        t: i32,
        val: i32,
        escrow: i32,
        cat: i32,
        city: i32,
        up: i32,
        num: i32,
        wx: i32,
        wy: i32,
    ) {
        let entry = MakeObject {
            t,
            val,
            escrow,
            city,
            up,
            o: -1,
            num,
            cat,
            wx,
            wy,
        };
        if self.list[0].val < val {
            // A new best overwrites the head outright; the old head is not
            // shifted down. Duplicates of the type below it are cleared.
            self.list[0] = entry;
            for k in 1..4 {
                if self.list[k].t == t {
                    self.list[k].t = -1;
                }
            }
        } else {
            let mut k = 1;
            while k < 4 {
                if self.list[k].val <= val {
                    // Shift k..=2 down to k+1..=3; slot 3 falls off.
                    let mut j = 3;
                    while j > k {
                        self.list[j] = self.list[j - 1];
                        j -= 1;
                    }
                    for j in k..4 {
                        if self.list[j].t == t {
                            self.list[j].t = -1;
                        }
                    }
                    self.list[k] = entry;
                    break;
                }
                if self.list[k].t == t {
                    // The same type already ranks higher: not inserted.
                    break;
                }
                k += 1;
            }
        }
        let c = usize::try_from(cat).unwrap_or(0).min(MAKE_SLOTS - 1);
        if self.list[c].val < val {
            self.list[c] = entry;
        }
    }
}

/// The step machine's position — `LeaderData::production_step`. `Idle` is
/// the original's 0; the rest are its 1..=11 in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Idle,
    Script,
    Setup,
    Cities,
    Research,
    Upgrades,
    Units,
    Buildings,
    Make,
    Units2,
    Buildings2,
    Make2,
}

impl Step {
    /// The original's integer, for logs and tests.
    pub const fn number(self) -> i32 {
        match self {
            Step::Idle => 0,
            Step::Script => 1,
            Step::Setup => 2,
            Step::Cities => 3,
            Step::Research => 4,
            Step::Upgrades => 5,
            Step::Units => 6,
            Step::Buildings => 7,
            Step::Make => 8,
            Step::Units2 => 9,
            Step::Buildings2 => 10,
            Step::Make2 => 11,
        }
    }

    const fn next(self) -> Step {
        match self {
            Step::Idle => Step::Idle,
            Step::Script => Step::Setup,
            Step::Setup => Step::Cities,
            Step::Cities => Step::Research,
            Step::Research => Step::Upgrades,
            Step::Upgrades => Step::Units,
            Step::Units => Step::Buildings,
            Step::Buildings => Step::Make,
            Step::Make => Step::Units2,
            Step::Units2 => Step::Buildings2,
            Step::Buildings2 => Step::Make2,
            Step::Make2 => Step::Idle,
        }
    }
}

/// What the script's run reported back to `production_ai` — the return
/// value of the `ai economic`/`defensive` function, or that it could not
/// run at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptResult {
    /// The function returned this integer. `1` is `BLOCK_ON_THIS`, `3` is
    /// `SCRIPT_DONE`; anything else falls through to the next step.
    Returned(i32),
    /// `run_script` failed — not found, parameter mismatch, runtime error.
    /// The original drops the script for the rest of the game.
    Failed,
}

/// One site of the leader's ten — `Site` (`wx, wy, val, reg, dist, rank`),
/// `docs/AI.md` §2.7. `wx, wy` are in cells; `reg` is the sim's region id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Site {
    pub wx: i32,
    pub wy: i32,
    pub val: i32,
    pub reg: i32,
    pub dist: i32,
    pub rank: i32,
}

/// `Sites` holds ten.
pub const SITE_SLOTS: usize = 10;

/// The per-city AI record — the `CityData` fields the census writes and
/// the producers read (`docs/AI.md` §2.3 steps 2 and 13; `create-buildings.md`
/// §4). Indexed like [`crate::Sim::cities`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CityAi {
    /// Citizens of this city with no action, and with one.
    ///
    /// **`free` is a byte, and it wraps** — `CityData +0x5a` is a `uchar`
    /// and both of its writers are a bare `*p = *p + 1` / `*p = *p - 1`
    /// with no clamp, so a decrement at zero lands on 255 rather than on
    /// −1 (`docs/AI.md` §2.20). Every reader of it in the original widens
    /// it with a zero extension, so the readers here take `i32::from`.
    /// `busy` and the counters under it are the same width in the
    /// original and are still `i32` here — the widening ledger's row.
    /// **`gatherers` (`+0x5c`) is a wrapping byte too** (item 2106): Great
    /// Sahara's Rigan `1/2031` reads 255 in the original's dumps and −1
    /// here, and `Leader::create_buildings`' gather tail widens it with a
    /// zero extension (`(byte)field_0x5c + free`).
    pub free: u8,
    pub busy: i32,
    pub gatherers: u8,
    /// The nearest free or gathering citizen, in `dist / 0x300`; 100 when
    /// none.
    pub peasant_dist: i32,
    pub in_port: i32,
    /// The site picture over the city's circle: water tiles, open land
    /// tiles, those too small for a 4×4, dock candidates, the footprint
    /// classes that fit (`space[n − 2]` for `n = 2..4`), and the best
    /// gather amount per good on the occupied tiles.
    pub ocean: i32,
    pub land: i32,
    pub filled: i32,
    pub dock_tile: i32,
    pub space: [i32; 3],
    pub ter: [i32; RESOURCES],
    /// `CityData::ocean_filled` (+0x66): zeroed by the sweep, read by the
    /// dock family; no writer is modelled yet. `bordering` (+0x65) is
    /// written by the border pass ([`crate::Sim::advance_border_pass`], item
    /// 1600): the winner's and the runner-up's player bits, on the winning
    /// city of a cell whose runner-up is at war with its owner.
    pub ocean_filled: i32,
    pub bordering: i32,
    /// `city_flags & 0x1000`: a border-marked cell lay within four cells
    /// of the city (`compute_reg_territory@006b0bb0:612`); sticky.
    pub near_border: bool,
}

/// The census — every `LeaderData` count `plan_strategy`'s sweep writes
/// (`docs/AI.md` §2.3), under the PDB's names, so a `LEADERS=9` dump can be
/// diffed against it field by field. The per-region arrays are indexed by
/// the sim's region id (the original folds sea regions `% 0x3f` into
/// 63-entry arrays; ours are one slot per region, land or sea) and are
/// sized by [`Census::resize`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Census {
    // Zeroed every sweep (step 3).
    pub active: i32,
    pub combat: i32,
    pub non_siege: i32,
    pub sea_combat: i32,
    pub siege: i32,
    pub defense: i32,
    pub attack: i32,
    pub naval: i32,
    pub air: i32,
    pub missile: i32,
    pub transports: i32,
    pub fishermen: i32,
    pub idle_fishermen: i32,
    pub peasants: i32,
    pub scholars: i32,
    pub caras: i32,
    pub merchants: i32,
    pub fighters: i32,
    pub bombers: i32,
    pub cruise: i32,
    pub nuke: i32,
    pub free_peasants: i32,
    pub xport_peasants: i32,
    pub gatherers: i32,
    pub attacked: i32,
    pub full_cities: i32,
    // Kept by the unit lifecycle, read here.
    pub pop: i32,
    pub scouts: i32,
    /// `peasants_garr`, `stable_garr`, `scout_garr` (`+0xa28`, `+0xa2c`,
    /// `+0xa30`): live counters, moved by
    /// `Object::insert_inside@00647e90` and `remove_from_inside@006480f0`
    /// for a captain in a building ([`crate::Sim::track_garrison`]) and by
    /// nothing else — a rider a boat carries into a dock is never counted
    /// in, and is counted out when it leaves (`docs/AI.md` §219).
    pub peasants_garr: i32,
    pub stable_garr: i32,
    pub scout_garr: i32,
    /// `barracks_garr` (`+0xa34`): the Americans' term, which
    /// [`crate::economy::american_barracks_gather`] subtracts (item 3384).
    pub barracks_garr: i32,
    // Territory (step 4).
    pub my_team_terr: i32,
    pub other_team_terr: i32,
    pub min_other_team_terr: i32,
    // Step 5–7.
    pub filled_gather_slots: [i32; RESOURCES],
    // `gather_slots` (`+0x8a4`) and `gather_slots_high` (`+0x8d4`) are the
    // ledger's: [`crate::economy::Ledger::gather_slots`] (item 3332).
    pub ally_mask: u32,
    /// `invaders[i]`: how many of *leader i's* non-siege military units
    /// stand on my land — written into every leader by every sweep.
    pub invaders: Vec<i32>,
    // Maxima (step 12).
    pub peasant_high: i32,
    pub scholar_high: i32,
    pub caravan_high: i32,
    pub merchant_high: i32,
    pub army_high: i32,
    pub city_high: i32,
    pub village_high: i32,
    pub population_high: i32,
    pub city_pop_high: i32,
    pub resources_controlled: i32,
    // Wars (steps 14–15).
    pub wars: i32,
    pub allies: i32,
    pub active_wars: i32,
    pub active_wars_with: u32,
    /// `home_reg`: the capital's region.
    pub home_reg: i32,
    /// `explored`, `check_explore`'s recount.
    pub explored: i32,
    /// `escrow_rate[6]` — 40 each once the leader holds more than two
    /// cities and villages.
    pub escrow_rate: [i32; RESOURCES],
    /// `LeaderData::village_num` (+0x3fc): villages are not a settlement
    /// kind the simulation founds, so this stays 0 (run8 shows it 0 with a
    /// Small City standing).
    pub village_num: i32,
    /// `LeaderData::wonder_mark` (+0x424): one past the highest entry of
    /// the leader's wonder list in use — written by
    /// `Wonders::init_wonder@0073c860` when a wonder activates and walked
    /// back by `close_wonder@0073c7e0` when one closes
    /// ([`Sim::note_wonders`], `docs/AI.md` §75).
    ///
    /// [`Sim::note_wonders`]: crate::Sim::note_wonders
    pub wonder_mark: i32,
    /// The leader's wonder list (`wonders.list[who]`), by building index:
    /// an entry is the wonder it was written for, or `None` once closed.
    /// Entries at and above [`Census::wonder_mark`] are all `None`.
    pub wonder_slots: Vec<Option<usize>>,
    // Per region, one slot per sim region.
    pub reg_active: Vec<i32>,
    pub reg_combat: Vec<i32>,
    pub reg_attack: Vec<i32>,
    pub reg_naval: Vec<i32>,
    pub reg_transports: Vec<i32>,
    pub reg_defense: Vec<i32>,
    pub reg_attacked: Vec<i32>,
    pub reg_land: Vec<i32>,
    pub reg_peasants: Vec<i32>,
    pub reg_free_peasants: Vec<i32>,
    pub reg_xport_peasants: Vec<i32>,
    pub reg_gatherers: Vec<i32>,
    pub reg_gather_slots: Vec<i32>,
    pub reg_known_rares: Vec<i32>,
    pub reg_unpack_merch: Vec<i32>,
    /// `reg_cities[r]`: the sum of `reg_buildings[r]` over the four city
    /// types, recounted each sweep.
    pub reg_cities: Vec<i32>,
    /// `reg_pop[r]`: kept by the building lifecycle (`gain_/lose_building`).
    pub reg_pop: Vec<i32>,
    /// What `LeaderData::pop`'s running sum lacks against a recount of the
    /// live cities: the delta of every city type change no writer of the
    /// sum saw. `City::assimilate@00738e90`'s Chinese `set_type(0x19f)`
    /// is one (item 5163, `docs/RECGAME.md` §50): `Wall::set_type` writes
    /// no `+0x95c`, so the sum keeps the Village's 1 for good, and a later
    /// `close` takes the Town's 3 off it. [`Sim::sync_leader_pop`] adds it
    /// to its recount.
    ///
    /// [`Sim::sync_leader_pop`]: crate::Sim::sync_leader_pop
    pub pop_unwritten: i32,
    /// [`Census::pop_unwritten`] per region (`reg_pop`, `+0xe62`), at the
    /// city building's cell, below `0x40`.
    pub reg_pop_unwritten: Vec<i32>,
    /// `reg_docks[r]`: the docks ever activated on land region `r`, by
    /// `Dock::init`; no close takes one off and no sweep zeroes it
    /// (`docs/TRANSPORT.md` §5.2–§5.3).
    pub reg_docks: Vec<i32>,
    /// `strategy[r]`: bit 1 thin, 2 stronger, 4 weaker, 8 expand.
    pub strategy: Vec<i32>,
    pub reg_wars: Vec<i32>,
    pub reg_allies: Vec<i32>,
    pub reg_neutrals: Vec<i32>,
}

impl Census {
    /// Sizes every per-region array to `regions` slots and `invaders` to
    /// `players`, keeping what is already there.
    pub fn resize(&mut self, regions: usize, players: usize) {
        for v in [
            &mut self.reg_active,
            &mut self.reg_combat,
            &mut self.reg_attack,
            &mut self.reg_naval,
            &mut self.reg_transports,
            &mut self.reg_defense,
            &mut self.reg_attacked,
            &mut self.reg_land,
            &mut self.reg_peasants,
            &mut self.reg_free_peasants,
            &mut self.reg_xport_peasants,
            &mut self.reg_gatherers,
            &mut self.reg_gather_slots,
            &mut self.reg_known_rares,
            &mut self.reg_unpack_merch,
            &mut self.reg_cities,
            &mut self.reg_pop,
            &mut self.reg_docks,
            &mut self.strategy,
            &mut self.reg_wars,
            &mut self.reg_allies,
            &mut self.reg_neutrals,
        ] {
            v.resize(regions, 0);
        }
        self.invaders.resize(players, 0);
    }

    /// A per-region slot, 0 off the table.
    pub fn reg(v: &[i32], r: u16) -> i32 {
        v.get(r as usize).copied().unwrap_or(0)
    }

    /// A per-region slot of a `ushort[64]` field read the way the
    /// original's ordered tests read it: unsigned. `reg_free_peasants`
    /// goes below zero (`Leader::produce_building`, `produce_city` and
    /// `make_this` subtract one at a site that no peasant was counted
    /// for) and the dump prints it as 65534; `create_units`, `found_cities`
    /// and `create_buildings` compare it as the `ushort` (`docs/AI.md` §158).
    pub fn reg_u16(v: &[i32], r: u16) -> i32 {
        i32::from(Self::reg(v, r) as u16)
    }
}

/// The capacity of a `SimpleArray<int>` holding `n` elements, grown from
/// empty: 10, doubled until it holds `n` — 10, 20, 40, 80. `Leader::init@
/// 006e3930:852`–`:873` gives `mil_trainers`, `new_rares` and
/// `oil_patches` the increment `-1` and `init(10)`, and `ArrayBase<int>::
/// add@0042daf0` on a full array calls `SimpleArray<int>::increase_size@
/// 004220e0` with that increment, which grows by the capacity itself (by 4
/// when it is 0; listing `4220ee`–`4220fc`). Item 4188 saw 20 for 11 to 19
/// elements; item 4533 saw 40 for the 2017 sample person's 21 oil patches
/// on 5891, where a step of ten said 30 (`docs/CHECKSUM.md` §20, §23.4).
/// A capacity never shrinks
/// (`SimpleArray<int>::remove@00462e70` only shortens the length), so an
/// array that has lost elements reports the larger capacity it once grew
/// to: [`Leader::oil_patches_size`] and [`Leader::mil_trainers_size`] keep
/// it (item 4512).
pub(crate) fn simple_array_size(n: usize) -> usize {
    let mut size = 10;
    while size < n {
        size *= 2;
    }
    size
}

/// The per-leader AI state the driver owns — the `LeaderData` fields
/// `production_step`, `prod_script_run`, `script_step`, `pers`,
/// `make_list`, the goods picture, and the cadence's `ai_speed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leader {
    pub step: Step,
    /// `prod_script_run`: the opening script is live.
    pub script_live: bool,
    /// `prod_script`: the script function's name — `"economic"` or
    /// `"defensive"` — chosen by [`Leader::choose_script`]; `None` for a
    /// leader that runs none (a human, or before `Leader::init`).
    pub script: Option<String>,
    /// `script_step`: the `ref step` the script advances. `Leader::init`
    /// sets 1.
    pub script_step: i32,
    pub pers: Personality,
    pub make_list: MakeList,
    /// The unit offers `create_units` made this frame, in the order it
    /// made them — what the original's `MakeList::make_me` is handed
    /// inside its `create_units` bracket, so a `RON_LEADER_PROBE` trace
    /// can be put beside it offer for offer. Cleared at the top of
    /// `create_units`; not a state the make list reads.
    pub unit_offers: Vec<MakeObject>,
    /// The sim-frame `unit_offers` was recorded on — `create_units` is one
    /// step of the leader's cycle and does not run every frame, so a
    /// reader says which frame's offers it is looking at.
    pub unit_offers_frame: i64,
    /// `econ[6]`: bit 1 rate under 30, 2 under `lo`, 4 under `hi`, 8
    /// comfortable — `docs/AI.md` §2.5.
    pub econ: [i32; RESOURCES],
    pub worst_good: usize,
    pub best_good: usize,
    pub shortages: i32,
    /// `LeaderDataEncrypt::rate` — the AI's own per-good rate figure.
    pub rate: [i32; RESOURCES],
    /// `site_mark`, the sites sampler's rolling offset.
    pub site_mark: u32,
    /// `effective_pop = queued_units + control + 1`.
    pub effective_pop: i32,
    /// `wonder_mod` and the five `*_mod` biases, 0x100 = ×1.
    pub wonder_mod: i32,
    pub ground_mod: i32,
    pub air_mod: i32,
    pub sea_mod: i32,
    pub infra_mod: i32,
    pub defense_mod: i32,
    /// The census — `docs/AI.md` §2.3.
    pub census: Census,
    /// The per-city AI records, indexed like `Sim::cities`; grown by the
    /// census.
    pub city_ai: Vec<CityAi>,
    /// The ten city sites — `docs/AI.md` §2.7.
    pub sites: [Site; SITE_SLOTS],
    /// `mil_trainers`: the leader's military trainers, by building index.
    pub mil_trainers: Vec<usize>,
    /// `mil_trainers`' `SimpleArray<int>` capacity as of its last removal
    /// ([`Leader::remove_mil_trainer`]): the size the checksum reports is
    /// the larger of this and the length's own step, because
    /// `SimpleArray<int>::remove@00462e70` only shortens the length.
    pub mil_trainers_size: usize,
    /// `tech_frame`, `tech_cat_frame[4]`: written by `Leader::init` and by
    /// `Build::queue_up` at every technology queued (item 1496).
    pub tech_frame: i64,
    pub tech_cat_frame: [i64; 4],
    /// `frame_attacked`, `attacked_by`: the frame an enemy army last took
    /// a target of this leader's, and whose (`docs/ARMY.md` §12) — and
    /// `frame_attacked` alone also the frame any of this leader's objects
    /// last took a combat hit, at difficulty below 2
    /// (`Object::take_damage`, `docs/AI.md` §71).
    pub frame_attacked: i64,
    pub attacked_by: i32,
    /// `capital_stamp[8]` (`LeaderData +0x134`), indexed by the attacker:
    /// the frame a heavy hit by that player on this leader's **capital**
    /// last raised the alarm (`Object::do_damage@0064a480`'s capital arm,
    /// [`crate::Sim::city_alarm`]). Its 300-frame window is the capital's
    /// `local_30` gate, where a city's own is its `attack_stamp`.
    pub capital_stamp: [i64; 8],
    /// `popwin_stamp` (`+0x440`) and `popwin_timer` (`+0x444`): the
    /// territory victory's clock and its running flag
    /// (`GameDaemon::process_victory@00730ef0`, [`crate::territory::victory`]). The
    /// stamp gains the frame when the timer starts and loses it when it
    /// stops, so a stopped timer leaves the time it ran as a negative
    /// stamp that `Leader::process` pays back one a `TIMER_REFRESH_RATIO`.
    pub popwin_stamp: i64,
    pub popwin_timer: i32,
    /// `new_rares` (`LeaderData +0x6e6c`) — the **goods-list indices** of
    /// every merchant rare this leader has ever had a fog cell lifted over,
    /// in the order they were seen and never removed.
    /// `Leader::new_rare@006d9e70` is the only writer and
    /// `ScenarioFuncSet::num_rare_resources_seen@009ea010` returns its
    /// length: `docs/ECONOMY.md`, "The rares a leader has seen".
    pub new_rares: Vec<usize>,
    /// `oil_patches` (`LeaderData +0x6e88`, a `SimpleArray<int>`: count
    /// `+0x6e8c`, list `+0x6e98`) — the **goods-list indices** of every oil
    /// patch this leader has had a fog cell lifted over, or has owned a
    /// cell of. Three writers add (`World::reveal_fog@006b3d30`'s oil arm,
    /// `World::compute_reg_territory@006b0bb0`'s per-cell goods scan, each
    /// only when the index is not already held) and one removes
    /// (`Leader::produce_building@006e1400`'s arm 4.2, by value, shifting
    /// the tail down); `Leader::init` empties it. `docs/AI.md` §133.
    pub oil_patches: Vec<usize>,
    /// `oil_patches`' `SimpleArray<int>` capacity as of its last removal
    /// ([`Leader::remove_oil_patch`]; item 4512: run1752's who=1 holds 12
    /// patches, arm 4.2 prunes two on 3583, and theirs' `size` stays 20).
    pub oil_patches_size: usize,
    /// `known_rares` (`LeaderData +0x6d4`): `reg_known_rares` summed.
    /// `Leader::calc_gather@006ceee0` is its one writer and writes it
    /// under its own cadence, so it lags the census by up to a recompute;
    /// `create_units`' merchant arm is its one reader (`docs/AI.md` §55).
    pub known_rares: i32,
    /// The lobby's `GameInfo.player[i].flags` for this leader, kept from
    /// `Leader::init`: `LeaderData::is_rusher@006d61f0` is bit 12 and
    /// `is_boomer@006d6190` bit 13, read live by `Leader::diplomacy`
    /// ([`crate::leaders::diplomacy`]). 0 for a leader `init_leader_ai` never saw.
    pub player_flags: u32,
    /// `aggression[8]`, `strong[8]`, `weak[8]` (`LeaderData +0x210`,
    /// `+0x230`, `+0x250`), indexed by the other leader: what
    /// `Leader::diplomacy@006bc950` concluded about it on its last visit
    /// (`docs/AI.md` §220). Nothing else writes them.
    pub aggression: [i32; 8],
    /// `diplos[u]` and `treaties[u]` (`LeaderData +0x74`, `+0x94`) on a
    /// slot `u` no player takes, as `Leader::init@006e3930`'s loop wrote
    /// them (item 4388). The seated slots live in `Leaders`; nothing in a
    /// game writes an unseated one again.
    pub unseated_diplos: [i32; 8],
    pub unseated_treaties: [i32; 8],
    pub strong: [i32; 8],
    pub weak: [i32; 8],
    /// `got_diplo_message` (`LeaderData +0x2f0`): the frame another
    /// leader's diplomacy last sent *this* one a message — written on the
    /// receiver, read by the sender as a 450-frame quiet window.
    pub got_diplo_message: i64,
}

impl Default for Leader {
    fn default() -> Leader {
        Leader::new()
    }
}

impl Leader {
    /// `SimpleArray<int>::remove@00462e70`
    /// on `mil_trainers`' slot `i`: the tail shifts down and the length
    /// drops by one; the block's capacity is untouched, so it is kept
    /// first (item 4512).
    pub(crate) fn remove_mil_trainer(&mut self, i: usize) {
        self.mil_trainers_size = self
            .mil_trainers_size
            .max(simple_array_size(self.mil_trainers.len()));
        self.mil_trainers.remove(i);
    }

    /// [`Leader::remove_mil_trainer`] on `oil_patches`
    /// (`Leader::produce_building@006e1400`'s arm 4.2 prune).
    pub(crate) fn remove_oil_patch(&mut self, i: usize) {
        self.oil_patches_size = self
            .oil_patches_size
            .max(simple_array_size(self.oil_patches.len()));
        self.oil_patches.remove(i);
    }

    /// `Leader::init`'s values for these fields.
    pub const fn new() -> Leader {
        Leader {
            step: Step::Idle,
            script_live: false,
            script: None,
            script_step: 1,
            pers: Personality {
                rush: 0,
                cities: 0,
                upgrades: 0,
                arms: 0,
                army: 0,
                army_size: 0,
                raid: 0,
                invade: 0,
                target: 0,
                strategy: 0,
                raze: 0,
                spells: 0,
                forts: 0,
                nukes: 0,
                air: 0,
                naval: 0,
                market: 0,
                scouts: 0,
                civilians: 0,
                early_army: 0,
                friendly_human: 0,
                alliance_human: 0,
                friendly_ai: 0,
                alliance_ai: 0,
            },
            make_list: MakeList::new(),
            unit_offers: Vec::new(),
            unit_offers_frame: -1,
            econ: [0; RESOURCES],
            worst_good: 0,
            best_good: 0,
            shortages: 0,
            rate: [0; RESOURCES],
            site_mark: 0,
            effective_pop: 0,
            wonder_mod: 0,
            ground_mod: 0x100,
            air_mod: 0x100,
            sea_mod: 0x100,
            infra_mod: 0x100,
            defense_mod: 0x100,
            census: Census {
                active: 0,
                combat: 0,
                non_siege: 0,
                sea_combat: 0,
                siege: 0,
                defense: 0,
                attack: 0,
                naval: 0,
                air: 0,
                missile: 0,
                transports: 0,
                fishermen: 0,
                idle_fishermen: 0,
                peasants: 0,
                scholars: 0,
                caras: 0,
                merchants: 0,
                fighters: 0,
                bombers: 0,
                cruise: 0,
                nuke: 0,
                free_peasants: 0,
                xport_peasants: 0,
                gatherers: 0,
                attacked: 0,
                full_cities: 0,
                pop: 0,
                scouts: 0,
                peasants_garr: 0,
                stable_garr: 0,
                scout_garr: 0,
                barracks_garr: 0,
                my_team_terr: 0,
                other_team_terr: 0,
                min_other_team_terr: 0,
                filled_gather_slots: [0; RESOURCES],
                ally_mask: 0,
                invaders: Vec::new(),
                peasant_high: 0,
                scholar_high: 0,
                caravan_high: 0,
                merchant_high: 0,
                army_high: 0,
                city_high: 0,
                village_high: 0,
                population_high: 0,
                city_pop_high: 0,
                resources_controlled: 0,
                wars: 0,
                allies: 0,
                active_wars: 0,
                active_wars_with: 0,
                home_reg: -1,
                explored: 0,
                escrow_rate: [0; RESOURCES],
                village_num: 0,
                wonder_mark: 0,
                wonder_slots: Vec::new(),
                reg_active: Vec::new(),
                reg_combat: Vec::new(),
                reg_attack: Vec::new(),
                reg_naval: Vec::new(),
                reg_transports: Vec::new(),
                reg_defense: Vec::new(),
                reg_attacked: Vec::new(),
                reg_land: Vec::new(),
                reg_peasants: Vec::new(),
                reg_free_peasants: Vec::new(),
                reg_xport_peasants: Vec::new(),
                reg_gatherers: Vec::new(),
                reg_gather_slots: Vec::new(),
                reg_known_rares: Vec::new(),
                reg_unpack_merch: Vec::new(),
                reg_cities: Vec::new(),
                reg_pop: Vec::new(),
                pop_unwritten: 0,
                reg_pop_unwritten: Vec::new(),
                reg_docks: Vec::new(),
                strategy: Vec::new(),
                reg_wars: Vec::new(),
                reg_allies: Vec::new(),
                reg_neutrals: Vec::new(),
            },
            city_ai: Vec::new(),
            sites: [Site {
                wx: 0,
                wy: 0,
                val: 0,
                reg: 0,
                dist: 0,
                rank: 0,
            }; SITE_SLOTS],
            mil_trainers: Vec::new(),
            mil_trainers_size: 0,
            tech_frame: 0,
            frame_attacked: 0,
            attacked_by: -1,
            capital_stamp: [0; 8],
            popwin_stamp: 0,
            popwin_timer: 0,
            tech_cat_frame: [0; 4],
            new_rares: Vec::new(),
            oil_patches: Vec::new(),
            oil_patches_size: 0,
            known_rares: 0,
            player_flags: 0,
            aggression: [0; 8],
            unseated_diplos: [0; 8],
            unseated_treaties: [0; 8],
            strong: [0; 8],
            weak: [0; 8],
            got_diplo_message: 0,
        }
    }

    /// The step the machine takes on entering `production_ai`, before the
    /// switch: a live script is skipped straight to `Setup` when there is
    /// none, or under the `starting_resources == 8` lobby.
    pub fn enter(&mut self, resources_unlimited: bool) {
        if self.step == Step::Script && (!self.script_live || resources_unlimited) {
            self.step = Step::Setup;
        }
    }

    /// The `Script` step's outcome — `docs/AI.md` §2.4, step 1. Returns
    /// whether the machine disarmed (`BLOCK_ON_THIS`).
    pub fn after_script(&mut self, r: ScriptResult) -> bool {
        match r {
            ScriptResult::Returned(1) => {
                self.step = Step::Idle;
                return true;
            }
            ScriptResult::Returned(3) | ScriptResult::Failed => {
                self.script_live = false;
            }
            ScriptResult::Returned(_) => {}
        }
        self.step = self.step.next();
        false
    }

    /// A producer step (`Cities`, `Research`, `Upgrades`, `Units`,
    /// `Buildings`, `Units2`) done: advance.
    pub fn after_producer(&mut self) {
        self.step = self.step.next();
    }

    /// The `Make` step's outcome: `make_stuff` bought the head → stay armed
    /// for the second pass; otherwise disarm, unless the unlimited lobby.
    pub fn after_make(&mut self, bought: bool, resources_unlimited: bool) {
        self.step = Step::Units2;
        if bought || resources_unlimited {
            return;
        }
        self.step = Step::Idle;
    }

    /// `Buildings2` done → `Make2`; `Make2` done → idle.
    pub fn after_second_pass(&mut self) {
        self.step = match self.step {
            Step::Buildings2 => Step::Make2,
            _ => Step::Idle,
        };
    }

    /// `Leader::init@006e3930` lines 782–826, the computer-leader tail
    /// after `random_personality`: the lobby's per-player flags force the
    /// roll (`+0x6dd4 rush`, `+0x6dec raid`, `+0x6e1c civilians`: `0x1000`
    /// → `rush = raid = 1`; `0x2000` → `rush = raid = −1`, `civilians = 1`;
    /// team style 3's team 1 → `rush = raid = 1`), then the script —
    /// `economic` when `rush < 0`, or `rush == 0` and a
    /// `Random::get(0, 0xffff)` coin comes up odd, and the nation lacks
    /// bonus `0x13` (the Lakota); `defensive` otherwise, with
    /// `early_army = 1`. `prod_script_run = 1` either way.
    pub fn choose_script(
        &mut self,
        rng: &mut Rng,
        player_flags: u32,
        team_style: i32,
        team: i32,
        lakota: bool,
    ) {
        if player_flags & 0x1000 != 0 {
            self.pers.rush = 1;
            self.pers.raid = 1;
        } else if player_flags & 0x2000 != 0 {
            self.pers.rush = -1;
            self.pers.raid = -1;
            self.pers.civilians = 1;
        } else if team_style == 3 && team == 1 {
            self.pers.rush = 1;
            self.pers.raid = 1;
        }
        self.script_live = true;
        let rush = self.pers.rush;
        let economic = (rush < 0 || (rush == 0 && rng.roll() & 1 != 0)) && !lakota;
        if economic {
            self.script = Some("economic".to_string());
        } else {
            self.script = Some("defensive".to_string());
            self.pers.early_army = 1;
        }
    }
}

/// The cadence — `plan_strategy`'s head, `docs/AI.md` §2.2.
pub mod cadence {
    /// `(who × 25 + frame) % (200 / ai_speed)`.
    pub fn phase(who: usize, frame: i64, ai_speed: i32) -> i64 {
        let period = i64::from(200 / ai_speed.max(1));
        (who as i64 * 25 + frame) % period
    }

    /// Whether this frame is a full sweep: frame 0, or the leader's phase.
    pub fn sweep_due(who: usize, frame: i64, ai_speed: i32) -> bool {
        frame == 0 || phase(who, frame, ai_speed) == 0
    }

    /// Whether this frame is the cheap research tick — every 30 phase
    /// frames between sweeps.
    pub fn research_tick_due(who: usize, frame: i64, ai_speed: i32) -> bool {
        !sweep_due(who, frame, ai_speed) && phase(who, frame, ai_speed) % 30 == 0
    }

    /// `check_explore`'s cadence: frame 0, or `(who × 25 + frame + 12)`
    /// on the period.
    pub fn explore_due(who: usize, frame: i64, ai_speed: i32) -> bool {
        frame == 0 || phase(who, frame + 12, ai_speed) == 0
    }
}

/// The lobby — `GameInfo`'s option block (`docs/RECGAME.md` §"the lobby
/// options", the dump's `GAMEINFO` fields) as the AI and its host functions
/// read it. The values are the file's own encodings; the accessors give the
/// meanings the readers need. Defaults are run6/run7's lobby
/// (`docs/INPUT.md` §2): Easiest, Small Town, Ancient, a Great Lakes map, no
/// rush rules, standard victory, capital-countdown elimination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lobby {
    pub team_style: i32,
    /// `MAP_STYLE`: the index into `map_styles` — `GameInfo.map_style`,
    /// the lobby's own, which `compute_site_stats` and `found_cities` test
    /// for `0x14`. A random style keeps its 0..=5 here.
    pub map_style: i32,
    /// `world+0x30` where it is not `map_style`: the map a random style
    /// made (`Map::set_map`, [`crate::mapgen::set_map`]). Read through
    /// [`Lobby::map_made`].
    pub map_made: Option<i32>,
    /// The style's name, as `get_mapstyle()` returns it and the scripts
    /// compare it: rules.xml's `mapstyles` category in file order (0
    /// "Random" … 14 "Great Lakes" … 22 "British Isles").
    pub map_style_name: String,
    /// `DIFFICULTY`: 0 Easiest … 5 Toughest. `get_diff()` in a solo game.
    pub difficulty: i32,
    /// `STARTING_TOWN`: 0 nomad, 1 Small, 2 Small Town, 3 Large Town …
    pub starting_town: i32,
    /// `Game::start_list` (`+0x65c`), which the Game record prints as eight
    /// `start_list` lines: a permutation of the eight seats the game
    /// shuffles at start (`1 0 3 2 5 4 7 6`, `4 7 6 1 0 3 2 5`, … — 29 kept
    /// dumps). `start_index` is its inverse. Only `team_style == 2` reads
    /// it ([`crate::Sim::leader_target`]). `Setup::build_game` draws it, so
    /// every door a game starts by writes it here (`rondata::diff::start`,
    /// `diff::setup`); the identity is a scenario's.
    pub start_list: [usize; 8],
    /// `POP_LIMIT`'s row, `pop_limits[info.pop_limit].data[0]`: 50, 75, 100,
    /// 125, 150 or 200 as `rules.xml` ships. It bounds every leader's cap
    /// ([`crate::Sim::recompute_pop_cap`]) and three fifths of it the
    /// computer's civilians.
    pub pop_limit: i32,
    /// `STARTING_RESOURCES`: the row; 8 is the unlimited-style lobby that
    /// skips the script and buys after every step.
    pub starting_resources: i32,
    /// `STARTING_RESOURCES2`: team 0's under `GAME_RULES == 8`.
    pub starting_resources2: i32,
    /// The `lo` and `hi` of rules.xml's `startingresources` row that
    /// `STARTING_RESOURCES` indexes (`Category.data[0]` and `[1]`, `+0x3c`
    /// and `+0x40`): what `Game::init_starting_resources` multiplies the
    /// base grant by. `1`/`1` is the Standard row; Deathmatch is `100`/`100`.
    pub starting_resources_row: (i32, i32),
    /// Per good, what `Game::init_starting_resources`' draw added to
    /// `Game::starting[g]` past `lo x base` — all zero on a row without a
    /// spread ([`crate::cities::starting_resources`], item 5385).
    pub starting_spread: [i32; 6],
    /// `STARTING_TECHNOLOGY`: 0 Ancient … 7 Information, 8 All
    /// Technologies (`rules.xml`'s `startingtechs`). The tech tree's
    /// `starting_age` (`Sim::sync_setup_from_lobby`).
    pub starting_technology: i32,
    /// `STARTING_TECHNOLOGY2`: the defenders' extra ages, Barbarians at the
    /// Gates only.
    pub starting_technology2: i32,
    /// `ENDING_TECHNOLOGY`, in the tree's own scale (`Setup::ending`).
    pub ending_technology: i32,
    pub game_rules: i32,
    pub tech_cost: i32,
    /// `RUSH_RULES`: 0 off; 8 forces `pers.raid = −1`.
    pub rush_rules: i32,
    /// The `RUSH_RULES` row's `DATA`: the minutes of peace of a row past
    /// 8 ("Peace for first 5 minutes" is row 10, 5), 0 for a row with
    /// none. [`crate::Sim::war_allowed`] reads it × 900.
    pub rush_minutes: i32,
    /// `ELIMINATION`: 1 is the capital countdown.
    pub elimination: i32,
    /// `VICTORY`: 0 standard, 3 score, 4 time limit, 5 musical chairs, 6 wonder, 7
    /// territory, 8 economic, 9 tech race (`host-functions.md` §5).
    pub victory: i32,
    /// The wonder victory's points: rules.xml's `wonderwins` row that
    /// `WONDERWIN` indexes, its `DATA` (`Category.data[0]`, `+0x3c`).
    /// `Game::wonder_winning` and `create_buildings`' wonder arm compare
    /// against it whatever `VICTORY` is. Every capture on file sets
    /// `WONDERWIN 5`, the "8 Wonder Points" row (`docs/AI.md` §124).
    pub wonder_win_points: i32,
    /// The territory victory's share: rules.xml's `popwins` row that
    /// `POPWIN` indexes, its `DATA` — a percentage of the world's land
    /// (`GameDaemon::process_victory`'s `local_20`). Every capture on file
    /// sets `POPWIN 8`, "70% of World Territory" (`docs/AI.md` §126).
    pub pop_win_percent: i32,
    /// The score victory's goal: rules.xml's `scores` row that `SCORE_GOAL`
    /// (`GameInfo +0x3a`) indexes, its `DATA`. `None` until a lobby is read
    /// against an install, and the arm then never fires.
    pub score_goal: Option<i32>,
    /// The income victory's goal: rules.xml's `econwins` row that `ECONWIN`
    /// (`+0x3e`) indexes, its `DATA`, in whole goods; `None` as above.
    pub income_goal: Option<i32>,
    /// The time limit in minutes: rules.xml's `timelimits` row that
    /// `TIME_LIMIT` (`+0x3c`) indexes, its `DATA`; `None` as above, and for
    /// the custom scenario's entry
    /// ([`crate::leaders::endgame::CUSTOM_TIME_LIMIT`] and past).
    pub time_limit: Option<i32>,
    /// A musical chairs round in minutes: rules.xml's `chairs` row that
    /// `CHAIRS` (`+0x3d`) indexes, its `DATA`; `None` as above.
    pub chairs: Option<i32>,
    /// `GameInfo.flags & 4`, "No Nation Powers".
    pub no_nation_powers: bool,
    /// `semaphore[2] & 2`: a Conquer-the-World or scenario game.
    pub conquest: bool,
    /// `REVEAL_MAP`: 1 is the lobby's "Normal" (every run so far — the
    /// profile's value, whatever `check.ini` said); `> 1` makes
    /// `WorldData::was_seen` answer true everywhere.
    pub reveal_map: i32,
    /// The cannon-time uses: rules.xml's `cannontimes` row that
    /// `CANNON_TIMES` (`Game+0x33`) indexes, its `DATA` (`Category.data[0]`,
    /// `+0x3c`; the shipped rows are `0 1 2 4 8`). `Leader::init@006e3930`
    /// seeds every leader's `cannon_time` (`+0x48`) with it, and only the
    /// multiplayer command 0x4d steps it (`docs/LEADERS.md` §16.2).
    pub cannon_time: i32,
    /// `GameInfo.seed` (`GAMEINFO`'s `(int)seed`): the lobby's seed, which
    /// is **not** `world->seed` ([`crate::Sim::game_seed`]). Its readers
    /// are `GraphicPieces::get_unit_gpiece@0090c030:37`, a gaia figure's
    /// variant `(seed + o) % 3`, and `Leader::diplomacy@006bc950:188`,
    /// the war plan's span (still read off the world seed here, lane
    /// 4341's, `docs/LEADERS.md` §8.2). `None` where the lobby printed none; then
    /// [`crate::Sim::info_seed`] falls back to the world seed (item 4347).
    pub seed: Option<i32>,
}

impl Lobby {
    /// **`world+0x30`**, the map made: the type `compute_site_stats` tests
    /// for `0xc` and `0x11`. The lobby's style unless that was random.
    pub fn map_made(&self) -> i32 {
        self.map_made.unwrap_or(self.map_style)
    }
}

impl Default for Lobby {
    fn default() -> Lobby {
        Lobby {
            team_style: 1,
            map_style: 14,
            map_made: None,
            map_style_name: "Great Lakes".to_string(),
            difficulty: 0,
            starting_town: 2,
            start_list: [0, 1, 2, 3, 4, 5, 6, 7],
            pop_limit: crate::DEFAULT_POP_LIMIT,
            starting_resources: 1,
            starting_resources2: 1,
            starting_resources_row: (1, 1),
            starting_spread: [0; 6],
            starting_technology: 0,
            starting_technology2: 0,
            ending_technology: 7,
            game_rules: 1,
            tech_cost: 3,
            rush_rules: 0,
            rush_minutes: 0,
            elimination: 1,
            victory: 0,
            wonder_win_points: 8,
            pop_win_percent: 70,
            score_goal: None,
            income_goal: None,
            time_limit: None,
            chairs: None,
            no_nation_powers: false,
            conquest: false,
            reveal_map: 1,
            cannon_time: 0,
            seed: None,
        }
    }
}

impl Lobby {
    /// `starting_resources == 8`.
    pub fn resources_unlimited(&self) -> bool {
        self.starting_resources == 8
    }

    /// `get_starting_resources(who)`: the asymmetric-teams row for team 0
    /// under `GAME_RULES == 8`, else the ordinary one.
    pub fn starting_resources_for(&self, team: i32) -> i32 {
        if self.game_rules == 8 && team == 0 {
            self.starting_resources2
        } else {
            self.starting_resources
        }
    }
}

/// The inputs `production_ai_setup` reads besides the ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoodsSetup {
    pub city_num: i32,
    /// `get_diff()`.
    pub difficulty: i32,
    /// `starting_resources == 8`.
    pub resources_unlimited: bool,
    /// `has_tribe_bonus(0x13)` — the Lakota.
    pub lakota: bool,
    /// The next age's price per good, `get_cost(age_type, g, …)`, when the
    /// current age is an age type; `None` otherwise.
    pub next_age_cost: Option<[i32; RESOURCES]>,
    /// `type_avail(g, 1) != 0` per good.
    pub available: [bool; RESOURCES],
    /// `get_mod_resource_cap(g)` per good, in sixteenths.
    pub cap: [i32; RESOURCES],
}

/// `production_ai_setup@006c83e0`, read whole — `docs/AI.md` §2.5 — up to
/// and excluding `market_speculation`. Writes the leader's `econ`, `rate`,
/// `worst_good`, `best_good`, `shortages`, and on difficulties below 3
/// clamps the ledger's stockpile.
pub fn goods_picture(leader: &mut Leader, ledger: &mut Ledger, s: &GoodsSetup) {
    leader.shortages = 0;
    leader.worst_good = 0;
    leader.best_good = 0;
    if s.resources_unlimited {
        for e in &mut leader.econ {
            *e |= 8;
        }
        return;
    }
    // 2. The easy-difficulty stockpile clamp.
    if s.difficulty < 3 {
        let mut m = match s.next_age_cost {
            Some(cost) => {
                let mut m = 0;
                for (&avail, &c) in s.available.iter().zip(cost.iter()) {
                    if avail && c > m {
                        m = c;
                    }
                }
                let m = m.max(300);
                match s.difficulty {
                    0 => m * 3 / 2,
                    1 => m * 2,
                    _ => m * 5 / 2,
                }
            }
            None => 11000,
        };
        if m < 0 {
            m = 0;
        }
        if m != 0 {
            for g in 0..RESOURCES {
                let bucket = ledger.bucket[g];
                if m < bucket {
                    ledger.escrow[g] = ledger.escrow[g] * m / bucket;
                    ledger.bucket[g] = m;
                }
            }
        }
    }
    // 3. The rate pass.
    let mut lowest = 99_999_999;
    let mut highest = -99_999_999;
    for g in 0..RESOURCES {
        leader.econ[g] = 0;
        let r = s.cap[g].min(ledger.income[g]);
        leader.rate[g] = r / 16;
        if s.available[g] {
            let rate = leader.rate[g];
            if rate < lowest {
                leader.worst_good = g;
                lowest = rate;
            }
            if rate > highest {
                leader.best_good = g;
                highest = rate;
            }
            if rate < 30 {
                leader.econ[g] |= 1;
                leader.shortages += 1;
            }
        }
    }
    // 4. The threshold pass.
    for g in 0..RESOURCES {
        if !s.available[g] {
            leader.econ[g] = 0;
            continue;
        }
        let cap = s.cap[g];
        let mut lo = (s.city_num * 15).min(cap / 32);
        let mut hi = (s.city_num * 30).min(cap / 16 * 4 / 5);
        if s.city_num > 4 {
            lo = cap / 32;
            hi = (cap / 16 * 3 / 4).min(175);
        }
        lo = lo.min(250);
        hi = hi.min(350);
        if g >= 2 && s.city_num < 3 {
            lo = 20;
            hi = s.city_num * 20;
            if leader.econ[g] & 1 != 0 {
                leader.econ[g] &= !1;
                leader.shortages -= 1;
            }
        }
        if ledger.income[g] < cap {
            if leader.rate[g] < lo {
                leader.econ[g] |= 2;
            }
            if leader.rate[g] < hi {
                leader.econ[g] |= 4;
                continue;
            }
        }
        leader.econ[g] |= 8;
    }
    // 5. The two-city food/wood balance.
    if s.city_num > 2 {
        return;
    }
    let clear_rest = |econ: &mut [i32; RESOURCES], bit: i32| {
        for e in econ.iter_mut().skip(2) {
            *e &= !bit;
        }
    };
    if leader.econ[0] & 4 == 0 || s.lakota {
        if leader.econ[1] & 4 != 0 {
            leader.econ[0] &= !4;
            clear_rest(&mut leader.econ, 4);
        }
    } else {
        leader.econ[1] &= !4;
        clear_rest(&mut leader.econ, 4);
    }
    if leader.econ[0] & 2 == 0 || s.lakota {
        if leader.econ[1] & 2 == 0 {
            return;
        }
        if leader.econ[0] & 2 != 0 {
            leader.econ[0] = (leader.econ[0] & !2) | 4;
        }
    } else if leader.econ[1] & 2 != 0 {
        leader.econ[1] = (leader.econ[1] & !2) | 4;
    }
    for e in leader.econ.iter_mut().skip(2) {
        if *e & 2 != 0 {
            *e = (*e & !2) | 4;
        }
    }
}

#[cfg(test)]
mod tests;

// The files of `ai/` (item 4012, `docs/STRUCTURE.md` §3).
pub mod ai_build;
pub mod ai_census;
pub mod ai_drive;
pub mod ai_host;
pub mod ai_load;
pub mod ai_make;
pub mod ai_place;
pub mod ai_research;
pub mod ai_sites;
pub mod ai_toggle;
pub mod ai_types;
pub mod ai_units;
pub mod bhs;
pub mod relative_value;
pub mod scenario_add;

// `ai/army/` (item 4012, `docs/STRUCTURE.md` §3).
pub mod army;

// `ai/transport/` (item 4012, `docs/STRUCTURE.md` §3).
pub mod transport;

/// The `ai/` subsystem's fields of [`crate::Sim`] (`docs/STRUCTURE.md`
/// §3, item 4016): moved whole, each with its doc, in `Sim`'s order.
#[derive(Clone, Debug)]
pub struct AiState {
    /// The engine's global `GameAccess::ai_off`, which the `ai off` cheat
    /// toggles (`Game::action_cheat_ai_toggle@005930c0` is the whole of
    /// it: one flag, flipped, in a single-player game). Three readers in
    /// the simulation's own territory — `Leader::production_ai`'s head,
    /// `Leader::diplomacy`'s head, and the computer block of
    /// `Unit::think@005f6e40:205` — and they are what `docs/INPUT.md` §11
    /// models. Off by default; the golden record's interpreter sets it,
    /// and the order replay's `cheat_ai_toggle` flips it
    /// ([`crate::Sim::process_cheat_ai_toggle`], item 4283).
    pub ai_off: bool,
    /// The lobby's option block, as the AI reads it — `docs/AI.md` §12.1.
    pub lobby: crate::ai::Lobby,
    /// `ScenarioData::find_counters[]` and `ScriptTimers` — the global
    /// state the script host functions keep between calls.
    pub script_env: crate::ai::ai_host::ScriptEnv,
    /// The loaded opening scripts and their statics, once
    /// [`Sim::load_scripts`] has run; `None` is a game with no script.
    pub scripts: Option<crate::ai::ai_host::Scripts>,
    /// One per player: the production AI's state — the step machine, the
    /// personality, the make list, the goods picture (`docs/AI.md` §2).
    /// A human's is never stepped.
    pub ai: Vec<crate::ai::Leader>,
    /// `ai_speed`: 1, plus one per `ai speed increase` cheat.
    pub ai_speed: i32,
    /// One per player: the transport level bits, the lock and the scouts
    /// option (`docs/TRANSPORT.md` §2).
    pub transport: Vec<crate::ai::transport::LeaderTransport>,
    /// One per player: the docks registry (`docs/TRANSPORT.md` §5).
    pub docks: Vec<crate::ai::transport::Docks>,
    /// One per player: the sixteen army slots (`docs/ARMY.md`).
    pub armies: Vec<crate::ai::army::Armies>,
}
