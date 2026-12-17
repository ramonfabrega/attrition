//! **The pointer's cursor is the original's for what it is over**
//! (`docs/PLAY.md` P22; item 5308, `docs/CLIENT_INPUT.md` §42).
//!
//! The original chooses the cursor with the right press's own dispatch:
//! `Console::on_mouse_move@007cef20` calls `Console::execute_at_cursor
//! @007c6630` with `param_1` 1, which walks the same arms as a press and
//! sets a cursor where a press would issue. With no pick pending and no
//! left drag, and the profile's `prefs & 0x400` clear (or alt held), that
//! is every move; otherwise it shows −1.
//!
//! The arms this layer answers, each by the cursor number its arm passes
//! to `Cursors::set@007d06e0` ([`rondata::cursors::shown`] turns −1 into
//! the first):
//!
//! - **the ground, and one's own unit**: no arm sets a cursor in the
//!   preview (the guard and follow arms issue only when `param_1` is 0), so
//!   the dispatch reaches `LAB_007cb347`: [`MAIN`];
//! - **ctrl's attack-move**: the preview returns at its first test, −1;
//! - **an enemy, under a selection that attacks** (`COUNT_ATTACK`,
//!   `LeaderData::is_enemy`): [`ATTACK`] when a member in its loop answers
//!   `ObjectData::is_in_range`, else NoAttack (`0x1b`, `LAB_007c9dae`);
//! - **a selection that cannot attack, or none**: −1.
//!
//! What it is over is [`crate::input::View::target`]'s look, the press's.
//! The image is the install's: [`rondata::cursors::read`].

use crate::input::{Hit, Input, View};

/// The number every "nothing here" arm passes: the first cursor
/// (`LAB_007cb347`).
pub const MAIN: i32 = -1;
/// An enemy a member can reach (`LAB_007c71b0`).
pub const ATTACK: i32 = 0xe;

/// The cursor number the preview passes for the pointer at `(px, py)`,
/// with `input`'s selection and keys.
///
/// Ours, not the original's: `is_in_range` is not read (a member that
/// attacks counts as in reach), another slot is an enemy as the press's
/// [`Hit::Enemy`] takes it, and a building selection's gather arm and the
/// gatherers' resource arms (the Gather and crossed-out cursors) are not
/// answered, so they show −1.
pub fn chosen(input: &Input, view: &View, px: i32, py: i32) -> i32 {
    if input.selection.is_empty() || input.building || input.mods.ctrl {
        return MAIN;
    }
    match view.target(input.player, px, py) {
        Some(Hit::Enemy { .. }) if view.attacks(&input.selection) => ATTACK,
        _ => MAIN,
    }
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
        std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../../game"))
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

    /// An enemy none can reach (`LAB_007c9dae`): the arm `is_in_range`
    /// chooses, which this layer does not read.
    const NO_ATTACK: i32 = 0x1b;

    /// The listing's `push` before each `call Cursors::set`, the
    /// executable's own number for each arm.
    const SET_SITES: [(i32, u32); 3] =
        [(MAIN, 0x7cb347), (ATTACK, 0x7c71b0), (NO_ATTACK, 0x7c9dae)];

    /// P22's count: of the cases, the cursor ours shows equals the arm's.
    const INPUT_CURSOR: (usize, usize) = (7, 7);
}
