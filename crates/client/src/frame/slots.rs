//! **The bar's slots** (item 4731; `docs/RENDERER.md` §6.11): what the
//! options grid of the left window shows for a selection, and each slot's
//! picture drawn into it.
//!
//! **The list.** `BuildOut::make_options@00629ed0` adds a building's
//! options with `Options::add(option, x, y, type, disable, …)`, and
//! `setup_selected@008165b0`'s first loop gives each add its own grid cell
//! unless an earlier add already took it. [`adds_of`] builds
//! `make_options` for a building, every type's (item 5696): the rename
//! (line 159 of the export), the trains and research the roster offers
//! ([`crate::input::Roster::offered`], at each type's `grid_x`/`grid_y`,
//! `TypeData` `+0x5c`/`+0x5d`, the rules' `GRID_X`/`GRID_Y`), the rally
//! point (`OPTION_GATHER`, line 898), the alarm (line 982) and the
//! upgrades (line 1354). One of the slot's citizens selected alone gets
//! [`unit_arm`], `UnitOut::make_options@00615fc0`'s standard adds at their
//! cells (item 4887). A group of units gets [`group_arm`], its members'
//! cells merged as `Options::add` merges them (item 4908). A Library
//! gets `IFACELIBRARY`'s buttons, [`super::library`] (item 4934). A group of
//! buildings gets what every member adds ([`building_group`]).
//!
//! **The pictures** (`IFaceButton::on_redraw@007fc730`). An option slot
//! takes `IFACEBUTTON_OPTION`'s `tex` (`TEX_ORDERS_0`, 61 × 39), moved by
//! `(w + 1)·tex_col`, `(h + 1)·tex_row` from `options.xml`'s entry for the
//! option (`OptionInfo::init@0072c530`, positional). A type slot takes the
//! type's own `TEX_ID`, `TEX_COL`, `TEX_ROW` on the same grid. A disabled
//! slot moves its rectangle by (−1, −1) and is drawn at half colour, and
//! the overlay frame goes on top at `0x80/0xff` (`0x40/0xff` disabled),
//! each channel `round(c·k / 255)`. Registered on run1814b's photograph at
//! 2,379 of 2,379 pixels per slot (item 4729).

use crate::input::Roster;
use crate::selection::attr;
use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};

use super::left::Crop;

/// `OPTION_ALARM` and `OPTION_ALL_CLEAR`: the city's alarm and its stand
/// down, at (4, 0).
pub const OPTION_ALARM: i32 = 28;
pub const OPTION_ALL_CLEAR: i32 = 29;
/// `OPTION_UPGRADE`, the City line's next type at (0, 3), greyed.
pub const OPTION_UPGRADE: i32 = 50;
/// `OPTION_GATHER`, the rally point at (3, 3).
pub const OPTION_GATHER: i32 = 51;
/// `OPTION_CLEAR_GATHER`, beside the rally pick's `CANCEL` (item 5698).
pub const OPTION_CLEAR_GATHER: i32 = 52;
/// `OPTION_RENAME_CITY` at (3, 0).
pub const OPTION_RENAME_CITY: i32 = 279;

/// `NUM_OPTIONS`, `option_info`'s length: `OptionInfo::init@0072c530`
/// reports an `options.xml` of another count and reads on. The shipped
/// file holds 330; one of more is refused here, its tail past the table.
pub const NUM_OPTIONS: usize = 0x14b;

/// `VILLAGE`, the head of the City line (`BASE_BUILDTYPES`).
const VILLAGE: i32 = 0x19e;
/// `MARKET`: its rally point goes to (4, 0).
pub(crate) const MARKET: i32 = 0x1b4;
/// `UNIVERSITY` and `MISSILESILO`: no rally point at (3, 3).
const UNIVERSITY: i32 = 0x1a4;
const MISSILESILO: i32 = 0x208;
/// `TERRACOTTA`, `KREMLIN` and `SENATE`: a rally point though they train
/// nothing (the export compares the type itself, not its lineage).
const RALLY_TYPES: [i32; 3] = [0x211, 0x21a, 0x1b6];
/// `FORBIDDENCITY`, a city the rename skips.
const FORBIDDENCITY: i32 = 0x213;
/// `DOCK`, the head of the line whose bar shows `TRANSPORT`, greyed.
const DOCK: i32 = 0x1b0;
/// `MILITIA`, whose line's research keeps the row of its train.
const MILITIA: i32 = 0x42;
/// The Airbase's three (item 5676): `REPEAT` (1, 3), `RECALL` (2, 3) and
/// `SCRAMBLE` (0, 3), in the order `make_options` adds them.
pub const OPTION_REPEAT: i32 = 44;
pub const OPTION_RECALL: i32 = 46;
pub const OPTION_SCRAMBLE: i32 = 43;

/// **Whether a building's options stand in its own window** (item 5676,
/// `docs/CLIENT_INPUT.md` §158), `iface_options_building`:
/// `IFaceMain::update_visibility@00809980`'s switch on the type of the one
/// building selected, the Barracks to the Shipyard and the Airbase.
pub fn windowed(ti: i32) -> bool {
    (0x1ab..=0x1b2).contains(&ti) || ti == crate::input::AIRPORT
}

/// The lines whose next type `make_options` shows, greyed: the cities',
/// the Towers', the Forts' and the Lookouts' (item 5696). A Stable's Auto
/// Plant is queued by the building and shown nowhere.
const UPGRADED: [i32; 4] = [VILLAGE, 0x1b7, 0x1bb, 0x209];
/// The upgrade loop's end, exclusive.
const END_UPGRADES: i32 = 0x21f;

/// One add: the option, its type (−1 for none), `disable` and its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub option: i32,
    pub ty: i32,
    pub disable: i32,
    pub grid: (i32, i32),
}

impl Slot {
    pub(crate) fn typeless(option: i32, grid: (i32, i32)) -> Slot {
        Slot {
            option,
            ty: -1,
            disable: 0,
            grid,
        }
    }
}

/// **A button of another's bar** (item 5720, `docs/CLIENT_INPUT.md` §158.4):
/// drawn dark and dead though its add is not greyed, whose own `disable`
/// stands beside this bit (`IFaceOptions::update_visibility@00816df0`).
pub const DARK: i32 = 0x100;

/// `OPTION_SELL` and `OPTION_BUY`: `setup_selected`'s three loops skip
/// both (`0x3c`, `0x39`); a Market's window lays them ([`market_lay`]).
pub const OPTION_SELL: i32 = 0x3c;
pub const OPTION_BUY: i32 = 0x39;
/// `OPTION_DISBAND` (`0xf`): the skull's press (item 4970,
/// `IFaceSelected::on_button_clicked@00826e00`).
pub const OPTION_DISBAND: i32 = 0xf;

/// **`IFaceOptions::setup_selected@008165b0`'s three loops** (item 4960,
/// `docs/RENDERER.md` §6.28; 4945a), over the adds in order, `SELL` and
/// `BUY` skipped by all three:
/// 1. each add at its own cell, unless an earlier add took it; an add at
///    x or y past the grid reports and is dropped;
/// 2. an add at x < 0 with 0 ≤ y < rows that loop 1 left goes to the
///    first free cell of row y, scanning x, or of the next row while that
///    one is full;
/// 3. an add at x < 0 and y < 0 goes to the first free cell, rows
///    top-down and x within each.
///
/// An add at its own taken cell (x ≥ 0) reaches neither later loop.
/// `options_disabled`'s row 3 and its option filter are [`filtered`]'s.
pub fn place(adds: &[Slot], (cols, rows): (i32, i32)) -> Vec<Slot> {
    let skipped = |s: &Slot| s.option == OPTION_SELL || s.option == OPTION_BUY;
    let mut out: Vec<Slot> = Vec::new();
    let mut set = vec![false; adds.len()];
    let free = |out: &Vec<Slot>, g: (i32, i32)| !out.iter().any(|o| o.grid == g);
    for (i, s) in adds.iter().enumerate() {
        let (x, y) = s.grid;
        let on = (0..cols).contains(&x) && (0..rows).contains(&y);
        if !skipped(s) && on && free(&out, s.grid) {
            out.push(*s);
            set[i] = true;
        }
    }
    for (i, s) in adds.iter().enumerate() {
        let (x, y) = s.grid;
        if skipped(s) || set[i] || x >= 0 || !(0..rows).contains(&y) {
            continue;
        }
        let cell = (y..rows).find_map(|r| (0..cols).map(|c| (c, r)).find(|&g| free(&out, g)));
        if let Some(g) = cell {
            out.push(Slot { grid: g, ..*s });
            set[i] = true;
        }
    }
    for (i, s) in adds.iter().enumerate() {
        let (x, y) = s.grid;
        if skipped(s) || set[i] || x >= 0 || y >= 0 {
            continue;
        }
        let cell = (0..rows).find_map(|r| (0..cols).map(|c| (c, r)).find(|&g| free(&out, g)));
        if let Some(g) = cell {
            out.push(Slot { grid: g, ..*s });
        }
    }
    out
}

/// `OPTION_ASSIMILATE`, at no cell of its own: a captured city's first add,
/// which one alone never shows ([`filtered`]) and two together do.
pub const OPTION_ASSIMILATE: i32 = 0xc1;

/// **Whether building `gi`, selected alone, lays its ways out and nothing
/// else** (item 5710, `docs/CLIENT_INPUT.md` §145.6),
/// `IFaceOptions::options_disabled@00817990`: a city (`is(VILLAGE)`) whose
/// race is not its owner's; else, for a type that needs a city, one in such
/// a city or in none. A Barracks and an Airbase need none and are exempt.
/// Its answers 2 to 4 are for a neutralized building, which none is.
fn ways_out_alone(sim: &sim::Sim, gi: usize) -> bool {
    let b = &sim.buildings[gi];
    let types = &sim.tables.build_types;
    let Some(t) = b.ty.and_then(|t| types.get(t)) else {
        return false;
    };
    let village = types[(VILLAGE - BASE_BUILDTYPES) as usize].tree;
    let is_city = t
        .tree
        .zip(village)
        .is_some_and(|(t, v)| sim.tables.tech_tree.is(t, v, false));
    match b.city {
        Some(c) if is_city => sim.city_unassimilated(c),
        Some(_) => sim.building_unassimilated(gi),
        None => !is_city && !t.has(sim::cities::build::flags::NO_CITY),
    }
}

