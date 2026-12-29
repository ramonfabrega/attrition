//! The tech tree: what a player may buy, and what owning it changes.
//!
//! Everything purchasable in Rise of Nations is one entry in a single table of
//! types, every entry carries up to three prerequisites that are entries in
//! the same table, and a player's progress is one bit per entry. Ages and
//! library levels are rows of that table with a few extra rules. The whole
//! mechanic is four predicates over the bits — [`TechTree::has_tech`],
//! [`TechTree::has_preq`], [`TechTree::type_eligible`],
//! [`TechTree::type_avail`] — one procedure that sets a bit and cascades
//! ([`TechTree::gain_tech`]), and some counting. `docs/TECH.md` is the
//! specification and says how each of these was established.
//!
//! The table is data, not code: a [`TechTree`] is built from [`TypeDef`]s the
//! way the original builds its `types` array from the rules files, and every
//! rule that names a specific type — the Market, the Senate, the machine-gun
//! line — does so through [`Roles`], so that a tree without that role leaves
//! the rule inert rather than wrong. The indices are the tree's own; the
//! original's `TypeIndex` ranges are represented by [`Kind`], which is what
//! its `is_unit_type`/`is_age_type`/… predicates test.

use crate::Tuning;
use crate::ids::name::{Name, Of};

/// An entry of the tree. Its index is its identity, as in the original.
pub type TypeId = usize;

/// A prerequisite slot, as `Types::tech_key` resolves the column: a tech, the
/// word `none` (`TYPE_NONE`, −1), or the word `disable` (`TYPE_ANY_BUILDING`,
/// −2). The three behave differently — see [`TechTree::has_tech`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preq {
    /// `none`: satisfied.
    #[default]
    None,
    /// `disable`: never satisfied, and refused outright by eligibility.
    Disabled,
    /// A type that must be owned.
    Of(TypeId),
}

/// A library line. The discriminant is the original's `cat`, which indexes
/// `epoch[4]`: `epoch[0]` is the Military level, and it is not the age.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Military = 0,
    Civic = 1,
    Commerce = 2,
    Science = 3,
}

impl Line {
    pub const ALL: [Line; 4] = [Line::Military, Line::Civic, Line::Commerce, Line::Science];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The category the console's four epoch verbs number: `military` 0,
    /// `civic` 1, `commerce` 2, `science` 3 (`run_cmd` cases 0x38–0x3b,
    /// `docs/INPUT.md` §11).
    pub const fn of(cat: i32) -> Option<Line> {
        match cat {
            0 => Some(Line::Military),
            1 => Some(Line::Civic),
            2 => Some(Line::Commerce),
            3 => Some(Line::Science),
            _ => None,
        }
    }
}

/// How many levels a library line has, and how many ages there are.
pub const LEVELS: usize = 7;
/// How many library epochs there are: four lines of seven. Owning them all is
/// the Tech Race victory.
pub const EPOCHS: i32 = 28;

/// The unit-type facts the tree reads, from the `FLAGS` and `OBJ_MASK`
/// columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnitTraits {
    /// Flag `h` (`unit_flags & 0x80`): free with its prerequisite. Citizens,
    /// scholars, caravans, scouts, and the first unit of every military line.
    pub free: bool,
    /// Flag `j` (`unit_flags & 0x200`): a researched upgrade in a jump chain.
    pub jumpable: bool,
    /// Flag `y` (`unit_flags & 0x1000000`): a nation's unique unit.
    pub unique: bool,
    /// `OBJ_MASK` digit `1` (`0x4000000`): a patriot or scenario hero.
    pub hero: bool,
    /// One of the six government patriots (`0x160–0x165`).
    pub patriot: bool,
    /// A non-zero `ATTACK`: a combat unit. `UnitType::init` gives every
    /// combat unit that names only an age an implicit second prerequisite,
    /// the Military epoch of that age — see [`TechTree::finalize`].
    pub combat: bool,
}

/// What class of thing an entry is — the original's `TypeIndex` range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A resource, `0x00–0x31`.
    Good,
    /// A unit, `0x32–0x191`.
    Unit(UnitTraits),
    /// A building, `0x19e–0x21e`. `auto` is `build_flags & 4`: the type
    /// arrives through `gain_tech` when its prerequisites do, like a free unit.
    Building { auto: bool, wonder: bool },
    /// One of the seven ages, `0x220–0x226`; `0` is Classical.
    Age(u8),
    /// One of the 28 library techs, `0x227–0x242`; `level` 0–6.
    Epoch { line: Line, level: u8 },
    /// One of the four finals, `0x243–0x246`.
    Final,
    /// A building tech, `0x247–0x26e`.
    Plain,
    /// A government, `0x26f–0x274`: three tiers of two columns.
    Gov { tier: u8, column: u8 },
}

impl Kind {
    pub const fn is_unit(self) -> bool {
        matches!(self, Kind::Unit(_))
    }
    pub const fn is_building(self) -> bool {
        matches!(self, Kind::Building { .. })
    }
    /// `is_tech_type`: anything in `0x220–0x274`.
    pub const fn is_tech(self) -> bool {
        matches!(
            self,
            Kind::Age(_) | Kind::Epoch { .. } | Kind::Final | Kind::Plain | Kind::Gov { .. }
        )
    }
    /// `is_plain_tech_type`: a tech that is neither an age nor an epoch.
    pub const fn is_plain_tech(self) -> bool {
        matches!(self, Kind::Final | Kind::Plain | Kind::Gov { .. })
    } // twin of TypeData::is_plain_tech_type
    pub const fn unit(self) -> Option<UnitTraits> {
        match self {
            Kind::Unit(u) => Some(u),
            _ => None,
        }
    }
}

impl TypeDef {
    /// Whether this type bears `n`'s name.
    pub fn is_called(&self, n: Name) -> bool {
        // by name: `n` is one of `ids::name::ASKED`.
        self.name.eq_ignore_ascii_case(n.text())
    }
}

/// One entry of the tree: the `TypeData` fields the predicates read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDef {
    pub name: String,
    pub kind: Kind,
    /// `PREQ0 PREQ1 PREQ2`. A unit's third slot is never read.
    pub preq: [Preq; 3],
    /// `FROM`: what this upgrades from.
    pub from: Option<TypeId>,
    /// `JUMP`: the next upgrade in a unit's line.
    pub jump: Option<TypeId>,
    /// What this type becomes. A building's `JUMP`; otherwise derived by the
    /// loader from the successor's `FROM` — see [`TechTree::finalize`].
    pub upgrade: Option<TypeId>,
    /// A building's successor by `FROM`, derived by the loader
    /// (`BuildTypeData::to`); the Town's count of upgrades reads it.
    pub to: Option<TypeId>,
    /// `OBS`/`OBSOLETE`: the tech that makes this type obsolete.
    pub obs: Preq,
    /// `WHERE`: the building type that makes it.
    pub where_: Option<TypeId>,
    /// `TRIBE_MASK`, one bit per nation, as the file writes it. Read it
    /// through [`TechTree::live_tribe_mask`], which applies
    /// `Types::finalize_grafting`'s rewrite.
    pub tribe_mask: u32,
    /// **`Types::finalize_grafting@00669840`'s rewrite of this mask** (item
    /// 3706, `docs/AI.md` §358.2): the union of the `TRIBE_MASK`s of every
    /// unique unit (`unit_flags & 0x1000000`, `y`) in `0x32..0x192` whose
    /// `GRAFT` (`+0x25c`) is this type. Zero for a type no unique grafts.
    /// Filled by [`TechTree::finalize`].
    pub graft_unique_mask: u32,
    /// A tech's `AGE` column.
    pub age: i32,
    /// A unit's `GRAFT`: the nation variant this one is a variant of.
    pub graft: Option<TypeId>,
    /// The `is_list`: classes this type counts as — `is(x, 0)` without a
    /// lineage walk.
    pub is_list: Vec<TypeId>,
    /// `leader_off`: players a scenario has disabled this tech for.
    pub leader_off: u8,
    /// A tech's `COST` column, in the file's units (`docs/COSTS.md`: times
    /// `TECH_COST_FACTOR` when charged). Units and buildings carry theirs on
    /// their own records; this is only read for a tech.
    pub cost: [i32; crate::economy::RESOURCES],
    /// A tech's `JOB_TIME`, in frames — `TypeData::research_time` is this
    /// times a hundred, times `RESEARCH_TICK_PREMIUM` (`docs/PRODUCTION.md`).
    pub job_time: i32,
    /// `TechType::ai[11]` (`+0x1cc`): the eleven weights the production AI
    /// multiplies a technology's base score by, derived at load from what the
    /// tech unlocks — [`crate::ai::ai_load::compute_ai_values`]. Zero on
    /// everything that is not a tech, and `ai[7]` is never written at all.
    pub ai: [i16; crate::ai::ai_load::AI_WEIGHTS],
    /// **An anti-air building's `Wall::inc_time` cycle** (item 1112,
    /// `docs/COMBAT.md` §84): `Some` on every building that
    /// `Build::do_attack@006228f0` does not fire itself — `ANTI_AIR` and
    /// neither [`crate::air::LOOKOUT`] nor [`crate::air::OBSERVATIONPOST`]
    /// — with the packet its round leaves on. `None` on everything else.
    pub wall_cycle: Option<crate::air::WallCycle>,
}

impl TypeDef {
    pub fn new(name: &str, kind: Kind) -> TypeDef {
        TypeDef {
            name: name.to_string(),
            kind,
            preq: [Preq::None; 3],
            from: None,
            jump: None,
            upgrade: None,
            to: None,
            obs: Preq::Disabled,
            where_: None,
            tribe_mask: u32::MAX,
            graft_unique_mask: 0,
            age: -1,
            graft: None,
            is_list: Vec::new(),
            leader_off: 0,
            cost: [0; crate::economy::RESOURCES],
            job_time: 0,
            ai: [0; crate::ai::ai_load::AI_WEIGHTS],
            wall_cycle: None,
        }
    }

    pub fn good(name: &str) -> TypeDef {
        TypeDef::new(name, Kind::Good)
    }
    pub fn unit(name: &str, traits: UnitTraits) -> TypeDef {
        TypeDef::new(name, Kind::Unit(traits))
    }
    pub fn building(name: &str) -> TypeDef {
        TypeDef::new(
            name,
            Kind::Building {
                auto: false,
                wonder: false,
            },
        )
    }
    pub fn age(name: &str, n: u8) -> TypeDef {
        let mut t = TypeDef::new(name, Kind::Age(n));
        t.age = n as i32;
        t
    }
    pub fn epoch(name: &str, line: Line, level: u8) -> TypeDef {
        let mut t = TypeDef::new(name, Kind::Epoch { line, level });
        t.age = level as i32;
        t
    }
    pub fn plain(name: &str, age: i32) -> TypeDef {
        let mut t = TypeDef::new(name, Kind::Plain);
        t.age = age;
        t
    }
    pub fn gov(name: &str, tier: u8, column: u8) -> TypeDef {
        TypeDef::new(name, Kind::Gov { tier, column })
    }

    pub fn preqs(mut self, p: [Preq; 3]) -> TypeDef {
        self.preq = p;
        self
    }
    pub fn needs(mut self, slot: usize, t: TypeId) -> TypeDef {
        self.preq[slot] = Preq::Of(t);
        self
    }
    pub fn from(mut self, t: TypeId) -> TypeDef {
        self.from = Some(t);
        self
    }
    pub fn jump(mut self, t: TypeId) -> TypeDef {
        self.jump = Some(t);
        self
    }
    pub fn at(mut self, where_: TypeId) -> TypeDef {
        self.where_ = Some(where_);
        self
    }
    pub fn with_age(mut self, age: i32) -> TypeDef {
        self.age = age;
        self
    }
    pub fn tribes(mut self, mask: u32) -> TypeDef {
        self.tribe_mask = mask;
        self
    }
}

/// A nation, as the tree sees one: its unit substitutions and whether it is
/// a barbarian tribe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tribe {
    /// `Tribe::graft[352]`: per unit type, the replacement this nation
    /// trains instead. `None` is identity.
    pub graft: Vec<Option<TypeId>>,
    pub barbarian: bool,
    /// The nation's display name — the tribe file's `<TRIBE name>`, what
    /// `ScenarioFuncSet::find_nation` returns and the scripts compare
    /// (`"Egyptians"`, `"Lakota"`, …). Empty when unloaded.
    pub name: String,
    /// `Tribe::unit_continent` (`+0x68`), the tribe file's
    /// `<UNIT_CONTINENT>`: which of the six unit art styles this nation's
    /// units are drawn in. `GraphicPieces::get_unit_gpiece` multiplies it
    /// by [`crate::units::anim::PIECES_PER_STYLE`], so it is a *simulation* input
    /// and not a drawing one — the piece decides which animation packet a
    /// guy plays and therefore how long every animation of its runs
    /// (`docs/ANIM.md` §3.4). Zero — Europe — when unloaded, which is what
    /// `Tribe::Tribe` initialises it to.
    pub unit_continent: i32,
    /// `Tribe::build_continent` (`+0x64`), the tribe file's
    /// `<BUILD_CONTINENT>`: the nation's building art style, and the key
    /// of an unpacked merchant's "over time" piece
    /// ([`crate::units::anim::stall_piece`]; item 3369). Zero when unloaded.
    pub build_continent: i32,
    /// The tribe file's `<CITIES>` list, the names
    /// `City::generate_name@00735c90` founds a city under
    /// ([`crate::leaders::words::founding_name`]). `None` when unloaded:
    /// the counter steps as if the list were longer than any count, and no
    /// name is written.
    pub cities: Option<Vec<String>>,
}

