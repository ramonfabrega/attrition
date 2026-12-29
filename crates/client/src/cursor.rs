//! **The pointer's cursor is the original's for what it is over**
//! (`docs/PLAY.md` P22; item 5308, `docs/CLIENT_INPUT.md` §42).
//!
//! The original chooses the cursor with the right press's own dispatch:
//! `Console::on_mouse_move@007cef20` calls `Console::execute_at_cursor
//! @007c6630` with `param_1` 1, which walks the same arms as a press and
//! sets a cursor where a press would issue. With no pick pending and no
//! left drag, and the profile's `prefs & 0x400` clear (or alt held), that
//! is every move; otherwise it shows −1. **With a pick armed the number is
//! the option's own** ([`armed`], item 5732), and no press's arm is asked.
//!
//! The arms this layer answers, each by the cursor number its arm passes
//! to `Cursors::set@007d06e0` ([`rondata::cursors::shown`] turns −1 into
//! the first):
//!
//! - **the ground, and one's own unit**: no arm sets a cursor in the
//!   preview (the guard and follow arms issue only when `param_1` is 0), so
//!   the dispatch reaches `LAB_007cb347`: [`MAIN`];
//! - **ctrl's attack-move, and alt with shift up**: the preview returns at
//!   its first test, −1, for units (item 5677, §159);
//! - **an enemy, under a selection that attacks** (`COUNT_ATTACK`,
//!   `LeaderData::is_enemy`): [`ATTACK`] where a live captain may attack it
//!   ([`may_attack`], item 5675, §157), at any distance, else [`NO_ATTACK`]
//!   (`LAB_007c9dae`): at peace, on a target the fog hides and the reveal
//!   names, and for a type that takes no such target;
//! - **units with one of the air's among them** ([`air`], item 5695, §157.4):
//!   an Airbase's [`FLIGHT_HOME`] or [`FLIGHT_FULL`], then a plane's
//!   [`FLIGHT`], [`NO_ATTACK`] and [`FLIGHT_ALLY`];
//! - **buildings selected** ([`buildings`], item 5659, §151): the same two
//!   of a city, a Tower or a Fort, and [`FLIGHT`] and [`FLIGHT_ALLY`] of an
//!   Airbase with planes aboard;
//! - **a building of one's own or an ally's, under a selection with a
//!   Citizen** ([`citizen`], item 5715, §6.1): what his press does there;
//! - **a city, under a selection with a trader**
//!   ([`Input::trade_under`], item 5716, §157.4): [`TRADE`] or [`NO_TRADE`];
//! - **a selection that cannot attack, none, or another slot's**: −1.
//!
//! What it is over is [`crate::input::View::target`]'s look, the press's.
//! The image is the install's: [`rondata::cursors::read`].

use crate::input::{Hit, Input, View};

/// The number every "nothing here" arm passes: the first cursor
/// (`LAB_007cb347`).
pub const MAIN: i32 = -1;
/// An enemy a captain may attack, or a building reaches (`LAB_007c71b0`).
pub const ATTACK: i32 = 0xe;
/// An enemy none may attack or reaches (`LAB_007c9dae`).
pub const NO_ATTACK: i32 = 0x1b;
/// An enemy a plane inside a selected Airbase reaches, or any enemy under a
/// selected plane.
pub const FLIGHT: i32 = 0xa;
/// Another Airbase or a silo of one's own with room, under the same selection;
/// under a selected plane, an Airbase it may land at.
pub const FLIGHT_HOME: i32 = 0xb;
/// An ally's object, or one's own, under the same selection.
pub const FLIGHT_ALLY: i32 = 0x1e;
/// An Airbase or a silo no plane may move to, under the same selection: one's
/// own and full, or an ally's.
pub const FLIGHT_FULL: i32 = 0x2b;
/// While DISEMBARK's pick is armed (`Options::do_disembark@0071c280`).
/// TRANSFER's is [`FLIGHT_HOME`]'s, an airstrike's [`FLIGHT`]'s, Repair's
/// [`REPAIR`]'s and a site's [`BUILD`]'s.
pub const DISEMBARK: i32 = 0x1d;
/// While Move's, Attack's, Patrol's, the attack on the ground's, the gather
/// point's and the ping's picks are armed (item 5732, §42).
pub const MOVE_PICK: i32 = 0x28;
pub const ATTACK_PICK: i32 = 0x23;
pub const PATROL_PICK: i32 = 8;
pub const GROUND_PICK: i32 = 5;
pub const GATHER_PICK: i32 = 1;
pub const PING_PICK: i32 = 6;
/// While the garrison's is, and over what would refuse it.
pub const GARRISON_PICK: (i32, i32) = (7, 0x36);

/// An enemy a loaded silo's missile reaches, `(a Nuclear Missile inside, none)`.
pub const LAUNCH: (i32, i32) = (0x2a, 0x3d);
/// An enemy nothing inside reaches, or one at peace, under the same.
pub const NO_LAUNCH: (i32, i32) = (0x3f, 0x3e);

