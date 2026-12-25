//! **A building's queue and garrison as the bar's buttons** (item 5608,
//! `docs/CLIENT_INPUT.md` §140): [`super::queue`]'s two layouts stood on the
//! screen under either bar, what a click on each does, and its picture.

use super::left::{Crop, Span};
use super::{BarWindow, MinimapFrame, at_bar, column, queue, selected, slots};
use crate::hud::{Cell, Rect};
use crate::selection::Texels;
use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};

/// `OPTION_QUEUE`, `OPTION_EJECT` and `OPTION_INFINITE`, whose cases in
/// `Options::exec@007188c0` the three clicks run.
pub const OPTION_QUEUE: i32 = 0xa6;
pub const OPTION_EJECT: i32 = 0xaa;
pub const OPTION_INFINITE: i32 = 0x40;
/// `OPTION_OBJECT`, which on a lone unfinished building of the seat's runs
/// as `OPTION_DISBAND` (item 5618): a site's button.
pub const OPTION_OBJECT: i32 = 0xa7;
/// "Assimilating" (item 5644): an option with a picture and no act.
pub const OPTION_ASSIMILATING: i32 = 0xc1;

/// `<BUTTON name="infinite_queue_off">`'s `tex` and `_on`'s, `TEX_COMMON`.
const INFINITE_TEX: [Crop; 2] = [(448, 42, 14, 14), (463, 42, 14, 14)];

/// The University's `TypeIndex`, whose queue folds at any length.
const UNIVERSITY: i32 = 0x1a4;

/// `prefs & 0x20000`: a crowd is a button a type.
const PREF_BY_TYPE: u32 = 0x20000;

/// `IFACESELECTED`'s `progress_bar_streamlined` and
/// `progress_bar_text_streamlined`, a closed bar's.
const CLOSED_PROGRESS_BAR: Span = (103, 150, 238, 159);
const CLOSED_PROGRESS_TEXT: Span = (103, 130, 256, 139);

/// `TypeIndex` 0x29b's name, which `update_progress@00824d20` asks for a
/// disband's 0x29a: the line it wrote (item 5618).
const RAZE: &str = "Raze";

/// What a click on a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Cancel the queue's slot.
    Cancel(usize),
    Infinite,
    /// Out comes the chain's unit of this place, and, on a right click of a
    /// button that stands for a `TypeIndex` and no plane's, each of the type.
    Out(usize, Option<i32>),
    /// Disband the site of this object number (item 5618).
    Site(i16),
    /// Stop the lone unit's spell (item 5643).
    Cast,
    /// Nothing: a city's not yet assimilated (item 5644). It is not dark,
    /// and takes the mouse.
    Dead,
}

/// A button's picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Picture {
    /// A `TypeIndex`'s, cut to the button and never squeezed.
    Cut(i32),
    /// The same whole, squeezed.
    Whole(i32),
    /// A building record's, cut as [`Picture::Cut`] is.
    Building(usize),
    /// An option's own, cut as [`Picture::Cut`] is.
    Option(i32),
    /// The infinite queue's, lit or not.
    Infinite(bool),
    None,
}

/// **One of the panels' buttons**, where it stands on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    pub rect: Rect,
    pub act: Act,
    /// The number written on it, 0 for none.
    pub number: usize,
    picture: Picture,
    /// Its bar: hits left and full.
    health: Option<(i32, i32)>,
    /// How it is drawn; a dark one takes no press.
    look: selected::Look,
}

impl Button {
    /// [`Act::cell`] where it stands, disabled if it is dark.
    pub fn cell(&self) -> Cell {
        let mut cell = self.act.cell(self.rect);
        cell.slot.disable = self.look.dark.into();
        cell
    }
}

impl Act {
    /// **As a cell of the bar's** on `rect`: the option its click runs, the
    /// slot's `grid` holding the argument and a type's button its type. Its
    /// own type is −1, or a queued Citizen would pass for the button that
    /// trains one.
    pub fn cell(self, rect: Rect) -> Cell {
        let (option, grid) = match self {
            Act::Cancel(k) => (OPTION_QUEUE, (k as i32, -1)),
            Act::Infinite => (OPTION_INFINITE, (-1, -1)),
            Act::Out(k, ty) => (OPTION_EJECT, (k as i32, ty.unwrap_or(-1))),
            Act::Site(o) => (OPTION_OBJECT, (i32::from(o), -1)),
            Act::Cast => (OPTION_QUEUE, (-1, -1)),
            Act::Dead => (OPTION_ASSIMILATING, (-1, -1)),
        };
        let slot = slots::Slot {
            option,
            ty: -1,
            disable: 0,
            grid,
        };
        Cell { slot, rect }
    }
}

