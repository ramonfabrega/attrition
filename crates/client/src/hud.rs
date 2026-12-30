//! **A plain HUD: the menu and the panel** (item 4197, `docs/HUD.md` §2,
//! §3, §5). Text and rectangles in the debug overlay's font
//! ([`crate::overlay`]), in the lobby page's manner; **not the original's
//! interface**, whose windows stay on the cut list.
//!
//! - **The menu** is one button for each key the selection can order
//!   from: units selected, a [`BUILD_KEYS`] row; a building selected, a
//!   [`TRAIN_KEYS`] row; nothing selected, none. **A button is its key's
//!   event and nothing else**: [`route`] turns a press inside a button's
//!   rectangle into the key it shows, and the input layer's arms are
//!   untouched, so a button can mint nothing a key cannot. A press on a
//!   button never reaches the layer's press arm: it never clears the
//!   selection and never places.
//! - **The panel** prints the selection from what the scene carries: one
//!   line an object, its type's name, `health` of its full health, and an
//!   unfinished building's construction (`construct_hits`) of the full as
//!   well. Nothing is scaled or computed beyond the join to a name.
//!
//! - **The bar** (item 4198, `docs/HUD.md` §4) prints the issuing slot's
//!   leader record from the scene's [`sim::observe::LeaderScene`]: each
//!   good's stockpile and its rate, the population over its cap, the age,
//!   the nation and the frame. The numbers are the ones the original's
//!   resource bar and population box read (`bucket`, `income`, `control`,
//!   `pop_cap`), at the record's own scale; the rate is shown as the
//!   original shows it, `(income + 8) / 16`, and written as it writes it
//!   (item 4203): `0` with no sign, otherwise a `+` before the number, so
//!   a falling rate reads `+-3` ([`rate_text`]).
//! - **The clock** (item 4203, `docs/HUD.md` §4): the original's
//!   `Game::tick`, one more each fifteenth frame, so `frame / 15` seconds,
//!   written `hh:mm:ss` as `say_timer@007f1b00` writes it ([`clock`]).
//! - **The ring** (item 4203, `docs/HUD.md` §3): each selected unit's
//!   figures circled on the ground at the original's radius, a selected
//!   building's footprint outlined, in the owner's colour ([`rings`]).
//!
//! - **The entry line** (item 4250, `docs/CLIENT_INPUT.md` §12): Return
//!   opens it over the menu's row, it shows what is typed after `SAY:`,
//!   and Return sends it, as the original's chat box does
//!   ([`crate::input::Input::chat`]); Escape closes it. Drawn only while
//!   open ([`line_rect`]).
//! - **The pause notice** (item 4252, `docs/CLIENT_INPUT.md` §13):
//!   `PAUSED`, centred at the top while the slot's pause stands
//!   ([`pause_rect`]).
//!
//! Where the buttons stand is ours, anchored to the window's bottom-left
//! corner, and pinned as pixels at the scripts' 1920×1080 by the tests.
//! The HUD is drawn in a window, and under `--still` only with `--select`;
//! never on a row's still ([`crate::still_of`] draws no overlay).

use crate::input::{BUILD_KEYS, Event, Input, TRAIN_KEYS, View};
use crate::overlay::{self, Painter};
use rondata::recgame::Order;
use sim::observe::{LeaderScene, Scene};

/// The font's scale: the debug overlay's.
pub const SCALE: i32 = 2;
/// The gap between the HUD's boxes and the window's edge, in pixels.
pub const MARGIN: i32 = 8;
/// A button's size, in pixels.
pub const BUTTON: (i32, i32) = (240, 36);
/// The lines the panel holds before it closes with a count of the rest.
pub const PANEL_LINES: usize = 6;
/// The panel's least width, in pixels; a longer line widens it.
pub const PANEL_WIDTH: i32 = 480;

/// The six goods, in the leader record's order (`LeaderDataEncrypt`'s
/// per-good arrays; [`sim::economy::Resource`]).
pub const GOODS: [&str; 6] = ["FOOD", "TIMBER", "WEALTH", "KNOWLEDGE", "METAL", "OIL"];

/// The install's names, as the interface shows them (`NAME`): one a unit
/// type, one a building type.
#[derive(Clone, Debug, Default)]
pub struct Names {
    pub units: Vec<String>,
    pub builds: Vec<String>,
    pub techs: Vec<String>,
    /// Each craft's, by its row from `TypeIndex` `0x275` (item 5681):
    /// `craftrules.xml`'s `NAME`, which `typenames.xml`'s `SPELLS` repeats
    /// word for word. Empty when loaded from tables alone.
    pub crafts: Vec<String>,
    /// Each unit type's selection ring radius, in position units:
    /// `CIRCLE_RADIUS` (`ObjectTypeData +0x234` on a unit type) times
    /// `unit_block_radius`, as `UnitOut::draw_underlays@00614100` passes
    /// it to `draw_unit_circles@00606a10` (item 4203).
    pub rings: Vec<i32>,
    /// Each building type's footprint, in tiles (`+0x234`, `+0x238`).
    pub footprints: Vec<(i32, i32)>,
    /// Mapping from unit / building / tech record indices to `sim::tech::TypeId`
    /// for live dynamic cost queries (`Sim::type_price`).
    pub unit_tree: Vec<usize>,
    pub build_tree: Vec<usize>,
    pub tech_tree: Vec<usize>,
    /// The panel's roster (item 4290), which the window hands the layer.
    pub roster: std::sync::Arc<crate::input::Roster>,
    /// **Each typed button's help** (`docs/PLAY.md` P23): by `TypeIndex`,
    /// the lines `Scene::load_help_key` reads from `Data/help.xml` for the
    /// key `Scene::set_help_type` builds, at a new profile's verbosity
    /// ([`help_by_type`]). Empty when loaded from tables alone.
    pub help: std::sync::Arc<std::collections::HashMap<i32, Vec<String>>>,
    /// **The same at verbosity 3** (item 5400, `docs/CLIENT_INPUT.md`
    /// §80): `load_help_key`'s third read takes the high suffix there.
    pub help_high: std::sync::Arc<std::collections::HashMap<i32, Vec<String>>>,
    /// **The words of an option's card** (item 5742).
    pub cards: std::sync::Arc<crate::cards::Cards>,
}

/// **The original's help for every typed button** (item 5305): each unit
/// and building record keyed by its `GRAPH` (its `help_name`, `TypeData
/// +0x9c`; a unit's is the first of its `NAME`'s), each technology by its index, each craft by its `GRAPH` (item
/// 5742), read through
/// [`rondata::help::Help`] at `verbosity` ([`rondata::help::DEFAULT_VERBOSITY`]
/// for [`Names::help`], 3 for [`Names::help_high`]). A type whose key names
/// no entry is absent.
pub fn help_by_type(
    install: &std::path::Path,
    verbosity: i32,
) -> std::collections::HashMap<i32, Vec<String>> {
    use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
    let mut out = std::collections::HashMap::new();
    let Some(help) = rondata::help::Help::load(install) else {
        return out;
    };
    let tables = rondata::Install::new(install);
    let mut put = |ty: i32, graph: &str| {
        if let Some(key) = help.type_key(ty, graph) {
            let lines = help.lines(&key, verbosity);
            if !lines.is_empty() {
                out.insert(ty, lines);
            }
        }
    };
    for (base, table) in [
        (BASE_UNITTYPES, tables.units()),
        (BASE_BUILDTYPES, tables.buildings()),
    ] {
        let Ok(table) = table else { continue };
        // A unit's `help_name` is the `GRAPH` of the first of its name, a
        // nation's own the plain one's (item 5753).
        let mut first = std::collections::HashMap::new();
        for (i, r) in table.iter() {
            let graph = r.text("GRAPH").map_or("", str::trim);
            let name = r.text("NAME").map_or("", str::trim);
            let of_name = *first.entry(name).or_insert(graph);
            let unit = base == BASE_UNITTYPES;
            put(base + i as i32, if unit { of_name } else { graph });
        }
    }
    if let Ok(techs) = tables.techs() {
        for (i, _) in techs.iter() {
            put(BASE_TECHTYPES + i as i32, "");
        }
    }
    if let Ok(crafts) = tables.crafts() {
        for (i, r) in crafts.iter() {
            let graph = r.text("GRAPH").map_or("", str::trim);
            put(sim::ids::spell::FIRST + i as i32, graph);
        }
    }
    out
}

impl Names {
    pub fn new(loaded: &rondata::load::Loaded) -> Names {
        Names {
            units: loaded.unit_names.clone(),
            builds: loaded.build_names.clone(),
            techs: loaded.tech_names.clone(),
            crafts: loaded
                .install_root
                .as_deref()
                .and_then(|i| rondata::Install::new(i).crafts().ok())
                .map(|t| {
                    let name =
                        |r: &rondata::table::Record| r.text("NAME").unwrap_or("").trim().into();
                    t.iter().map(|(_, r)| name(r)).collect()
                })
                .unwrap_or_default(),
            rings: loaded
                .unit_types
                .iter()
                .map(|t| t.combat.circle_radius * UNIT_BLOCK_RADIUS)
                .collect(),
            footprints: loaded
                .build_types
                .iter()
                .map(|b| (b.x_size, b.y_size))
                .collect(),
            unit_tree: loaded.unit_tree.clone(),
            build_tree: loaded.build_tree.clone(),
            tech_tree: loaded.tech_tree.clone(),
            roster: std::sync::Arc::new(crate::input::Roster::new(loaded)),
            help: std::sync::Arc::new(
                loaded
                    .install_root
                    .as_deref()
                    .map(|i| help_by_type(i, rondata::help::DEFAULT_VERBOSITY))
                    .unwrap_or_default(),
            ),
            help_high: std::sync::Arc::new(
                loaded
                    .install_root
                    .as_deref()
                    .map(|i| help_by_type(i, 3))
                    .unwrap_or_default(),
            ),
            cards: std::sync::Arc::new(
                loaded
                    .install_root
                    .as_deref()
                    .map(crate::cards::Cards::load)
                    .unwrap_or_default(),
            ),
        }
    }