/// The types the rules name by role. Each is optional: a tree without the
/// role leaves the rule inert.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roles {
    /// `VILLAGE`, the Small City — the root of the city line.
    pub village: Option<TypeId>,
    /// `DOCK`, the root of Anchorage and Shipyard.
    pub dock: Option<TypeId>,
    /// `TRANSPORT_BONUS`'s one prerequisite — the technology whose
    /// ownership is `has_preq(TRANSPORT_BONUS)` (`docs/TRANSPORT.md` §4;
    /// Written Word in the shipped `rules.xml`). `None` leaves the bonus
    /// granted, the tree's rule for a role it does not know.
    pub transport_preq: Option<TypeId>,
    /// `COLONIZE_BONUS`'s one prerequisite — the technology whose ownership
    /// is `has_preq(COLONIZE_BONUS)`, the fourth of `rules.xml`'s
    /// `TECHBONUSES` and **Coinage** in the shipped file
    /// (`docs/CITIES.md` §2.6.1). `None` leaves the bonus granted, the
    /// tree's rule for a role it does not know.
    pub colonize_preq: Option<TypeId>,
    /// `BASE_BONUSTYPES` itself (`0x2ac`), the **first** of `rules.xml`'s
    /// `TECHBONUSES` — "Caravans to allied & peaceful nations allowed" —
    /// and its one prerequisite, **Trade** in the shipped file: the
    /// technology whose ownership is `has_preq(BASE_BONUSTYPES)`, the gate
    /// `Unit::do_trade@005ed270`'s selection loop puts on another leader's
    /// cities (`docs/CARAVAN.md` §4). `None` leaves the bonus granted, the
    /// tree's rule for a role it does not know.
    pub ally_caravan_preq: Option<TypeId>,
    /// `MISSILE_DEFENSE_BONUS`'s one prerequisite — the technology whose
    /// ownership is `has_preq(MISSILE_DEFENSE_BONUS)`, the tenth of
    /// `rules.xml`'s `TECHBONUSES` (`0x2b5`) and **Missile Shield** in the
    /// shipped file: "Enemy missiles will not explode in your territory"
    /// (`docs/PRODUCTION.md`, "The missile's other arms"). `None` leaves
    /// the bonus unheld: a tree that does not know the shield raises none.
    pub missile_defense_preq: Option<TypeId>,
    /// `VIRTUAL_REALITY_BONUS`'s one prerequisite — the twelfth of
    /// `rules.xml`'s `TECHBONUSES` (`0x2b7`), **Global Prosperity** in the
    /// shipped file (the final `VIRTUAL_REALITY`, `0x245`): "Raises your
    /// Commerce Cap to the maximum allowed, and increases resource
    /// production by $NUMBER0%". `Leader::calc_resource_caps@006ce900`,
    /// `LeaderData::calc_resource_bonuses@006db030` and
    /// `Leader::calc_pop_cap@006dc490` each ask it (item 5172,
    /// `docs/ECONOMY.md` §15.3). `None` leaves the bonus unheld.
    pub virtual_reality_preq: Option<TypeId>,
    /// `GLOBAL_GOVERNMENT_BONUS`'s one prerequisite — the 14th of
    /// `rules.xml`'s `TECHBONUSES` (`0x2b9`), the final `GLOBAL_GOVERNMENT`
    /// (`0x244`), which the shipped file names **World Government** (item
    /// 5600, `docs/RECGAME.md` §241). `None` leaves the bonus unheld.
    pub global_government_preq: Option<TypeId>,
    /// `CARAVAN_ATTACK_BONUS`'s one prerequisite — the technology whose
    /// ownership is `has_preq(CARAVAN_ATTACK_BONUS)` (`0x2ba`, the 15th of
    /// `rules.xml`'s `TECHBONUSES`): the gate on `ObjectData::attack`'s
    /// caravan arm (item 3387). `None` leaves the bonus unheld.
    pub caravan_attack_preq: Option<TypeId>,
    /// `SPIES_GENERALS_CHEAPER`'s one prerequisite (`0x303`, the 88th
    /// `TECHBONUSES` row) — **Strategy** in the shipped file. Held, it takes
    /// `SPY_GENERAL_COST` off a Spy or a General in `TypeData::get_cost`'s
    /// nation tail. `None` leaves the discount unheld.
    pub spy_general_cheaper_preq: Option<TypeId>,
    /// `SPIES_GENERALS_RECOVER_CRAFT`'s one prerequisite (`0x301`, the 86th
    /// `TECHBONUSES` row). Held, a General's or a Spy's `mana_burn` runs
    /// down at twice the rate (`Unit::process@00610bc0:610f2d`). `None`
    /// leaves the bonus unheld.
    pub spy_general_recover_preq: Option<TypeId>,
    /// `SPIES_GENERALS_CREATED_FASTER`'s one prerequisite (`0x302`, the 87th
    /// row) — **Tactics** in the shipped file. Held, a Spy or a General
    /// trains in half the time (`ObjectData::train_time@006508c0`).
    pub spy_general_faster_preq: Option<TypeId>,
    /// `ALLY_LOS`'s one prerequisite, the fifth of `rules.xml`'s
    /// `TECHBONUSES` (`0x2b0`, `bonustypes +0xac0`) and **Mathematics** in
    /// the shipped file. `Leader::gain_tech@006dcb60:437` ORs every seated
    /// (`leader_flags & 1`) mutual ally into the stored `ally_mask`
    /// (`LeaderData +0x6929`) when the tech it gains is this one — a
    /// defeated ally too, which the census's own loop (`& 2`) strips again
    /// at its next run (item 4529). `None` leaves the arm unreached.
    pub ally_los_preq: Option<TypeId>,
    /// `EXPLORE_MAP_BONUS`'s one prerequisite, the seventh of `rules.xml`'s
    /// `TECHBONUSES` (`0x2b2`) and **Electronics** in the shipped file.
    /// `Leader::gain_tech@006dcb60` sets `leader_flags |= 0x1000` when the
    /// tech it gains is this one (and `fix_tech_flags@006d2480` from
    /// `has_tech` of it), and `WorldData::was_seen@006b53f0` answers every
    /// cell seen for a leader holding the bit (`docs/AI.md` §141). `None`
    /// leaves the bonus unheld.
    pub explore_map_preq: Option<TypeId>,
    /// `REVEAL_ENEMY_BONUS`'s one prerequisite, the ninth (`0x2b4`) — the
    /// other half of `leader_flags & 0x800` beside the Space Program.
    /// **`disable`** in the shipped file, so `None` there: only the wonder
    /// raises the bit.
    pub reveal_enemy_preq: Option<TypeId>,
    /// The eighth `TECHBONUSES` row's one prerequisite (`0x2b3`, "All units
    /// and buildings in your territory revealed") — **Computerization** in
    /// the shipped file. `Leader::gain_tech@006dcb60` and
    /// `fix_tech_flags@006d2480` turn holding it into `leader_flags |=
    /// 0x2000`, and `WorldData::is_seen@006b55c0` answers yes for a
    /// half-cell whose cell an ally of the holder owns (`docs/AI.md` §153).
    /// `None` leaves the bonus unheld.
    pub territory_reveal_preq: Option<TypeId>,
    /// `LeaderData::get_gov@006d6a20`'s six tests, in its own order —
    /// `SOCIALISM_1`, `CAPITALISM_1`, `MONARCHY_1`, `DEMOCRACY_1`,
    /// `DESPOTISM_1`, `REPUBLIC_1` — each the bonus's three prerequisites
    /// and the government it answers. `docs/TECH.md` §"The government
    /// patriot".
    pub gov_bonuses: Vec<([Preq; 3], TypeId)>,
    /// Full prerequisites of `DEMOCRACY_1` and `DEMOCRACY_2`, in tier
    /// order. An unknown bonus is not held (`docs/AI.md` §109).
    pub democracy_preqs: [Option<[Preq; 3]>; 2],
    /// Full prerequisites of `MONARCHY_1` and `MONARCHY_2` (`0x320`,
    /// `0x321`): `train_time`'s Stable arm (`docs/AI.md` §217).
    pub monarchy_preqs: [Option<[Preq; 3]>; 2],
    /// Full prerequisites of `SOCIALISM_1` (`0x324`): `train_time`'s
    /// Siege Factory, Airbase and Dock arm (`docs/AI.md` §217).
    pub socialism_preqs: Option<[Preq; 3]>,
    /// Full prerequisites of `INSTANT_UNIT_BONUS` (`0x2b8`, the thirteenth
    /// `TECHBONUSES` row, "Units are produced instantly"; **Artificial
    /// Intelligence** in the shipped file): `train_time@006508c0`'s last
    /// arm returns `ACCEL_TRAIN × 5 − 1` for every trained unit of a leader
    /// holding them (item 5187, `docs/RECGAME.md` §71). `None` leaves the
    /// bonus unheld.
    pub instant_unit_preqs: Option<[Preq; 3]>,
    /// `FISHERMEN1`–`FISHERMEN3`' prerequisites, in level order — the
    /// twentieth, twenty-first and twenty-second of `rules.xml`'s
    /// `TECHBONUSES` (`0x2bf`–`0x2c1`; Agriculture, Crop Rotation and Food
    /// Industry as shipped). `LeaderData::get_fishermen@006d6e80` answers
    /// the highest one held, and that indexes `FISHERMEN_BONUS`
    /// (`docs/ECONOMY.md`, step 6). An unknown entry is simply not held.
    pub fishermen_preq: [Option<TypeId>; 3],
    /// `MERCHANTS_1`–`MERCHANTS_4`' prerequisites, in level order —
    /// `0x30f`–`0x312`, Taxation through Income Tax.
    /// `LeaderData::get_merchants_level@006d6dc0` indexes `MERCHANTS_BONUS`
    /// with the highest held, and **level 0 is 100%**, so the whole term is
    /// inert until Taxation.
    pub merchants_preq: [Option<TypeId>; 4],
    /// `REPUBLIC_1`–`REPUBLIC_3`' prerequisites, in level order — bonuses
    /// 113–115 (`0x31d`–`0x31f` off `BASE_BONUSTYPES`), each **Republic**
    /// in the shipped file. `calc_resource_caps@006ce900` asks `has_preq`
    /// of the three from the top down and adds that tier's
    /// `REPUBLIC_COMMERCE_BONUS` to every capped good (`docs/AI.md` §72).
    /// A row the tree does not know is not held.
    pub republic_preq: [Option<TypeId>; 3],
    /// Cached `TypeId` of `"Aircraft Carrier"` (`orders/moving.rs`), valid when
    /// `aircraft_carrier_len == types.len() && aircraft_carrier_len > 0`.
    pub aircraft_carrier: Option<TypeId>,
    pub aircraft_carrier_len: usize,
    /// `FIGHTERBOMBER` (`0x134`), `JETFIGHTER` (`0x127`) and
    /// `JETFIGHTERBOMBER` (`0x135`), which `gain_tech`'s entry names by
    /// number ([`TechTree::brings_jet_bomber`]). `None` leaves the arm out.
    pub fighter_bombers: Option<[TypeId; 3]>,
    /// `DESPOTISM_1`–`DESPOTISM_3`' prerequisites, in level order —
    /// bonuses 110–112 (`0x31a`–`0x31c` off `BASE_BONUSTYPES`), each
    /// **Despotism** in the shipped file. `get_cost`'s military-line tail
    /// asks `has_preq` of the three from the top down and takes that
    /// tier's `DESPOTISM_MILITARY_CHEAPER` (`docs/AI.md` §99.8).
    pub despotism_preq: [Option<TypeId>; 3],
    /// The five *enhancer and taxation* ladders, in level order — the
    /// `TECHBONUSES` rows `docs/ECONOMY.md`'s indexed arithmetic is keyed
    /// by, and the same shape as [`Roles::merchants_preq`]: a row the tree
    /// does not know is simply not held.
    ///
    /// `BASE_BONUSTYPES` is `TypeIndex` `0x2ac`, so these are bonuses 15–18
    /// (`GRANARY2..5`), 22–24 (`LUMBERMILL2..4`), 25–27 (`SMELTER2..4`),
    /// 53–57 (`UNIVERSITY2..6`) and 95–98 (`TAX_1..4`) — read off
    /// `enums/TypeIndex.txt`, and bracketing the two indices `load.rs`
    /// already had right (`FISHERMEN1..3` at 19–21, `MERCHANTS_1..4` at
    /// 99–102).
    ///
    /// `LeaderData::get_granary@006db340`, `CityData::lumber_level@00736820`,
    /// `get_smelter@006db3f0` and `get_university@006db1f0` all answer
    /// **`1`** when none is held; `get_taxation@006d6e20` answers **`0`**.
    /// That is the whole difference between the four enhancers and the tax.
    pub granary_preq: [Option<TypeId>; 4],
    pub lumbermill_preq: [Option<TypeId>; 3],
    pub smelter_preq: [Option<TypeId>; 3],
    pub university_preq: [Option<TypeId>; 5],
    pub taxation_preq: [Option<TypeId>; 4],
    /// `TEMPLEBORDERS2..4` and `FORTBORDERS2..4`, bonuses 28–30 and 37–39
    /// (`0x2c8..0x2ca`, `0x2d1..0x2d3` off `BASE_BONUSTYPES`): Religion,
    /// Monotheism and Existentialism, and Fortification, Bombardment and
    /// Strategic Reserves in the shipped file. `compute_reg_territory@006b0bb0`
    /// asks `has_preq` from the top down, so the level is **`1` plus the
    /// highest held** — `1` meaning none, not "no temple" — and it indexes
    /// `TEMPLE_UPGRADE_TERR` and `FORT_UPGRADE_TERR` and multiplies the
    /// city and fort limit steps (`docs/ATTRITION.md`, "The cost").
    pub temple_borders_preq: [Option<TypeId>; 3],
    pub fort_borders_preq: [Option<TypeId>; 3],
    /// `FORTLOS2..4`, bonuses 46–48 (`0x2da..0x2dc` off `BASE_BONUSTYPES`):
    /// `LeaderData::get_fort_los@006daf30` asks `has_preq` from the top
    /// down, so the level is `1` plus the highest held, and
    /// `Wall::update_los` adds `FORT_UPGRADE_LOS` at it to a finished fort's
    /// sight (`crate::Sim::build_los`, item 3631).
    pub fort_los_preq: [Option<TypeId>; 3],
    /// `FORTGARRISON2..4`, bonuses 43–45 (`0x2d7..0x2d9`):
    /// `BuildTypeData::get_garrison_limit@00633f50` asks `has_preq` from
    /// the top down, and the tower and fort lines add `(level − 1)` steps
    /// of `TOWER_GARRISON_UPGRADE` and `FORT_GARRISON_UPGRADE` at `1` plus
    /// the highest held (item 4756, `crate::Sim::garrison_limit`).
    pub fort_garrison_preq: [Option<TypeId>; 3],
    /// `FORTRANGE2..4`, bonuses 40–42 (`0x2d4..0x2d6`):
    /// `BuildTypeData::get_building_range@00639990` asks `has_preq` from
    /// the top down and indexes `FORT_UPGRADE_RANGE` at `1` plus the
    /// highest held, less one (item 3970, `crate::Sim::building_range_terms`).
    pub fort_range_preq: [Option<TypeId>; 3],
    /// `TEMPLERANGE2..4`, bonuses 34–36 (`0x2ce..0x2d0`):
    /// `LeaderData::get_temple_range@006db4a0`, the same ladder, indexing
    /// `TEMPLE_UPGRADE_RANGE` for a templed city centre (item 3970).
    pub temple_range_preq: [Option<TypeId>; 3],
    /// `ATTRITION1..4`, bonuses 49–52 (`0x2dd..0x2e0`): Allegiance, Oath of
    /// Fealty, Patriotism and Nationalism in the shipped file.
    /// `Leader::calc_attrition@006cdea0` counts the **leading run** held —
    /// it breaks at the first `has_preq` that fails — and that count
    /// indexes `ATTRITION_IMPROVED` (`docs/ATTRITION.md`, "Strength").
    pub attrition_preq: [Option<TypeId>; 4],
    /// `FORAGING_1..3`, bonuses 82–84 (`0x2fe..0x300`): Forage, Supply and
    /// Logistics in the shipped file. `Leader::calc_anti_attrition@006cdcc0`
    /// takes the **highest** held as its tier (`docs/LEADERS.md` §6.2).
    pub foraging_preq: [Option<TypeId>; 3],
    /// `TROOPS_LOS_1..3`, bonuses 61–63 (`0x2e9..0x2eb`): Herbal Lore,
    /// Medicine and Pharmaceuticals in the shipped file.
    /// `LeaderData::get_troops_los_upgrade@006e1110` counts **every** one
    /// held, not a leading run, and `Unit::update_los` multiplies the
    /// count by `TROOPS_UPGRADE_LOS` (`docs/VISION.md` §2, term 6).
    pub troops_los_preq: [Option<TypeId>; 3],
    /// The three units whose bits `LeaderData::get_tower_fort_los@006daf80`
    /// tests: byte 8 of the leader's `tech` mask (`+0x6c20`), bits `0x4`,
    /// `0x8` and `0x10` — `TypeIndex` 66, 67 and 68, which the enum names
    /// `MILITIA`, `MINUTEMAN` and `PARTISAN`. `has_tech` indexes the same
    /// mask by `TypeIndex` (`0x6c18 + (t >> 3)`), so the byte is those
    /// three units' bits, whatever the designers meant by it; holding the
    /// last answers 4, the middle 3, the first 2, none 1 (`docs/VISION.md`
    /// §2.1, item 3543).
    pub tower_fort_los_units: [Option<TypeId>; 3],
    /// SUPPLY_WAGONS_1..3, bonus rows 79..81 (SUPPLY, "Upgrade speed").
    pub supply_upgrade_preq: [Option<TypeId>; 3],
    /// `SPIES_UPGRADE_1..3`' prerequisites (rows 92–94, Tactics, Operations
    /// and Strategy in the shipped file): `LeaderData::get_spy_upgrade`
    /// counts the ones held.
    pub spy_upgrade_preq: [Option<TypeId>; 3],
    /// `GENERALS_UPGRADE_1..3`' prerequisites (rows 89–91, `0x305..0x307`):
    /// `LeaderData::get_general_upgrade@006e0830` counts **every** one
    /// held — the listing's `BUY_SELL` arm (`0x2ad`) lies outside its
    /// loop's range and is never taken.
    pub general_upgrade_preq: [Option<TypeId>; 3],
    /// The three ladders `ObjectData::train_time@006508c0`'s speed-upgrade
    /// step counts (`docs/PRODUCTION.md`, "The tail's first caller"):
    /// `SHIPS_FASTER_1..3`, `TROOPS_FASTER_1..3` and `VEHICLES_FASTER_1..3`,
    /// `TECHBONUSES` rows 64–66, 58–60 and 76–78 — Forage, Supply and
    /// Logistics for ships and vehicles, Herbal Lore, Medicine and
    /// Pharmaceuticals for troops, in the shipped file. Each counter
    /// (`LeaderData::get_ships_speed_upgrade@006da800`,
    /// `get_troops_speed_upgrade@006da850`,
    /// `get_vehicle_speed_upgrade@006da8a0`) counts **every** one held.
    pub ships_speed_preq: [Option<TypeId>; 3],
    pub troops_speed_preq: [Option<TypeId>; 3],
    pub vehicles_speed_preq: [Option<TypeId>; 3],
    /// `HEAL_FASTER_1..3` (`0x2ef..0x2f1`), `TECHBONUSES` rows 67–69 —
    /// Herbal Lore, Medicine and Pharmaceuticals in the shipped file:
    /// the level `LeaderData::get_heal_level@006e12e0` counts, which
    /// indexes the Iroquois heal's period (`crate::Sim::heal_level`).
    pub heal_faster_preq: [Option<TypeId>; 3],
    /// `SPIES_CRAFT_FASTER` (`0x304`), `TECHBONUSES` row 88 — Strategy in
    /// the shipped file: `SpellTypeData::get_job_time@00675800` halves
    /// Bribe's and the Informer's hold for a leader who `has_preq` it
    /// (item 3985, `docs/GOLDEN.md` §178).
    pub spies_craft_faster_preq: Option<TypeId>,
    /// `BUILDINGS_FASTER_1..3` and `BUILDINGS_HP_1..3` (`0x2f2..0x2f7`),
    /// `TECHBONUSES` rows 70–72 and 73–75 — Construction, Architecture and
    /// Engineering for both in the shipped file. Their counters,
    /// `LeaderData::get_building_speed_upgrade@006dae90` and
    /// `get_building_hp_upgrade@006daee0`, count **every** one held, as
    /// the three above do; `Wall::update_construct_time` and
    /// `Wall::update_hits` read them (`docs/CITIES.md` §3.2).
    pub buildings_speed_preq: [Option<TypeId>; 3],
    pub buildings_hp_preq: [Option<TypeId>; 3],
    /// `TEMPLEHP2..4` (`0x2cb..0x2cd`), `TECHBONUSES` rows 31–33:
    /// `Wall::update_hits@0063f0d0` asks `has_preq(TEMPLEHP4)` first (level
    /// 4), else `LeaderData::get_temple_hp@006db470` — `TEMPLEHP3` is 3,
    /// else 1 plus `TEMPLEHP2` — and indexes `TEMPLE_UPGRADE_HP` by it
    /// (item 1497).
    pub temple_hp_preq: [Option<TypeId>; 3],
    pub airbase: Option<TypeId>,
    pub market: Option<TypeId>,
    pub knowledge: Option<TypeId>,
    /// `MATHEMATICS` (`0x228`), which with `type_avail(KNOWLEDGE, 1)` opens
    /// `create_units`' merchant arm (`docs/AI.md` §55).
    pub mathematics: Option<TypeId>,
    pub university: Option<TypeId>,
    pub tower: Option<TypeId>,
    pub fortx: Option<TypeId>,
    pub granary: Option<TypeId>,
    pub lumbermill: Option<TypeId>,
    pub smelter: Option<TypeId>,
    pub metal: Option<TypeId>,
    pub mine: Option<TypeId>,
    pub temple: Option<TypeId>,
    pub refinery: Option<TypeId>,
    pub oilwell: Option<TypeId>,
    pub town: Option<TypeId>,
    pub senate: Option<TypeId>,
    pub machinegun: Option<TypeId>,
    pub rifleman: Option<TypeId>,
    pub infantry: Option<TypeId>,
    pub mechinfantry: Option<TypeId>,
    pub cataphract: Option<TypeId>,
    pub horsearchers: Option<TypeId>,
    pub nuclearmissile: Option<TypeId>,
    pub icbm: Option<TypeId>,
    /// The Tower through Redoubt line (`0x1b7–0x1be`), whose non-age
    /// prerequisites the Romans waive.
    pub fort_line: Vec<TypeId>,
    /// The agriculture, carpentry and metal lines whose Science requirement
    /// the Germans take one level early.
    pub german_industry: Vec<TypeId>,
    /// The five techs every final requires.
    pub final_needs: Vec<TypeId>,
    /// Taxation, Vassalage, Social Contract and Income Tax — `TAXATION`
    /// and the three after it (`0x24d..=0x250`), the window both
    /// `get_cost`'s British discount and `research_techs`' Temple ×100
    /// test as `t − TAXATION < 4`.
    pub taxation_line: Vec<TypeId>,
    /// Literacy through Supercomputers, the University's five
    /// (`0x267..=0x26b`) — the window `get_cost`'s Versailles term tests as
    /// `t − 0x267 <= 4` to read `VERSAILLES_AFFECTS_UNIVERSITY_UPGRADES`
    /// (item 4854).
    pub university_line: Vec<TypeId>,
    /// The seventeen wonders, `PYRAMIDS` through `SPACEPROGRAM`
    /// (`0x20e..=0x21e`), indexed by `TypeIndex − 0x20e` — what
    /// `LeaderData::has_wonder`'s argument names ([`wonder`]).
    pub wonder_line: Vec<TypeId>,
}

