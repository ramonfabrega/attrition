//! Buildings: the type, the construction clock, the site's hit points, repair
//! and refunds — `docs/CITIES.md` §1.5, §3, §9.
//!
//! A building type is a row of `buildingrules.xml` with a footprint, a flag
//! string and a lineage, and the arithmetic here is what turns that row into a
//! site that a builder advances and a rival knocks down. The nation, wonder and
//! tech layers enter as inputs — [`BuildMods`], [`ClockMods`], [`HitsMods`] —
//! the way every other mechanic takes them, because the layers that produce
//! them do not exist yet and the arithmetic is complete without them.

use crate::combat;
use crate::core::tuning::Tuning;
use crate::economy::cost;
use crate::tech;

/// The `BUILD_FLAGS` letters the placement, counting and capture code test —
/// `docs/CITIES.md` §1.5. Letter `c` is bit `c − 'a'`, digit `d` is bit
/// `d − '0' + 25`.
pub mod flags {
    /// `a`: with `b`, domain 2. Nearly every shipped building carries `a`
    /// alone, where it means nothing to this mechanic.
    pub const DOCK_DOMAIN: u32 = 0x1;
    /// `b`: has a water domain.
    pub const WATER: u32 = 0x2;
    /// `c`: upgrades in place (`docs/TECH.md`).
    pub const UPGRADES: u32 = 0x4;
    /// `e`: does not need a city; counted in `num_buildings` even outside one;
    /// not converted on capture.
    pub const NO_CITY: u32 = 0x10;
    /// `f`: exempt from the friendly-territory test (no shipped building).
    pub const TERRITORY_EXEMPT: u32 = 0x20;
    /// `g`: a gatherer.
    pub const GATHERER: u32 = 0x40;
    /// `j`: one per city.
    pub const ONE_PER_CITY: u32 = 0x200;
    /// `k`: always `BLOCKED_NEED_WALL` (unused).
    pub const NEED_WALL: u32 = 0x400;
    /// `l`: must stand inside a Large City or better (unused).
    pub const NEEDS_TOWN: u32 = 0x800;
    /// `n`: not civilian — exempt from conversion on capture.
    pub const NOT_CIVILIAN: u32 = 0x2000;
    /// `1` — **derived**: in an upgrade line. `Types::init` marks both the
    /// child and its `FROM` parent. Nothing reads it yet.
    pub const UPGRADE_LINE: u32 = 0x400_0000;
    /// `2` — **derived**, and the previous name for it, `DEEP_QUEUE`, was
    /// only half right: `TechType::set_research` marks every building in the
    /// lineage of a tech's `WHERE`, so this is "a technology is researched
    /// here" and the queue depth of 10 is one of its consequences
    /// (`docs/DATALAYER.md`, "The derived words no column carries").
    pub const RESEARCH_HERE: u32 = 0x800_0000;
    /// `3`: a flat gatherer (farm, oil) — derived, see [`init_final_flags`].
    pub const FLAT: u32 = 0x1000_0000; // absorbs BuildTypeData::is_flat
    /// `4` — **derived**: `SpellType::init` marks a craft's `FROM`/`FROM2`
    /// when it is a building. Only the Small City carries it.
    pub const CRAFT_HERE: u32 = 0x2000_0000;
    /// `5` — **derived**: `UnitType::init` marks a producible unit's `WHERE`
    /// when the unit also has an `ATTACK`, is military, and the building is
    /// not in the city line. `BuildTypeData::is_military_trainer` reads it on
    /// the **root** of the `FROM` chain — [`is_military_trainer`].
    pub const MILITARY_TRAINER: u32 = 0x4000_0000;
    /// `6` — **derived**: `UnitType::init` marks the `WHERE` of every unit
    /// that is not `FLAGS p`. `is_training_building` reads it on the root —
    /// [`is_training_building`].
    pub const TRAINS: u32 = 0x8000_0000;

    /// Parses a `BUILD_FLAGS` string the way `BuildType::init` does: a letter
    /// `c` is bit `c − 'a'` and a digit **`1`..`9`** is bit `d + 25`. `0` is
    /// below the digit branch's own `< '1'` test and falls into the letter
    /// one, where `(0x30 − 0x61) & 0x1f` is 15; no shipped row has one.
    pub fn parse(s: &str) -> u32 {
        let mut f = 0;
        for c in s.chars() {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_lowercase() {
                f |= 1 << (c as u32 - 'a' as u32);
            } else if ('1'..='9').contains(&c) {
                f |= 1 << (c as u32 - '0' as u32 + 25);
            } else if c == '0' {
                f |= 1 << 15;
            }
        }
        f
    }
}

/// The named root of a type's lineage — the `TypeIndex` values the rules
/// test with `is(t, 0)`. A derived type (Keep, Castle, Large City) names its
/// own identity where the rules test it and otherwise `Other`, and reaches its
/// root through [`BuildType::from`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ident {
    /// `VILLAGE` (0x19e) — the Small City, the root of every city.
    Village,
    /// `TOWN` (0x19f) — the Large City.
    Town,
    /// `METROPOLIS` (0x1a0) — the Major City.
    Metropolis,
    /// `FORBIDDENCITY` (0x213) — a wonder that is also a level-three city.
    ForbiddenCity,
    Farm,
    Woodcutter,
    Mine,
    University,
    OilWell,
    OilPlatform,
    Granary,
    Lumbermill,
    Smelter,
    Refinery,
    Library,
    Market,
    Temple,
    Senate,
    /// `TOWER` (0x1b7), the root of Keep and Stockade.
    Tower,
    /// `FORTX` (0x1bb), the root of Castle, Fortress, Redoubt and the Red Fort.
    Fort,
    Lookout,
    Barracks,
    Stable,
    AutoPlant,
    SiegeFactory,
    Factory,
    /// `DOCK`, the root of Anchorage and Shipyard.
    Dock,
    Airbase,
    MissileSilo,
    AirDefense,
    RedFort,
    /// A wonder with no rule of its own here.
    Wonder,
    #[default]
    Other,
}