    /// **A typed button's help at the help's level** (item 5400,
    /// `docs/CLIENT_INPUT.md` §80): none under 2, where
    /// `Scene::set_help_type@008be140` returns before it reads a line;
    /// [`Names::help`] at 2; [`Names::help_high`] at 3.
    pub fn help_at(&self, ty: i32, verbosity: i32) -> Vec<String> {
        let table = match verbosity {
            ..2 => return Vec::new(),
            2 => &self.help,
            _ => &self.help_high,
        };
        table.get(&ty).cloned().unwrap_or_default()
    }

    /// The tree id `Sim::type_price` takes for a `TypeIndex`, when it names
    /// a unit, building, or technology. Never `Sim::price_of`'s argument,
    /// which is a unit record.
    pub fn tree_id_of_type_index(&self, ti: i32) -> Option<usize> {
        use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
        let at = |table: &[usize], base: i32| {
            usize::try_from(ti - base)
                .ok()
                .and_then(|i| table.get(i).copied())
        };
        if ti >= BASE_TECHTYPES {
            at(&self.tech_tree, BASE_TECHTYPES)
        } else if ti >= BASE_BUILDTYPES {
            at(&self.build_tree, BASE_BUILDTYPES)
        } else {
            at(&self.unit_tree, BASE_UNITTYPES)
        }
    }

    /// The name of the type a `TypeIndex` names: a unit's from
    /// `BASE_UNITTYPES` (0x32, the Citizen first), a building's from
    /// `BASE_BUILDTYPES` (`rondata::load::Loaded::type_index`), a
    /// technology's from `BASE_TECHTYPES` (0x220; The Art of War, the
    /// attacked script's research, item 4195), a craft's from `0x275`
    /// (item 5681).
    pub fn of_type_index(&self, ti: i32) -> String {
        use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
        let at = |table: &[String], base: i32| {
            usize::try_from(ti - base)
                .ok()
                .and_then(|i| table.get(i).cloned())
        };
        let name = if ti >= sim::ids::spell::FIRST {
            at(&self.crafts, sim::ids::spell::FIRST)
        } else if ti >= BASE_TECHTYPES {
            at(&self.techs, BASE_TECHTYPES)
        } else if ti >= BASE_BUILDTYPES {
            at(&self.builds, BASE_BUILDTYPES)
        } else {
            at(&self.units, BASE_UNITTYPES)
        };
        name.unwrap_or_else(|| format!("TYPE {ti}"))
    }
}

/// A rectangle on the window, in pixels: its top-left corner and size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        (self.x..self.x + self.w).contains(&px) && (self.y..self.y + self.h).contains(&py)
    }

    /// The pixel at its centre.
    #[cfg(test)]
    pub fn centre(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

/// One button of the menu: the key it is, the `TypeIndex` that key
/// orders, and where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    pub key: char,
    pub ty: i32,
    pub rect: Rect,
}

/// **One of the bar's cells** (item 4845, `docs/RENDERER.md` §6.28): the
/// slot [`crate::frame::bar_slots`] lays and the screen rectangle its
/// button stands in ([`crate::frame::laid_cells`]). The art draws it; a
/// press inside it is [`Cell::event`], before any of the plain boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub slot: crate::frame::slots::Slot,
    pub rect: Rect,
}

impl Cell {
    /// **The event a press on it sends**, by the option `Options::exec
    /// @007188c0` runs for it: `OPTION_RENAME_CITY` (`0x117`) opens the
    /// name ([`Event::Rename`]); `OPTION_ALARM_PEASANT`, `OPTION_ALARM`
    /// and `OPTION_ALL_CLEAR` (`0x1b` to `0x1d`) are one case,
    /// `do_alarm@0071c3f0` ([`Event::Alarm`]); `OPTION_GATHER` (`0x33`)
    /// arms the gather pick ([`Event::Pick`]), and `OPTION_CLEAR_GATHER`
    /// (`0x34`) is [`Event::ClearGather`]; a slot with a type is its
    /// train or research ([`Event::Train`], the panel's own, cases `0x2f`,
    /// `0x30` and `0x32` sharing one arm). `None` for a greyed slot (the
    /// original's `disable`) and an option none of these names: a press on
    /// it orders nothing and never reaches the world. A citizen's
    /// standard cell (item 4887) sends what its roster button sends.
    ///
    /// Item 4970: a Market's sale is `OPTION_SELL` (`0x3c`) or
    /// `OPTION_BUY` (`0x39`) of good `ty`, the order its box sent
    /// ([`Event::Sell`], [`Event::Buy`]): `IFaceMarket` takes no press of
    /// its own, so `IFaceOptions::on_button_clicked@008164f0` runs
    /// `Options::exec_index` on the button's option. The skull
    /// ([`crate::frame::disband_cell`]) is `OPTION_DISBAND` (`0xf`):
    /// `IFaceSelected::on_button_clicked@00826e00` runs `Options::exec(
    /// OPTION_DISBAND, o)`, whose case `0xf` is `do_disband(0)` whatever
    /// the argument, [`Event::Disband`].
    pub fn event(&self) -> Option<Event> {
        use crate::frame::slots::{
            OPTION_ALARM, OPTION_ALL_CLEAR, OPTION_BUY, OPTION_DISBAND, OPTION_RENAME_CITY,
            OPTION_SELL,
        };
        use crate::input::{OPTION_ALARM_PEASANT, OPTION_GATHER};
        let s = self.slot;
        if s.disable != 0 {
            return None;
        }
        // Item 5608: a queue's or a garrison's button.
        use crate::frame::buttons::{OPTION_EJECT, OPTION_INFINITE, OPTION_OBJECT, OPTION_QUEUE};
        match s.option {
            // Item 5643: with no slot, a caster's.
            OPTION_QUEUE if s.ty < 0 && s.grid.0 < 0 => return Some(Event::StopSpell),
            OPTION_QUEUE if s.ty < 0 => return Some(Event::Unqueue(s.grid.0)),
            OPTION_INFINITE if s.ty < 0 => return Some(Event::Infinite),
            OPTION_OBJECT if s.ty < 0 => {
                return i16::try_from(s.grid.0).ok().map(Event::DisbandSite);
            }
            OPTION_EJECT if s.ty < 0 => {
                return usize::try_from(s.grid.0).ok().map(Event::ComeOut);
            }
            _ => {}
        }
        // Item 4887: a citizen's standard cell is the event its roster
        // button sends ([`crate::input::standard_event`]).
        if s.ty < 0
            && let Some(ev) = crate::input::standard_event(s.option)
        {
            return Some(ev);
        }
        // Item 5392: a build page's cells. A building's is the press of
        // its roster button, the arm its key makes ([`Event::Place`]); a
        // turn's is the page's ([`Event::Page`]).
        use crate::input::{
            OPTION_BACK, OPTION_BUILD, OPTION_BUILD_WONDER, OPTION_CANCEL, OPTION_NEXT,
        };
        if (OPTION_BUILD..=OPTION_BUILD_WONDER).contains(&s.option) && s.ty >= 0 {
            return Some(Event::Place(s.ty));
        }
        if s.ty < 0 && [OPTION_BACK, OPTION_NEXT, OPTION_CANCEL].contains(&s.option) {
            return Some(Event::Page(s.option));
        }
        Some(match s.option {
            OPTION_RENAME_CITY => Event::Rename,
            OPTION_ALARM_PEASANT | OPTION_ALARM | OPTION_ALL_CLEAR => Event::Alarm,
            OPTION_GATHER => Event::Pick(OPTION_GATHER),
            crate::frame::slots::OPTION_CLEAR_GATHER => Event::ClearGather,
            // Item 5696: a Missile Silo's, B's own pick.
            crate::input::OPTION_ATTACK_GROUND => Event::Pick(s.option),
            // Item 5702: a plane's and a Carrier's; item 5718: a plane's
            // and a loaded transport's (§32.16).
            crate::input::OPTION_AIRSTRIKE
            | crate::input::OPTION_TRANSFER
            | crate::input::OPTION_DISEMBARK => Event::Pick(s.option),
            crate::input::OPTION_RETURN => Event::AirRecall,
            crate::input::OPTION_BACK_TO_WORK => Event::BackToWork,
            crate::input::OPTION_EJECT_ALL => Event::EjectAll,
            // Item 5676: an Airbase's three.
            crate::frame::slots::OPTION_SCRAMBLE => Event::Scramble,
            crate::frame::slots::OPTION_REPEAT => Event::AirRepeat,
            crate::frame::slots::OPTION_RECALL => Event::AirRecall,
            // Item 4911: a spell's cell is the craft, `do_spell` on the
            // selection, as its roster button was.
            crate::input::OPTION_SPELL => Event::Spell(s.ty),
            OPTION_SELL if (0..6).contains(&s.ty) => Event::Sell(s.ty as usize),
            OPTION_BUY if (0..6).contains(&s.ty) => Event::Buy(s.ty as usize),
            OPTION_DISBAND => Event::Disband {
                all: crate::input::DISBAND_ONE,
            },
            _ if s.ty >= 0 => Event::Train(s.ty),
            _ => return None,
        })
    }

    /// **What a right click on it sends** (item 5608): a garrison's button
    /// for a type, each of the type (`IFaceGarrison::on_button_right_clicked
    /// @00805e50`). No other's is built.
    pub fn right_event(&self) -> Option<Event> {
        let s = self.slot;
        let eject = s.option == crate::frame::buttons::OPTION_EJECT && s.disable == 0;
        (s.ty < 0 && eject && s.grid.1 >= 0).then_some(Event::ComeOutAll(s.grid.1))
    }
}