/// `LeaderData::has_wonder`'s arguments, as offsets into
/// [`Roles::wonder_line`] (`TypeIndex − BASE_WONDERTYPES`).
pub mod wonder {
    /// `BASE_WONDERTYPES`, the first wonder's `TypeIndex`.
    const BASE: usize = 0x20e;
    pub const PYRAMIDS: usize = 0;
    pub const COLOSSUS: usize = 0x20f - BASE;
    pub const HANGING_GARDENS: usize = 0x210 - BASE;
    /// `COLOSSEUM`: `compute_reg_territory`'s fort and flat border arms.
    pub const COLOSSEUM: usize = 0x212 - BASE;
    /// `PORCELAINTOWER`: `train_time`'s ship arm.
    pub const PORCELAIN_TOWER: usize = 0x215 - BASE;
    pub const TIKAL: usize = 0x214 - BASE;
    /// The one wonder `has_wonder` holds without a city (`param_1 ==
    /// 0x216`).
    pub const RED_FORT: usize = 0x216 - BASE;
    pub const VERSAILLES: usize = 0x218 - BASE;
    /// `STATUEOFLIBERTY`: `get_cost`'s bomber and missile arm.
    pub const STATUE_OF_LIBERTY: usize = 0x219 - BASE;
    pub const ANGKOR_WAT: usize = 0x217 - BASE;
    pub const KREMLIN: usize = 0x21a - BASE;
    pub const TAJ_MAHAL: usize = 0x21b - BASE;
    pub const EIFFEL_TOWER: usize = 0x21c - BASE;
    /// `SUPERCOLLIDER`: `train_time`'s research block zeroes a tech's time.
    pub const SUPERCOLLIDER: usize = 0x21d - BASE;
    /// `SPACEPROGRAM`: `gain_tech` and `fix_tech_flags` raise `leader_flags
    /// & 0x800` while it is held (`has_wonder(0x21e)`).
    pub const SPACE_PROGRAM: usize = 0x21e - BASE;
}

/// What gates a free-tech rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// A nation power — the tribe's index in the roster.
    Power(usize),
    /// A wonder the player holds.
    Wonder(TypeId),
}

/// How a free-tech block matches a candidate against the tech just gained.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    /// The common shape: the candidate's prerequisites are met and one of
    /// them is the tech just gained.
    #[default]
    PreqMatch,
    /// The unit-line blocks (Lakota, Iroquois, Indians, Korean militia): one
    /// of the candidate's two prerequisites is the tech just gained and the
    /// other is owned.
    TwoPreq,
    /// The Roman fort block: [`Shape::PreqMatch`] behind `!has_tech(c)`
    /// (`gain_tech@006dcb60`'s `0x1bb` arm tests it before `has_preq`).
    PreqMatchUnowned,
    /// **The Statue of Liberty block** (`gain_tech@006dcb60:2220`–`2257`,
    /// `LIBERTY_FREE_UPGRADES`; item 5183, `docs/TECH.md` §13): `has_preq(c)`
    /// and some prerequisite `q ≥ 0` of `c` — grafted when `q` is a unit
    /// type (vslot `+0xc`, `is_unit_type`) — equal to `get_graft(gained)`,
    /// then `type_eligible(c, 0)`. **No `has_tech` test**: an owned
    /// candidate is gained again. The candidates (the loader's) are the
    /// unit types whose `domain` (`+0x218`) is land or whose `where`
    /// (`+0x40`) is the Airbase (`0x1bf`).
    Liberty,
}

/// One of the nation and wonder free-tech blocks at the end of `gain_tech`:
/// for every candidate that matches and is eligible, gain it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreeRule {
    pub gate: Gate,
    /// The `rules.xml` constant behind the block, as loaded: non-zero is on.
    pub enabled: i32,
    pub candidates: Vec<TypeId>,
    pub shape: Shape,
}

/// The lobby's game-rule setting, as far as the tree reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rules {
    #[default]
    Standard,
    /// `game_rules == 4`.
    Deathmatch,
    /// `game_rules == 8`: two starting ages, a defending team.
    BarbariansAtTheGates,
    /// `game_rules == 11`: no finals, no missiles.
    InfoDeathmatch,
}