/// A building's domain — `ObjectTypeData::domain` as `BuildType::set_domain`
/// derives it from the flags: 0 land, 1 water, 2 both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildDomain {
    #[default]
    Land,
    Water,
    Both,
}

/// A building type — one `BUILDING` record, as far as this mechanic reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildType {
    pub ident: Ident,
    /// The type this one upgrades from — its `FROM` line — as an index into
    /// [`crate::Sim::build_types`]. The lineage tests walk it.
    pub from: Option<usize>,
    /// The type this one upgrades to, if any.
    pub to: Option<usize>,
    /// The footprint, in tiles.
    pub x_size: i32,
    pub y_size: i32,
    /// `BEHIND_HEIGHT` (`BuildType+0x2dc`, `BuildType::init@00632340`;
    /// −1 when the record has none): how many tiles back along the
    /// diagonal a started building hides ([`crate::Sim::mark_behind_tiles`]).
    pub behind_height: i32,
    /// `LOS` and `SCIENCE_LOS`, in tiles — what `Wall::update_los@0063eeb0`
    /// (the slot `Build` shares) reads for a finished building, and the
    /// input to the fog disc `Build::activate` throws
    /// (`docs/VISION.md` §2.1).
    pub los: i32,
    pub science_los: i32,
    /// The `BUILD_FLAGS` bits; see [`flags`].
    pub flags: u32,
    /// `JOB_TIME`: the construction time's base, in frames at `1/1`.
    pub job_time: i32,
    /// `HITS`.
    pub hits: i32,
    /// `GARRISON_MAX`.
    pub garrison_max: i32,
    /// `ATTACK` — non-zero makes a building defensive.
    pub attack: i32,
    /// `PLUNDER` and `PLUNDER_GOOD`, a resource index.
    pub plunder_value: i32,
    pub plunder_good: Option<usize>,
    /// Whether the type is a wonder (`PYRAMIDS..SPACEPROGRAM`).
    pub wonder: bool,
    /// `WONDER_VAL` (`BuildTypeData::wonder_val`, `+0x2d0`, read by
    /// `BuildType::init@00632340`): a wonder's points — Pyramids 1, Tikal
    /// 2, Kremlin 6. Only [`BuildType::wonder_points`] reads it.
    pub wonder_val: i32,
    /// The price, for refunds and repairs.
    pub price: cost::Price,
    /// Its entry in the tech tree, which gates `type_avail` for the city
    /// level-up.
    pub tree: Option<tech::TypeId>,
    /// Its combat columns, for a building that shoots — `docs/COMBAT.md`.
    pub combat: Option<combat::Profile>,
    /// `BuildData::get_shot@0062dd90`'s exact-type arms (`TypeIndex`, not
    /// a line): `Some(n)` for the types its switch names, `None` for every
    /// other type, which reads the owner's `ages` (`docs/COMBAT.md` §9.1).
    pub shot: Option<i32>,
    /// `BuildType::mask` — the per-tile blocking template
    /// `BuildType::init_build_mask@006310b0` reads, `x_size × y_size` bytes
    /// row-major by `y` (`mask[y × x_size + x]`), 1 where
    /// `BuildType::mask_me@006312a0` calls `World::set_blocked_at` and 0
    /// where it *clears* the bit. Empty when nothing loaded it, in which
    /// case [`BuildType::blocks`] falls back on [`flags::FLAT`].
    ///
    /// The names come from the graphic, not the rules row: `building_
    /// graphics.xml`'s `mask=` attribute selects one of the 36 named grids
    /// in `masks.txt` (`docs/DATALAYER.md`). It is the difference between a
    /// Mine (`2x2 solid`) and a Woodcutter's Camp (`2x2 gather`, which
    /// blocks nothing), and between a city's 7×7 footprint and the 6×6 it
    /// actually blocks (`7x7 extra space`).
    pub block_mask: Vec<u8>,
}

impl BuildType {
    pub const fn has(&self, f: u32) -> bool {
        self.flags & f != 0
    }

    /// `BuildType::set_domain`.
    pub const fn domain(&self) -> BuildDomain {
        if self.flags & flags::WATER != 0 {
            if self.flags & flags::DOCK_DOMAIN != 0 {
                BuildDomain::Both
            } else {
                BuildDomain::Water
            }
        } else {
            BuildDomain::Land
        }
    } // twin of BuildType::set_domain

    /// `ObjectTypeData::get_wonder_value@00661ba0`, the slot `+0x118` of
    /// `BuildTypeData`'s vtable (`0xb428d4`, read off the PE's RTTI): the
    /// type's `WONDER_VAL` when `TypeData::is_wonder_type` answers — the
    /// `TypeIndex` range `0x20e..=0x21e` that is [`BuildType::wonder`] —
    /// and 0 for any other type. The Courtyard Fountain and the Red Fort
    /// carry a `WONDER_VAL` and are worth nothing here (`docs/AI.md` §124).
    pub const fn wonder_points(&self) -> i32 {
        if self.wonder { self.wonder_val } else { 0 }
    } // twin of ObjectTypeData::get_wonder_value

    /// `x_size × y_size`.
    pub const fn area(&self) -> i32 {
        self.x_size * self.y_size
    }