/// The cursor number the preview passes for the pointer at `(px, py)`,
/// with `input`'s selection and keys.
///
/// Ours, not the original's: in a scene built by hand, with no walk behind
/// it, a member that attacks may attack.
pub fn chosen(input: &Input, view: &View, px: i32, py: i32) -> i32 {
    // The arm sets it, and `on_mouse_move@007cef20` asks the dispatch only
    // with no pick armed (:169), so it stands with the pick, a ping's over
    // no selection too (run, item 5732).
    if let Some(n) = armed(input, view, px, py) {
        return n;
    }
    // Another slot's selection shows −1 whatever it is (run, §151.1).
    if input.selection.is_empty() || input.foreign() {
        return MAIN;
    }
    if input.building {
        return buildings(input, view, px, py);
    }
    // `:372` to `:373`, ahead of every arm; the press under alt goes on.
    let (keys, alt_off) = (input.mods, input.prefs.prefs & 0x400 != 0);
    if keys.ctrl || (keys.alt && !keys.shift && !alt_off) {
        return MAIN;
    }
    let target = view.target(input.eyes(), px, py);
    if let Some(n) = resource(input, view, target, (px, py)) {
        return n;
    }
    // Ahead of the air's arms, as the press's (item 5732, §6.1).
    if view.study(&input.selection, target).is_some() && input.can_activate(view.sim) {
        return STUDY.1;
    }
    if let Some(n) = air(input, view, target, (px, py)) {
        return n;
    }
    if let Some(n) = citizen(input, view, target) {
        return n;
    }
    if let Some((_, no)) = input.trade_under(view, target, (px, py)) {
        return if no.is_none() { TRADE } else { NO_TRADE };
    }
    match target {
        Some(Hit::Enemy { id, .. } | Hit::Peace { id, .. }) if view.attacks(&input.selection) => {
            may_attack(input, view, id)
        }
        _ => MAIN,
    }
}

/// **The armed pick's own pointer** (item 5732, `docs/CLIENT_INPUT.md` §42),
/// `None` with none armed: the number its arm gives `Cursors::set` in
/// `Options::exec@0072c4b0`, whatever it is over. Attack's is [`FLIGHT`] for
/// Aircraft Carriers alone (`do_move_to@0071d260`; run). The garrison's alone
/// looks (`on_mouse_move@007cef20` :206 to :334).
///
/// Of the crafts four have a number of their own, the Spy's three and
/// Sabotage; the rest show 4 (`do_spell@0071d7a0`: Sniper by name, Paradrop
/// for its row's `from`, −1; read, but for the Sniper's).
fn armed(input: &Input, view: &View, px: i32, py: i32) -> Option<i32> {
    use crate::input as i;
    if let Some(craft) = input.casting {
        return Some(match craft {
            0x275 => 0x1f,
            0x277 => 0x21,
            0x27f => 0x3b,
            0x280 => 0xc,
            _ => 4,
        });
    }
    if input.placing.is_some() {
        return Some(BUILD);
    }
    if input.garrisoning {
        let refuses = i::garrison_refuses(view, input, (px, py));
        return Some(if refuses {
            GARRISON_PICK.1
        } else {
            GARRISON_PICK.0
        });
    }
    let carrier = |m: &sim::observe::ObjId| {
        let of = view.scene.units.iter().find(|u| u.id == *m);
        of.is_some_and(|u| u.type_index == i::CARRIER)
    };
    Some(match input.picking? {
        i::OPTION_REPAIR => REPAIR,
        i::OPTION_PATROL => PATROL_PICK,
        i::OPTION_MOVE_TO => MOVE_PICK,
        i::OPTION_ATTACK_TO if input.selection.iter().all(carrier) => FLIGHT,
        i::OPTION_ATTACK_TO if view.sim.is_some_and(|s| input.flies_attack(s)) => FLIGHT,
        i::OPTION_ATTACK_TO => ATTACK_PICK,
        i::OPTION_ATTACK_GROUND => GROUND_PICK,
        i::OPTION_AIRSTRIKE => FLIGHT,
        i::OPTION_TRANSFER => FLIGHT_HOME,
        i::OPTION_DISEMBARK => DISEMBARK,
        i::OPTION_PING => PING_PICK,
        crate::frame::slots::OPTION_GATHER => GATHER_PICK,
        _ => MAIN,
    })
}

/// **The air's two arms over units** (`execute_at_cursor@007c6630` :1412 to
/// :1617; item 5695, `docs/CLIENT_INPUT.md` §157.4), the press's own: an
/// Airbase the first member lands at, [`FLIGHT_HOME`], or any other finished
/// one or silo, [`FLIGHT_FULL`]; then, with a plane anywhere in the selection,
/// [`FLIGHT`] over an enemy, [`NO_ATTACK`] over one at peace, [`FLIGHT_ALLY`]
/// over an ally's or one's own, and −1 over the ground.
fn air(input: &Input, view: &View, target: Option<Hit>, (px, py): (i32, i32)) -> Option<i32> {
    let (sim, who) = (view.sim?, input.player);
    if let Some((_, lands)) = input.hangar_under(view, target, (px, py)) {
        return Some(if lands { FLIGHT_HOME } else { FLIGHT_FULL });
    }
    if !input.flies(view, target) {
        return None;
    }
    let all = crate::input::UNITS_AND_BUILDINGS;
    Some(match input.find_target(view, px, py, all, |_| true) {
        Some(t) if sim.is_ally(who, t.who) => FLIGHT_ALLY,
        Some(t) if sim.is_enemy(who, t.who) => FLIGHT,
        Some(_) => NO_ATTACK,
        None => MAIN,
    })
}