impl Rules {
    /// The lobby's `game_rules` byte as the tree's readers compare it:
    /// `== 8` (`LeaderData::starting_age@006d7320`, `all_techs@006d7370`,
    /// `TypeData::get_preq@00668700`, `techs_per_age@006d7280`), and `4`
    /// or `11` (`Leader::init@006e3930:503`); every other value is none of
    /// them (item 5405, `docs/RECGAME.md` §196).
    pub fn from_game_rules(game_rules: i32) -> Rules {
        match game_rules {
            4 => Rules::Deathmatch,
            8 => Rules::BarbariansAtTheGates,
            11 => Rules::InfoDeathmatch,
            _ => Rules::Standard,
        }
    }
}

/// The lobby settings the tree reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    /// `starting_technology`: 0 Ancient … 7 Information, 8 All Technologies.
    pub starting_age: i32,
    /// `starting_technology2`, the defenders' extra ages in Barbarians at the
    /// Gates.
    pub starting_age2: i32,
    /// `ending_technology`, **one-based**: 1 Classical … 7 Information.
    pub ending: i32,
    pub rules: Rules,
    /// `info.flags` bit 31, "Early Info Age": no finals.
    pub no_finals: bool,
    /// `info.flags & 4`, "No Nation Powers".
    pub no_nation_powers: bool,
    /// `info.flags & 8`, "No Unique Units".
    pub no_unique_units: bool,
    /// `game->info.starting_town != 0`: the lobby's starting town is not
    /// "nomad". `has_tribe_bonus` is open to a player with no city only
    /// while this holds (`LeaderData::has_tribe_bonus@006e1370`).
    pub starting_town: bool,
    /// `victory == 9`, the Tech Race: reaching the ending age wins.
    pub tech_race: bool,
}

impl Setup {
    /// A full game from the Ancient age to the Information age.
    pub const STANDARD: Setup = Setup {
        starting_age: 0,
        starting_age2: 0,
        ending: 7,
        rules: Rules::Standard,
        no_finals: false,
        no_nation_powers: false,
        no_unique_units: false,
        starting_town: true,
        tech_race: false,
    };
}

impl Default for Setup {
    fn default() -> Setup {
        Setup::STANDARD
    }
}

/// One player's progress — the bits and counters `LeaderData` keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerTech {
    /// `tech`: owned, one bit per type.
    pub tech: Vec<bool>,
    /// `tech_at_start`: the bits `Leader::init` set.
    pub tech_at_start: Vec<bool>,
    /// `obs_flags`: obsolete for this player.
    pub obs: Vec<bool>,
    /// How many of each type this player has queued, for the government
    /// pairing rule — `has_tech_queued`.
    pub queued: Vec<i32>,
    /// `ages`: how many ages are owned.
    pub ages: i32,
    /// `epochs`: how many of the 28 library techs are owned.
    pub epochs: i32,
    /// `discovered`: everything else `gain_tech` counted.
    pub discovered: i32,
    /// `ages_queued` (`LeaderData +0x67f4`): the ages queued anywhere, a
    /// byte `Build::queue_up` raises and `Build::unqueue` and
    /// `Build::clean_queue` take down unguarded (item 3982).
    pub ages_queued: u8,
    /// `epochs_queued` (`+0x67f5`): the same for the 28 library techs.
    pub epochs_queued: u8,
    /// `epoch[cat]`: the level on each line, indexed by [`Line`].
    pub epoch: [i32; 4],
    /// `age_stamp`: the frame each age was gained on.
    pub age_stamp: [Option<i64>; LEVELS],
    /// Index into [`TechTree::tribes`].
    pub tribe: usize,
    /// The nation power this player holds, by roster index, if any.
    pub power: Option<usize>,
    /// `get_team() == 0`, the defenders of Barbarians at the Gates, as
    /// `Leader::init` reads it ([`crate::Sim::set_team`]). The team is
    /// `leaders.team`, and in play [`crate::Sim::get_team`] is asked.
    pub defender: bool,
    /// Whether the player holds a city now (`city_num != 0`). With the
    /// lobby's starting town it is no gate at all: `has_tribe_bonus` asks
    /// `starting_town || city_num`, [`Setup::starting_town`] being the first
    /// half (twenty-fourth pass, group 22). `Sim` writes it where a city is
    /// founded, closed or captured.
    pub has_city: bool,
    /// Wonders the player holds, for the wonder-gated rules.
    pub wonders: Vec<TypeId>,
    /// `leader_flags2 & 0x1000`: no patriots.
    pub no_patriots: bool,
    /// `leader_flags2 & 0x800`: no governments.
    pub no_governments: bool,
    /// `LeaderData::gov`: the government last gained, if any.
    pub gov: Option<TypeId>,
    /// `LeaderData +0xa48 gov_hero_frame`: −1 until a government patriot
    /// is born (`Unit::init` stamps the frame), 1 for a government held
    /// at frame 0. `docs/TECH.md` §"The government patriot".
    pub gov_hero_frame: i64,
    /// `LeaderData +0x8f4`: Bribes this player has cast on a unit
    /// (`SpellType::cast_bribe@00672d00`'s unit arm adds one before
    /// `Unit::swap_team`; nothing here reads it).
    pub bribes: i32,
    /// `leader_flags & 0x10000000`: the Kremlin's spy is due. `Build::activate`
    /// sets it when the wonder finishes with no tagged spy alive, a tagged
    /// spy's `Unit::close` sets it again, and `Build::process`'s Kremlin arm
    /// clears it as it trains the next (`docs/AI.md` §188).
    pub kremlin_spy_due: bool,
    /// **`tech`'s spell bits** (`docs/LEADERS.md` §17): bit `i` is `TypeIndex`
    /// [`SPELL_BASE`]` + i`, which the tree's own `tech` has no entry for.
    /// `Leader::init`'s spell pass ([`TechTree::start`]) is the one writer a
    /// plain game reaches; `tech_at_start` never holds one.
    pub spells: u64,
    /// **`leader_flags & 0x1000000`, the score's tech bit** (§18.2): set at
    /// the entry of every `Leader::gain_tech` ([`TechTree::gain`]), cleared
    /// by `Leader::compute_score` after the upgrades and research parts.
    pub score_dirty: bool,
}

impl PlayerTech {
    pub fn new(tree: &TechTree) -> PlayerTech {
        let n = tree.types.len();
        PlayerTech {
            tech: vec![false; n],
            tech_at_start: vec![false; n],
            obs: vec![false; n],
            queued: vec![0; n],
            ages: 0,
            epochs: 0,
            discovered: 0,
            ages_queued: 0,
            epochs_queued: 0,
            epoch: [0; 4],
            age_stamp: [None; LEVELS],
            tribe: 0,
            power: None,
            defender: false,
            has_city: true,
            wonders: Vec::new(),
            no_patriots: false,
            no_governments: false,
            gov: None,
            gov_hero_frame: -1,
            bribes: 0,
            kremlin_spy_due: false,
            spells: 0,
            score_dirty: false,
        }
    }

    /// The Military library level, `epoch[0]` — what `POP_CAP` is indexed by.
    pub const fn military_level(&self) -> usize {
        self.epoch[Line::Military.index()] as usize
    }

    /// `has_wonder`.
    pub fn has_wonder(&self, w: TypeId) -> bool {
        self.wonders.contains(&w)
    }
}

/// What `type_avail` answers.
pub const NOT_AVAILABLE: i32 = 0;
/// Prerequisites met and eligible, but the bit is clear: a research job.
pub const RESEARCHABLE: i32 = 2;
/// Owned, or nothing to own: a train job, a build, a purchase.
pub const AVAILABLE: i32 = 4;

/// Something `gain_tech` did that the rest of the simulation acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gained {
    /// The bit was set (first time or not). Every gain, cascaded or not,
    /// reports one of these, in the order the original set them.
    Type(TypeId),
    /// A Science epoch arrived: the first library re-prices its queue.
    ScienceEpoch,
    /// A Military epoch arrived: the population cap is recomputed.
    MilitaryEpoch,
    /// A unit type arrived: standing units of `from` (and of every type in
    /// the jump chain below it) convert to it, and so do their queue entries.
    UnitUpgrade { to: TypeId },
    /// A building type arrived: every standing building of the leader whose
    /// type's `upgrade` is `to` converts to it (`docs/TECH.md` step 8).
    BuildingUpgrade { to: TypeId },
    /// Under the Tech Race victory, the age just gained is the ending age.
    TechRaceWon,
    /// A building type of the city line (`is(TOWN, 0)`) had the gained type
    /// among its prerequisites: every one of the leader's cities runs
    /// `City::check_upgrade` (`docs/TECH.md` step 11, `docs/AI.md` §98).
    CityCheck,
    /// A Civic epoch arrived, and this is the player's state where
    /// `gain_tech@006dcb60:427` reads it: its bit and counters set, none of
    /// the cascades that follow (steps 11 to 13) yet run. The Civic-4 arm
    /// (`crate::Sim::gain_tech`, `docs/RECGAME.md` §19.3) recomputes `att`
    /// on this state, so a Russian's free Patriotism, which step 13 gains
    /// from the same Divine Right at `0x6df58b`, is not yet counted.
    CivicEpoch(Box<PlayerTech>),
}

/// One `SPELLTYPE` row as `Leader::init`'s spell pass reads it
/// (`docs/LEADERS.md` §17): `preq[0]`, `tribe_mask` and `spell_flags`'
/// letter `a`. The rows are `TypeIndex` `0x275..=0x2ab` in file order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellRow {
    /// `PREQ0`: `none`, `disable` or a type that must be held.
    pub preq: Preq,
    /// `TRIBE_MASK`, a nation per bit.
    pub tribe_mask: u32,
    /// `spell_flags & 1`, letter `a`.
    pub letter_a: bool,
}

/// The first spell's `TypeIndex` (`BASE_SPELLTYPES`, `0x275`): bit `i` of
/// [`PlayerTech::spells`] is `tech`'s bit `SPELL_BASE + i`.
pub const SPELL_BASE: usize = 0x275;

/// The tree itself: the table of types and the facts the rules hang on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TechTree {
    pub types: Vec<TypeDef>,
    /// The spell rows the spell pass reads ([`SpellRow`]), in `TypeIndex`
    /// order from [`SPELL_BASE`].
    pub spells: Vec<SpellRow>,
    pub tribes: Vec<Tribe>,
    pub roles: Roles,
    pub free_rules: Vec<FreeRule>,
    /// Per line, the seven epochs from level 0 up — `get_epoch_base` and the
    /// walk `compute_epoch` does.
    pub epochs: [[Option<TypeId>; LEVELS]; 4],
    /// The seven ages, Classical first.
    pub ages: [Option<TypeId>; LEVELS],
    /// The governments by tier and column.
    pub govs: [[Option<TypeId>; 2]; 3],

    // The `rules.xml` constants `has_preq` and `special_preq` read, as loaded
    // (non-zero is on). Copied from a `Tuning` by [`TechTree::with_tuning`];
    // zero — off — by default.
    pub greek_knowledge_early: i32,
    pub greek_university_early: i32,
    pub roman_fort_early: i32,
    pub egyptian_granary_early: i32,
    pub french_lumbermill_early: i32,
    pub german_metal_early: i32,
    pub german_buildings_early: i32,
    pub korean_temple_upgrades: i32,
    pub egyptian_wonders_early: i32,
    pub german_industry_early: i32,
    pub iroquois_govs_early: i32,
}

impl TechTree {
    pub fn new() -> TechTree {
        TechTree {
            tribes: vec![Tribe::default()],
            ..TechTree::default()
        }
    }

    /// Adds a type and returns its id. Ages, epochs and governments are also
    /// filed by position so the line arithmetic can find them.
    pub fn add(&mut self, t: TypeDef) -> TypeId {
        let id = self.types.len();
        match t.kind {
            Kind::Age(n) => self.ages[n as usize] = Some(id),
            Kind::Epoch { line, level } => self.epochs[line.index()][level as usize] = Some(id),
            Kind::Gov { tier, column } => self.govs[tier as usize][column as usize] = Some(id),
            _ => {}
        }
        self.types.push(t);
        id
    }

    /// The first type of `n`'s kind that bears its name: the one lookup by
    /// name the simulation has. The names are [`crate::ids::name::ASKED`]'s,
    /// each held to the install by `rondata`; a hand-built tree without the
    /// type answers `None`.
    pub fn named(&self, n: Name) -> Option<TypeId> {
        self.types.iter().position(|d| {
            (match n.of() {
                Of::Unit => d.kind.is_unit(),
                Of::Tech => d.kind.is_tech(),
            }) && d.is_called(n)
        })
    }

    pub fn add_tribe(&mut self, tribe: Tribe) -> usize {
        self.tribes.push(tribe);
        self.tribes.len() - 1
    }