/// Whether `cells` take the order of a train button for type `ty` with
/// `option` (item 4845): a cell laying the same, not greyed.
fn cell_trains(cells: &[Cell], ty: i32, option: Option<i32>) -> bool {
    cells.iter().any(|c| {
        c.slot.disable == 0 && c.slot.ty == ty && option.is_none_or(|o| o == c.slot.option)
    })
}

/// Whether `cells` lay the typeless `option` (item 4887).
fn cell_lays(cells: &[Cell], option: i32) -> bool {
    cells
        .iter()
        .any(|c| c.slot.ty < 0 && c.slot.option == option)
}

/// Whether `cells` lay a citizen's build pages (item 4890):
/// `OPTION_BUILD`, `OPTION_BUILD_MILITARY` and `OPTION_BUILD_WONDER`, each
/// clear.
fn cell_pages(cells: &[Cell]) -> bool {
    use crate::input::{OPTION_BUILD, OPTION_BUILD_MILITARY, OPTION_BUILD_WONDER};
    cells.iter().any(|c| {
        c.slot.ty < 0
            && c.slot.disable == 0
            && [OPTION_BUILD, OPTION_BUILD_MILITARY, OPTION_BUILD_WONDER].contains(&c.slot.option)
    })
}

/// **Whether the keymap's boxes stand beside the bar's cells** (item 4868,
/// `docs/RENDERER.md` §6.28): the city's four gathers, INFINITE, STANCE
/// and DISBAND. Under the fresh profile (`prefs & 2` clear) the original's
/// panel lays none of their orders as a cell, and reaches them by the
/// keymap's defaults ([`crate::input::KEYMAP_DEFAULTS`]); the art's own
/// infinite button is not drawn. So with the bar's art laid, the keys are
/// their way in and the boxes go. With no art (a script's bare layer) they
/// stand. Item 4910: the art laid is `bar`, not a cell laid; a selection
/// the bar lays nothing for (the Woodcutter's Camp) is one the original
/// offers none of the seven, and over every building, unit and citizen of
/// the packets it adds none (`HUD_BUILDING_BOXES`).
///
/// Item 5719: the crafts', GARRISON and EXPLORE too ([`spell_beside`],
/// [`garrison_beside`], [`explore_beside`]). The bar's cells are the
/// original's whole list of a selection, a pick's and a page's with it, so
/// a box no cell answers for is one the original has no button for
/// (`HUD_TEXT_BOXES`, `UNIT_BOXES`).
fn keyed_boxes(bar: bool) -> bool {
    !bar
}

/// **The keyed boxes' options** (item 4910, a test's reading of
/// [`paint`]'s and [`event`]'s predicates): `OPTION_DISBAND` (`0xf`),
/// `OPTION_STANCE` (`0x11`), `OPTION_INFINITE` (`0x40`) and the four
/// `OPTION_VILLAGE_GATHER_*` (`0x35`..`0x38`, [`city_menu`]'s order) whose
/// box stands for `input`'s selection, where `keyed` is
/// [`keyed_boxes`]' answer.
#[cfg(test)]
pub(crate) fn keyed_offers(
    input: &Input,
    scene: &Scene,
    size: (i32, i32),
    keyed: bool,
) -> Vec<i32> {
    let mut v = Vec::new();
    if !keyed {
        return v;
    }
    if disband_button(input, scene, size).is_some() {
        v.push(0xf);
    }
    if stance_button(input, scene, size).is_some() {
        v.push(0x11);
    }
    if infinite_button(input, scene, size).is_some() {
        v.push(0x40);
    }
    v.extend((0x35..).zip(city_menu(input, scene, size)).map(|(o, _)| o));
    v
}

/// **What the craft, GARRISON and EXPLORE boxes offer** `input`'s selection
/// with no art (item 5719, a test's reading): each its cell's option and
/// type.
#[cfg(test)]
pub(crate) fn text_offers(input: &Input, scene: &Scene, size: (i32, i32)) -> Vec<(i32, i32)> {
    let crafts = spell_menu(input, scene, size).into_iter();
    let mut v = Vec::from_iter(crafts.map(|b| (crate::input::OPTION_SPELL, b.t)));
    let garrison = garrison_button(input, scene, size);
    v.extend(garrison.map(|_| (crate::input::OPTION_GARRISON, -1)));
    let explore = auto_explore_button(input, scene, size);
    v.extend(explore.map(|_| (crate::input::OPTION_AUTO_EXPLORE, -1)));
    v
}

/// [`keyed_boxes`] for a test (item 4910).
#[cfg(test)]
pub(crate) fn keyed_for(bar: bool) -> bool {
    keyed_boxes(bar)
}

/// **The menu beside the bar's cells** (item 4845): [`menu`] less the
/// rows whose type a cell trains. With the walk, a building's row also
/// shows only where the original's panel offers its type (item 4864,
/// `docs/RENDERER.md` §6.28): `BuildOut::make_options@00629ed0` adds a
/// train or a research only for a type the building may queue, and the
/// roster is that list ([`Input::panel`], item 4334). A row it drops keeps
/// its key ([`TRAIN_KEYS`]), so no order is left without a way in.
pub fn menu_beside(
    input: &Input,
    scene: &Scene,
    sim: Option<&sim::Sim>,
    size: (i32, i32),
    cells: &[Cell],
) -> Vec<Button> {
    if none_beside(input, sim, cells) {
        return Vec::new();
    }
    let mut v = menu(input, size);
    // Item 4887: `UnitOut::make_options@00615fc0` adds the build pages to
    // a citizen alone (types `0x32`, `0x33`), so with the walk a unit
    // selection holding none is offered no [`BUILD_KEYS`] row.
    if !input.building && sim.is_some_and(|sim| input.citizen(sim).is_none()) {
        v.clear();
    }
    // Item 4890: the original's farm and barracks are a build page's
    // cells, not a box: where the bar lays a citizen's page cells, the
    // page they open is the way in, and the row keeps its key.
    if !input.building && cell_pages(cells) {
        v.clear();
    }
    if input.building {
        v.retain(|b| !cell_trains(cells, b.ty, None));
        // With no roster loaded (a script's bare layer) the offer is not
        // known, and the rows stand.
        if sim.is_some() && !input.roster.trains.is_empty() {
            let offered: Vec<i32> = input.panel(scene, sim).iter().map(|(_, b)| b.ty).collect();
            v.retain(|b| offered.contains(&b.ty) && every_member_offers(input, sim, b.ty, None));
        }
    }
    v
}

/// **The roster beside the bar's cells** (item 4845): [`roster_menu`]
/// less the buttons a cell lays, type and option.
pub fn roster_beside(
    input: &Input,
    scene: &Scene,
    sim: Option<&sim::Sim>,
    size: (i32, i32),
    cells: &[Cell],
) -> Vec<RosterButton> {
    if none_beside(input, sim, cells) {
        return Vec::new();
    }
    let mut v = roster_menu(input, scene, sim, size);
    v.retain(|b| every_member_offers(input, sim, b.ty(), Some(b.button.option)));
    v.retain(|b| {
        !cells
            .iter()
            .any(|c| c.slot.ty == b.ty() && c.slot.option == b.button.option)
    });
    v
}

