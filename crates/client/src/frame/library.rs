//! **The Library's window, `IFACELIBRARY`** (item 4934; `docs/RENDERER.md`
//! §6.28). A Library selected alone draws this window where any other
//! selection draws the options grid (run1935, item 4931a). It is
//! `interface.xml`'s `IFACELIBRARY` (319 × 168): the `back` picture on
//! `TEX_LIBRARY_BACK`, a column of category buttons, and 35 buttons in
//! rows. `age` ids 0..6 are the ages; `tech0`..`tech3` ids 0..6 are the
//! epochs of each category.
//!
//! **Which button a type takes** (`IFaceLibrary::setup_buttons@00806d60`):
//! - age button `k` carries type `0x220 + min(start, 7) + k` while
//!   `start + k` is below the game's ending age;
//! - a technology `0x227..0x243` whose `WHERE` is the Library takes the
//!   button `"tech" + cat`, id its `AGE` (`TechType +0x1c8`). Its `cat`
//!   (`TypeData +0x14`) is `TechType::set_research@0066cba0`'s
//!   `3 − (t − 0x227) / 7`, so science, commerce, civic, then military.
//!
//! **Its look** (`IFaceLibrary::update_visibility@008081e0`, the arm with
//! no final technologies). Every button starts shown and drawn; a
//! technology's button starts enabled, an age's not. Then:
//! - the ages are walked in order. A held age is drawn, disabled, its bar
//!   full. The first age not held stops the walk. If it is being
//!   researched, it is drawn and disabled. Otherwise it is enabled when
//!   `type_avail` passes. In a game spanning seven ages or more it is
//!   drawn only then (`set_no_draw`). Later ages keep the start's look;
//! - each technology's button is first marked no-draw (flag 8). A held one
//!   is drawn and disabled, its bar full. One being researched is drawn and
//!   disabled. One whose prerequisites are all held is drawn and enabled.
//!   Any other keeps flag 8, enabled, and the back's own greyed picture
//!   shows through.
//!
//! A button rides the bar's slots as a [`Slot`] on the window's own grid:
//! `grid` is `(LIBRARY + column, row)`, column 1 + id, row 0 the ages and
//! 1 + cat a technology's. `disable` bit 0 is "not enabled", bit 1
//! "not drawn".

use super::left::Crop;
use super::slots::{Slot, SlotArt};
use crate::input::{OPTION_RESEARCH, Roster};
use crate::selection::attr;

/// The grid offset that marks a slot as the window's button.
pub const LIBRARY: i32 = 0x100;
/// `disable`'s bits: not enabled, not drawn, and (with `DISABLED`) being
/// researched (item 4955: a queued epoch greys its category).
pub const DISABLED: i32 = 1;
pub const NO_DRAW: i32 = 2;
pub const QUEUED: i32 = 4;

/// The first age (`Classical Age`), the first epoch, the end.
const AGES: i32 = 0x220;
const FIRST_TECH: i32 = 0x227;
const END: i32 = 0x243;

/// A category button: its row (0 `cat_age`, `1 + id` a `cat`), its
/// rectangle in the window, and its `tex` on `TEX_LIBRARY_BACK`.
pub type Category = (i32, (i32, i32, i32, i32), Crop);

/// **The window's art off `interface.xml`**: the `back` crop and each
/// button's rectangle, keyed by (row, id), in the window's coordinates.
#[derive(Clone, Debug)]
pub struct Art {
    pub back: Crop,
    pub buttons: std::collections::BTreeMap<(i32, i32), (i32, i32, i32, i32)>,
    /// `cat_age` and `cat` 0..3: each button's row (0 the ages', `1 + id`
    /// a category's), its rectangle and its own `tex` on
    /// `TEX_LIBRARY_BACK`.
    pub cats: Vec<Category>,
    /// `age_overlay0/1` and `cat_overlay0/1` on `TEX_LIBRARY_BACK`
    /// (item 4964): `setup_buttons@00806d60` writes them into each age's
    /// and each epoch's `overlay_texs`, `0` enabled and `1` disabled.
    pub overlays: [[Crop; 2]; 2],
}