    /// `BuildTypeData::is_civilian`: neither `n` nor `e`.
    pub const fn is_civilian(&self) -> bool {
        self.flags & (flags::NOT_CIVILIAN | flags::NO_CITY) == 0
    }

    /// Whether the footprint tile `(u, v)` from the corner takes the blocked
    /// bit — [`BuildType::block_mask`] where one is loaded, and otherwise
    /// "everything but a flat type", which is what this crate assumed before
    /// the templates were read and is still what a hand-built type gets.
    pub fn blocks(&self, u: i32, v: i32) -> bool {
        if self.block_mask.is_empty() {
            return !self.has(flags::FLAT);
        }
        if !(0..self.x_size).contains(&u) || !(0..self.y_size).contains(&v) {
            return false;
        }
        usize::try_from(v * self.x_size + u)
            .ok()
            .and_then(|i| self.block_mask.get(i))
            .is_some_and(|&b| b == 1)
    }
}

/// The lineage test — `ObjectTypeData::is(t, strict = 0)`: `t` itself or
/// anything reached by walking `from`.
pub fn is(types: &[BuildType], t: usize, ident: Ident) -> bool {
    let mut cur = Some(t);
    let mut guard = 0;
    while let Some(i) = cur {
        if types[i].ident == ident {
            return true;
        }
        cur = types[i].from;
        guard += 1;
        if guard > types.len() {
            break;
        }
    }
    false
}

/// `BuildType::init_final_flags@00632070` — the **derived** `FLAT` bit.
///
/// `FLAT` is not a `BUILD_FLAGS` letter on any shipped row: the Farm's string
/// is `gda`, with no `3`. The loader ORs the bit in afterwards for three
/// lineages — `is(FARM) || is(OILWELL) || is(OILPLATFORM)` — and every
/// consumer reads it as `build_flags & 0x10000000` (the vtable's `is_flat`,
/// slot `+0x94`, is exactly `mov eax,[ecx+0x2c0]; and eax,0x10000000`).
///
/// Reading only the flag string therefore makes **nothing** flat, which sends
/// every farm through the non-flat wood/ore machine of `docs/ORDERS.md` §6.4
/// instead of the farm path of §6.5. Call this once per type after `from` is
/// linked. It is the tech audit's "read the loaders" lesson a third time.
pub fn init_final_flags(types: &mut [BuildType]) {
    for t in 0..types.len() {
        if is(types, t, Ident::Farm)
            || is(types, t, Ident::OilWell)
            || is(types, t, Ident::OilPlatform)
        {
            types[t].flags |= flags::FLAT;
        }
    }
}

/// The four building-index lists the derived `build_flags` bits are built
/// from — `docs/DATALAYER.md`, "The derived words no column carries".
///
/// Each is what the original's loader has in hand when it sets the bit: the
/// `WHERE` of every producible unit, the subset of those whose unit is a
/// military type outside the city line, the `WHERE` of every technology, and
/// the `FROM`/`FROM2` of every craft that names a building. Duplicates are
/// fine; the marks are idempotent.
#[derive(Clone, Debug, Default)]
pub struct Derived {
    pub trains: Vec<usize>,
    pub military_trains: Vec<usize>,
    pub research_at: Vec<usize>,
    pub craft_at: Vec<usize>,
}

/// The derived half of `build_flags`, in the order the original derives it:
/// [`flags::TRAINS`] and [`flags::MILITARY_TRAINER`] from `UnitType::init`'s
/// tail, [`flags::RESEARCH_HERE`] from `TechType::set_research` (which marks
/// the whole lineage of the `WHERE`, not just the named type),
/// [`flags::CRAFT_HERE`] from `SpellType::init`, [`flags::UPGRADE_LINE`] from
/// `Types::init` (both ends of every `FROM` link) and [`flags::FLAT`] from
/// `ObjectType::finalize_init_all`.
///
/// Reading only the flag string leaves **every** one of these clear, which
/// makes the Library's queue two deep, the Barracks no trainer, and half of
/// `create_buildings` unreachable. Call it once, after `from` is linked.
pub fn init_derived_flags(types: &mut [BuildType], d: &Derived) {
    for &b in &d.trains {
        types[b].flags |= flags::TRAINS;
    }
    for &b in &d.military_trains {
        types[b].flags |= flags::MILITARY_TRAINER;
    }
    for &root in &d.research_at {
        for t in 0..types.len() {
            if is_of(types, t, root) {
                types[t].flags |= flags::RESEARCH_HERE;
            }
        }
    }
    for &b in &d.craft_at {
        types[b].flags |= flags::CRAFT_HERE;
    }
    for t in 0..types.len() {
        if let Some(f) = types[t].from {
            types[t].flags |= flags::UPGRADE_LINE;
            types[f].flags |= flags::UPGRADE_LINE;
        }
    }
    init_final_flags(types);
}

/// `ObjectTypeData::is(root, 0)` over the `FROM` chain, by record index.
pub fn is_of(types: &[BuildType], t: usize, root: usize) -> bool {
    let mut cur = Some(t);
    let mut guard = 0;
    while let Some(c) = cur {
        if c == root {
            return true;
        }
        cur = types[c].from;
        guard += 1;
        if guard > types.len() {
            break;
        }
    }
    false
}

/// The root of a type's `FROM` chain — `BuildTypeData::fundamental_type`,
/// which is also what `basic_type` returns.
pub fn fundamental(types: &[BuildType], t: usize) -> usize {
    let mut cur = t;
    for _ in 0..types.len() {
        match types[cur].from {
            Some(f) => cur = f,
            None => break,
        }
    }
    cur
} // twin of BuildTypeData::fundamental_type