/// `what`'s `TypeIndex`, off the names' three tables.
pub(super) fn type_index(names: &crate::hud::Names, what: column::What) -> Option<i32> {
    let column::What::Type(t) = what else {
        return None;
    };
    let at = |table: &[usize], base: i32| Some(base + table.iter().position(|&x| x == t)? as i32);
    at(&names.unit_tree, BASE_UNITTYPES)
        .or_else(|| at(&names.tech_tree, BASE_TECHTYPES))
        .or_else(|| at(&names.build_tree, BASE_BUILDTYPES))
}

/// **What the production queue of `b` is doing** (`update_progress
/// @00824d20`'s queue arm, §140.3): `Creating` a unit type its leader has,
/// `Researching` any other, a disband its bare name (item 5618), its counter
/// over its whole. The arms of a queue that its limits hold are not built.
pub(super) fn progress(
    sim: &sim::Sim,
    names: &crate::hud::Names,
    at: usize,
) -> Option<selected::Progress> {
    let item = sim.buildings[at].queue.items.first()?;
    let what = column::what(sim, item)?;
    let line = if let column::What::Type(t) = what {
        let name = names.of_type_index(type_index(names, what)?);
        let had = sim.tech.get(usize::from(sim.buildings[at].owner))?.tech[t];
        if sim.tables.tech_tree.kind(t).is_unit() && had {
            format!("Creating {name}")
        } else {
            format!("Researching {name}")
        }
    } else {
        RAZE.to_string()
    };
    Some(selected::Progress::new(
        &line,
        i64::from(item.job_counter),
        i64::from(sim.queue_target(at, 0)),
    ))
}

/// **The site whose progress the panel of `id` shows** (item 5618,
/// `update_progress@00824d20`'s two arms, §140.6): `id` itself, unfinished,
/// or the unfinished building it is at work on, its current order the build
/// and no move before it. The seat's own alone; an ally's is not built.
pub(super) fn site(sim: &sim::Sim, seat: sim::Player, id: &sim::observe::ObjId) -> Option<usize> {
    let at = sim.building_by_o(id.who, id.o).or_else(|| {
        let mut units = sim.units.iter();
        let u = units.find(|u| u.alive() && u.owner == id.who && u.index == id.o)?;
        match u.orders.front()?.body {
            sim::orders::Body::Build(b) => Some(b),
            _ => None,
        }
    })?;
    let b = &sim.buildings[at];
    (id.who == seat && b.alive && !b.active).then_some(at)
}

/// **The city that the finished city building `at` is still to assimilate**
/// (item 5644, `update_progress@00824d20`'s arm ahead of the queue's,
/// §145.2): its race not its owner's.
pub(super) fn assimilating(sim: &sim::Sim, at: usize) -> Option<usize> {
    let b = &sim.buildings[at];
    let c = b.city.filter(|_| b.active && sim.building_is_city(at))?;
    let city = &sim.cities.cities[c];
    (city.alive && city.race != Some(city.owner)).then_some(c)
}

/// **The cast whose progress the panel of `id` shows** (item 5643,
/// `update_progress@00824d20`'s unit arm, §145.3): the seat's own unit's,
/// its current order any spell and the unit no decoy.
fn cast(sim: &sim::Sim, seat: sim::Player, id: &sim::observe::ObjId) -> Option<(usize, i32)> {
    let own = |u: &sim::Unit| u.alive() && u.owner == id.who && u.index == id.o;
    let at = sim.units.iter().position(own)?;
    let sim::orders::Body::Cast(c) = sim.current_order(at)?.body else {
        return None;
    };
    (id.who == seat && !sim.units[at].decoy).then_some((at, c.spell))
}

/// **What that button wears**: a siege engine's pack or unpack for any
/// type's, and any other spell itself.
fn worn(craft: i32) -> i32 {
    use sim::orders::spell;
    match craft {
        s if spell::is_pack(s) => spell::PACK,
        s if spell::is_unpack(s) => spell::UNPACK,
        s => s,
    }
}