impl Art {
    pub fn parse(iface: &str) -> Option<Art> {
        let body = iface
            .split("<IFACELIBRARY ")
            .nth(1)?
            .split("</IFACELIBRARY>")
            .next()?;
        let n = |t: &str, k| attr(t, k).and_then(|v| v.parse::<i32>().ok());
        let tags: Vec<&str> = body.split('<').collect();
        let back = tags
            .iter()
            .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some("back"))
            .and_then(|t| {
                let u = |k| attr(t, k).and_then(|v| v.parse::<usize>().ok());
                Some((u("left")?, u("top")?, u("width")?, u("height")?))
            })?;
        let crop = |t: &str| {
            let u = |k| attr(t, k).and_then(|v| v.parse::<usize>().ok());
            Some((u("left")?, u("top")?, u("width")?, u("height")?))
        };
        let named = |name: &str| {
            tags.iter()
                .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
                .and_then(|t| crop(t))
        };
        let overlays = [
            [named("age_overlay0")?, named("age_overlay1")?],
            [named("cat_overlay0")?, named("cat_overlay1")?],
        ];
        let mut cats = Vec::new();
        for (i, t) in tags.iter().enumerate() {
            let row = match attr(t, "name") {
                Some("cat_age") if t.starts_with("BUTTON ") => 0,
                Some("cat") if t.starts_with("BUTTON ") => 1 + n(t, "id")?,
                _ => continue,
            };
            {
                let tex = tags[i + 1..]
                    .iter()
                    .take_while(|u| !u.starts_with("/BUTTON"))
                    .find(|u| u.starts_with("IFACETEX ") && attr(u, "name") == Some("tex"))
                    .and_then(|u| crop(u))?;
                let rect = (n(t, "left")?, n(t, "top")?, n(t, "width")?, n(t, "height")?);
                cats.push((row, rect, tex));
            }
        }
        let mut buttons = std::collections::BTreeMap::new();
        for t in tags.iter().filter(|t| t.starts_with("BUTTON ")) {
            let row = match attr(t, "name")? {
                "age" => 0,
                "tech0" => 1,
                "tech1" => 2,
                "tech2" => 3,
                "tech3" => 4,
                _ => continue,
            };
            let rect = (n(t, "left")?, n(t, "top")?, n(t, "width")?, n(t, "height")?);
            buttons.insert((row, n(t, "id")?), rect);
        }
        Some(Art {
            back,
            buttons,
            cats,
            overlays,
        })
    }

    /// A slot's rectangle in the window, `None` for a slot not its own.
    pub fn rect(&self, s: &Slot) -> Option<(i32, i32, i32, i32)> {
        let col = s.grid.0 - LIBRARY;
        (col >= 1)
            .then(|| self.buttons.get(&(s.grid.1, col - 1)).copied())
            .flatten()
    }
}

/// Whether `s` is the window's button.
pub fn is_window(s: &Slot) -> bool {
    s.grid.0 >= LIBRARY
}

/// **The (row, id) a type takes in the window**, `setup_buttons`' map;
/// `None` for one it lays nowhere.
pub fn cell(sim: &sim::Sim, roster: &Roster, ti: i32) -> Option<(i32, i32)> {
    let setup = &sim.tables.setup;
    let start = setup.starting_age.min(7);
    if (AGES..FIRST_TECH).contains(&ti) {
        let k = ti - AGES - start;
        return (k >= 0 && setup.starting_age + k < setup.ending).then_some((0, k));
    }
    if !(FIRST_TECH..END).contains(&ti) {
        return None;
    }
    let tree = &sim.tables.tech_tree;
    let (_, t, _) = roster.techs.iter().find(|(x, ..)| *x == ti)?;
    if tree.types[*t].where_ != roster.library {
        return None;
    }
    Some((1 + 3 - (ti - FIRST_TECH) / 7, tree.types[*t].age))
}