/// **Whether every building of a group offers `ty`** (item 5696,
/// `docs/CLIENT_INPUT.md` §131.1), under `option` where one is given: the
/// panel is the first's ([`Input::panel`]), and `Options::purge@0072bfd0`
/// drops what a member does not add. True for one building and for units.
fn every_member_offers(
    input: &Input,
    sim: Option<&sim::Sim>,
    ty: i32,
    option: Option<i32>,
) -> bool {
    let Some(sim) = sim.filter(|_| input.building && input.selection.len() > 1) else {
        return true;
    };
    let mut kinds: Vec<(i32, bool)> = Vec::new();
    for id in &input.selection {
        let b = sim.building_by_o(id.who, id.o).map(|b| &sim.buildings[b]);
        let Some((t, active)) = b.and_then(|b| Some((b.ty?, b.active))) else {
            continue;
        };
        let kind = (t as i32 + rondata::load::BASE_BUILDTYPES, active);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds.into_iter().all(|(t, active)| {
        let offers = input
            .roster
            .offered(sim, usize::from(input.player), t, active);
        offers
            .iter()
            .any(|b| b.ty == ty && option.is_none_or(|o| b.option == o))
    })
}

/// **A building's page is its cells** (item 4926): with a walk and a
/// roster, a building selected and the bar's cells laid,
/// `BuildOut::make_options@00629ed0`'s adds the grid did not place
/// (`setup_selected@008165b0`'s first loop keeps the first add of a cell)
/// have no button in the original, and the roster's rows and the menu's
/// are those adds. So none stands; the keys stay. The Library adds 35
/// research types and places five.
///
/// Item 5654 (`docs/CLIENT_INPUT.md` §150): **only where a cell names a
/// type**, as each page ours lays does. Of every other building's bar ours
/// lays the queue's, the garrison's and the way out, none with a type, and
/// the roster is the one way in by the mouse.
///
/// Item 4945: **a group's cells are its page too.** `SelectGroup::
/// make_options@00716320` merges its members' adds, and `setup_selected`
/// drops an add whose own cell an earlier one took: a Scout's spell 631
/// at (0, 1) comes before the Citizens' `OPTION_BUILD` there (run1579's
/// group `0,1` on frame 1, entries 0 and 6), so the original draws no
/// `BUILD` button, and the roster's row has no box.
///
/// Item 5392: **a citizen's build page is its cells.** The page's adds the
/// grid did not place have no button either, and the standard panel's
/// adds are not on the page at all.
fn page_laid(input: &Input, sim: Option<&sim::Sim>, cells: &[Cell]) -> bool {
    let laid = sim.is_some() && !cells.is_empty();
    let typed = cells.iter().any(|c| c.slot.ty >= 0);
    let page = input.building && !input.roster.trains.is_empty() && typed;
    let group = !input.building && input.selection.len() > 1;
    laid && (page || group || build_page_laid(cells))
}

/// **No box of ours stands beside the cells**, the roster's or the menu's,
/// whatever the scene holds: nothing is selected, or the page is laid. The
/// hit test asks it before it builds one (item 5775).
fn none_beside(input: &Input, sim: Option<&sim::Sim>, cells: &[Cell]) -> bool {
    input.selection.is_empty() || page_laid(input, sim, cells)
}

/// Whether `cells` are a citizen's build page (item 5392) or the bar under
/// a pick (item 5698), or a unit's of the air (item 5702): `CANCEL` among
/// them, or a plane's `AIRSTRIKE`. Each is the original's whole panel.
fn build_page_laid(cells: &[Cell]) -> bool {
    use crate::input::{OPTION_AIRSTRIKE, OPTION_CANCEL};
    cell_lays(cells, OPTION_CANCEL) || cell_lays(cells, OPTION_AIRSTRIKE)
}

/// **The rename box beside the bar's cells** (item 4845): [`rename_button`]
/// unless a cell lays the rename. Item 4910: with the bar's art laid
/// (`bar`), never. `BuildOut::make_options@00629ed0` adds
/// `OPTION_RENAME_CITY` only for `is(VILLAGE)` and not the Forbidden City,
/// which [`crate::frame::slots::selected`] lays at (3, 0); any other
/// building in a city (the Woodcutter's Camp) is offered none.
pub fn rename_beside(input: &Input, scene: &Scene, size: (i32, i32), bar: bool) -> Option<Rect> {
    rename_button(input, scene, size).filter(|_| !bar)
}

/// **The menu** for the session's state on a `size` window: a building
/// selected, a button each [`TRAIN_KEYS`] row; units selected, each
/// [`BUILD_KEYS`] row; nothing selected, none. In one row along the
/// bottom edge, left to right in the table's order.
pub fn menu(input: &Input, size: (i32, i32)) -> Vec<Button> {
    if input.selection.is_empty() {
        return Vec::new();
    }
    let rows = if input.building {
        TRAIN_KEYS
    } else {
        BUILD_KEYS
    };
    let (w, h) = BUTTON;
    rows.iter()
        .enumerate()
        .map(|(k, &(key, ty))| Button {
            key,
            ty,
            rect: Rect {
                x: MARGIN + k as i32 * (w + MARGIN),
                y: size.1 - MARGIN - h,
                w,
                h,
            },
        })
        .collect()
}

impl Button {
    /// What a press on it sends: a unit's build button places its type
    /// (item 5411, §80.6: F is `OPTION_FORWARD`'s); a building's is its
    /// train key.
    fn event(&self, input: &Input) -> Event {
        if input.building {
            Event::Key(self.key)
        } else {
            Event::Place(self.ty)
        }
    }
}

/// [`menu`]'s part of [`button_at`] alone, no scene and no cell laid: a
/// press inside a button is that button's key; every other event is the
/// layer's, unchanged.
#[cfg(test)]
pub fn route(input: &Input, size: (i32, i32), ev: Event) -> Event {
    match ev {
        Event::Press { x, y } => menu_beside(input, &Scene::default(), None, size, &[])
            .into_iter()
            .find(|b| b.rect.contains(x, y))
            .map_or(ev, |b| b.event(input)),
        _ => ev,
    }
}

/// The ink of a greyed button of the roster (item 4334): ours.
pub const GREYED: [f32; 3] = [0.42, 0.44, 0.48];

/// The size of one of the roster's buttons (item 4290).
pub const ROSTER_BUTTON: (i32, i32) = (150, 24);
/// The roster's buttons a row: six, so the rows end left of the
/// right-hand buttons' columns (at 1920, `x` 932 against their 980).
pub const ROSTER_ROW: i32 = 6;

/// One of the roster's buttons (item 4290, `docs/CLIENT_INPUT.md` §32):
/// the event a press sends ([`crate::input::Event::Train`] or
/// [`crate::input::Event::Place`]), the button as the original's panel
/// adds it (type, option, `disable`; item 4334), and where it stands. A
/// button with `disable` set is drawn greyed and a press on it orders
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RosterButton {
    pub ev: Event,
    pub button: crate::input::Button,
    pub rect: Rect,
}

impl RosterButton {
    /// The `TypeIndex` it queues or chooses.
    pub fn ty(&self) -> i32 {
        self.button.ty
    }

    /// Greyed: the original's `disable` set.
    pub fn greyed(&self) -> bool {
        self.button.disable != 0
    }
}

/// The label of one of the citizen's page buttons (item 4339, §32.7), a
/// button with no type: ours, the original draws its icons.
pub fn page_label(option: i32) -> Option<&'static str> {
    use crate::input::{
        OPTION_ALARM_PEASANT, OPTION_ATTACK_TO, OPTION_AUTO_EXPLORE, OPTION_BACK, OPTION_BUILD,
        OPTION_BUILD_MILITARY, OPTION_BUILD_WONDER, OPTION_CANCEL, OPTION_GARRISON, OPTION_HALT,
        OPTION_MOVE_TO, OPTION_NEXT, OPTION_REPAIR, OPTION_TRANSPORT,
    };
    Some(match option {
        OPTION_REPAIR => "REPAIR",
        OPTION_ALARM_PEASANT => "ALARM",
        OPTION_GARRISON => "GARRISON",
        OPTION_HALT => "HALT",
        OPTION_TRANSPORT => "TRANSPORT",
        OPTION_MOVE_TO => "MOVE",
        OPTION_ATTACK_TO => "ATTACK",
        OPTION_AUTO_EXPLORE => "EXPLORE",
        OPTION_BUILD => "BUILD",
        OPTION_BUILD_MILITARY => "MILITARY",
        OPTION_BUILD_WONDER => "WONDERS",
        OPTION_NEXT => "NEXT",
        OPTION_BACK => "BACK",
        OPTION_CANCEL => "CANCEL",
        _ => return None,
    })
}

/// **The roster's rows** (item 4290): a button for each of
/// [`Input::panel`]'s, [`ROSTER_ROW`] a row from the left, the rows
/// stacked upward from above the menu's. Where they stand is ours. With
/// `sim`, a building's buttons are the original's panel (item 4334).
pub fn roster_menu(
    input: &Input,
    scene: &Scene,
    sim: Option<&sim::Sim>,
    size: (i32, i32),
) -> Vec<RosterButton> {
    let (w, h) = ROSTER_BUTTON;
    let base = size.1 - 2 * MARGIN - BUTTON.1;
    input
        .panel(scene, sim)
        .into_iter()
        .enumerate()
        .map(|(k, (ev, button))| {
            let (col, row) = (k as i32 % ROSTER_ROW, k as i32 / ROSTER_ROW);
            RosterButton {
                ev,
                button,
                rect: Rect {
                    x: MARGIN + col * (w + MARGIN / 2),
                    y: base - (row + 1) * (h + MARGIN / 2),
                    w,
                    h,
                },
            }
        })
        .collect()
}

/// The size of one of the market's buttons: narrower than the menu's, so
/// four goods' eight fit beside it at 1920.
pub const MARKET_BUTTON: (i32, i32) = (180, 36);

/// One of the market's buttons (item 4259, `docs/CLIENT_INPUT.md` §16):
/// the good, whether it buys, the price it shows, whether it is live
/// ([`crate::input::trades`]) and where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarketButton {
    pub good: usize,
    pub buy: bool,
    pub price: i32,
    pub live: bool,
    pub rect: Rect,
}

impl MarketButton {
    /// The event a press on it sends.
    pub fn event(&self) -> Event {
        if self.buy {
            Event::Buy(self.good)
        } else {
            Event::Sell(self.good)
        }
    }

    /// Its label: the verb, the good, the price.
    pub fn label(&self) -> String {
        let verb = if self.buy { "BUY" } else { "SELL" };
        format!("{verb} {} {}", GOODS[self.good], self.price)
    }
}

/// **The market's row**: with the slot's own finished market the
/// selection, a sell and a buy button for each good its panel offers
/// (`BuildOut::make_options@00629ed0`'s `OPTION_SELL`, `OPTION_BUY`), in
/// the goods' order; otherwise none. One row along the bottom edge,
/// anchored to the right corner. Where it stands is ours.
///
/// Item 4970: with the bar's art laid the row stands down, as the keyed
/// boxes do ([`keyed_boxes`]): the Market's window lays its sales as cells
/// ([`crate::frame::slots::market_lay`]) and a press on one is the order
/// the box sent ([`Cell::event`]). A Market the window lays no sale for
/// (no tribe bonus 4 nor `BUY_SELL`) is one the original offers no trade.
pub fn market_menu(input: &Input, scene: &Scene, size: (i32, i32)) -> Vec<MarketButton> {
    let Some(offer) = crate::input::market(scene, input.player, &input.selection) else {
        return Vec::new();
    };
    let rows: Vec<(usize, bool, i32)> = offer
        .iter()
        .enumerate()
        .filter_map(|(g, o)| o.map(|(buy, sell)| [(g, false, sell), (g, true, buy)]))
        .flatten()
        .collect();
    let (w, h) = MARKET_BUTTON;
    let n = rows.len() as i32;
    rows.into_iter()
        .enumerate()
        .map(|(k, (good, buy, price))| MarketButton {
            good,
            buy,
            price,
            live: crate::input::trades(scene, input.player, &input.selection, good, buy),
            rect: Rect {
                x: size.0 - (n - k as i32) * (w + MARGIN),
                y: size.1 - MARGIN - h,
                w,
                h,
            },
        })
        .collect()
}

/// One of the city's gather buttons (item 4261, `docs/CLIENT_INPUT.md`
/// §17): the type it gathers to and where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityButton {
    pub t: i32,
    pub rect: Rect,
}

impl CityButton {
    /// Its label: the gatherer it sends to.
    pub fn label(&self) -> &'static str {
        match self.t {
            0x1a1 => "GATHER FARM",
            0x1a2 => "GATHER WOOD",
            0x1a3 => "GATHER MINE",
            _ => "GATHER ALL",
        }
    }
}

