//! **The tile-radius callers: every port of a `find_building`,
//! `find_unit` or `find_unit_ordered` call, beside the original's walk**
//! (item 5175; parked 5116a; DECISIONS 162 §3, 172 §4).
//!
//! Item 5116 found the sortie's `find_building` kept a twelve-tile disc of
//! its own where the original walks `circle_radius[(r + 0x2ff) / 0x300]`
//! cells of `0x300` units. This file lists every call the original makes
//! to the three searches, outside the cut windows (the console, the
//! scenario editor and its script calls, the world map), with the crate's
//! port and a mark from reading the two side by side.
//!
//! **The three searches, off the listing** (`llvm-objdump` of the PE):
//!
//! - `ObjectsData::find_building@0065d260` measures in **tiles** on both
//!   arms (`div_3_table[v >> 6]`, `65d471`–`65d4b5` on the circle arm, the
//!   inlined `vector_dist` of the list arm at decompile `:69`–`:102`) and
//!   compares against `r` in world units, so `r` never binds: it only picks
//!   the walk. Ring `(r + 0x2ff) / 0x300` at most 9 walks that ring's cells
//!   round the point's cell, chain by chain; a negative `r` or a ring past 9
//!   walks every leader's objects in `(who, o)` order. A port that bounds
//!   the answer by a disc of its own parts on an object in a ring cell past
//!   the disc (run2236's Air Defense Gun, 14 tiles off and three cells off).
//! - `ObjectsData::find_unit@0065ca80` measures in **world units** on both
//!   arms (`65cd01`–`65cd27`, `65cf16`–`65cf3c`: `|x − x0|`, `|y − y0|` into
//!   `vector_dist`), and the bound binds (`r < 0` none). The arm is the
//!   circle when `total_units >= circle_radius[ring]`, else the lists. The
//!   winner test is `<=` on both, so a tie goes to the last in walk order.
//! - `ObjectsData::find_unit_ordered@0065bc40` has no circle arm: the
//!   lists, world units to the unit's order point, bound binding.
//!
//! **The marks.** [`Mark::Walk`]: the port walks the original's arm (the
//! circle through [`crate::ai::ai_place::circle`], or the `(who, o)` list)
//! with its bound. [`Mark::OrderFree`]: the port scans in its own order,
//! but what its caller reads (whether one is found, or the least distance)
//! does not depend on the order, and its bound is the original's in the
//! original's units — for a `find_unit` circle arm,
//! [`a_find_unit_disc_holds_every_point_its_ring_walks`] holds that the
//! ring's cells cover the disc. [`Mark::Disc`]: the port picks one object
//! by its own scan, so a tie, a recycled number or a bound in other units
//! can part. [`Mark::Unported`]: no port.
//!
//! The item's count is [`WALK`]: the callers on the original's walk, of the
//! callers found and ported.

use crate::world::vector_dist;

/// Which of the original's three searches a call is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Search {
    Building,
    Unit,
    UnitOrdered,
}

/// The reading's verdict on a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// The original's walk and bound.
    Walk,
    /// Its own scan; its caller reads nothing the order decides.
    OrderFree,
    /// Its own scan picks one object: can part.
    Disc,
    /// Not ported.
    Unported,
}

/// A radius the caller computes (`think_spellcaster`'s spell range).
const VARIABLE: i32 = i32::MIN;

/// One call of the original's, and its port.
pub(crate) struct Call {
    /// `Class::function@address` of the caller, as the export names it.
    pub caller: &'static str,
    /// The decompile line of the call (`funcs/<Class>/<fn>@<addr>.c`).
    pub line: usize,
    pub search: Search,
    /// The radius argument (`param_5`), [`VARIABLE`] when computed.
    pub r: i32,
    /// The port's file under `crates/sim/src`, and the function in it.
    pub file: &'static str,
    pub port: &'static str,
    pub mark: Mark,
}

const fn call(
    caller: &'static str,
    line: usize,
    search: Search,
    r: i32,
    file: &'static str,
    port: &'static str,
    mark: Mark,
) -> Call {
    Call {
        caller,
        line,
        search,
        r,
        file,
        port,
        mark,
    }
}

use Mark::{Disc, OrderFree, Unported, Walk};
use Search::{Building, Unit, UnitOrdered};