    /// What the original's loaders derive after reading the columns, done
    /// once the whole table is in. Call it after the last [`TechTree::add`].
    ///
    /// - `UnitType::init`: a **combat** unit whose `PREQ0` is an age and
    ///   whose `PREQ1` is `none` gets the Military epoch of that age as its
    ///   second prerequisite (`preq[1] = preq[0] + 0x1c`).
    /// - `UnitType::init`: a unit with a `FROM`, unless it is a hero, writes
    ///   itself into its predecessor's `upgrade` — when it has no graft, or
    ///   the predecessor has one, or it is free (`h`); a grafted unit
    ///   inherits its graft's `upgrade` if it has none.
    /// - `BuildType::init`: a building with a `FROM`, unless a hero, is its
    ///   predecessor's `to`, and its `upgrade` too when it carries
    ///   `build_flags & 4`; and a building's `where` is its `FROM`, unless
    ///   it is the base of its line (`basic_type() == self`), when it is
    ///   nothing.
    pub fn finalize(&mut self) {
        let n = self.types.len();
        // `Types::finalize_grafting@00669840`'s first loop, over the unit
        // types `0x32..0x192`: a unique unit takes its nations out of its
        // graft's mask — [`TechTree::live_tribe_mask`] applies it.
        for u in 0x32..n.min(0x192) {
            let Kind::Unit(traits) = self.types[u].kind else {
                continue;
            };
            if let Some(g) = self.types[u].graft
                && g != u
                && traits.unique
            {
                self.types[g].graft_unique_mask |= self.types[u].tribe_mask;
            }
        }
        for u in 0..n {
            let Kind::Unit(traits) = self.types[u].kind else {
                continue;
            };
            if traits.combat
                && let Preq::Of(a) = self.types[u].preq[0]
                && let Some(level) = self.age_of(a)
                && self.types[u].preq[1] == Preq::None
                && let Some(m) = self.epochs[Line::Military.index()][level as usize]
            {
                self.types[u].preq[1] = Preq::Of(m);
            }
            if let Some(f) = self.types[u].from
                && !traits.hero
                && (self.types[u].graft.is_none() || self.types[f].graft.is_some() || traits.free)
            {
                self.types[f].upgrade = Some(u);
            }
            if let Some(g) = self.types[u].graft
                && self.types[u].upgrade.is_none()
            {
                self.types[u].upgrade = self.types[g].upgrade;
            }
        }
        for b in 0..n {
            let Kind::Building { auto, .. } = self.types[b].kind else {
                continue;
            };
            if let Some(f) = self.types[b].from {
                self.types[f].to = Some(b);
                if auto {
                    self.types[f].upgrade = Some(b);
                }
            }
            // `basic_type()`: the root of the `from` chain.
            let mut root = b;
            let mut guard = 0;
            while let Some(f) = self.types[root].from {
                root = f;
                guard += 1;
                if guard > 1024 {
                    break;
                }
            }
            self.types[b].where_ = if root == b { None } else { self.types[b].from };
        }
    }

    pub fn kind(&self, t: TypeId) -> Kind {
        self.types[t].kind
    }

    /// `num_preq()`: two for a unit or a good, three for a building or a
    /// tech.
    pub fn num_preq(&self, t: TypeId) -> usize {
        match self.kind(t) {
            Kind::Unit(_) | Kind::Good => crate::core::flag_reads::NUM_PREQ as usize,
            _ => crate::core::flag_reads::BUILD_NUM_PREQ as usize,
        }
    } // twin of BuildTypeData::num_preq

    fn epoch_of(&self, t: TypeId) -> Option<(Line, u8)> {
        match self.kind(t) {
            Kind::Epoch { line, level } => Some((line, level)),
            _ => None,
        }
    }

    fn age_of(&self, t: TypeId) -> Option<u8> {
        match self.kind(t) {
            Kind::Age(n) => Some(n),
            _ => None,
        }
    }

    /// `get_epoch_base(cat)`: the bottom of a line.
    pub fn epoch_base(&self, line: Line) -> Option<TypeId> {
        self.epochs[line.index()][0]
    }

    /// `UnitTypeData::get_military_level_slow@0061d4d0` — the Military
    /// library level a unit type stands at. `Types::finalize_grafting@00669840`
    /// caches it into `military_level` (`+0x2dc`) for every unit type at
    /// load, so the `< 0` arms of `get_military_level` and `get_cost` never
    /// run and this is the whole of it.
    ///
    /// `preq[0]` when it is a Military epoch (`is_epoch_type`, tech `cat`
    /// 0), else `get_preq(1, −1)` — which is `preq[1]` in a game that starts
    /// in the Ancient age and ends in the Information age (the scaled arms
    /// for any other span are not read here: `docs/AI.md` §56.5). The level
    /// is that tech's `TypeIndex − 0x23b` (`leal -0x23b(%esi)` at
    /// `0061d55b`); the line's first tech is `0x23c`, so level **1** is this
    /// crate's zero-based `level` plus one. Anything else is level 0.
    pub fn military_level_of(&self, t: TypeId) -> i32 {
        self.military_level_in(&Setup::STANDARD, t)
    }

    /// [`Self::military_level_of`] in a lobby: the slot-1 prerequisite is
    /// `get_preq(1, −1)`, which `starting_technology` remaps (`TypeData::get_preq
    /// @00668700`) — in a game that starts in Information (`STARTING_TECHNOLOGY
    /// 8`) the Military epoch a modern unit asks for is **removed** (its age
    /// is below the start), so the unit stands at level 0, floored to 1 by
    /// `get_cost`, and every unit is "six levels behind" the player's seven
    /// (`docs/AI.md` §158). The scaled arm clamps into the line as the
    /// ordinary `get_preq` does.
    /// `ObjectTypeData::get_age_slow@00661a00` in a lobby: the age a type
    /// stands at, which `Types::finalize_grafting@00669840` (called from
    /// `Game::init_data`, so after the lobby is known) caches into
    /// `ObjectTypeData::age` (`+0x278`) for every unit and building type,
    /// and which every `get_age` reads thereafter. The first of the type's
    /// `num_preq` slots, **through `get_preq(i, −1)`**, that names a tech
    /// decides: an age tech's `AGE` (`TechTypeData +0x1c8`) plus one, any
    /// other tech's as written; no tech prerequisite is 0.
    ///
    /// The lobby matters because slot 1 is remapped (`get_preq_1`): in a
    /// game that does not run Ancient to Information, a unit's Military
    /// epoch is rescaled into the shortened span. The Trireme's `PREQ1` is
    /// The Art of War (`AGE` 0), and in the Bantu Ancient pair's lobby
    /// (start 0, ending 1) `get_preq(1, −1)` names **Conscription** (`AGE`
    /// 3), so the Trireme is an age-3 type there — run1236's packet runs
    /// `get_age_slow` on it and answers 3 (item 3589, `docs/AI.md` §315).
    pub fn age_in(&self, setup: &Setup, t: TypeId) -> i32 {
        for i in 0..self.num_preq(t) {
            if let Preq::Of(p) = self.get_preq(setup, None, t, i) {
                match self.kind(p) {
                    Kind::Age(_) => return self.tech_age(p) + 1,
                    k if k.is_tech() => return self.tech_age(p),
                    _ => {}
                }
            }
        }
        0
    }

    pub fn military_level_in(&self, setup: &Setup, t: TypeId) -> i32 {
        let military = |p: Preq| match p {
            Preq::Of(x) => match self.kind(x) {
                Kind::Epoch {
                    line: Line::Military,
                    level,
                } => Some(i32::from(level) + 1),
                _ => None,
            },
            _ => None,
        };
        let d = &self.types[t];
        military(d.preq[0])
            .or_else(|| military(self.get_preq_1(setup, None, t)))
            .unwrap_or(0)
    }

    /// A tech's `age` field.
    fn tech_age(&self, t: TypeId) -> i32 {
        self.types[t].age
    }

    // ---- nations ----

    fn tribe(&self, p: &PlayerTech) -> &Tribe {
        &self.tribes[p.tribe]
    }

    /// `LeaderData::has_tribe_bonus(n)`.
    pub fn has_tribe_bonus(&self, setup: &Setup, p: &PlayerTech, n: usize) -> bool {
        if setup.no_nation_powers || !(setup.starting_town || p.has_city) {
            return false;
        }
        p.power == Some(n)
    }

    /// **The type's `+0x10` as the game reads it**: `TRIBE_MASK` after
    /// `Types::finalize_grafting@00669840` (called from `Game::init_data`,
    /// so after the lobby). For each unique unit grafting onto `t`, under
    /// unique units its nations leave `t`'s mask and the barbarian tribes
    /// (`Tribe +0x58`) join it; under "No Unique Units" (`info.flags & 8`)
    /// its nations join instead. Item 3706 (`docs/AI.md` §358.2): the
    /// Arqimmortal's graft is the Elite Pikemen, whose shipped mask still
    /// holds the Persians, and run1383's packet reads `0x7b6dbf` against
    /// the file's `0xfb6dbf` — the one pair in the shipped rules the
    /// rewrite changes.
    pub fn live_tribe_mask(&self, setup: &Setup, t: TypeId) -> u32 {
        let d = &self.types[t];
        let c = d.graft_unique_mask;
        if c == 0 {
            return d.tribe_mask;
        }
        if setup.no_unique_units {
            return d.tribe_mask | c;
        }
        let barbarians = self
            .tribes
            .iter()
            .enumerate()
            .filter(|(i, tr)| tr.barbarian && *i < 24)
            .fold(0u32, |m, (i, _)| m | 1 << i);
        (d.tribe_mask & !c) | barbarians
    }

    /// `LeaderData::tribe_can_type`: 4 or 0.
    pub fn tribe_can_type(&self, setup: &Setup, p: &PlayerTech, t: TypeId) -> i32 {
        if let Some(u) = self.kind(t).unit()
            && u.unique
            && (setup.no_unique_units || self.tribe(p).barbarian)
        {
            return 0;
        }
        if self.live_tribe_mask(setup, t) & (1u32 << (p.tribe as u32 & 31)) != 0 {
            4
        } else {
            0
        }
    }

    /// `LeaderData::get_graft`: the type, or this nation's variant of it.
    pub fn get_graft(&self, setup: &Setup, p: &PlayerTech, t: Option<TypeId>) -> Option<TypeId> {
        let t = t?;
        if self.tribe_can_type(setup, p, t) != 0 {
            return Some(t);
        }
        // `UnitTypeData::type_graft`: the tribe table, for units only.
        if self.kind(t).is_unit()
            && let Some(g) = self.tribe(p).graft.get(t).copied().flatten()
        {
            return Some(g);
        }
        Some(t)
    }

    /// `ObjectTypeData::is(x, strict)`: lineage, not equality.
    pub fn is(&self, t: TypeId, x: TypeId, strict: bool) -> bool {
        self.is_at(t, x, strict, 0)
    } // twin of TypeData::is

    fn is_at(&self, t: TypeId, x: TypeId, strict: bool, depth: usize) -> bool {
        if t == x {
            return true;
        }
        // A type the tree does not carry — every hand-built fixture, and
        // any install whose tables this crate has not loaded — can only
        // answer the equality above. The original indexes a real table and
        // has no such case; here the alternative is a panic in a caller
        // that has no business knowing whether a tree was loaded.
        if self.types.get(t).is_none() {
            return false;
        }
        if strict {
            // Strict: units only, the graft, and not a unique target.
            // `x` is guarded as `t` is above: a fixture's tree may stop
            // short of it.
            let Some(u) = self.types.get(x).and_then(|e| e.kind.unit()) else {
                return false;
            };
            return self.kind(t).is_unit() && self.types[t].graft == Some(x) && !u.unique;
        }
        if self.types[t].is_list.contains(&x) {
            return true;
        }
        // `is_slow`: the graft, then the `from` chain.
        if self.types[t].graft == Some(x) {
            return true;
        }
        match self.types[t].from {
            Some(f) if depth < 1024 => self.is_at(f, x, false, depth + 1),
            _ => false,
        }
    }

    // ---- has_tech ----

    /// `LeaderData::has_tech` for a prerequisite slot: `none` is satisfied,
    /// `disable` never is.
    pub fn has_tech_p(&self, setup: &Setup, p: &PlayerTech, q: Preq) -> bool {
        match q {
            Preq::None => true,
            Preq::Disabled => false,
            Preq::Of(t) => self.has_tech(setup, p, t),
        }
    }

    /// `LeaderData::has_tech`: a good is always had; a unit needs its
    /// prerequisites **and** the bit; a building needs only its
    /// prerequisites; a tech, the bit.
    pub fn has_tech(&self, setup: &Setup, p: &PlayerTech, t: TypeId) -> bool {
        match self.kind(t) {
            Kind::Good => true,
            Kind::Unit(_) => self.has_preq(setup, p, t) && p.tech[t],
            Kind::Building { .. } => self.has_preq(setup, p, t),
            _ => p.tech[t],
        }
    }

    /// **`LeaderData::has_preq@006db810`'s gate on a bonus tier** (twenty-
    /// fourth pass, group 21; A1 rows 5 and 6). `BonusType::init@00670280`
    /// hard-codes a second tier's prerequisite as the tier below and reads
    /// only `preq0` from the file, and `has_preq` then asks of a held tier
    /// above the first: two governments taken (three when the tier below has
    /// a bonus prerequisite of its own — the third tier), and, when the tier
    /// below's `preq0` is Monarchy or Democracy, Socialism or Capitalism
    /// held. `tier` is the zero-based tier, `below` the `preq0` of the
    /// tier under it. The first tier asks nothing more.
    pub fn bonus_tier_extra(
        &self,
        setup: &Setup,
        p: &PlayerTech,
        tier: usize,
        below: Option<TypeId>,
    ) -> bool {
        if tier == 0 {
            return true;
        }
        if self.govs_taken(setup, p) < if tier >= 2 { 3 } else { 2 } {
            return false;
        }
        // `gov_bonuses` is `get_gov`'s own order: Socialism, Capitalism,
        // Monarchy, Democracy.
        let gov = |i: usize| self.roles.gov_bonuses.get(i).map(|g| g.1);
        let to_clause = below.is_some() && (below == gov(2) || below == gov(3));
        if to_clause {
            let held = |i: usize| gov(i).is_some_and(|g| self.has_tech(setup, p, g));
            if !(held(0) || held(1)) {
                return false;
            }
        }
        true
    }

    /// `get_govs_taken`.
    pub fn govs_taken(&self, setup: &Setup, p: &PlayerTech) -> i32 {
        self.govs
            .iter()
            .flatten()
            .flatten()
            .filter(|&&g| self.has_tech(setup, p, g))
            .count() as i32
    }

    // ---- get_preq ----

    /// `starting_technology`, or in Barbarians at the Gates the smaller of
    /// the two — the `start` the slot-1 remap uses.
    fn remap_start(setup: &Setup) -> i32 {
        if setup.rules == Rules::BarbariansAtTheGates {
            setup.starting_age.min(setup.starting_age2)
        } else {
            setup.starting_age
        }
    }

