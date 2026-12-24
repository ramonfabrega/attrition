//! **The score list's groups page** (item 5604, `docs/CLIENT_INPUT.md`
//! §137.4): the seat's eighteen hot keys, each with its group's name and
//! picture.
//!
//! The name and the picture are `HotKeyGroupOut::update_name@007152f0`'s,
//! which the original writes into the slot when the key is set, a member
//! dies, a trainee joins or a city is renamed, and the page
//! (`StatWin::setup_entries@007ed7b0:458`-`:565`) reads. Ours are worked
//! out at the draw: on the 264 kept slots of the archive's packets the slot
//! holds what the function writes then.
//! SEAM: a type changed in place, a passenger boarded and a city taken do
//! not call the writer, so the original's name stays the older one there
//! until its next write.

use super::pages::Row;
use super::score::Spot;
use crate::hud::Names;
use sim::Sim;
use sim::UnitType;
use sim::groups::hotkey::HotKeySlot;
use sim::territory::attrition::Domain;

/// `stat_mode` of the groups page, alt shift 7.
pub const GROUPS: u32 = 6;
/// The keys of one player.
const KEYS: u16 = 18;

/// The picture of a group of buildings, and of an empty key and a stored
/// view.
const BUILDINGS: i32 = 0x13;
const EMPTY: i32 = 0x11;
const CAMERA: i32 = 0x12;

/// What `update_name` counts a captain as, beside its `CAT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A hero or a scout (`is_hero`, `is_special`).
    Leading,
    Elephant,
    /// Mounted, by its range.
    Mounted,
    MountedRanged,
    /// The Rifleman's line.
    Rifle,
    Melee,
    Ranged,
    /// A ship that carries, one that fights before and from the fifth age,
    /// and any other.
    Transport,
    Sail,
    Steam,
    Boat,
    /// Counted by its `CAT` alone: a worker, the catapult's lines, a
    /// vehicle, an aircraft.
    Plain,
}

/// The class of a unit type.
pub fn class(t: &UnitType, tree: &sim::tech::TechTree) -> Class {
    use sim::ai::ai_load::uflags2::{FLAG2_GENERAL, FLAG2_SCOUT};
    use sim::combat::mask;
    let p = &t.combat;
    let is = |x| t.tree.is_some_and(|k| tree.is(k, x, false));
    let masked = |m| p.obj_masks & m != 0;
    match p.domain {
        Domain::Air => Class::Plain,
        // `can_carry(GROUND)`, which an Aircraft Carrier answers no to.
        Domain::Sea if t.cols.carry != 0 && !is(0x15f) => Class::Transport,
        Domain::Sea if t.cols.is(sim::ai::ai_load::role::ROLE_SCOUT) || p.attack == 0 => {
            Class::Boat
        }
        Domain::Sea if p.age < 5 => Class::Sail,
        Domain::Sea => Class::Steam,
        Domain::Land if (0x32..=0x35).contains(&t.type_index) => Class::Plain,
        Domain::Land if t.cols.flag2(FLAG2_GENERAL | FLAG2_SCOUT) => Class::Leading,
        Domain::Land if masked(mask::ELEPHANT) => Class::Elephant,
        Domain::Land if is(0x109) || is(0x117) || is(0x116) => Class::Plain,
        Domain::Land if masked(mask::MOUNTED) && p.max_range == 0 => Class::Mounted,
        Domain::Land if masked(mask::MOUNTED) => Class::MountedRanged,
        Domain::Land if masked(mask::VEHICLE) => Class::Plain,
        Domain::Land if is(100) => Class::Rifle,
        Domain::Land if p.max_range == 0 || p.attack == 0 => Class::Melee,
        Domain::Land => Class::Ranged,
    }
}

