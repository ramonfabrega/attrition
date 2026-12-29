//! Turns the shipped tables into the simulation's typed data.
//!
//! `unitrules.xml`, `buildingrules.xml`, `techrules.xml`, `resourcerules.xml`
//! and `rules.xml` arrive here as positional [`crate::Table`]s; this module
//! reads them the way the original's loaders do — `UnitType::init`,
//! `BuildType::init`, `TechType::init`, `GoodType::init`, `Types::finalize`
//! — into `sim::UnitType`, `sim::cities::build::BuildType`, a `sim::tech::TechTree`
//! and a combat `sim::combat::Table`. Every scale and every derived field is
//! the one the mechanic documents established; where a field's column is
//! not named by any reading the loader leaves the default and says so under
//! "not established" in `docs/DATALAYER.md`.
//!
//! # Index spaces
//!
//! The simulation keeps four tables with four index spaces, by design
//! (`docs/DECISIONS.md` entry 18): unit types, building types, the tree, and
//! the six resources. This loader keeps record index as identity in each —
//! unit *i* is `unitrules.xml` record *i*, building *j* is record *j* — and
//! lays the tree out in the original's `TypeIndex` order without its gaps:
//!
//! | tree ids | what | `TypeIndex` |
//! | --- | --- | --- |
//! | `0..50` | the 50 `resourcerules.xml` goods | `0x000 + i` |
//! | `50..414` | the 364 unit records, gaia included | `0x032 + i` |
//! | `414..543` | the 129 building records | `0x19e + i` |
//! | `543..628` | the 85 techs | `0x220 + i` |
//!
//! so [`Loaded::type_index`] recovers the original's id for any tree entry,
//! which is what the eventual gamelog diff will key on.

use crate::{Cost, Install, Range, Record, Rules, Scalar, Table, tribe_mask};
use sim::ai::ai_load;
use sim::cities::build::{self, BuildType, Ident};
use sim::cities::production::Times;
use sim::combat::{self, BuildClass, Profile, mask, role};
use sim::economy::cost::{self, Price, Progression, RampClass};
use sim::economy::{RESOURCES, Resource};
use sim::movement::degrees_to_angle;
use sim::tech::{self, Kind, Line, Preq, TechTree, TypeDef, TypeId, UnitTraits};
use sim::territory::attrition::{self, Domain, KindFacts, UnitKind};
use sim::units::garrison;
use sim::{Tuning, UnitType};

/// The original's `TypeIndex` bases, `docs/TECH.md` §"The type space".
pub const BASE_UNITTYPES: i32 = 0x32;
pub const BASE_BUILDTYPES: i32 = 0x19e;
pub const BASE_TECHTYPES: i32 = 0x220;
/// The six government patriots, `0x160–0x165`, as unit-record indices.
pub const PATRIOTS: std::ops::RangeInclusive<usize> = 302..=307;
/// The seventeen wonders, `0x20e–0x21e`, as building-record indices.
pub const WONDERS: std::ops::RangeInclusive<usize> = 112..=128;
/// `UNIT_BLOCK_RADIUS` as loaded: one `UCoord`, 48 position units.
pub(crate) const UNIT_BLOCK_RADIUS: i32 = 48;
/// `UNIT_FORMATION_SPACING` as loaded: `rules.xml`'s `1/16 tile` through
/// `Constants::init`'s `get_fraction(s, 0xc0)`, so **12** position units —
/// and `GroupData::log_data` prints `unit_formation_spacing 12` beside every
/// dumped group, which is the confirmation. `UnitType::init` multiplies the
/// `X_SPACING`/`Y_SPACING` columns by it (`docs/GROUPS.md` §6.4).
pub(crate) const UNIT_FORMATION_SPACING: i32 = 12;
/// `UNIT_GUY_SPACING` as loaded: `rules.xml` gives it the same `1/16 tile`
/// as `UNIT_FORMATION_SPACING`, so **12** position units.
/// `UnitType::init@0061ab50` multiplies the `GUY_SPACING` column by it, and
/// `Form::compute_dests`' follower arm is its only reader.
pub(crate) const UNIT_GUY_SPACING: i32 = 12;

/// Everything the tables load into, plus the maps between the index spaces.
#[derive(Clone, Debug)]
pub struct Loaded {
    pub unit_types: Vec<UnitType>,
    pub build_types: Vec<BuildType>,
    pub tree: TechTree,
    /// The combat table over unit ids, from `balance.xml` and the hardcoded
    /// chain — see [`crate::balance`].
    pub table: combat::Table,
    /// What the table was built from, one per unit id: the masks, the age,
    /// the siege and caravan flags, the domain, the named lineages. Exposed so
    /// the original's type dump can check the inputs as well as the output
    /// (`rondata --types`).
    pub kinds: Vec<sim::combat::balance::Kind>,
    /// The same for the building ids: the masks, `get_age`, the
    /// `return_pack` lines, the wonder range.
    pub build_kinds: Vec<sim::combat::balance::Kind>,
    /// The `NAME` column of each record: what the interface shows.
    pub unit_names: Vec<String>,
    pub build_names: Vec<String>,
    pub tech_names: Vec<String>,
    pub good_names: Vec<String>,
    /// Each `resourcerules.xml` record's `BONUS_TYPE0/NUM0` and
    /// `BONUS_TYPE1/NUM1` — what standing on that good pays, before
    /// `LeaderData::calc_rare`'s two percentages (`sim::economy::GoodType`).
    pub good_types: Vec<sim::economy::GoodType>,
    /// `TypeData::type_name`: the `TYPENAME` column, or `NAME` when the
    /// record has none or leaves it empty. This is what `Types::unit_key`,
    /// `build_key` and `tech_key` compare a `FROM`/`JUMP`/`GRAFT`/`WHERE`/
    /// `PREQn` text against — `UnitType::init` reads `NAME` into
    /// `Type::set_name` and `TYPENAME` into `+0xb0`, falling back to the name
    /// when the column is empty, and the keys search `+0xb0`. The shipped
    /// file relies on it: `FROM Marines`, `JUMP Arquebus Immortal` and
    /// `JUMP ECONQUISTADOR` are `TYPENAME`s of records whose `NAME`s are
    /// `Continental Marines`, `Arqimmortal` and `Elite Conquistador`.
    pub unit_type_names: Vec<String>,
    pub build_type_names: Vec<String>,
    /// **Each unit record's `where`, as a `TypeIndex`** (item 4811,
    /// `docs/RECGAME.md` §16.2): `UnitType::init`'s pass-1 `WHERE` through
    /// [`build_key`], from the record's own element. `SpellType::init@00674a80`
    /// copies a unit caster's into the craft's `where`.
    pub unit_where: Vec<i32>,
    /// Tree id of each unit record, building record, tech record, good.
    pub unit_tree: Vec<TypeId>,
    pub build_tree: Vec<TypeId>,
    pub tech_tree: Vec<TypeId>,
    pub good_tree: Vec<TypeId>,
    /// **Each tech record's `SHOW0` and `SHOW1`** (item 4323,
    /// `docs/CLIENT_INPUT.md` §32.4): `TechType::init@0066c7b0` reads them
    /// through `Types::tech_key` into `show[2]` (`+0x50`, `+0x54`), and
    /// `BuildOut::make_options@00629ed0`'s research loop offers a tech not
    /// yet available when the leader `has_tech` either. In tech-record
    /// order, beside [`Loaded::tech_tree`]. No sim mechanic reads them.
    pub tech_show: Vec<[Preq; 2]>,
    /// **Each building record's `CAT`** (item 4337, `docs/CLIENT_INPUT.md`
    /// §32.6): `BuildType::init@00632340` resolves it with
    /// `Categories::find_key(&build_cats, …)` into `TypeData::cat`
    /// (`+0x14`), against `rules.xml`'s `<CATEGORIES id="building_cats">`
    /// (`E`, `M`, `W`: 0, 1, 2), −1 when unmatched. The citizen's build
    /// page `UnitOut::make_options@00615fc0` puts a type on is its `cat`.
    /// In building-record order, beside [`Loaded::build_tree`]. No sim
    /// mechanic reads it.
    pub build_cat: Vec<i32>,
    /// Names the tables referred to that resolved to nothing, the way the
    /// original's `tech_key`/`unit_key`/`build_key` would have logged an
    /// error, **and the names this loader itself asks for that the install
    /// does not have** (`asked:`). Empty for the shipped files.
    pub warnings: Vec<String>,
    /// rules.xml's `mapstyles` category keys in file order — `map_styles`,
    /// which `GameInfo.map_style` indexes and `get_mapstyle()` names.
    pub map_styles: Vec<String>,
    /// rules.xml's `wonderwins` category rows' `DATA` in file order —
    /// `Category.data[0]` (`+0x3c`), which `GameInfo.wonderwin` indexes:
    /// the wonder victory's points, 9999 for "No Wonder Victory".
    pub wonder_wins: Vec<i32>,
    /// rules.xml's `startingresources` category rows' two `DATA` values in
    /// file order — `Category.data[0]`/`[1]` (`+0x3c`/`+0x40`), the `lo` and
    /// `hi` `Game::init_starting_resources` indexes by `STARTING_RESOURCES`.
    pub starting_resources: Vec<(i32, i32)>,
    /// rules.xml's `popwins` category rows' `DATA` in file order, which
    /// `GameInfo.popwin` indexes: the territory victory's share of the
    /// world's land, in percent (`GameDaemon::process_victory`).
    pub pop_wins: Vec<i32>,
    /// rules.xml's `poplimits` category rows' `DATA` in file order, which
    /// `GameInfo.pop_limit` indexes: the lobby's population limit
    /// (`Leader::calc_pop_cap@006dc490:34`).
    pub pop_limits: Vec<i32>,
    /// rules.xml's `scores` category rows' `DATA` in file order, which
    /// `GameInfo.score_goal` indexes: the score victory's goal.
    pub scores: Vec<i32>,
    /// rules.xml's `econwins` category rows' `DATA` in file order, which
    /// `GameInfo.econwin` indexes: the income victory's goal, in whole
    /// goods.
    pub econ_wins: Vec<i32>,
    /// rules.xml's `timelimits` category rows' `DATA` in file order, which
    /// `GameInfo.time_limit` indexes: the time limit's minutes. The ninth,
    /// "Custom Scenario", is a row the arm never reads.
    pub time_limits: Vec<i32>,
    /// rules.xml's `chairs` category rows' `DATA` in file order, which
    /// `GameInfo.chairs` indexes: the minutes of a musical chairs round.
    pub chairs: Vec<i32>,
    /// rules.xml's `rushrules` category rows' `DATA` in file order, 0 for
    /// a row with none: the minutes of peace a "Peace for first N
    /// minutes" row holds, which `Game::war_allowed@00594670` reads as
    /// `rush_rules.list[RUSH_RULES]` `+0x3c` (`Category.data[0]`) × 900.
    pub rush_minutes: Vec<i32>,
    /// rules.xml's `cannontimes` category rows' `DATA` in file order
    /// (`0 1 2 4 8` shipped): the uses `Leader::init@006e3930` seeds every
    /// leader's `cannon_time` with, indexed by `CANNON_TIMES`
    /// (`docs/LEADERS.md` §16.2).
    pub cannon_times: Vec<i32>,
    /// The opening scripts under `ai/scripts/`, `(file name, text)`:
    /// `economic.bhs`, `defensive.bhs` and the library they include
    /// (`docs/AI.md` §3). Empty when loaded from tables alone.
    pub scripts: Vec<(String, String)>,
    /// The gaia types' animation lengths, `(TypeIndex, variant, slot) →
    /// frames`, read from `unit_graphics.xml`, `anim_graphics.xml` and the
    /// `.bha` files they name (`crate::artdata`). Empty when loaded from
    /// tables alone; it is the only art the loader reads, and the only
    /// place a length exists for a unit no dump has ever printed.
    pub gaia_lengths: crate::artdata::GaiaLengths,
    /// The gaia types' shipped variant for each requested one
    /// (`crate::artdata::GaiaVariants`, item 4208): which piece
    /// `get_unit_gpiece`'s gaia arm hands a figure. Empty when loaded
    /// from tables alone.
    pub gaia_variants: crate::artdata::GaiaVariants,
    /// Every player unit graphic piece's `slot → frames`, read from the
    /// same three files (`crate::artdata::piece_lengths`). Empty when
    /// loaded from tables alone. Where a dump and this table both name a
    /// `(piece, slot)` they agree — `the_install_s_piece_lengths_match_
    /// the_dumps` — and where only this one does, it is the difference
    /// between an idle variant with its own length and one silently
    /// played as the default (`docs/ANIM.md` §3.2).
    pub piece_lengths: crate::artdata::PieceLengths,
    /// The `TypeIndex`es whose gender piece the original names `-PACKED`
    /// rather than `-FEMALE` (item 4461):
    /// `GraphicPieces::unit_node_from_gpiece@00901c30:229`–`241` builds
    /// `-PACKED` for a type whose `role & 0x10000` (`ROLE_MILITARY`) is
    /// set, a merchant (`TypeData::is_merchant@0042dbd0`: `MERCHANT`,
    /// `MERCHANTDUTCH`, `FURTRAPPER`) or one that `is(FISHERMEN)`, and
    /// `-FEMALE` for every other. The piece readers take it, so a
    /// military type's `-FEMALE` entry — the shipped Assault Marines' — is
    /// no piece of its (`crate::artdata`'s `entry_pieces`).
    pub gender_packed: std::collections::BTreeSet<i32>,
    /// The pieces whose `<UNIT>` names a skeleton — a death object's
    /// corpse fade (`crate::artdata::piece_skeletons`, `docs/GOLDEN.md`
    /// §127).
    pub piece_skeletons: std::collections::BTreeMap<i32, i32>,
    /// Each unit piece's scorched body, `RData::unit_data +0x24`
    /// (`crate::artdata::piece_scorches`, item 4747).
    pub piece_scorches: std::collections::BTreeMap<i32, i32>,
    /// Graphic pieces retained in a casualty sprite, keyed by ammo piece number.
    pub casualty_attachments: std::collections::BTreeSet<i32>,
    /// Every unit graphic piece's follow offset, `gpiece → (track_dx,
    /// track_dy)`, read from `unit_graphics.xml`'s `trackoffsetx` /
    /// `trackoffsety` / `scale` (`crate::artdata::piece_tracks`). Empty
    /// when loaded from tables alone. It is what tells a crew guy — a
    /// scout's dog, a machine gunner's loader — that it walks its own body
    /// behind its leader rather than standing on it (`docs/MOVEMENT.md`,
    /// "The follower's destination").
    pub piece_tracks: crate::artdata::PieceTracks,
    /// Every unit graphic piece's arrow-release frames, `gpiece → (attack
    /// slot → frames)`, read from `unit_graphics.xml`'s `<RELEASEEVENT>`
    /// (`crate::artdata::piece_releases`). Empty when loaded from tables
    /// alone. **Gameplay data, not art**: it is when the original's own
    /// simulation brings an arrow into existence, and a unit that does not
    /// reach one of these frames does not shoot (`docs/COMBAT.md` §9.0).
    pub piece_releases: crate::artdata::PieceReleases,
    /// The Carrier's `<PLANERELEASE>` rows (`crate::artdata::plane_releases`,
    /// item 5515).
    pub plane_releases: crate::artdata::PlaneReleases,
    /// The unit types that aim a pivot rather than turn to shoot,
    /// `TypeIndex → (node → (minangle, maxangle))`, from
    /// `unit_graphics.xml`'s `<RESTRICTION>` rows
    /// (`crate::artdata::pivot_restrictions`, `docs/COMBAT.md` §52).
    /// Gameplay data for the same reason the releases are: it decides
    /// whether `Unit::fight` turns the unit.
    pub pivot_restrictions: crate::artdata::PivotRestrictions,
    /// `TypeIndex → fire_proj` for the types naming an `<INSTANTHIT ammo>`
    /// (`crate::artdata::instant_hits`, item 4175): the piece a missile's
    /// round carries.
    pub instant_hits: std::collections::BTreeMap<i32, i32>,
    /// `effects_graphics.xml`'s sixteen `<MOUNTAIN>` templates, each one's
    /// tiles and solid cells as `MountainRange::init` derives them from its
    /// `TEMPLATE_TEX` (`crate::mountains`). Indexed as the dump's
    /// `mountain_types` is. Empty when loaded from tables alone.
    pub mountain_templates: Vec<sim::economy::gather::MountainTemplate>,
    /// The install these tables came from, which a Southwest Mesa game's
    /// setup reads the style's files through to run the generator's chain to
    /// `Cliffs::init` (`crate::mapgen::mesa`, item 3943). `None` when loaded
    /// from tables alone.
    pub install_root: Option<std::path::PathBuf>,
    /// `craftrules.xml`'s 55 `CRAFT` records in file order — `TypeIndex`
    /// `0x275..=0x2ab`, the `SpellTypeData` table `Unit::do_cast` and
    /// `SpellTypeData::get_job_time` read (`docs/ORDERS.md` §6.9). Empty
    /// when the file is absent.
    pub spells: Vec<sim::orders::SpellType>,
}

impl Loaded {
    /// The original's `TypeIndex` of a tree entry.
    pub fn type_index(&self, id: TypeId) -> i32 {
        let g = self.good_tree.len();
        let u = g + self.unit_tree.len();
        let b = u + self.build_tree.len();
        let id32 = id as i32;
        if id < g {
            id32
        } else if id < u {
            BASE_UNITTYPES + (id32 - g as i32)
        } else if id < b {
            BASE_BUILDTYPES + (id32 - u as i32)
        } else {
            BASE_TECHTYPES + (id32 - b as i32)
        }
    }

    /// The unit record a `TypeIndex` names, if it is a unit.
    pub fn unit_of_type_index(&self, t: i32) -> Option<usize> {
        let i = t - BASE_UNITTYPES;
        (0..self.unit_types.len() as i32)
            .contains(&i)
            .then_some(i as usize)
    }

    /// The building record a `TypeIndex` names, if it is a building.
    pub fn build_of_type_index(&self, t: i32) -> Option<usize> {
        let i = t - BASE_BUILDTYPES;
        (0..self.build_types.len() as i32)
            .contains(&i)
            .then_some(i as usize)
    }

    /// A unit record by name, case-insensitively, first match — the
    /// `TYPENAME` the keys use first, then the `NAME` the interface shows.
    pub fn unit_named(&self, name: &str) -> Option<usize> {
        find_name(&self.unit_type_names, name).or_else(|| find_name(&self.unit_names, name))
    }

    /// A building record by name, the same way.
    pub fn build_named(&self, name: &str) -> Option<usize> {
        find_name(&self.build_type_names, name).or_else(|| find_name(&self.build_names, name))
    }

    /// A tech record by name.
    pub fn tech_named(&self, name: &str) -> Option<usize> {
        find_name(&self.tech_names, name)
    }

    /// Installs the tree, the types and the table into a fresh simulation.
    ///
    /// The order matters: the tree first, because `Sim::add_unit_type` reads
    /// each type's tree bit to seed its researched flag; then the combat
    /// table, already sized to the full type space so `add_unit_type` and
    /// `add_build_type` never repeatedly rebuild it; then the types.
    pub fn install_into(&self, sim: &mut sim::Sim) {
        sim.setup().set_tech_tree(self.tree.clone());
        sim.combat.table = self.table.clone();
        for ty in &self.unit_types {
            sim.setup().add_unit_type(ty.clone());
        }
        for ty in &self.build_types {
            sim.setup().add_build_type(ty.clone());
        }
        sim.economy.good_types.clone_from(&self.good_types);
    }

    /// A simulation with the loaded data and `players` players, each holding
    /// the starting position.
    pub fn sim(&self, tuning: Tuning, world: sim::World, players: usize) -> sim::Sim {
        let mut s = sim::Sim::new(tuning, world, players);
        self.install_into(&mut s);
        for who in 0..players {
            s.start_techs(who as sim::Player);
        }
        s
    }
}

/// Each building name that has an [`Ident`] of its own, compared to the
/// letter; every other building is `Ident::Other`.
const IDENTS: [(&str, Ident); 31] = [
    ("Small City", Ident::Village),
    ("Large City", Ident::Town),
    ("Major City", Ident::Metropolis),
    ("Forbidden City", Ident::ForbiddenCity),
    ("Farm", Ident::Farm),
    ("Woodcutter's Camp", Ident::Woodcutter),
    ("Mine", Ident::Mine),
    ("University", Ident::University),
    ("Oil Well", Ident::OilWell),
    ("Oil Platform", Ident::OilPlatform),
    ("Granary", Ident::Granary),
    ("Lumber Mill", Ident::Lumbermill),
    ("Smelter", Ident::Smelter),
    ("Refinery", Ident::Refinery),
    ("Library", Ident::Library),
    ("Market", Ident::Market),
    ("Temple", Ident::Temple),
    ("Senate", Ident::Senate),
    ("Tower", Ident::Tower),
    ("Fort", Ident::Fort),
    ("Lookout", Ident::Lookout),
    ("Barracks", Ident::Barracks),
    ("Stable", Ident::Stable),
    ("Auto Plant", Ident::AutoPlant),
    ("Siege Factory", Ident::SiegeFactory),
    ("Factory", Ident::Factory),
    ("Dock", Ident::Dock),
    ("Airbase", Ident::Airbase),
    ("Missile Silo", Ident::MissileSilo),
    ("Air Defense Gun", Ident::AirDefense),
    ("Red Fort", Ident::RedFort),
];

fn find_name(names: &[String], name: &str) -> Option<usize> {
    let want = name.trim();
    names.iter().position(|n| n.eq_ignore_ascii_case(want))
}

/// **The name group.** `Types::init@00669cc0` loads the unit table in *five*
/// passes and does not always hand a record its own XML element: it keeps the
/// index of the last record whose `NAME` differed from the running one, and on
/// passes 2, 3 and 4 a record whose `NAME` equals that one's is initialised
/// **from the leader's element**. Passes 0 and 1 — `NAME`, `GRAPH`,
/// `TYPENAME`; `WHERE`, `FROM`, `JUMP`, `TRIBE_MASK`, `GRAFT` — always use the
/// record's own.
///
/// So a run of consecutive records sharing a `NAME` — the nation art variants
/// — shares every other column with the first of the run, and four shipped
/// rows differ from what their own element says: the German General's `FLAGS`
/// (`lmhc`, loaded as `lmhcb`), Riflemen's `ARMOR` (1, loaded as 3), the
/// Anti-tank Rifle's and the Bazooka's `LOS` (12/14, loaded as 11/13) and the
/// Howitzer's `SPLASH_PERCENT` (33, loaded as 25). All four are confirmed
/// against the program's own type dump — reading each record's own column
/// gives 1, 1, 2 and 1 disagreements, and reading the leader's gives none
/// (`docs/DATALAYER.md`).
///
/// Returns each record's leader index. The building and technology tables get
/// two passes with no such comparison, so this applies to units alone.
pub(crate) fn name_group_leaders(names: &[String]) -> Vec<usize> {
    let mut leader: Vec<usize> = (0..names.len()).collect();
    let mut cur = 0;
    for i in 1..names.len() {
        if names[i] == names[cur] {
            leader[i] = leader[cur];
        } else {
            leader[i] = i;
            cur = i;
        }
    }
    leader
}

/// One named grid of `masks.txt` — the per-tile blocking templates
/// `BuildType::init_build_mask@006310b0` reads into `BuildType::mask`.
///
/// `x × y` bytes, row-major by `y`, exactly as
/// `BuildType::mask_me@006312a0` indexes them (`mask[y × x_size + x]`).
/// A byte of 1 is a `World::set_blocked_at(…, 1)`; anything else clears the
/// tile's `0x4000`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileMask {
    pub x: i32,
    pub y: i32,
    pub cells: Vec<u8>,
}

/// Parses `masks.txt` — the file at the install's **root**, not under
/// `Data/`. Sections open with `#<name>`; `;` starts a comment; the two
/// numbers after the name are `x, y` and the next `x × y` items are the
/// grid, comma- or whitespace-separated. Several sections carry a **second**
/// grid after a blank line, which the original never reads: `init_build_mask`
/// takes exactly `x × y` items and stops. Non-numeric items (the `doobers`
/// grids spell `up, right, left, down`) come back 0, as `String::convert_int`
/// leaves them.
pub fn parse_masks_txt(text: &str) -> Vec<(String, TileMask)> {
    let mut out: Vec<(String, TileMask)> = Vec::new();
    let mut name: Option<String> = None;
    let mut items: Vec<&str> = Vec::new();
    let mut flush = |name: &mut Option<String>, items: &mut Vec<&str>| {
        let Some(n) = name.take() else {
            items.clear();
            return;
        };
        let num = |s: &&str| s.trim().parse::<i32>().unwrap_or(0);
        let x = items.first().map_or(0, num);
        let y = items.get(1).map_or(0, num);
        let want = (x.max(0) as usize) * (y.max(0) as usize);
        if x > 0 && y > 0 && items.len() >= want + 2 {
            let cells = items[2..want + 2]
                .iter()
                .map(|s| u8::try_from(s.trim().parse::<i32>().unwrap_or(0)).unwrap_or(0))
                .collect();
            out.push((n, TileMask { x, y, cells }));
        }
        items.clear();
    };
    for line in text.lines() {
        let l = line.split(';').next().unwrap_or("").trim();
        if let Some(rest) = l.strip_prefix('#') {
            flush(&mut name, &mut items);
            name = Some(rest.trim().to_string());
            continue;
        }
        if name.is_some() {
            items.extend(l.split(',').map(str::trim).filter(|s| !s.is_empty()));
        }
    }
    flush(&mut name, &mut items);
    out
}