    /// `TypeData::get_preq(i, who)`: the slot, with the lobby's and one
    /// nation's substitutions. `who` is `None` for the original's `−1`.
    pub fn get_preq(&self, setup: &Setup, who: Option<&PlayerTech>, t: TypeId, i: usize) -> Preq {
        let def = &self.types[t];
        match i {
            0 => def.preq[0],
            1 => self.get_preq_1(setup, who, t),
            2 => {
                let q = def.preq[2];
                let Preq::Of(p) = q else {
                    return q;
                };
                if let Some((line, level)) = self.epoch_of(p)
                    && let Preq::Of(r) = self.get_preq_1(setup, None, t)
                    && let Some((rl, rlevel)) = self.epoch_of(r)
                    && line == rl
                    && level <= rlevel
                {
                    return Preq::None;
                }
                if self.age_of(p).is_some()
                    && def.where_.is_some()
                    && def.where_ == self.roles.university
                    && setup.ending < self.tech_age(p) + 1
                {
                    return Preq::None;
                }
                q
            }
            _ => Preq::None,
        }
    }

    fn get_preq_1(&self, setup: &Setup, who: Option<&PlayerTech>, t: TypeId) -> Preq {
        let def = &self.types[t];
        let mut q = def.preq[1];
        // Iroquois governments one age early — off in the shipped data.
        if let Preq::Of(p) = q
            && let Some(n) = self.age_of(p)
            && matches!(def.kind, Kind::Gov { .. })
            && let Some(w) = who
            && self.has_tribe_bonus(setup, w, 18)
            && self.iroquois_govs_early != 0
        {
            q = match n.checked_sub(1).and_then(|m| self.ages[m as usize]) {
                Some(prev) => Preq::Of(prev),
                None => Preq::None,
            };
        }
        let start = Self::remap_start(setup);
        let Preq::Of(p) = q else {
            return q;
        };
        if start == 0 && setup.ending >= 7 {
            return q;
        }
        if let Some((line, _)) = self.epoch_of(p)
            && def.kind.is_unit()
            && line == Line::Military
        {
            let age = self.tech_age(p);
            if age < start {
                return Preq::None;
            }
            let span = setup.ending - start + 1;
            let n = (28 / span) * (age - start + 1) + 3;
            // `0x23b + n/4`, clamped into the Military line: 0x23b is one
            // below the line's base, so the level is `n/4 - 1`.
            let level = (n.div_euclid(4) - 1).clamp(0, LEVELS as i32 - 1);
            return self.epochs[Line::Military.index()][level as usize]
                .map_or(Preq::None, Preq::Of);
        }
        if start != 0
            && let Some((line, _)) = self.epoch_of(p)
        {
            let age = self.tech_age(p);
            if start <= age && 7 - start > 0 {
                let idx = ((age - start + 1) * 7) / (7 - start) - 1;
                let idx = idx.clamp(0, LEVELS as i32 - 1);
                let remapped = self.epochs[line.index()][idx as usize];
                // `min(idx, preq[1])`: the lower of the two in the line.
                let chosen = match remapped {
                    Some(r) if self.epoch_of(r).map(|e| e.1) < self.epoch_of(p).map(|e| e.1) => r,
                    _ => p,
                };
                if let Preq::Of(p2) = def.preq[2]
                    && let Some((l2, lv2)) = self.epoch_of(p2)
                    && Some(l2) == self.epoch_of(chosen).map(|e| e.0)
                    && lv2 > self.epoch_of(chosen).map_or(0, |e| e.1)
                {
                    return Preq::None;
                }
                return Preq::Of(chosen);
            }
            return Preq::None;
        }
        q
    }

    // ---- has_preq ----

    /// `LeaderData::techs_per_age(age)`: how many library techs an age asks
    /// for, in a full game 2, 6, 10, 14, 18, 22, 26.
    pub fn techs_per_age(&self, setup: &Setup, p: &PlayerTech, age: TypeId) -> i32 {
        let start = if setup.rules == Rules::BarbariansAtTheGates {
            setup.starting_age
        } else {
            self.starting_age(setup, p)
        };
        let a = self.tech_age(age);
        if start == 0 && setup.ending > 6 {
            return a * 4 + 2;
        }
        let span = setup.ending - start + 1;
        if span == 0 {
            return 0;
        }
        let n = (a - start + 1) * (28 / span) - 2;
        if start == 0 && a == 0 && n == 1 { 2 } else { n }
    }

    /// `LeaderData::starting_age`.
    pub fn starting_age(&self, setup: &Setup, p: &PlayerTech) -> i32 {
        if setup.rules == Rules::BarbariansAtTheGates && p.defender {
            let a = setup.starting_age.min(7);
            let b = setup.starting_age2.min(7);
            return (a + b).min(setup.ending);
        }
        setup.starting_age.min(7)
    }

    /// `LeaderData::all_techs`: the "All Technologies" starting setting.
    pub fn all_techs(&self, setup: &Setup, p: &PlayerTech) -> bool {
        if setup.rules == Rules::BarbariansAtTheGates && p.defender {
            return setup.starting_age == 8 || setup.starting_age2 == 8;
        }
        setup.starting_age == 8
    }

    /// **What `t` still wants in its slot `i`** (`Options::describe
    /// @00724460`, item 5753): the prerequisite as `special_preq` leaves it,
    /// where it is a type and not had.
    pub fn preq_wanting(
        &self,
        setup: &Setup,
        p: &PlayerTech,
        t: TypeId,
        i: usize,
    ) -> Option<TypeId> {
        let Preq::Of(q) = self.get_preq(setup, Some(p), t, i) else {
            return None;
        };
        let Ok(Preq::Of(q)) = self.special_preq(setup, p, t, q) else {
            return None;
        };
        (!self.has_tech(setup, p, q)).then_some(q)
    }

    /// `LeaderData::special_preq`: `Some(true)` when the prerequisite is
    /// waived outright; otherwise the (possibly rewritten) prerequisite.
    fn special_preq(
        &self,
        setup: &Setup,
        p: &PlayerTech,
        t: TypeId,
        q: TypeId,
    ) -> Result<Preq, ()> {
        let r = &self.roles;
        // Roman forts: every non-age prerequisite of the fort line.
        if r.fort_line.contains(&t)
            && self.has_tribe_bonus(setup, p, 6)
            && self.roman_fort_early != 0
            && self.age_of(q).is_none()
        {
            return Err(());
        }
        // Bantu: unit upgrades do not require Military research.
        if self.kind(t).is_unit()
            && self.has_tribe_bonus(setup, p, 3)
            && !r.cataphract.is_some_and(|c| self.is(t, c, true))
            && !r.horsearchers.is_some_and(|h| self.is(t, h, true))
            && matches!(self.epoch_of(q), Some((Line::Military, _)))
        {
            return Err(());
        }
        let mut q = Preq::Of(q);
        // Egyptian wonders one age early.
        if let Kind::Building { wonder: true, .. } = self.kind(t)
            && let Preq::Of(x) = q
            && let Some(n) = self.age_of(x)
            && self.has_tribe_bonus(setup, p, 7)
            && self.egyptian_wonders_early != 0
        {
            q = match n.checked_sub(1).and_then(|m| self.ages[m as usize]) {
                Some(prev) => Preq::Of(prev),
                None => Preq::None,
            };
        }
        // German industry one Science level early.
        if r.german_industry.contains(&t)
            && self.german_industry_early != 0
            && self.has_tribe_bonus(setup, p, 12)
            && let Preq::Of(x) = q
            && let Some((Line::Science, level)) = self.epoch_of(x)
        {
            q = match level
                .checked_sub(1)
                .and_then(|m| self.epochs[Line::Science.index()][m as usize])
            {
                Some(prev) => Preq::Of(prev),
                None => Preq::None,
            };
        }
        Ok(q)
    }

    /// `LeaderData::has_preq`: the prerequisites are met.
    pub fn has_preq(&self, setup: &Setup, p: &PlayerTech, t: TypeId) -> bool {
        let r = &self.roles;
        let some = |o: Option<TypeId>| o == Some(t);
        // Nation exceptions that waive the whole check.
        if some(r.market) && self.has_tribe_bonus(setup, p, 4) {
            return true;
        }
        if some(r.knowledge) && self.has_tribe_bonus(setup, p, 5) && self.greek_knowledge_early != 0
        {
            return true;
        }
        if some(r.university)
            && self.has_tribe_bonus(setup, p, 5)
            && self.greek_university_early != 0
        {
            return true;
        }
        if (some(r.tower) || some(r.fortx))
            && self.has_tribe_bonus(setup, p, 6)
            && self.roman_fort_early != 0
        {
            return true;
        }
        if some(r.granary) && self.has_tribe_bonus(setup, p, 7) && self.egyptian_granary_early != 0
        {
            return true;
        }
        if some(r.lumbermill)
            && self.has_tribe_bonus(setup, p, 10)
            && self.french_lumbermill_early != 0
        {
            return true;
        }
        if (some(r.granary) || some(r.lumbermill) || some(r.smelter))
            && self.has_tribe_bonus(setup, p, 12)
            && self.german_buildings_early != 0
        {
            return true;
        }
        if (some(r.metal) || some(r.mine) || some(r.smelter))
            && self.has_tribe_bonus(setup, p, 12)
            && self.german_metal_early != 0
        {
            return true;
        }
        if some(r.temple) && self.has_tribe_bonus(setup, p, 16) && self.korean_temple_upgrades != 0
        {
            return true;
        }
        if some(r.refinery)
            && self.has_tribe_bonus(setup, p, 13)
            && r.oilwell.is_some_and(|o| self.has_preq(setup, p, o))
        {
            return true;
        }
        // The finals ignore their data and require five named techs.
        if self.kind(t) == Kind::Final {
            return r.final_needs.iter().all(|&n| self.has_tech(setup, p, n));
        }

        for i in 0..self.num_preq(t) {
            let q = self.get_preq(setup, Some(p), t, i);
            let q = match q {
                Preq::Of(x) => match self.special_preq(setup, p, t, x) {
                    Err(()) => continue,
                    Ok(q) => q,
                },
                other => other,
            };
            if !self.has_tech_p(setup, p, q) {
                return false;
            }
        }

        // The age quota.
        if let Kind::Age(_) = self.kind(t)
            && p.epochs < self.techs_per_age(setup, p, t)
        {
            return false;
        }

        // Governments tier: either government of the tier below.
        if let Kind::Gov { tier, column } = self.kind(t)
            && tier > 0
        {
            let below = self.govs[tier as usize - 1];
            let same = below[column as usize].is_some_and(|g| self.has_tech(setup, p, g));
            let other = below[1 - column as usize].is_some_and(|g| self.has_tech(setup, p, g));
            return same || other;
        }
        true
    }

    // ---- type_eligible / type_avail ----

    /// `LeaderData::check_predecessor`: the predecessor must be available,
    /// or not be for this nation. Public since item 4315: the client's
    /// panel asks it of a unit's line as `BuildOut::make_options@00629ed0`'s
    /// train loop does (`docs/CLIENT_INPUT.md` §32.4).
    pub fn check_predecessor(
        &self,
        setup: &Setup,
        p: &PlayerTech,
        mut pred: Option<TypeId>,
    ) -> bool {
        let mut guard = 0;
        while let Some(x) = pred {
            if self.type_avail(setup, p, x, false) >= 3 {
                break;
            }
            if self.live_tribe_mask(setup, x) & (1u32 << (p.tribe as u32 & 31)) != 0 {
                return false;
            }
            pred = self.get_graft(setup, p, self.types[x].from);
            guard += 1;
            if guard > 1024 {
                break;
            }
        }
        true
    }

    /// `LeaderData::type_eligible(t, strict)`: 0 or 4.
    pub fn type_eligible(&self, setup: &Setup, p: &PlayerTech, t: TypeId, strict: bool) -> i32 {
        if self.tribe_can_type(setup, p, t) != 4 {
            return 0;
        }
        // The first city is always eligible; the sim has no cities, so the
        // Town's count is taken as zero and the rule as always true.
        if self.roles.town == Some(t) {
            return 4;
        }
        for i in 0..self.num_preq(t) {
            match self.get_preq(setup, Some(p), t, i) {
                Preq::Disabled => return 0,
                Preq::Of(q) => {
                    if let Some(_) = self.age_of(q)
                        && setup.ending < self.tech_age(q)
                    {
                        return 0;
                    }
                }
                Preq::None => {}
            }
        }
        let def = &self.types[t];
        match def.kind {
            Kind::Good => {
                if strict && self.has_tech_p(setup, p, def.obs) {
                    return 0;
                }
                4
            }
            Kind::Unit(traits) => {
                if (self.roles.nuclearmissile == Some(t) || self.roles.icbm == Some(t))
                    && setup.rules == Rules::InfoDeathmatch
                {
                    return 0;
                }
                if strict {
                    if self.has_tech_p(setup, p, def.obs) || p.obs[t] {
                        return 0;
                    }
                    // The jump rule.
                    let mut u = self.get_graft(setup, p, def.jump);
                    let mut guard = 0;
                    while let Some(x) = u {
                        if self.has_preq(setup, p, x) {
                            if p.tech[x] {
                                return 0;
                            }
                            if self.kind(x).unit().is_some_and(|j| j.jumpable)
                                && !p.tech[t]
                                && !traits.free
                            {
                                return 0;
                            }
                        }
                        u = self.get_graft(setup, p, self.types[x].jump);
                        guard += 1;
                        if guard > 1024 {
                            break;
                        }
                    }
                }
                // The raw slots: an age past the ending age.
                for q in def.preq {
                    if let Preq::Of(x) = q
                        && let Some(n) = self.age_of(x)
                        && setup.ending < n as i32 + 1
                    {
                        return 0;
                    }
                }
                if traits.jumpable {
                    return 4;
                }
                let pred = self.get_graft(setup, p, def.from);
                if self.check_predecessor(setup, p, pred) {
                    4
                } else {
                    0
                }
            }
            Kind::Building { .. } => {
                if strict && (self.has_tech_p(setup, p, def.obs) || p.obs[t]) {
                    return 0;
                }
                4
            }
            Kind::Age(n) => {
                if setup.ending < n as i32 + 1 {
                    return 0;
                }
                4
            }
            Kind::Final => {
                if setup.rules == Rules::InfoDeathmatch || setup.no_finals {
                    return 0;
                }
                4
            }
            Kind::Gov { tier, column } => {
                if let Some(partner) = self.govs[tier as usize][1 - column as usize]
                    && (self.has_tech(setup, p, partner) || p.queued[partner] > 0)
                {
                    return 0;
                }
                4
            }
            Kind::Epoch { .. } | Kind::Plain => 4,
        }
    }