/// `BuildTypeData::is_military_trainer@0063bcf0` — the flag on the **root**.
pub fn is_military_trainer(types: &[BuildType], t: usize) -> bool {
    types[fundamental(types, t)].has(flags::MILITARY_TRAINER)
}

/// `BuildTypeData::is_training_building@00639de0` — likewise.
pub fn is_training_building(types: &[BuildType], t: usize) -> bool {
    types[fundamental(types, t)].has(flags::TRAINS)
}

/// `BuildTypeData::is_spellcaster@00639840` — [`flags::CRAFT_HERE`] on **any**
/// record of the `FROM` chain, the type's own first (unlike the two above,
/// which read the root alone; item 2083's sweep).
pub fn is_spellcaster(types: &[BuildType], t: usize) -> bool {
    let mut cur = t;
    for _ in 0..=types.len() {
        if types[cur].has(flags::CRAFT_HERE) {
            return true;
        }
        match types[cur].from {
            Some(f) => cur = f,
            None => return false,
        }
    }
    false
}

/// `Build::init@00629740`: the build queue's capacity. A trainer of any kind
/// holds twenty, a research building ten, and everything else **two** — the
/// last of which the first reading had as twenty.
pub fn queue_capacity(types: &[BuildType], t: usize) -> usize {
    if is_military_trainer(types, t) || is_training_building(types, t) {
        20
    } else if types[t].has(flags::RESEARCH_HERE) {
        10
    } else {
        2
    }
}

/// `BuildTypeData::is_city` = `is(VILLAGE, 0)`.
pub fn is_city(types: &[BuildType], t: usize) -> bool {
    is(types, t, Ident::Village)
}

/// `BuildTypeData::is_fort` = `is(FORTX, 0)`.
pub fn is_fort(types: &[BuildType], t: usize) -> bool {
    is(types, t, Ident::Fort)
}

/// `BuildTypeData::is_defensive@00473600`, and `WallData::is_defensive@00473650`, its body inlined on the
/// wall's record (`+0x18`): `is(TOWER, 0)`, `is(FORTX, 0)` and `is(AIRBASE, 0)` asked through the record's slot
/// `+0x60` **in that order**, the first true answering, and with none of them `attack` (`+0x1e8`) non-zero
/// (item 2083's sweep holds the order and the short circuit). `is` answers a lineage test.
pub fn is_defensive_by(mut is: impl FnMut(Ident) -> bool, attack: i32) -> bool {
    is(Ident::Tower) || is(Ident::Fort) || is(Ident::Airbase) || attack != 0
} // twin of BuildTypeData::is_defensive, WallData::is_defensive

/// `BuildTypeData::is_gather_enhancer@00472b50`: `is(GRANARY, 0)`, `is(LUMBERMILL, 0)`, `is(SMELTER, 0)` and
/// `is(REFINERY, 0)` (`0x1a7..=0x1aa`) asked through the record's slot `+0x60` **in that order**, the first true
/// answering (item 2090's sweep holds the order and the short circuit). `is` answers a lineage test.
pub fn is_gather_enhancer_by(mut is: impl FnMut(Ident) -> bool) -> bool {
    is(Ident::Granary) || is(Ident::Lumbermill) || is(Ident::Smelter) || is(Ident::Refinery)
} // twin of BuildTypeData::is_gather_enhancer

/// [`is_defensive_by`] on the port's records.
pub fn is_defensive(types: &[BuildType], t: usize) -> bool {
    is_defensive_by(|i| is(types, t, i), types[t].attack)
}

/// `BuildTypeData::is_tower` = `is(TOWER, 0)`.
pub fn is_tower(types: &[BuildType], t: usize) -> bool {
    is(types, t, Ident::Tower)
}

/// `BuildTypeData::is_dock` = `is(DOCK, 0)`.
pub fn is_dock(types: &[BuildType], t: usize) -> bool {
    is(types, t, Ident::Dock)
}

/// `BuildTypeData::get_city_level`: 1 for a city, 2 for a Large City, 3 for a
/// Major City or the Forbidden City; 0 for anything that is not a city.
pub fn city_level(types: &[BuildType], t: usize) -> i32 {
    match types[t].ident {
        Ident::Town => 2,
        Ident::Metropolis | Ident::ForbiddenCity => 3,
        _ if is_city(types, t) => 1,
        _ => 0,
    }
} // twin of BuildTypeData::get_city_level

/// `CityData::upgrades_to`: the next level's type, found by ident among
/// `types`, or `None` at the top.
pub fn upgrades_to(types: &[BuildType], t: usize) -> Option<usize> {
    let next = match types[t].ident {
        Ident::Metropolis | Ident::ForbiddenCity => return None,
        Ident::Village => Ident::Town,
        _ => Ident::Metropolis,
    };
    types.iter().position(|b| b.ident == next)
}

// ----------------------------------------------------------------------
// The construction clock
// ----------------------------------------------------------------------

/// The nation, wonder and tech layer of `Wall::update_construct_time`,
/// evaluated **once, at placement** — `docs/CITIES.md` §3.2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildMods {
    pub maya: bool,
    /// `has_preq(BUILDINGS_CREATED_FASTER)`.
    pub created_faster: bool,
    pub versailles: bool,
    pub tobacco: bool,
    pub british: bool,
    pub dutch: bool,
    pub romans: bool,
    /// The owner has no city yet — `city_num == 0` — at placement.
    pub no_city: bool,
    /// `LeaderData::get_building_speed_upgrade`, 0..3.
    pub speed_upgrade: i32,
}