/// Every call, by caller. Notes on the rows that need one:
///
/// - `do_launch`'s three are the sortie's AIRDEFENSE test (item 5116).
/// - `produce_building`'s `tower_near` tests each building's cell against
///   the circle's first `circle_radius[2]` entries: the walk's membership,
///   and only presence is read.
/// - `Setup::build_units`' scholars arm is inert as shipped
///   (`GREEK_START_SCHOLARS` 0, `core/tuning.rs`).
/// - `compute_site_stats` reads the least distance of a citizen, which no
///   order changes.
/// - **The four discs.** Two read presence only, but at a radius whose
///   ring does not cover its disc
///   ([`a_find_unit_disc_holds_every_point_its_ring_walks`]): the
///   merchant's enemy test at `0xc00` (ring 4; a unit 2,817 off at cell
///   offset (3, 4) is ring 5) and the besieged city's ship test at
///   `0x1200` (ring 6; cell (4, 6)). While `total_units` reaches the ring's
///   count the original walks the ring and misses that unit, where both
///   ports find it. `Build::process`' capture re-test
///   (`process_building_tail`) takes the nearest enemy land unit within
///   `0xc00` in storage order and keeps the **first** of a tie (`d < bd`);
///   the unit's owner is the captor `check_capture` is handed.
///   `Build::finished`'s patriot (`senate_gov_hero`) keeps the last of a
///   tie but in storage order, where the list arm walks `o`, which a
///   recycled number reorders. Both are `find_unit_walk` calls in waiting;
///   that walk takes no negative range yet (`ring_index` clamps it to 0 and
///   `d <= range` refuses everything).
pub(crate) const CALLS: &[Call] = &[
    // `find_building`.
    call(
        "Army::do_forming@006f43c0",
        56,
        Building,
        0x300,
        "ai/army/muster.rs",
        "army_enemy_combat_building_near",
        Walk,
    ),
    call(
        "Army::march_to_target@006f4d80",
        52,
        Building,
        0x300,
        "ai/army/muster.rs",
        "army_enemy_combat_building_near",
        Walk,
    ),
    call(
        "Army::find_muster_spot@006f5cc0",
        94,
        Building,
        0x1200,
        "ai/army/muster.rs",
        "find_enemy_combat_building",
        Walk,
    ),
    call(
        "Army::find_target@006f69b0",
        1170,
        Building,
        -1,
        "ai/army.rs",
        "find_probe_farm",
        Walk,
    ),
    call(
        "Group::action_alarm_peasant@006fd980",
        42,
        Building,
        -1,
        "groups/alarm.rs",
        "nearest_garrison_for",
        Walk,
    ),
    call(
        "Group::action_gather_point@006ff1b0",
        279,
        Building,
        0x600,
        "cities/rally.rs",
        "nearest_friendly_building",
        Walk,
    ),
    call(
        "Leader::create_units@006c40a0",
        612,
        Building,
        0x1800,
        "ai/ai_units.rs",
        "find_dock_near",
        Walk,
    ),
    call(
        "Leader::produce_building@006e1400",
        518,
        Building,
        0x600,
        "ai/ai_place.rs",
        "tower_near",
        Walk,
    ),
    call(
        "Object::do_launch@0064f3b0",
        282,
        Building,
        0x900,
        "air.rs",
        "enemy_air_defense_near",
        Walk,
    ),
    call(
        "Object::do_launch@0064f3b0",
        324,
        Building,
        0x900,
        "air.rs",
        "enemy_air_defense_near",
        Walk,
    ),
    call(
        "Object::do_launch@0064f3b0",
        368,
        Building,
        0x900,
        "air.rs",
        "enemy_air_defense_near",
        Walk,
    ),
    call(
        "Setup::build_units@005aafc0",
        145,
        Building,
        -1,
        "core/tuning.rs",
        "",
        Unported,
    ),
    // `find_unit`.
    call(
        "Unit::work@0060d180",
        423,
        Unit,
        0x180,
        "air.rs",
        "nearest_of_own_type",
        Walk,
    ),
    call(
        "Unit::think_merchant@005f4740",
        77,
        Unit,
        0x300,
        "units/think/merchant.rs",
        "merchant_refused",
        OrderFree,
    ),
    call(
        "Unit::think_merchant@005f4740",
        90,
        Unit,
        0xc00,
        "units/think/merchant.rs",
        "merchant_refused",
        Disc,
    ),
    call(
        "Unit::think_spellcaster@005f27a0",
        141,
        Unit,
        VARIABLE,
        "units/think/spellcaster.rs",
        "caster_find_unit",
        Walk,
    ),
    call(
        "Unit::think_spellcaster@005f27a0",
        246,
        Unit,
        VARIABLE,
        "units/think/spellcaster.rs",
        "caster_find_unit",
        Walk,
    ),
    call(
        "Wall::process@00640450",
        75,
        Unit,
        -1,
        "cities/site_recruit.rs",
        "oil_platform_abandoned",
        OrderFree,
    ),
    call(
        "Wall::process@00640450",
        161,
        Unit,
        0xf00,
        "cities/site_recruit.rs",
        "find_idle_citizen",
        Walk,
    ),
    call(
        "City::assimilate@00738e90",
        126,
        Unit,
        -1,
        "cities/city.rs",
        "gov_hero_exists",
        OrderFree,
    ),
    call(
        "Army::find_muster_spot@006f5cc0",
        78,
        Unit,
        0x900,
        "ai/army/muster.rs",
        "find_combat",
        Walk,
    ),
    call(
        "Army::find_muster_spot@006f5cc0",
        86,
        Unit,
        0x1200,
        "ai/army/muster.rs",
        "find_target",
        Walk,
    ),
    call(
        "Army::find_besieged_city@006f58b0",
        72,
        Unit,
        0x1200,
        "ai/army/besieged_view.rs",
        "enemy_ship_near",
        Disc,
    ),
    call(
        "Leader::compute_sites@006cc950",
        127,
        Unit,
        -1,
        "ai/ai_sites.rs",
        "site_reference",
        OrderFree,
    ),
    call(
        "Leader::compute_sites@006cc950",
        170,
        Unit,
        -1,
        "ai/ai_sites.rs",
        "site_reference",
        OrderFree,
    ),
    call(
        "Leader::compute_site_stats@006cd040",
        353,
        Unit,
        -1,
        "ai/ai_sites.rs",
        "compute_site_stats",
        OrderFree,
    ),
    call(
        "Ammo::check_hit@00678d90",
        38,
        Unit,
        0x180,
        "combat/fight/projectiles.rs",
        "splash_strike",
        Walk,
    ),
    call(
        "Build::process@0061edf0",
        649,
        Unit,
        0xc00,
        "cities/city.rs",
        "process_building_tail",
        Disc,
    ),
    call(
        "Build::process@0061edf0",
        677,
        Unit,
        0x1e00,
        "cities/site_recruit.rs",
        "find_idle_citizen",
        Walk,
    ),
    call(
        "Build::activate@00623e20",
        213,
        Unit,
        -1,
        "cities/activate.rs",
        "gov_hero_near",
        OrderFree,
    ),
    call(
        "Build::finished@00628490",
        171,
        Unit,
        -1,
        "cities/queue.rs",
        "senate_gov_hero",
        Disc,
    ),
    call(
        "SpellType::cast_entrench@00672820",
        75,
        Unit,
        0x600,
        "spells/cast.rs",
        "cast_entrench",
        Walk,
    ),
    // `find_unit_ordered`.
    call(
        "Unit::think_merchant@005f4740",
        84,
        UnitOrdered,
        0x300,
        "units/think/merchant.rs",
        "merchant_refused",
        OrderFree,
    ),
    call(
        "Unit::think_scout@005f6010",
        288,
        UnitOrdered,
        0x600,
        "units/think/scout.rs",
        "scout_unit_near",
        OrderFree,
    ),
    call(
        "Unit::think_scout@005f6010",
        503,
        UnitOrdered,
        0x600,
        "units/think/scout.rs",
        "scout_unit_near",
        OrderFree,
    ),
];