fn slot(row: i32, id: i32, ty: i32, disable: i32) -> Slot {
    Slot {
        option: OPTION_RESEARCH,
        ty,
        disable,
        grid: (LIBRARY + 1 + id, row),
    }
}

/// **The window's 35 buttons for `who`**, `update_visibility`'s look,
/// in the window's order: the ages, then the epochs by type.
pub fn window(sim: &sim::Sim, roster: &Roster, who: sim::Player) -> Vec<Slot> {
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let Some(p) = sim.tech.get(usize::from(who)) else {
        return Vec::new();
    };
    let tree_id = |ti: i32| roster.techs.iter().find(|(x, ..)| *x == ti).map(|e| e.1);
    let held = |t: usize| tree.has_tech(setup, p, t);
    let start = setup.starting_age.min(7);
    let seven = setup.ending - start >= 7;
    let mut out = Vec::new();
    let mut walking = true;
    for k in 0..7 {
        let ti = AGES + start + k;
        let Some(t) = tree_id(ti).filter(|_| setup.starting_age + k < setup.ending) else {
            continue;
        };
        // A later age keeps the start's look; a held one is disabled too.
        let disable = if !walking || held(t) {
            DISABLED
        } else {
            walking = false;
            if sim.researching(who, t) {
                DISABLED | QUEUED
            } else if sim.type_avail(who, t) != 0 {
                0
            } else if seven {
                DISABLED | NO_DRAW
            } else {
                DISABLED
            }
        };
        out.push(slot(0, k, ti, disable));
    }
    for ti in FIRST_TECH..END {
        let (Some(t), Some((row, id))) = (tree_id(ti), cell(sim, roster, ti)) else {
            continue;
        };
        let disable = if held(t) {
            DISABLED
        } else if sim.researching(who, t) {
            DISABLED | QUEUED
        } else if (0..tree.num_preq(t)).all(|i| match tree.get_preq(setup, Some(p), t, i) {
            sim::tech::Preq::Of(q) => held(q),
            sim::tech::Preq::None => true,
            sim::tech::Preq::Disabled => false,
        }) {
            0
        } else {
            NO_DRAW
        };
        out.push(slot(row, id, ti, disable));
    }
    out
}

/// **Which category buttons are enabled** (item 4955), by row: 0 is
/// `cat_age`, `1 + id` a category. `update_visibility@008081e0` disables
/// all five, then:
/// - `cat_age` is enabled with the age its walk stops at, when that age is
///   not being researched and `type_avail` passes: the one age slot with
///   `disable` 0;
/// - a category is enabled by each of its epochs that is lit (`disable` 0)
///   and disabled again by each being researched ([`QUEUED`]), in type
///   order, the last one standing.
pub fn categories(slots: &[Slot]) -> [bool; 5] {
    let mut lit = [false; 5];
    for s in slots.iter().filter(|s| is_window(s)) {
        let Some(c) = usize::try_from(s.grid.1).ok().filter(|&r| r < 5) else {
            continue;
        };
        // Another's looks as its owner sees it (item 5720).
        if s.disable & !super::slots::DARK == 0 {
            lit[c] = true;
        } else if c > 0 && s.disable & QUEUED != 0 {
            lit[c] = false;
        }
    }
    lit
}