/// `Wall::update_construct_time`: the stored base, `constr_time`. Evaluated
/// at placement and again whenever the owner's wall stats are recomputed
/// (`Leader::calc_wall_stats`, on the `0x8000000` dirty flag), so a tech or a
/// first city arriving mid-build does reach a site.
pub fn construct_base(t: &Tuning, types: &[BuildType], ty: usize, m: &BuildMods) -> i32 {
    let b = &types[ty];
    let mut c = b.job_time * 100;
    if m.maya && !b.wonder {
        c = c * 100 / (t.maya_building_speed + 100);
    }
    if m.created_faster {
        c = (c * 3) >> 2;
    }
    if m.versailles {
        c = c * 100 / (t.versailles_building_speed + 100);
    }
    if m.tobacco {
        c = c * 100 / (t.tobacco_building_speed + 100);
    }
    // `is(AIRDEFENSE 0x20b, 0)` through the object's slot `+0xb8` (the type's `+0x60` when that is the base
    // `ObjectData::is`): the lineage, so the Radar Air Defense and the SAM take it too. Row 98's British `2/2004`,
    // a `RADAR` (0x20c) placed on 6558, bakes 22556 there where `job_time × 100` is 30000 (item 4941).
    if m.british && is(types, ty, Ident::AirDefense) {
        c = c * 100 / (t.british_aa_speed + 100);
    }
    if m.dutch && is_fort(types, ty) && !b.wonder {
        c = c * 100 / (t.dutch_fort_speed + 100);
    }
    if m.romans && is_fort(types, ty) && !b.wonder {
        c = c * 100 / (t.roman_fort_speed + 100);
    }
    if m.no_city {
        c = t.capital_build_time * c / 100;
    }
    (10 - m.speed_upgrade.clamp(0, 3)) * c / 10
}

/// The four per-call clauses of `BuildData::construct_time`, as inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClockMods {
    /// An American's first wonder with no rival building the same one.
    pub free_first_wonder: bool,
    /// The owner's Hanging Gardens stand in this building's city.
    pub hanging_gardens: bool,
    /// The President is near.
    pub president: bool,
    /// Iroquois, a senate, and no senate ever finished.
    pub iroquois_first_senate: bool,
}

/// `BuildData::construct_time(0)`: what `job_counter` is measured against.
/// Never below 1.
pub fn construct_time(t: &Tuning, ty: &BuildType, base: i32, m: &ClockMods) -> i32 {
    let mut c = base;
    if ty.wonder && m.free_first_wonder {
        c = 1;
    }
    if !ty.wonder && m.hanging_gardens {
        c = (100 - t.hanging_gardens_build_time) * c / 100;
    }
    if m.president {
        c = c * 100 / (t.thepresident_building_speed + 100);
    }
    if m.iroquois_first_senate && ty.ident == Ident::Senate && t.iroquois_quick_senate != 0 {
        c = 0;
    }
    c.max(1)
}

/// What one builder adds this frame, before the harmonic share —
/// `Unit::do_build`: `ACCEL_CONSTRUCT`, quartered under attack unless the
/// Koreans' bonus applies.
pub const fn builder_amount(t: &Tuning, under_attack: bool, korean: bool) -> i32 {
    let a = t.accel_construct;
    if under_attack && !(korean && t.korean_build_under_fire != 0) {
        // The sign-fixed `>> 2` of the original: truncation toward zero.
        a / 4
    } else {
        a
    }
}

/// `Wall::do_construct`'s share for one builder: `max(1, amount / (helpers +
/// 1))`, `helpers` being how many already contributed this frame.
pub const fn contribution(amount: i32, helpers: i32) -> i32 {
    let s = amount / (helpers + 1);
    if s < 1 { 1 } else { s }
}

/// `v` rounded to the nearest `f32` (ties to even), as an integer: what
/// `cvtdq2ps` / `cvtpd2ps` make of an integer below 2^40.
fn f32_round(v: i64) -> i64 {
    let mag = v.unsigned_abs();
    let bits = 64 - mag.leading_zeros();
    if bits <= 24 {
        return v;
    }
    let shift = bits - 24;
    let (q, r) = (mag >> shift, mag & ((1 << shift) - 1));
    let half = 1u64 << (shift - 1);
    let q = if r > half || (r == half && q & 1 == 1) {
        q + 1
    } else {
        q
    };
    let out = (q << shift) as i64;
    if v < 0 { -out } else { out }
}

/// The test at the tail of `Wall::do_construct@006434d0`: `recalc_builds`
/// is raised when the job counter crossed 0.84 of the construct time this
/// call — `(float)new / (float)ct > 0.84f` and `(float)old / (float)ct <=
/// 0.84f`, `old` read signed (`cvtdq2ps`), the others unsigned through a
/// double, each division a single-precision one. `0x3f570a3d` is
/// `0xD70A3D * 2^-24` with an odd mantissa, so a quotient is above it exactly
/// when it reaches the midpoint to the next float, `0x1AE147B * 2^-25` (a
/// tie rounds to the even neighbour, which is above); a zero divisor is an
/// infinity or a NaN, and a NaN fails both tests.
pub fn recalc_crossed(old: i32, new: u32, ct_old: u32, ct_new: u32) -> bool {
    const MID: i128 = 0x1AE_147B;
    let (old, new) = (f32_round(i64::from(old)), f32_round(i64::from(new)));
    let (ct_old, ct_new) = (f32_round(i64::from(ct_old)), f32_round(i64::from(ct_new)));
    let above = if ct_new == 0 {
        new > 0
    } else {
        i128::from(new) << 25 >= MID * i128::from(ct_new)
    };
    let at_most = if ct_old == 0 {
        old < 0
    } else {
        i128::from(old) << 25 < MID * i128::from(ct_old)
    };
    above && at_most
}