/// `1st ` to `18th `, by the key: 1 to 9, 0 the tenth, F1 the eleventh.
fn ordinal(key: u16) -> String {
    let n = match key {
        0 => 10,
        1..=9 => key,
        _ => key + 1,
    };
    let end = match n {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    format!("{n}{end} ")
}

/// **A group of units' name and picture**, of each captain's `CAT` (of a
/// loaded transport, its first passenger's) and [`Class`]. The most common
/// `CAT` names it, the lowest first on a tie; a second with half as many
/// or more makes it an army, and any ship among them a force.
pub fn units(key: u16, members: &[(usize, Class)]) -> (String, i32) {
    let mut cats = [0; 9];
    for &(cat, _) in members {
        if let Some(n) = cats.get_mut(cat) {
            *n += 1;
        }
    }
    let n = |c: Class| members.iter().filter(|m| m.1 == c).count();
    let ship = |cat: usize| matches!(cat, 6 | 7);
    let mut order: Vec<usize> = (0..9).filter(|&c| cats[c] != 0).collect();
    order.sort_by_key(|&c| std::cmp::Reverse(cats[c]));
    let mut name = ordinal(key);
    let Some(&first) = order.first() else {
        return (name, EMPTY);
    };
    let mixed = order
        .get(1)
        .is_some_and(|&s| cats[first] <= 2 * cats[s] && !(ship(first) && ship(s)));
    let navy = cats[6] + cats[7] != 0;
    let force = match navy {
        true => "Expeditionary Force",
        false => "Army",
    };
    let (rifle, melee, ranged) = (n(Class::Rifle), n(Class::Melee), n(Class::Ranged));
    let (word, icon) = match first {
        0 => {
            let icon = match () {
                _ if n(Class::Leading) > melee + ranged + rifle => 12,
                _ if rifle != 0 => 3,
                _ if ranged != 0 && melee == 0 => 9,
                _ => 10,
            };
            (if mixed { force } else { "Infantry" }, icon)
        }
        1 => {
            let (near, far) = (n(Class::Mounted), n(Class::MountedRanged));
            let icon = match () {
                _ if far + near < n(Class::Elephant) => 7,
                _ if rifle + ranged + melee != 0 => 2,
                _ => i32::from(near < far),
            };
            (if mixed { force } else { "Cavalry" }, icon)
        }
        // These two ask for a ship, not for a second.
        2 => (if navy { force } else { "Armor" }, 0x10),
        3 => (if navy { force } else { "Artillery" }, 0xd),
        4 => ("Support", 12),
        5 => ("Support", 4),
        6 | 7 => {
            let mut most = (n(Class::Transport), 0xf);
            for of in [
                (n(Class::Boat), 0xe),
                (n(Class::Sail), 6),
                (n(Class::Steam), 5),
            ] {
                if of.0 > most.0 {
                    most = of;
                }
            }
            ("Fleet", most.1)
        }
        _ => ("Air Force", 8),
    };
    name.push_str(word);
    (name, icon)
}

/// **A group of buildings' name**, of each living member's type and city:
/// their one city's name (`city`, none once it is out of the game), then
/// their one type's, which a city's own building leaves out (`settles`),
/// or `Buildings`.
pub fn buildings<'a>(
    members: &[(usize, Option<usize>)],
    city: impl Fn(usize) -> Option<&'a str>,
    settles: impl Fn(usize) -> bool,
    builds: &[String],
) -> String {
    let Some(&(ty, _)) = members.first() else {
        return String::new();
    };
    // One in no city ahead of the first in one is passed over; one after
    // it is another city's.
    let mut cities = members.iter().map(|m| m.1).skip_while(Option::is_none);
    let first = cities.next().flatten();
    let apart = cities.any(|c| c != first);
    let mut name = match first {
        Some(c) if !apart => city(c).unwrap_or_default().to_string(),
        _ => String::new(),
    };
    let word = match members.iter().any(|m| m.0 != ty) {
        true => "Buildings",
        false if !apart && settles(ty) => return name,
        false => builds.get(ty).map_or("", |s| s),
    };
    if !name.is_empty() {
        name.push(' ');
    }
    name.push_str(word);
    name
}

/// A kept slot's living members, its name and its picture, as the page
/// shows them; none for a slot with nobody left.
fn kept(sim: &Sim, key: u16, slot: &HotKeySlot, names: &Names) -> Option<(String, i32)> {
    let list = slot.list.iter().take(slot.num.max(0) as usize);
    let tables = &sim.tables;
    if slot.buildings {
        let alive = list.filter_map(|&o| sim.building_by_o(slot.who, o));
        let members: Vec<_> = alive
            .filter_map(|b| Some((sim.buildings[b].ty?, sim.buildings[b].city)))
            .collect();
        let &(ty, _) = members.first()?;
        let standing = |c: usize| sim.cities.cities.get(c).is_some_and(|c| c.alive);
        let city = |c| standing(c).then(|| sim.city_name(c)).flatten();
        let village = |ty: usize| {
            let tree = names.build_tree.get(ty);
            tree.is_some_and(|&t| tables.tech_tree.is(t, 0x19e, false))
        };
        let name = buildings(&members, city, village, &names.builds);
        let name = match (name.is_empty(), members.len()) {
            (false, _) => name,
            (true, 1) => names.builds.get(ty)?.clone(),
            (true, _) => "Buildings".to_string(),
        };
        return Some((name, BUILDINGS));
    }
    let alive: Vec<usize> = list
        .filter_map(|&o| sim.unit_by_o_open(slot.who, o))
        .collect();
    if alive.is_empty() {
        return None;
    }
    let tree = &tables.tech_tree;
    let of = |u: usize| Some(&tables.unit_types[sim.units[u].ty?]);
    let members = alive.iter().filter(|&&u| sim.units[u].captain);
    let members: Vec<_> = members
        .filter_map(|&u| {
            let host = of(u)?;
            let carrier = host.tree.is_some_and(|t| tree.is(t, 0x15f, false));
            let rider = (host.cols.carry != 0 && !carrier)
                .then(|| sim.cargo_chain(u).first().copied())
                .flatten();
            let t = rider.and_then(of).unwrap_or(host);
            Some((usize::try_from(t.cols.cat).ok()?, class(t, tree)))
        })
        .collect();
    Some(units(key, &members))
}

/// **The page** (:458 to :565): the heading, then the keys 1 to 9, 0 and
/// F1 to F8. An F key with nothing kept has no line.
pub fn groups(sim: &Sim, who: sim::Player, names: &Names) -> Vec<Row> {
    let slot = |key| sim.hotkey_slot(u16::from(who) * KEYS + key);
    rows(who, |key| {
        let slot = slot(key)?;
        let kept = kept(sim, key, slot, names);
        kept.or_else(|| (slot.valid != 0).then(|| ("Camera".to_string(), CAMERA)))
    })
}

/// The lines, of what each key keeps.
pub fn rows(who: sim::Player, kept: impl Fn(u16) -> Option<(String, i32)>) -> Vec<Row> {
    let mut rows = vec![Row {
        text: "CONTROL GROUPS".to_string(),
        ..Row::default()
    }];
    rows.extend((1..=9).chain([0]).chain(10..KEYS).filter_map(|key| {
        let empty = || (key < 10).then(|| ("Empty".to_string(), EMPTY));
        let (name, icon) = kept(key).or_else(empty)?;
        let said = match key {
            10.. => format!("F{}", key - 9),
            _ => key.to_string(),
        };
        Some(Row {
            text: format!("{name} ({said})"),
            spot: Some(Spot::Group(u16::from(who) * KEYS + key)),
            icon: Some(icon),
            ..Row::default()
        })
    }));
    rows
}

#[cfg(test)]
mod tests;