/// **The enemy arm of a unit selection** (`execute_at_cursor@007c6630`
/// :2688 to :2708, `GroupData::valid_target@00708570`; item 5675,
/// `docs/CLIENT_INPUT.md` §157), run on the original: [`ATTACK`] where any
/// live captain of the selection may attack the target
/// ([`sim::Sim::valid_target_const`]: war, live, seen, the domains), from
/// any distance, else [`NO_ATTACK`]. Reads only. A scene with no walk
/// answers [`ATTACK`] (ours).
fn may_attack(input: &Input, view: &View, target: sim::observe::ObjId) -> i32 {
    use sim::combat::Obj;
    let Some(sim) = view.sim else {
        return ATTACK;
    };
    let named = (sim.unit_by_o(target.who, target.o).map(Obj::Unit))
        .or_else(|| sim.building_by_o(target.who, target.o).map(Obj::Building));
    let any = named.is_some_and(|t| {
        input.selection.iter().any(|m| {
            sim.unit_by_o(m.who, m.o)
                .is_some_and(|u| sim.units[u].captain && sim.valid_target_const(Obj::Unit(u), t))
        })
    });
    if any { ATTACK } else { NO_ATTACK }
}

/// **The cursor of a building selection** (item 5659,
/// `docs/CLIENT_INPUT.md` §151 and §160), run on the original: no key
/// changes it, and nothing asks whether the target is seen past the search.
///
/// - An Airbase or a Missile Silo: −1 with nobody inside any of them, a Tower
///   beside it or not.
/// - A silo among them, anybody inside: [`LAUNCH`] on an enemy reached,
///   [`NO_LAUNCH`] on one that is not and on one at peace, by whether a
///   Nuclear Missile is inside; on the rest an Airbase's, or −1 without one.
/// - An Airbase without a silo:
///   [`FLIGHT`] on an enemy a plane inside reaches, [`NO_ATTACK`] on one
///   none does and on one at peace, [`FLIGHT_ALLY`] on an ally's object and
///   on one's own, but on another Airbase or a silo [`FLIGHT_HOME`] with
///   room, [`FLIGHT_FULL`] without or an ally's (item 5678, §160).
/// - A selection that attacks: an enemy by [`reach`], [`NO_ATTACK`] on one
///   at peace, −1 on an ally's.
fn buildings(input: &Input, view: &View, px: i32, py: i32) -> i32 {
    let Some(sim) = view.sim else {
        return MAIN;
    };
    let (selection, eyes) = (&input.selection, input.eyes());
    let holds = |ty| crate::input::holds_type(view.scene, selection, ty);
    let silo = holds(crate::input::MISSILE_SILO);
    let airbase = holds(sim::ids::ty::AIRBASE as i32);
    if airbase || silo {
        let held = sim.airbases_held(selection);
        if held.is_empty() {
            return MAIN;
        }
        return match view.no_ally(eyes, px, py) {
            Some((id, war)) => {
                let (nuke, other) = match (war && sim.planes_reach(&held, id), silo) {
                    (true, true) => LAUNCH,
                    (false, true) => NO_LAUNCH,
                    (true, false) => return FLIGHT,
                    (false, false) => return NO_ATTACK,
                };
                if sim.nuke_inside(&held) { nuke } else { other }
            }
            None if !airbase => MAIN,
            None => match view.ally_under(eyes, px, py) {
                Some(id) if input.flies_home(sim, id) => FLIGHT_HOME,
                Some(id) if !selection.contains(&id) && sim.hangar_room(id).is_some() => {
                    FLIGHT_FULL
                }
                Some(_) => FLIGHT_ALLY,
                None => MAIN,
            },
        };
    }
    match view.no_ally(eyes, px, py) {
        Some(found) if view.building_attacks(selection) => match found {
            (id, true) => reach(input, view, id),
            _ => NO_ATTACK,
        },
        _ => MAIN,
    }
}

/// **The enemy arm's loop** (`execute_at_cursor`, `0x7c7120` to
/// `0x7c71aa`; item 5312, `docs/CLIENT_INPUT.md` §48), a **building**
/// selection's alone (units ask [`may_attack`]): every member of the
/// group, each one whose slot is live and whose own `attack` is
/// nonzero asked `ObjectData::is_in_range` of the target from where it
/// stands; any yes is [`ATTACK`], none [`NO_ATTACK`]. The question is the
/// walk's own ([`sim::Sim::reaches`]); a scene with no walk answers
/// [`ATTACK`] (ours).
fn reach(input: &Input, view: &View, target: sim::observe::ObjId) -> i32 {
    let Some(sim) = view.sim else {
        return ATTACK;
    };
    if input.selection.iter().any(|&m| sim.reaches(m, target)) {
        ATTACK
    } else {
        NO_ATTACK
    }
}

/// The gatherers' arms' cursors, `(room, none)` per resource: a tree's
/// (`0x13` at `0x7c7d81`, `0x2d` at `0x7c83b1`), a mountain's (`0x15` at
/// `0x7c7e1a`, `0x2e` at `0x7c85a0`), an oil cell's (`0x16` at `0x7c7edc`,
/// `0x2f` at `0x7c84ff`). The room arms' sites are shared with the
/// one's-own-building arm, which jumps to them.
pub const TREE: (i32, i32) = (0x13, 0x2d);
pub const MINE: (i32, i32) = (0x15, 0x2e);
pub const OIL: (i32, i32) = (0x16, 0x2f);