// ----------------------------------------------------------------------
// Hit points
// ----------------------------------------------------------------------

/// The multipliers of `Wall::update_hits`, as inputs — `docs/CITIES.md` §3.4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitsMods {
    pub maya: bool,
    pub romans: bool,
    /// `LeaderData::get_building_hp_upgrade`, 0..3.
    pub hp_upgrade: i32,
    pub taj_mahal: bool,
    pub red_fort: bool,
    pub nubians: bool,
    pub tikal: bool,
    /// The temple border tech level, 1..4, of a player whose city has a
    /// temple; 0 without.
    pub temple_level: i32,
}

/// The constants `Wall::update_hits@0063f0d0` reads, by their `Constants`
/// offsets: `+0x58c`, `+0x5fc`, `+0x154`, `+0x4f8`, `+0x4c8`, `+0x5cc`,
/// `+0x4a0`, `+0xc48`, `+0xb08` and the temple table at `+0x158`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitsConsts {
    pub maya: i32,
    pub roman: i32,
    pub upgrade: i32,
    pub taj: i32,
    pub red_fort: i32,
    pub nubian: i32,
    pub tikal: i32,
    pub senate: i32,
    /// `ctw_missionaries_bonus`, read only under the Conquer the World
    /// semaphore, which this port does not carry (0 here).
    pub ctw: i32,
    pub temple: [i32; 5],
}

impl HitsConsts {
    pub fn of(t: &Tuning) -> Self {
        Self {
            maya: t.maya_building_hp,
            roman: t.roman_fort_hp,
            upgrade: t.building_hp_upgrade,
            taj: t.taj_building_hp,
            red_fort: t.red_fort_fort_hps,
            nubian: t.nubian_hit_points,
            tikal: t.tikal_temple_hp,
            senate: t.senate_hp_bonus,
            ctw: 0,
            temple: t.temple_upgrade_hp,
        }
    }
}

/// What `Wall::update_hits` asks of the world, one method a call it makes, in
/// the order it makes them (`Wall::update_hits@0063f0d0`; item 2400's sweep
/// holds the order, the arguments and the short circuits).
pub(crate) trait HitsAsk {
    /// `Object::update_hits(param)` — the type's hits.
    fn base_hits(&mut self, param: i32) -> i32;
    /// `LeaderData::has_tribe_bonus(n)`.
    fn tribe(&mut self, n: i32) -> bool;
    /// The type record's slot `+0xfc`: is a fort.
    fn is_fort(&mut self) -> bool;
    /// `is(id, 0)`: slot `+0xb8` of the object, or — it being the base
    /// `ObjectData::is` — slot `+0x60` of the type record.
    fn is_line(&mut self, id: i32) -> bool;
    /// The object's slot `+0x2c`.
    fn wonder_flag(&mut self) -> bool;
    /// `LeaderData::get_building_hp_upgrade`.
    fn hp_upgrade(&mut self) -> i32;
    /// `LeaderData::has_wonder(id)`.
    fn has_wonder(&mut self, id: i32) -> bool;
    /// The object's slot `+0x20`.
    fn slot20(&mut self) -> bool;
    /// The object's slot `+0x4c`, `WallData::is_active` (`flags & 4`).
    fn is_active(&mut self) -> bool;
    /// The owning city's index (`+0x72` of the objects table's slot `+0xac`
    /// answer) is not negative.
    fn city_index_ok(&mut self) -> bool;
    /// `CityData::get_level` of that city.
    fn city_level(&mut self) -> i32;
    /// That city's flag `+4 & 0x80`: a Temple.
    fn city_has_temple(&mut self) -> bool;
    /// `LeaderData::has_preq(TEMPLEHP4)`.
    fn has_preq_temple4(&mut self) -> bool;
    /// `LeaderData::get_temple_hp`.
    fn temple_hp(&mut self) -> i32;
    /// `game->semaphore.ptr[2] & 2`: the Conquer the World mode.
    fn ctw_semaphore(&mut self) -> bool;
    /// `LeaderData::has_conquest_bonus(0x20)`.
    fn has_conquest_missionaries(&mut self) -> bool;
    /// The object's slot `+0x18c` called with 0: `construct_time(0)`.
    fn construct_time(&mut self) -> u32;
    /// `ObjectData::can_carry(AIR)`.
    fn can_carry_air(&mut self) -> bool;
    /// `Object::eject_contents(1, -1, 0, 1)`.
    fn eject_contents(&mut self);
}

/// `Wall::update_hits`'s own fields: `+8 & 0x20` (a city), `+0x48` the job
/// counter (read unsigned), `+0x24` the damage taken, `+0x28 >= 0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HitsSelf {
    pub city_flag: bool,
    pub job_counter: u32,
    pub taken: i32,
    pub slot28_nonneg: bool,
    pub param: i32,
}

/// What `Wall::update_hits` wrote and answered: `+0x20`, `+0x54`, the answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HitsOut {
    pub full: i32,
    pub current: i32,
    pub ret: i32,
}

/// `(k + 100) * h / 100` in the original's 32-bit signed arithmetic.
const fn hits_pct(k: i32, h: i32) -> i32 {
    k.wrapping_add(100).wrapping_mul(h) / 100
}