/// **The city's row**: with the slot's own city centre the selection, its
/// panel's four gather buttons (`BuildOut::make_options@00629ed0`'s
/// `OPTION_CITY_FARM_GATHER`, `_WOODCUTTER_`, `_MINE_`, `_ALL_`), in that
/// order; otherwise none. One row along the bottom edge, anchored to the
/// right corner, as the market's. Where it stands is ours.
pub fn city_menu(input: &Input, scene: &Scene, size: (i32, i32)) -> Vec<CityButton> {
    if !crate::input::city_panel(scene, input.player, &input.selection) {
        return Vec::new();
    }
    let (w, h) = MARKET_BUTTON;
    let n = crate::input::CITY_GATHER_TYPES.len() as i32;
    crate::input::CITY_GATHER_TYPES
        .iter()
        .enumerate()
        .map(|(k, &t)| CityButton {
            t,
            rect: Rect {
                x: size.0 - (n - k as i32) * (w + MARGIN),
                y: size.1 - MARGIN - h,
                w,
                h,
            },
        })
        .collect()
}

/// **The city's name button** (item 4268, `docs/CLIENT_INPUT.md` §21):
/// with a selection whose first object is a finished building of the
/// slot's own in a city ([`crate::input::renames`]), one button, RENAME,
/// that opens the name for editing (`Options::exec@007188c0`'s option
/// `0x117`); otherwise none. Three rows above the bottom edge, at the
/// right. Where it stands, and its label, are ours: the original opens it
/// from the city's name on the selected panel.
pub fn rename_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if !input.building || input.line.is_some() {
        return None;
    }
    crate::input::renames(scene, input.player, &input.selection)?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - (w + MARGIN),
        y: size.1 - 3 * (MARGIN + h),
        w,
        h,
    })
}

/// **The unit's garrison button** (item 4273, `docs/CLIENT_INPUT.md`
/// §23): with a selection of units one of whose members may enter a
/// building of its owner's ([`sim::observe::UnitScene::enters`]), one
/// button, GARRISON (`OPTION_GARRISON`, `Options::exec@007188c0`'s
/// `do_garrison`); otherwise none. Two rows above the bottom edge, at the
/// right. Where it stands, its label, and when it shows are ours. The
/// original's cell is by the unit's type alone, whoever's building stands:
/// on land `other_unit_adds` (item 4901), at sea every type but a
/// transport, a Merchant Fleet and a Carrier (item 5702, run;
/// `docs/CLIENT_INPUT.md` §32.16). With the bar's art laid that cell is the
/// way in and this box does not stand ([`garrison_beside`]).
pub fn garrison_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if input.building || input.line.is_some() {
        return None;
    }
    input
        .selection
        .iter()
        .filter_map(|id| scene.units.iter().find(|u| u.id == *id))
        .any(|u| u.owner == input.player && !u.enters.is_empty())
        .then_some(())?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - (w + MARGIN),
        y: size.1 - 2 * (MARGIN + h),
        w,
        h,
    })
}

/// **The building's infinite-queue button** (item 4276,
/// `docs/CLIENT_INPUT.md` §24): with a selection of buildings one of which
/// is a training building of the slot's own
/// ([`sim::observe::BuildingScene::trains`]), one button, INFINITE
/// (`OPTION_INFINITE`, `IFaceSelected::on_button_clicked@00826e00`);
/// otherwise none. Three rows above the bottom edge, left of RENAME. Where
/// it stands, its label, and when it shows are ours: which of the
/// original's panel buttons send it is read only as far as their names.
pub fn infinite_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if !input.building || input.line.is_some() {
        return None;
    }
    input
        .selection
        .iter()
        .filter_map(|id| scene.buildings.iter().find(|b| b.id == *id))
        .any(|b| b.owner == input.player && b.trains)
        .then_some(())?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - 2 * (w + MARGIN),
        y: size.1 - 3 * (MARGIN + h),
        w,
        h,
    })
}

/// **The stance button** (item 4282, `docs/CLIENT_INPUT.md` §27): with a
/// selection of the slot's own, units, or buildings one of which is a
/// training building ([`sim::observe::BuildingScene::trains`]), one
/// button, STANCE, three rows above the bottom edge, third from the right;
/// otherwise none. A press is [`Event::Stance`], `Options::do_stance(-1)`.
/// Where it stands, its label, and when it shows are ours.
pub fn stance_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if input.selection.is_empty() || input.line.is_some() {
        return None;
    }
    let own = if input.building {
        input
            .selection
            .iter()
            .filter_map(|id| scene.buildings.iter().find(|b| b.id == *id))
            .any(|b| b.owner == input.player && b.trains)
    } else {
        input.selection.iter().any(|id| id.who == input.player)
    };
    own.then_some(())?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - 3 * (w + MARGIN),
        y: size.1 - 3 * (MARGIN + h),
        w,
        h,
    })
}

/// **The disband button** (item 4287, `docs/CLIENT_INPUT.md` §29): with a
/// selection one of whose members is the slot's own, unit or building, one
/// button, DISBAND, three rows above the bottom edge, fourth from the
/// right; otherwise none. A press is [`Event::Disband`],
/// `Options::do_disband(0)`. Where it stands, its label, and when it shows
/// are ours: the original's `UnitOut::make_options@00615fc0` offers
/// `OPTION_DISBAND` for a unit only under a profile preference, and
/// `BuildOut::make_options@00629ed0` for a building under predicates not
/// read; the `OPTION_DISBAND` key is the other actor.
pub fn disband_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if input.selection.is_empty() || input.line.is_some() {
        return None;
    }
    let own = if input.building {
        input
            .selection
            .iter()
            .filter_map(|id| scene.buildings.iter().find(|b| b.id == *id))
            .any(|b| b.owner == input.player)
    } else {
        input
            .selection
            .iter()
            .filter_map(|id| scene.units.iter().find(|u| u.id == *id))
            .any(|u| u.owner == input.player)
    };
    own.then_some(())?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - 4 * (w + MARGIN),
        y: size.1 - 3 * (MARGIN + h),
        w,
        h,
    })
}

/// **The auto-explore button** (item 4288, `docs/CLIENT_INPUT.md` §31):
/// with a unit selection one of whose members is the slot's own, one
/// button, EXPLORE, three rows above the bottom edge, fifth from the
/// right; otherwise none. A press is [`Event::AutoExplore`],
/// `Options::exec@007188c0` case `0x21`, `Options::do_auto_explore@0071cbf0`
/// with the option's object, −1. Where it stands, its label, and when it
/// shows are ours: the original's `UnitOut::make_options@00615fc0` offers
/// `OPTION_AUTO_EXPLORE` for a unit that is not a plane (bar the type's
/// `0x20`) and, without the profile's `prefs & 2`, not a caravan; the
/// key map's `OPTION_AUTO_EXPLORE` is the other actor.
pub fn auto_explore_button(input: &Input, scene: &Scene, size: (i32, i32)) -> Option<Rect> {
    if input.selection.is_empty() || input.line.is_some() || input.building {
        return None;
    }
    input
        .selection
        .iter()
        .filter_map(|id| scene.units.iter().find(|u| u.id == *id))
        .any(|u| u.owner == input.player)
        .then_some(())?;
    let (w, h) = MARKET_BUTTON;
    Some(Rect {
        x: size.0 - 5 * (w + MARGIN),
        y: size.1 - 3 * (MARGIN + h),
        w,
        h,
    })
}

/// **The GARRISON box beside the bar** (item 5719): [`garrison_button`],
/// and with the bar's art laid (`bar`) none ([`keyed_boxes`]). The press and
/// the paint both ask here.
fn garrison_beside(input: &Input, scene: &Scene, size: (i32, i32), bar: bool) -> Option<Rect> {
    garrison_button(input, scene, size).filter(|_| keyed_boxes(bar))
}

/// The EXPLORE box beside the bar, as [`garrison_beside`].
fn explore_beside(input: &Input, scene: &Scene, size: (i32, i32), bar: bool) -> Option<Rect> {
    auto_explore_button(input, scene, size).filter(|_| keyed_boxes(bar))
}

/// The craft row beside the bar, as [`garrison_beside`].
fn spell_beside(input: &Input, scene: &Scene, size: (i32, i32), bar: bool) -> Vec<SpellButton> {
    if keyed_boxes(bar) {
        spell_menu(input, scene, size)
    } else {
        Vec::new()
    }
}

/// One of a unit's craft buttons (item 4264, `docs/CLIENT_INPUT.md` §18):
/// the craft's row and where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellButton {
    pub t: i32,
    pub rect: Rect,
}

impl SpellButton {
    /// Its label: the craft's name, upper case.
    pub fn label(&self, names: &Names) -> String {
        names.of_type_index(self.t).to_uppercase()
    }
}

/// **The unit's craft row**: with a unit selection, one button per craft a
/// member offers ([`sim::observe::UnitScene::crafts`]), in row order, each
/// once; otherwise none. The row stands where the market's does. Where it
/// stands, and that it is one row for the whole selection, is ours.
pub fn spell_menu(input: &Input, scene: &Scene, size: (i32, i32)) -> Vec<SpellButton> {
    if input.building {
        return Vec::new();
    }
    let mut crafts: Vec<i32> = input
        .selection
        .iter()
        .filter_map(|id| scene.units.iter().find(|u| u.id == *id))
        .flat_map(|u| u.crafts.iter().map(|c| c.t))
        .collect();
    crafts.sort_unstable();
    crafts.dedup();
    let (w, h) = MARKET_BUTTON;
    let n = crafts.len() as i32;
    crafts
        .into_iter()
        .enumerate()
        .map(|(k, t)| SpellButton {
            t,
            rect: Rect {
                x: size.0 - (n - k as i32) * (w + MARGIN),
                y: size.1 - MARGIN - h,
                w,
                h,
            },
        })
        .collect()
}