/// The item's count: (on the original's walk, ported). Of the 34 ported,
/// 10 are order-free and 4 are discs; `Setup::build_units`' is unported.
const WALK: (usize, usize) = (20, 34);

/// The classes whose windows v1 cuts (`CLAUDE.md`, "Cut from v1"), and the
/// searches' own definitions.
const CUT: &[&str] = &[
    "Console/",
    "ScenarioEditor/",
    "ScenarioFuncSet/",
    "WorldMap/",
    "ObjectsData/",
];

#[test]
fn the_lister_s_count_is_pinned() {
    let ported = CALLS.iter().filter(|c| c.mark != Unported).count();
    let walk = CALLS.iter().filter(|c| c.mark == Walk).count();
    assert_eq!(
        (walk, ported),
        WALK,
        "the callers on the original's walk, of those ported"
    );
}

/// Each row's port is a function of its file, so a rename or a move lands
/// with the row.
#[test]
fn every_port_is_a_function_of_its_file() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/");
    let mut failures = Vec::new();
    for c in CALLS.iter().filter(|c| c.mark != Unported) {
        let path = format!("{root}{}", c.file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            failures.push(format!("{}: no {path}", c.caller));
            continue;
        };
        if !text.contains(&format!("fn {}(", c.port)) && !text.contains(&format!("fn {}<", c.port))
        {
            failures.push(format!(
                "{}:{}: no `fn {}` in {}",
                c.caller, c.line, c.port, c.file
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every call of the three searches in the export, outside [`CUT`], is a
/// row, and every row is a call there (by caller and decompile line).
#[test]
fn every_call_in_the_export_is_a_row() {
    let home = std::env::var("HOME").unwrap_or_default();
    let funcs = format!("{home}/ghidra-projects/decomp/funcs");
    let Ok(classes) = std::fs::read_dir(&funcs) else {
        eprintln!("skipping: no {funcs} (the Ghidra export is not on this machine)");
        return;
    };
    let mut found = std::collections::BTreeSet::new();
    for class in classes.flatten() {
        let cname = class.file_name().to_string_lossy().into_owned();
        if CUT.iter().any(|c| c.trim_end_matches('/') == cname) {
            continue;
        }
        let Ok(files) = std::fs::read_dir(class.path()) else {
            continue;
        };
        for f in files.flatten() {
            let fname = f.file_name().to_string_lossy().into_owned();
            let Some(stem) = fname.strip_suffix(".c") else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(f.path()) else {
                continue;
            };
            for (i, line) in text.lines().enumerate() {
                for (name, search) in [
                    ("ObjectsData::find_building", Building),
                    ("ObjectsData::find_unit_ordered", UnitOrdered),
                    ("ObjectsData::find_unit", Unit),
                ] {
                    let mut rest = line;
                    while let Some(k) = rest.find(name) {
                        let after = rest[k + name.len()..].chars().next();
                        if !after.is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                            found.insert((format!("{cname}::{stem}"), i + 1, search));
                        }
                        rest = &rest[k + name.len()..];
                    }
                }
            }
        }
    }
    let rows: std::collections::BTreeSet<_> = CALLS
        .iter()
        .map(|c| (c.caller.to_string(), c.line, c.search))
        .collect();
    let missing: Vec<_> = found.difference(&rows).collect();
    let stale: Vec<_> = rows.difference(&found).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "calls with no row: {missing:?}\nrows with no call: {stale:?}"
    );
}

/// **A `find_unit` disc holds every point its ring walks** — what makes an
/// [`Mark::OrderFree`] port of a circle-arm call exact, and, where it does
/// not, a [`Mark::Disc`]: the radii whose ring misses part of the disc are
/// exactly the non-walk rows marked a disc. A point `d <= r`
/// off in world units lies in a cell at most `ceil(|dx| / 0x300)` and
/// `ceil(|dy| / 0x300)` off (the point's own offset in its cell at the
/// worst corner), and `vector_dist` is nondecreasing in each argument, so
/// it is enough that every cell whose nearest point is in the disc is in
/// the ring.
#[test]
fn a_find_unit_disc_holds_every_point_its_ring_walks() {
    let circle = crate::ai::ai_place::circle();
    let in_ring = |cx: i32, cy: i32, ring: usize| {
        (0..circle.radius[ring]).any(|k| circle.x[k] == cx && circle.y[k] == cy)
    };
    let mut failures = Vec::new();
    let mut short = std::collections::BTreeSet::new();
    for c in CALLS
        .iter()
        .filter(|c| c.search == Unit && c.mark != Walk && c.r >= 0)
    {
        let ring = ((c.r + 0x2ff) / 0x300) as usize;
        let reach = ring as i32 + 2;
        for cx in 0..=reach {
            for cy in 0..=reach {
                let near = |n: i32| if n == 0 { 0 } else { (n - 1) * 0x300 + 1 };
                if vector_dist(near(cx), near(cy)) <= c.r && !in_ring(cx, cy, ring) {
                    short.insert((c.caller, c.line));
                    if c.mark == OrderFree {
                        failures.push(format!(
                            "{}:{} r {:#x}: cell ({cx}, {cy}) is in the disc, past the ring",
                            c.caller, c.line, c.r
                        ));
                    }
                }
            }
        }
    }
    let discs: std::collections::BTreeSet<_> = CALLS
        .iter()
        .filter(|c| c.search == Unit && c.mark == Disc && c.r >= 0)
        .map(|c| (c.caller, c.line))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(
        short, discs,
        "the rows whose ring misses part of the disc, against the bounded discs"
    );
}