    /// `LeaderData::type_avail(t, strict)`: [`NOT_AVAILABLE`],
    /// [`RESEARCHABLE`] or [`AVAILABLE`].
    pub fn type_avail(&self, setup: &Setup, p: &PlayerTech, t: TypeId, strict: bool) -> i32 {
        self.type_avail_built(setup, p, t, strict, false)
    }

    /// [`TechTree::type_avail`] with `already_built`'s answer for `t`: a
    /// wonder type some player has built is 0 once its prerequisites and
    /// eligibility have passed, before the building arm's own tests
    /// (`LeaderData::type_avail@006e33a0`, `BuildTypeData::already_built`).
    pub fn type_avail_built(
        &self,
        setup: &Setup,
        p: &PlayerTech,
        t: TypeId,
        strict: bool,
        already_built: bool,
    ) -> i32 {
        if !self.has_preq(setup, p, t) {
            return NOT_AVAILABLE;
        }
        let e = self.type_eligible(setup, p, t, strict);
        if e != 4 {
            return e;
        }
        match self.kind(t) {
            Kind::Unit(traits) => {
                if traits.patriot && p.no_patriots {
                    return NOT_AVAILABLE;
                }
                if !p.tech[t] {
                    return RESEARCHABLE;
                }
                if let Some(mg) = self.roles.machinegun
                    && self.is(t, mg, false)
                {
                    let owns =
                        |r: Option<TypeId>| self.get_graft(setup, p, r).is_some_and(|x| p.tech[x]);
                    if owns(self.roles.rifleman)
                        || owns(self.roles.infantry)
                        || owns(self.roles.mechinfantry)
                    {
                        return AVAILABLE;
                    }
                    return NOT_AVAILABLE;
                }
                AVAILABLE
            }
            Kind::Building { auto, .. } => {
                if already_built {
                    return NOT_AVAILABLE;
                }
                let def = &self.types[t];
                if def.from.is_some() && auto && !p.tech[t] {
                    return RESEARCHABLE;
                }
                // The Senate's arm (`num_queued`, the capital walk) needs
                // the sites and the cities: [`crate::Sim::type_avail`]
                // takes it after this answer (item 3597).
                AVAILABLE
            }
            Kind::Gov { .. } if p.no_governments => NOT_AVAILABLE,
            _ => AVAILABLE,
        }
    }

    /// `BuildTypeData::queue_here`: may a building of type `b` queue `t`.
    pub fn queue_here(&self, b: TypeId, t: TypeId) -> bool {
        let def = &self.types[t];
        if def.preq[0] == Preq::Disabled {
            return false;
        }
        let Some(w) = def.where_ else {
            return false;
        };
        if def.kind.is_unit() {
            self.is(b, w, false) || self.types[w].upgrade.is_some_and(|u| self.is(b, u, false))
        } else {
            self.is(b, w, def.kind.is_building())
        }
    }

    /// `LeaderData::current_upgrade`: the newest available type in `t`'s
    /// line for this player.
    pub fn current_upgrade(&self, setup: &Setup, p: &PlayerTech, t: TypeId) -> TypeId {
        let mut cur = t;
        let mut guard = 0;
        loop {
            let def = &self.types[cur];
            let next = if def.kind.is_unit() {
                let j = self.get_graft(setup, p, def.jump);
                match j {
                    Some(x) if self.has_preq(setup, p, x) && p.tech[x] => Some(x),
                    _ => self.upgrade_step(setup, p, cur),
                }
            } else {
                self.upgrade_step(setup, p, cur)
            };
            match next {
                Some(x) if x != cur => cur = x,
                _ => return cur,
            }
            guard += 1;
            if guard > 1024 {
                return cur;
            }
        }
    }

    /// `current_upgrade@006e3140`'s fall-back through `upgrade` (`+0x44`).
    /// **An upgrade the player cannot have is walked past, never a stop**
    /// (item 5573, `docs/RECGAME.md` §227): below 3 the original asks itself
    /// for that upgrade's own newest and takes the answer when it is another
    /// type. An Industrial Age player's Anchorage is obsolete, so its Dock's
    /// newest is the Shipyard.
    fn upgrade_step(&self, setup: &Setup, p: &PlayerTech, cur: TypeId) -> Option<TypeId> {
        let u = self.get_graft(setup, p, self.types[cur].upgrade)?;
        if self.type_avail(setup, p, u, true) < 3 {
            let beyond = self.current_upgrade(setup, p, u);
            return (beyond != u).then_some(beyond);
        }
        Some(u)
    }

    // ---- counting ----

    /// `LeaderData::compute_epoch(cat)`: the contiguous level from the bottom.
    pub fn compute_epoch(&self, setup: &Setup, p: &PlayerTech, line: Line) -> i32 {
        let mut n = 0;
        for e in self.epochs[line.index()].iter().flatten() {
            if !self.has_tech(setup, p, *e) {
                break;
            }
            n += 1;
        }
        n
    }

    /// `Leader::reset_obs_flags`: the obsolete set, from scratch.
    pub fn reset_obs_flags(&self, setup: &Setup, p: &mut PlayerTech) {
        for b in p.obs.iter_mut() {
            *b = false;
        }
        for (b, def) in self.types.iter().enumerate() {
            if let Kind::Building { auto: true, .. } = def.kind
                && let Some(from) = def.from
                && self.has_preq(setup, p, b)
            {
                p.obs[from] = true;
            }
        }
        let units: Vec<TypeId> = (0..self.types.len())
            .filter(|&u| self.kind(u).is_unit())
            .collect();
        for &u in &units {
            if !p.tech[u] {
                continue;
            }
            for &v in &units {
                if self.get_graft(setup, p, self.types[v].jump) == Some(u) {
                    p.obs[v] = true;
                }
            }
            if let Some(f) = self.get_graft(setup, p, self.types[u].from) {
                p.obs[f] = true;
            }
        }
    }

    /// Does `u`'s jump chain (grafted) reach `t`?
    pub fn jumps_to(&self, setup: &Setup, p: &PlayerTech, u: TypeId, t: TypeId) -> bool {
        let mut j = self.get_graft(setup, p, self.types[u].jump);
        let mut guard = 0;
        while let Some(x) = j {
            if x == t {
                return true;
            }
            j = self.get_graft(setup, p, self.types[x].jump);
            guard += 1;
            if guard > 1024 {
                break;
            }
        }
        false
    }

    // ---- gain_tech ----

    /// `Leader::gain_tech(t, …, announce, 1)`: the bit, the counters, and the
    /// cascades. Everything the rest of the simulation must act on comes
    /// back as [`Gained`] events, in order.
    pub fn gain_tech(
        &self,
        setup: &Setup,
        p: &mut PlayerTech,
        t: TypeId,
        frame: i64,
    ) -> Vec<Gained> {
        // `Leader::gain_tech@006dcb60:161`, ahead of everything: a
        // government held at frame 0 counts as its patriot already born.
        if matches!(self.kind(t), Kind::Gov { .. }) && frame == 0 {
            p.gov_hero_frame = 1;
        }
        let mut out = Vec::new();
        self.gain(setup, p, t, frame, &mut out, 0);
        out
    }

    /// `LeaderData::get_gov@006d6a20`: the first of the six government
    /// bonuses whose prerequisites the player holds, as its government —
    /// not `LeaderData::gov`, which is the last one gained.
    pub fn get_gov(&self, setup: &Setup, p: &PlayerTech) -> Option<TypeId> {
        self.roles
            .gov_bonuses
            .iter()
            .find(|(preqs, _)| preqs.iter().all(|&q| self.has_tech_p(setup, p, q)))
            .map(|&(_, g)| g)
    }

    /// `LeaderData::get_gov_hero@006e0600`: the first unit type, in index
    /// order below `0x192`, whose `unit_flags` carry the patriot bit
    /// (`0x4000000`, `FLAGS` digit `1`) and one of whose three
    /// prerequisites is [`Self::get_gov`]. None with `leader_flags2 &
    /// 0x1000` (no patriots) or no government.
    pub fn get_gov_hero(&self, setup: &Setup, p: &PlayerTech) -> Option<TypeId> {
        if p.no_patriots {
            return None;
        }
        let gov = self.get_gov(setup, p)?;
        (0..self.types.len().min(0x192)).find(|&u| {
            self.kind(u).unit().is_some_and(|x| x.patriot)
                && (0..3).any(|i| self.get_preq(setup, None, u, i) == Preq::Of(gov))
        })
    }

    /// What `Leader::gain_tech@006dcb60` hands over at its entry
    /// (`6dccf4`-`6dcd5f`, item 5587, `docs/TECH.md` §13): the Jet Fighter
    /// Bomber, when `t` is no Fighter Bomber (`is(0x134, 0)`) and is the
    /// nation's Jet Fighter (`is(get_graft(0x127), 1)`).
    fn brings_jet_bomber(&self, setup: &Setup, p: &PlayerTech, t: TypeId) -> Option<TypeId> {
        let [fighter_bomber, jet, jet_bomber] = self.roles.fighter_bombers?;
        let jet = self.get_graft(setup, p, Some(jet))?;
        (!self.is(t, fighter_bomber, false) && self.is(t, jet, true)).then_some(jet_bomber)
    }

    fn gain(
        &self,
        setup: &Setup,
        p: &mut PlayerTech,
        t: TypeId,
        frame: i64,
        out: &mut Vec<Gained>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        // `Leader::gain_tech@006dcb60:158`, at entry and unconditional:
        // `leader_flags |= 0x1000000`, the score's tech bit (§18.2).
        p.score_dirty = true;
        let kind = self.kind(t);
        // 1. A Science epoch re-prices the first library's queue.
        if let Kind::Epoch {
            line: Line::Science,
            ..
        } = kind
            && frame != 0
        {
            out.push(Gained::ScienceEpoch);
        }
        // The Jet Fighter's arm (`6dccf4`-`6dcd5f`), ahead of `t`'s own count
        // and bit: no `has_tech`, no `has_preq` and no `type_eligible`.
        if let Some(bomber) = self.brings_jet_bomber(setup, p, t) {
            self.gain(setup, p, bomber, frame, out, depth + 1);
        }
        // 2. Counters, only on a first gain.
        if !self.has_tech(setup, p, t) {
            match kind {
                Kind::Age(n) => {
                    p.ages += 1;
                    p.age_stamp[n as usize] = Some(frame);
                }
                Kind::Epoch { line, .. } => {
                    p.epochs += 1;
                    p.epoch[line.index()] += 1;
                }
                _ => p.discovered += 1,
            }
        }
        // 3. The bit.
        p.tech[t] = true;
        out.push(Gained::Type(t));

        match kind {
            Kind::Unit(traits) => {
                // 7. Predecessors are owned and obsolete at once, unless `t`
                // is a hero; standing units convert.
                out.push(Gained::UnitUpgrade { to: t });
                if !traits.hero {
                    let from = self.get_graft(setup, p, self.types[t].from);
                    for u in 0..self.types.len() {
                        if !self.kind(u).is_unit() {
                            continue;
                        }
                        if Some(u) == from || self.jumps_to(setup, p, u, t) {
                            p.tech[u] = true;
                            p.obs[u] = true;
                        }
                    }
                }
                return;
            }
            Kind::Building { .. } => {
                // 8. The standing buildings the type upgrades convert
                // (`Leader::gain_tech@006dcb60`, the loop at `6dde64`–`6ddf2b`), and
                // the type it upgrades from is obsolete.
                out.push(Gained::BuildingUpgrade { to: t });
                if let Some(from) = self.types[t].from {
                    p.obs[from] = true;
                }
                return;
            }
            _ => {}
        }

        // 9. An epoch.
        if let Kind::Epoch {
            line: Line::Military,
            ..
        } = kind
        {
            out.push(Gained::MilitaryEpoch);
        }
        if let Kind::Gov { .. } = kind {
            p.gov = Some(t);
        }
        if matches!(kind, Kind::Age(_)) && setup.tech_race && p.ages == setup.ending {
            out.push(Gained::TechRaceWon);
        }
        // 10. The Civic-4 arm's state (`:427`, `6dd38d`): past the bit and the
        // goods grant, ahead of the building upgrades (`6dde64`) and the
        // nation's free techs (`6df58b`). The level test is the caller's.
        if let Kind::Epoch {
            line: Line::Civic, ..
        } = kind
        {
            out.push(Gained::CivicEpoch(Box::new(p.clone())));
        }

        // 11. Buildings cascade.
        for b in 0..self.types.len() {
            let Kind::Building { auto, .. } = self.kind(b) else {
                continue;
            };
            if !self.has_preq(setup, p, b) {
                continue;
            }
            let hit =
                (0..self.num_preq(b)).any(|i| self.get_preq(setup, Some(p), b, i) == Preq::Of(t));
            // `0x6dec2f`: `is(0x19f, 0)` on the matched type, then every
            // city of this leader, before the automatic gain below.
            if hit && self.roles.town.is_some_and(|town| self.is(b, town, false)) {
                out.push(Gained::CityCheck);
            }
            if hit && auto && self.type_eligible(setup, p, b, true) != 0 {
                self.gain(setup, p, b, frame, out, depth + 1);
            }
        }
        // 12. Units cascade: the free unit of every line.
        for u in 0..self.types.len() {
            let Kind::Unit(traits) = self.kind(u) else {
                continue;
            };
            let hit = self.get_preq(setup, Some(p), u, 0) == Preq::Of(t)
                || self.get_preq(setup, Some(p), u, 1) == Preq::Of(t);
            if hit
                && self.has_preq(setup, p, u)
                && !self.has_tech(setup, p, u)
                && traits.free
                && !traits.hero
                && self.type_eligible(setup, p, u, true) != 0
            {
                self.gain(setup, p, u, frame, out, depth + 1);
            }
        }
        // 13. Nation and wonder free techs.
        for rule in &self.free_rules {
            if rule.enabled == 0 {
                continue;
            }
            let open = match rule.gate {
                Gate::Power(n) => self.has_tribe_bonus(setup, p, n),
                Gate::Wonder(w) => p.has_wonder(w),
            };
            if !open {
                continue;
            }
            for &c in &rule.candidates {
                let hit = match rule.shape {
                    Shape::PreqMatch | Shape::PreqMatchUnowned => {
                        (rule.shape == Shape::PreqMatch || !self.has_tech(setup, p, c))
                            && self.has_preq(setup, p, c)
                            && (0..self.num_preq(c))
                                .any(|i| self.get_preq(setup, Some(p), c, i) == Preq::Of(t))
                    }
                    Shape::TwoPreq => {
                        let q0 = self.get_preq(setup, Some(p), c, 0);
                        let q1 = self.get_preq(setup, Some(p), c, 1);
                        (q0 == Preq::Of(t) && self.has_tech_p(setup, p, q1))
                            || (q1 == Preq::Of(t) && self.has_tech_p(setup, p, q0))
                    }
                    Shape::Liberty => {
                        let gained = self.get_graft(setup, p, Some(t));
                        self.has_preq(setup, p, c)
                            && (0..self.num_preq(c)).any(|i| {
                                let Preq::Of(q) = self.get_preq(setup, Some(p), c, i) else {
                                    return false;
                                };
                                let q = if self.kind(q).is_unit() {
                                    self.get_graft(setup, p, Some(q))
                                } else {
                                    Some(q)
                                };
                                q == gained
                            })
                    }
                };
                // The Liberty block asks `type_eligible(c, 0)`; every
                // other block `type_eligible(c, 1)`.
                let strict = rule.shape != Shape::Liberty;
                if hit && self.type_eligible(setup, p, c, strict) != 0 {
                    self.gain(setup, p, c, frame, out, depth + 1);
                }
            }
        }
    }