/// **The cast's line and how far it is** (§145.3): `spell_time` over the
/// caster's own time for that spell.
pub(super) fn cast_progress(
    world: &crate::world::World,
    id: &sim::observe::ObjId,
) -> Option<selected::Progress> {
    let sim = world.runner.sim();
    let (at, craft) = cast(sim, world.console, id)?;
    let u = &sim.units[at];
    let line = match worn(craft) {
        s @ (sim::orders::spell::PACK | sim::orders::spell::UNPACK) => {
            let line = [selected::PACKING, selected::DEPLOYING];
            let line = line[usize::from(s == sim::orders::spell::UNPACK)];
            line.replace("$UNITTYPE0", world.names.units.get(u.ty?)?)
        }
        s => {
            let frame = super::console_frame(world, world.console)?;
            frame.slot_art.as_ref()?.craft_name(s)?.to_string()
        }
    };
    Some(selected::Progress::new(
        &line,
        i64::from(u.spell_time),
        i64::from(sim.cast_job_time(at, craft)),
    ))
}

/// **The progress button alone**, a site's or a caster's: at its place under
/// either bar, an open one's moved to `line`.
fn progress_button(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
    line: Option<selected::Progress>,
) -> Option<Rect> {
    let window = super::bar_windows(world, input, size);
    let w = window.into_iter().find(|w| w.0 == BarWindow::Selected)?.1;
    let (line, frame) = (line?, super::console_frame(world, input.player)?);
    let place = queue::progress_place(input.bar_closed);
    let span = match input.bar_closed {
        false => moved(place, (3, 1 + frame.progress_wrap(&line))),
        true => place,
    };
    Some(at_bar((w.x, w.y), span))
}