/// `Wall::update_hits@0063f0d0` through `+0x20`: the type's hits through the
/// multipliers — `docs/CITIES.md` §3.4.
pub(crate) fn full_hits_steps(c: &HitsConsts, me: &HitsSelf, q: &mut impl HitsAsk) -> i32 {
    let mut h = q.base_hits(me.param);
    if q.tribe(1) {
        h = hits_pct(c.maya, h);
    }
    if q.tribe(6) && (q.is_fort() || q.is_line(0x1b7)) && !q.wonder_flag() {
        h = hits_pct(c.roman, h);
    }
    let up = q.hp_upgrade();
    h = c.upgrade.wrapping_mul(up).wrapping_add(100).wrapping_mul(h) / 100;
    if q.has_wonder(0x21b) {
        h = hits_pct(c.taj, h);
    }
    if q.has_wonder(0x216) && q.is_fort() && !q.wonder_flag() {
        h = hits_pct(c.red_fort, h);
    }
    if q.is_line(0x1b4) && q.tribe(4) && c.nubian != 0 {
        h = hits_pct(c.nubian, h);
    }
    if !me.city_flag {
        // Not a city: the Senate's bonus, once it is built and standing in a
        // city, and not a fort, tower or lookout.
        if q.slot20()
            && q.is_active()
            && q.city_index_ok()
            && !q.is_fort()
            && !q.is_line(0x1b7)
            && !q.is_line(0x209)
        {
            let level = q.city_level();
            h = h.wrapping_add(c.senate.wrapping_mul(level.wrapping_sub(1)).wrapping_mul(h) / 100);
        }
    } else if q.is_active() && q.city_index_ok() && q.city_has_temple() {
        let k = if q.has_preq_temple4() {
            4
        } else {
            q.temple_hp()
        };
        let mut bonus = c.temple[(k.clamp(1, 5) - 1) as usize];
        if q.has_wonder(0x214) {
            bonus = c
                .tikal
                .wrapping_add(100)
                .wrapping_mul(bonus)
                .wrapping_add(99)
                / 100;
        }
        h = hits_pct(bonus, h);
        if q.ctw_semaphore() && q.has_conquest_missionaries() {
            h = hits_pct(c.ctw, h);
        }
    }
    h
}

/// The whole of `Wall::update_hits@0063f0d0`: [`full_hits_steps`], the site's
/// growing figure ([`site_hits`], while not active), and the ejection of a
/// garrison a hit has outgrown.
pub(crate) fn update_hits_steps(c: &HitsConsts, me: &HitsSelf, q: &mut impl HitsAsk) -> HitsOut {
    let full = full_hits_steps(c, me, q);
    let mut cur = full;
    if !q.is_active() {
        let ct = q.construct_time();
        if me.job_counter < ct {
            cur = site_hits(full, me.job_counter as i32, ct as i32, q.wonder_flag());
        }
    }
    if me.taken >= cur && me.slot28_nonneg && !q.can_carry_air() {
        q.eject_contents();
    }
    HitsOut {
        full,
        current: cur,
        ret: if me.param != 0 { full } else { cur },
    }
}

/// [`HitsAsk`] on the port's records: the building type, the nation's
/// layers as [`HitsMods`], and what the city says.
pub(crate) struct PortAsk<'a> {
    pub types: &'a [BuildType],
    pub ty: usize,
    pub active: bool,
    pub city_level: i32,
    pub has_temple: bool,
    pub m: &'a HitsMods,
    pub construct_time: u32,
    /// Set by `eject_contents`.
    pub ejects: bool,
}

impl HitsAsk for PortAsk<'_> {
    fn base_hits(&mut self, _param: i32) -> i32 {
        self.types[self.ty].hits
    }
    fn tribe(&mut self, n: i32) -> bool {
        match n {
            1 => self.m.maya,
            6 => self.m.romans,
            4 => self.m.nubians,
            _ => false,
        }
    }
    fn is_fort(&mut self) -> bool {
        is_fort(self.types, self.ty)
    }
    fn is_line(&mut self, id: i32) -> bool {
        match id {
            // The Tower and the Lookout are read as lines, `is(0x1b7, 0)` and
            // `is(0x209, 0)`: the Keep, the Stockade and the Bunker are
            // Towers here (item 1275). The Market is read by its ident.
            0x1b7 => is_tower(self.types, self.ty),
            0x209 => is(self.types, self.ty, Ident::Lookout),
            0x1b4 => self.types[self.ty].ident == Ident::Market,
            _ => false,
        }
    }
    fn wonder_flag(&mut self) -> bool {
        self.types[self.ty].wonder
    }
    fn hp_upgrade(&mut self) -> i32 {
        self.m.hp_upgrade.clamp(0, 3)
    }
    fn has_wonder(&mut self, id: i32) -> bool {
        match id {
            0x21b => self.m.taj_mahal,
            0x216 => self.m.red_fort,
            0x214 => self.m.tikal,
            _ => false,
        }
    }
    fn slot20(&mut self) -> bool {
        true
    }
    fn is_active(&mut self) -> bool {
        self.active
    }
    fn city_index_ok(&mut self) -> bool {
        self.city_level > 0
    }
    fn city_level(&mut self) -> i32 {
        self.city_level
    }
    fn city_has_temple(&mut self) -> bool {
        self.has_temple && self.m.temple_level > 0
    }
    fn has_preq_temple4(&mut self) -> bool {
        self.m.temple_level == 4
    }
    fn temple_hp(&mut self) -> i32 {
        self.m.temple_level
    }
    fn ctw_semaphore(&mut self) -> bool {
        false
    }
    fn has_conquest_missionaries(&mut self) -> bool {
        false
    }
    fn construct_time(&mut self) -> u32 {
        self.construct_time
    }
    fn can_carry_air(&mut self) -> bool {
        false
    }
    fn eject_contents(&mut self) {
        self.ejects = true;
    }
}