/// **`setup_selected`'s option filter** (item 5710): of the adds of one
/// building that [`ways_out_alone`] answers for, the seven it lays, each on
/// row 3 whatever its own (a Market's site has its rally point at (4, 3));
/// any other's as they are.
fn filtered(sim: &sim::Sim, gi: usize, mut adds: Vec<Slot>) -> Vec<Slot> {
    use crate::input::{OPTION_BACK_TO_WORK, OPTION_EJECT_ALL};
    /// `OPTION_DISBAND`'s neighbour, which no building adds.
    const NEXT_TO_DISBAND: i32 = OPTION_DISBAND + 1;
    if ways_out_alone(sim, gi) {
        adds.retain(|s| {
            matches!(
                s.option,
                OPTION_EJECT_ALL
                    | OPTION_ALARM
                    | OPTION_ALL_CLEAR
                    | OPTION_BACK_TO_WORK
                    | OPTION_GATHER
                    | OPTION_DISBAND
                    | NEXT_TO_DISBAND
            )
        });
        adds.iter_mut().for_each(|s| s.grid.1 = 3);
    }
    adds
}

/// **A Market's window lays its sales** (item 4960, `docs/RENDERER.md`
/// §6.28): `IFaceMarket::setup_selected@008134d0` runs the options'
/// three loops ([`place`]), then for each good, food, timber, metal and
/// oil, sets up the button at column 1, 2, 3 or 4 for the first `SELL`
/// of that good in row 2 and the first `BUY` in row 3, over whatever
/// stands there. Its `flags & 1` asks what `make_options` asked to add
/// them (the tribe bonus 4 or `BUY_SELL`), and no nuclear `embargo`, under
/// which the button is hidden and its cell lays nothing (item 5755); its
/// enabled state is the add's own test, so the add's `disable` stands.
pub fn market_lay(placed: Vec<Slot>, adds: &[Slot], embargo: bool) -> Vec<Slot> {
    let mut out = placed;
    for (option, row) in [(OPTION_SELL, 2), (OPTION_BUY, 3)] {
        for (good, col) in [(0, 1), (1, 2), (4, 3), (5, 4)] {
            let Some(s) = adds.iter().find(|s| s.option == option && s.ty == good) else {
                continue;
            };
            out.retain(|o| o.grid != (col, row));
            if !embargo {
                out.push(Slot {
                    grid: (col, row),
                    ..*s
                });
            }
        }
    }
    out
}

/// Coinage (`0x22f`), the one prerequisite of `BUY_SELL` (`0x2ad`), the bonus
/// that opens a Market's sales. The bonus is no technology and stands in no
/// list of them: asked for there, none but the Nubians sold (item 5731).
const COINAGE: i32 = super::pages::COINAGE as i32;
/// A good's stock under which `SELL` is greyed (`make_options`' `< 100`).
const SELL_FLOOR: i32 = 100;

/// **Whether `who` may trade at a Market** (`make_options`, and
/// `IFaceMarket`'s own two methods): the tribe bonus 4 or
/// `has_preq(BUY_SELL)`, which is Coinage held.
pub(crate) fn trades(sim: &sim::Sim, roster: &Roster, who: sim::Player) -> bool {
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let coinage = roster.techs.iter().find(|t| t.0 == COINAGE).map(|t| t.1);
    sim.tech.get(usize::from(who)).is_some_and(|p| {
        tree.has_tribe_bonus(setup, p, 4) || coinage.is_some_and(|t| tree.has_tech(setup, p, t))
    })
}

/// **A Market's `SELL` and `BUY` adds** (item 4960): `make_options`'
/// block under `is(MARKET)` and [`trades`], for each good but wealth and knowledge that `type_avail`s, `SELL` at
/// (−1, 2), greyed under a stock of 100, and `BUY` at (−1, 3), greyed
/// when the leader's wealth is under the good's buy price
/// (`LeaderData::calc_market_prices`, [`sim::Sim::calc_market_prices`]).
fn sales(sim: &sim::Sim, roster: &Roster, who: sim::Player) -> Vec<Slot> {
    let w = usize::from(who);
    let (Some(h), Some(l)) = (sim.economy.holdings.get(w), sim.economy.ledgers.get(w)) else {
        return Vec::new();
    };
    if !trades(sim, roster, who) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for g in [0usize, 1, 4, 5] {
        if !h.available[g] {
            continue;
        }
        let (buy, _) = sim.calc_market_prices(who, g);
        let ty = g as i32;
        out.push(Slot {
            option: OPTION_SELL,
            ty,
            disable: i32::from(l.bucket[g] < SELL_FLOOR),
            grid: (-1, 2),
        });
        out.push(Slot {
            option: OPTION_BUY,
            ty,
            disable: i32::from(l.bucket[2] < buy),
            grid: (-1, 3),
        });
    }
    out
}

/// **Whether an object of `owner`'s that `infiltrated` marks shows `who` its
/// bar** (item 5720, `docs/CLIENT_INPUT.md` §158.4): his own, one his own bit
/// marks (no ally's does), or anyone's once the game is decided.
pub(crate) fn shows(sim: &sim::Sim, who: sim::Player, owner: sim::Player, infiltrated: u8) -> bool {
    let bit = 1u8.checked_shl(who.into()).unwrap_or(0);
    owner == who || infiltrated & bit != 0 || sim.leaders.victory_checked
}