/// **The queue's and the garrison's buttons as they stand** for `input`'s
/// selection on a `size` screen: a finished building, alone, its queue's
/// the console's own only and its garrison's whoever's it shows (`update_queue@00824200`, `update_visibility@00806170`); a
/// [`site`]'s, its builder's or a [`cast`]'s is the progress button, and an
/// [`assimilating`] city's lies dead over its queue's or with none. Empty
/// under a closed bar that shows nothing.
///
/// Not built: an ally's or an infiltrated building's queue; a unit's own
/// garrison; and an airbase's, whose window is another class and is laid
/// here by the garrison's rule.
pub fn laid(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<Button> {
    let who = input.player;
    let [id] = input.selection[..] else {
        return Vec::new();
    };
    let sim = world.runner.sim();
    if let Some(at) = site(sim, who, &id) {
        let b = &sim.buildings[at];
        let line = super::build_progress(sim, who, &world.names, b);
        let Some(rect) = progress_button(world, input, size, line) else {
            return Vec::new();
        };
        return vec![Button {
            rect,
            act: Act::Site(b.index),
            number: 0,
            picture: b.ty.map_or(Picture::None, Picture::Building),
            // Its builder's names a type and no object: no bar (item 5638).
            health: input.building.then_some((b.health, b.hits)),
            look: Default::default(),
        }];
    }
    if let Some((_, craft)) = cast(sim, who, &id) {
        let rect = progress_button(world, input, size, cast_progress(world, &id));
        let button = |rect| Button {
            rect,
            act: Act::Cast,
            number: 0,
            picture: Picture::Cut(worn(craft)),
            health: None,
            look: Default::default(),
        };
        return rect.map(button).into_iter().collect();
    }
    let find = |b: &sim::cities::building::Building| {
        b.owner == id.who && b.index == id.o && b.alive && b.active
    };
    let at = sim.buildings.iter().position(find);
    let (Some(at), Some(frame)) = (at, super::console_frame(world, who)) else {
        return Vec::new();
    };
    let b = &sim.buildings[at];
    let closed = input.bar_closed;
    let windows = super::bar_windows(world, input, size);
    let window = |w| windows.iter().find(|x| x.0 == w).map(|x| x.1);
    let mut v = Vec::new();
    if let Some(w) = window(BarWindow::Selected).filter(|_| id.who == who) {
        let of = |i| column::what(sim, i).unwrap_or(column::What::Disband);
        let queued: Vec<column::What> = b.queue.items.iter().map(of).collect();
        let folds =
            b.ty.is_some_and(|t| t as i32 + BASE_BUILDTYPES == UNIVERSITY);
        let line = super::build_progress(sim, who, &world.names, b);
        let wrapped = line.map_or(0, |p| frame.progress_wrap(&p));
        let on = |s: Span| at_bar((w.x, w.y), s);
        let mut places = queue::queue(&queued, closed, folds, wrapped > 0);
        let dead = assimilating(sim, at).is_some();
        if dead && places.is_empty() {
            places.push(queue::Queued {
                slot: 0,
                span: queue::progress_place(closed),
                number: 0,
            });
        }
        for q in places {
            // An open bar's redraw moves the progress button to its line.
            let span = match (q.slot, closed) {
                (0, false) => moved(q.span, (3, 1 + wrapped)),
                _ => q.span,
            };
            let (act, number, picture) = if dead && q.slot == 0 {
                (Act::Dead, 0, Picture::Option(OPTION_ASSIMILATING))
            } else {
                let ty = type_index(&world.names, queued[q.slot]);
                let picture = ty.map_or(Picture::None, Picture::Cut);
                (Act::Cancel(q.slot), q.number, picture)
            };
            v.push(Button {
                rect: on(span),
                act,
                number,
                picture,
                health: None,
                look: Default::default(),
            });
        }
        // A Library has none (`is(0x1b3)`, item 5618).
        let library =
            b.ty.is_some_and(|t| t as i32 + BASE_BUILDTYPES == slots::LIBRARY);
        if !library && queued.first().is_some_and(|q| *q != column::What::Disband) {
            // Set, it blinks.
            let lit = b.queue.infinite && world.graphic_tick & 8 == 0;
            v.push(Button {
                rect: on(queue::infinite(closed, wrapped)),
                act: Act::Infinite,
                number: 0,
                picture: Picture::Infinite(lit),
                health: None,
                look: Default::default(),
            });
        }
    }
    if let Some(w) = window(BarWindow::Garrison) {
        // The chain, as [`crate::input::garrisoned`] hands it to a click.
        let mut inside = b.garrison.clone();
        inside.retain(|&u| sim.units.get(u).is_some_and(|u| u.alive()));
        let of = |&u: &usize| (sim.units[u].owner, sim.units[u].type_index);
        let types: Vec<_> = inside.iter().map(of).collect();
        let by_type = input.prefs.prefs & PREF_BY_TYPE != 0;
        for g in queue::garrison(&types, (w.w, w.h), closed, by_type) {
            let k = g.units[0];
            let u = &sim.units[inside[k]];
            let whole = g.by_type && !sim.is_plane(inside[k]);
            v.push(Button {
                rect: at_bar((w.x, w.y), g.span),
                act: Act::Out(k, whole.then_some(u.type_index)),
                number: if g.by_type { g.units.len() } else { 0 },
                picture: Picture::Whole(u.type_index),
                health: (!g.by_type).then(|| (u.health.clamp(0, u.max_health), u.max_health)),
                look: selected::Look {
                    dark: !crate::input::garrison_live(who, id.who, u.owner),
                    small: g.small,
                },
            });
        }
    }
    v
}

fn moved(s: Span, (dx, dy): (i32, i32)) -> Span {
    (s.0 + dx, s.1 + dy, s.2 + dx, s.3 + dy)
}

/// **The buttons drawn**, one picture over the box that holds them and its
/// corner, clear between them; under a closed bar the progress line and its
/// bar with them, which an open one's panel draws. `None` for no button.
pub fn compose(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Option<(Texels, (i32, i32))> {
    let buttons = laid(world, input, size);
    let frame = super::console_frame(world, input.player)?;
    let slot = frame.slot_art.as_ref()?;
    let common = &frame.caps.as_ref()?.common;
    let ages = world.runner.sim().tech.get(usize::from(input.player))?.ages;
    let tier = selected::unit_tier(ages);
    let span = |r: Rect| (r.x, r.y, r.x + r.w, r.y + r.h);
    let mut spans: Vec<Span> = buttons.iter().map(|b| span(b.rect)).collect();
    // A closed bar's line, where a queue has one.
    let progress =
        |b: &Button| matches!(b.act, Act::Cancel(0) | Act::Site(_) | Act::Cast | Act::Dead);
    let line = input.bar_closed && buttons.iter().any(progress);
    let line = line
        .then(|| super::selected_panel(world, &input.selection)?.progress)
        .flatten();
    let corner = super::bar_windows(world, input, size)
        .into_iter()
        .find(|w| w.0 == BarWindow::Selected)
        .map_or((0, 0), |w| (w.1.x, w.1.y));
    if line.is_some() {
        spans.push(moved(CLOSED_PROGRESS_BAR, corner));
        // The face stands above the rectangle, and its shadow one left.
        let (l, t, r, b) = CLOSED_PROGRESS_TEXT;
        spans.push(moved((l - 1, t - 8, r, b + 4), corner));
    }
    let bounds = |a: Span, b: Span| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3));
    let all = spans.into_iter().reduce(bounds)?;
    let o = (all.0, all.1);
    let (w, h) = ((all.2 - all.0) as usize, (all.3 - all.1) as usize);
    let mut t = Texels {
        w,
        h,
        rgba: vec![0; w * h * 4],
    };
    if let Some(p) = &line {
        frame.closed_progress(&mut t, o, corner, p);
    }
    for b in &buttons {
        let of_slot = |option: i32, ty: i32, cut: bool| {
            let of = slots::Slot {
                option,
                ty,
                disable: 0,
                grid: (-1, -1),
            };
            let button = cut.then_some((b.rect.w as usize, b.rect.h as usize));
            let (page, cell) = slot.cut(&of, button)?;
            Some((page, cell, None))
        };
        let typed = |ty: i32, cut: bool| {
            let unit = usize::try_from(ty - BASE_UNITTYPES).ok();
            if let Some(r) = unit.filter(|_| ty < BASE_BUILDTYPES) {
                if let Some((page, cell)) = slot.unit_small(r, tier).filter(|_| b.look.small) {
                    return Some((page, cell, None));
                }
                let (page, cell, clip) = slot.unit(r, tier)?;
                return Some((page, cell, cut.then_some(clip)));
            }
            of_slot(-1, ty, cut)
        };
        let (picture, plain) = match b.picture {
            Picture::Cut(ty) => (typed(ty, true), false),
            Picture::Whole(ty) => (typed(ty, false), false),
            Picture::Option(option) => (of_slot(option, -1, true), false),
            Picture::Building(r) => {
                let of = slot.building(r);
                (of.map(|(page, cell, clip)| (page, cell, Some(clip))), false)
            }
            Picture::Infinite(on) => (Some((common, INFINITE_TEX[usize::from(on)], None)), true),
            Picture::None => (None, false),
        };
        selected::object_button_as(
            b.look,
            &mut t,
            o,
            span(b.rect),
            picture.map(|p| (p.0, p.1)),
            picture.and_then(|p| p.2),
            slot.overlay(b.look.dark).filter(|_| !plain),
            b.health,
            None,
        );
        if let (Some(m), true) = (&slot.market, b.number > 0) {
            let line = b.number.to_string();
            let high = m.digits[0].3 as i32;
            let mut x = b.rect.x + b.rect.w - 2 - m.width(&line);
            for c in line.chars() {
                let d = m.digits[super::caps::char_to_index(c) % 10];
                let y = b.rect.y + b.rect.h - 2 - high;
                let s = (x, y, x + d.2 as i32, y + d.3 as i32);
                selected::object_button(&mut t, o, s, Some((common, d)), None, None, None, None);
                x += d.2 as i32;
            }
        }
    }
    Some((t, o))
}