/// **A button under a pixel** (item 5517, `docs/CLIENT_INPUT.md` §115.9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Under {
    pub rect: Rect,
    /// The original's `flags & 8`: it is hit, and takes no capture.
    pub greyed: bool,
    /// What its click sends; `None` for a greyed one, and for a cell whose
    /// option ours does not run.
    pub ev: Option<Event>,
    /// What its right click sends ([`Cell::right_event`]).
    pub right: Option<Event>,
}

/// **What a button's rectangle is laid by**: a [`View`] less its camera and
/// its ground, which no button reads. The hit test is asked a pixel at a
/// time and builds neither, and `scene` is asked only where an arm reads it
/// (item 5775): what is built late cannot be stale, and nothing is kept.
pub struct Laid<'a, S> {
    pub scene: S,
    pub sim: Option<&'a sim::Sim>,
    pub cells: &'a [Cell],
    pub bar: bool,
}

/// [`button_at`] under a [`View`], whose scene is built.
fn button_in(input: &Input, size: (i32, i32), view: &View, at: (i32, i32)) -> Option<Under> {
    let laid = Laid {
        scene: || view.scene,
        sim: view.sim,
        cells: view.cells,
        bar: view.bar,
    };
    button_at(input, size, laid, at)
}

/// **The button at `(x, y)`**: the bar's cells first (item 4845), then
/// ours' boxes in the order they were drawn for, the roster's clear ones
/// ahead of its greyed (item 4334), and the menu's last. The one finder
/// [`event`] and the mouse's hit test both ask (item 5517), so a pixel is
/// never a button to one and the world's to the other.
pub fn button_at<'a>(
    input: &Input,
    size: (i32, i32),
    laid: Laid<'a, impl Fn() -> &'a Scene>,
    (x, y): (i32, i32),
) -> Option<Under> {
    let Laid {
        scene,
        sim,
        cells,
        bar,
    } = laid;
    if let Some(c) = cells.iter().find(|c| c.rect.contains(x, y)) {
        return Some(Under {
            rect: c.rect,
            greyed: c.slot.disable != 0,
            ev: c.event(),
            right: c.right_event(),
        });
    }
    let hit = |r: &Rect| r.contains(x, y);
    let clear = |rect: Rect, ev: Event| Under {
        rect,
        greyed: false,
        ev: Some(ev),
        right: None,
    };
    // Every one of these stands down where the bar's art is laid.
    let keyed = || {
        let scene = scene();
        let all = crate::input::DISBAND_ONE;
        market_menu(input, scene, size)
            .into_iter()
            .find(|b| hit(&b.rect))
            .map(|b| clear(b.rect, b.event()))
            .or_else(|| {
                city_menu(input, scene, size)
                    .into_iter()
                    .find(|b| hit(&b.rect))
                    .map(|b| clear(b.rect, Event::CityGather(b.t)))
            })
            .or_else(|| {
                spell_beside(input, scene, size, bar)
                    .into_iter()
                    .find(|b| hit(&b.rect))
                    .map(|b| clear(b.rect, Event::Spell(b.t)))
            })
            .or_else(|| {
                rename_beside(input, scene, size, bar)
                    .filter(hit)
                    .map(|r| clear(r, Event::Rename))
            })
            .or_else(|| {
                garrison_beside(input, scene, size, bar)
                    .filter(hit)
                    .map(|r| clear(r, Event::Garrison))
            })
            .or_else(|| {
                infinite_button(input, scene, size)
                    .filter(hit)
                    .map(|r| clear(r, Event::Infinite))
            })
            .or_else(|| {
                stance_button(input, scene, size)
                    .filter(hit)
                    .map(|r| clear(r, Event::Stance))
            })
            .or_else(|| {
                disband_button(input, scene, size)
                    .filter(hit)
                    .map(|r| clear(r, Event::Disband { all }))
            })
            .or_else(|| {
                explore_beside(input, scene, size, bar)
                    .filter(hit)
                    .map(|r| clear(r, Event::AutoExplore))
            })
    };
    if let Some(b) = keyed_boxes(bar).then(keyed).flatten() {
        return Some(b);
    }
    if none_beside(input, sim, cells) {
        return None;
    }
    let scene = scene();
    let roster = roster_beside(input, scene, sim, size, cells);
    let under = || roster.iter().filter(|b| hit(&b.rect));
    under()
        .find(|b| !b.greyed())
        .map(|b| clear(b.rect, b.ev))
        .or_else(|| {
            under().next().map(|b| Under {
                rect: b.rect,
                greyed: true,
                ev: None,
                right: None,
            })
        })
        .or_else(|| {
            menu_beside(input, scene, sim, size, cells)
                .into_iter()
                .find(|b| hit(&b.rect))
                .map(|b| clear(b.rect, b.event(input)))
        })
}

/// One event through the HUD and then the layer: the window's own path
/// (`App::input`), and the one the tests mint through. A press on a button
/// is that button's event, or nothing for a greyed one, and never the
/// world's ([`button_at`]); every other event is the layer's.
pub fn event(
    input: &mut Input,
    size: (i32, i32),
    frame: i32,
    ev: Event,
    view: &View,
) -> Option<Order> {
    let under = match ev {
        Event::Press { x, y } => button_in(input, size, view, (x, y)),
        _ => None,
    };
    match under {
        Some(b) => b.ev.and_then(|ev| input.event(frame, ev, view)),
        None => input.event(frame, ev, view),
    }
}

/// **Whether a decided game stops an event** (item 5519): a press on a
/// button as the event it sends, every other as itself
/// ([`Input::stopped`]). The window's gate, asked ahead of [`event`].
pub fn stopped(input: &Input, size: (i32, i32), ev: Event, view: &View) -> bool {
    match ev {
        Event::Press { x, y } => button_in(input, size, view, (x, y))
            .and_then(|b| b.ev)
            .is_some_and(|ev| input.stopped(ev)),
        _ => input.stopped(ev),
    }
}

/// **One turn through the HUD** (item 4302, `docs/CLIENT_INPUT.md` §36):
/// each of the turn's events through [`event`], in order, and what they
/// minted as one package ([`crate::input::one_package`]).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the window writes no file; the tests mint turns")
)]
pub fn turn(
    input: &mut Input,
    size: (i32, i32),
    frame: i32,
    events: &[Event],
    view: &View,
) -> Option<Order> {
    let orders: Vec<Order> = events
        .iter()
        .filter_map(|&ev| event(input, size, frame, ev, view))
        .collect();
    crate::input::one_package(orders)
}

/// One line of the panel: the object's name and the numbers it prints,
/// each with the word before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    /// `health` of its full health.
    pub health: (i32, i32),
    /// An unfinished building's `construct_hits` of its full health.
    pub building: Option<(i32, i32)>,
    /// A unit's figures, where it has more than one.
    pub figures: Option<usize>,
}

impl Line {
    pub fn text(&self) -> String {
        let mut s = format!("{} {}/{}", self.name, self.health.0, self.health.1);
        if let Some((c, full)) = self.building {
            s += &format!(" BUILDING {c}/{full}");
        }
        if let Some(n) = self.figures {
            s += &format!(" FIGURES {n}");
        }
        s
    }
}

/// **The panel's lines** for the selection, from the scene alone: a unit,
/// its type's name and `health` of `max_health`; a building, its type's
/// name, `health` of `hits`, and unfinished, `construct_hits` of `hits`.
/// An object no longer in the scene prints nothing.
pub fn panel(input: &Input, scene: &Scene, names: &Names) -> Vec<Line> {
    let name = |table: &[String], ty: Option<usize>| {
        ty.and_then(|t| table.get(t))
            .cloned()
            .unwrap_or_else(|| "OBJECT".into())
    };
    input
        .selection
        .iter()
        .filter_map(|id| {
            if let Some(u) = scene.units.iter().find(|u| u.id == *id) {
                return Some(Line {
                    name: name(&names.units, u.ty),
                    health: (u.health, u.max_health),
                    building: None,
                    figures: (u.figures.len() > 1).then_some(u.figures.len()),
                });
            }
            let b = scene.buildings.iter().find(|b| b.id == *id)?;
            Some(Line {
                name: name(&names.builds, b.ty),
                health: (b.health, b.hits),
                building: (!b.active).then_some((b.construct_hits, b.hits)),
                figures: None,
            })
        })
        .collect()
}

/// The panel's printed text: its lines, capped at [`PANEL_LINES`] with a
/// closing count of the rest.
pub fn panel_text(lines: &[Line]) -> Vec<String> {
    let mut out: Vec<String> = lines.iter().take(PANEL_LINES).map(Line::text).collect();
    if lines.len() > PANEL_LINES {
        out.push(format!("AND {} MORE", lines.len() - PANEL_LINES));
    }
    out
}

/// Where the panel stands for its printed lines: above the menu's row,
/// at the left edge.
pub fn panel_rect(text: &[String], size: (i32, i32)) -> Rect {
    let h = text.len() as i32 * overlay::line_height(SCALE) + 4 * SCALE;
    let longest = text.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    Rect {
        x: MARGIN,
        y: size.1 - 2 * MARGIN - BUTTON.1 - h,
        w: PANEL_WIDTH.max(longest * overlay::advance(SCALE) + 4 * SCALE),
        h,
    }
}

/// **The bar**: one player's leader record as the HUD prints it, read
/// from the scene alone (`docs/HUD.md` §4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    /// Each good's stockpile (`bucket`) and its rate as the original's bar
    /// writes it, `(income + 8) / 16`; and whether it is at its cap.
    pub goods: [(i32, i32, bool); 6],
    /// `control` of `pop_cap`.
    pub pop: (i32, i32),
    /// The age a person counts, the first being 1: `ages + 1`.
    pub age: i32,
    /// The nation's name.
    pub nation: String,
    /// The frame the scene is at; the clock is read from it ([`clock`]).
    pub frame: i64,
}