/// **Whether `sel` opens the Library's window for `who`** (items 5696, 5720,
/// 5731, `docs/CLIENT_INPUT.md` §158.4),
/// `IFaceMain::update_visibility@00809980`: a selection of finished
/// Libraries alone, and then the leader's first one
/// ([`sim::Sim::first_library`]), whichever is selected: his own, an ally's
/// or one that [`shows`]. With no first the ordinary window stays.
pub(crate) fn library_window(
    sim: &sim::Sim,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> bool {
    let Some(owner) = sel.first().map(|id| id.who) else {
        return false;
    };
    let library = |id: &sim::observe::ObjId| {
        let is = |b: &&sim::Building| (b.owner, b.index) == (id.who, id.o) && b.alive;
        let b = sim.buildings.iter().find(is);
        id.who == owner
            && b.is_some_and(|b| b.active && b.ty == Some((LIBRARY - BASE_BUILDTYPES) as usize))
    };
    let asked =
        |f: usize| sim.is_ally(who, owner) || shows(sim, who, owner, sim.buildings[f].infiltrated);
    sel.iter().all(library) && sim.first_library(owner).is_some_and(asked)
}

/// Another's buttons: [`DARK`], each add's own `disable` beside it.
fn dark(mut laid: Vec<Slot>) -> Vec<Slot> {
    laid.iter_mut().for_each(|s| s.disable |= DARK);
    laid
}

/// **The slots of `sel` for player `who`** on `sim`'s state: one of
/// `who`'s buildings selected alone, its adds ([`adds_of`]) placed on the
/// grid; a group of them, what every one adds ([`building_group`]); the
/// Library's window ([`super::library::window`], item 4934) where
/// [`library_window`] opens it; the Market's for one alone that shows
/// ([`market_lay`]), and else the ordinary window, with no sale (item 5731).
///
/// The building: `SelectGroup::make_options` asks the group's member and
/// no hits, and what ends it is `Object::close@00647160`, whose last write
/// zeroes its flags (`+8`): `alive` here. A city at no hits waiting for a
/// capture keeps its cells, a razed one loses them (item 5538).
///
/// Another's selection (item 5720): one alone that [`shows`], or that holds
/// one of `who`'s, a building inside and a unit aboard, lays its owner's bar whole and [`dark`]; more
/// than one only once the game is decided. An ally's building lays
/// [`another_s`] alone, live, its units and its Library as any other's.
pub fn selected(
    sim: &sim::Sim,
    roster: &Roster,
    art: &SlotArt,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> Vec<Slot> {
    let standing = |id: &sim::observe::ObjId| {
        let is = |b: &sim::Building| b.owner == id.who && b.index == id.o && b.alive;
        sim.buildings.iter().position(is)
    };
    let Some(owner) = sel.first().map(|id| id.who) else {
        return Vec::new();
    };
    let ally = owner != who && sim.is_ally(who, owner);
    let lit = |laid| if owner == who { laid } else { dark(laid) };
    // Item 4934: `IFACELIBRARY` in the grid's place. Item 5710: with no button
    // for one alone in a captured city (`IFaceLibrary::options_disabled@00806b50`).
    if library_window(sim, who, sel) {
        let shut = |id| standing(id).is_some_and(|gi| ways_out_alone(sim, gi));
        if sel.len() == 1 && sel.iter().all(shut) {
            return Vec::new();
        }
        return lit(super::library::window(sim, roster, owner));
    }
    // Item 4908: a group's cells, `SelectGroup::make_options@00716320`.
    if sel.len() > 1 {
        if !shows(sim, who, owner, 0) {
            return Vec::new();
        }
        let own = |id: &sim::observe::ObjId| standing(id).filter(|_| id.who == owner);
        let Some(members) = sel.iter().map(own).collect::<Option<Vec<_>>>() else {
            return lit(place(&group_arm(sim, art, owner, sel), art.cells));
        };
        if ally {
            return Vec::new();
        }
        return lit(place(
            &building_group(sim, roster, art, &members),
            art.cells,
        ));
    }
    let [id] = sel else {
        return Vec::new();
    };
    let this = |u: &&sim::Unit| u.alive() && u.owner == owner && u.index == id.o;
    if let Some(u) = sim.units.iter().position(|u| this(&u)) {
        let mut aboard = sim.cargo_chain(u).into_iter();
        if !shows(sim, who, owner, sim.units[u].infiltrated)
            && !aboard.any(|c| sim.units[c].owner == who)
        {
            return Vec::new();
        }
        return lit(place(&unit_arm(sim, art, owner, sel), art.cells));
    }
    let Some(gi) = standing(id) else {
        return Vec::new();
    };
    let shown = shows(sim, who, owner, sim.buildings[gi].infiltrated);
    // Item 5655: another slot's lays the way out of the console's own.
    if ally {
        return place(&filtered(sim, gi, another_s(sim, gi, who)), art.cells);
    }
    if !shown && !crate::input::holds_own(sim, gi, who) {
        return Vec::new();
    }
    let mut adds = Adds::default();
    adds_of(sim, roster, art, gi, None, &mut adds);
    let adds = adds.slots();
    // The Market's sales go over what the filter left, live (item 5710).
    let placed = place(&filtered(sim, gi, adds.clone()), art.cells);
    // Item 5731: with its window, which one of another's that shows nothing and
    // holds one of `who`'s has not.
    if shown && sim.buildings[gi].ty == Some((MARKET - BASE_BUILDTYPES) as usize) {
        return lit(market_lay(placed, &adds, sim.nuke_embargo(owner) != 0));
    }
    lit(placed)
}

/// **What building `gi` adds** to the list (`BuildOut::make_options
/// @00629ed0`), in its order, for its own leader: every type's (item 5696, `docs/CLIENT_INPUT.md`
/// §158.4). `group` is `None` for one selected alone and, for a member of a
/// group, whether anybody is inside one of the group's (`COUNT_GARRISON`).
///
/// Its predicates, as the export reads them, and where ours stand in:
/// - the rename: the building `is(VILLAGE)`, the selection holds one
///   (`get_num_cap_const == 1`), the game is no scenario (a lobby game is
///   not), and the building is not the Forbidden City;
/// - the trains and the units' research (the loops at the export's lines
///   235 to 720). A unit's research stands a row under its line's train, but
///   for the Militia's (item 5676);
/// - the next of a trained unit's line ([`next_in_line`], :453 to :720);
/// - the garrison's way out ([`garrison`]) and the rally point ([`rally`],
///   item 4928), which stands outside the `is_active` block (139 to 792);
/// - the alarm: the building is its city's centre, the city's race its
///   owner's (item 5710) and the selection under
///   two; `OPTION_ALL_CLEAR` when the city's alarm is up;
/// - ahead of them all, [`OPTION_ASSIMILATE`] of a city whose race is not
///   (item 5710), whose trains are greyed: `BuildData::can_make` is 0 there;
/// - a Missile Silo's `OPTION_ATTACK_GROUND` at (2, 0) with somebody
///   inside, a site's too;
/// - a Market's sales and the technologies ([`research`]);
/// - the upgrades, of a city, a Tower, a Fort and a Lookout ([`UPGRADED`])
///   alone: each building type over `VILLAGE..0x21f` the building may queue (`queue_here`), not its own type, not being researched,
///   always greyed; the ending technology's age check is not built (the
///   lobby's last age passes every type).
fn adds_of(
    sim: &sim::Sim,
    roster: &Roster,
    art: &SlotArt,
    gi: usize,
    group: Option<bool>,
    adds: &mut Adds,
) {
    let b = &sim.buildings[gi];
    let (who, alone) = (b.owner, group.is_none());
    let held = group.unwrap_or(false);
    let Some(bty) = b.ty else {
        return;
    };
    let ti = bty as i32 + BASE_BUILDTYPES;
    let tree = &sim.tables.tech_tree;
    let tree_of = |ti: i32| {
        sim.tables
            .build_types
            .get(usize::try_from(ti - BASE_BUILDTYPES).ok()?)?
            .tree
    };
    let Some(bt) = tree_of(ti) else {
        return;
    };
    let is = |x: i32| tree_of(x).is_some_and(|x| tree.is(bt, x, false));
    let (village, market, silo) = (is(VILLAGE), is(MARKET), is(MISSILESILO));
    let inside = held || sim.squads_inside(gi) != 0;
    let captured = sim.building_unassimilated(gi);
    if captured && sim.building_is_city(gi) {
        adds.add(Slot::typeless(OPTION_ASSIMILATE, (-1, -1)));
    }
    if b.active {
        if village && alone && !is(FORBIDDENCITY) {
            adds.add(Slot::typeless(OPTION_RENAME_CITY, (3, 0)));
        }
        let militia = sim.tables.unit_types[(MILITIA - BASE_UNITTYPES) as usize].tree;
        let below = |ty: i32, option: i32| {
            let u = sim.tables.unit_types[(ty - BASE_UNITTYPES) as usize].tree;
            let line = u.zip(militia).is_some_and(|(u, m)| tree.is(u, m, false));
            i32::from(option == crate::input::OPTION_RESEARCH && !line)
        };
        let offered = roster.offered(sim, usize::from(who), ti, true).into_iter();
        let units = offered.filter(|b| (BASE_UNITTYPES..BASE_BUILDTYPES).contains(&b.ty));
        adds.extend(units.filter_map(|u| {
            let (x, y) = art.grid(u.ty)?;
            Some(Slot {
                option: u.option,
                ty: u.ty,
                disable: if captured { 2 } else { u.disable },
                grid: (x, y + below(u.ty, u.option)),
            })
        }));
        if !captured {
            next_in_line(sim, roster, art, who, ti, adds);
        }
    }
    // Items 5564 and 5577: the garrison's way out, and Back to Work.
    adds.extend(garrison(sim, gi, held));
    adds.extend(rally(
        sim,
        ti,
        market,
        silo,
        inside || sim.garrison_limit(gi) != 0,
    ));
    // Past the rally point, finished or not (item 5676): the Airbase's
    // three, and a Dock's `TRANSPORT`, always greyed.
    if ti == crate::input::AIRPORT {
        let air = [(OPTION_REPEAT, 1), (OPTION_RECALL, 2), (OPTION_SCRAMBLE, 0)];
        adds.extend(air.map(|(o, x)| Slot::typeless(o, (x, 3))));
    } else if is(DOCK) {
        adds.add(Slot {
            disable: 1,
            ..Slot::typeless(crate::input::OPTION_TRANSPORT, (1, 3))
        });
    }
    // Finished or not, as the rally point.
    if silo && inside {
        adds.add(Slot::typeless(crate::input::OPTION_ATTACK_GROUND, (2, 0)));
    }
    if !b.active {
        return;
    }
    let centre = b
        .city
        .and_then(|c| sim.cities.cities.get(c))
        .filter(|c| c.building == gi && village && alone && !captured);
    if let Some(c) = centre {
        let option = if c.alarm {
            OPTION_ALL_CLEAR
        } else {
            OPTION_ALARM
        };
        adds.add(Slot::typeless(option, (4, 0)));
    }
    if market {
        adds.extend(sales(sim, roster, who));
    }
    for slot in research(sim, roster, art, who, bt) {
        // A held one stands at column 1, which no type's own cell is.
        let held = crate::input::GOV_TYPES.contains(&slot.ty) && slot.grid.0 == 1;
        adds.count(slot, if held { HELD_GOVERNMENT_ADDS } else { 1 });
    }
    let upgrades = UPGRADED.into_iter().any(is);
    for t in (VILLAGE..END_UPGRADES).filter(|_| upgrades) {
        let Some(tt) = tree_of(t) else { continue };
        if t != ti && tree.queue_here(bt, tt) && !sim.researching(who, tt) {
            adds.add(Slot {
                option: OPTION_UPGRADE,
                ty: t,
                disable: 1,
                grid: (0, 3),
            });
        }
    }
}

/// **The next type of a trained unit's line, in the cell under its train**
/// (item 5696, `docs/CLIENT_INPUT.md` §158.4): `make_options`' second loop
/// over the units (:453 to :720). For each unit building `ti` trains now
/// (`can_make` 4, no Merchant nor Fur Trapper) whose cell below no add took,
/// the first that stands of its `jump`, its `upgrade` and its `jump` again:
/// one the leader may research, or may yet, unowned and within an age of
/// the leader's, and not being researched. Greyed unless it may be researched
/// now. The `jump`'s first turn asks its prerequisites too, and where it may
/// not be researched yet the `upgrade` has its turn as well.
fn next_in_line(
    sim: &sim::Sim,
    roster: &Roster,
    art: &SlotArt,
    who: sim::Player,
    ti: i32,
    adds: &mut Adds,
) {
    use crate::input::{
        AIRCRAFTCARRIER, BOMBARDSHIP, DREADNOUGHT, MACHINEGUN, OPTION_RESEARCH, OPTION_TRAIN,
        RIFLEMAN,
    };
    use sim::tech::{AVAILABLE, RESEARCHABLE};
    /// `MERCHANT`, `MERCHANTDUTCH` and `FURTRAPPER`, which the loop skips.
    const NO_LINE: [i32; 3] = [0x3d, 0x3e, 0x190];
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let units = &sim.tables.unit_types;
    let unit = |ty: i32| units.get(usize::try_from(ty - BASE_UNITTYPES).ok()?);
    let id = |ty: i32| unit(ty)?.tree;
    let trains = roster.trains.get((ti - BASE_BUILDTYPES) as usize);
    let (Some(trains), Some(p)) = (trains, sim.tech.get(usize::from(who))) else {
        return;
    };
    // A type of the line: its `TypeIndex`, and whether it may be researched.
    let next = |t: Option<usize>| {
        let t = tree.get_graft(setup, p, t)?;
        let at = units.iter().position(|u| u.tree == Some(t))?;
        if units[at].combat.obj_masks & 0x400_0000 != 0 {
            return None;
        }
        let avail = sim.type_avail(who, t);
        let later = || {
            tree.type_eligible(setup, p, t, true) != 0
                && !p.tech[t]
                && tree.age_in(setup, t) <= p.ages + 1
        };
        (avail >= RESEARCHABLE || later()).then_some((at as i32 + BASE_UNITTYPES, t, avail))
    };
    for &ty in trains {
        let (Some(u), Some(t), Some((x, y))) = (unit(ty), id(ty), art.grid(ty)) else {
            continue;
        };
        let is = |x: i32| id(x).is_some_and(|x| tree.is(t, x, false));
        let owns = |x: i32| tree.get_graft(setup, p, id(x)).is_some_and(|x| p.tech[x]);
        let carriers = || id(AIRCRAFTCARRIER).is_some_and(|c| sim.type_avail(who, c) != 0);
        if u.combat.obj_masks & 0x400_0000 != 0
            || sim.type_avail(who, t) != AVAILABLE
            || NO_LINE.contains(&ty)
            || is(BOMBARDSHIP) && !is(DREADNOUGHT) && carriers()
            || is(MACHINEGUN) && !owns(RIFLEMAN)
        {
            continue;
        }
        let cell = (x, y + 1);
        let line = &tree.types[t];
        for (turn, of) in [line.jump, line.upgrade, line.jump].into_iter().enumerate() {
            if adds.0.iter().any(|(s, _)| s.grid == cell) {
                break;
            }
            let Some((ty, t, avail)) = next(of).filter(|n| !sim.researching(who, n.1)) else {
                continue;
            };
            // The `upgrade`'s turn alone does not ask whether its type stands:
            // the Militia's at a Tower is counted twice.
            let stands = |(s, _): &(Slot, usize)| {
                s.ty == ty && [OPTION_RESEARCH, OPTION_TRAIN].contains(&s.option)
            };
            let asked = turn == 0 && !tree.has_preq(setup, p, t);
            if asked || turn != 1 && adds.0.iter().any(stands) {
                continue;
            }
            adds.add(Slot {
                option: OPTION_RESEARCH,
                ty,
                disable: i32::from(avail != RESEARCHABLE),
                grid: cell,
            });
            if turn == 1 || avail >= RESEARCHABLE {
                break;
            }
        }
    }
}

/// **What building `gi` adds for its garrison** (items 5564, 5577 and
/// 5650, `docs/CLIENT_INPUT.md` §131.1), `BuildOut::make_options@00629ed0`
/// run on 79 cases: with somebody inside it, or inside another building of
/// the selection (`held`, `COUNT_GARRISON`), `OPTION_EJECT_ALL` at (2, 3),
/// a Market's at (3, 0), an Airbase's, a Missile Silo's and a site's
/// (`is_active`, asked past the Market's arm; item 5655) not at all; and
/// ahead of it `OPTION_BACK_TO_WORK` at (1, 3) by the building's own type
/// and garrison alone ([`sim::Sim::lays_back_to_work`]).
pub(crate) fn garrison(sim: &sim::Sim, gi: usize, held: bool) -> Vec<Slot> {
    use crate::input::{AIRPORT, OPTION_BACK_TO_WORK, OPTION_EJECT_ALL};
    let types = &sim.tables.build_types;
    let tree_of = |ti: i32| types.get(usize::try_from(ti - BASE_BUILDTYPES).ok()?)?.tree;
    let bt = sim.buildings[gi].ty.and_then(|t| types.get(t)?.tree);
    let is = |x: i32| {
        bt.zip(tree_of(x))
            .is_some_and(|(b, x)| sim.tables.tech_tree.is(b, x, false))
    };
    if !held && sim.squads_inside(gi) == 0 || is(AIRPORT) || is(MISSILESILO) {
        return Vec::new();
    }
    if is(MARKET) {
        return vec![Slot::typeless(OPTION_EJECT_ALL, (3, 0))];
    }
    if !sim.buildings[gi].active {
        return Vec::new();
    }
    let work = sim
        .lays_back_to_work(gi)
        .then(|| Slot::typeless(OPTION_BACK_TO_WORK, (1, 3)));
    work.into_iter()
        .chain([Slot::typeless(OPTION_EJECT_ALL, (2, 3))])
        .collect()
}

/// **What an ally's building `gi` adds for `who`'s own units inside it**
/// (item 5655, `docs/CLIENT_INPUT.md` §131.1), none where it holds none:
/// `OPTION_EJECT_ALL` at (2, 3) alone, ahead of every question of its type,
/// its being finished or the game's being decided. Any other's lays its
/// owner's bar (item 5720).
fn another_s(sim: &sim::Sim, gi: usize, who: sim::Player) -> Vec<Slot> {
    if !crate::input::holds_own(sim, gi, who) {
        return Vec::new();
    }
    vec![Slot::typeless(crate::input::OPTION_EJECT_ALL, (2, 3))]
}

/// How often `make_options`' research loop adds a government already held:
/// once in each of its three passes (item 5696).
const HELD_GOVERNMENT_ADDS: usize = 3;

/// **The options' list as `Options::add@0072c290` keeps it** (item 5696): an
/// add of an option and type that stands is counted on the one there, whose
/// cell stands, greyed where every add is.
#[derive(Default)]
struct Adds(Vec<(Slot, usize)>);

impl Adds {
    fn add(&mut self, slot: Slot) {
        self.count(slot, 1);
    }

    fn count(&mut self, slot: Slot, n: usize) {
        let same = |(s, _): &&mut (Slot, usize)| (s.option, s.ty) == (slot.option, slot.ty);
        match self.0.iter_mut().find(same) {
            Some((s, count)) => {
                s.disable = s.disable.min(slot.disable);
                *count += n;
            }
            None => self.0.push((slot, n)),
        }
    }

    fn slots(&self) -> Vec<Slot> {
        self.0.iter().map(|a| a.0).collect()
    }
}

impl Extend<Slot> for Adds {
    fn extend<T: IntoIterator<Item = Slot>>(&mut self, slots: T) {
        slots.into_iter().for_each(|s| self.add(s));
    }
}

/// **What a group of `who`'s buildings lays** (items 5650 and 5696,
/// `docs/CLIENT_INPUT.md` §131.1), `SelectGroup::make_options@00716320` run
/// on 559 selections: each member adds its own to the one list ([`adds_of`]),
/// the first add's cell is kept, and `Options::purge@0072bfd0` drops an option counted
/// fewer times than the group holds members. One a member adds more than
/// once outlives a member that adds none: a Senate's held governments
/// ([`HELD_GOVERNMENT_ADDS`]) beside one or two others, and a Tower's next of
/// the Militia's line, met by both loops over the units, beside one.
fn building_group(sim: &sim::Sim, roster: &Roster, art: &SlotArt, members: &[usize]) -> Vec<Slot> {
    // The population's count, in which a decoy is none (item 5655); a
    // member's own is the squads'.
    let held = members.iter().any(|&b| sim.num_inside(b) != 0);
    let mut merged = Adds::default();
    for &gi in members {
        adds_of(sim, roster, art, gi, Some(held), &mut merged);
    }
    merged.0.retain(|&(_, count)| count >= members.len());
    merged.slots()
}

/// `LIBRARY`: with `MARKET`, the types whose `disband` button shows.
pub(crate) const LIBRARY: i32 = 0x1b3;

/// **Whether the selected building shows the `disband` button** (item
/// 4952, `docs/RENDERER.md` §6.28): `update_selected@00823790` sets its
/// `flags & 1` for building type `bty` when it `is(LIBRARY)` or
/// `is(MARKET)`, `ObjectTypeData::is@0065f7d0`'s `is_list` (the tech
/// tree's `is` with `strict` clear). The object being a building and the
/// console's is the caller's.
pub fn disbands(sim: &sim::Sim, bty: usize) -> bool {
    let types = &sim.tables.build_types;
    let tree_of = |ti: i32| types.get(usize::try_from(ti - BASE_BUILDTYPES).ok()?)?.tree;
    let Some(bt) = types.get(bty).and_then(|t| t.tree) else {
        return false;
    };
    [LIBRARY, MARKET]
        .into_iter()
        .any(|x| tree_of(x).is_some_and(|x| sim.tables.tech_tree.is(bt, x, false)))
}

/// **The rally point** (item 4928), `make_options`' gather block (the
/// export's lines 793 to 898): reached when the building's basic type
/// trains (`build_flags` at `+0x2c0` below zero, [`sim::cities::build::flags::TRAINS`])
/// or its own type is one of [`RALLY_TYPES`]. A Market (`is(0x1b4)`)
/// takes `OPTION_GATHER` at (4, 0); any other at (3, 3), unless it
/// `is(0x208)` or is type `0x1a4`.
///
/// Item 5696: any other type's too where it `holds` somebody, or may (a
/// Tower's garrison limit), or another of the selection does; a site's
/// among them. With a pick armed the bar is [`under_a_pick`]'s.
fn rally(sim: &sim::Sim, ti: i32, market: bool, silo: bool, holds: bool) -> Option<Slot> {
    let types = &sim.tables.build_types;
    let mut basic = usize::try_from(ti - BASE_BUILDTYPES).ok()?;
    while let Some(f) = types.get(basic)?.from {
        basic = f;
    }
    let trains = types[basic].flags & sim::cities::build::flags::TRAINS != 0;
    if !trains && !RALLY_TYPES.contains(&ti) && !holds {
        return None;
    }
    if market {
        return Some(Slot::typeless(OPTION_GATHER, (4, 0)));
    }
    (!silo && ti != UNIVERSITY).then(|| Slot::typeless(OPTION_GATHER, (3, 3)))
}

/// **The bar under an armed pick** (item 5698, `docs/CLIENT_INPUT.md` §163),
/// `Options::selecting_spot`, of `who`'s selection `sel`, which lays `laid`
/// with none: `CANCEL` at (4, 3) alone, behind the rally pick's
/// (`rally`) `OPTION_CLEAR_GATHER` at (0, 0), for a building, finished or
/// not, a unit or a group. An ally's building returns ahead of the question
/// and keeps `laid`; another's selection is asked where it lays a bar, and
/// its buttons are [`DARK`]: a press on them leaves the pick standing (item
/// 5720). A unit whose type has `0x8000000` of `obj_masks` adds nothing.
///
/// Item 5710: a building [`ways_out_alone`] answers for lays neither, and two
/// captured cities their [`OPTION_ASSIMILATE`] too, at the first free cell.
pub fn under_a_pick(
    sim: &sim::Sim,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
    laid: Vec<Slot>,
    rally: bool,
) -> Vec<Slot> {
    let theirs = sel.iter().find(|id| id.who != who);
    if let Some(theirs) = theirs
        && (laid.is_empty()
            || sim.is_ally(who, theirs.who) && sim.building_by_o(theirs.who, theirs.o).is_some())
    {
        return laid;
    }
    let types = &sim.tables.unit_types;
    let adds = |id: &sim::observe::ObjId| {
        sim.building_by_o(id.who, id.o).is_some()
            || sim.units.iter().any(|u| {
                let silent = |t: usize| types[t].combat.obj_masks & 0x800_0000 != 0;
                let this = u.owner == id.who && u.index == id.o;
                this && u.alive() && u.captain && !u.ty.is_some_and(silent)
            })
    };
    if !sel.iter().any(adds) {
        return Vec::new();
    }
    let clear = rally.then(|| Slot::typeless(OPTION_CLEAR_GATHER, (0, 0)));
    let cancel = Slot::typeless(crate::input::OPTION_CANCEL, (4, 3));
    let assimilate = laid.iter().any(|s| s.option == OPTION_ASSIMILATE);
    let assimilate = assimilate.then(|| Slot::typeless(OPTION_ASSIMILATE, (-1, -1)));
    let adds = clear
        .into_iter()
        .chain([cancel])
        .chain(assimilate)
        .collect();
    let alone = match sel {
        [id] => sim.building_by_o(id.who, id.o),
        _ => None,
    };
    let adds = match alone {
        Some(gi) => filtered(sim, gi, adds),
        None => adds,
    };
    let laid = place(&adds, (5, 4));
    if theirs.is_some() { dark(laid) } else { laid }
}

/// **The technologies' research** (item 4926): `make_options`' research
/// loop ([`Roster::researched`]) in the order its adds reach
/// `Options::add`, the Library's tail last, each at its type's
/// `GRID_X`/`GRID_Y`. A government already held is added at column 1 of
/// its row (the export's `iVar9 = 1` at `LAB_0062b70f`).
fn research(
    sim: &sim::Sim,
    roster: &Roster,
    art: &SlotArt,
    who: sim::Player,
    bt: usize,
) -> Vec<Slot> {
    roster
        .researched(sim, usize::from(who), bt)
        .into_iter()
        .filter_map(|(ty, disable, pass)| {
            let (x, y) = art.grid(ty)?;
            let held_gov = pass == 0 && disable == 1;
            Some(Slot {
                option: crate::input::OPTION_RESEARCH,
                ty,
                disable,
                grid: (if held_gov { 1 } else { x }, y),
            })
        })
        .collect()
}

/// The cells a build page's three turns take, on every page: `BACK`
/// (2, 3), `NEXT` (3, 3) and `CANCEL` (4, 3), in the order the page adds
/// them (item 5392: the 18 files of `~/ron-data/pages`, 36 citizens'
/// 108 pages, each with the three at these cells).
pub const TURN_CELLS: [(i32, (i32, i32)); 3] = [
    (crate::input::OPTION_BACK, (2, 3)),
    (crate::input::OPTION_NEXT, (3, 3)),
    (crate::input::OPTION_CANCEL, (4, 3)),
];

/// **A citizen's build page** (item 5392, `docs/RENDERER.md` §6.28):
/// page `page`'s buildings ([`Roster::build_pages`], the original's adds
/// in their order, each with its `disable`) at their rules' cells
/// ([`SlotArt::build_grid`]), then the three turns ([`TURN_CELLS`]),
/// placed as `setup_selected` places any adds ([`place`]). A building
/// whose record writes no cell is added at (−1, −1), which the third
/// loop seats in the first free cell.
pub fn page_arm(
    sim: &sim::Sim,
    roster: &Roster,
    art: &SlotArt,
    who: sim::Player,
    page: i32,
) -> Vec<Slot> {
    let mut adds: Vec<Slot> = roster
        .build_pages(sim, usize::from(who))
        .into_iter()
        .filter(|b| b.option == page)
        .map(|b| Slot {
            option: b.option,
            ty: b.ty,
            disable: b.disable,
            grid: art.build_grid(b.ty).unwrap_or((-1, -1)),
        })
        .collect();
    adds.extend(TURN_CELLS.map(|(option, grid)| Slot::typeless(option, grid)));
    place(&adds, art.cells)
}

/// **The unit arm** (item 4887, `docs/RENDERER.md` §6.28): for one of
/// `who`'s citizens selected alone, `UnitOut::make_options@00615fc0`'s
/// standard adds ([`crate::input::standard_adds`], the add order of the
/// roster's plain panel), each at the cell the export passes
/// `Options::add` ([`crate::input::standard_cell`]), not yet placed.
/// Any other unit of `who`'s gets its own standard cells (items 4901, 5702,
/// [`crate::input::other_unit_adds`]). Empty for any other selection: a
/// group (whose union is [`group_arm`]'s), a missile, or a
/// citizen's build page (the caller passes no selection while one is
/// open). A spell's add has no cell
/// here and stays a row of the roster.
pub fn unit_arm(
    sim: &sim::Sim,
    art: &SlotArt,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> Vec<Slot> {
    let [id] = sel else {
        return Vec::new();
    };
    let Some(u) = crate::input::citizen_of(sim, who, *id) else {
        // Item 4901: any other land unit's standard cells, after its
        // spells (item 4911): `make_options`' spell loop comes first for a
        // unit that is no citizen.
        let adds = crate::input::other_unit_adds(sim, who, *id);
        if adds.is_empty() {
            return Vec::new();
        }
        let mut out = sim
            .units
            .iter()
            .position(|x| x.alive() && x.owner == who && x.index == id.o)
            .map(|u| spell_adds(sim, art, u))
            .unwrap_or_default();
        out.extend(adds.into_iter().map(|(b, grid)| Slot {
            option: b.option,
            ty: -1,
            disable: b.disable,
            grid,
        }));
        return out;
    };
    let two = crate::input::two_pages(sim);
    let mut out: Vec<Slot> = Vec::new();
    for (_, b) in crate::input::standard_adds(sim, u) {
        if b.ty >= 0 {
            continue;
        }
        // Item 4911: the spell loop sits between the citizen's alarm and
        // its garrison (`standard_panel`'s order).
        if b.option == crate::input::OPTION_GARRISON {
            out.extend(spell_adds(sim, art, u));
        }
        if let Some(grid) = crate::input::standard_cell(b.option, two) {
            out.push(Slot {
                option: b.option,
                ty: -1,
                disable: b.disable,
                grid,
            });
        }
    }
    out
}

/// `MORPH`, the craft the spell loop skips by row (`0x296`).
const MORPH: i32 = 0x296;
/// `THESENATOR` (`0x161`): a caster of this lineage lays its Bribe at
/// column 4, not the row's own.
const THESENATOR: usize = 0x161;

/// **A unit's spells as cells** (item 4911, `docs/RENDERER.md` §6.28):
/// `UnitOut::make_options@00615fc0`'s spell loop over the rows
/// `0x275..0x2ac`, for unit `u`: each craft it can be handed
/// ([`sim::Sim::unit_crafts`], `is_castable`), not `MORPH` and not
/// `TRANSPORT`, is `Options::add(OPTION_SPELL, grid_x, 1, row, ·)`: the
/// row's own `TypeData::grid_x` (`+0x5c`, `craftrules.xml`'s `GRID_X`),
/// on row 1. The Bribe (`BASE_SPELLTYPES`) of a Senator takes column 4.
///
/// The loop's pack test, the profile's `prefs & 2` clear (the fresh
/// profile's) and `semaphore[1] & 8` taken clear: a pack (`TypeData::
/// is_pack`, vtable `+0x50`) only for a unit that `is_rare_collector` and
/// is not packed (`unit_masks & 0x80000`); an unpack (`+0x54`) never, as
/// its arm wants `semaphore[1] & 8`, or `prefs & 2` with an attack.
///
/// Not built: `disable` is 0 (`LeaderData::has_spell`'s research and
/// `type_avail`, `is_busy` and `is_casting` grey it; no held add is
/// greyed). A Carrier's `BUILDAIR` is typed with the plane it builds, the
/// leader's Fighter-Bomber (item 5702). Checked against the
/// original's adds on every held packet (`HUD_SPELL_CELLS`).
pub fn spell_adds(sim: &sim::Sim, art: &SlotArt, u: usize) -> Vec<Slot> {
    use sim::ids::spell::{FIRST, TRANSPORT};
    let senator = sim.units[u].ty.is_some_and(|t| {
        sim.tables.unit_types[t]
            .tree
            .is_some_and(|tr| sim.tables.tech_tree.is(tr, THESENATOR, false))
    });
    let unit = &sim.units[u];
    let pack = sim.is_rare_collector(u) && !unit.combat.packed;
    sim.unit_crafts(u)
        .into_iter()
        .filter(|c| c.t != MORPH && c.t != TRANSPORT)
        .filter(|c| !sim::orders::spell::is_unpack(c.t))
        .filter(|c| pack || !sim::orders::spell::is_pack(c.t))
        .filter_map(|c| {
            let x = if c.t == FIRST && senator {
                4
            } else {
                art.craft_column(c.t)?
            };
            let ty = if c.t == crate::input::BUILDAIR {
                crate::input::trained_as(Some(sim), usize::from(unit.owner), 0x134)
            } else {
                c.t
            };
            Some(Slot {
                option: crate::input::OPTION_SPELL,
                ty,
                disable: 0,
                grid: (x, 1),
            })
        })
        .collect()
}

/// `SPY`, the lineage `SelectGroup::make_options` asks second
/// (`TypeIndex` `0x3a`).
const SPY: usize = 0x3a;

/// **A group of units' cells** (item 4908, `docs/RENDERER.md` §6.28):
/// `SelectGroup::make_options@00716320` for a selection of more than one
/// of `who`'s units. Each member alive and its squad's captain
/// (`UnitData::is_captain`, vtable `+0xe8`) calls its own `make_options`
/// (vtable `+0x54`, [`unit_arm`]'s), in four passes over the selection's
/// order:
/// 1. a hero (`UnitData::is_hero`, vtable `+0xc4`: `unit_flags2 & 0x20`);
/// 2. a Spy or a Supply Wagon by lineage (`is(0x3a)`, `is(0x3f)`);
/// 3. a type outside `0x32..=0x35` (the citizens and the scholars) with
///    an attack (`+0x1e8`);
/// 4. every other.
///
/// `Options::add@0072c290` keys an add on its option and type: a second
/// add of a pair already listed keeps the first's cell, and greys it only
/// where both are greyed (`disable` becomes 0 when either is, else the
/// two or'd). So the group's cells are the union of its members', placed
/// as one list. Empty where a member is another player's (the original
/// returns for a foreign group of more than one) or a building
/// ([`building_group`]'s).
pub fn group_arm(
    sim: &sim::Sim,
    art: &SlotArt,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> Vec<Slot> {
    use sim::ai::ai_load::uflags2::FLAG2_GENERAL;
    let base = rondata::load::BASE_UNITTYPES;
    let mut members: Vec<(u8, sim::observe::ObjId)> = Vec::new();
    for id in sel {
        if id.who != who {
            return Vec::new();
        }
        let Some(u) = sim
            .units
            .iter()
            .position(|u| u.alive() && u.owner == who && u.index == id.o)
        else {
            if sim
                .buildings
                .iter()
                .any(|b| b.owner == who && b.index == id.o && b.alive)
            {
                return Vec::new();
            }
            continue;
        };
        let unit = &sim.units[u];
        let Some(t) = unit.ty.filter(|_| unit.captain) else {
            continue;
        };
        let ut = &sim.tables.unit_types[t];
        let line_is = |x: usize| {
            ut.tree
                .is_some_and(|tr| sim.tables.tech_tree.is(tr, x, false))
        };
        let index = t as i32 + base;
        let pass = if ut.cols.flag2(FLAG2_GENERAL) {
            0
        } else if line_is(SPY) || line_is(sim::ids::ty::SUPPLYWAGON) {
            1
        } else if !(0x32..=0x35).contains(&index)
            && sim.profile(sim::combat::Obj::Unit(u)).attack != 0
        {
            2
        } else {
            3
        };
        members.push((pass, *id));
    }
    members.sort_by_key(|&(pass, _)| pass);
    let mut out: Vec<Slot> = Vec::new();
    for (_, id) in members {
        for s in unit_arm(sim, art, who, &[id]) {
            match out
                .iter_mut()
                .find(|o| o.option == s.option && o.ty == s.ty)
            {
                Some(o) => {
                    o.disable = if o.disable == 0 || s.disable == 0 {
                        0
                    } else {
                        o.disable | s.disable
                    }
                }
                None => out.push(s),
            }
        }
    }
    out
}

/// A texture page's id, a cell on its grid, and its `tex_clip` (item
/// 4939: which side `clip_scale` keeps, [`super::selected::clip_scale`]).
type PageCell = (String, i32, i32, i32);

/// **The slots' art, off the install**: each option's and each type's
/// picture, each type's cell, the button classes' rectangles and the
/// overlays, and the pages they name.
pub struct SlotArt {
    /// `options.xml`'s entries in order, `None` for one with no picture.
    options: Vec<Option<PageCell>>,
    /// Per unit record: its `GRID_X`/`GRID_Y`, and its picture (the
    /// `{GRAPH}-DEFAULT-AGE0` entry of `unit_graphics.xml`).
    units: Vec<((i32, i32), Option<PageCell>)>,
    /// Per building record: its picture (`TEX_ID`, `TEX_COL`, `TEX_ROW`).
    builds: Vec<Option<PageCell>>,
    /// Item 4890: per unit record, its `object` button's picture for each
    /// age tier, `{GRAPH}-DEFAULT-AGE0`, `-AGE3` and `-AGE5`.
    unit_faces: Vec<[Option<PageCell>; 3]>,
    /// Per technology record: its cell and picture.
    techs: Vec<((i32, i32), Option<PageCell>)>,
    /// Item 4911: per craft record (`craftrules.xml`, rows `0x275..`), its
    /// `GRID_X` and its picture.
    crafts: Vec<(i32, Option<PageCell>)>,
    /// `IFACEBUTTONDATA`'s `tex` rectangle (the cell (0, 0) of every page):
    /// left, top, width, height.
    base: Crop,
    /// Item 4754: `IFACEBUTTON_BUILDING`'s own `tex` rectangle
    /// (`TEX_BUILDINGS_0`), the cell (0, 0) a building's picture is moved
    /// from.
    building_base: Crop,
    /// Item 4890: `IFACEBUTTON_UNIT`'s own `tex` rectangle
    /// (`TEX_UNITS_0`).
    unit_base: Crop,
    /// Item 5619: its `small_tex` rectangle (`TEX_UNITS_0_HALF`), a divided
    /// cell's.
    unit_small_base: Crop,
    /// `def_overlay_texs0` and `def_overlay_texs1` on `TEX_COMMON`.
    overlays: [Crop; 2],
    /// The grid's columns and rows (`num_x_slots`, `num_y_slots`).
    pub cells: (i32, i32),
    /// Item 5392: per building record, its `GRID_X`/`GRID_Y`, the cell
    /// its button takes on a citizen's build page.
    build_grids: Vec<(i32, i32)>,
    /// Each page named above, decoded, by its id.
    pages: std::collections::BTreeMap<String, render::tga::Image>,
    /// Item 4934: the Library's window, `IFACELIBRARY`.
    pub library: Option<super::library::Art>,
    /// Item 4961: a Market's sales, `interface.txt`'s `#IFACEMARKET`.
    pub market: Option<super::market::Art>,
}

fn tag_text<'a>(rec: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let at = rec.find(&open)? + open.len();
    let len = rec[at..].find('<')?;
    Some(rec[at..at + len].trim())
}

/// What a page's half-size sheet's id ends in (`interface.xml`'s own names).
const HALF: &str = "_HALF";

/// The records of `xml` opened by `<{tag}` and a space, `>` or `/`, in
/// order, comments removed: each record's text up to the next.
fn records(xml: &str, tag: &str) -> Vec<String> {
    let mut clean = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(at) = rest.find("<!--") {
        clean.push_str(&rest[..at]);
        rest = rest[at..].split_once("-->").map_or("", |(_, r)| r);
    }
    clean.push_str(rest);
    let open = format!("<{tag}");
    let mut out = Vec::new();
    let mut parts = clean.split(&open);
    parts.next();
    for p in parts {
        if p.starts_with([' ', '>', '/', '\n', '\t', '\r']) {
            out.push(p.to_string());
        } else if let Some(last) = out.last_mut() {
            last.push_str(&open);
            last.push_str(p);
        }
    }
    out
}

/// A cell off its id, column and row, and its `tex_clip`, 0 where the
/// record writes none.
fn cell_of(
    id: Option<&str>,
    col: Option<&str>,
    row: Option<&str>,
    clip: Option<&str>,
) -> Option<PageCell> {
    let (col, row): (i32, i32) = (col?.trim().parse().ok()?, row?.trim().parse().ok()?);
    let id = id?.trim().to_string();
    let clip = clip.and_then(|c| c.trim().parse().ok()).unwrap_or(0);
    (col >= 0 && row >= 0).then_some((id, col, row, clip))
}

fn grid_of(rec: &str) -> (i32, i32) {
    let n = |t| tag_text(rec, t).and_then(|v| v.parse().ok()).unwrap_or(-1);
    (n("GRID_X"), n("GRID_Y"))
}

fn crop_attrs(tag: &str) -> Option<Crop> {
    let n = |k| attr(tag, k).and_then(|v| v.parse::<usize>().ok());
    Some((n("left")?, n("top")?, n("width")?, n("height")?))
}

impl SlotArt {
    pub fn load(root: &std::path::Path) -> Result<SlotArt, String> {
        let data = root.join("Data");
        let read = |f: &str| {
            std::fs::read(data.join(f))
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .map_err(|e| format!("{f}: {e}"))
        };
        let options: Vec<Option<PageCell>> = records(&read("options.xml")?, "OPTION")
            .iter()
            .map(|r| {
                let head = r.split('>').next().unwrap_or("");
                cell_of(
                    attr(head, "tex_id"),
                    attr(head, "tex_col"),
                    attr(head, "tex_row"),
                    attr(head, "tex_clip"),
                )
            })
            .collect();
        if options.len() > NUM_OPTIONS {
            return Err(format!(
                "options.xml: {} entries, past NUM_OPTIONS {NUM_OPTIONS}",
                options.len()
            ));
        }
        // `unit_graphics.xml`'s pictures by the entry's name.
        let graphics = read("unit_graphics.xml")?;
        let pictures: std::collections::BTreeMap<&str, PageCell> = graphics
            .split('<')
            .filter(|t| t.starts_with("UNIT "))
            .filter_map(|t| {
                let cell = cell_of(
                    attr(t, "tex_id"),
                    attr(t, "tex_col"),
                    attr(t, "tex_row"),
                    attr(t, "tex_clip"),
                )?;
                Some((attr(t, "name")?, cell))
            })
            .collect();
        let unit_records = records(&read("unitrules.xml")?, "UNIT");
        let units = unit_records
            .iter()
            .map(|r| {
                let pic = tag_text(r, "GRAPH")
                    .and_then(|g| pictures.get(format!("{g}-DEFAULT-AGE0").as_str()))
                    .cloned();
                (grid_of(r), pic)
            })
            .collect();
        // Item 4890: a tier with no entry of its own keeps the tier below's.
        let unit_faces = unit_records
            .iter()
            .map(|r| {
                let mut faces: [Option<PageCell>; 3] = Default::default();
                if let Some(g) = tag_text(r, "GRAPH") {
                    for (k, age) in [0, 3, 5].into_iter().enumerate() {
                        faces[k] = pictures
                            .get(format!("{g}-DEFAULT-AGE{age}").as_str())
                            .cloned()
                            .or_else(|| k.checked_sub(1).and_then(|j| faces[j].clone()));
                    }
                }
                faces
            })
            .collect();
        let rules_pic = |r: &str| {
            cell_of(
                tag_text(r, "TEX_ID"),
                tag_text(r, "TEX_COL"),
                tag_text(r, "TEX_ROW"),
                tag_text(r, "TEX_CLIP"),
            )
        };
        let building_records = records(&read("buildingrules.xml")?, "BUILDING");
        let builds = building_records.iter().map(|r| rules_pic(r)).collect();
        let build_grids = building_records.iter().map(|r| grid_of(r)).collect();
        let techs = records(&read("techrules.xml")?, "TECH")
            .iter()
            .map(|r| (grid_of(r), rules_pic(r)))
            .collect();
        let craft_text = read("craftrules.xml")?;
        let craft_records = records(&craft_text, "CRAFT");
        let crafts = craft_records
            .iter()
            .map(|r| (grid_of(r).0, rules_pic(r)))
            .collect();
        let iface = read("interface.xml")?;
        let class = iface
            .split("<IFACEBUTTONCLASS>")
            .nth(1)
            .and_then(|s| s.split("</IFACEBUTTONCLASS>").next())
            .ok_or("interface.xml: no <IFACEBUTTONCLASS>")?;
        let ctags: Vec<&str> = class.split('<').collect();
        let tex_named = |name: &str, texture: &str| {
            ctags
                .iter()
                .find(|t| {
                    t.starts_with("IFACETEX ")
                        && attr(t, "name") == Some(name)
                        && attr(t, "texture") == Some(texture)
                })
                .and_then(|t| crop_attrs(t))
                .ok_or(format!("IFACEBUTTONCLASS: no {name} on {texture}"))
        };
        let overlays = [
            tex_named("def_overlay_texs0", "TEX_COMMON")?,
            tex_named("def_overlay_texs1", "TEX_COMMON")?,
        ];
        let base = tex_named("tex", "TEX_ORDERS_0")?;
        let building_base = class
            .split("<IFACEBUTTONDATA name=\"IFACEBUTTON_BUILDING\">")
            .nth(1)
            .and_then(|s| s.split("</IFACEBUTTONDATA>").next())
            .and_then(|s| {
                s.split('<')
                    .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some("tex"))
            })
            .and_then(crop_attrs)
            .ok_or("IFACEBUTTONCLASS: no IFACEBUTTON_BUILDING tex")?;
        let unit_tex = |name: &str| {
            class
                .split("<IFACEBUTTONDATA name=\"IFACEBUTTON_UNIT\">")
                .nth(1)
                .and_then(|s| s.split("</IFACEBUTTONDATA>").next())
                .and_then(|s| {
                    s.split('<')
                        .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
                })
                .and_then(crop_attrs)
                .ok_or(format!("IFACEBUTTONCLASS: no IFACEBUTTON_UNIT {name}"))
        };
        let (unit_base, unit_small_base) = (unit_tex("tex")?, unit_tex("small_tex")?);
        let head = iface
            .split("<IFACEOPTIONS name=\"main\"")
            .nth(1)
            .and_then(|s| s.split('>').next())
            .ok_or("interface.xml: no main IFACEOPTIONS")?;
        let n = |k| attr(head, k).and_then(|v| v.parse::<i32>().ok());
        let cells = (
            n("num_x_slots").ok_or("IFACEOPTIONS: no num_x_slots")?,
            n("num_y_slots").ok_or("IFACEOPTIONS: no num_y_slots")?,
        );
        let mut art = SlotArt {
            options,
            units,
            builds,
            unit_faces,
            techs,
            crafts,
            base,
            building_base,
            unit_base,
            unit_small_base,
            overlays,
            cells,
            build_grids,
            pages: Default::default(),
            library: super::library::Art::parse(&iface),
            market: std::fs::read_to_string(root.join("interface.txt"))
                .ok()
                .and_then(|t| super::market::Art::parse(&t).ok()),
        };
        // The pages: every id a picture names, and `TEX_COMMON`.
        let mut ids: std::collections::BTreeSet<String> = art
            .options
            .iter()
            .chain(art.builds.iter())
            .chain(art.units.iter().map(|(_, p)| p))
            .chain(art.techs.iter().map(|(_, p)| p))
            .chain(art.crafts.iter().map(|(_, p)| p))
            .chain(art.unit_faces.iter().flatten())
            .flatten()
            .map(|(id, ..)| id.clone())
            .collect();
        let faces = art.unit_faces.iter().flatten().flatten();
        ids.extend(faces.map(|(id, ..)| format!("{id}{HALF}")));
        ids.insert("TEX_COMMON".into());
        ids.insert("TEX_LIBRARY_BACK".into());
        ids.insert("TEX_SPECIAL_RESOURCES".into());
        for id in ids {
            let Some(file) = iface
                .split('<')
                .filter(|t| t.starts_with("IFACETEXLOAD"))
                .find(|t| attr(t, "id").map(str::trim) == Some(id.as_str()))
                .and_then(|t| attr(t, "file").map(str::trim))
            else {
                continue;
            };
            let Some(path) = rondata::artdata::resolve_art(root, file) else {
                continue;
            };
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if let Ok(img) = render::tga::decode(&bytes) {
                art.pages.insert(id, img);
            }
        }
        if !art.pages.contains_key("TEX_COMMON") {
            return Err("interface.xml: TEX_COMMON does not load".into());
        }
        Ok(art)
    }

    /// The cell a type's button takes in its building's panel.
    pub fn grid(&self, ty: i32) -> Option<(i32, i32)> {
        let at = |base: i32| usize::try_from(ty - base).ok();
        let g = if ty >= BASE_TECHTYPES {
            self.techs.get(at(BASE_TECHTYPES)?)?.0
        } else if (BASE_UNITTYPES..BASE_BUILDTYPES).contains(&ty) {
            self.units.get(at(BASE_UNITTYPES)?)?.0
        } else {
            return None;
        };
        (g.0 >= 0 && g.1 >= 0).then_some(g)
    }

    /// **A building type's cell on a citizen's build page** (item 5392):
    /// its record's `GRID_X`/`GRID_Y`, `None` for a type that is no
    /// building or a record that writes neither.
    pub fn build_grid(&self, ty: i32) -> Option<(i32, i32)> {
        let g = *self
            .build_grids
            .get(usize::try_from(ty - BASE_BUILDTYPES).ok()?)?;
        (g.0 >= 0 && g.1 >= 0).then_some(g)
    }

    /// **A craft's column** (item 4911): its row's `GRID_X`, `None` for a
    /// type that is no craft.
    pub fn craft_column(&self, ty: i32) -> Option<i32> {
        let i = usize::try_from(ty - sim::ids::spell::FIRST).ok()?;
        self.crafts.get(i).map(|c| c.0).filter(|&x| x >= 0)
    }

    /// **A slot's picture**: its page, and the crop on it, moved by
    /// (−1, −1) when disabled. A typed slot shows its type's; a typeless
    /// one its option's.
    pub fn picture(&self, s: &Slot) -> Option<(&render::tga::Image, Crop)> {
        self.cut(s, None)
    }

    /// **A slot's picture under `clip_scale`** (item 4939): with `button`,
    /// the cell [`super::selected::clip_scale`] cuts to that size by the
    /// record's `tex_clip`, then moved (−1, −1) when disabled. The move
    /// comes before the page's bounds are asked, so a disabled cell in the
    /// page's first row is still drawn once cut (run1935's ages:
    /// `on_redraw` moves the rectangle to top −1, and the cut's
    /// `(39 − 36) / 2` brings it back to 0). Without `button`, the cell
    /// whole, as [`SlotArt::picture`].
    pub fn cut(
        &self,
        s: &Slot,
        button: Option<(usize, usize)>,
    ) -> Option<(&render::tga::Image, Crop)> {
        let (id, col, row, clip) = self.cell(s)?;
        let page = self.pages.get(id)?;
        let (l, t, w, h) = self.base;
        let cell = (
            l + (w + 1) * *col as usize,
            t + (h + 1) * *row as usize,
            w,
            h,
        );
        let (x, y, w, h) = match button {
            Some(b) => super::selected::clip_scale(cell, b, Some(*clip)),
            None => cell,
        };
        let off = usize::from(s.disable != 0);
        // Item 5392: a build page's greyed cell whose picture stands in
        // its page's first row or column is drawn unmoved on that axis.
        // Six of the first page's fourteen are such (the Small City, the
        // Temple, the University, the Oil Well, the Refinery, the Senate),
        // and the move to −1 left them undrawn. Ours: what the original
        // samples at −1 is not read.
        let build_page = (crate::input::OPTION_BUILD..=crate::input::OPTION_BUILD_WONDER)
            .contains(&s.option)
            && (BASE_BUILDTYPES..BASE_TECHTYPES).contains(&s.ty);
        let (x, y) = if build_page {
            (x.saturating_sub(off), y.saturating_sub(off))
        } else {
            (x.checked_sub(off)?, y.checked_sub(off)?)
        };
        (x + w <= page.width && y + h <= page.height).then_some((page, (x, y, w, h)))
    }

    /// The record's cell a slot's picture is taken from.
    fn cell(&self, s: &Slot) -> Option<&PageCell> {
        let at = |base: i32| usize::try_from(s.ty - base).ok();
        if s.ty < 0 {
            self.options.get(usize::try_from(s.option).ok()?)?.as_ref()
        } else if s.ty >= sim::ids::spell::FIRST {
            self.crafts.get(at(sim::ids::spell::FIRST)?)?.1.as_ref()
        } else if s.ty >= BASE_TECHTYPES {
            self.techs.get(at(BASE_TECHTYPES)?)?.1.as_ref()
        } else if s.ty >= BASE_BUILDTYPES {
            self.builds.get(at(BASE_BUILDTYPES)?)?.as_ref()
        } else {
            self.units.get(at(BASE_UNITTYPES)?)?.1.as_ref()
        }
    }

    /// **A building record's picture** (item 4754): its page, its cell
    /// on `IFACEBUTTON_BUILDING`'s `tex` grid, unmoved, and its `TEX_CLIP`
    /// (item 4939); `None` for a record with no picture or a cell off its
    /// page.
    pub fn building(&self, record: usize) -> Option<(&render::tga::Image, Crop, i32)> {
        let (id, col, row, clip) = self.builds.get(record)?.as_ref()?;
        let page = self.pages.get(id)?;
        let (l, t, w, h) = self.building_base;
        let x = l + (w + 1) * usize::try_from(*col).ok()?;
        let y = t + (h + 1) * usize::try_from(*row).ok()?;
        (x + w <= page.width && y + h <= page.height).then_some((page, (x, y, w, h), *clip))
    }

    /// **A unit record's picture for an age tier** (item 4890): its page,
    /// its cell on `IFACEBUTTON_UNIT`'s `tex` grid, unmoved, and its
    /// `tex_clip` (item 4939); `None` for a record with no picture or a
    /// cell off its page.
    pub fn unit(&self, record: usize, tier: usize) -> Option<(&render::tga::Image, Crop, i32)> {
        let (id, col, row, clip) = self.unit_faces.get(record)?.get(tier)?.as_ref()?;
        let page = self.pages.get(id)?;
        let (l, t, w, h) = self.unit_base;
        let x = l + (w + 1) * usize::try_from(*col).ok()?;
        let y = t + (h + 1) * usize::try_from(*row).ok()?;
        (x + w <= page.width && y + h <= page.height).then_some((page, (x, y, w, h), *clip))
    }

    /// **[`SlotArt::unit`] on the half-size sheet** (item 5619), a divided
    /// cell's; `None` where the picture's page has no such sheet.
    pub fn unit_small(&self, record: usize, tier: usize) -> Option<(&render::tga::Image, Crop)> {
        let (id, col, row, _) = self.unit_faces.get(record)?.get(tier)?.as_ref()?;
        let page = self.pages.get(&format!("{id}{HALF}"))?;
        let (l, t, w, h) = self.unit_small_base;
        let x = l + (w + 1) * usize::try_from(*col).ok()?;
        let y = t + (h + 1) * usize::try_from(*row).ok()?;
        (x + w <= page.width && y + h <= page.height).then_some((page, (x, y, w, h)))
    }

    /// A decoded page by its id (item 4934).
    pub fn page(&self, id: &str) -> Option<&render::tga::Image> {
        self.pages.get(id)
    }

    /// The overlay frame of a slot, enabled or disabled.
    pub fn overlay(&self, disabled: bool) -> Option<(&render::tga::Image, Crop)> {
        Some((
            self.pages.get("TEX_COMMON")?,
            self.overlays[usize::from(disabled)],
        ))
    }
}

/// `ORANGE@00c8d1c4`, over `WHITE`'s 255.
const ORANGE: [u32; 3] = [255, 160, 0];

/// **The options of `sel` that are on** (item 5741, `docs/CLIENT_INPUT.md`
/// §158.6), whose buttons `IFaceOptions::setup_button@00817010` colours
/// `ORANGE`: `REPEAT` (an Airbase's or a unit's repeat bit) and `EXPLORE`
/// where at least half of the members have theirs, whatever their types;
/// `TRANSPORT` where the first member has its own.
pub fn lit(sim: &sim::Sim, sel: &[sim::observe::ObjId]) -> Vec<i32> {
    let unit = |id: &sim::observe::ObjId| {
        let this = |u: &sim::Unit| u.alive() && u.owner == id.who && u.index == id.o;
        sim.units.iter().position(this)
    };
    let repeats = |id: &sim::observe::ObjId| match sim.building_by_o(id.who, id.o) {
        Some(b) => sim.buildings[b].repeat_air,
        None => unit(id).is_some_and(|u| sim.unit_repeats_air(u)),
    };
    let explores = |id: &sim::observe::ObjId| unit(id).is_some_and(|u| sim.units[u].auto_explore);
    let transports = |u: usize| sim.units[u].auto_transport;
    let half = |on: usize| on > 0 && 2 * on >= sel.len();
    let mut out = Vec::new();
    if half(sel.iter().filter(|&id| repeats(id)).count()) {
        out.push(OPTION_REPEAT);
    }
    if half(sel.iter().filter(|&id| explores(id)).count()) {
        out.push(crate::input::OPTION_AUTO_EXPLORE);
    }
    if sel.first().and_then(unit).is_some_and(transports) {
        out.push(crate::input::OPTION_TRANSPORT);
    }
    out
}

/// `c·k / 255`, rounded half up.
fn scale(c: u8, k: u32) -> u8 {
    ((u32::from(c) * k + 127) / 255) as u8
}

/// **The slots drawn** into `win`, the composed left window: each slot's
/// picture 1:1 at its button's corner (`spans`, row-major, `cols` wide),
/// at colour `0xff` or `0x80` when disabled, then the overlay at `0x80`
/// or `0x40`; both under [`ORANGE`] for an option of `on` ([`lit`]).
pub fn draw(
    win: &mut crate::selection::Texels,
    spans: &[super::left::Span],
    cols: i32,
    art: &SlotArt,
    slots: &[Slot],
    on: &[i32],
) {
    // Item 4961: a sale is `IFaceMarket::on_button_redraw`'s
    // ([`super::market::draw`]) when the Market's art loads.
    let sales = art.market.is_some();
    for s in slots
        .iter()
        .filter(|s| !(sales && super::market::is_sale(s)))
    {
        let Some(&(x0, y0, x1, y1)) = usize::try_from(s.grid.1 * cols + s.grid.0)
            .ok()
            .and_then(|i| spans.get(i))
        else {
            continue;
        };
        let disabled = s.disable != 0;
        let (kp, ko) = if disabled { (0x80, 0x40) } else { (0xff, 0x80) };
        let ink = if s.ty < 0 && on.contains(&s.option) {
            ORANGE
        } else {
            [255; 3]
        };
        for (layer, k) in [(art.picture(s), kp), (art.overlay(disabled), ko)] {
            let Some((page, (l, t, w, h))) = layer else {
                continue;
            };
            for v in 0..h.min((y1 - y0).max(0) as usize) {
                for u in 0..w.min((x1 - x0).max(0) as usize) {
                    let (x, y) = (x0 + u as i32, y0 + v as i32);
                    if !(0..win.w as i32).contains(&x) || !(0..win.h as i32).contains(&y) {
                        continue;
                    }
                    let i = ((t + v) * page.width + l + u) * 4;
                    let c = &page.rgba[i..i + 4];
                    let of = |i: usize| scale(c[i], k * ink[i] / 255);
                    let src = [of(0), of(1), of(2), c[3]];
                    let j = (y as usize * win.w + x as usize) * 4;
                    super::left::over(&mut win.rgba[j..j + 4], src);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first add of a cell keeps it; an add past the grid is dropped.
    #[test]
    fn the_first_add_takes_the_cell() {
        let s = |option, grid| Slot {
            option,
            ty: -1,
            disable: 0,
            grid,
        };
        let adds = [
            s(1, (3, 0)),
            s(2, (0, 3)),
            s(3, (0, 3)),
            s(4, (5, 0)),
            s(5, (-1, -1)),
        ];
        // Item 4960: the add at (−1, −1) takes the grid's first free cell
        // by the third loop; the one at its own taken cell gets none.
        assert_eq!(
            place(&adds, (5, 4)),
            vec![s(1, (3, 0)), s(2, (0, 3)), s(5, (0, 0))]
        );
    }

    /// Item 4960 (4945a): an add at x < 0 takes its row's first free
    /// cell or a later row's; at y < 0 too, the grid's first; `SELL` and
    /// `BUY` no loop lays, and a Market's window lays them by good.
    #[test]
    fn loops_two_and_three_take_the_free_cells() {
        let s = |option, ty, grid| Slot {
            option,
            ty,
            disable: 0,
            grid,
        };
        let adds = [
            s(1, -1, (0, 2)),
            s(2, -1, (-1, 2)),
            s(3, -1, (-1, -1)),
            s(4, -1, (0, 0)),
            s(OPTION_SELL, 0, (-1, 2)),
            s(OPTION_BUY, 4, (-1, 3)),
            s(5, -1, (-1, 4)),
        ];
        let placed = place(&adds, (2, 3));
        assert_eq!(
            placed,
            vec![
                s(1, -1, (0, 2)),
                s(4, -1, (0, 0)),
                s(2, -1, (1, 2)),
                s(3, -1, (1, 0))
            ]
        );
        let row_full = [s(1, -1, (0, 1)), s(6, -1, (1, 1)), s(2, -1, (-1, 1))];
        assert_eq!(place(&row_full, (2, 3))[2], s(2, -1, (0, 2)));
        assert_eq!(
            market_lay(placed, &adds, false),
            vec![
                s(1, -1, (0, 2)),
                s(4, -1, (0, 0)),
                s(3, -1, (1, 0)),
                s(OPTION_SELL, 0, (1, 2)),
                s(OPTION_BUY, 4, (3, 3)),
            ]
        );
    }

    /// Records split on the tag, not its longer kin, comments out.
    #[test]
    fn records_are_positional() {
        let xml = "<OPTIONS><!-- <OPTION a=\"x\"> --><OPTION a=\"0\"><NAME>A</NAME></OPTION>\n<OPTION a=\"1\"/></OPTIONS>";
        let r = records(xml, "OPTION");
        assert_eq!(r.len(), 2);
        assert!(r[0].starts_with(" a=\"0\""));
        assert_eq!(tag_text(&r[0], "NAME"), Some("A"));
        assert_eq!(
            cell_of(Some("T "), Some("7"), Some("6"), Some("-1")),
            Some(("T".into(), 7, 6, -1))
        );
        assert_eq!(
            cell_of(Some("T"), Some("7"), Some("6"), None),
            Some(("T".into(), 7, 6, 0))
        );
        assert_eq!(cell_of(Some("T"), Some("-1"), Some("-1"), None), None);
    }

    /// Half and full colour, rounded: the disabled frame's 123 and 213 at
    /// `0x40` are 31 and 53 (item 4729).
    #[test]
    fn the_colour_rounds() {
        assert_eq!((scale(123, 0x40), scale(213, 0x40)), (31, 53));
        assert_eq!(scale(200, 0xff), 200);
        assert_eq!(scale(255, 0x80), 128);
    }
}