impl MinimapFrame {
    /// **How far the progress line pushes what stands under it**
    /// (`setup_progress_bar_and_button@00825c60`, one reading): nothing
    /// while the line, its figure taken as `XXX%`, fits its rectangle at 12
    /// or at 10; else its height wrapped at 10. An open bar's alone.
    pub(super) fn progress_wrap(&self, p: &selected::Progress) -> i32 {
        let lines = self.progress_lines(p).len();
        match &self.panel_faces {
            Some([_, plain]) if lines > 1 => lines as i32 * plain.height(),
            _ => 0,
        }
    }

    /// The line's rows: one, but where it wraps.
    pub(super) fn progress_lines(&self, p: &selected::Progress) -> Vec<String> {
        let one = || vec![p.line.clone()];
        let (Some(l), Some([_, plain])) = (&self.selected, &self.panel_faces) else {
            return one();
        };
        let wide = l.progress_text.2 - l.progress_text.0;
        let probe = p.probe();
        if plain.text_width(&probe).unwrap_or(0) <= wide {
            return one();
        }
        selected::wrap(plain, &p.line, wide)
    }

    /// A closed bar's progress line and bar, over the world.
    fn closed_progress(
        &self,
        t: &mut Texels,
        o: (i32, i32),
        corner: (i32, i32),
        p: &selected::Progress,
    ) {
        let (Some(l), Some(art), Some(face)) = (&self.selected, &self.caps, &self.progress_face)
        else {
            return;
        };
        let bar = [super::caps::Layer {
            atlas: super::caps::Atlas::Common,
            tint: super::caps::Tint::White,
            pieces: l.progress_pieces(CLOSED_PROGRESS_BAR, corner, p),
        }];
        let all = (o.0, o.1, o.0 + t.w as i32, o.1 + t.h as i32);
        if let Ok(over) = super::caps::paint_layers(all, &bar, &art.common, &self.civ) {
            let dst = t.rgba.as_chunks_mut::<4>().0;
            for (d, s) in dst.iter_mut().zip(over.rgba.as_chunks::<4>().0) {
                super::left::over(d, *s);
            }
        }
        let text = moved(CLOSED_PROGRESS_TEXT, (corner.0 - o.0, corner.1 - o.1));
        selected::write_progress(t, face, text, &p.line);
    }
}