    // ---- lose_tech ----

    /// `TechType::is_ultimate_preq(t, y)`: does `t` appear in `y`'s
    /// prerequisite closure.
    pub fn is_ultimate_preq(&self, setup: &Setup, t: TypeId, y: TypeId, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        for i in 0..self.num_preq(y) {
            match self.get_preq(setup, None, y, i) {
                // `TYPE_ANY_BUILDING` ends the whole walk at this level with
                // no, whatever a later slot holds (item 3272's sweep).
                Preq::Disabled => return false,
                Preq::Of(q) if q == t || self.is_ultimate_preq(setup, t, q, depth + 1) => {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// `Leader::lose_tech`.
    pub fn lose_tech(&self, setup: &Setup, p: &mut PlayerTech, t: TypeId) {
        self.lose(setup, p, t, 0);
        self.reset_obs_flags(setup, p);
    }

    fn lose(&self, setup: &Setup, p: &mut PlayerTech, t: TypeId, depth: usize) {
        if depth > 64 {
            return;
        }
        let kind = self.kind(t);
        if kind.is_unit() {
            if self.has_tech(setup, p, t) {
                p.discovered -= 1;
            }
            p.tech[t] = false;
            return;
        }
        if !kind.is_tech() {
            // A building, good, spell or bonus: the bit is not touched.
            return;
        }
        p.tech[t] = false;
        for y in 0..self.types.len() {
            if !self.kind(y).is_tech() || !p.tech[y] {
                continue;
            }
            let dependent = match (self.age_of(t), self.age_of(y)) {
                (Some(a), Some(b)) => a <= b,
                _ => self.is_ultimate_preq(setup, t, y, 0),
            };
            if dependent {
                self.lose(setup, p, y, depth + 1);
            }
        }
        match kind {
            Kind::Age(_) => {
                p.ages = self
                    .ages
                    .iter()
                    .flatten()
                    .filter(|&&a| self.has_tech(setup, p, a))
                    .count() as i32;
            }
            Kind::Epoch { line, .. } => {
                p.epochs -= 1;
                p.epoch[line.index()] = self.compute_epoch(setup, p, line);
            }
            _ => p.discovered -= 1,
        }
    }

    /// `Leader::set_age(n)`: own exactly the ages below `n`, and drop what no
    /// longer follows.
    pub fn set_age(&self, setup: &Setup, p: &mut PlayerTech, n: i32, frame: i64) -> Vec<Gained> {
        let n = n.clamp(0, LEVELS as i32) as usize;
        let mut out = Vec::new();
        for &a in self.ages[n..].iter().rev().flatten() {
            if self.has_tech(setup, p, a) {
                self.lose(setup, p, a, 0);
            }
        }
        for &a in self.ages[..n].iter().flatten() {
            if !self.has_tech(setup, p, a) {
                self.gain(setup, p, a, frame, &mut out, 0);
            }
        }
        self.drop_unfollowed(setup, p);
        out
    }

    /// `Leader::set_epoch(line, level)`.
    pub fn set_epoch(
        &self,
        setup: &Setup,
        p: &mut PlayerTech,
        line: Line,
        level: i32,
        frame: i64,
    ) -> Vec<Gained> {
        let level = level.clamp(0, LEVELS as i32) as usize;
        let mut out = Vec::new();
        let row = self.epochs[line.index()];
        for &e in row[level..].iter().rev().flatten() {
            if self.has_tech(setup, p, e) {
                self.lose(setup, p, e, 0);
            }
        }
        for &e in row[..level].iter().flatten() {
            if !self.has_tech(setup, p, e) {
                self.gain(setup, p, e, frame, &mut out, 0);
            }
        }
        self.drop_unfollowed(setup, p);
        out
    }

    /// The tail of `set_age`/`set_epoch`: every owned non-age tech, unit and
    /// building whose prerequisites no longer hold is lost.
    ///
    /// The answer is whether a technology went, which is whether
    /// `Leader::fix_tech_flags` ran: a unit's or a building's loss does not
    /// reach it.
    pub(crate) fn drop_unfollowed(&self, setup: &Setup, p: &mut PlayerTech) -> bool {
        let mut lost = false;
        for t in 0..self.types.len() {
            let k = self.kind(t);
            if k.is_tech() && !matches!(k, Kind::Age(_)) {
                if self.has_tech(setup, p, t) && !self.has_preq(setup, p, t) {
                    self.lose(setup, p, t, 0);
                    lost = true;
                }
            } else if (k.is_unit() || k.is_building()) && p.tech[t] && !self.has_preq(setup, p, t) {
                self.lose(setup, p, t, 0);
            }
        }
        self.reset_obs_flags(setup, p);
        lost
    }

    // ---- the starting position ----

    /// **`Leader::init`'s spell pass** (`docs/LEADERS.md` §17.2), after the
    /// age, tech, building and unit passes and before `reset_obs_flags`: a
    /// spell's bit is set when `type_avail(t, 1)` holds and (`preq[0] != -1`
    /// or letter `a` is clear). For a spell `type_avail` is `has_preq` and
    /// `type_eligible`: the preq held (`none` is, `disable` never is), the
    /// tribe's bit in `tribe_mask`, and a `disable` slot refused a second
    /// time, as is a preq past the game's ending age. Bits only go up here;
    /// nothing in a plain game clears one.
    pub fn spell_pass(&self, setup: &Setup, p: &mut PlayerTech) {
        p.spells = 0;
        for (i, s) in self.spells.iter().enumerate().take(64) {
            let held = match s.preq {
                Preq::None => true,
                Preq::Disabled => false,
                Preq::Of(q) => self.has_tech(setup, p, q),
            };
            let tribe = s.tribe_mask & (1u32 << (p.tribe as u32 & 31)) != 0;
            let eligible = match s.preq {
                Preq::None => true,
                Preq::Disabled => false,
                Preq::Of(q) => !(self.age_of(q).is_some() && setup.ending < self.tech_age(q)),
            };
            if held && tribe && eligible && (s.preq != Preq::None || !s.letter_a) {
                p.spells |= 1u64 << i;
            }
        }
    }

    /// `Leader::init`'s tech block: the bits a player starts with.
    pub fn start(&self, setup: &Setup, tuning: &Tuning, p: &mut PlayerTech) -> Vec<Gained> {
        let start_age = self.starting_age(setup, p);
        p.ages = start_age;
        p.discovered = 0;
        p.epochs = 0;
        for b in p.tech.iter_mut() {
            *b = false;
        }
        for b in p.tech_at_start.iter_mut() {
            *b = false;
        }
        let all = self.all_techs(setup, p);
        for t in 0..self.types.len() {
            let kind = self.kind(t);
            if !kind.is_tech() || matches!(kind, Kind::Final | Kind::Gov { .. }) {
                continue;
            }
            if !(all || self.tech_age(t) < start_age) {
                continue;
            }
            if !all {
                match kind {
                    Kind::Epoch { .. } => {
                        if setup.rules != Rules::BarbariansAtTheGates
                            || !p.defender
                            || start_age < self.tech_age(t)
                        {
                            continue;
                        }
                    }
                    Kind::Age(_) => {}
                    _ => {
                        let blocked = (0..self.num_preq(t)).any(|i| {
                            match self.get_preq(setup, Some(p), t, i) {
                                Preq::Disabled => true,
                                Preq::Of(q) => self.epoch_of(q).is_some(),
                                Preq::None => false,
                            }
                        });
                        if blocked {
                            continue;
                        }
                    }
                }
            }
            p.tech[t] = true;
            p.tech_at_start[t] = true;
            match kind {
                Kind::Age(_) => {}
                Kind::Epoch { .. } => p.epochs += 1,
                _ => p.discovered += 1,
            }
        }
        for line in Line::ALL {
            p.epoch[line.index()] = self.compute_epoch(setup, p, line);
        }
        for t in 0..self.types.len() {
            match self.kind(t) {
                Kind::Building { .. } => {
                    // **The Senate's arm** of `type_avail` (item 3597,
                    // [`crate::Sim::senate_avail`]) asks `find_capital`, and
                    // `Leader::init` runs before any city stands, so it
                    // answers 0 and the Senate's bit stays clear at any
                    // starting age (item 4187, `docs/LEADERS.md` §17.6:
                    // run1496's packet, frame 1539, bit `0x1b6` ours 1
                    // theirs 0 on every leader of a Classical-or-later
                    // start). The tree's own answer has no city to ask.
                    if self.roles.senate == Some(t) {
                        continue;
                    }
                    if self.type_avail(setup, p, t, true) != 0 {
                        p.tech[t] = true;
                    }
                }
                Kind::Unit(_) => {
                    if !self.has_preq(setup, p, t) || self.tribe_can_type(setup, p, t) == 0 {
                        continue;
                    }
                    if !all && let Some(from) = self.get_graft(setup, p, self.types[t].from) {
                        let wanted = match setup.rules {
                            Rules::InfoDeathmatch | Rules::Deathmatch => start_age,
                            _ => start_age - 1,
                        };
                        let behind = (0..self.num_preq(from)).any(|i| {
                            matches!(self.get_preq(setup, Some(p), from, i), Preq::Of(q)
                                if self.age_of(q).is_some() && self.tech_age(q) == wanted)
                        });
                        if behind {
                            continue;
                        }
                    }
                    p.tech[t] = true;
                    p.tech_at_start[t] = true;
                }
                _ => {}
            }
        }
        self.spell_pass(setup, p);
        self.reset_obs_flags(setup, p);
        // The nation starting techs.
        let mut out = Vec::new();
        let mut free_epoch = |this: &TechTree, p: &mut PlayerTech, power, on: i32, line: Line| {
            if this.has_tribe_bonus(setup, p, power) && on != 0 {
                let level = p.epoch[line.index()];
                if level < LEVELS as i32
                    && let Some(e) = this.epochs[line.index()][level as usize]
                {
                    this.gain(setup, p, e, 0, &mut out, 0);
                }
            }
        };
        free_epoch(self, p, 22, tuning.dutch_free_commerce, Line::Commerce);
        free_epoch(self, p, 13, tuning.russian_free_civic, Line::Civic);
        free_epoch(self, p, 0, tuning.aztec_free_military, Line::Military);
        free_epoch(self, p, 6, tuning.roman_free_military, Line::Military);
        free_epoch(self, p, 20, tuning.americans_free_science, Line::Science);
        if self.has_tribe_bonus(setup, p, 23)
            && tuning.persians_despotism != 0
            && let Some(g) = self.govs[0][0]
        {
            self.gain(setup, p, g, 0, &mut out, 0);
        }
        out
    }
}

// The nation-power constants `has_preq` and `special_preq` read. They sit on
// the tree rather than being passed on every call, set from a `Tuning` by
// [`TechTree::with_tuning`].
impl TechTree {
    /// Copies the prerequisite-waiver constants out of a [`Tuning`].
    pub fn with_tuning(mut self, t: &Tuning) -> TechTree {
        self.greek_knowledge_early = t.greek_knowledge_early;
        self.greek_university_early = t.greek_university_early;
        self.roman_fort_early = t.roman_fort_early;
        self.egyptian_granary_early = t.egyptian_granary_early;
        self.french_lumbermill_early = t.french_lumbermill_early;
        self.german_metal_early = t.german_metal_early;
        self.german_buildings_early = t.german_buildings_early;
        self.korean_temple_upgrades = t.korean_temple_upgrades;
        self.egyptian_wonders_early = t.egyptian_wonders_early;
        self.german_industry_early = t.german_industry_early;
        self.iroquois_govs_early = t.iroquois_govs_early;
        self
    }
}

#[cfg(test)]
mod tests;

// The files of `tech/` (item 4012, `docs/STRUCTURE.md` §3).
pub mod gain;