/// The rate the original's bar writes for an `income` in sixteenths:
/// `IFaceResources::draw_resource@00818840` adds 8 and divides by 16,
/// rounding toward zero.
pub fn shown_rate(income: i32) -> i32 {
    (income + 8) / 16
}

/// **A shown rate as the original writes it** (item 4203).
/// `IFaceResources::draw_resource@00818840` writes `internal_strings.xml`
/// entry 404 (`int_str_array +0x1f90`, the string `0`) for a zero
/// `income`, the shown rate's digits otherwise, and then puts a `+` in
/// front **unless the string is that `0`**. So a rate that rounds to zero
/// reads `0` with no sign, a rising one `+40`, and a falling one `+-3`:
/// the sign is not chosen by the value, only withheld from zero.
pub fn rate_text(shown: i32) -> String {
    if shown == 0 {
        "0".into()
    } else {
        format!("+{shown}")
    }
}

/// `UNIT_BLOCK_RADIUS` as loaded: one `UCoord`, 48 position units
/// (`rondata::load`'s).
pub const UNIT_BLOCK_RADIUS: i32 = 48;

/// Frames to one second of the game's clock: `Game::do_frame@00591ef0`
/// raises `Game::tick` (`+0x560`) by one after the frame count's own
/// step whenever the count is a multiple of 15, and `Setup::build_game`
/// and `Game::clear` set it to 0. No other writer.
pub const FRAMES_PER_TICK: i64 = 15;

/// **The game's clock in seconds**, `Game::tick` on frame `frame`: the
/// frames counted to it, a fifteenth each. 109 of 109 packets on disk hold
/// exactly this (`docs/HUD.md` §5).
pub fn clock_seconds(frame: i64) -> i64 {
    frame / FRAMES_PER_TICK
}

/// **The clock as the original writes it**, `say_timer@007f1b00` on
/// seconds: hours, minutes and seconds, each through `say_timer_num`
/// (`0` put in front of a number under 10), joined by `:`. The bar's own
/// line writes it after the speed's name and `: ` (`Normal: 00:03:38` on
/// run1559b's photograph); the speed is not ours to name.
pub fn clock(frame: i64) -> String {
    let s = clock_seconds(frame);
    format!("{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

impl Bar {
    /// The bar for `who`'s record in `scene`, `None` when the scene holds
    /// no such slot.
    pub fn of(scene: &Scene, who: sim::Player) -> Option<Bar> {
        let l: &LeaderScene = scene.leaders.iter().find(|l| l.who == who)?;
        Some(Bar {
            goods: std::array::from_fn(|g| (l.bucket[g], shown_rate(l.income[g]), l.over_cap[g])),
            pop: (l.control, l.pop_cap),
            age: l.ages + 1,
            nation: if l.nation.is_empty() {
                format!("TRIBE {}", l.tribe)
            } else {
                l.nation.clone()
            },
            frame: scene.frame,
        })
    }

    /// The printed text: `FOOD 200 0 … POP 6/25 AGE 1 NATION Greeks
    /// FRAME 7000 TIME 00:07:46`, each number after its word, each rate as
    /// [`rate_text`] writes it. A good at its cap is marked `CAP`.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (name, (stock, rate, capped)) in GOODS.iter().zip(self.goods) {
            s += &format!("{name} {stock} {} ", rate_text(rate));
            if capped {
                s += "CAP ";
            }
        }
        s += &format!(
            "POP {}/{} AGE {} NATION {} FRAME {} TIME {}",
            self.pop.0,
            self.pop.1,
            self.age,
            self.nation,
            self.frame,
            clock(self.frame)
        );
        s
    }
}

/// Where the bar stands for its text: along the window's top edge, at the
/// right, clear of the debug overlay's lines at the top-left (seen on the
/// still: at the left it covered the overlay's frame line).
pub fn bar_rect(text: &str, size: (i32, i32)) -> Rect {
    let w = text.chars().count() as i32 * overlay::advance(SCALE) + 4 * SCALE;
    Rect {
        x: (size.0 - MARGIN - w).max(MARGIN),
        y: MARGIN,
        w,
        h: overlay::line_height(SCALE) + 4 * SCALE,
    }
}

/// **A selection's ring**: a closed line on the ground, in world
/// coordinates, and the slot whose colour it takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub owner: sim::Player,
    /// The flash's, in place of the owner's (item 5717).
    pub flash: Option<crate::marks::Colour>,
    pub points: Vec<(i32, i32, i32)>,
}

/// The points a ring's circle is drawn with.
pub const RING_POINTS: usize = 32;

/// **The selection's rings** (item 4203; `docs/HUD.md` §3), in world
/// coordinates, from the scene alone. A unit: one circle each figure, at
/// the figure's place, its radius the type's
/// ([`Names::rings`]; `UnitOut::draw_underlays@00614100` hands
/// `draw_unit_circles@00606a10` `unit_block_radius × +0x234`, and that
/// draws one circle each figure in the owner's `TeamColor::get_iface`).
/// A building draws no ring: its outline is the band under the buildings,
/// [`crate::selection::underlay`] (item 4401; `docs/HUD.md` §3), where
/// item 4203 had drawn its footprint's rectangle here. An object no longer
/// in the scene draws nothing; a type with no radius draws no circle.
///
/// The member at the hilite index (item 5369, [`crate::hilite`]) draws a
/// second ring after the selection's, `draw_underlays`' own branch: its
/// radius grown by `0x60`, or `0x30` while `graphic_tick & 4`.
///
/// The unit a press flashes ([`crate::marks`], item 5717) draws its circles
/// in the flash's colour while lit, selected or not, and none while dark.
pub fn rings(input: &Input, scene: &Scene, names: &Names) -> Vec<Ring> {
    let mut out = Vec::new();
    let hilited = input.hilite.member(&input.selection);
    let lit = input.flash.lit();
    let members = input.selection.iter().map(|&id| (id, false));
    let calm = members
        .chain(hilited.iter().map(|&id| (id, true)))
        .filter(|&(id, _)| input.flash.is(id) == crate::marks::Is::Not)
        .map(|(id, hilite)| (id, hilite, None));
    for (id, hilite, flash) in calm.chain(lit.map(|(id, c)| (id, false, Some(c)))) {
        if let Some(u) = scene.units.iter().find(|u| u.id == id) {
            let r = u.ty.and_then(|t| names.rings.get(t)).copied().unwrap_or(0);
            if r <= 0 {
                continue;
            }
            let r = if hilite { input.hilite.radius(r) } else { r };
            let places: Vec<(i32, i32, i32)> = if u.figures.is_empty() {
                vec![(u.pos.x, u.pos.y, u.z)]
            } else {
                u.figures.iter().map(|f| (f.pos.x, f.pos.y, f.z)).collect()
            };
            for (x, y, z) in places {
                let points = (0..RING_POINTS)
                    .map(|k| {
                        let a = std::f64::consts::TAU * k as f64 / RING_POINTS as f64;
                        let dx = (f64::from(r) * a.cos()).round() as i32;
                        let dy = (f64::from(r) * a.sin()).round() as i32;
                        (x + dx, y + dy, z)
                    })
                    .collect();
                out.push(Ring {
                    owner: u.owner,
                    flash,
                    points,
                });
            }
        }
    }
    out
}

/// **The placement's ghost drawn** (item 4695, `docs/CLIENT_INPUT.md`
/// §39): its footprint's outline, two pixels wide, in
/// [`ghost_colour`]'s ink for the site's verdict (item 5389: it was the
/// owner's unit colour on a clear site, which is the refusal's red for
/// slot 0). Ours: the original draws the type's model at the point over
/// its tiles.
pub fn paint_ghost(
    p: &mut Painter,
    ghost: &crate::input::Ghost,
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
) {
    let c = ghost_colour(ghost.blocked);
    let px: Vec<Option<(i32, i32)>> = ghost
        .corners
        .iter()
        .map(|&(x, y, z)| project(x, y, z))
        .collect();
    for k in 0..px.len() {
        if let (Some(a), Some(b)) = (px[k], px[(k + 1) % px.len()]) {
            p.line(a, b, SCALE, c);
        }
    }
}

/// **The footprint's colour for `blocked_site`'s verdict** (item 5389,
/// `docs/CLIENT_INPUT.md` §78.6). `BuildTypeOut::draw_template@00634250`
/// colours each tile of the footprint off a table of eleven it fills from
/// the named constants: a tile of a clear site takes entry 5 or 6, both
/// `GREEN`; with a verdict, entry 7, `ORANGE`, for the eight verdicts
/// that are a rule of place (`CITY_RADIUS`, `ONE`, `ONE_OTHER`, `FARM`,
/// `CITY_DISTANCE`, `FORT_DISTANCE`, `FORT_CITY_DISTANCE`, `WONDER`), and
/// entry 4, `RED`, for every other. Ours draws the outline in them, not
/// the tiles, and the three inks are ours: the constants' own bytes are
/// not read.
pub fn ghost_colour(blocked: sim::cities::place::Blocked) -> [f32; 3] {
    use sim::cities::place::Blocked::*;
    match blocked {
        Clear => CLEAR_SITE,
        CityRadius | One | OneOther | Farm | CityDistance | FortDistance | FortCityDistance
        | Wonder => RULED_OUT,
        _ => REFUSED,
    }
}

/// A clear site's outline: green.
pub const CLEAR_SITE: [f32; 3] = [0.0, 1.0, 0.0];
/// A site a rule of place refuses: orange.
pub const RULED_OUT: [f32; 3] = [1.0, 0.5, 0.0];
/// A site the ground refuses: red.
pub const REFUSED: [f32; 3] = [1.0, 0.0, 0.0];

/// The console's line as drawn (item 4283): `>`, the prompt the original's
/// console echoes a command with, what it holds, and a cursor.
pub fn console_text(line: &str) -> String {
    format!(">{line}_")
}