/// `Wall::update_hits`'s full-health figure, `myhits`: the type's hits
/// through the multipliers. `city_level` is the level of the city the
/// building stands in (0 outside one); `has_temple` whether that city has a
/// temple (read only for a city building).
pub fn full_hits(
    t: &Tuning,
    types: &[BuildType],
    ty: usize,
    active: bool,
    city_level: i32,
    has_temple: bool,
    m: &HitsMods,
) -> i32 {
    let mut q = PortAsk {
        types,
        ty,
        active,
        city_level,
        has_temple,
        m,
        construct_time: 0,
        ejects: false,
    };
    let me = HitsSelf {
        city_flag: is_city(types, ty),
        ..HitsSelf::default()
    };
    full_hits_steps(&HitsConsts::of(t), &me, &mut q)
}

/// The construction scaling of `update_hits`: a site's current full-health
/// figure, `construct_hits`. Linear from ~0 to full; a wonder from half.
pub const fn site_hits(full: i32, job_counter: i32, construct_time: i32, wonder: bool) -> i32 {
    // The original compares and shifts them unsigned (`jae`, `shr`).
    let (jc, ct) = (job_counter as u32, construct_time as u32);
    if jc >= ct {
        return full;
    }
    let a = if (jc >> 5) < 1 { 1 } else { (jc >> 5) as i32 };
    let b = if (ct >> 5) < 1 { 1 } else { (ct >> 5) as i32 };
    if !wonder {
        let h = a.wrapping_mul(full) / b;
        if h < 1 { 1 } else { h }
    } else {
        let grown = (full / 2).wrapping_mul(a) / b;
        full.wrapping_add(1) / 2 + if grown < 1 { 1 } else { grown }
    }
}

/// `Object::take_damage` on a site: `lost × 50` off `job_counter` per hit,
/// `lost` the whole points taken after the sixteenths carry (item 1350).
pub const fn progress_lost(whole: i32) -> i32 {
    whole * 50
}

// ----------------------------------------------------------------------
// Refund and repair
// ----------------------------------------------------------------------

/// `Object::disband`'s partial refund for an unfinished building: the
/// fraction of the price not yet built. The original computes `cost × (ct −
/// jc2) / ct` in `float`; this is the pinned rational, which agrees except
/// within rounding of an integer boundary (`docs/CITIES.md` §11).
pub const fn refund(cost: i32, construct_time: i32, job_counter_2: i32) -> i32 {
    if construct_time <= 0 {
        return cost;
    }
    let left = construct_time - job_counter_2;
    if left <= 0 {
        return 0;
    }
    ((cost as i64) * (left as i64) / (construct_time as i64)) as i32
}

/// What `Unit::do_repair@005ee420`'s period asks of its target, in the
/// machine's own integers (item 3346).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RepairTarget {
    /// The helper byte (`+0x64`) of the target's record, before this
    /// repairer is counted.
    pub helpers: i32,
    /// `construct_time(1)`.
    pub construct_time: i32,
    /// `hits(0)`.
    pub hits: i32,
    /// `constants->accel_construct`.
    pub accel: i32,
    /// A city building; and whether it is a captured one.
    pub city: bool,
    pub captured: bool,
    /// The Koreans' `korean_repair` percent, zero for anyone else (or for a
    /// Korean the constant is zero for).
    pub korean_repair: i32,
    /// `build_masks & 0x20` and `& 0x10`, already zero for a Korean who
    /// shrugs off fire.
    pub under_attack: bool,
    pub fresh_hit: bool,
}

/// The repair period, in frames × 256 per hit point — the original's own
/// `int` arithmetic: an unsigned quotient of `construct_time << 9` over
/// `hits * accel_construct`, the helpers byte plus one, a city's doubling
/// and a captured city's second, the Korean percent through a signed
/// divide, and a shift of two for each of the two fire bits.
pub fn repair_period(r: &RepairTarget) -> i32 {
    let q = ((r.construct_time << 9) as u32)
        .checked_div(r.hits.wrapping_mul(r.accel) as u32)
        .unwrap_or(0);
    let mut period = (r.helpers + 1).wrapping_mul(q as i32);
    if r.city {
        period = period.wrapping_shl(1);
        if r.captured {
            period = period.wrapping_shl(1);
        }
    }
    if r.korean_repair != 0 {
        period = (100 - r.korean_repair).wrapping_mul(period) / 100;
    }
    if r.under_attack {
        period = period.wrapping_shl(2);
    }
    if r.fresh_hit {
        period = period.wrapping_shl(2);
    }
    period
}

/// The hit points repaired this frame: one every `period / 256` frames. A
/// period below one repairs everything at once.
pub const fn repair_amount(frame: i64, period: i64, damage: i32) -> i32 {
    if period < 1 {
        return damage;
    }
    ((frame * 256) / period - (frame * 256 - 256) / period) as i32
}

/// The building-side attrition — `Wall::process`, every 32 frames phased by
/// `o`, or every 16 under rush rules before war is allowed
/// ([`ENEMY_TERRITORY_RUSH_PERIOD`], [`crate::Sim::enemy_territory_step`]):
/// eight hit points through `take_damage` with the attrition flag for a
/// started building on a tile an enemy owns; an unstarted one is simply
/// removed. `docs/CITIES.md` §9.5.
pub const ENEMY_TERRITORY_DAMAGE: i32 = 8;
pub const ENEMY_TERRITORY_PERIOD: i64 = 32;
/// **The step while the rush rules bar war** (item 5460, `docs/RECGAME.md`
/// §203): `Wall::process@00640450` returns unless `(frame + o) & 15 == 0`,
/// and asks `& 31` only when `rush_rules == 0 || Game::war_allowed`.
pub const ENEMY_TERRITORY_RUSH_PERIOD: i64 = 16;

#[cfg(test)]
mod tests;