/// **The gatherers' terrain arm** (`execute_at_cursor:LAB_007c81af`, items
/// 5310 and 5668, `docs/CLIENT_INPUT.md` §44 and §155): the ground and the
/// camp a press there asks for ([`View::gatherers_ground`]), and the arm's
/// first cursor where that camp has room, else its second. Ours: over oil
/// the fallback past the well, any building of one's own within a tile, is
/// the Oil Platform, which that distance finds a tile round its anchor.
fn resource(input: &Input, view: &View, target: Option<Hit>, at: (i32, i32)) -> Option<i32> {
    use sim::observe::Underfoot;
    let (on, camp) = view.gatherers_ground(&input.selection, input.player, target, at, true)?;
    let (yes, no) = match on {
        Underfoot::Tree => TREE,
        Underfoot::Mountain => MINE,
        Underfoot::Oil => OIL,
    };
    Some(if camp.is_some_and(|(_, room)| room) {
        yes
    } else {
        no
    })
}

/// One's own unfinished building, which a Citizen's press helps build.
pub const BUILD: i32 = 0x10;
/// A finished building he repairs, or is refused by the land.
pub const REPAIR: i32 = 9;
/// A city a trader's press trades with, and one it is refused (item 5716,
/// §157.4): at peace beside soldiers too, whose press then refuses it.
pub const TRADE: i32 = 0x18;
pub const NO_TRADE: i32 = 0x35;
/// A Farm with nobody at work there, and with anybody.
pub const FARM: (i32, i32) = (0x12, 0x2c);
/// A University, for a Citizen and for a Scholar, alone or beside him.
pub const STUDY: (i32, i32) = (0x30, 0x1a);

/// **A Citizen's pointer over a building of one's own or an ally's** (item
/// 5715, `docs/CLIENT_INPUT.md` §6.1), run on the original: one's own site
/// [`BUILD`]; an ally's finished one [`REPAIR`] where it is damaged, on any
/// land, and nothing else. Of one's own finished:
///
/// - a Farm, a Well and a Platform **with nobody at work there**, whatever
///   their room, and a Camp and a Mine with room, the first of their pair,
///   damaged or not;
/// - else a damaged one [`REPAIR`], a University too;
/// - else the second of the pair, [`STUDY`] over a University, and −1 over
///   the rest (the original passes 0, whose image is −1's).
///
/// With a Scholar in the selection no gather building but the University has
/// a number of its own, unless the Citizens outnumber the Scholars: then
/// theirs, and −1 over a whole University (run, item 5732). `None` where no
/// Citizen is selected ([`View::study`] is the Scholars' alone).
fn citizen(input: &Input, view: &View, target: Option<Hit>) -> Option<i32> {
    use crate::input::is_of_type;
    if !view.gathers(&input.selection) {
        return None;
    }
    let (id, damaged, room) = match target? {
        Hit::Own { active: false, .. } => return Some(BUILD),
        Hit::Own {
            id, damaged, room, ..
        } => (id, damaged, room == Some(true)),
        Hit::Ally { repair, .. } => return Some(if repair { REPAIR } else { MAIN }),
        _ => return None,
    };
    let b = view.building(id)?;
    let nobody = b.gather.is_some_and(|(n, _)| n == 0);
    let is = |ty| is_of_type(b, ty);
    let scholars = view.scholars(&input.selection);
    let theirs = scholars >= view.gatherers(&input.selection);
    // The pair, and whether its first shows.
    let work = match () {
        _ if theirs => None,
        _ if is(0x1a1) => Some((FARM, nobody)),
        _ if is(0x1a2) => Some((TREE, room)),
        _ if is(0x1a3) => Some((MINE, room)),
        _ if is(0x1a5) || is(0x1a6) => Some((OIL, nobody)),
        _ => None,
    };
    Some(match work {
        Some(((first, _), true)) => first,
        _ if damaged => REPAIR,
        Some(((_, second), false)) => second,
        None if b.university && theirs => STUDY.1,
        None if b.university && scholars == 0 => STUDY.0,
        None => MAIN,
    })
}

/// The window's pointer: the install's table, read on first use, each
/// cursor's image made once, and the number shown.
#[derive(Default)]
pub struct Pointer {
    table: Option<Vec<rondata::cursors::Cursor>>,
    made: std::collections::HashMap<usize, winit::window::CustomCursor>,
    shown: Option<usize>,
}

impl Pointer {
    /// Show cursor `n` (`Cursors::set`'s number) on `window`: the table's
    /// image at [`rondata::cursors::shown`]`(n)`, its cell and hot spot.
    /// An install without the table, or an image that does not decode,
    /// leaves the system's pointer.
    pub fn show(
        &mut self,
        el: &winit::event_loop::ActiveEventLoop,
        window: &winit::window::Window,
        install: &std::path::Path,
        n: i32,
    ) {
        let i = rondata::cursors::shown(n);
        if self.shown == Some(i) {
            return;
        }
        self.shown = Some(i);
        let table = self
            .table
            .get_or_insert_with(|| rondata::cursors::read(install).unwrap_or_default());
        let made = match self.made.entry(i) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let Some(source) = table.get(i).and_then(|c| image(install, c)) else {
                    return;
                };
                e.insert(el.create_custom_cursor(source))
            }
        };
        window.set_cursor(made.clone());
    }
}