/// **The window drawn** into `win` at `origin` (the left window's
/// coordinates): the `back` picture whole, the category buttons' own
/// pictures at their corners, then each drawn button's type picture.
/// A category button (item 4955) is `IFACEBUTTON_EXPLICIT` under
/// `use_overlay`: its own `tex` stretched to the button, moved (−1, −1)
/// and at half colour when disabled ([`categories`]), then the class's
/// `def_overlay_texs0` (`1` disabled) stretched over it at `0x80/0xff`
/// (`0x40/0xff`), as a slot's.
/// `setup_buttons` makes an age's button `IFACEBUTTON_AGE` (7) and an
/// epoch's `IFACEBUTTON_TECH` (5); both arms of
/// `IFaceButton::on_redraw@007fc730` set `clip_scale`, so the type's
/// 61 × 39 cell is cut to the button ([`super::selected::clip_scale`],
/// item 4939): an epoch's 36 × 28 keeps (12, 5) on, an age's 36 × 36
/// (12, 1). A disabled button's cell is moved (−1, −1), as a slot's is,
/// and drawn at half colour ([`SlotArt::cut`]).
///
/// **The overlay is under the picture** (item 4964). Both arms set the
/// overlay flag, and `setup_buttons` gives each age `age_overlay0/1` and
/// each epoch `cat_overlay0/1`, drawn at the button's size under
/// `IFACERENDERTYPE_ALPHA` at the colour `0x80/0xff` (`0x40` disabled),
/// after the picture in call order. But `IFaceRenderManager::flush_all@0051fbe0`
/// draws by packet, one per texture: the overlay rides `TEX_LIBRARY_BACK`'s
/// with the back, and the picture's page is flushed after it. So the
/// overlay is drawn first, and an opaque picture covers it (run1935:
/// `RUN1935_OVERLAYS`). A held or queued technology's bar is not drawn
/// (4964a).
///
/// Every `TEX_LIBRARY_BACK` texel is read from `back`, the nation's
/// (item 4966, [`super::library_file`]).
pub fn draw(
    win: &mut crate::selection::Texels,
    origin: (i32, i32),
    art: &SlotArt,
    back: &render::tga::Image,
    lib: &Art,
    slots: &[Slot],
) {
    let mut put = |x: i32, y: i32, c: &[u8], k: u32| {
        if !(0..win.w as i32).contains(&x) || !(0..win.h as i32).contains(&y) {
            return;
        }
        let s = |v: u8| ((u32::from(v) * k + 127) / 255) as u8;
        let j = (y as usize * win.w + x as usize) * 4;
        super::left::over(&mut win.rgba[j..j + 4], [s(c[0]), s(c[1]), s(c[2]), c[3]]);
    };
    {
        let page = back;
        let (l, t, w, h) = lib.back;
        for v in 0..h.min(page.height.saturating_sub(t)) {
            for u in 0..w.min(page.width.saturating_sub(l)) {
                let i = ((t + v) * page.width + l + u) * 4;
                put(
                    origin.0 + u as i32,
                    origin.1 + v as i32,
                    &page.rgba[i..i + 4],
                    0xff,
                );
            }
        }
        let lit = categories(slots);
        for &(row, (bl, bt, bw, bh), (l, t, w, h)) in &lib.cats {
            let enabled = usize::try_from(row)
                .ok()
                .and_then(|r| lit.get(r))
                .copied()
                .unwrap_or(false);
            let size = (bw.max(0) as usize, bh.max(0) as usize);
            let off = isize::from(!enabled);
            let crop = (l as isize - off, t as isize - off, w, h);
            let (k, ko) = if enabled { (0xff, 0x80) } else { (0x80, 0x40) };
            let overlay = art.overlay(!enabled);
            for v in 0..size.1 {
                for u in 0..size.0 {
                    let (x, y) = (origin.0 + bl + u as i32, origin.1 + bt + v as i32);
                    let c = super::selected::stretched_from(page, crop, size, (u, v));
                    put(x, y, &c, k);
                    if let Some((frame, o)) = overlay {
                        let c = super::selected::stretched(frame, o, size, (u, v));
                        put(x, y, &c, ko);
                    }
                }
            }
        }
    }
    for s in slots
        .iter()
        .filter(|s| is_window(s) && s.disable & NO_DRAW == 0)
    {
        let Some((bl, bt, bw, bh)) = lib.rect(s) else {
            continue;
        };
        let size = (bw.max(0) as usize, bh.max(0) as usize);
        let Some((page, crop)) = art.cut(s, Some(size)) else {
            continue;
        };
        let enabled = s.disable & DISABLED == 0;
        let k = if enabled { 0xff } else { 0x80 };
        {
            let page = back;
            let (l, t, w, h) = lib.overlays[usize::from(s.grid.1 > 0)][usize::from(!enabled)];
            let ko = if enabled { 0x80 } else { 0x40 };
            for v in 0..size.1.min(h) {
                for u in 0..size.0.min(w) {
                    let (x, y) = (l + u, t + v);
                    if x < page.width && y < page.height {
                        let i = (y * page.width + x) * 4;
                        let c = &page.rgba[i..i + 4];
                        put(origin.0 + bl + u as i32, origin.1 + bt + v as i32, c, ko);
                    }
                }
            }
        }
        for v in 0..size.1 {
            for u in 0..size.0 {
                let c = super::selected::stretched(page, crop, size, (u, v));
                put(origin.0 + bl + u as i32, origin.1 + bt + v as i32, &c, k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `update_visibility`'s category walk (item 4955): an age slot with
    /// `disable` 0 lights `cat_age`; a lit epoch lights its category and a
    /// queued one after it greys it again; a held one leaves it.
    #[test]
    fn a_queued_epoch_greys_its_category() {
        let epoch = |cat: i32, k: i32| FIRST_TECH + 7 * (3 - cat) + k;
        let bar = [
            slot(0, 0, AGES, DISABLED),
            slot(0, 1, AGES + 1, 0),
            slot(1, 0, epoch(0, 0), 0),
            slot(2, 0, epoch(1, 0), 0),
            slot(2, 1, epoch(1, 1), DISABLED | QUEUED),
            slot(3, 0, epoch(2, 0), DISABLED),
            slot(4, 0, epoch(3, 0), DISABLED | QUEUED),
        ];
        assert_eq!(categories(&bar), [true, true, false, false, false]);
        let mut held = bar;
        held[1].disable = DISABLED | QUEUED;
        assert!(!categories(&held)[0], "an age being researched");
    }

    /// The window's rectangles by (row, id), the back and the categories'
    /// own pictures, off a cut of `IFACELIBRARY`'s shape.
    #[test]
    fn the_window_parses_by_row_and_id() {
        let xml = r#"<IFACELIBRARY name="main" left="0" top="0" width="319" height="168">
    <IFACETEX name="back" texture="TEX_LIBRARY_BACK" left="0" top="0" width="319" height="168"/>
    <IFACETEX name="age_overlay0" texture="TEX_LIBRARY_BACK" left="476" top="37" width="36" height="36"/>
    <IFACETEX name="age_overlay1" texture="TEX_LIBRARY_BACK" left="476" top="0" width="36" height="36"/>
    <IFACETEX name="cat_overlay0" texture="TEX_LIBRARY_BACK" left="439" top="0" width="36" height="28"/>
    <IFACETEX name="cat_overlay1" texture="TEX_LIBRARY_BACK" left="439" top="29" width="36" height="28"/>
    <BUTTON name="cat" id="1" left="4" top="73" width="34" height="28">
      <PARAMS use_overlay="1"/>
      <IFACETEX name="tex" texture="TEX_LIBRARY_BACK" left="320" top="66" width="34" height="28"/>
    </BUTTON>
    <BUTTON name="age" id="6" left="279" top="4" width="36" height="36"/>
    <BUTTON name="tech3" id="0" left="45" top="136" width="36" height="28"/>
    <BUTTON name="final_jep" id="0" left="4" top="4" width="74" height="157"/>
  </IFACELIBRARY>"#;
        let art = Art::parse(xml).expect("the window");
        assert_eq!(art.back, (0, 0, 319, 168));
        assert_eq!(
            art.overlays,
            [
                [(476, 37, 36, 36), (476, 0, 36, 36)],
                [(439, 0, 36, 28), (439, 29, 36, 28)]
            ]
        );
        assert_eq!(art.cats, vec![(2, (4, 73, 34, 28), (320, 66, 34, 28))]);
        assert_eq!(art.buttons.len(), 2);
        let s = |row, id| slot(row, id, 0x227, 0);
        assert_eq!(art.rect(&s(0, 6)), Some((279, 4, 36, 36)));
        assert_eq!(art.rect(&s(4, 0)), Some((45, 136, 36, 28)));
        assert_eq!(art.rect(&s(1, 0)), None);
        assert!(is_window(&s(0, 0)));
    }
}