/// The entry line's text as drawn: `SAY: `, what it holds, and a cursor.
pub fn line_text(line: &str) -> String {
    format!("SAY: {line}_")
}

/// The chat line's caret, a bar before its character, and a rule under the
/// selected ones (item 5496): ours' drawing, where the original's edit box
/// blinks the bar and fills the selection.
fn caret_marks(p: &mut overlay::Painter, caret: crate::editbox::Caret, r: Rect) {
    let x = |i: usize| {
        let n = "SAY: ".len() + i;
        r.x + 2 * SCALE + n as i32 * overlay::advance(SCALE)
    };
    let (lo, hi) = caret.span();
    p.rect(
        x(caret.at) - SCALE,
        r.y + SCALE,
        SCALE,
        r.h - 2 * SCALE,
        overlay::INK,
    );
    p.rect(
        x(lo),
        r.y + r.h - 2 * SCALE,
        x(hi) - x(lo),
        SCALE,
        overlay::INK,
    );
}

/// **Where the entry line stands** on a `size` window: one row above the
/// menu's, from the left margin, as wide as the panel at least and as its
/// text needs.
pub fn line_rect(text: &str, size: (i32, i32)) -> Rect {
    let w = (text.chars().count() as i32 * overlay::advance(SCALE) + 4 * SCALE).max(PANEL_WIDTH);
    let h = overlay::line_height(SCALE) + 4 * SCALE;
    Rect {
        x: MARGIN,
        y: size.1 - 2 * MARGIN - BUTTON.1 - h,
        w,
        h,
    }
}

/// The pause notice's text (ours: `IFaceMainBase::do_pause_notice`'s own
/// is not read; item 4252).
pub const PAUSE_TEXT: &str = "PAUSED";

/// The menu's notice (item 4696): ours, where the original opens its menu
/// window.
pub const MENU_TEXT: &str = "MENU  ESC RETURNS";

/// **Where the menu's notice stands**: centred, one line under the pause's.
pub fn menu_rect(size: (i32, i32)) -> Rect {
    notice_rect(size, MENU_TEXT)
}

/// A notice drawn: a question's line (items 5298 and 5697), where the
/// original opens its `Popup`.
pub fn paint_notice(p: &mut Painter, size: (i32, i32), text: &str) {
    let r = notice_rect(size, text);
    p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
    let (x, y) = (r.x + 2 * SCALE, r.y + 2 * SCALE);
    p.text(x, y, text, SCALE, overlay::INK);
}

/// A notice's box for `text`, where the menu's stands.
pub fn notice_rect(size: (i32, i32), text: &str) -> Rect {
    let w = text.chars().count() as i32 * overlay::advance(SCALE) + 4 * SCALE;
    let h = overlay::line_height(SCALE) + 4 * SCALE;
    Rect {
        x: (size.0 - w) / 2,
        y: MARGIN + h + SCALE,
        w,
        h,
    }
}

/// **Where the pause notice stands** on a `size` window: centred, one
/// margin below the top.
pub fn pause_rect(size: (i32, i32)) -> Rect {
    let w = PAUSE_TEXT.chars().count() as i32 * overlay::advance(SCALE) + 4 * SCALE;
    let h = overlay::line_height(SCALE) + 4 * SCALE;
    Rect {
        x: (size.0 - w) / 2,
        y: MARGIN,
        w,
        h,
    }
}

/// The button's label: its key, then the type's name.
pub fn label(b: &Button, names: &Names) -> String {
    format!("{} {}", b.key, names.of_type_index(b.ty))
}

/// **The HUD drawn**: the selection's rings, then the bar, the panel and
/// the menu, as quads on `p`. `project` takes a world point to its pixel,
/// `None` off the camera; a ring is drawn two pixels wide in the owner's
/// unit colour. The plain resources bar is drawn only with `debug_lines`
/// (item 4844): the frame's art draws the original's own boxes.
/// With `art_panel`, the frame's selected panel draws the one building
/// selected, and the plain panel is not drawn (item 4864).
#[allow(clippy::too_many_arguments)]
pub fn paint(
    p: &mut Painter,
    input: &Input,
    scene: &Scene,
    sim: Option<&sim::Sim>,
    names: &Names,
    size: (i32, i32),
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
    debug_lines: bool,
    cells: &[Cell],
    bar: bool,
    art_panel: bool,
) {
    for ring in rings(input, scene, names) {
        let own = || render::silhouette::team_unit(ring.owner).map(|v| f32::from(v) / 255.0);
        let c = ring.flash.map_or_else(own, crate::marks::Colour::rgb);
        let px: Vec<Option<(i32, i32)>> = ring
            .points
            .iter()
            .map(|&(x, y, z)| project(x, y, z))
            .collect();
        for k in 0..px.len() {
            if let (Some(a), Some(b)) = (px[k], px[(k + 1) % px.len()]) {
                p.line(a, b, SCALE, c);
            }
        }
    }
    if let Some(bar) = Bar::of(scene, input.player).filter(|_| debug_lines) {
        let text = bar.text();
        let r = bar_rect(&text, size);
        p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
        p.text(r.x + 2 * SCALE, r.y + 2 * SCALE, &text, SCALE, overlay::INK);
    }
    // Item 4864: the art's selected panel writes a building's title, and
    // its hit points only under the profile's `prefs & 2`
    // (`draw_hitpoints@00821150`); the plain line is no press.
    let text = panel_text(&panel(input, scene, names));
    if !text.is_empty() && !art_panel {
        let r = panel_rect(&text, size);
        p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
        for (row, line) in text.iter().enumerate() {
            p.text(
                r.x + 2 * SCALE,
                r.y + 2 * SCALE + row as i32 * overlay::line_height(SCALE),
                line,
                SCALE,
                overlay::INK,
            );
        }
    }
    if let Some(line) = &input.line {
        let text = if input.console {
            console_text(line)
        } else if input.renaming.is_some() {
            line_text(line)
        } else {
            // The caret is drawn below, where the edit box has it.
            format!("SAY: {line}")
        };
        let r = line_rect(&text, size);
        p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        p.text(r.x + 2 * SCALE, r.y + 2 * SCALE, &text, SCALE, overlay::INK);
        if !input.console && input.renaming.is_none() {
            caret_marks(p, input.caret.within(line.chars().count()), r);
        }
        // The line under the console's (item 5495), drawn over it: ours'
        // place.
        if let Some((line, _)) = &input.under {
            let text = line_text(line);
            let u = line_rect(&text, size);
            let y = r.y - u.h;
            p.rect(u.x, y, u.w, u.h, overlay::PANEL);
            p.rect(u.x, y, u.w, SCALE, overlay::INK);
            p.text(u.x + 2 * SCALE, y + 2 * SCALE, &text, SCALE, overlay::INK);
        }
    }
    if input.paused {
        let r = pause_rect(size);
        p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
        p.text(
            r.x + 2 * SCALE,
            r.y + 2 * SCALE,
            PAUSE_TEXT,
            SCALE,
            overlay::INK,
        );
    }
    if input.menu {
        let r = menu_rect(size);
        p.rect(r.x, r.y, r.w, r.h, overlay::PANEL);
        p.text(
            r.x + 2 * SCALE,
            r.y + 2 * SCALE,
            MENU_TEXT,
            SCALE,
            overlay::INK,
        );
    }
    for b in market_menu(input, scene, size)
        .into_iter()
        .filter(|_| keyed_boxes(bar))
    {
        let r = b.rect;
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        let ink = if b.live {
            overlay::INK
        } else {
            [0.45, 0.45, 0.45]
        };
        p.rect(r.x, r.y, r.w, SCALE, ink);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, &b.label(), SCALE, ink);
    }
    for b in city_menu(input, scene, size)
        .into_iter()
        .filter(|_| keyed_boxes(bar))
    {
        let r = b.rect;
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, b.label(), SCALE, overlay::INK);
    }
    for b in spell_beside(input, scene, size, bar) {
        let r = b.rect;
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, &b.label(names), SCALE, overlay::INK);
    }
    if let Some(r) = rename_beside(input, scene, size, bar) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "RENAME", SCALE, overlay::INK);
    }
    if let Some(r) = garrison_beside(input, scene, size, bar) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "GARRISON", SCALE, overlay::INK);
    }
    if let Some(r) = infinite_button(input, scene, size).filter(|_| keyed_boxes(bar)) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "INFINITE", SCALE, overlay::INK);
    }
    if let Some(r) = stance_button(input, scene, size).filter(|_| keyed_boxes(bar)) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "STANCE", SCALE, overlay::INK);
    }
    if let Some(r) = disband_button(input, scene, size).filter(|_| keyed_boxes(bar)) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "DISBAND", SCALE, overlay::INK);
    }
    if let Some(r) = explore_beside(input, scene, size, bar) {
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, "EXPLORE", SCALE, overlay::INK);
    }
    for b in roster_beside(input, scene, sim, size, cells) {
        let r = b.rect;
        // A greyed button (the original's `disable`): its ink dimmed.
        let ink = if b.greyed() { GREYED } else { overlay::INK };
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE / 2, ink);
        let name: String = match page_label(b.button.option) {
            Some(l) if b.ty() < 0 => l.into(),
            _ => names.of_type_index(b.ty()).chars().take(12).collect(),
        };
        p.text(r.x + 2, r.y + (r.h - 7) / 2, &name, 1, ink);
    }
    for b in menu_beside(input, scene, sim, size, cells) {
        let r = b.rect;
        p.rect(r.x, r.y, r.w, r.h, [0.12, 0.14, 0.18]);
        p.rect(r.x, r.y, r.w, SCALE, overlay::INK);
        let ty = r.y + (r.h - 7 * SCALE) / 2;
        p.text(r.x + 3 * SCALE, ty, &label(&b, names), SCALE, overlay::INK);
    }
}

#[cfg(test)]
mod tests;