/// Each building graphic's blocking-template name, from
/// `Data/building_graphics.xml`: the `mask=` attribute of every `BUILD`
/// element, keyed by the `GRAPH` its `name` starts with
/// (`WOODCUTTER-DEFAULT-AGE0` → `WOODCUTTER`), plus the `FARM` element,
/// which is written as its own tag with the attribute on a nested `AGE0`.
///
/// No shipped graphic gives two masks to one `GRAPH`, so the age and the
/// nation drop out and the map is a function of the rules row's `GRAPH`
/// alone (checked in `graphic_masks_are_one_per_graph`).
pub fn parse_graphic_masks(doc: &roxmltree::Document<'_>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut push = |graph: &str, mask: &str| {
        if graph.is_empty() || mask.is_empty() {
            return;
        }
        if !out.iter().any(|(g, _)| g == graph) {
            out.push((graph.to_string(), mask.to_string()));
        }
    };
    for n in doc.descendants().filter(roxmltree::Node::is_element) {
        let Some(mask) = n.attribute("mask") else {
            continue;
        };
        let graph = match n.attribute("name") {
            // `<BUILD name="GRAPH-TRIBE-AGEn">`.
            Some(name) => name.split('-').next().unwrap_or("").to_string(),
            // `<FARM …><DEFAULT><AGE0 mask="…"/>`: the graphic's own tag.
            None => n
                .ancestors()
                .find(|a| {
                    a.is_element() && !matches!(a.tag_name().name(), "DEFAULT" | "AGE0" | "ROOT")
                })
                .map_or(String::new(), |a| a.tag_name().name().to_string()),
        };
        push(&graph, mask);
    }
    out
}

/// Reads every table of an install and loads them.
///
/// In this crate's tests (and dependent crates' tests with the
/// `test-load-memo` dev feature) the canonical install's load is read once a
/// process and cloned after ([`memo`], item 4216): a group of one game's
/// tests runs in one process, and each of them asked for the same tables.
pub fn load(install: &Install) -> Result<Loaded, crate::Error> {
    #[cfg(any(test, feature = "test-load-memo"))]
    if let Some(kept) = memo::get(install) {
        return Ok(kept);
    }
    let loaded = read_install(install)?;
    #[cfg(any(test, feature = "test-load-memo"))]
    memo::keep(install, &loaded);
    Ok(loaded)
}

/// Whether test-only memoisation is active and serves `root` (the canonical
/// install, unless `RON_LOAD_MEMO=off`).
#[cfg(any(test, feature = "test-load-memo"))]
pub fn memo_serves(root: &std::path::Path) -> bool {
    memo::serves(root)
}

/// Canonical key for a path served by [`memo_serves`], normalising relative
/// spellings (such as `crates/client/../../game` vs `crates/rondata/../../game`).
#[cfg(any(test, feature = "test-load-memo"))]
pub fn memo_canonical(root: &std::path::Path) -> std::path::PathBuf {
    memo::canonical(root)
}

/// **The test install's load, once a process** (item 4216). The load is a
/// function of the install's files and nothing else, it takes a third of
/// a second, and 411 call sites in this crate's tests make it; one
/// process a test, each paid it once, and a group of 28 tests of one game
/// paid it 28 times in one process. The first load of the canonical
/// install is kept and every later one is a clone of it.
///
/// Only that root is served: it is the user's install, which nothing in
/// this repository writes, so within one process its files are the files
/// the first load read. An install a test authors under another path is
/// read every time. `RON_LOAD_MEMO=off` reads every time.
#[cfg(any(test, feature = "test-load-memo"))]
mod memo {
    use super::Loaded;
    use crate::Install;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    static KEPT: Mutex<Option<(PathBuf, Loaded)>> = Mutex::new(None);

    fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| match std::env::var("RON_LOAD_MEMO").as_deref() {
            Ok("on") | Err(std::env::VarError::NotPresent) => true,
            Ok("off") => false,
            other => panic!("RON_LOAD_MEMO must be on or off, not {other:?}"),
        })
    }

    pub(super) fn canonical(path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn canonical_install_root() -> Option<PathBuf> {
        let raw = if let Ok(r) = std::env::var("RON_INSTALL") {
            Some(PathBuf::from(r))
        } else {
            let here = env!("CARGO_MANIFEST_DIR");
            [
                PathBuf::from(format!("{here}/../../game")),
                PathBuf::from(format!("{here}/../../../../../game")),
            ]
            .into_iter()
            .find(|g| g.join("riseofnations.exe").is_file())
        }?;
        Some(canonical(&raw))
    }

    /// Whether loads of `root` are served from the kept one.
    pub(super) fn serves(root: &Path) -> bool {
        on() && canonical_install_root().is_some_and(|canon| canon == canonical(root))
    }

    pub(super) fn get(install: &Install) -> Option<Loaded> {
        if !serves(install.root()) {
            return None;
        }
        let key = canonical(install.root());
        let kept = KEPT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        kept.as_ref()
            .filter(|(root, _)| *root == key)
            .map(|(_, loaded)| loaded.clone())
    }

    pub(super) fn keep(install: &Install, loaded: &Loaded) {
        if serves(install.root()) {
            *KEPT
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((canonical(install.root()), loaded.clone()));
        }
    }

    #[test]
    fn a_kept_load_is_the_load_a_fresh_read_builds() {
        let Some(install) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        assert!(serves(install.root()));
        assert!(serves(&install.root().join(".")));
        // Only the canonical root: a test's own install is read every time.
        assert!(!serves(&install.root().join("data")));
        assert!(!serves(Path::new("/nowhere")));
        let first = super::load(&install).unwrap();
        let again = super::load(&install).unwrap();
        let dotted = super::load(&Install::new(install.root().join("."))).unwrap();
        assert!(
            KEPT.lock().unwrap().is_some(),
            "the second load was served from the first"
        );
        let fresh = super::read_install(&install).unwrap();
        let fresh = format!("{fresh:?}");
        assert!(fresh.len() > 100_000, "the comparison reads a whole load");
        assert!(format!("{first:?}") == fresh, "the first load is a read");
        assert!(
            format!("{again:?}") == fresh,
            "a kept load differs from a fresh read"
        );
        assert!(
            format!("{dotted:?}") == fresh,
            "a canonical-alias load differs from a fresh read"
        );
    }
}

fn read_install(install: &Install) -> Result<Loaded, crate::Error> {
    let rules = install.rules()?;
    let units = install.units()?;
    let buildings = install.buildings()?;
    let techs = install.techs()?;
    let goods = install.resources()?;
    let balance = install.balance()?;
    let crafts = install.crafts().ok();
    let mut loaded = load_tables(
        &rules,
        &units,
        &buildings,
        &techs,
        &goods,
        Some(&balance),
        crafts.as_ref(),
    );
    // The per-tile blocking templates. Two files outside the rules tables —
    // `masks.txt` at the root and the graphics table's `mask=` — decide
    // which of a footprint's tiles take `0x4000`, and nothing in
    // `buildingrules.xml` does. Neither is required: without them every
    // type falls back on `BuildType::blocks`'s flat/non-flat line.
    let masks = crate::read(&install.root().join("masks.txt"))
        .map(|t| parse_masks_txt(&t))
        .unwrap_or_default();
    let gpath = install.data("building_graphics.xml");
    let gtext = crate::read(&gpath).unwrap_or_default();
    let graphics = crate::parse(&gpath, &gtext)
        .map(|d| parse_graphic_masks(&d))
        .unwrap_or_default();
    for (i, r) in buildings.records.iter().enumerate() {
        let Some(graph) = r.text("GRAPH").map(str::trim) else {
            continue;
        };
        let Some((_, name)) = graphics.iter().find(|(g, _)| g == graph) else {
            continue;
        };
        let Some((_, m)) = masks.iter().find(|(n, _)| n == name) else {
            loaded
                .warnings
                .push(format!("{graph}: masks.txt has no {name:?}"));
            continue;
        };
        let b = &mut loaded.build_types[i];
        if m.x != b.x_size || m.y != b.y_size {
            loaded.warnings.push(format!(
                "{graph}: mask {name:?} is {}×{}, the row is {}×{}",
                m.x, m.y, b.x_size, b.y_size
            ));
            continue;
        }
        b.block_mask.clone_from(&m.cells);
    }
    // The nations' names and art styles, from the per-nation files
    // rules.xml points at.
    let defs = install.tribe_defs(&rules)?;
    for (tribe, def) in loaded.tree.tribes.iter_mut().zip(defs) {
        tribe.name = def.name;
        tribe.unit_continent = def.unit_continent;
        tribe.build_continent = def.build_continent;
        tribe.cities = def.cities;
    }
    // The gaia types' animation lengths, straight from the install's own
    // graphics tables and the `.bha` files they name. It is the only art
    // the loader reads, and the only source there is for a unit no dump
    // has ever printed — gaia's bird (`crate::artdata`).
    (loaded.gaia_lengths, loaded.gaia_variants) = crate::artdata::gaia_tables(install);
    // And every player unit's, keyed by the graphic piece
    // `GraphicPieces::get_unit_gpiece` hands out — the `GRAPH` column of
    // each record placed by `init_piece_ranges`' arithmetic.
    let graphs: Vec<String> = units
        .records
        .iter()
        .map(|r| r.text("GRAPH").unwrap_or_default().trim().to_string())
        .collect();
    loaded.piece_lengths = crate::artdata::piece_lengths(install, &graphs, &loaded.gender_packed);
    loaded.casualty_attachments = crate::artdata::casualty_attachments(install);
    loaded.piece_skeletons =
        crate::artdata::piece_skeletons(install, &graphs, &loaded.gender_packed);
    loaded.piece_scorches = crate::artdata::piece_scorches(install, &graphs, &loaded.gender_packed);
    loaded.piece_tracks = crate::artdata::piece_tracks(install, &graphs, &loaded.gender_packed);
    loaded.piece_releases = crate::artdata::piece_releases(install, &graphs, &loaded.gender_packed);
    loaded.plane_releases = crate::artdata::plane_releases(install, &graphs, &loaded.gender_packed);
    loaded.pivot_restrictions = crate::artdata::pivot_restrictions(install, &graphs);
    loaded.instant_hits = crate::artdata::instant_hits(install, &graphs);
    // An anti-air building's packet: the three `verify_load` draws as a
    // unit take their `<UNIT>`'s slots and releases (`crate::artdata::
    // wall_packets`, `docs/COMBAT.md` §84.2).
    let build_graphs: Vec<String> = buildings
        .records
        .iter()
        .map(|r| r.text("GRAPH").unwrap_or_default().trim().to_string())
        .collect();
    let packets = crate::artdata::wall_packets(install, &build_graphs);
    for (i, graph) in build_graphs.iter().enumerate() {
        let t = BASE_BUILDTYPES + i as i32;
        if !matches!(t, sim::air::AIRDEFENSE | sim::air::RADAR | sim::air::SAM) {
            continue;
        }
        let (Some(&id), Some((wind, swing, releases))) =
            (loaded.build_tree.get(i), packets.get(graph))
        else {
            continue;
        };
        if let Some(c) = loaded.tree.types[id].wall_cycle.as_mut() {
            c.wind = *wind as i32;
            c.swing = *swing as i32;
            c.releases.clone_from(releases);
        }
    }
    // The mountain templates: the placed ranges' tiles and solid cells,
    // which a mine's reach and its gather list are measured on.
    loaded.mountain_templates = crate::mountains::templates(install);
    loaded.install_root = Some(install.root().to_path_buf());
    // The opening scripts — `Leaders::prod_script_path` is `.\ai\scripts\`.
    // A missing file is not an error: a game without scripts is a game whose
    // AI skips to step 2, which is what the original does when
    // `Compiler::compile` fails.
    for name in ["economic.bhs", "defensive.bhs", "aibestbuildlibrary.bhs"] {
        let path = install.root().join("ai").join("scripts").join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            loaded.scripts.push((name.to_string(), text));
        }
    }
    Ok(loaded)
}