/// A cursor's cell of its image as a custom cursor: `(x, y, xs, ys)` the
/// cell, `(hot_x, hot_y)` the hot spot.
fn image(
    install: &std::path::Path,
    c: &rondata::cursors::Cursor,
) -> Option<winit::window::CustomCursorSource> {
    let img = render::tga::decode(&std::fs::read(install.join(&c.image)).ok()?).ok()?;
    let (x, y, w, h, hx, hy) = c.cell();
    let (x, y, w, h) = (
        x.max(0) as usize,
        y.max(0) as usize,
        w.max(1) as usize,
        h.max(1) as usize,
    );
    if x + w > img.width || y + h > img.height {
        return None;
    }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let o = (row * img.width + x) * 4;
        rgba.extend_from_slice(&img.rgba[o..o + w * 4]);
    }
    let hot = |v: i32, m: usize| (v.max(0) as usize).min(m - 1) as u16;
    winit::window::CustomCursor::from_rgba(rgba, w as u16, h as u16, hot(hx, w), hot(hy, h)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::tests::{unit, view};
    use sim::observe::ObjId;
    use sim::observe::{Scene, TerrainScene};

    fn install() -> std::path::PathBuf {
        crate::driven::install_path()
    }

    /// **The pointer's cursor is the original's, K of M** (P22): over the
    /// ground, one's own unit and an enemy, with a selection that attacks
    /// and one that does not, the cursor the client shows is the one the
    /// original's arm passes. The expected side is the executable: each
    /// arm's number is read off its `push imm8` before `call
    /// Cursors::set`, never off this module's constants, and the image is
    /// the install's table's at that number, on disk.
    #[test]
    fn the_pointer_s_cursor_is_the_original_s_k_of_m() {
        let install = install();
        let exe = install.join("riseofnations.exe");
        let Some(pe) = rondata::pe::Pe::open(&exe.to_string_lossy()) else {
            eprintln!("no install: skipped");
            return;
        };
        let table = rondata::cursors::read(&install).expect("the cursor table");
        // The second route: the arm's number off its own bytes.
        let set = 0x7d06e0u32;
        let pushed = |site: u32| -> i32 {
            let b = pe.bytes_at(site, 7).expect("the site is in the image");
            assert_eq!(b[0], 0x6a, "{site:#x}: push imm8");
            assert_eq!(b[2], 0xe8, "{site:#x}: call");
            let rel = i32::from_le_bytes([b[3], b[4], b[5], b[6]]);
            assert_eq!(
                site.wrapping_add(7).wrapping_add(rel as u32),
                set,
                "{site:#x}"
            );
            i32::from(b[1] as i8)
        };
        let (ground, attack, no_attack) = (pushed(0x7cb347), pushed(0x7c71b0), pushed(0x7c9dae));
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let mut defender = unit(0, 6, 0x32, 768, 0, 0);
        defender.attacks = false;
        let scene = Scene {
            units: vec![
                unit(0, 5, 0x32, 0, 0, 0),
                defender,
                unit(1, 9, 0x32, 768 * 8, 0, 0),
            ],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let at = |x: i32| v.pixel(x, 0, 0);
        let selected = |o: &[i16]| {
            let mut input = Input::new(0);
            input.selection = o.iter().map(|&o| ObjId { who: 0, o }).collect();
            input
        };
        let ground_px = v.pixel(768 * 30, 768 * 30, 0);
        // (selection, the pointer, the original's arm)
        let cases: [(&[i16], (i32, i32), i32); 7] = [
            (&[], at(768 * 8), ground),
            (&[5], ground_px, ground),
            (&[5], at(768), ground),
            (&[5], at(768 * 8), attack),
            (&[6], at(768 * 8), ground),
            (&[6], ground_px, ground),
            (&[5, 6], at(768 * 8), attack),
        ];
        let mut held = 0;
        for (sel, (px, py), want) in cases {
            let got = chosen(&selected(sel), &v, px, py);
            let (g, w) = (rondata::cursors::shown(got), rondata::cursors::shown(want));
            assert!(
                install.join(&table[g].image).is_file(),
                "{:?}",
                table[g].image
            );
            if table[g] == table[w] {
                held += 1;
            } else {
                eprintln!(
                    "{sel:?} at {px},{py}: ours {got} ({}), theirs {want} ({})",
                    table[g].name, table[w].name
                );
            }
        }
        // NoAttack is the arm no case here reaches (`is_in_range`, not read).
        assert!(no_attack >= 0 && (no_attack as usize) < table.len());
        let count = (held, cases.len());
        println!("INPUT_CURSOR {count:?}");
        assert_eq!(count, INPUT_CURSOR);
        // And the constants agree with the bytes, so `SET_SITES` names them.
        for (n, site) in SET_SITES {
            assert_eq!(pushed(site), n, "{site:#x}");
        }
    }

    /// **The gatherers' resource cursors are the original's, K of M**
    /// (P22's resource; item 5310): a citizen selection over a tree and a
    /// mountain, with one's own camp near and with room, near and full,
    /// far, and none, and over the plain ground, and a soldier over a
    /// tree. Each expected number is the arm's `push imm8` off the
    /// executable, at the site its reading names.
    #[test]
    fn the_gatherers_resource_cursors_are_the_original_s_k_of_m() {
        use sim::cities::build::{BuildType, Ident};
        let install = install();
        let Some(pe) = rondata::pe::Pe::open(&install.join("riseofnations.exe").to_string_lossy())
        else {
            eprintln!("no install: skipped");
            return;
        };
        let pushed = |site: u32| -> i32 {
            let b = pe.bytes_at(site, 7).expect("the site is in the image");
            assert_eq!((b[0], b[2]), (0x6a, 0xe8), "{site:#x}: push imm8, call");
            let rel = i32::from_le_bytes([b[3], b[4], b[5], b[6]]);
            assert_eq!(site.wrapping_add(7).wrapping_add(rel as u32), 0x7d06e0);
            i32::from(b[1] as i8)
        };
        let (wood, wood_no) = (pushed(0x7c7d81), pushed(0x7c83b1));
        let (mine, mine_no) = (pushed(0x7c7e1a), pushed(0x7c85a0));
        let ground = pushed(0x7cb347);
        let (oil, oil_no) = (pushed(0x7c7edc), pushed(0x7c84ff));
        assert_eq!(
            (TREE, MINE, OIL),
            ((wood, wood_no), (mine, mine_no), (oil, oil_no))
        );
        let (tree, rock) = ((20usize, 20usize), (8usize, 20usize));
        // An oil cell on plain tiles (`is_oil_at`, the cell's `flags &
        // 0x800`): tile (24, 8) is cell (6, 2).
        let well = (24usize, 8usize);
        let at = |(x, y): (usize, usize)| (x as i32 * 192 + 96, y as i32 * 192 + 96);
        // (its type, where, on its chain or inside it, how many of those are
        // off the map).
        let short = |ti: i32, at: (i32, i32), n: usize, away: usize| (ti, at, n, away);
        let camp = |ti, at, n| short(ti, at, n, 0);
        let (t, r) = (at(tree), at(rock));
        let c = crate::pinned_camera();
        let mut soldier = unit(0, 6, 0x50, 0, 0, 0);
        soldier.attacks = true;
        let units = vec![unit(0, 5, 0x32, 0, 0, 0), soldier];
        let o = at(well);
        // A Platform over the oil cell, and the tile next to its anchor.
        let (rig, deck) = ((26 * 192, 10 * 192), at((well.0 + 1, well.1 + 1)));
        // (camps, selection, the pointer, the original's arm); the oil
        // cases' selection is `5 | OILED`, the leader's `type_avail(OIL)`.
        const OILED: i16 = 0x100;
        type Case = (Vec<(i32, (i32, i32), usize, usize)>, i16, (i32, i32), i32);
        let cases: Vec<Case> = vec![
            (vec![camp(0x1a5, o, 1)], 5 | OILED, o, oil),
            (vec![camp(0x1a5, o, 3)], 5 | OILED, o, oil_no),
            (vec![], 5 | OILED, o, oil_no),
            (vec![camp(0x1a5, o, 1)], 5, o, ground),
            (vec![], 5, t, wood_no),
            (vec![camp(0x1a2, (t.0 + 0x5c0, t.1), 2)], 5, t, wood),
            (vec![camp(0x1a2, (t.0 + 0x5c0, t.1), 3)], 5, t, wood_no),
            // The reach is the ring's cells and not `0x600` units (`reach.py`,
            // §155): two cells off on one axis is in it, and on both is not.
            (vec![camp(0x1a2, (t.0 + 0x700, t.1), 0)], 5, t, wood),
            (
                vec![camp(0x1a2, (t.0 + 0x600, t.1 + 0x600), 0)],
                5,
                t,
                wood_no,
            ),
            (vec![camp(0x1a3, (t.0 + 0x5c0, t.1), 0)], 5, t, wood_no),
            (vec![camp(0x1a3, (r.0, r.1 - 0x5c0), 1)], 5, r, mine),
            (vec![camp(0x1a3, (r.0, r.1 - 0x5c0), 3)], 5, r, mine_no),
            (vec![], 5, r, mine_no),
            (vec![], 5, at((14, 20)), ground),
            (vec![], 6, t, ground),
            // `room.py` and `preview.py` (item 5677, §159): three on the
            // chain of three, one or all of them off the map.
            (vec![short(0x1a2, (t.0 + 0x5c0, t.1), 3, 1)], 5, t, wood),
            (vec![short(0x1a2, (t.0 + 0x5c0, t.1), 3, 3)], 5, t, wood),
            // `platform.py` and `platring.py` (§159): a Platform's Citizens
            // are inside it, and the pointer finds it a tile from its anchor
            // and no farther, with room or not.
            (vec![camp(0x1a6, rig, 1)], 5 | OILED, deck, oil),
            (vec![camp(0x1a6, rig, 3)], 5 | OILED, deck, oil_no),
            (vec![camp(0x1a6, rig, 1)], 5 | OILED, o, oil_no),
        ];
        // The keys the run held, and whether they turn the pointer off
        // (`preview.py`: alt with no shift is −1 over every ground).
        let keys = [("", false), ("alt", true), ("shift alt", false)];
        let mut held = 0;
        for (buildings, o, (x, y), want) in &cases {
            let mut world = sim::World::new(8, 8);
            for ((x, y), mask) in [(tree, 0x30), (rock, 0x2)] {
                world.set_tile_mask(sim::Pos::new(x as i32, y as i32), mask);
            }
            let cell = sim::Cell::new(well.0 as i32 / 4, well.1 as i32 / 4);
            let mut data = world.cell_data(cell);
            data.flags |= 0x800;
            world.set_cell_data(cell, data);
            let mut s = sim::Sim::new(sim::Tuning::RON, world, 2);
            s.economy
                .holdings
                .resize_with(2, sim::economy::Holdings::default);
            s.economy.holdings[0].available[sim::world::OIL_GOOD] = o & OILED != 0;
            let citizen = s.add_unit_type(sim::UnitType {
                hits: 60,
                worker: sim::orders::Worker::Citizen,
                ..sim::UnitType::default()
            });
            for &(ti, (x, y), n, away) in buildings {
                let ident = match ti {
                    0x1a2 => Ident::Woodcutter,
                    0x1a3 => Ident::Mine,
                    0x1a6 => Ident::OilPlatform,
                    _ => Ident::OilWell,
                };
                let platform = ident == Ident::OilPlatform;
                let size = if platform { 4 } else { 2 };
                let ty = s.add_build_type(BuildType {
                    ident,
                    flags: sim::cities::build::flags::GATHERER,
                    x_size: size,
                    y_size: size,
                    ..BuildType::default()
                });
                let b = s.add_building(0, sim::Pos::new(x, y), 0);
                s.buildings[b].ty = Some(ty);
                let mut hands = Vec::new();
                for i in 0..n {
                    let mut u = sim::Unit::new(0, 20 + i as i16, sim::Pos::new(96, 96), 60);
                    u.ty = Some(citizen);
                    let u = s.add_unit(u);
                    if platform {
                        s.buildings[b].garrison.push(u);
                    } else {
                        s.add_gather_order(u, b, sim::orders::QueuePos::New, false);
                    }
                    hands.push(u);
                }
                // After the last push, which prunes the chain.
                for (i, u) in hands.into_iter().enumerate() {
                    s.units[u].on_map = !platform && i >= away;
                }
                s.buildings[b].gather_max = Some(3);
                assert_eq!(s.gather_chain(b).len(), if platform { 0 } else { n });
            }
            let scene = Scene {
                units: units.clone(),
                ..Scene::default()
            };
            let terrain = TerrainScene::default();
            let v = View {
                sim: Some(&s),
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input::new(0);
            let o = &(o & !OILED);
            input.selection = vec![ObjId { who: 0, o: *o }];
            let (px, py) = v.pixel(*x, *y, 0);
            for (name, off) in keys {
                input.mods.alt = name.contains("alt");
                input.mods.shift = name.contains("shift");
                let got = chosen(&input, &v, px, py);
                let want = if off { ground } else { *want };
                if got == want {
                    held += 1;
                } else {
                    eprintln!(
                        "{o} at {x},{y} with {buildings:x?} {name}: ours {got:#x}, theirs {want:#x}"
                    );
                }
            }
            // `prefs & 0x400` (`prefs.py`, a tree and a camp with room): alt
            // is not read under it.
            if *want == wood {
                (input.mods.alt, input.mods.shift) = (true, false);
                input.prefs.prefs |= 0x400;
                assert_eq!(chosen(&input, &v, px, py), wood, "alt under 0x400");
            }
        }
        let count = (held, cases.len() * keys.len());
        println!("INPUT_CURSOR_RESOURCE {count:?}");
        assert_eq!(count, INPUT_CURSOR_RESOURCE);
    }

    /// P22's resource count: of the cases, the cursor ours shows equals
    /// the arm's.
    const INPUT_CURSOR_RESOURCE: (usize, usize) = (60, 60);

    /// **A unit selection's cursor over an enemy, K of M** (P22's enemy;
    /// item 5312, `docs/CLIENT_INPUT.md` §48): a walk with an archer
    /// (range 5, `max_range · 0xc0 + 6` = 966), a melee soldier (`0x66`)
    /// and a citizen that does not attack, against enemies a tile, six
    /// tiles and a quarter tile away. The expected side is a run of the
    /// original (`INPUT_CURSOR_REACH`): over an enemy at war and seen,
    /// infantry, a Citizen and the two together show `0xe` at any
    /// distance (item 5675, §157).
    #[test]
    fn the_enemy_arm_s_reach_is_the_original_s_k_of_m() {
        use sim::combat::{Profile, mask};
        let install = install();
        let Some(pe) = rondata::pe::Pe::open(&install.join("riseofnations.exe").to_string_lossy())
        else {
            eprintln!("no install: skipped");
            return;
        };
        let pushed = |site: u32| -> i32 {
            let b = pe.bytes_at(site, 7).expect("the site is in the image");
            assert_eq!((b[0], b[2]), (0x6a, 0xe8), "{site:#x}: push imm8, call");
            let rel = i32::from_le_bytes([b[3], b[4], b[5], b[6]]);
            assert_eq!(site.wrapping_add(7).wrapping_add(rel as u32), 0x7d06e0);
            i32::from(b[1] as i8)
        };
        // The run's number, and the byte the arm pushes for it.
        let yes = 14;
        assert_eq!(yes, pushed(0x7c71b0));
        let mut world = sim::World::new(16, 16);
        world.fill_region(
            sim::Terrain::Land,
            sim::Cell::new(0, 0),
            sim::Cell::new(15, 15),
        );
        let mut s = sim::Sim::new(sim::Tuning::RON, world, 2);
        s.declare_war(0, 1);
        let profile = |attack, max_range, obj_masks| Profile {
            attack,
            max_range,
            obj_masks,
            recharge: 20,
            uber_size: 1,
            ammo_per_att: 1,
            block_radius: 24,
            big_radius: 48,
            target_size: 48,
            guy_radius: 24,
            combat_role: true,
            ..Profile::default()
        };
        let mut ty = |combat| {
            s.add_unit_type(sim::UnitType {
                hits: 60,
                combat,
                ..sim::UnitType::default()
            })
        };
        let archer = ty(profile(60, 5, mask::FOOT));
        let melee = ty(profile(120, 0, mask::FOOT | mask::MELEE));
        let citizen = ty(Profile::default());
        let (x, y) = (3000, 3000);
        let mut put = |who: u8, o: i16, t: usize, (px, py): (i32, i32)| {
            let mut u = sim::Unit::new(who, o, sim::Pos::new(px, py), 60);
            u.ty = Some(t);
            s.add_unit(u);
        };
        // Ours: A an archer, M a melee soldier, C a citizen by E2.
        let (a, m, c) = (0i16, 1i16, 2i16);
        put(0, a, archer, (x, y));
        put(0, m, melee, (x, y));
        put(0, c, citizen, (x + 768 * 6 - 60, y));
        // Theirs: E1 a tile east, E2 six tiles east, E3 a quarter tile south.
        let (e1, e2, e3) = (0i16, 1i16, 2i16);
        put(1, e1, melee, (x + 768, y));
        put(1, e2, melee, (x + 768 * 6, y));
        put(1, e3, melee, (x, y + 60));
        // Each target of the run's `0xe` rows is seen.
        for u in s.units.iter_mut().filter(|u| u.owner == 1) {
            u.visible |= 1;
        }
        let scene = s.observe(None);
        let terrain = TerrainScene::default();
        let cam = crate::pinned_camera();
        let v = View {
            sim: Some(&s),
            ..view(&cam, &scene, &terrain)
        };
        let pixel = |o: i16| {
            let u = scene
                .units
                .iter()
                .find(|u| u.id == ObjId { who: 1, o })
                .expect("the enemy is on the map");
            v.pixel(u.pos.x, u.pos.y, u.z)
        };
        // (selection, the enemy under the pointer, the original's arm)
        let cases: [(&[i16], i16, i32); 8] = [
            (&[a], e1, yes),
            (&[a], e2, yes),
            (&[m], e1, yes),
            (&[m], e3, yes),
            (&[m, a], e1, yes),
            (&[m, a], e2, yes),
            (&[c, m], e2, yes),
            (&[c, a], e3, yes),
        ];
        let mut parted = Vec::new();
        for (sel, e, want) in cases {
            let mut input = Input::new(0);
            input.selection = sel.iter().map(|&o| ObjId { who: 0, o }).collect();
            let (px, py) = pixel(e);
            assert_eq!(
                v.target(crate::input::Eyes::fogged(0), px, py),
                Some(Hit::Enemy {
                    id: ObjId { who: 1, o: e },
                    unit: true
                }),
                "{sel:?} at E{e}: the look"
            );
            let got = chosen(&input, &v, px, py);
            if got != want {
                eprintln!("{sel:?} at E{e}: ours {got:#x}, theirs {want:#x}");
                parted.push((sel, e, got));
            }
        }
        // A scene with no walk behind it has no reach to ask: ours, in reach.
        let bare = view(&cam, &scene, &terrain);
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: a }];
        let (px, py) = pixel(e2);
        assert_eq!(chosen(&input, &bare, px, py), ATTACK);
        // The keys (item 5677, §159): alt with no shift is −1, and shift
        // with alt is the plain pointer's.
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: a }];
        let (px, py) = pixel(e1);
        input.mods.alt = true;
        assert_eq!(chosen(&input, &v, px, py), MAIN, "alt");
        input.mods.shift = true;
        assert_eq!(chosen(&input, &v, px, py), yes, "shift alt");
        let count = (cases.len() - parted.len(), cases.len());
        println!("INPUT_CURSOR_REACH {count:?}");
        assert_eq!(count, INPUT_CURSOR_REACH);
    }

    /// P22's enemy count: of the cases, the cursor ours shows equals the
    /// original's, by the run's table (`docs/CLIENT_INPUT.md` §157) and by
    /// no reading. Item 5312 pinned (8, 8) against the **building** branch's
    /// `is_in_range` loop; it was (4, 8) against the run until item 5675.
    const INPUT_CURSOR_REACH: (usize, usize) = (8, 8);

    /// The listing's `push` before each `call Cursors::set`, the
    /// executable's own number for each arm.
    const SET_SITES: [(i32, u32); 3] =
        [(MAIN, 0x7cb347), (ATTACK, 0x7c71b0), (NO_ATTACK, 0x7c9dae)];

    /// P22's count: of the cases, the cursor ours shows equals the arm's.
    const INPUT_CURSOR: (usize, usize) = (7, 7);
}