/// Loads already-read tables. `balance` may be absent, in which case the
/// combat table is the hardcoded chain alone; `crafts` may be absent, in
/// which case no type is a caster and no building is a craft's home (the two
/// bits `craftrules.xml` seeds — `docs/DATALAYER.md`).
pub fn load_tables(
    rules: &Rules,
    units: &Table,
    buildings: &Table,
    techs: &Table,
    goods: &Table,
    balance: Option<&crate::balance::BalanceXml>,
    crafts: Option<&Table>,
) -> Loaded {
    let mut warnings = Vec::new();
    let name_of = |r: &Record| r.text("NAME").unwrap_or("").trim().to_string();
    let unit_names: Vec<String> = units.records.iter().map(name_of).collect();
    let build_names: Vec<String> = buildings.records.iter().map(name_of).collect();
    let tech_names: Vec<String> = techs.records.iter().map(name_of).collect();
    let good_names: Vec<String> = goods.records.iter().map(name_of).collect();
    let type_name_of = |r: &Record| {
        let t = r.text("TYPENAME").unwrap_or("").trim();
        if t.is_empty() {
            name_of(r)
        } else {
            t.to_string()
        }
    };
    let unit_type_names: Vec<String> = units.records.iter().map(type_name_of).collect();
    let build_type_names: Vec<String> = buildings.records.iter().map(type_name_of).collect();
    let unit_where: Vec<i32> = units
        .records
        .iter()
        .map(|r| build_key(&build_type_names, r.text("WHERE").unwrap_or("")).unwrap_or(-1))
        .collect();

    // ---- tree ids ----
    let g = good_names.len();
    let good_tree: Vec<TypeId> = (0..g).collect();
    let unit_tree: Vec<TypeId> = (0..unit_names.len()).map(|i| g + i).collect();
    let u = g + unit_names.len();
    let build_tree: Vec<TypeId> = (0..build_names.len()).map(|i| u + i).collect();
    let b = u + build_names.len();
    let tech_tree: Vec<TypeId> = (0..tech_names.len()).map(|i| b + i).collect();

    // ---- the columns every record shares, read once ----
    // `rules.xml`'s `<CATEGORIES id="unit_cats">`, by `key`: the nine unit
    // categories `UnitType::init` resolves `CAT` against.
    let unit_cats: Vec<String> = rules
        .categories
        .iter()
        .find(|(id, _)| id == "unit_cats")
        .map(|(_, t)| {
            t.records
                .iter()
                .map(|r| {
                    r.attrs
                        .iter()
                        .find(|(k, _)| k == "key")
                        .map(|(_, v)| v.trim().to_string())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    // The name groups: a unit record whose `NAME` repeats the previous one's
    // takes every pass-2 column from the first of the run.
    let unit_leader = name_group_leaders(&unit_names);
    let unit_cols: Vec<UnitCols> = units
        .records
        .iter()
        .enumerate()
        .map(|(i, r)| {
            UnitCols::read(
                i,
                r,
                &units.records[unit_leader[i]],
                &unit_type_names,
                &build_type_names,
                &unit_cats,
                &mut warnings,
            )
        })
        .collect();
    let build_cols: Vec<BuildCols> = buildings
        .records
        .iter()
        .enumerate()
        .map(|(i, r)| BuildCols::read(i, r, &build_type_names, &mut warnings))
        .collect();

    // ---- lineage, as `ObjectTypeData::is(x, 0)`: self, `from` chain, graft ----
    let unit_from: Vec<Option<usize>> = unit_cols.iter().map(|c| c.from).collect();
    let unit_graft: Vec<Option<usize>> = unit_cols.iter().map(|c| c.graft).collect();
    let build_from: Vec<Option<usize>> = build_cols.iter().map(|c| c.from).collect();
    let unit_is = |t: usize, root: usize| is_lineage(t, root, &unit_from, &unit_graft);
    let build_is = |t: usize, root: usize| is_lineage(t, root, &build_from, &[]);
    let uname = |n: &str| find_name(&unit_type_names, n).or_else(|| find_name(&unit_names, n));
    let bname = |n: &str| find_name(&build_type_names, n).or_else(|| find_name(&build_names, n));
    // **A name this file writes, asked of a table, is never a silent miss**
    // (the pass of 2026-12-24): `Mechanized Infantry`, `Global Government`
    // and `ICBM` each resolved to nothing for months. A literal goes through
    // one of the `asked_*` closures, `ident_of` or `build_called`, which
    // leave a line in [`Loaded::warnings`]; `uname`, `bname` and `find_name`
    // are for a name read from the file, whose reader decides what a miss
    // is, and `no_literal_is_looked_up_in_silence` holds the split.
    let missed = std::cell::RefCell::new(Vec::<String>::new());
    let miss = |line: String| {
        let mut missed = missed.borrow_mut();
        if !missed.contains(&line) {
            missed.push(line);
        }
    };
    let asked = |table: &str, n: &str, found: Option<usize>| {
        if found.is_none() {
            miss(format!("asked: no {table} named {n:?}"));
        }
        found
    };
    let asked_unit = |n: &str| asked("unit", n, uname(n));
    let asked_build = |n: &str| asked("building", n, bname(n));
    let asked_good = |n: &str| asked("good", n, find_name(&good_names, n));
    let asked_tech = |n: &str| asked("tech", n, find_name(&tech_names, n));
    let is_named_unit = |t: usize, n: &str| asked_unit(n).is_some_and(|r| unit_is(t, r));
    // The named lineages the mechanics test.
    let citizen = |t: usize| t < 4; // PEASANTS, PEASANTSKOREAN, SCHOLARS, SCHOLARSKOREAN by id
    let scholar = |t: usize| t == 2 || t == 3;
    let trader = |t: usize| t == 11 || t == 12 || t == 350; // MERCHANT, MERCHANTDUTCH, FURTRAPPER
    let militia = |t: usize| is_named_unit(t, "Militia");
    let caravan = |t: usize| is_named_unit(t, "Caravan") || is_named_unit(t, "Merchant Fleet");
    let scout = |t: usize| is_named_unit(t, "Scout");
    let spy = |t: usize| is_named_unit(t, "Spy");
    let supply = |t: usize| is_named_unit(t, "Supply Wagon") || t == 302 || t == 304 || t == 306;
    let hero = |t: usize| unit_cols[t].obj_masks & 0x0400_0000 != 0;
    let barracks = asked_build("Barracks");
    let stable = asked_build("Stable");
    let factory = asked_build("Factory");

    // ---- the derived type words: `role`, `unit_flags2` ----
    //
    // `docs/DATALAYER.md`, "The derived words no column carries". The roots
    // are `TypeIndex − 0x32` **by id**, as the original writes them: a display
    // name is not a reliable key here (`THECITIZEN` is *The Comrade*, the same
    // trap `docs/COMBAT.md` §15.2 caught four times).
    const SCOUT: usize = sim::ids::ty::SCOUT - 0x32;
    const HOPLITES: usize = sim::ids::ty::HOPLITES - 0x32;
    const BARK: usize = sim::ids::ty::BARK - 0x32;
    const TRIREME: usize = sim::ids::ty::TRIREME - 0x32;
    const CATAPULT: usize = sim::ids::ty::CATAPULT - 0x32;
    const FLAMINGARROW: usize = 0x117 - 0x32;
    const KATYUSHA: usize = 0x116 - 0x32;
    const MACHINEGUN: usize = 0x7b - 0x32;
    const FLAMETHROWER: usize = 0x83 - 0x32;
    const FISHERMEN: usize = sim::ids::ty::FISHERMEN - 0x32;
    const MERCHANT: usize = sim::ids::ty::MERCHANTS[0] - 0x32;
    const MERCHANTDUTCH: usize = sim::ids::ty::MERCHANTS[1] - 0x32;
    const FURTRAPPER: usize = sim::ids::ty::MERCHANTS[2] - 0x32;
    const SUPPLYWAGON: usize = sim::ids::ty::SUPPLYWAGON - 0x32;
    const GOV_HEROES: usize = 0x160 - 0x32;
    const THEMONARCH: usize = 0x162 - 0x32;
    const THECITIZEN: usize = 0x164 - 0x32;
    const GENERAL: usize = sim::ids::ty::GENERAL - 0x32;
    const CARA: usize = sim::ids::ty::CARAVAN - 0x32;
    const MERCHANTFLEET: usize = sim::ids::ty::MERCHANTFLEET - 0x32;
    const TRANSPORTBARGE: usize = sim::ids::ty::TRANSPORTBARGE - 0x32;
    /// `BASE_GAIATYPES − BASE_UNITTYPES`: the first of the twelve animals.
    const GAIA: usize = 0x192 - 0x32;
    /// The Archers line's root, and the anti-air one's — the two lineages
    /// `ObjectData::train_time`'s British block tests beside the sea
    /// domain (`docs/PRODUCTION.md`, "The tail").
    const BOWMEN: usize = sim::ids::ty::BOWMEN - 0x32;
    const ANTIAIRCRAFTGUN: usize = 0x119 - 0x32;
    /// The lineages `UnitType::fill_relative_values@0061be50` tests
    /// (`sim::ai::relative_value`).
    const BOMBARDSHIP: usize = 0x15a - 0x32;
    const FIRERAFT: usize = sim::ids::ty::FIRERAFT - 0x32;
    const CAMEL: usize = 0xd5 - 0x32;

    let mut cols: Vec<ai_load::UnitCols> = Vec::with_capacity(unit_cols.len());
    for (i, c) in unit_cols.iter().enumerate() {
        let (f2, uf_extra) = ai_load::flags2(&ai_load::Flags2Facts {
            machinegun: unit_is(i, MACHINEGUN),
            flamethrower: unit_is(i, FLAMETHROWER),
            packs_lineage: unit_is(i, CATAPULT)
                || unit_is(i, FLAMINGARROW)
                || unit_is(i, FISHERMEN)
                || unit_is(i, KATYUSHA),
            trader_id: i == MERCHANT || i == MERCHANTDUTCH || i == FURTRAPPER,
            supply_or_hero: unit_is(i, SUPPLYWAGON)
                || unit_is(i, GOV_HEROES)
                || unit_is(i, THEMONARCH)
                || unit_is(i, THECITIZEN),
            general: unit_is(i, GENERAL),
            caravan: unit_is(i, CARA) || unit_is(i, MERCHANTFLEET),
            scout: unit_is(i, SCOUT),
            transport: unit_is(i, TRANSPORTBARGE) || unit_is(i, MERCHANTFLEET),
        });
        let unit_flags = c.flags | uf_extra;
        cols.push(ai_load::UnitCols {
            unit_flags,
            unit_flags2: f2,
            cat: c.cat,
            carry: c.carry,
            research_premium_cost: c.research_premium_cost,
            role: ai_load::determine_roles(&ai_load::RoleFacts {
                citizen_id: i < 4,
                domain: c.domain,
                cat: c.cat,
                attack: c.attack,
                max_range: c.max_range,
                carry: c.carry,
                scout: unit_is(i, SCOUT),
                bark: unit_is(i, BARK),
                hoplite: unit_is(i, HOPLITES),
            }),
        });
    }
    // `SpellType::init` seeds the caster bit on each craft's `FROM`/`FROM2`,
    // and `init_spellcasters` walks it down the graft/from chains.
    // The gender piece's tail, by `unit_node_from_gpiece`'s three tests
    // (`Loaded::gender_packed`).
    let gender_packed: std::collections::BTreeSet<i32> = (0..cols.len())
        .filter(|&i| {
            cols[i].is(ai_load::role::ROLE_MILITARY)
                || i == MERCHANT
                || i == MERCHANTDUTCH
                || i == FURTRAPPER
                || unit_is(i, FISHERMEN)
        })
        .map(|i| 0x32 + i as i32)
        .collect();
    let craft_records = crafts.map(|t| t.records.as_slice()).unwrap_or_default();
    // …and the record itself, which `Unit::do_cast` reads: the cast time
    // and the targeting letters (`docs/ORDERS.md` §6.9). The rows land in
    // file order, which is `TypeIndex` `0x275` upward.
    let spells: Vec<sim::orders::SpellType> = craft_records
        .iter()
        .map(|r| sim::orders::SpellType {
            job_time: int(r, "JOB_TIME")
                .and_then(|n| i16::try_from(n).ok())
                .unwrap_or(0),
            flags: craft_flags(r.text("FLAGS").unwrap_or("")),
            // `SpellType::init` keeps the range in internal units, a tile
            // being 192 (run246's `get_range` of 960 is the Informer's 10
            // tiles halved on a building).
            range: int(r, "SPELL_RANGE").unwrap_or(0) * 192,
            mana: int(r, "MANA").unwrap_or(0),
            // Seconds on file, frames in the record (`× 0xf`).
            duration: int(r, "DURATION").unwrap_or(0) * 15,
            duration_upgrade: int(r, "DURATION_UPGRADE").unwrap_or(0) * 15,
            // `COST2`, the cast's price, unscaled as `Type::load_cost`
            // stores it (`docs/LEADERS.md` §7.2, `pay_dow`).
            cost2: cost_slots(r.text("COST2")),
            from: ["FROM", "FROM2"].map(|col| {
                r.text(col)
                    .map(str::trim)
                    .and_then(uname)
                    .map(|u| BASE_UNITTYPES as usize + u)
            }),
        })
        .collect();
    let mut caster_seed = vec![false; unit_cols.len()];
    let mut craft_at: Vec<usize> = Vec::new();
    for r in craft_records {
        for col in ["FROM", "FROM2"] {
            let Some(text) = r.text(col) else { continue };
            let t = text.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("disable") {
                continue;
            }
            if let Some(u) = uname(t) {
                caster_seed[u] = true;
            } else if let Some(b) = bname(t) {
                craft_at.push(b);
            } else {
                warnings.push(format!("craft_key {col}: no type named {t:?}"));
            }
        }
    }
    ai_load::spread_casters(&mut cols, &caster_seed, &unit_graft, &unit_from);

    // ---- the tech tree ----
    let mut tree = TechTree::new();
    tree = tree.with_tuning(&Tuning::RON);
    let tech_key = |text: Option<&str>, warnings: &mut Vec<String>| -> Preq {
        match text.map(str::trim) {
            None | Some("") => Preq::None,
            Some(t) if t.eq_ignore_ascii_case("none") => Preq::None,
            Some(t) if t.eq_ignore_ascii_case("disable") => Preq::Disabled,
            Some(t) => match find_name(&tech_names, t) {
                Some(i) => Preq::Of(tech_tree[i]),
                None => {
                    warnings.push(format!("tech_key: no tech named {t:?}"));
                    Preq::Disabled
                }
            },
        }
    };
    // `GoodType::init`'s two bonus pairs. The column is a resource word or
    // `none`; the number is whole resources per period, which
    // `sim::economy::calc_rare` puts into sixteenths.
    let good_types: Vec<sim::economy::GoodType> = goods
        .records
        .iter()
        .map(|r| {
            let pair = |t: &str, n: &str| {
                (
                    r.text(t).and_then(resource_word),
                    r.text(n)
                        .and_then(|v| v.trim().parse::<i32>().ok())
                        .unwrap_or(0),
                )
            };
            sim::economy::GoodType {
                bonus: [
                    pair("BONUS_TYPE0", "BONUS_NUM0"),
                    pair("BONUS_TYPE1", "BONUS_NUM1"),
                ],
            }
        })
        .collect();
    for (i, r) in goods.records.iter().enumerate() {
        let mut d = TypeDef::good(&good_names[i]);
        d.preq[0] = tech_key(r.text("PREQ0"), &mut warnings);
        d.preq[1] = tech_key(r.text("PREQ1"), &mut warnings);
        d.obs = tech_key(r.text("OBS"), &mut warnings);
        d.tribe_mask = u32::MAX;
        let id = tree.add(d);
        debug_assert_eq!(id, good_tree[i]);
    }
    for (i, r) in units.records.iter().enumerate() {
        let c = &unit_cols[i];
        let traits = UnitTraits {
            free: c.flags & 0x80 != 0,
            jumpable: c.flags & 0x200 != 0,
            unique: c.flags & 0x0100_0000 != 0,
            hero: hero(i),
            patriot: PATRIOTS.contains(&i),
            combat: c.attack != 0,
        };
        let mut d = TypeDef::unit(&unit_names[i], traits);
        // `PREQ0`/`PREQ1` are pass-2 columns, so they come from the name
        // group's leader like the rest ([`name_group_leaders`]); no shipped
        // group disagrees, but the rule is the rule.
        let l = &units.records[unit_leader[i]];
        d.preq[0] = tech_key(l.text("PREQ0"), &mut warnings);
        d.preq[1] = tech_key(l.text("PREQ1"), &mut warnings);
        d.from = c.from.map(|f| unit_tree[f]);
        d.jump = c.jump.map(|j| unit_tree[j]);
        d.graft = c.graft.map(|g| unit_tree[g]);
        d.obs = Preq::Disabled;
        d.where_ = c.where_.map(|w| build_tree[w]);
        d.tribe_mask = mask_bits(r.text("TRIBE_MASK"));
        let id = tree.add(d);
        debug_assert_eq!(id, unit_tree[i]);
    }
    for (i, r) in buildings.records.iter().enumerate() {
        let c = &build_cols[i];
        let mut d = TypeDef::new(
            &build_names[i],
            Kind::Building {
                auto: c.flags & build::flags::UPGRADES != 0,
                wonder: WONDERS.contains(&i),
            },
        );
        d.preq[0] = tech_key(r.text("PREQ0"), &mut warnings);
        d.preq[1] = tech_key(r.text("PREQ1"), &mut warnings);
        d.preq[2] = tech_key(r.text("PREQ2"), &mut warnings);
        d.from = c.from.map(|f| build_tree[f]);
        d.jump = c.jump.map(|j| build_tree[j]);
        d.obs = tech_key(r.text("OBSOLETE"), &mut warnings);
        d.tribe_mask = mask_bits(r.text("TRIBE_MASK"));
        // **An `ANTI_AIR` building other than a Lookout or an Observation
        // Post fires on its `Wall::inc_time` cycle** (item 1112,
        // `docs/COMBAT.md` §84): the rule is the type's, the packet the
        // art's, which [`load`] fills in. From the tables alone the cycle
        // has `get_game_frames`' three-frame answers and no release, so it
        // never fires.
        let t = BASE_BUILDTYPES + i as i32;
        if c.obj_masks & mask::ANTI_AIR != 0
            && t != sim::air::LOOKOUT
            && t != sim::air::OBSERVATIONPOST
        {
            let missing = sim::units::anim::MISSING as i32;
            d.wall_cycle = Some(sim::air::WallCycle {
                wind: missing,
                swing: missing,
                releases: Vec::new(),
                launch: sim::air::WALL_LAUNCH
                    .iter()
                    .filter(|(k, _, _)| *k == t)
                    .map(|&(_, n, l)| (n, l))
                    .collect(),
            });
        }
        let id = tree.add(d);
        debug_assert_eq!(id, build_tree[i]);
    }
    // Each tech's `WHERE` as a *building record*, which is what
    // `TechType::set_research` marks the lineage of.
    let mut tech_cols_where: Vec<Option<usize>> = Vec::with_capacity(techs.records.len());
    let mut tech_show: Vec<[Preq; 2]> = Vec::with_capacity(techs.records.len());
    // `rules.xml`'s `<CATEGORIES id="building_cats">`, by `key` (item 4337).
    let build_cats: Vec<String> = rules
        .categories
        .iter()
        .find(|(id, _)| id == "building_cats")
        .map(|(_, t)| {
            t.records
                .iter()
                .map(|r| {
                    r.attrs
                        .iter()
                        .find(|(k, _)| k == "key")
                        .map(|(_, v)| v.trim().to_string())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    let build_cat: Vec<i32> = buildings
        .records
        .iter()
        // by name: the file's own `CAT`; an unmatched one is −1, as
        // `Categories::find_key` answers.
        .map(|r| find_name(&build_cats, r.text("CAT").unwrap_or("")).map_or(-1, |i| i as i32))
        .collect();
    for (i, r) in techs.records.iter().enumerate() {
        let kind = tech_kind(i);
        let mut d = TypeDef::new(&tech_names[i], kind);
        d.cost = cost_slots(r.text("COST"));
        d.job_time = int(r, "JOB_TIME").unwrap_or(0);
        d.preq[0] = tech_key(r.text("PREQ0"), &mut warnings);
        d.preq[1] = tech_key(r.text("PREQ1"), &mut warnings);
        d.preq[2] = tech_key(r.text("PREQ2"), &mut warnings);
        tech_show.push([
            tech_key(r.text("SHOW0"), &mut warnings),
            tech_key(r.text("SHOW1"), &mut warnings),
        ]);
        d.age = r
            .text("AGE")
            .and_then(Scalar::parse)
            .map_or(-1, Scalar::written_int);
        let where_rec = r.text("WHERE").and_then(|w| {
            let w = w.trim();
            if w.eq_ignore_ascii_case("none") || w.eq_ignore_ascii_case("disable") {
                return None;
            }
            let found = bname(w);
            if found.is_none() {
                warnings.push(format!("build_key: no building named {w:?}"));
            }
            found
        });
        tech_cols_where.push(where_rec);
        d.where_ = where_rec.map(|b| build_tree[b]);
        d.tribe_mask = mask_bits(r.text("TRIBE_MASK"));
        let id = tree.add(d);
        debug_assert_eq!(id, tech_tree[i]);
    }
    // The spell rows `Leader::init`'s spell pass reads (`docs/LEADERS.md`
    // §17): `PREQ0`, `TRIBE_MASK` and `FLAGS`' letter `a`, `TypeIndex`
    // `0x275` upward in file order.
    tree.spells = craft_records
        .iter()
        .map(|r| sim::tech::SpellRow {
            preq: tech_key(r.text("PREQ0"), &mut warnings),
            tribe_mask: mask_bits(r.text("TRIBE_MASK")),
            letter_a: craft_flags(r.text("FLAGS").unwrap_or("")) & 1 != 0,
        })
        .collect();
    // The 24 nations. `Tribe::graft` is `UnitType::init`'s passes 2 and 3
    // over the unit records (`docs/TECH.md` §"The graft table", diffed
    // against run3's `DUMP_ALL`); `barbarian` is false, since the flag has
    // no located source (`docs/TECH.md`, "What is not established").
    // `TechTree::new` seeds one default tribe; the roster replaces it.
    let masks: Vec<u32> = units
        .records
        .iter()
        .map(|r| mask_bits(r.text("TRIBE_MASK")))
        .collect();
    let tables = tribe_grafts(&masks, &unit_graft, rules.tribes.len());
    tree.tribes.clear();
    for table in tables {
        let mut graft = vec![None; g + unit_names.len()];
        for (r, x) in table.into_iter().enumerate() {
            if x != r {
                graft[unit_tree[r]] = Some(unit_tree[x]);
            }
        }
        tree.add_tribe(tech::Tribe {
            graft,
            barbarian: false,
            name: String::new(),
            unit_continent: 0,
            build_continent: 0,
            cities: None,
        });
    }
    // The roles, by the shipped names. A name that does not resolve leaves
    // the role inert, which is the tree's own rule for a missing role, and
    // a line in `warnings`.
    {
        let bt = |n: &str| asked_build(n).map(|i| build_tree[i]);
        let ut = |n: &str| asked_unit(n).map(|i| unit_tree[i]);
        let gt = |n: &str| asked_good(n).map(|i| good_tree[i]);
        let tt = |n: &str| asked_tech(n).map(|i| tech_tree[i]);
        let r = &mut tree.roles;
        r.village = bt("Small City");
        r.dock = bt("Dock");
        r.airbase = bt("Airbase");
        r.market = bt("Market");
        r.knowledge = gt("Knowledge");
        r.mathematics = tt("Mathematics");
        r.university = bt("University");
        r.tower = bt("Tower");
        r.fortx = bt("Fort");
        r.granary = bt("Granary");
        r.lumbermill = bt("Lumber Mill");
        r.smelter = bt("Smelter");
        r.metal = gt("Metal");
        r.mine = bt("Mine");
        r.temple = bt("Temple");
        r.refinery = bt("Refinery");
        r.oilwell = bt("Oil Well");
        r.town = bt("Large City");
        r.senate = bt("Senate");
        r.machinegun = ut("Machine Gun");
        r.rifleman = ut("Riflemen");
        r.infantry = ut("Infantry");
        // `MECHINFANTRY` (`0x68`) is Assault Infantry in the shipped file
        // (item 5600: the enum's name resolved to nothing).
        r.mechinfantry = ut("Assault Infantry");
        r.cataphract = ut("Cataphract");
        r.horsearchers = ut("Horse Archer");
        r.nuclearmissile = ut("Nuclear Missile");
        r.icbm = ut("Nuclear ICBM");
        // Tower through Redoubt, `0x1b7–0x1be`.
        r.fort_line = (0x1b7..=0x1be)
            .map(|t| t - BASE_BUILDTYPES as usize)
            .filter(|&i| i < build_tree.len())
            .map(|i| build_tree[i])
            .collect();
        // The carpentry, agriculture and metal lines.
        r.german_industry = [
            "Carpentry",
            "Logging Industry",
            "Papermill",
            "Agriculture",
            "Crop Rotation",
            "Food Industry",
            "Metal Alloys",
            "Cold Casting",
            "Steel",
        ]
        .iter()
        .filter_map(|n| tt(n))
        .collect();
        // `TAXATION` and the three after it, `0x24d..=0x250` — Taxation,
        // Vassalage, Social Contract and Income Tax in the shipped file.
        r.taxation_line = (0x24d..=0x250)
            .map(|t| (t - BASE_TECHTYPES) as usize)
            .filter(|&i| i < tech_tree.len())
            .map(|i| tech_tree[i])
            .collect();
        // Literacy through Supercomputers, `0x267..=0x26b`: the University
        // window of `get_cost`'s Versailles term (item 4854).
        r.university_line = (0x267..=0x26b)
            .map(|t| (t - BASE_TECHTYPES) as usize)
            .filter(|&i| i < tech_tree.len())
            .map(|i| tech_tree[i])
            .collect();
        // `PYRAMIDS` through `SPACEPROGRAM`, `0x20e..=0x21e`: what
        // `LeaderData::has_wonder`'s argument names (`docs/ECONOMY.md` §15).
        r.wonder_line = (0x20e..=0x21e)
            .map(|t| t - BASE_BUILDTYPES as usize)
            .filter(|&i| i < build_tree.len())
            .map(|i| build_tree[i])
            .collect();
        // What every final requires: the last age and the four last epochs.
        r.final_needs = [
            "Information Age",
            "Computerization",
            "Globalization",
            "International Law",
            "Selective Service",
        ]
        .iter()
        .filter_map(|n| tt(n))
        .collect();
    }

    // ---- `Leader::gain_tech` step 13: the nation free-upgrade blocks
    // whose candidates are a **predicate over unit types** rather than an
    // index range (`docs/TECH.md` §13).
    //
    // Each is `for t in BASE_UNITTYPES..0x192: <predicate> && has_preq(t)
    // && any i: get_preq(t, i, who) == gained -> type_eligible(t, 1) &&
    // gain_tech(t)`, which is [`tech::Shape::PreqMatch`]; the predicate is
    // static, so it becomes the candidate list here. The lineage ids are
    // the listing's own pushes, not the decompiler's dropped arguments:
    //
    // | block | constant | predicate |
    // | --- | --- | --- |
    // | Germans (12) | `+0x72c german_heavy_infantry` | Barracks, `is(0x99)` or `is(0x84)` (`6dfd05`, `6dfd18`) |
    // | Germans (12) | `+0x730 german_light_cavalry` | Barracks, `is(0xd1)` (`6dfded`) — **empty**: `0xd1` is Light Horse and a Light Horse is trained at the Stable |
    // | British (11) | `+0x6dc british_archer_upgrades` | Barracks, `is(0xaa)` (`6dfeba`) |
    // | Spanish (9) | `+0x694 spanish_scout_upgrades` | `is(0x45)` (`6dff72`) |
    // | Turks (8) | `+0x66c turk_free_siege_upgrades` | `is(0x109)` (`6e002f`) |
    //
    // `0x1ab` is the Barracks — the `where` column, not a lineage. The
    // German light-cavalry block's candidate list comes out **empty**, as
    // `docs/TECH.md` §13's row said it would: `0xd1` is Light Horse, and
    // the line is trained at the Stable, so the `where` test takes it all.
    // (The row's reason — "`is(HORSE, 0)`: none exist" — names the wrong
    // lineage; the emptiness is the `where`, and the test says so.)
    //
    // The **range** blocks — every row of §13's table whose candidates are
    // a run of tech indices — are not loaded, but for the French one below
    // (item 1479): each endpoint is its own reading, and French East
    // Indies' who=1 is the one capture that reaches one.
    {
        let barracks = asked_build("Barracks").map(|i| build_tree[i]);
        let unit_ids: Vec<TypeId> = unit_tree.clone();
        // `is(x, 0)` over the loaded lineages, with the candidate's own
        // `where` where the block asks for one.
        let block = |tree: &TechTree, at_barracks: bool, lines: &[TypeId]| -> Vec<TypeId> {
            unit_ids
                .iter()
                .copied()
                .filter(|&t| {
                    if at_barracks && tree.types[t].where_ != barracks {
                        return false;
                    }
                    lines.iter().any(|&l| tree.is(t, l, false))
                })
                .collect()
        };
        let t = &Tuning::RON;
        // `german_light_cavalry` is **absent from `rules.xml`**, so the
        // original's `get_item` answers −1 and the gate is open
        // (`docs/TECH.md` §13). It has no `Tuning` slot for that reason.
        let rules = [
            (
                12,
                t.german_heavy_infantry,
                block(&tree, true, &[0x99, 0x84]),
            ),
            (12, -1, block(&tree, true, &[0xd1])),
            (11, t.british_archer_upgrades, block(&tree, true, &[0xaa])),
            (9, t.spanish_scout_upgrades, block(&tree, false, &[0x45])),
            (8, t.turk_free_siege_upgrades, block(&tree, false, &[0x109])),
        ];
        for (power, enabled, candidates) in rules {
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Power(power),
                enabled,
                candidates,
                shape: tech::Shape::PreqMatch,
            });
        }
        // The three types `gain_tech`'s entry names by number (item 5587).
        let by_index = |ti: i32| unit_ids.get((ti - BASE_UNITTYPES) as usize).copied();
        tree.roles.fighter_bombers = match [0x134, 0x127, 0x135].map(by_index) {
            [Some(a), Some(b), Some(c)] => Some([a, b, c]),
            _ => None,
        };
        // **The Statue of Liberty block** (item 5183), the Turks' successor
        // in the listing (`gain_tech@006dcb60:2220`–`2257`): behind
        // `has_wonder(0x219)` and `liberty_free_upgrades` (1), every unit
        // type in `BASE_UNITTYPES..0x192` whose `domain` (`UnitTypeData
        // +0x218`) is land (0) or whose `where` (`+0x40`) is `0x1bf`, the
        // Airbase; the match is [`tech::Shape::Liberty`]. Its twin under
        // Conquer the World's semaphore (`:276`) is cut with the mode.
        if let Some(&statue) = tree.roles.wonder_line.get(tech::wonder::STATUE_OF_LIBERTY) {
            let airbase = asked_build("Airbase").map(|i| build_tree[i]);
            let candidates: Vec<TypeId> = unit_ids
                .iter()
                .copied()
                .enumerate()
                .filter(|&(i, _)| (i as i32) < 0x192 - BASE_UNITTYPES)
                .filter(|&(i, t)| {
                    unit_cols[i].domain == Domain::Land
                        || (airbase.is_some() && tree.types[t].where_ == airbase)
                })
                .map(|(_, t)| t)
                .collect();
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Wonder(statue),
                enabled: t.liberty_free_upgrades,
                candidates,
                shape: tech::Shape::Liberty,
            });
        }
        // **The French Carpentry block** (item 1479), the first **range**
        // block loaded. `Leader::gain_tech@006dcb60`'s listing at
        // `6df93b`–`6df9d8`: `esi` from `0x261` (`CARPENTRY`) while
        // `<= 0x263` (`PAPERMILL`), gated on `has_tribe_bonus(0xa)` and
        // `constants+0x6c4` (`french_lumbermill_upgrades`), then
        // `has_preq(esi)`, a `get_preq(esi, i, who) == gained` over the
        // type's preq count, `type_eligible(esi, 1)` and the gain: the
        // [`tech::Shape::PreqMatch`] shape. A French player gaining
        // Chemistry is handed Carpentry, and gaining Laws of Nature with
        // Carpentry held, Logging Industry — the `LUMBERMILL2` and `3`
        // levels the timber rate reads (`docs/AI.md` §123).
        let range = |lo: i32, hi: i32| -> Vec<TypeId> {
            (lo..=hi)
                .filter_map(|x| tech_tree.get((x - BASE_TECHTYPES) as usize).copied())
                .collect()
        };
        tree.free_rules.push(tech::FreeRule {
            gate: tech::Gate::Power(10),
            enabled: t.french_lumbermill_upgrades,
            candidates: range(0x261, 0x263),
            shape: tech::Shape::PreqMatch,
        });
        // **The Russian, Chinese herbal-lore and Chinese knowledge blocks**
        // (item 3113, `docs/NATIONS.md` §7, item 4): the same shape over a run of
        // tech indices, each from `gain_tech@006dcb60`'s listing —
        // `ALLEGIANCE` `0x254`..`<600` behind `has_tribe_bonus(0xd)` and
        // `russian_attrition_upgrades`; `HERBAL_LORE` `0x25b`..`0x25d`
        // behind `has_tribe_bonus(0xe)` and `chinese_herbal_lore`;
        // `LITERACY` `0x267`..`0x26b` behind `0xe` and
        // `chinese_knowledge_upgrades` (0 as shipped, so inert).
        for (power, enabled, lo, hi) in [
            (13, t.russian_attrition_upgrades, 0x254, 0x257),
            (14, t.chinese_herbal_lore, 0x25b, 0x25d),
            (14, t.chinese_knowledge_upgrades, 0x267, 0x26b),
        ] {
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Power(power),
                enabled,
                candidates: range(lo, hi),
                shape: tech::Shape::PreqMatch,
            });
        }
        // **The remaining nation range blocks** (item 3124, `docs/NATIONS.md`
        // §7.4), each read off `gain_tech@006dcb60`: the start is the
        // enum's value, the end the loop's `<` bound minus one.
        //
        // | block | power | constant | range |
        // | --- | --- | --- | --- |
        // | Egyptian granary | 7 | `egyptian_granary_upgrades` | `AGRICULTURE` `0x264`..`0x266` |
        // | Korean temple | 16 | `korean_temple_upgrades` | `RELIGION` `0x24a`..`0x24c` |
        // | Korean temple tax | 16 | `korean_temple_tax_upgrades` (0) | `TAXATION` `0x24d`..`0x250` |
        // | Persian taxation | 23 | `persians_taxation` | `0x24d`..`0x250` |
        // | Mongol forage | 17 | `mongol_free_forage` | `FORAGE` `0x25e`..`0x260` |
        for (power, enabled, lo, hi) in [
            (7, t.egyptian_granary_upgrades, 0x264, 0x266),
            (16, t.korean_temple_upgrades, 0x24a, 0x24c),
            (16, t.korean_temple_tax_upgrades, 0x24d, 0x250),
            (23, t.persians_taxation, 0x24d, 0x250),
            (17, t.mongol_free_forage, 0x25e, 0x260),
        ] {
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Power(power),
                enabled,
                candidates: range(lo, hi),
                shape: tech::Shape::PreqMatch,
            });
        }
        // **The Roman fort block**: every age and tech (`0x220`..`0x274`)
        // whose `+0x40` (the building it is researched at) is `0x1bb`, the
        // Fort, and that the player does not own — `PreqMatchUnowned`.
        if let Some(fort) = asked_build("Fort").map(|i| build_tree[i]) {
            let cands: Vec<TypeId> = range(0x220, 0x274)
                .into_iter()
                .filter(|&c| tree.types[c].where_ == Some(fort))
                .collect();
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Power(6),
                enabled: t.roman_fort_upgrades,
                candidates: cands,
                shape: tech::Shape::PreqMatchUnowned,
            });
        }
        // **The wonder-gated blocks** (item 3194, `docs/NATIONS.md` §7, item 4),
        // `gain_tech@006dcb60`'s `has_wonder` ranges, each the same
        // `PreqMatch` shape. `Gate::Wonder` names the wonder's tree type,
        // [`Sim::gain_tech`](sim) feeding `PlayerTech::wonders` off
        // `wonders_held` before the call.
        //
        // | wonder | constant | range |
        // | --- | --- | --- |
        // | Red Fort `0x216` | `red_fort_fortification` (1) | `FORTIFICATION` `0x251`..`0x253` |
        // | Red Fort `0x216` | `red_fort_tactics` (1) | `END_FINALTYPES` `0x247`..`0x249` |
        // | Hanging Gardens `0x210` | `hanging_gardens_upgrades` (0) | `CARPENTRY` `0x261`..`0x263`, `METAL_ALLOYS` `0x26c`..`0x26e`, `AGRICULTURE` `0x264`..`0x266` |
        // | Colosseum `0x212` | `colosseum_fort_upgrades` (0) | `FORTIFICATION` `0x251`..`0x253` |
        // | Tikal `0x214` | `tikal_temple_upgrades` (0) | `RELIGION` `0x24a`..`0x24c` |
        let wline = tree.roles.wonder_line.clone();
        for (w, enabled, lo, hi) in [
            (
                tech::wonder::RED_FORT,
                t.red_fort_fortification,
                0x251,
                0x253,
            ),
            (tech::wonder::RED_FORT, t.red_fort_tactics, 0x247, 0x249),
            (
                tech::wonder::HANGING_GARDENS,
                t.hanging_gardens_upgrades,
                0x261,
                0x263,
            ),
            (
                tech::wonder::HANGING_GARDENS,
                t.hanging_gardens_upgrades,
                0x26c,
                0x26e,
            ),
            (
                tech::wonder::HANGING_GARDENS,
                t.hanging_gardens_upgrades,
                0x264,
                0x266,
            ),
            (
                tech::wonder::COLOSSEUM,
                t.colosseum_fort_upgrades,
                0x251,
                0x253,
            ),
            (tech::wonder::TIKAL, t.tikal_temple_upgrades, 0x24a, 0x24c),
        ] {
            if let Some(&wt) = wline.get(w) {
                tree.free_rules.push(tech::FreeRule {
                    gate: tech::Gate::Wonder(wt),
                    enabled,
                    candidates: range(lo, hi),
                    shape: tech::Shape::PreqMatch,
                });
            }
        }
        // **The unit-line blocks** (`TwoPreq`): the Lakota cavalry
        // (`HORSEARCHERS` `0xbb`..`0xd0` and `ARMOREDCAR` `0xd8`..`0xdf`),
        // the Iroquois scouts (`0x45`..`0x51`), the Indian elephants
        // (`0x105`..`0x108`) and the Korean militia (`0x42`..`0x44`).
        let urange = |lo: i32, hi: i32| -> Vec<TypeId> {
            (lo..=hi)
                .filter_map(|x| unit_ids.get((x - BASE_UNITTYPES) as usize).copied())
                .collect()
        };
        for (power, enabled, cands) in [
            (19, t.lakota_cav_upgrades, urange(0xbb, 0xd0)),
            (19, t.lakota_cav_upgrades, urange(0xd8, 0xdf)),
            (18, t.iroquois_scout_upgrades, urange(0x45, 0x51)),
            (21, t.indians_elephant_upgrades, urange(0x105, 0x108)),
            (16, t.korean_militia_upgrades, urange(0x42, 0x44)),
        ] {
            tree.free_rules.push(tech::FreeRule {
                gate: tech::Gate::Power(power),
                enabled,
                candidates: cands,
                shape: tech::Shape::TwoPreq,
            });
        }
    }
    tree.finalize();

    // ---- the unit types ----
    let age_of_tree = |id: TypeId| -> i32 {
        // `ObjectTypeData::get_age_slow`: the first prerequisite that is a
        // tech decides — an age tech's own `AGE` column **plus one** (the
        // column is 0 for Classical … 6 for Information, and a unit needing
        // Classical is an age-1 unit), any other tech's `AGE` as written. No
        // tech prerequisite is 0. An earlier draft returned the age tech's
        // index without the +1 and put 306 of 364 units one age early.
        let d = &tree.types[id];
        for p in d.preq {
            if let Preq::Of(t) = p {
                let td = &tree.types[t];
                match td.kind {
                    Kind::Age(_) => return td.age + 1,
                    _ if td.kind.is_tech() => return td.age,
                    _ => {}
                }
            }
        }
        -1
    };
    let mut unit_types = Vec::with_capacity(units.len());
    for (i, r) in units.records.iter().enumerate() {
        let c = &unit_cols[i];
        let worker = citizen(i);
        let merchant = trader(i);
        let is_supply = supply(i);
        let is_caravan = caravan(i);
        let kind = UnitKind {
            siege: c.siege,
            militia: militia(i),
            trader: merchant,
            domain: c.domain,
            exempt_kind: attrition::kind_exempt(&KindFacts {
                worker,
                merchant,
                // **`UnitData::is_hero@0046ce60`, vslot `0xc4`**: the type's
                // `unit_flags2 & 0x20`, which `UnitType::init_final_flags`
                // sets for `is(GENERAL)` alone — not the `OBJ_MASK` hero bit
                // [`UnitTraits::hero`] reads. A General has no base attack,
                // so it fell to the zero-attack exemption and bled nothing
                // (item 4679: row 133's General `1/119` on 3561, theirs'
                // `attrition` 48, ours 0; `docs/ATTRITION.md`, check 8).
                hero: cols[i].flag2(ai_load::uflags2::FLAG2_GENERAL),
                supply: is_supply,
                attack: c.attack,
                special: scout(i),
                spy: spy(i),
                caravan: is_caravan,
            }),
            supply_unit: is_supply,
            // Both are the unit's orders of the moment, which
            // `Sim::attrition_for` fills at each refresh; a type has none.
            gathering_non_flat: false,
            idle: false,
        };
        let class = if scholar(i) {
            RampClass::Scholar
        } else if worker || merchant || is_caravan {
            RampClass::Worker
        } else if c.obj_masks & mask::CIVILIAN != 0 {
            RampClass::OtherCivilian
        } else {
            RampClass::Military
        };
        let progression = Progression(c.progression as u8);
        // The group's counters (`stable_units`, `stable_queued`, …) are
        // moved for **every** attacking type its trainer makes:
        // `Leader::track_unit_type@006e0dd0` and `Leader::track_queued@006e0f30`
        // gate on `+0x1e8` (attack) alone. Only the read,
        // `LeaderData::get_support_count@006da110`, asks the progression's
        // group bit too — and `cost::charges` asks it there. So a War
        // Elephant (`PROGRESSION 2`) ramps by its type and still counts
        // toward a Horse Archer's stable ramp (run970c's 9983, item 3335).
        let group = if c.attack != 0 { c.where_ } else { None };
        let mut price = Price {
            kind: cost::Kind::Unit,
            base: c.cost,
            support: [None; 2],
            progression,
            class,
            pop: c.pop,
        };
        for (res, n) in &c.support {
            price = price.with_support(*res, *n);
        }
        let mut roles = 0u32;
        let set = |roles: &mut u32, bit: u32, on: bool| {
            if on {
                *roles |= bit;
            }
        };
        set(&mut roles, role::IS_CITIZEN, citizen(i));
        set(&mut roles, role::IS_MILITIA, militia(i));
        set(&mut roles, role::IS_V2ROCKET, is_named_unit(i, "V2 Rocket"));
        set(
            &mut roles,
            role::IS_FACTORY_MADE,
            c.where_.is_some() && c.where_ == factory,
        );
        set(
            &mut roles,
            role::IS_BARRACKS_MADE,
            c.where_.is_some() && c.where_ == barracks,
        );
        set(
            &mut roles,
            role::IS_STABLE_MADE,
            c.where_.is_some() && c.where_ == stable,
        );
        set(&mut roles, role::IS_BARK, is_named_unit(i, "Bark"));
        set(&mut roles, role::IS_CATAPULT, is_named_unit(i, "Catapult"));
        set(
            &mut roles,
            role::IS_FLAMETHROWER,
            is_named_unit(i, "Flamethrower"),
        );
        set(&mut roles, role::IS_BOMBARD, is_named_unit(i, "Bombard"));
        set(&mut roles, role::IS_MERCHANT, merchant);
        set(&mut roles, role::IS_SUPPLY, is_supply);
        set(&mut roles, role::IS_CARAVAN, is_caravan);
        set(
            &mut roles,
            role::IS_IMMORTALS,
            is_named_unit(i, "Immortals"),
        );
        set(
            &mut roles,
            role::IS_PATROLBOAT,
            is_named_unit(i, "Patrol Boat"),
        );
        set(&mut roles, role::IS_TRIREME, unit_is(i, TRIREME));
        let age = age_of_tree(unit_tree[i]).max(0);
        let combat = Profile {
            attack: c.attack,
            to_hit: c.to_hit,
            attenuate: c.attenuate,
            min_range: c.min_range,
            max_range: c.max_range,
            second_max_range: c.second_max_range,
            splash_area: c.splash_area,
            splash_percent: c.splash_percent,
            ammo_per_att: c.ammo_per_att,
            recharge: c.recharge,
            armor: c.armor,
            proj_speed: c.proj_speed,
            obj_masks: c.obj_masks,
            roles,
            uber_size: c.uber_size,
            crew_size: c.crew_size,
            target_size: c.target_size,
            circle_radius: c.circle_radius,
            // `ObjectType +0x23c` — `UnitType::init@0061ab50` stores
            // `unit_block_radius × BLOCK_RADIUS` to `+0x23c` and `+0x240`
            // alike (`:753`, item 1200), so a unit type's `guy_radius` is
            // its `block_radius`. `Ammo::do_damage`'s splash takes it off
            // a unit's distance (`678a94`): chapter forty-one's Biplane
            // on 858 (`docs/GOLDEN.md` §50).
            guy_radius: c.block_radius,
            domain: c.domain,
            fly_high: c.fly_high,
            fly_low: c.fly_low,
            siege: c.siege,
            // `needs_packing` is `unit_flags2 & 4`, which is now derived
            // exactly — the three trader ids by identity, everything else by
            // lineage (`docs/DATALAYER.md`).
            packs: cols[i].flag2(ai_load::uflags2::PACKS),
            age,
            x_size: 0,
            y_size: 0,
            x_spacing: c.x_spacing,
            y_spacing: c.y_spacing,
            guy_spacing: c.guy_spacing,
            base_arrows: 0,
            most_shots: 0,
            block_radius: c.block_radius,
            // `ObjectType +0x244` — `UnitType::init@0061ab50` computes it
            // as `(num_guys − 1) × guy_spacing / 2 + block_radius`
            // (`61ba93`..`61baac`), and `num_guys` (`+0x304`) is stored as
            // the literal **1** thirty instructions earlier (`61b9de`) with
            // nothing between, so in the shipped build the first term is
            // always zero and `big_radius` is `block_radius` for every unit
            // type. Nothing else in the export writes `+0x244`.
            big_radius: c.block_radius,
            push_size: c.push_size,
            push_circles: c.push_circles,
            // `role & 0x10000`, exactly — the `CIVILIAN` mask was the first
            // reading's stand-in and disagrees on two of the 364 (the Armed
            // Supply Wagon, which the `Civilian` *category* refuses, and
            // Boadicea, which carries the mask but is `Foot`).
            combat_role: cols[i].is(ai_load::role::ROLE_MILITARY),
            hoplites: unit_is(i, HOPLITES),
            cost: c.cost.iter().sum::<i32>() * 10,
            build_class: BuildClass::Other,
        };
        let garrison = garrison::UnitTraits {
            fortify: c.flags & 0x1800 != 0,
            trained_at: c.where_,
            gov_hero: PATRIOTS.contains(&i),
            // `unit_flags & 0x10` on the **final** word: `init_final_flags`
            // adds the bit to the Transport Barge and Merchant Fleet lines.
            transport: cols[i].flag(ai_load::uflags::FLAG_TRANSPORT) && c.domain == Domain::Sea,
        };
        let _ = r;
        unit_types.push(UnitType {
            price,
            kind,
            group,
            hits: c.hits,
            times: c.times,
            combat,
            tree: Some(unit_tree[i]),
            garrison,
            moves: c.moves,
            turn_speed: c.turn_speed,
            los: c.los,
            science_los: c.science_los,
            type_index: BASE_UNITTYPES + i as i32,
            // PEASANTS, PEASANTSKOREAN, SCHOLARS, SCHOLARSKOREAN — by id
            // (`TypeIndex − 0x32`), the four kinds `Build::add_gatherer`
            // admits (`docs/ORDERS.md` §6.1).
            worker: match i {
                0 | 1 => sim::orders::Worker::Citizen,
                2 | 3 => sim::orders::Worker::Scholar,
                _ => sim::orders::Worker::None,
            },
            // `ObjectData::train_time`'s British arm, by root id as the
            // original writes it — a display name is not a key here.
            archer: unit_is(i, BOWMEN),
            anti_air: unit_is(i, ANTIAIRCRAFTGUN),
            cols: cols[i],
            mana: int(r, "MANA").unwrap_or(0),
            gaia: i >= GAIA,
            rel: sim::ai::relative_value::Facts {
                masks: combat.obj_masks,
                melee: combat.max_range == 0,
                combat_role: cols[i].is(ai_load::role::ROLE_MILITARY),
                machinegun: unit_is(i, MACHINEGUN),
                trireme: unit_is(i, TRIREME),
                bomb_vessel: unit_is(i, BOMBARDSHIP),
                fire_raft: unit_is(i, FIRERAFT),
                camel: unit_is(i, CAMEL),
                aa_gun: unit_is(i, ANTIAIRCRAFTGUN),
            },
        });
    }

    // ---- the building types ----
    // **The Red Fort keeps its own ident** (item 5065): it is a wonder by
    // the type range (`0x20e..=0x21e`, `wonder`) and answers `is(REDFORT
    // 0x216)` too, which `World::compute_reg_territory@006b0bb0`'s fort arm
    // asks for its `+4` and `blocked_location` for its wonder exemption.
    // The shortcut took it to `Wonder` ahead of its own arm, so nothing
    // here ever answered `RedFort`. A reader that means the range reads
    // `BuildType::wonder`, as the Forbidden City's always had to.
    let build_called = |i: usize, n: &str| {
        let is = |b: &String| b.eq_ignore_ascii_case(n);
        asked("building", n, build_names.iter().position(is));
        is(&build_names[i])
    };
    // An ident's name is compared to the letter, so it is asked to the
    // letter.
    for (n, _) in IDENTS {
        asked("building", n, build_names.iter().position(|b| b == n));
    }
    let ident_of = |i: usize| -> Ident {
        if WONDERS.contains(&i)
            && !build_called(i, "Forbidden City")
            && !build_called(i, "Red Fort")
        {
            return Ident::Wonder;
        }
        IDENTS
            .iter()
            .find(|(n, _)| build_names[i] == *n)
            .map_or(Ident::Other, |&(_, ident)| ident)
    };
    let trains_military: Vec<bool> = (0..build_names.len())
        .map(|bi| {
            unit_cols
                .iter()
                .any(|c| c.where_ == Some(bi) && c.attack != 0)
        })
        .collect();
    let trains_any: Vec<bool> = (0..build_names.len())
        .map(|bi| unit_cols.iter().any(|c| c.where_ == Some(bi)))
        .collect();
    // The building lineages the mechanics test, rooted by `TypeIndex` as the
    // calls name them (`is(VILLAGE 0x19e)`, `is(TOWER 0x1b7)`, `is(FORTX
    // 0x1bb)`, `is(AIRBASE 0x1bf)`, `is(LOOKOUT 0x209)`); building-table
    // order is `TypeIndex − 0x19e`.
    let is_city = |i: usize| build_is(i, VILLAGE);
    let is_tower = |i: usize| build_is(i, TOWER);
    let is_fort = |i: usize| build_is(i, FORTX);
    // `BuildType::set_domain`: `BUILD_FLAGS b` ("can be built on sea
    // squares", bit 1) makes a building Sea — or Air with `a` (bit 0) as
    // well — else Land. The four sea buildings are a third against the
    // Airbase (`type_damage` step 30), which is how the rule was found.
    let build_domain = |flags: u32| -> Domain {
        if flags & 2 != 0 {
            if flags & 1 != 0 {
                Domain::Air
            } else {
                Domain::Sea
            }
        } else {
            Domain::Land
        }
    };
    let mut build_types = Vec::with_capacity(buildings.len());
    let mut build_ages = Vec::with_capacity(buildings.len());
    for (i, _r) in buildings.records.iter().enumerate() {
        let c = &build_cols[i];
        let is_city = is_city(i);
        let is_fort = is_fort(i);
        let is_tower = is_tower(i);
        let mut price = Price {
            kind: cost::Kind::Building,
            base: c.cost,
            support: [None; 2],
            progression: Progression::default(),
            // Not `default()`: the four `*_RAMP_MAX` ceilings belong to
            // `get_cost`'s unit arm, and a building's ramp has none
            // (`sim::economy::cost::RampClass::Building`).
            class: RampClass::Building,
            pop: 0,
        };
        for (res, n) in &c.support {
            price = price.with_support(*res, *n);
        }
        let mut roles = 0u32;
        if is_fort {
            roles |= role::IS_FORT;
        }
        if is_city {
            roles |= role::IS_CITY;
        }
        if build_called(i, "Red Fort") {
            roles |= role::IS_REDFORT;
        }
        if build_called(i, "Supercollider") {
            roles |= role::IS_SUPERCOLLIDER;
        }
        let build_class = if is_city {
            BuildClass::City
        } else if is_tower || is_fort || build_called(i, "Airbase") || c.attack != 0 {
            BuildClass::Defensive
        } else if trains_military[i] {
            BuildClass::MilitaryTrainer
        } else if trains_any[i] {
            BuildClass::Training
        } else {
            BuildClass::Other
        };
        let age = age_of_tree(build_tree[i]).max(0);
        build_ages.push(age);
        let combat = Profile {
            attack: c.attack,
            to_hit: c.to_hit,
            attenuate: c.attenuate,
            min_range: c.min_range,
            max_range: c.max_range,
            second_max_range: 0,
            splash_area: c.splash_area,
            splash_percent: c.splash_percent,
            ammo_per_att: c.ammo_per_att,
            recharge: c.recharge,
            armor: c.armor,
            proj_speed: c.proj_speed,
            obj_masks: c.obj_masks,
            roles,
            uber_size: 0,
            crew_size: 0,
            target_size: 0,
            circle_radius: 0,
            guy_radius: 0,
            // `BuildType::set_domain`: `BUILD_FLAGS b` is a sea building.
            domain: build_domain(c.flags),
            fly_high: c.fly_high,
            fly_low: c.fly_low,
            siege: false,
            packs: false,
            age,
            x_size: c.x_size,
            y_size: c.y_size,
            // A building never stands in a formation: `ObjectType`'s
            // constructor leaves both at −1 and only `UnitType::init`
            // writes them.
            x_spacing: -1,
            y_spacing: -1,
            guy_spacing: -1,
            base_arrows: c.base_arrows,
            most_shots: c.most_shots,
            block_radius: 0,
            big_radius: 0,
            push_size: 0,
            push_circles: 0,
            hoplites: false,
            combat_role: false,
            cost: c.cost.iter().sum::<i32>() * 10,
            build_class,
        };
        build_types.push(BuildType {
            ident: ident_of(i),
            // `BuildData::get_shot@0062dd90`'s switch, by `TypeIndex`.
            shot: match 0x19e + i {
                0x1b9 | 0x1bd => Some(1),
                0x1ba | 0x20b | 0x20c => Some(2),
                0x1be => Some(4),
                0x209 | 0x20a => Some(0),
                0x20d => Some(5),
                _ => None,
            },
            from: c.from,
            to: None,
            x_size: c.x_size,
            y_size: c.y_size,
            behind_height: c.behind_height,
            los: c.los,
            science_los: c.science_los,
            flags: c.flags,
            job_time: c.job_time,
            hits: c.hits,
            garrison_max: c.garrison_max,
            attack: c.attack,
            plunder_value: c.plunder,
            plunder_good: c.plunder_good.map(|r| r.index()),
            wonder: WONDERS.contains(&i),
            wonder_val: c.wonder_val,
            price,
            tree: Some(build_tree[i]),
            combat: Some(combat),
            // Filled by [`load`] from `masks.txt` and the graphics table;
            // the tables alone do not carry it.
            block_mask: Vec::new(),
        });
    }
    // `BuildTypeData::to`: the successor by `FROM`, as `BuildType::init` sets
    // it — `B[from].to = this` in record order, so the last record naming a
    // `FROM` wins, **except a record whose `obj_masks` carries `0x4000000`**
    // (`OBJ_MASK` letter `1`, the units' hero bit): the listing tests it and
    // skips the store (`00632da8`–`00632dbe`, `jne 0x632df1`). Two buildings
    // carry it and name a `FROM`, the Forbidden City (record 117, `FROM`
    // the Small City) and the Red Fort (120, `FROM` the Fort), so the Small
    // City's `to` stays the Large City and the Fort's the Castle. Linking
    // them anyway left `get_buildings(VILLAGE)` blind to every Large City
    // and the AI offered no Citizen once its last Small City grew (item
    // 1326, East Indies 12580; `docs/CITIES.md` §13 item 14).
    for i in 0..build_types.len() {
        if let Some(f) = build_types[i].from
            && build_cols[i].obj_masks & 0x0400_0000 == 0
        {
            build_types[f].to = Some(i);
        }
    }

    // The derived half of `build_flags` — `docs/DATALAYER.md`, "The derived
    // words no column carries". **No shipped `BUILD_FLAGS` string contains a
    // digit**, so every bit above 25 is one of these six, and reading the
    // column alone leaves the Library's queue two deep and the Barracks no
    // trainer. It must run after `from` is linked: three of the six are
    // lineage tests.
    let derived = sim::cities::build::Derived {
        trains: unit_cols
            .iter()
            .enumerate()
            .filter(|(i, c)| c.where_.is_some() && !cols[*i].flag(ai_load::uflags::NO_PRODUCE))
            .filter_map(|(_, c)| c.where_)
            .collect(),
        military_trains: unit_cols
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                let w = match c.where_ {
                    Some(w) => w,
                    None => return false,
                };
                !cols[*i].flag(ai_load::uflags::NO_PRODUCE)
                    && c.attack != 0
                    && !cols[*i].is(ai_load::role::ROLE_CIVILIAN)
                    && !build_is(w, VILLAGE)
            })
            .filter_map(|(_, c)| c.where_)
            .collect(),
        research_at: tech_cols_where.iter().copied().flatten().collect(),
        craft_at,
    };
    sim::cities::build::init_derived_flags(&mut build_types, &derived);

    // `TechType::compute_ai_values` — the eleven weights per tech, from what
    // each tech unlocks. It runs last of all the loader's passes because it
    // reads every one of them: the `role` words, the derived `build_flags`,
    // the finalised tree. The two classes the tree does not carry come in as
    // prerequisites alone: the 55 crafts and `rules.xml`'s 122 `TECHBONUSES`,
    // in file order (the first bonus scores twice).
    let extra_preq = |p: Option<&str>| -> Preq {
        match p.map(str::trim) {
            None | Some("") => Preq::None,
            Some(t) if t.eq_ignore_ascii_case("none") => Preq::None,
            Some(t) if t.eq_ignore_ascii_case("disable") => Preq::Disabled,
            Some(t) => match find_name(&tech_names, t) {
                Some(i) => Preq::Of(tech_tree[i]),
                None => {
                    miss(format!("extra_preq: no tech named {t:?}"));
                    Preq::Disabled
                }
            },
        }
    };
    let spell_preqs: Vec<ai_load::ExtraPreq> = craft_records
        .iter()
        .map(|r| {
            [
                extra_preq(r.text("PREQ0")),
                extra_preq(r.text("PREQ1")),
                extra_preq(r.text("PREQ2")),
            ]
        })
        .collect();
    let bonus_preqs: Vec<ai_load::ExtraPreq> = rules
        .tech_bonuses
        .records
        .iter()
        .map(|r| {
            let f = r.field("PREQ");
            [
                extra_preq(f.and_then(|f| f.attr("preq0"))),
                extra_preq(f.and_then(|f| f.attr("preq1"))),
                extra_preq(f.and_then(|f| f.attr("preq2"))),
            ]
        })
        .collect();
    // `TRANSPORT_BONUS` is the third bonus (`0x2ae − 0x2ac`) and its `preq0`
    // is what `has_preq` on it tests (`docs/TRANSPORT.md` §4, §13).
    tree.roles.transport_preq = match bonus_preqs.get(2) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `BASE_BONUSTYPES` is the first (`0x2ac`), and Trade is its `preq0` in
    // the shipped file — the gate on a caravan's partner city of another
    // leader (`docs/CARAVAN.md` §4).
    tree.roles.ally_caravan_preq = match bonus_preqs.first() {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `COLONIZE_BONUS` is the fourth (`0x2af`), and Coinage is its `preq0`
    // in the shipped file — the gate on a leader's **first city in a new
    // region** (`docs/CITIES.md` §2.6.1).
    tree.roles.colonize_preq = match bonus_preqs.get(3) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `MISSILE_DEFENSE_BONUS` is the tenth (`0x2b5`, pushed at `6fbbe9` and
    // `678343`), and Missile Shield is its `preq0` in the shipped file — a
    // missile's order on the holder's object, and its blast in the
    // holder's land (`docs/PRODUCTION.md`, "The missile's other arms").
    tree.roles.missile_defense_preq = match bonus_preqs.get(9) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `VIRTUAL_REALITY_BONUS` is the twelfth (`0x2b7`), and Global
    // Prosperity is its `preq0` in the shipped file — the 999 caps, the
    // `GLOBAL_PROSPERITY` rate and the full pop cap (item 5172).
    tree.roles.virtual_reality_preq = match bonus_preqs.get(11) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `GLOBAL_GOVERNMENT_BONUS` is the 14th (`0x2b9`), and World Government
    // is its `preq0` in the shipped file (item 5600).
    tree.roles.global_government_preq = match bonus_preqs.get(13) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `CARAVAN_ATTACK_BONUS` is the 15th (`0x2ba`, the argument `ObjectData::attack@006469f0`
    // pushes to `has_preq`, read off the swept original's calls in item 3387).
    tree.roles.caravan_attack_preq = match bonus_preqs.get(14) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `SPIES_GENERALS_CHEAPER` is the 88th (`0x303`), Strategy in the
    // shipped file: the gate on `get_cost`'s Spy and General discount.
    tree.roles.spy_general_recover_preq = match bonus_preqs.get(85) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    tree.roles.spy_general_faster_preq = match bonus_preqs.get(86) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    tree.roles.spy_general_cheaper_preq = match bonus_preqs.get(87) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `ALLY_LOS` is the fifth (`0x2b0`, `bonustypes +0xac0`): the gain
    // `gain_tech` turns into a seated ally's bit of the stored `ally_mask`.
    // Mathematics in the shipped file.
    tree.roles.ally_los_preq = match bonus_preqs.get(4) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `EXPLORE_MAP_BONUS` is the seventh (`0x2b2`) and `REVEAL_ENEMY_BONUS`
    // the ninth (`0x2b4`): the two prerequisites `gain_tech` turns into
    // `leader_flags & 0x1000` and `& 0x800`, the bits `WorldData::was_seen`
    // answers "seen" for outright (`docs/AI.md` §141). Electronics and
    // `disable` in the shipped file.
    tree.roles.explore_map_preq = match bonus_preqs.get(6) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    tree.roles.reveal_enemy_preq = match bonus_preqs.get(8) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // The eighth (`0x2b3`, `bonustypes +0xacc`): `leader_flags & 0x2000`,
    // the arm of `WorldData::is_seen` that sees over an ally's ground.
    // Computerization in the shipped file (`docs/AI.md` §153).
    tree.roles.territory_reveal_preq = match bonus_preqs.get(7) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `FISHERMEN1..3` are bonuses 19–21 (`0x2bf`–`0x2c1`) and
    // `MERCHANTS_1..4` are 99–102 (`0x30f`–`0x312`) — the two upgrade
    // ladders `LeaderData::calc_rare` indexes its percentages with
    // (`docs/ECONOMY.md`, step 6).
    let bonus_at = |i: usize| match bonus_preqs.get(i) {
        Some([Preq::Of(t), ..]) => Some(*t),
        _ => None,
    };
    // `LeaderData::get_gov@006d6a20` tests six government bonuses, in
    // this order, and answers a government `TypeIndex` for each:
    // `SOCIALISM_1` (`0x324`) → `0x273`, `CAPITALISM_1` (`0x325`) →
    // `0x274`, `MONARCHY_1` (`0x320`) → `0x271`, `DEMOCRACY_1` (`0x322`) →
    // `0x272`, `DESPOTISM_1` (`0x31a`) → `0x26f`, `REPUBLIC_1` (`0x31d`) →
    // `0x270`. Bonuses sit at `0x2ac` + their `TECHBONUSES` row; techs at
    // `BASE_TECHTYPES` + their record.
    tree.roles.gov_bonuses = [
        (0x324, 0x273),
        (0x325, 0x274),
        (0x320, 0x271),
        (0x322, 0x272),
        (0x31a, 0x26f),
        (0x31d, 0x270),
    ]
    .iter()
    .filter_map(|&(bonus, gov): &(usize, usize)| {
        let preqs = *bonus_preqs.get(bonus - 0x2ac)?;
        let gov = *tech_tree.get(gov - BASE_TECHTYPES as usize)?;
        Some((preqs, gov))
    })
    .collect();
    // Democracy's non-library research price: preserve all prerequisites,
    // as get_cost's has_preq does, with tier two taking precedence.
    tree.roles.democracy_preqs = [
        bonus_preqs.get(0x322 - 0x2ac).copied(),
        bonus_preqs.get(0x323 - 0x2ac).copied(),
    ];
    // `MONARCHY_1..2` and `SOCIALISM_1`: `train_time`'s two government
    // arms (`docs/AI.md` §217).
    tree.roles.monarchy_preqs = [
        bonus_preqs.get(0x320 - 0x2ac).copied(),
        bonus_preqs.get(0x321 - 0x2ac).copied(),
    ];
    tree.roles.socialism_preqs = bonus_preqs.get(0x324 - 0x2ac).copied();
    // `INSTANT_UNIT_BONUS` (`0x2b8`): `train_time`'s last return (item 5187).
    tree.roles.instant_unit_preqs = bonus_preqs.get(0x2b8 - 0x2ac).copied();
    tree.roles.fishermen_preq = [bonus_at(19), bonus_at(20), bonus_at(21)];
    tree.roles.merchants_preq = [bonus_at(99), bonus_at(100), bonus_at(101), bonus_at(102)];
    // `REPUBLIC_1..3` (`0x31d`–`0x31f`): the commerce cap's republic term
    // (`docs/AI.md` §72).
    tree.roles.republic_preq = [bonus_at(113), bonus_at(114), bonus_at(115)];
    // `DESPOTISM_1..3` (`0x31a`–`0x31c`): the military line's price tail
    // (`docs/AI.md` §99.8).
    tree.roles.despotism_preq = [bonus_at(110), bonus_at(111), bonus_at(112)];
    // And the five ladders `docs/ECONOMY.md` indexes by — `GRANARY2..5`,
    // `LUMBERMILL2..4`, `SMELTER2..4`, `UNIVERSITY2..6` and `TAX_1..4`, at
    // `0x2bb`, `0x2c2`, `0x2c5`, `0x2e1` and `0x30b` off `BASE_BONUSTYPES`
    // (`crate::tech::Roles::granary_preq`). They bracket the two above.
    tree.roles.granary_preq = [bonus_at(15), bonus_at(16), bonus_at(17), bonus_at(18)];
    tree.roles.lumbermill_preq = [bonus_at(22), bonus_at(23), bonus_at(24)];
    tree.roles.smelter_preq = [bonus_at(25), bonus_at(26), bonus_at(27)];
    tree.roles.university_preq = [
        bonus_at(53),
        bonus_at(54),
        bonus_at(55),
        bonus_at(56),
        bonus_at(57),
    ];
    tree.roles.taxation_preq = [bonus_at(95), bonus_at(96), bonus_at(97), bonus_at(98)];
    // `TEMPLEBORDERS2..4` (`0x2c8`) and `FORTBORDERS2..4` (`0x2d1`): the
    // border levels `compute_reg_territory` reads (item 552).
    tree.roles.temple_borders_preq = [bonus_at(28), bonus_at(29), bonus_at(30)];
    tree.roles.fort_borders_preq = [bonus_at(37), bonus_at(38), bonus_at(39)];
    // `FORTLOS2..4` (`0x2da`): the levels `get_fort_los` reads (item 3631).
    tree.roles.fort_los_preq = [bonus_at(46), bonus_at(47), bonus_at(48)];
    // `FORTGARRISON2..4` (`0x2d7`): the levels `get_garrison_limit` reads
    // (item 4756).
    tree.roles.fort_garrison_preq = [bonus_at(43), bonus_at(44), bonus_at(45)];
    // `FORTRANGE2..4` (`0x2d4`) and `TEMPLERANGE2..4` (`0x2ce`): the levels
    // `get_building_range` and `get_temple_range` read (item 3970).
    tree.roles.fort_range_preq = [bonus_at(40), bonus_at(41), bonus_at(42)];
    tree.roles.temple_range_preq = [bonus_at(34), bonus_at(35), bonus_at(36)];
    // `ATTRITION1..4` (`0x2dd`): the steps `Leader::calc_attrition` counts.
    tree.roles.attrition_preq = [bonus_at(49), bonus_at(50), bonus_at(51), bonus_at(52)];
    // `FORAGING_1..3` (`0x2fe..0x300`): Forage, Supply and Logistics in the
    // shipped file, the tier `Leader::calc_anti_attrition` reads
    // (`docs/LEADERS.md` §6.2, item 4162).
    tree.roles.foraging_preq = [bonus_at(82), bonus_at(83), bonus_at(84)];
    // `TROOPS_LOS_1..3` (`0x2e9`): the levels `get_troops_los_upgrade`
    // counts (`docs/VISION.md` §2, term 6).
    tree.roles.troops_los_preq = [bonus_at(61), bonus_at(62), bonus_at(63)];
    // `TypeIndex` 66..68: the unit bits `get_tower_fort_los` reads out of
    // the tech mask's byte 8 (`crate::tech::Roles::tower_fort_los_units`).
    tree.roles.tower_fort_los_units =
        [66usize, 67, 68].map(|x| unit_tree.get(x - BASE_UNITTYPES as usize).copied());
    // The three speed-upgrade ladders `train_time` counts, rows 64–66,
    // 58–60 and 76–78 (`docs/PRODUCTION.md`, "The tail's first caller").
    tree.roles.ships_speed_preq = [bonus_at(64), bonus_at(65), bonus_at(66)];
    tree.roles.troops_speed_preq = [bonus_at(58), bonus_at(59), bonus_at(60)];
    tree.roles.vehicles_speed_preq = [bonus_at(76), bonus_at(77), bonus_at(78)];
    // `HEAL_FASTER_1..3` (`0x2ef`), rows 67–69: the level `get_heal_level`
    // counts for the Iroquois heal (item 3959).
    tree.roles.heal_faster_preq = [bonus_at(67), bonus_at(68), bonus_at(69)];
    tree.roles.supply_upgrade_preq = [bonus_at(79), bonus_at(80), bonus_at(81)];
    tree.roles.spy_upgrade_preq = [bonus_at(92), bonus_at(93), bonus_at(94)];
    // `SPIES_CRAFT_FASTER` (`0x304`), row 88: Bribe's and the Informer's
    // hold halved (`get_job_time`, item 3985).
    tree.roles.spies_craft_faster_preq = bonus_at(88);
    // `GENERALS_UPGRADE_1..3` (`0x305`): the level `get_general_upgrade`
    // counts — a hero's speed, hits, sight and radius (`docs/AI.md` §172).
    tree.roles.general_upgrade_preq = [bonus_at(89), bonus_at(90), bonus_at(91)];
    // `BUILDINGS_FASTER_1..3` and `BUILDINGS_HP_1..3`, rows 70–72 and
    // 73–75: the construction clock's and the hit points' levels
    // (`docs/AI.md` §121).
    tree.roles.buildings_speed_preq = [bonus_at(70), bonus_at(71), bonus_at(72)];
    tree.roles.buildings_hp_preq = [bonus_at(73), bonus_at(74), bonus_at(75)];
    // `TEMPLEHP2..4` (`0x2cb`): the temple's hit-point ladder (item 1497).
    tree.roles.temple_hp_preq = [bonus_at(31), bonus_at(32), bonus_at(33)];
    ai_load::compute_ai_values(
        &mut tree,
        &tech::Setup::STANDARD,
        &unit_types,
        &build_types,
        &spell_preqs,
        &bonus_preqs,
    );

    // ---- the combat table over unit ids ----
    let t = Tuning::RON;
    let kinds: Vec<sim::combat::balance::Kind> = (0..unit_types.len())
        .map(|i| {
            let c = &unit_cols[i];
            let mut lines = 0u64;
            for (bit, root, strict) in LINE_ROOTS {
                let on = match root {
                    Root::Ids(ids) => ids.contains(&i),
                    Root::Unit(ti) => {
                        let r = ti - 0x32;
                        if strict {
                            // `is_slow(x, 1)`: the type itself, or a direct
                            // graft of it when `x` is not a unique (`y`) unit.
                            i == r || (unit_graft[i] == Some(r) && unit_cols[r].flags & UNIQUE == 0)
                        } else {
                            unit_is(i, r)
                        }
                    }
                    Root::Build => false,
                };
                if on {
                    lines |= bit;
                }
            }
            sim::combat::balance::Kind {
                masks: c.obj_masks,
                age: unit_types[i].combat.age,
                unit: true,
                build: false,
                wonder: false,
                gaia: i >= 352,
                siege: c.siege,
                caravan: caravan(i),
                domain: c.domain,
                lines,
                unit_index: Some(i),
            }
        })
        .collect();
    // The building kinds: `return_pack`'s line ladder (FORTS, then CITIES,
    // then OBSPOST, then TOWERS), the BUILDINGS object, `get_age`, the masks;
    // and for `type_damage`, the building and wonder ranges, the AIRBASE
    // lineage and the domain. A building has no siege/caravan flag.
    let build_kinds: Vec<sim::combat::balance::Kind> = (0..build_types.len())
        .map(|i| {
            use sim::combat::balance::line;
            let mut lines = 0u64;
            if build_is(i, FORTX) {
                lines |= line::LINE_FORT;
            }
            if build_is(i, VILLAGE) {
                lines |= line::LINE_CITY;
            }
            if build_is(i, LOOKOUT) {
                lines |= line::LINE_LOOKOUT;
            }
            if build_is(i, TOWER) {
                lines |= line::LINE_TOWER;
            }
            if build_is(i, AIRBASE) {
                lines |= line::LINE_AIRBASE;
            }
            sim::combat::balance::Kind {
                masks: build_cols[i].obj_masks,
                age: build_ages[i],
                unit: false,
                build: true,
                // `BASE_WONDERTYPES 0x20e .. END_BUILDTYPES 0x21e`.
                wonder: i >= FIRST_WONDER,
                gaia: false,
                siege: false,
                caravan: false,
                domain: build_domain(build_cols[i].flags),
                lines,
                unit_index: None,
            }
        })
        .collect();
    let xml: Vec<i16> = match balance {
        Some(bx) => bx.table(&crate::balance::category_names(units)),
        None => vec![100; crate::balance::CATEGORIES * crate::balance::CATEGORIES],
    };
    let kind_of = |r: combat::TypeRef| match r {
        combat::TypeRef::Unit(i) => &kinds[i],
        combat::TypeRef::Build(i) => &build_kinds[i],
    };
    let table = combat::Table::build(unit_types.len(), build_types.len(), |a, b| {
        crate::balance::entry(&t, &xml, kind_of(a), kind_of(b))
    });

    Loaded {
        gender_packed,
        unit_types,
        build_types,
        tree,
        table,
        kinds,
        build_kinds,
        unit_names,
        build_names,
        tech_names,
        good_names,
        good_types,
        unit_type_names,
        build_type_names,
        unit_where,
        unit_tree,
        build_tree,
        tech_tree,
        good_tree,
        tech_show,
        build_cat,
        warnings: {
            warnings.extend(missed.take());
            warnings
        },
        map_styles: rules
            .categories
            .iter()
            .find(|(id, _)| id == "mapstyles")
            .map(|(_, t)| {
                t.records
                    .iter()
                    .map(|r| {
                        r.attrs
                            .iter()
                            .find(|(k, _)| k == "key")
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default(),
        wonder_wins: category_data(rules, "wonderwins"),
        starting_resources: rules
            .categories
            .iter()
            .find(|(id, _)| id == "startingresources")
            .map(|(_, t)| {
                t.records
                    .iter()
                    .map(|r| {
                        let mut data =
                            r.fields.iter().filter(|f| f.tag == "DATA").map(|f| {
                                Scalar::parse(f.text.trim()).map_or(0, Scalar::written_int)
                            });
                        (data.next().unwrap_or(0), data.next().unwrap_or(0))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        pop_wins: category_data(rules, "popwins"),
        pop_limits: category_data(rules, "poplimits"),
        scores: category_data(rules, "scores"),
        econ_wins: category_data(rules, "econwins"),
        time_limits: category_data(rules, "timelimits"),
        chairs: category_data(rules, "chairs"),
        rush_minutes: category_data(rules, "rushrules"),
        cannon_times: category_data(rules, "cannontimes"),
        scripts: Vec::new(),
        gaia_lengths: Default::default(),
        gaia_variants: Default::default(),
        piece_lengths: Default::default(),
        piece_skeletons: Default::default(),
        piece_scorches: Default::default(),
        casualty_attachments: Default::default(),
        piece_tracks: Default::default(),
        piece_releases: Default::default(),
        plane_releases: Default::default(),
        pivot_restrictions: Default::default(),
        instant_hits: Default::default(),
        mountain_templates: Vec::new(),
        install_root: None,
        spells,
    }
}

/// `craftrules.xml`'s `FLAGS` column: the file's own legend runs `a`
/// through `m` — researched, targets units, buildings, an area, friendly,
/// enemy, no-cancel, allied, vehicles, non-vehicles, at-peace, no-cloak-
/// blow, group-preference — and a letter is bit `letter - 'a'`. `do_cast`
/// reads `& 0xe` (units, buildings, area) to tell a targeted craft from an
/// untargeted one, and `& 0x800` for the cloak.
///
/// A letter outside `a..=m` would be a column this reading does not know,
/// so it is dropped rather than folded in; the shipped file has none.
fn craft_flags(text: &str) -> u32 {
    text.bytes()
        .filter(|c| c.is_ascii_lowercase() && *c <= b'm')
        .fold(0u32, |f, c| f | 1 << (c - b'a'))
}

/// `unit_flags` letter `y`, "a non-standard or unique unit": `is_slow(x, 1)`
/// refuses a graft match when the root carries it.
const UNIQUE: u32 = 0x0100_0000;

/// The building lineage roots `return_pack` and `type_damage` name, and the
/// first wonder, as building-table ids (`TypeIndex − BASE_BUILDTYPES`).
const BUILD0: usize = BASE_BUILDTYPES as usize;
const FIRST_WONDER: usize = 0x20e - BUILD0;
const VILLAGE: usize = 0x19e - BUILD0;
const TOWER: usize = 0x1b7 - BUILD0;
const FORTX: usize = 0x1bb - BUILD0;
const AIRBASE: usize = 0x1bf - BUILD0;
const LOOKOUT: usize = 0x209 - BUILD0;

/// Where a named lineage is rooted.
#[derive(Clone, Copy)]
enum Root {
    /// A unit `TypeIndex`, as the `is(x, …)` call names it.
    Unit(usize),
    /// A building `TypeIndex` (`AIRBASE`, 0x1bf); a building root never
    /// matches a unit type, and the table over buildings is not built yet.
    Build,
    /// A set of unit ids tested by equality, not lineage.
    Ids(&'static [usize]),
}

/// The named lineages `sim::combat::balance::line` tests, rooted by the `TypeIndex`
/// constant each `ObjectTypeData::is(x, strict)` call in `Balance::type_damage`
/// passes (`docs/COMBAT.md` §5.3). Unit-table order is `TypeIndex` order, so a
/// root is `TypeIndex − 0x32` into the unit table — never a name: an earlier
/// draft keyed these by display name and rooted `ECOMPANION` (0xe8, Royal
/// Companion) at Companion, `BOMBARDSHIP` (0x15a, Bomb Vessel) at a name no
/// record carries, `CAMELRANGE2` (0xbf, Camel Archer) likewise and
/// `HALBERDIERS` (0x95, Scutari) at a different unit. `strict` is the
/// graft-only sense.
const LINE_ROOTS: [(u64, Root, bool); 43] = {
    use sim::combat::balance::line::*;
    [
        (LINE_ARMOREDCAR, Root::Unit(0xd8), false),
        (LINE_LIGHTTANK, Root::Unit(0xef), false),
        (LINE_MACHINEGUN, Root::Unit(0x7b), false),
        (LINE_FLAMETHROWER, Root::Unit(0x83), false),
        (LINE_FLAMETHROWER_STRICT, Root::Unit(0x83), true),
        (LINE_MILITIA, Root::Unit(0x42), false),
        // MERCHANT, MERCHANTDUTCH, FURTRAPPER — by id.
        (
            LINE_MERCHANT,
            Root::Ids(&[0x3d - 0x32, 0x3e - 0x32, 0x190 - 0x32]),
            false,
        ),
        // PEASANTS, PEASANTSKOREAN, SCHOLARS, SCHOLARSKOREAN — by id.
        (LINE_CITIZEN, Root::Ids(&[0, 1, 2, 3]), false),
        (LINE_BOMBARDSHIP, Root::Unit(0x15a), false),
        (LINE_BARK, Root::Unit(0x143), false),
        (LINE_SUB, Root::Unit(0x152), false),
        (LINE_FIRERAFT, Root::Unit(0x14e), false),
        (LINE_TRIREME, Root::Unit(0x154), false),
        (LINE_BOMBER, Root::Unit(0x130), false),
        (LINE_FIGHTERBOMBER, Root::Unit(0x134), false),
        (LINE_HELICOPTER, Root::Unit(0x136), false),
        (LINE_V2ROCKET, Root::Unit(0x139), false),
        (LINE_SUPPLYWAGON, Root::Unit(0x3f), false),
        (LINE_BALAMOBSLINGERS, Root::Unit(0x58), false),
        (LINE_KUSHITEARCHERS, Root::Unit(0xae), false),
        (LINE_KUSHITEARCHERS_STRICT, Root::Unit(0xae), true),
        (LINE_INTICLUBMEN, Root::Unit(0x5b), false),
        (LINE_CAMELRANGE2, Root::Unit(0xbf), false),
        (LINE_CHARIOT, Root::Unit(0xc3), false),
        (LINE_NOMAD, Root::Unit(0xc7), false),
        (LINE_RUSINYLANCER, Root::Unit(0xe0), false),
        (LINE_LONGBOWMEN_STRICT, Root::Unit(0xb1), true),
        (LINE_ELONGBOWMEN_STRICT, Root::Unit(0xb2), true),
        (LINE_KINGSYEOMANRY_STRICT, Root::Unit(0xb3), true),
        (LINE_ECOMPANION, Root::Unit(0xe8), false),
        (LINE_LEGIONS, Root::Unit(0x92), false),
        (LINE_SAMURAI_STRICT, Root::Unit(0xa0), true),
        (LINE_HALBERDIERS, Root::Unit(0x95), false),
        (LINE_TERCIOS, Root::Unit(0x97), false),
        (LINE_RECOILGUN, Root::Unit(0x90), false),
        (LINE_HIGHLANDERS, Root::Unit(0x72), false),
        (LINE_MG42_STRICT, Root::Unit(0x82), true),
        (LINE_TIGERTANK_STRICT, Root::Unit(0x102), true),
        (LINE_LEOPARDTANK_STRICT, Root::Unit(0x103), true),
        (LINE_FLAMINGARROW, Root::Unit(0x117), false),
        (LINE_BASILICABOMBARD, Root::Unit(0x114), false),
        (LINE_MORTAR, Root::Unit(0x112), false),
        (LINE_AIRBASE, Root::Build, false),
    ]
};

/// `ObjectTypeData::is(x, 0)`: `t` is `root`, or its `from` chain or its
/// graft reaches `root`.
fn is_lineage(t: usize, root: usize, from: &[Option<usize>], graft: &[Option<usize>]) -> bool {
    let mut cur = Some(t);
    let mut guard = 0;
    while let Some(c) = cur {
        if c == root {
            return true;
        }
        if graft.get(c).copied().flatten() == Some(root) {
            return true;
        }
        cur = from.get(c).copied().flatten();
        guard += 1;
        if guard > 64 {
            break;
        }
    }
    false
}

/// The `Kind` of tech record `i`, from its position: seven ages, four lines
/// of seven epochs (Science, Commerce, Civic, Military in file order), four
/// finals, forty building techs, six governments in three tiers.
fn tech_kind(i: usize) -> Kind {
    match i {
        0..=6 => Kind::Age(i as u8),
        7..=34 => {
            let n = i - 7;
            let line = match n / 7 {
                0 => Line::Science,
                1 => Line::Commerce,
                2 => Line::Civic,
                _ => Line::Military,
            };
            Kind::Epoch {
                line,
                level: (n % 7) as u8,
            }
        }
        35..=38 => Kind::Final,
        79..=84 => {
            let n = i - 79;
            Kind::Gov {
                tier: (n / 2) as u8,
                column: (n % 2) as u8,
            }
        }
        _ => Kind::Plain,
    }
}

/// `TRIBE_MASK` as the bit set the tree keeps: bit *i* is nation *i*.
/// `Tribe::graft[352]` for every nation, in record space: entry `r` of
/// table `i` is the record nation `i` trains when it is asked for `r`.
///
/// `Tribe::init@006f0230` lays each table down as the identity, and
/// `UnitType::init@0061ab50` then fills it over two of its five passes,
/// each pass over every record in order:
///
/// - **pass 2**: a record with a `GRAFT` writes itself
///   into its graft's slot of **every nation in its own `TRIBE_MASK`** —
///   whatever the graft's mask says. So the British Longbowmen, whose
///   graft is Archers, make `graft[Archers]` the Longbowmen for the
///   British.
/// - **pass 3**: for each record `this` and each nation
///   `i` with `graft[this] ≠ this` and `this` outside `i`'s mask, every
///   **other** record `u` below `0x192 − 0x32` that is outside `i`'s mask
///   and whose own `GRAFT` is `this` takes `graft[this]` too. One level
///   per record, in record order — a chain resolves only as far as the
///   order carries it, and that is the original's answer.
///
/// `Types::finalize_grafting` runs after both and rewrites masks, not
/// these tables.
fn tribe_grafts(masks: &[u32], grafts: &[Option<usize>], tribes: usize) -> Vec<Vec<usize>> {
    /// `Tribe::graft` is 352 entries, `BASE_UNITTYPES` to `0x192`.
    const SLOTS: usize = 0x192 - 0x32;
    let n = masks.len();
    let mut t: Vec<Vec<usize>> = (0..tribes).map(|_| (0..SLOTS).collect()).collect();
    let bit = |i: usize| 1u32.checked_shl(i as u32).unwrap_or(0);
    for r in 0..n {
        let Some(gr) = grafts[r].filter(|&x| x < SLOTS) else {
            continue;
        };
        for (i, table) in t.iter_mut().enumerate() {
            if masks[r] & bit(i) != 0 {
                table[gr] = r;
            }
        }
    }
    for this in 0..n.min(SLOTS) {
        for (i, table) in t.iter_mut().enumerate() {
            if table[this] == this || masks[this] & bit(i) != 0 {
                continue;
            }
            for u in 0..n.min(SLOTS) {
                if u != this && masks[u] & bit(i) == 0 && grafts[u] == Some(this) {
                    table[u] = table[this];
                }
            }
        }
    }
    t
}

fn mask_bits(text: Option<&str>) -> u32 {
    match text {
        None => u32::MAX,
        Some(m) => tribe_mask(m)
            .into_iter()
            .filter(|&i| i < 32)
            .fold(0u32, |acc, i| acc | (1 << i)),
    }
}

/// The `FLAGS` string of a unit, as `UnitType::init` folds it: a lowercase
/// letter `c` sets bit `c − 'a'`, a digit `d` sets bit `d − '0' + 26`.
pub fn unit_flags(s: &str) -> u32 {
    s.trim().chars().fold(0u32, |acc, c| match c {
        'a'..='z' => acc | (1 << (c as u32 - 'a' as u32)),
        // `1`..`9` only, and the shift is `+25` — the original's digit branch
        // is `c − 0x17`, so `1` is bit 26 and not bit 27. Corrected
        // 2026-08-25 against the six patriots, the only shipped rows with a
        // digit: `lmhcbp1` is `0x4009886`, not `0x8009886`.
        '1'..='9' => acc | (1 << (c as u32 - '0' as u32 + 25)),
        // `0` is below the digit branch's `< 0x31` test and falls into the
        // *letter* one, where `(0x30 − 0x61) & 0x1f` is 15 — the `p` bit. No
        // shipped row has one; reproduced rather than corrected.
        '0' => acc | (1 << 15),
        _ => acc,
    })
}

/// A resource word as `buildingrules.xml` and `resourcerules.xml` write it.
pub fn resource_word(s: &str) -> Option<Resource> {
    match s.trim().to_ascii_lowercase().as_str() {
        "food" => Some(Resource::Food),
        "timber" | "wood" => Some(Resource::Timber),
        "wealth" | "gold" => Some(Resource::Wealth),
        "knowledge" => Some(Resource::Knowledge),
        "metal" => Some(Resource::Metal),
        "oil" => Some(Resource::Oil),
        _ => None,
    }
}

/// **`Types::build_key@00669330`**: a building's `TypeIndex` by its
/// `type_name` (`TYPENAME`, else `NAME`), compared case-insensitively from
/// `0x19e`; then `none` (`TYPE_NONE`, −1) and `disable` (`TYPE_ANY_BUILDING`,
/// −2). `None` is the loader's not-found, `TYPE_ANY_UNIT`.
pub fn build_key(build_type_names: &[String], text: &str) -> Option<i32> {
    named_key(build_type_names, BASE_BUILDTYPES, text)
}

/// **`Types::unit_key@006694a0`**, the same over the units' `type_name`s
/// from `0x32`.
pub fn unit_key(unit_type_names: &[String], text: &str) -> Option<i32> {
    named_key(unit_type_names, BASE_UNITTYPES, text)
}

fn named_key(type_names: &[String], base: i32, text: &str) -> Option<i32> {
    let t = text.trim();
    if let Some(i) = type_names.iter().position(|n| n.eq_ignore_ascii_case(t)) {
        return Some(base + i as i32);
    }
    if t.eq_ignore_ascii_case("none") {
        return Some(-1);
    }
    if t.eq_ignore_ascii_case("disable") {
        return Some(-2);
    }
    None
}

/// **`Type::load_cost@00663ba0`, as the original reads it** (item 4811): an
/// empty text leaves the slots alone; otherwise all six are zeroed, and each
/// `/`-separated segment's leading integer, when not zero, lands in the slot
/// its first letter after the digits names — `t` 1, `g` 2, `k` 3, `m` 4,
/// `o` 5, and **any other letter slot 0**, so `craftrules.xml`'s `w`, `s`
/// and `c` are food. [`Cost::parse`] refuses those letters, so
/// [`cost_slots`] reads such a field as free; this one does not.
pub fn load_cost(text: &str, slots: &mut [i32; RESOURCES]) {
    if text.is_empty() {
        return;
    }
    *slots = [0; RESOURCES];
    for seg in text.split('/') {
        // `String::convert_int`'s leading integer, then the first letter
        // past the digits.
        let seg = seg.trim_start();
        let sign = usize::from(seg.starts_with(['-', '+']));
        let end = sign + seg[sign..].bytes().take_while(u8::is_ascii_digit).count();
        let n: i32 = seg[..end].parse().unwrap_or(0);
        if n == 0 {
            continue;
        }
        let slot = match seg[end..].chars().next() {
            Some('t') => 1,
            Some('g') => 2,
            Some('k') => 3,
            Some('m') => 4,
            Some('o') => 5,
            _ => 0,
        };
        slots[slot] = n;
    }
}

/// `Type::load_cost`: the six-slot array, written order, duplicates overwrite.
fn cost_slots(text: Option<&str>) -> [i32; RESOURCES] {
    let mut out = [0; RESOURCES];
    if let Some(c) = text.and_then(Cost::parse) {
        for (r, n) in c.0 {
            out[r.index()] = n;
        }
    }
    out
}

/// `RANGE`: `min-max`; no `-` means `max = min`.
fn range_of(text: Option<&str>) -> (i32, i32) {
    let Some(t) = text else {
        return (0, 0);
    };
    if let Some(r) = Range::parse(t) {
        return (r.min, r.max);
    }
    let n = Scalar::parse(t).map_or(0, Scalar::written_int);
    (n, n)
}

fn int(r: &Record, tag: &str) -> Option<i32> {
    r.text(tag).and_then(Scalar::parse).map(Scalar::written_int)
}

/// The first `DATA` of every row of rules.xml's category `id`, in file
/// order, 0 for a row with none: `Category.data[0]` (`+0x3c`) as
/// `Categories::init@006f21d0` loads it. Empty when the file has no such
/// category.
fn category_data(rules: &Rules, id: &str) -> Vec<i32> {
    rules
        .categories
        .iter()
        .find(|(name, _)| name == id)
        .map(|(_, t)| {
            t.records
                .iter()
                .map(|r| int(r, "DATA").unwrap_or(0))
                .collect()
        })
        .unwrap_or_default()
}

fn domain_of(text: Option<&str>) -> Domain {
    match text.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("sea") | Some("naval") | Some("water") => Domain::Sea,
        Some("air") => Domain::Air,
        _ => Domain::Land,
    }
}

/// A name column that may be `none`/`disable`, resolved in a name list.
fn key(
    text: Option<&str>,
    names: &[String],
    what: &str,
    warnings: &mut Vec<String>,
) -> Option<usize> {
    let t = text?.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("disable") {
        return None;
    }
    let found = find_name(names, t);
    if found.is_none() {
        warnings.push(format!("{what}: no type named {t:?}"));
    }
    found
}

/// The columns of one `UNIT` record, as `UnitType::init` reads them.
#[derive(Clone, Debug)]
struct UnitCols {
    flags: u32,
    obj_masks: u32,
    attack: i32,
    hits: i32,
    moves: i32,
    turn_speed: i32,
    /// `LOS` and `SCIENCE_LOS` — `docs/VISION.md` §2. In tiles.
    los: i32,
    science_los: i32,
    cost: [i32; RESOURCES],
    support: Vec<(Resource, i32)>,
    progression: i32,
    pop: i32,
    times: Times,
    to_hit: i32,
    attenuate: i32,
    min_range: i32,
    max_range: i32,
    second_max_range: i32,
    splash_area: i32,
    splash_percent: i32,
    ammo_per_att: i32,
    recharge: i32,
    armor: i32,
    proj_speed: i32,
    uber_size: i32,
    crew_size: i32,
    target_size: i32,
    /// `CIRCLE_RADIUS` — `ObjectTypeData::x_size` for a unit type, the
    /// ring index of `Unit::update_local_seen`'s reveal
    /// (`docs/VISION.md` §7). `UnitType::init@0061ab50:655`-`662` clamps
    /// it to 10 and writes `+0x234` and `+0x238` with the same value.
    circle_radius: i32,
    block_radius: i32,
    /// `PUSH_SIZE` and `PUSH_CIRCLES` as `UnitType::init@0061ab50:664`-`691`
    /// stores them: the circles clamped to `[1, 100]`; the size clamped
    /// the same way, **replaced by `BLOCK_RADIUS` when there is one
    /// circle**, and then times `UNIT_BLOCK_RADIUS`. Checked against the
    /// start dump's own `push_size`/`push_circles` for every type
    /// (`every_unit_type_s_push_profile_is_the_original_s`).
    push_size: i32,
    push_circles: i32,
    x_spacing: i32,
    y_spacing: i32,
    guy_spacing: i32,
    domain: Domain,
    /// `FLY_HIGH` and `FLY_LOW`, `get_text_num(…, -1)`.
    fly_high: i32,
    fly_low: i32,
    siege: bool,
    from: Option<usize>,
    jump: Option<usize>,
    graft: Option<usize>,
    where_: Option<usize>,
    /// `CAT`, as an index into `rules.xml`'s `unit_cats` — the column
    /// `determine_roles` branches on (`docs/DATALAYER.md`).
    cat: i32,
    /// `CARRY`.
    carry: i32,
    /// `RESEARCH_PREMIUM_COST`, 8.8 — `UnitTypeData +0x2e0`.
    research_premium_cost: i32,
}

impl UnitCols {
    /// `r` is the record's own element and `l` its **name group's leader** —
    /// see [`name_group_leaders`]. Only `FROM`, `JUMP`, `GRAFT` and `WHERE`
    /// are read from `r`; every other column here is a pass-2 read and comes
    /// from `l`.
    fn read(
        _i: usize,
        r: &Record,
        l: &Record,
        unit_names: &[String],
        build_names: &[String],
        unit_cats: &[String],
        warnings: &mut Vec<String>,
    ) -> UnitCols {
        let flags = unit_flags(l.text("FLAGS").unwrap_or(""));
        let attack = int(l, "ATTACK").unwrap_or(0) * 10;
        let (min_range, mut max_range) = range_of(l.text("RANGE"));
        let mut second_max_range = 0;
        if flags & 0x400 != 0 {
            second_max_range = max_range;
            max_range = 0;
        }
        let mut proj_speed = int(l, "PROJ_SPEED").unwrap_or(0);
        if proj_speed == 0 && (max_range > 0 || second_max_range > 0) {
            proj_speed = 200;
        }
        let support = l
            .text("SUPPORT")
            .and_then(Cost::parse)
            .map(|c| c.0.into_iter().collect())
            .unwrap_or_default();
        let job_extra_time = l
            .text("JOB_EXTRA_TIME")
            .and_then(Scalar::parse)
            .map_or(0, |s| s.fraction(100));
        let research_premium_time = l
            .text("RESEARCH_PREMIUM_TIME")
            .and_then(Scalar::parse)
            .map_or(0, |s| s.fraction(256));
        // The next key `UnitType::init` reads, the same way (`:606`–`613`).
        let research_premium_cost = l
            .text("RESEARCH_PREMIUM_COST")
            .and_then(Scalar::parse)
            .map_or(0, |s| s.fraction(256));
        UnitCols {
            flags,
            obj_masks: l.text("OBJ_MASK").map_or(0, mask::parse),
            attack,
            hits: int(l, "HITS").unwrap_or(0),
            moves: int(l, "MOVES").unwrap_or(0),
            turn_speed: degrees_to_angle(int(l, "TURN_SPEED").unwrap_or(0)).0,
            los: int(l, "LOS").unwrap_or(0),
            science_los: int(l, "SCIENCE_LOS").unwrap_or(0),
            cost: cost_slots(l.text("COST")),
            support,
            progression: int(l, "PROGRESSION").unwrap_or(0),
            pop: int(l, "POP").unwrap_or(0),
            times: Times {
                job_time: int(l, "JOB_TIME").unwrap_or(0),
                research_premium_time,
                job_extra_time,
            },
            to_hit: int(l, "TO_HIT").unwrap_or(-1),
            attenuate: int(l, "ATTENUATE").unwrap_or(0).abs(),
            min_range,
            max_range,
            second_max_range,
            splash_area: int(l, "SPLASH").unwrap_or(0),
            splash_percent: int(l, "SPLASH_PERCENT").unwrap_or(100),
            ammo_per_att: int(l, "AMMO_PER_ATT").unwrap_or(0),
            recharge: int(l, "RECHARGE").unwrap_or(0),
            armor: int(l, "ARMOR").unwrap_or(0),
            proj_speed,
            uber_size: int(l, "UBER_SIZE").unwrap_or(1),
            // `UnitType::init@0061ab50:723`-`730`: `squad_size` is the
            // literal 1 and these two are `get_text_num(..., -1)`, so a
            // record with no `CREW_SIZE` would leave a unit with no
            // figures at all. Every one of `unitrules.xml`'s 364 records
            // carries the column.
            crew_size: int(l, "CREW_SIZE").unwrap_or(-1),
            target_size: int(l, "TARGET_SIZE").unwrap_or(0) * UNIT_BLOCK_RADIUS,
            // The original's default is `-1`, which would index
            // `circle_radius` out of its own array; every one of
            // `unitrules.xml`'s records carries the column, and a fixture
            // that does not gets the single centre point instead.
            circle_radius: int(l, "CIRCLE_RADIUS").unwrap_or(0).clamp(0, 10),
            block_radius: int(l, "BLOCK_RADIUS").unwrap_or(0) * UNIT_BLOCK_RADIUS,
            push_circles: int(l, "PUSH_CIRCLES").unwrap_or(-1).clamp(1, 100),
            push_size: if int(l, "PUSH_CIRCLES").unwrap_or(-1).clamp(1, 100) == 1 {
                int(l, "BLOCK_RADIUS").unwrap_or(-1)
            } else {
                int(l, "PUSH_SIZE").unwrap_or(-1).clamp(1, 100)
            } * UNIT_BLOCK_RADIUS,
            x_spacing: int(l, "X_SPACING").unwrap_or(0) * UNIT_FORMATION_SPACING,
            y_spacing: int(l, "Y_SPACING").unwrap_or(0) * UNIT_FORMATION_SPACING,
            guy_spacing: int(l, "GUY_SPACING").unwrap_or(0) * UNIT_GUY_SPACING,
            domain: domain_of(l.text("DOMAIN")),
            fly_high: int(l, "FLY_HIGH").unwrap_or(-1),
            fly_low: int(l, "FLY_LOW").unwrap_or(-1),
            siege: flags & 0x20000 != 0,
            // Pass 1, and therefore the record's own.
            from: key(r.text("FROM"), unit_names, "unit_key FROM", warnings),
            jump: key(r.text("JUMP"), unit_names, "unit_key JUMP", warnings),
            graft: key(r.text("GRAFT"), unit_names, "unit_key GRAFT", warnings),
            where_: key(r.text("WHERE"), build_names, "build_key WHERE", warnings),
            // `Categories::find_key(unit_cats, …)`: the `key` attribute of
            // `rules.xml`'s `<CATEGORIES id="unit_cats">`, −1 when unmatched.
            // by name: the file's own `CAT`; an unmatched one is −1, as
            // `Categories::find_key` answers.
            cat: find_name(unit_cats, l.text("CAT").unwrap_or("")).map_or(-1, |i| i as i32),
            carry: int(l, "CARRY").unwrap_or(0),
            research_premium_cost,
        }
    }
}

/// The columns of one `BUILDING` record, as `BuildType::init` reads them.
#[derive(Clone, Debug)]
struct BuildCols {
    flags: u32,
    obj_masks: u32,
    attack: i32,
    hits: i32,
    cost: [i32; RESOURCES],
    support: Vec<(Resource, i32)>,
    job_time: i32,
    garrison_max: i32,
    plunder: i32,
    plunder_good: Option<Resource>,
    x_size: i32,
    y_size: i32,
    behind_height: i32,
    /// `LOS`/`SCIENCE_LOS` — a building's own fog radius (`docs/VISION.md`
    /// §2.1).
    los: i32,
    science_los: i32,
    to_hit: i32,
    attenuate: i32,
    min_range: i32,
    max_range: i32,
    splash_area: i32,
    splash_percent: i32,
    ammo_per_att: i32,
    recharge: i32,
    armor: i32,
    proj_speed: i32,
    base_arrows: i32,
    most_shots: i32,
    /// `WONDER_VAL`, `BuildType::init@00632340:310` (`+0x2d0`).
    wonder_val: i32,
    /// `FLY_HIGH` and `FLY_LOW`, `BuildType::init@00632340:319`-`326`.
    fly_high: i32,
    fly_low: i32,
    from: Option<usize>,
    jump: Option<usize>,
}

impl BuildCols {
    fn read(
        _i: usize,
        r: &Record,
        build_names: &[String],
        warnings: &mut Vec<String>,
    ) -> BuildCols {
        let (min_range, max_range) = range_of(r.text("RANGE"));
        let mut support = Vec::new();
        for n in 0..2 {
            let word = r.text(&format!("SUPPORT{n}"));
            let value = int(r, &format!("SUPPORTVALUE{n}")).unwrap_or(0);
            if let Some(res) = word.and_then(resource_word) {
                support.push((res, value));
            }
        }
        BuildCols {
            flags: build::flags::parse(r.text("BUILD_FLAGS").unwrap_or("")),
            obj_masks: r.text("OBJ_MASKS").map_or(0, mask::parse),
            attack: int(r, "ATTACK").unwrap_or(0) * 10,
            hits: int(r, "HITS").unwrap_or(0),
            cost: cost_slots(r.text("COST")),
            support,
            job_time: int(r, "JOB_TIME").unwrap_or(0),
            garrison_max: int(r, "GARRISON_MAX").unwrap_or(0),
            plunder: int(r, "PLUNDER").unwrap_or(0),
            plunder_good: r.text("PLUNDER_GOOD").and_then(resource_word),
            x_size: int(r, "X_SIZE").unwrap_or(1),
            y_size: int(r, "Y_SIZE").unwrap_or(1),
            // `BuildType::init@00632340`: an empty `BEHIND_HEIGHT` is −1.
            behind_height: int(r, "BEHIND_HEIGHT").unwrap_or(-1),
            los: int(r, "LOS").unwrap_or(0),
            science_los: int(r, "SCIENCE_LOS").unwrap_or(0),
            to_hit: int(r, "TO_HIT").unwrap_or(-1),
            // **Signed, as `BuildType::init@00632340` keeps it** (item
            // 1112, `docs/COMBAT.md` §84.4): it stores `ATTENUATE` at
            // `+0x1f0` as read, where `UnitType::init@0061ab50` stores its
            // absolute value, and `Ammo::init`'s `to_hit + (−dist / 192) ×
            // +0x1f0` then *raises* a building's accuracy with distance.
            // run404's Radar round on 797 prints `accuracy 310`: 300 and
            // `−5 × −2`.
            attenuate: int(r, "ATTENUATE").unwrap_or(0),
            min_range,
            max_range,
            splash_area: int(r, "SPLASH_AREA").unwrap_or(0),
            splash_percent: int(r, "SPLASH_PERCENT").unwrap_or(100),
            ammo_per_att: int(r, "AMMO_PER_ATT").unwrap_or(0),
            recharge: int(r, "RECHARGE").unwrap_or(0),
            armor: int(r, "ARMOR").unwrap_or(0),
            proj_speed: int(r, "PROJ_SPEED").unwrap_or(200),
            base_arrows: int(r, "BASE_ARROWS").unwrap_or(0),
            most_shots: int(r, "MOST_SHOTS").unwrap_or(0),
            wonder_val: int(r, "WONDER_VAL").unwrap_or(-1),
            fly_high: int(r, "FLY_HIGH").unwrap_or(-1),
            fly_low: int(r, "FLY_LOW").unwrap_or(-1),
            from: key(r.text("FROM"), build_names, "build_key FROM", warnings),
            jump: key(r.text("JUMP"), build_names, "build_key JUMP", warnings),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **`Sim::is_hangar` is `can_carry(AIR)` on every building type**
    /// (item 5674, `docs/RECGAME.md` §272): `ObjectData::can_carry
    /// @00646c40` asks the Airbase, the Aircraft Carrier and the Missile
    /// Silo with the strict bit, which a building type answers by equality.
    /// The lineage test names the same two: nothing shipped is made `FROM`
    /// either.
    #[test]
    fn a_hangar_is_the_building_that_can_carry_aircraft() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = load(&inst).unwrap();
        let sim = loaded.sim(sim::Tuning::RON, sim::World::new(32, 32), 2);
        let types = &sim.tables.build_types;
        assert!(types.len() > 100, "the table is loaded");
        let mut hangars = Vec::new();
        for (t, bt) in types.iter().enumerate() {
            let id = BUILD0 + t;
            let name = &loaded.build_names[t];
            assert_eq!(bt.tree, Some(id), "{name}");
            let strict = [0x1bf, 0x15f, 0x208].map(|x| loaded.tree.is(id, x, true));
            let lineage = [0x1bf, 0x15f, 0x208].map(|x| loaded.tree.is(id, x, false));
            assert_eq!(strict, lineage, "{name}");
            assert_eq!(sim.is_hangar(t), strict.contains(&true), "{name}");
            if sim.is_hangar(t) {
                hangars.push(id);
            }
        }
        assert_eq!(hangars, [0x1bf, 0x208]);
    }

    /// **Which upgrades cross the two kinds of combat stance** (item 5670,
    /// `docs/RECGAME.md` §268): none. No `FROM`, `JUMP` or `GRAFT` edge, the
    /// ones `Leader::gain_tech`'s walk re-types along, joins a type with
    /// combat stances to one without, and the patriots a Senate re-types
    /// among themselves are all of one kind. To Arms and its undoing are what
    /// is left of `Unit::set_type`'s callers here, and both cross.
    #[test]
    fn no_upgrade_crosses_the_combat_stance_kinds() {
        use sim::units::stance::{StanceType, stance_type};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = load(&inst).unwrap();
        let combat = |u: usize| {
            let t = &loaded.unit_types[u];
            stance_type(t.cols.role, t.cols.unit_flags2, t.type_index) == StanceType::Combat
        };
        let at = |id: TypeId| loaded.unit_tree.iter().position(|&t| t == id);
        let mut edges = [0; 2];
        let mut crossing = Vec::new();
        for (u, &id) in loaded.unit_tree.iter().enumerate() {
            let def = &loaded.tree.types[id];
            for (a, b) in [
                (def.from.and_then(at), Some(u)),
                (Some(u), def.jump.and_then(at)),
                (def.graft.and_then(at), Some(u)),
            ] {
                let (Some(a), Some(b)) = (a, b) else { continue };
                edges[usize::from(combat(a))] += 1;
                if combat(a) != combat(b) {
                    crossing.push((
                        loaded.unit_types[a].type_index,
                        loaded.unit_types[b].type_index,
                        loaded.unit_names[a].as_str(),
                        loaded.unit_names[b].as_str(),
                    ));
                }
            }
        }
        crossing.sort_unstable();
        crossing.dedup();
        assert!(edges.iter().all(|&n| n > 10), "both kinds: {edges:?}");
        assert_eq!(crossing, []);
        let patriots: Vec<bool> = (0..loaded.unit_types.len())
            .filter(|&u| {
                let kind = &loaded.tree.types[loaded.unit_tree[u]].kind;
                kind.unit().is_some_and(|x| x.patriot)
            })
            .map(combat)
            .collect();
        assert!(patriots.len() > 1, "the patriots are loaded");
        assert!(patriots.iter().all(|&c| c == patriots[0]), "{patriots:?}");
        let kind = |ti: i32| {
            let u = loaded.unit_types.iter().position(|t| t.type_index == ti);
            combat(u.expect("the record"))
        };
        assert!(!kind(0x32), "the Citizen");
        assert!([66, 67, 68].into_iter().all(kind), "the Militia's line");
        eprintln!(
            "edges {edges:?}, patriots {} combat {}",
            patriots.len(),
            patriots[0]
        );
    }

    /// `Leader::gain_tech@006dcb60`'s Russian and Chinese range blocks
    /// (item 3113): the loader hands the tree one rule per block, gated on
    /// the nation's power, with the run of tech types the listing walks.
    #[test]
    fn the_russian_and_chinese_free_tech_blocks_are_loaded() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = load(&inst).unwrap();
        let rule = |power: usize, first: i32| {
            let id = loaded.tech_tree[(first - BASE_TECHTYPES) as usize];
            loaded
                .tree
                .free_rules
                .iter()
                .find(|r| r.gate == tech::Gate::Power(power) && r.candidates.first() == Some(&id))
                .unwrap_or_else(|| panic!("no rule for power {power} at {first:#x}"))
        };
        assert_eq!(rule(13, 0x254).candidates.len(), 4);
        assert_eq!(rule(14, 0x25b).candidates.len(), 3);
        assert_eq!(rule(14, 0x267).candidates.len(), 5);
        assert_eq!(rule(13, 0x254).enabled, 1);
        assert_eq!(rule(14, 0x267).enabled, 0);
    }

    /// The other nation range blocks of `gain_tech@006dcb60` (item 3124):
    /// the power, the run and the shape of each, and the Roman block's
    /// Fort-researched techs.
    #[test]
    fn the_other_nation_free_tech_blocks_are_loaded() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = load(&inst).unwrap();
        let rules = &loaded.tree.free_rules;
        let find = |power: usize, first: tech::TypeId| {
            rules
                .iter()
                .find(|r| {
                    r.gate == tech::Gate::Power(power) && r.candidates.first() == Some(&first)
                })
                .unwrap_or_else(|| panic!("no rule for power {power}"))
        };
        let tech_at = |x: i32| loaded.tech_tree[(x - BASE_TECHTYPES) as usize];
        let unit_at = |x: i32| loaded.unit_tree[(x - BASE_UNITTYPES) as usize];
        assert_eq!(find(7, tech_at(0x264)).candidates.len(), 3);
        assert_eq!(find(16, tech_at(0x24a)).candidates.len(), 3);
        assert_eq!(find(23, tech_at(0x24d)).candidates.len(), 4);
        assert_eq!(find(17, tech_at(0x25e)).candidates.len(), 3);
        assert_eq!(find(16, tech_at(0x24d)).enabled, 0);
        let lakota = find(19, unit_at(0xbb));
        assert_eq!(lakota.candidates.len(), 22);
        assert_eq!(lakota.shape, tech::Shape::TwoPreq);
        assert_eq!(find(18, unit_at(0x45)).candidates.len(), 13);
        assert_eq!(find(21, unit_at(0x105)).candidates.len(), 4);
        assert_eq!(find(16, unit_at(0x42)).candidates.len(), 3);
        let roman = rules
            .iter()
            .find(|r| r.gate == tech::Gate::Power(6))
            .expect("the Roman block");
        assert_eq!(roman.shape, tech::Shape::PreqMatchUnowned);
        assert!(!roman.candidates.is_empty(), "the Fort researches techs");
    }

    #[test]
    fn unit_flags_fold_letters_and_digits() {
        assert_eq!(unit_flags("lmah"), (1 << 11) | (1 << 12) | 1 | (1 << 7));
        assert_eq!(unit_flags("r") & 0x20000, 0x20000);
        assert_eq!(unit_flags("k"), 0x400);
        assert_eq!(unit_flags("y"), 0x0100_0000);
        // The patriots' `1` is bit 26, not 27 — the original's digit branch
        // shifts by 25 — and `0` is not a digit to it at all: it falls into
        // the letter branch and lands on bit 15.
        assert_eq!(unit_flags("1"), 1 << 26);
        assert_eq!(unit_flags("lmhcbp1"), 0x0400_9886);
        assert_eq!(unit_flags("0"), 1 << 15);
        assert_eq!(unit_flags(""), 0);
    }

    #[test]
    fn a_name_group_takes_the_first_record_s_columns() {
        let names: Vec<String> = ["Citizen", "Citizen", "Scholar", "General", "General", "Spy"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(name_group_leaders(&names), vec![0, 0, 2, 3, 3, 5]);
        // A repeat that is not adjacent starts its own group: the original
        // compares against the *running* leader, not a table of names.
        let names: Vec<String> = ["A", "B", "A"].iter().map(|s| s.to_string()).collect();
        assert_eq!(name_group_leaders(&names), vec![0, 1, 2]);
    }

    #[test]
    fn tech_kinds_by_position() {
        assert_eq!(tech_kind(0), Kind::Age(0));
        assert_eq!(tech_kind(6), Kind::Age(6));
        assert_eq!(
            tech_kind(7),
            Kind::Epoch {
                line: Line::Science,
                level: 0
            }
        );
        assert_eq!(
            tech_kind(34),
            Kind::Epoch {
                line: Line::Military,
                level: 6
            }
        );
        assert_eq!(tech_kind(35), Kind::Final);
        assert_eq!(tech_kind(39), Kind::Plain);
        assert_eq!(tech_kind(78), Kind::Plain);
        assert_eq!(tech_kind(79), Kind::Gov { tier: 0, column: 0 });
        assert_eq!(tech_kind(84), Kind::Gov { tier: 2, column: 1 });
    }

    #[test]
    fn ranges_without_a_dash_are_min_equals_max() {
        assert_eq!(range_of(Some("0-12rng")), (0, 12));
        assert_eq!(range_of(Some("3")), (3, 3));
        assert_eq!(range_of(None), (0, 0));
    }

    #[test]
    fn lineage_walks_from_and_graft() {
        // 0 ← 1 ← 2 (from), 3 grafts 1.
        let from = [None, Some(0), Some(1), None];
        let graft = [None, None, None, Some(1)];
        assert!(is_lineage(2, 0, &from, &graft));
        assert!(is_lineage(1, 1, &from, &graft));
        assert!(is_lineage(3, 1, &from, &graft));
        assert!(!is_lineage(3, 0, &from, &graft));
        assert!(!is_lineage(0, 2, &from, &graft));
    }

    #[test]
    fn tribe_mask_bits_are_lsb_first() {
        // Koreans are bit 16, the only one set here.
        assert_eq!(mask_bits(Some("000000010000000000000000")), 1 << 16);
        assert_eq!(mask_bits(None), u32::MAX);
    }

    #[test]
    fn type_index_round_trips_through_the_layout() {
        let l = Loaded {
            unit_types: vec![UnitType::default(); 3],
            build_types: vec![BuildType::default(); 2],
            tree: TechTree::new(),
            table: combat::Table::uniform(3),
            kinds: vec![],
            build_kinds: vec![],
            unit_names: vec![],
            build_names: vec![],
            tech_names: vec![],
            good_names: vec![],
            good_types: vec![],
            unit_type_names: vec![],
            unit_where: vec![],
            build_type_names: vec![],
            unit_tree: vec![6, 7, 8],
            build_tree: vec![9, 10],
            tech_tree: vec![11, 12],
            good_tree: (0..6).collect(),
            tech_show: vec![],
            build_cat: vec![],
            warnings: vec![],
            map_styles: vec![],
            wonder_wins: vec![],
            starting_resources: vec![],
            pop_wins: vec![],
            pop_limits: vec![],
            scores: vec![],
            econ_wins: vec![],
            time_limits: vec![],
            chairs: vec![],
            rush_minutes: vec![],
            cannon_times: vec![],
            scripts: vec![],
            gaia_lengths: Default::default(),
            gaia_variants: Default::default(),
            piece_lengths: Default::default(),
            gender_packed: Default::default(),
            piece_skeletons: Default::default(),
            piece_scorches: Default::default(),
            casualty_attachments: Default::default(),
            piece_tracks: Default::default(),
            piece_releases: Default::default(),
            plane_releases: Default::default(),
            pivot_restrictions: Default::default(),
            instant_hits: Default::default(),
            mountain_templates: Vec::new(),
            install_root: None,
            spells: vec![],
        };
        assert_eq!(l.type_index(0), 0);
        assert_eq!(l.type_index(6), BASE_UNITTYPES);
        assert_eq!(l.type_index(8), BASE_UNITTYPES + 2);
        assert_eq!(l.type_index(9), BASE_BUILDTYPES);
        assert_eq!(l.type_index(11), BASE_TECHTYPES);
        assert_eq!(l.unit_of_type_index(BASE_UNITTYPES + 1), Some(1));
        assert_eq!(l.unit_of_type_index(BASE_UNITTYPES + 3), None);
        assert_eq!(l.build_of_type_index(BASE_BUILDTYPES + 1), Some(1));
    }

    /// The install, when it is where the tools expect it. Tests that need it
    /// return early otherwise, so `cargo test` passes on a machine without
    /// the game; `cargo run -p rondata -- <install>` is the check with teeth.
    use crate::testenv::install;

    /// **Every name the simulation asks the tree for is the shipped type's**,
    /// by its table and its `TypeIndex` (`sim::ids::name::ASKED`): a name
    /// the install does not have answers `None` in every game, and one that
    /// names another rung answers for that one.
    #[test]
    fn every_name_the_simulation_asks_is_the_shipped_type_s() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let wrong: Vec<String> = sim::ids::name::ASKED
            .iter()
            .filter_map(|&n| {
                let got = l.tree.named(n).map(|t| l.type_index(t));
                (got != Some(n.index() as i32)).then(|| {
                    format!(
                        "{:?} {:?}: {got:x?}, not {:#x}",
                        n.of(),
                        n.text(),
                        n.index()
                    )
                })
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(sim::ids::name::ASKED.len(), 27);
        // The map's own list, asked of a good's `PREQ0` and not of a table.
        let ages: Vec<Option<usize>> = crate::mapgen::LATE_AGES
            .iter()
            .map(|a| l.tech_named(a))
            .collect();
        assert_eq!(
            ages,
            [2, 3, 4, 5, 6].map(Some),
            "{:?}",
            crate::mapgen::LATE_AGES
        );
    }

    /// **No name this crate writes is looked up in silence**: outside the
    /// tests a string literal reaches a name table through the loader's
    /// `asked_*` closures alone. A line may say `by name:` and why its miss
    /// is right in the four above it.
    #[test]
    fn no_literal_is_looked_up_in_silence() {
        const QUIET: [&str; 6] = [
            "uname(\"",
            "bname(\"",
            "unit_named(\"",
            "build_named(\"",
            "tech_named(\"",
            "_names[i].eq_ignore_ascii_case(\"",
        ];
        let silent = |text: &str| -> Vec<usize> {
            let text = text.split("#[cfg(test)]\nmod tests {").next().unwrap();
            let lines: Vec<&str> = text.lines().collect();
            (0..lines.len())
                .filter(|&k| {
                    let in_find = lines[k]
                        .split_once("find_name(")
                        .and_then(|(_, r)| r.split(')').next())
                        .is_some_and(|args| args.contains('"'));
                    in_find || QUIET.iter().any(|q| lines[k].contains(q))
                })
                .filter(|&k| !lines[k].trim_start().starts_with("//"))
                .filter(|&k| {
                    !lines[k.saturating_sub(4)..=k]
                        .iter()
                        .any(|l| l.contains("by name:"))
                })
                .map(|k| k + 1)
                .collect()
        };
        assert_eq!(silent("let a = 1;\nlet x = uname(\"ICBM\");\n"), [2]);
        assert_eq!(
            silent("// by name: a mod may lack it.\nlet x = uname(\"ICBM\");\n"),
            [] as [usize; 0]
        );
        let mut hits = Vec::new();
        for (file, text) in [
            ("load.rs", include_str!("load.rs")),
            ("mapgen.rs", include_str!("mapgen.rs")),
            ("golden.rs", include_str!("golden.rs")),
            ("artdata.rs", include_str!("artdata.rs")),
            ("rules_section.rs", include_str!("rules_section.rs")),
            ("input.rs", include_str!("input.rs")),
        ] {
            hits.extend(silent(text).into_iter().map(|l| format!("{file}:{l}")));
        }
        assert!(hits.is_empty(), "a literal looked up in silence: {hits:?}");
    }

    #[test]
    fn the_shipped_tables_load_without_a_warning() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.unit_types.len(), 364);
        assert_eq!(l.build_types.len(), 129);
        assert_eq!(l.tech_names.len(), 85);
        assert_eq!(l.good_names.len(), 50);
        assert_eq!(l.tree.types.len(), 50 + 364 + 129 + 85);
    }

    /// **Every attacking type counts in its trainer's group** (item 3335,
    /// `docs/COSTS.md` "The ramp"): `Leader::track_unit_type` and
    /// `track_queued` gate the group counters on attack alone, and only the
    /// read asks for the progression's group bit. The War Elephant
    /// (`PROGRESSION 2`) is in the Stable's group beside the Horse Archer
    /// (`3`), and only the second reads the group back.
    #[test]
    fn an_elephant_counts_toward_a_horse_archer_s_ramp() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let ty = |ti: usize| &l.unit_types[ti - 0x32];
        let (elephant, archer) = (ty(261), ty(187));
        assert!(elephant.group.is_some());
        assert_eq!(elephant.group, archer.group, "both the Stable's");
        assert!(!elephant.price.progression.by_group());
        assert!(archer.price.progression.by_group());
    }

    /// **Each building's `CAT`, the citizen's page** (item 4337,
    /// `docs/CLIENT_INPUT.md` §32.6): `building_cats`' `E`, `M` and `W`
    /// resolve to 0, 1 and 2 and no record is unmatched; the shipped file's
    /// 129 records split 18, 93 and 18.
    #[test]
    fn every_building_has_a_page() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        assert_eq!(l.build_cat.len(), l.build_types.len());
        let n = |c: i32| l.build_cat.iter().filter(|&&x| x == c).count();
        assert_eq!((n(-1), n(0), n(1), n(2)), (0, 18, 93, 18));
    }

    /// **The Red Fort answers `RedFort`, and the range answers `wonder`**
    /// (item 5065, `docs/RECGAME.md` §20.5.4). `World::compute_reg_territory@006b0bb0`'s
    /// fort arm adds 4 to a fort source that answers `is(REDFORT 0x216)`;
    /// the wonder shortcut in `ident_of` sent record 120 to `Wonder`, so
    /// run1978's who 0 Red Fort (on 15384) priced its cells at bonuses 16
    /// where theirs priced them at 20, and region 1's tail parted on
    /// 15394. Every other record of `0x20e..=0x21e` but the Forbidden City
    /// stays `Wonder`, and all seventeen are `wonder` — the range
    /// `TypeData::is_wonder_type@00470780` and `BuildData::is_wonder@00472320`
    /// read.
    #[test]
    fn the_red_fort_answers_its_own_ident_and_the_wonder_range() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let rec = |ti: i32| (ti - 0x19e) as usize;
        assert_eq!(l.build_types[rec(0x216)].ident, Ident::RedFort, "REDFORT");
        assert_eq!(
            l.build_types[rec(0x213)].ident,
            Ident::ForbiddenCity,
            "FORBIDDENCITY"
        );
        assert!(
            build::is_fort(&l.build_types, rec(0x216)),
            "a Red Fort is a fort"
        );
        for ti in 0x20e..=0x21e {
            let b = &l.build_types[rec(ti)];
            assert!(b.wonder, "{ti:#x} is in the wonder range");
            if ti != 0x213 && ti != 0x216 {
                assert_eq!(b.ident, Ident::Wonder, "{ti:#x}");
            }
        }
        let t = sim::Tuning::RON;
        let b = sim::territory::PlayerBorders::plain(&t);
        let at = |red_fort| {
            sim::territory::fort_source(
                &t,
                0,
                &b,
                &sim::territory::Fort {
                    pos: sim::world::Pos { x: 0, y: 0 },
                    red_fort,
                },
            )
            .bonuses
        };
        assert_eq!(at(true) - at(false), t.red_fort_borders);
    }

    /// **`BuildTypeData::to` skips a hero-masked record** (item 1326,
    /// `docs/CITIES.md` §13 item 14): the Forbidden City (record 117, `FROM`
    /// the Small City) and the Red Fort (120, `FROM` the Fort) carry
    /// `obj_masks` `0x4000000`, which `BuildType::init` tests before its
    /// store (`00632da8`–`00632dbe`). So the Small City's successor is the
    /// Large City and the Fort's the Castle, and `get_buildings(VILLAGE)`
    /// counts a Large City.
    #[test]
    fn a_hero_masked_wonder_is_nobody_s_to() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let rec = |ti: i32| (ti - 0x19e) as usize;
        assert_eq!(
            l.build_types[rec(0x19e)].to,
            Some(rec(0x19f)),
            "VILLAGE → TOWN"
        );
        assert_eq!(
            l.build_types[rec(0x19f)].to,
            Some(rec(0x1a0)),
            "TOWN → METROPOLIS"
        );
        assert_eq!(
            l.build_types[rec(0x1bb)].to,
            Some(rec(0x1bc)),
            "FORTX → CASTLE"
        );
        assert_eq!(l.build_types[rec(0x213)].to, None, "FORBIDDENCITY");
        assert_eq!(l.build_types[rec(0x216)].to, None, "REDFORT");
        for (r, b) in l.build_types.iter().enumerate() {
            assert!(
                b.to != Some(rec(0x213)) && b.to != Some(rec(0x216)),
                "record {r} links a hero-masked wonder as its successor"
            );
        }
    }

    /// **An anti-air building's cycle and a building's signed `ATTENUATE`**
    /// (item 1112, `docs/COMBAT.md` §84): the Radar Air Defense takes the
    /// `<UNIT>`'s 20 and 10 frames and its one release on frame 2, and the
    /// measured launch; the Lookout and the Observation Post take no cycle;
    /// the Radar's `ATTENUATE` is −5 as read, where a unit's is its absolute
    /// value (`BuildType::init` against `UnitType::init`).
    #[test]
    fn the_radar_air_defense_winds_up_on_its_unit_s_packet() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let cycle = |t: i32| {
            let b = l.build_of_type_index(t).unwrap();
            l.tree.types[l.build_tree[b]].wall_cycle.clone()
        };
        assert_eq!(
            cycle(sim::air::RADAR),
            Some(sim::air::WallCycle {
                wind: 20,
                swing: 10,
                // Item 4175: the release's piece, `FlakShell` at 14.
                releases: vec![(2, 0, false, 60163, false)],
                launch: vec![(0, (136, -136, 227))],
            })
        );
        // Item 5112 (`docs/RECGAME.md` §34): the Air Defense Gun's one
        // release, the Radar's `FlakShell` on node 0 at frame 2, leaves
        // from run2226's measured row, (+101, −101, +187): row 112's
        // `6/2090` at (7296, 38208), `z` 71, fires from (7397, 38107, 258)
        // on 8042. Ours had no row and left from the building's centre.
        assert_eq!(
            cycle(sim::air::AIRDEFENSE),
            Some(sim::air::WallCycle {
                wind: 20,
                swing: 10,
                releases: vec![(2, 0, false, 60163, false)],
                launch: vec![(0, (101, -101, 187))],
            })
        );
        // Every node an anti-air cycle releases from has its row: a node
        // without one leaves from the building's centre, a seam no walk
        // counts (`Sim::wall_round`).
        for t in [sim::air::AIRDEFENSE, sim::air::RADAR, sim::air::SAM] {
            let c = cycle(t).unwrap();
            for r in &c.releases {
                assert!(
                    c.launch.iter().any(|l| l.0 == r.1),
                    "type {t:#x}'s node {} has no launch row",
                    r.1
                );
            }
        }
        assert!(cycle(sim::air::SAM).is_some_and(|c| c.releases.len() == 3));
        // Item 4604: the SAM Rocket is `missile="1"`, and each of its three
        // nodes has run1797's launch row; the Radar's `FlakShell` is not.
        let sam = cycle(sim::air::SAM).unwrap();
        assert!(sam.releases.iter().all(|r| r.4), "{:?}", sam.releases);
        assert_eq!(
            sam.launch,
            vec![(0, (55, 6, 209)), (1, (16, -16, 223)), (2, (-7, -55, 209))]
        );
        assert_eq!(cycle(sim::air::LOOKOUT), None);
        assert_eq!(cycle(sim::air::OBSERVATIONPOST), None);
        let radar = l.build_of_type_index(sim::air::RADAR).unwrap();
        let p = l.build_types[radar].combat.as_ref().unwrap();
        assert_eq!((p.to_hit, p.attenuate), (300, -5));
        assert!(l.unit_types.iter().all(|u| u.combat.attenuate >= 0));
    }

    /// One figure's hit, in sixteenths, from the loaded profiles — `get_damage`
    /// then `scale` as `Object::do_damage` runs them (`docs/COMBAT.md` §6–§7),
    /// with the target facing `facing` and the attack arriving along `angle`.
    fn hit_sixteenths(l: &Loaded, a: usize, t: usize, facing: i32, angle: i32) -> i32 {
        use sim::combat::{Modifiers, Side, TypeRef, scale};
        use sim::movement::Angle;
        let ap = &l.unit_types[a].combat;
        let tp = &l.unit_types[t].combat;
        let at = Side {
            unit: true,
            attacks: true,
            ..Side::default()
        };
        let tt = Side {
            unit: true,
            attacks: tp.attack != 0,
            facing: Angle(facing),
            ..Side::default()
        };
        let pct = l.table.pct_of(TypeRef::Unit(a), TypeRef::Unit(t));
        let dmg = combat::get_damage(
            &Tuning::RON,
            ap,
            at,
            tp,
            tt,
            ap.attack,
            tp.armor,
            pct,
            Angle(angle),
            false,
            0,
            &Modifiers::default(),
        );
        let s = scale(dmg, 0x100, true, false, ap.ammo_per_att, ap.uber_size);
        s.whole * 16 + s.frac
    }

    /// The combat run's numbers, predicted before the log was read and then
    /// observed hit for hit (run17, 2026-08-24; `docs/COMBAT.md`, "Behavioural
    /// check"): a hoplite figure on a Supply Wagon is 122 sixteenths from
    /// every bearing (the wagon is CIVILIAN, so step 19 never runs); on a
    /// hoplite it is 48 from the front, 85 from the rear (level 1, ×1.5) and
    /// 117 from the side (level 2, ×2.0); a slinger's stone is 32/58/85 on
    /// a hoplite and 53 on a scout or a wagon. `hits.py` on
    /// `gamelog-run17-combat.txt` shows exactly these values and no others
    /// among the unit-on-unit rises (a frame with two strikes shows their sum).
    #[test]
    fn run17_s_hits_are_the_formula_s() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let hop = l.unit_named("Hoplites").unwrap();
        let wag = l.unit_named("Supply Wagon").unwrap();
        let sl = l.unit_named("Slingers").unwrap();
        let sc = l.unit_named("Scout").unwrap();
        const FACING: i32 = 0x5555_5555; // a cheat-placed unit's 120°
        let rear = FACING;
        let side = FACING.wrapping_add(0x4000_0000);
        let front = FACING.wrapping_add(i32::MIN);
        let hit = |a, t, angle| hit_sixteenths(&l, a, t, FACING, angle);
        assert_eq!(
            (
                hit(hop, wag, rear),
                hit(hop, wag, side),
                hit(hop, wag, front)
            ),
            (122, 122, 122)
        );
        assert_eq!(
            (
                hit(hop, hop, front),
                hit(hop, hop, rear),
                hit(hop, hop, side)
            ),
            (48, 85, 117)
        );
        assert_eq!(
            (hit(sl, hop, front), hit(sl, hop, rear), hit(sl, hop, side)),
            (32, 58, 85)
        );
        assert_eq!((hit(sl, sc, front), hit(sl, wag, rear)), (53, 53));
    }

    /// **The attrition block's hero is the General** (item 4679,
    /// `docs/ATTRITION.md` check 8): `Unit::process_attrition@005e11a0`
    /// asks vslot `0xc4`, `UnitData::is_hero`, the type's `unit_flags2 &
    /// 0x20`, which `UnitType::init_final_flags` sets for `is(GENERAL)`.
    /// The General has no base attack, so read as an ordinary type it would
    /// fall to the zero-attack exemption; as a hero it skips the inner tests
    /// and bleeds.
    #[test]
    fn the_general_is_the_attrition_block_s_hero_and_is_not_exempt() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let g = sim::ids::ty::GENERAL - 0x32;
        assert_eq!(l.unit_names[g], "General");
        let t = &l.unit_types[g];
        assert_eq!(t.combat.attack, 0, "the General has no base attack");
        assert!(!t.kind.exempt_kind, "the General bleeds as a hero");
    }

    #[test]
    fn the_citizen_loads_as_the_harness_transcribed_it() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let c = &l.unit_types[0];
        assert_eq!(l.unit_names[0], "Citizen");
        assert_eq!(c.hits, 40);
        assert_eq!(c.times.job_time, 50);
        assert_eq!(c.times.research_premium_time, 512);
        assert_eq!(c.times.job_extra_time, 10);
        assert_eq!(c.price.base[Resource::Food.index()], 2);
        assert_eq!(c.price.support[0], Some((Resource::Food, 1)));
        assert_eq!(c.price.support[1], None);
        assert_eq!(c.price.class, RampClass::Worker);
        assert_eq!(c.price.pop, 1);
        assert_eq!(c.combat.attack, 40);
        assert_eq!(c.moves, 25);
        assert!(c.garrison.fortify);
        assert_eq!(c.garrison.trained_at, l.build_named("Small City"));
        assert!(!c.kind.exempt_kind);
        // An attacking type counts in its trainer's group whatever its
        // progression (item 3335): the Citizen's attack is 40.
        assert_eq!(c.group, Some(0));
        // Hoplites: attack 13 -> 130, a Barracks unit in a jump chain.
        let h = l.unit_named("Hoplites").unwrap();
        let ht = &l.unit_types[h];
        assert_eq!(ht.combat.attack, 130);
        assert_eq!(ht.combat.armor, 4);
        assert_eq!(ht.price.class, RampClass::Military);
        assert_eq!(ht.group, l.build_named("Barracks"));
        assert_eq!(ht.price.support[0], Some((Resource::Food, 1)));
        assert_eq!(ht.price.support[1], Some((Resource::Metal, 1)));
        let tree = &l.tree;
        let hd = &tree.types[l.unit_tree[h]];
        assert_eq!(hd.jump, Some(l.unit_tree[l.unit_named("Phalanx").unwrap()]));
        // The implicit Military epoch: Hoplites name no prerequisite, so
        // none is implied; Phalanx names the Classical Age and gets The Art
        // of War as its second.
        let p = l.unit_named("Phalanx").unwrap();
        let pd = &tree.types[l.unit_tree[p]];
        assert_eq!(pd.preq[0], Preq::Of(l.tech_tree[0]));
        assert_eq!(
            pd.preq[1],
            Preq::Of(l.tech_tree[l.tech_named("The Art of War").unwrap()])
        );
        // Pikemen name the Phalanx as their FROM, so the Phalanx's upgrade
        // back-link is the Pikemen; the Hoplites' is the Phalanx.
        assert_eq!(
            pd.upgrade,
            Some(l.unit_tree[l.unit_named("Pikemen").unwrap()])
        );
        // The Hoplites' own back-link is whichever record named them last:
        // `U[from].upgrade = this` in record order, as `UnitType::init` does.
        let up = hd.upgrade.unwrap();
        assert_eq!(tree.types[up].from, Some(l.unit_tree[h]));
        // And the keys resolve by TYPENAME: `FROM Marines` is the
        // Continental Marines.
        let cm = l.unit_named("Continental Marines").unwrap();
        assert_eq!(l.unit_type_names[cm], "Marines");
        assert_eq!(l.unit_named("Marines"), Some(cm));
    }

    /// `masks.txt`'s shape: `#name`, then `x, y`, then the grid — and the
    /// second grid some sections carry after a blank line is **not** read,
    /// because `init_build_mask` takes `x × y` items and stops.
    #[test]
    fn masks_txt_reads_the_first_grid_of_each_section() {
        let text = "\
;
; Upper left is \"North\", Upper right is \"East\"
;

#2x2 solid
2, 2
1, 1
1, 1

#4x4 gather
4, 4
0, 0, 0, 0
0, 0, 0, 0
0, 0, 0, 0
0, 0, 0, 0

0, 0, 0, 0
0, 1, 1, 0
0, 1, 1, 0
0, 0, 0, 0

#3x3 extra space
3, 3
1, 1, 0
1, 1, 0
0, 0, 0
";
        let m = parse_masks_txt(text);
        assert_eq!(m.len(), 3, "three sections, and the comment is not one");
        assert_eq!(m[0].0, "2x2 solid");
        assert_eq!(m[0].1.cells, vec![1, 1, 1, 1]);
        assert_eq!(m[1].0, "4x4 gather");
        assert_eq!(m[1].1.cells, vec![0; 16], "the second grid is not read");
        assert_eq!(m[2].0, "3x3 extra space");
        assert_eq!(m[2].1.cells, vec![1, 1, 0, 1, 1, 0, 0, 0, 0]);
        assert_eq!((m[2].1.x, m[2].1.y), (3, 3));
    }

    /// The graphics table names the mask, and the rules row names the
    /// graphic: `<BUILD name="GRAPH-TRIBE-AGEn" mask="…">`, with the Farm
    /// written as its own tag instead.
    #[test]
    fn graphic_masks_are_keyed_by_the_graph() {
        let text = r#"<?xml version="1.0"?>
<ROOT><BUILDINGS>
  <FARM texture="x"><DEFAULT><AGE0 mask="4x4 gather S"/></DEFAULT></FARM>
  <BUILD name="WOODCUTTER-DEFAULT-AGE0" mask="2x2 gather"/>
  <BUILD name="WOODCUTTER-DEFAULT-AGE3" mask="2x2 gather"/>
  <BUILD name="MINE-DEFAULT-AGE0" mask="2x2 solid"/>
</BUILDINGS></ROOT>"#;
        let doc = roxmltree::Document::parse(text).unwrap();
        let g = parse_graphic_masks(&doc);
        assert_eq!(
            g,
            vec![
                ("FARM".to_string(), "4x4 gather S".to_string()),
                ("WOODCUTTER".to_string(), "2x2 gather".to_string()),
                ("MINE".to_string(), "2x2 solid".to_string()),
            ]
        );
    }

    /// Against the shipped files: every building type gets a template of its
    /// own size, and the three that matter are what `masks.txt` says.
    ///
    /// The Woodcutter's Camp blocking **nothing** is the whole point — a
    /// citizen returning to it stands on its own footprint, which is where
    /// `find_nearby_spot` puts it and where this crate refused to
    /// (`docs/ORDERS.md` §10, item 44).
    #[test]
    fn every_building_type_takes_its_graphic_s_blocking_template() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let missing: Vec<&str> = l
            .build_types
            .iter()
            .enumerate()
            .filter(|(_, b)| b.block_mask.len() != (b.x_size * b.y_size).max(0) as usize)
            .map(|(n, _)| l.build_names[n].as_str())
            .collect();
        assert!(missing.is_empty(), "no blocking template: {missing:?}");
        let of = |name: &str| {
            l.build_types[l.build_named(name).unwrap()]
                .block_mask
                .clone()
        };
        assert_eq!(of("Woodcutter's Camp"), vec![0, 0, 0, 0], "2x2 gather");
        assert_eq!(of("Mine"), vec![1, 1, 1, 1], "2x2 solid");
        assert_eq!(of("Farm"), vec![0u8; 16], "4x4 gather S");
        // `7x7 extra space`: the last row and the last column are free, so a
        // city's 7×7 footprint blocks 6×6.
        let city = of("Small City");
        assert_eq!(city.len(), 49);
        assert!(city[..6].iter().all(|&b| b == 1));
        assert_eq!(city[6], 0, "the last column");
        assert!(city[42..].iter().all(|&b| b == 0), "the last row");
    }

    #[test]
    fn the_buildings_load_their_lineages_and_flags() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let small = l.build_named("Small City").unwrap();
        let large = l.build_named("Large City").unwrap();
        let major = l.build_named("Major City").unwrap();
        assert_eq!(l.build_types[small].ident, Ident::Village);
        assert_eq!(l.build_types[large].from, Some(small));
        // The last FROM writer wins, as in `BuildType::init` — but the
        // Forbidden City, which names the Small City after the Large City
        // does, is hero-masked and writes nothing (item 1326).
        let forbidden = l.build_named("Forbidden City").unwrap();
        assert_eq!(l.build_types[forbidden].from, Some(small));
        assert_eq!(l.build_types[small].to, Some(large));
        assert_eq!(l.build_types[large].to, Some(major));
        assert_eq!(l.build_types[small].x_size, 7);
        assert_eq!(l.build_types[small].hits, 1200);
        assert_eq!(l.build_types[small].garrison_max, 10);
        assert!(l.build_types[small].has(build::flags::NO_CITY));
        assert_eq!(
            l.build_types[small].price.support[0],
            Some((Resource::Food, 50))
        );
        assert_eq!(
            l.build_types[small].price.support[1],
            Some((Resource::Timber, 50))
        );
        let barracks = l.build_named("Barracks").unwrap();
        assert_eq!(l.build_types[barracks].plunder_value, 40);
        assert_eq!(
            l.build_types[barracks].plunder_good,
            Some(Resource::Food.index())
        );
        assert_eq!(l.build_types[barracks].job_time, 420);
        let keep = l.build_named("Keep").unwrap();
        assert!(build::is_tower(&l.build_types, keep));
        let castle = l.build_named("Castle").unwrap();
        assert!(build::is_fort(&l.build_types, castle));
        assert!(l.build_types[l.build_named("Pyramids").unwrap()].wonder);
        assert!(!l.build_types[barracks].wonder);
        assert_eq!(
            l.build_types[small].combat.unwrap().build_class,
            BuildClass::City
        );
        assert_eq!(
            l.build_types[barracks].combat.unwrap().build_class,
            BuildClass::MilitaryTrainer
        );
    }

    /// **Every nation's graft table, against the original's own.** run3's
    /// `DUMP_ALL` prints `Tribe::log_data`'s `graft[i]` for all 24
    /// nations, 352 entries each, at the start of a game — after
    /// `UnitType::init`'s passes and `Types::finalize_grafting`, which is
    /// the table every `get_graft` reads. [`tribe_grafts`] must answer all
    /// 8,448 entries. It was identity before item 706, and the British
    /// free archer came out Bowmen where the original trains Longbowmen.
    #[test]
    fn every_nation_s_graft_table_is_run3_s() {
        let Some(i) = install() else { return };
        let Some(path) = crate::testenv::dump("gamelog-run3-fulldump-types.txt") else {
            eprintln!("skipping: no gamelog-run3-fulldump-types.txt (set RON_GAMELOG_DIR)");
            return;
        };
        let text = crate::read(std::path::Path::new(&path)).unwrap();
        // `tribe N`, then the header's six scalars, then `graft[i] v` × 352.
        let mut theirs: Vec<(i64, Vec<usize>)> = Vec::new();
        let mut open: Option<(i64, Vec<usize>)> = None;
        for line in text.lines() {
            let l = line.trim();
            if let Some(v) = l.strip_prefix("tribe ") {
                if let Some(t) = open.take().filter(|t| t.1.len() == 352) {
                    theirs.push(t);
                }
                open = v.parse().ok().map(|n| (n, Vec::new()));
            } else if let Some(v) = l.strip_prefix("graft[i] ")
                && let Some(t) = open.as_mut()
            {
                t.1.push(v.parse().unwrap());
            }
            if theirs.len() == 24 {
                break;
            }
        }
        if let Some(t) = open.filter(|t| t.1.len() == 352) {
            theirs.push(t);
        }
        let theirs: Vec<Vec<usize>> = theirs.into_iter().take(24).map(|t| t.1).collect();
        assert_eq!(theirs.len(), 24, "run3 prints all 24 nations' tables");

        let l = load(&i).unwrap();
        let mut off = Vec::new();
        for (n, table) in theirs.iter().enumerate() {
            for (k, &v) in table.iter().enumerate() {
                let t = l.unit_tree[k];
                let ours = l.tree.tribes[n].graft[t].unwrap_or(t);
                if ours != v {
                    off.push(format!("tribe {n} graft[{t}]: ours {ours} theirs {v}"));
                }
            }
        }
        assert!(
            off.is_empty(),
            "{} of 8448 entries part:\n{}",
            off.len(),
            off.join("\n")
        );
        // The entry item 706 turned on: the British (11) train Longbowmen
        // (unit record 127) when asked for Archers (121).
        assert_eq!(theirs[11][121], l.unit_tree[127]);
    }

    #[test]
    fn the_tree_files_ages_epochs_and_governments() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let t = &l.tree;
        assert_eq!(t.ages[0], Some(l.tech_tree[0]));
        assert_eq!(t.ages[6], Some(l.tech_tree[6]));
        assert_eq!(t.epochs[Line::Science.index()][0], Some(l.tech_tree[7]));
        assert_eq!(t.epochs[Line::Military.index()][0], Some(l.tech_tree[28]));
        assert_eq!(t.govs[0][0], Some(l.tech_tree[79]));
        assert_eq!(t.govs[2][1], Some(l.tech_tree[84]));
        assert_eq!(
            t.roles.senate,
            Some(l.build_tree[l.build_named("Senate").unwrap()])
        );
        let democracy = l.tech_tree[l.tech_named("Democracy").unwrap()];
        assert_eq!(
            t.roles.democracy_preqs,
            [Some([Preq::Of(democracy), Preq::None, Preq::None]); 2]
        );
        assert_eq!(t.roles.fort_line.len(), 8);
        assert_eq!(t.roles.final_needs.len(), 5);
        // Item 5172: `VIRTUAL_REALITY_BONUS` asks the final `0x245`,
        // Global Prosperity in the shipped file.
        let prosperity = l.tech_tree[l.tech_named("Global Prosperity").unwrap()];
        assert_eq!(t.roles.virtual_reality_preq, Some(prosperity));
        assert_eq!(l.type_index(prosperity), 0x245);
        // Item 5600: `GLOBAL_GOVERNMENT_BONUS` asks the final `0x244`,
        // World Government in the shipped file.
        let world = l.tech_tree[l.tech_named("World Government").unwrap()];
        assert_eq!(t.roles.global_government_preq, Some(world));
        assert_eq!(l.type_index(world), 0x244);
        // Every role read by one name resolves, to its own `TypeIndex`.
        for (role, index) in [
            (t.roles.machinegun, 0x7b),
            (t.roles.rifleman, 0x64),
            (t.roles.infantry, 0x66),
            (t.roles.mechinfantry, 0x68),
            (t.roles.nuclearmissile, 0x13b),
            (t.roles.icbm, 0x13c),
        ] {
            assert_eq!(l.type_index(role.expect("a role by name")), index);
        }
        assert_eq!(t.roles.german_industry.len(), 9);
        assert_eq!(t.tribes.len(), 24);
        // The Barracks needs The Art of War, and the tree id maps back.
        let b = l.build_named("Barracks").unwrap();
        let bd = &t.types[l.build_tree[b]];
        assert_eq!(
            bd.preq[0],
            Preq::Of(l.tech_tree[l.tech_named("The Art of War").unwrap()])
        );
        assert_eq!(l.type_index(l.build_tree[b]), BASE_BUILDTYPES + b as i32);
        assert_eq!(l.type_index(l.unit_tree[0]), BASE_UNITTYPES);
    }

    #[test]
    fn the_wonder_gated_free_tech_blocks_are_loaded() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let t = &l.tree;
        let wonder = |k: usize| t.roles.wonder_line[k];
        let on = |k: usize| -> Vec<_> {
            t.free_rules
                .iter()
                .filter(|r| r.gate == sim::tech::Gate::Wonder(wonder(k)))
                .collect()
        };
        // Red Fort: both constants ship at 1; the other three ship at 0.
        let red = on(sim::tech::wonder::RED_FORT);
        assert_eq!(red.len(), 2);
        assert!(
            red.iter()
                .all(|r| r.enabled == 1 && r.candidates.len() == 3)
        );
        assert_eq!(on(sim::tech::wonder::HANGING_GARDENS).len(), 3);
        assert_eq!(on(sim::tech::wonder::COLOSSEUM).len(), 1);
        assert_eq!(on(sim::tech::wonder::TIKAL).len(), 1);
        assert!(
            on(sim::tech::wonder::TIKAL)[0].candidates.len() == 3
                && on(sim::tech::wonder::TIKAL)[0].enabled == 0
        );
        // The Statue of Liberty (item 5183): land units and the Airbase's
        // aircraft, below `0x192`, on by `LIBERTY_FREE_UPGRADES` (1). The
        // Advanced Fighter (301) and the Stealth Bomber (306) are run2358's
        // 11116, and the Helicopter (310) is the Airbase's too; a ship and
        // the types past `0x192` are not.
        let liberty = on(sim::tech::wonder::STATUE_OF_LIBERTY);
        assert_eq!(liberty.len(), 1);
        assert_eq!(liberty[0].shape, sim::tech::Shape::Liberty);
        assert_eq!(liberty[0].enabled, 1);
        let unit = |ti: i32| l.unit_tree[(ti - BASE_UNITTYPES) as usize];
        let named = |ti: i32| t.types[unit(ti)].name.clone();
        assert_eq!(named(301), "Advanced Fighter");
        assert_eq!(named(306), "Stealth Bomber");
        // `gain_tech`'s entry names three types by number (item 5587).
        let named_by_index = t.roles.fighter_bombers.expect("the three aircraft");
        assert_eq!(
            named_by_index.map(|u| t.types[u].name.as_str()),
            ["Fighter Bomber", "Jet Fighter", "Jet Fighter Bomber"]
        );
        for ti in [301, 306, 310, 273] {
            assert!(liberty[0].candidates.contains(&unit(ti)), "{}", named(ti));
        }
        for ti in 0x192..BASE_BUILDTYPES {
            assert!(!liberty[0].candidates.contains(&unit(ti)), "{}", named(ti));
        }
        let sea = (BASE_UNITTYPES..0x192).find(|&ti| {
            l.unit_types[(ti - BASE_UNITTYPES) as usize].kind.domain
                == sim::territory::attrition::Domain::Sea
        });
        let sea = sea.expect("a ship");
        assert!(
            !liberty[0].candidates.contains(&unit(sea)),
            "{}",
            named(sea)
        );
    }

    /// **`Leader::gain_tech` step 13's five unit blocks, from the install**
    /// (`docs/TECH.md` §13). The one that matters is the British: on
    /// gaining the Classical Age a British player is handed **Archers**
    /// free, and that is what converts run53's three Bowmen on frame 6736.
    #[test]
    fn the_nation_free_upgrade_blocks_name_the_units_they_hand_out() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let t = &l.tree;
        assert_eq!(
            t.free_rules.len(),
            28,
            "the five predicate blocks, the French range block, item 3113's three, item 3124's eleven, item 3194's seven wonder blocks and item 5183's Statue of Liberty"
        );
        let by_gate = |power: usize| {
            t.free_rules
                .iter()
                .find(|r| r.gate == sim::tech::Gate::Power(power))
                .expect("a block for this nation")
        };
        let named = |n: &str| l.unit_tree[l.unit_named(n).unwrap()];
        // British (11), `BRITISH_ARCHER_UPGRADES` — Barracks units of the
        // Bowmen line. The block hands out the ones whose prerequisites the
        // gain completes, so the list is the whole lineage.
        let british = by_gate(11);
        assert_ne!(british.enabled, 0, "the constant ships on");
        assert!(british.candidates.contains(&named("Archers")));
        assert!(british.candidates.contains(&named("Crossbowmen")));
        assert!(
            !british.candidates.contains(&named("Hoplites")),
            "another Barracks line is not in it"
        );
        assert!(
            !british.candidates.contains(&named("Scout")),
            "and neither is a unit trained elsewhere"
        );
        // Spanish (9) and Turks (8) have no `where` test at all.
        assert!(by_gate(9).candidates.contains(&named("Scout")));
        assert!(by_gate(8).candidates.contains(&named("Catapult")));
        // Germans (12): two blocks, and the light-cavalry one is **not**
        // empty — `docs/TECH.md` §13's row said its candidates do not
        // exist, and `0xd1` is Light Horse.
        let german: Vec<_> = t
            .free_rules
            .iter()
            .filter(|r| r.gate == sim::tech::Gate::Power(12))
            .collect();
        assert_eq!(german.len(), 2);
        // **And the light-cavalry block really is empty**, which is what
        // `docs/TECH.md` §13's row said and what the `where` test decides:
        // `0xd1` is Light Horse, but a Light Horse is trained at the
        // **Stable**, and the block asks for Barracks units. The heavy
        // infantry one is not empty.
        assert!(german.iter().any(|r| r.candidates.is_empty()));
        assert!(
            german
                .iter()
                .any(|r| r.candidates.contains(&named("Hoplites")))
        );
        // French (10), `FRENCH_LUMBERMILL_UPGRADES`: the listing's
        // `0x261..=0x263`, which by name is the Lumber Mill's three techs
        // (item 1479).
        let french = by_gate(10);
        assert_ne!(french.enabled, 0, "the constant ships on");
        let tech = |n: &str| l.tech_tree[l.tech_named(n).unwrap()];
        assert_eq!(
            french.candidates,
            [
                tech("Carpentry"),
                tech("Logging Industry"),
                tech("Papermill")
            ]
        );
    }

    /// **Info Deathmatch has no nukes** (GAME_RULES 11): neither
    /// `NUCLEARMISSILE` (`0x13b`) nor `ICBM` (`0x13c`) is eligible there
    /// (`LeaderData::type_eligible@006dbd10`, its unit arm). The loader asked
    /// for "ICBM", which the shipped file calls Nuclear ICBM, so the arm
    /// knew one of the two. **On the shipped tree nothing was offered for
    /// it**: the ICBM's `FROM` is the Nuclear Missile, and
    /// `check_predecessor@006dbcb0` refuses it on that one's refusal. The
    /// arm is therefore asked with that `FROM` taken out.
    #[test]
    fn an_info_deathmatch_has_neither_nuke() {
        use sim::tech::{PlayerTech, Rules, Setup};
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let [nuke, icbm] = [0x13b, 0x13c].map(|ti| l.unit_tree[(ti - BASE_UNITTYPES) as usize]);
        let eligible = |tree: &TechTree, rules: Rules| {
            let s = Setup {
                rules,
                ..Setup::STANDARD
            };
            let p = PlayerTech::new(tree);
            [nuke, icbm].map(|t| tree.type_eligible(&s, &p, t, false))
        };
        assert_eq!(l.tree.types[icbm].from, Some(nuke));
        assert_eq!(eligible(&l.tree, Rules::InfoDeathmatch), [0, 0]);
        let mut alone = l.tree.clone();
        alone.types[icbm].from = None;
        assert_eq!(eligible(&alone, Rules::Standard), [4, 4]);
        assert_eq!(eligible(&alone, Rules::InfoDeathmatch), [0, 0]);
    }

    /// **The French are handed the Carpentry line** (item 1479,
    /// `docs/AI.md` §123): gaining Chemistry with the French power hands
    /// over Carpentry, and gaining Laws of Nature with Carpentry held,
    /// Logging Industry — the two `LUMBERMILL` levels French East Indies'
    /// who=1 holds on 12958 and by 14777. Another power, or none, gets
    /// nothing.
    #[test]
    fn a_french_player_is_handed_the_carpentry_line() {
        use sim::tech::{PlayerTech, Setup};
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let t = &l.tree;
        let tech = |n: &str| l.tech_tree[l.tech_named(n).unwrap()];
        let s = Setup::STANDARD;
        let run = |power: Option<usize>| {
            let mut p = PlayerTech::new(t);
            p.power = power;
            p.has_city = true;
            t.start(&s, &Tuning::RON, &mut p);
            for a in t.ages.iter().take(3).flatten() {
                t.gain_tech(&s, &mut p, *a, 1);
            }
            t.gain_tech(&s, &mut p, tech("Chemistry"), 2);
            let carpentry = p.tech[tech("Carpentry")];
            t.gain_tech(&s, &mut p, tech("Laws of Nature"), 3);
            (
                carpentry,
                p.tech[tech("Logging Industry")],
                p.tech[tech("Papermill")],
            )
        };
        assert_eq!(run(Some(10)), (true, true, false), "the French");
        assert_eq!(run(Some(11)), (false, false, false), "the British");
        assert_eq!(run(None), (false, false, false), "no power");
    }

    #[test]
    fn the_combat_table_is_not_uniform_and_a_known_pair_holds() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let hop = l.unit_named("Hoplites").unwrap();
        let bow = l.unit_named("Bowmen").unwrap();
        // The worked example `rondata` prints: with the file, Hoplites hit
        // Bowmen at a percentage that is not 100.
        assert_ne!(l.table.pct(hop, bow), 100);
        assert_eq!(l.table.width(), 364);
    }

    #[test]
    fn the_kinds_carry_the_program_s_ages_and_lineages() {
        use sim::combat::balance::line;
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        // `get_age_slow`: a unit needing the **Classical Age** tech is age 1,
        // not 0 — the age tech's own `AGE` column plus one. The Phalanx needs
        // it; the Hoplites it replaces is an Ancient-age unit with no tech
        // prerequisite at all, which `get_age_slow` resolves to 0. (The
        // example was the Hoplites and asserted 1, which the program's own
        // `UNITTYPE` dump contradicts — `--types` has both at 0 and 1 and
        // reports no difference.)
        let pha = l.unit_named("Phalanx").unwrap();
        assert_eq!(l.kinds[pha].age, 1);
        let hop = l.unit_named("Hoplites").unwrap();
        assert_eq!(l.kinds[hop].age, 0);
        let cit = l.unit_named("Citizen").unwrap();
        assert_eq!(l.kinds[cit].age, 0);
        // `ECOMPANION` (0xe8) is Royal Companion: Companion is not in the
        // lineage, Royal Companion and its `from` descendants are.
        let comp = l.unit_named("Companion").unwrap();
        let royal = l.unit_named("Royal Companion").unwrap();
        let strat = l.unit_named("Stratiotai").unwrap();
        assert_eq!(l.kinds[comp].lines & line::LINE_ECOMPANION, 0);
        assert_ne!(l.kinds[royal].lines & line::LINE_ECOMPANION, 0);
        assert_ne!(l.kinds[strat].lines & line::LINE_ECOMPANION, 0);
        // `BOMBARDSHIP` (0x15a) is the Bomb Vessel.
        let bv = l.unit_named("Bomb Vessel").unwrap();
        assert_ne!(l.kinds[bv].lines & line::LINE_BOMBARDSHIP, 0);
        // And the table they build: Citizen doubles against light infantry
        // (0x14000 is O|Q), not against the mounted General.
        let sling = l.unit_named("Slingers").unwrap();
        let general = l.unit_named("General").unwrap();
        assert_eq!(l.table.pct(cit, sling), 200);
        assert_eq!(l.table.pct(cit, general), 100);
        // The building roots, by index, are the records their names say.
        assert_eq!(l.build_names[VILLAGE], "Small City");
        assert_eq!(l.build_names[TOWER], "Tower");
        assert_eq!(l.build_names[FORTX], "Fort");
        assert_eq!(l.build_names[AIRBASE], "Airbase");
        assert_eq!(l.build_names[LOOKOUT], "Lookout");
        let castle = l.build_named("Castle").unwrap();
        assert_ne!(l.build_kinds[castle].lines & line::LINE_FORT, 0);
        let major = l.build_named("Major City").unwrap();
        assert_ne!(l.build_kinds[major].lines & line::LINE_CITY, 0);
        assert!(l.build_kinds[l.build_named("Pyramids").unwrap()].wonder);
        assert!(!l.build_kinds[castle].wonder);
        // Siege against a building: ×430 and the rest is the file.
        let cat = l.unit_named("Catapult").unwrap();
        assert!(
            l.table
                .pct_of(combat::TypeRef::Unit(cat), combat::TypeRef::Build(castle))
                > 100
        );
    }

    #[test]
    fn a_sim_can_be_built_from_the_load() {
        let Some(i) = install() else { return };
        let l = load(&i).unwrap();
        let s = l.sim(Tuning::RON, sim::World::new(4, 4), 2);
        assert_eq!(s.tables.unit_types.len(), 364);
        assert_eq!(s.tables.build_types.len(), 129);
        assert_eq!(s.tables.tech_tree.types.len(), l.tree.types.len());
        assert_eq!(s.combat.table.width(), 364);
    }
}
