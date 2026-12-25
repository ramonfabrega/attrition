//! **The selected panel's frame** (item 4748; `docs/RENDERER.md` §6.18):
//! what `IFaceSelected::on_redraw@00826420` draws over the bar's right
//! window for one selected object, in `<IFACESELECTED name="main">`'s
//! rectangles, the window at `right_window`'s corner.
//!
//! In order:
//! - **`misc_border`**: `IFaceRenderManager::draw_border@0051d260` over
//!   each of the two `misc_border` rectangles, in white, with
//!   `<IFACEBORDER name="misc_border">`'s corners and edges (25 × 25 each,
//!   `TEX_CIV`). The edges' alpha is the shadow inside the frame.
//! - **The name**: `draw_name@008205a0` fills `name` with the owner's
//!   `TeamColor::get_unit` (the font's vtable `+0x58`), then lays
//!   `player_color` (`TEX_CIV` (386, 84), 126 × 46, the wings round the
//!   picture) at its rectangle under `IFACERENDERTYPE_ALPHA` in the same
//!   colour, and for a city's capital `capital_star` (`TEX_COMMON`
//!   (278, 158), 22 × 21) at its own, in the same colour as the photograph
//!   registers it.
//! - **`misc_tile`** by `tile_random`, each rectangle with the texture of
//!   its index, from the texture's first row; then **`misc`** by
//!   `add_smooth` at each rectangle's size, which is its texture's.
//!
//! - **The figures** (item 4750): `draw_stat@008214d0` for each stat of
//!   `on_redraw`'s order ([`STAT_ORDER`]) into the first free
//!   `stat_short` slot, row-major over two columns ([`fill`]). Column 0
//!   lays `stat_left` at the slot's right less its width and the icon at
//!   the slot's left; column 1 `stat_right` at the slot's left and the
//!   icon at its right less its width. The line is `write_cent_l` over the
//!   back's span, white with a black shadow ([`super::left::write_clock`]).
//!   Case 9, the craft (item 4913), takes the first row whose two
//!   `stat_short` slots are free and both of them: `stat_large` at its
//!   `stat_long` rectangle's right less its width, the icon at its left.
//!
//! - **The `object` button** (item 4754; `docs/RENDERER.md` §6.21):
//!   `update_selected@00823790` makes it `IFACEBUTTON_BUILDING` (4) for a
//!   building, and `IFaceButton::on_redraw@007fc730` draws it
//!   ([`object_button`]).
//!
//! `draw_hitpoints@00821150` writes only under the profile's `prefs & 2`,
//! which run1814b's profile does not set ([`PROFILE_PREFS_2`]).

use super::caps::{Atlas, Layer, Tint};
use super::left::{Crop, Fill, Piece, Span, block, named_tex, pairs, resolve, tags};
use crate::selection::attr;

/// **What the panel shows of one object**: its owner's colour, whether
/// it is a capital, and the figures `draw_stat` writes (item 4750).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub team: [u8; 3],
    pub capital: bool,
    pub stats: Vec<Stat>,
    /// Item 4752: `draw_build_name`'s line, and `draw_hitpoints`' `hits/full`
    /// where the object has any.
    pub title: String,
    pub hits: Option<String>,
    /// Item 4754: the `object` button's picture, and its hits left and
    /// full figure for the button's bar. Item 4890: a unit's too.
    pub picture: Option<Face>,
    pub health: Option<(i32, i32)>,
    /// Item 4981: a caster's `mana_left` and `mana` for the button's
    /// blue bar ([`object_button`]); `None` where `on_redraw` draws none.
    pub mana: Option<(i32, i32)>,
    /// Item 4908: a group's members, each its own `object` button
    /// ([`SelectedLayout::multi_buttons`]); empty for one object. With
    /// members the window draws no frame, name, figures or hit points
    /// (`on_redraw@00826420`'s arms under `multi == 0`).
    pub group: Vec<Member>,
    /// Item 4952: the `disband` button, the skull at the picture's lower
    /// right ([`SelectedLayout::disband`]). `update_selected@00823790`
    /// shows it (`flags |= 1`) for one object that `is_build` (the
    /// object's vtable `+0x20`, `SubObjectData`'s slot 32), is the
    /// console's, and `is(0x1b3)` or `is(0x1b4)`, `LIBRARY` or `MARKET`
    /// (`ObjectTypeData::is@0065f7d0`'s `is_list`).
    pub disband: bool,
    /// Item 4975: `draw_build_text@0081f0c0`'s note, wrapped into the
    /// `text` rectangle ([`SelectedLayout::text`], [`write_note`]): the
    /// console's lone-city Market with no Caravan ([`CARAVAN_NOTE`]);
    /// item 4977 its other arms, on the panel's clock.
    pub note: Option<Note>,
    /// Item 4986: `update_progress@00824d20`'s line and bar
    /// ([`Progress`]), drawn by `draw_progress@00823080` where
    /// `progress_rect` is not empty.
    pub progress: Option<Progress>,
}

/// **One member of a group's panel** (item 4908): its button's picture and
/// its bar's hits left and full figure, as [`Panel`]'s own for one object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub picture: Option<Face>,
    pub health: Option<(i32, i32)>,
    /// Item 4981: the craft's bar over the hits bar ([`object_button`]).
    pub mana: Option<(i32, i32)>,
}

/// `multi_spacing_x` and `multi_spacing_y`, which
/// `IFaceSelected::init@00826160` sets to 2 and 2 and nothing else writes.
pub const MULTI_SPACING: (i32, i32) = (2, 2);

/// **Where a group's first member button sits** in the window (item 4936,
/// `docs/RENDERER.md` §6.28). `update_selected@00823790` takes
/// `first_object_rect` from the template's surface (`GraphicWin +0x184`,
/// vtable `+0xcc`, `d3dgl`'s `SGLBuffer::get_rect`). That rectangle is
/// what `SGLBuffer::init` and `D3D11GLBuffer::init` write: (0, 0) to the
/// button's width and height. So the template's own `left="33" top="22"`
/// never enters, and each member is `Window::move`d to its cell from
/// (0, 0) of the window (`this`, saved at `0x8237a9`). Run1936's five
/// Citizens put that (0, 0) at the panel's (4, 4); what supplies the 4
/// is not read (4936a).
pub const MULTI_ORIGIN: (i32, i32) = (4, 4);

/// **The `object` button's picture** (items 4754, 4890):
/// `update_selected@00823790` gives the button `type` 4
/// (`IFACEBUTTON_BUILDING`) for a building and 3 (`IFACEBUTTON_UNIT`) for a
/// unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// A building record: its `TEX_ID`, `TEX_COL` and `TEX_ROW`.
    Building(usize),
    /// A unit record and the age's tier, `IFaceButton::on_redraw`'s
    /// `IFACEBUTTON_UNIT` arm: the type's picture for the owner and the
    /// tier ([`unit_tier`]).
    Unit(usize, usize),
}

/// **The tier a unit's picture is taken for** (item 4890):
/// `IFaceButton::on_redraw@007fc730`'s `IFACEBUTTON_UNIT` arm takes
/// `ages / 3` under five ages and 2 from five on, where the owner's leader
/// has its `+0` bit 1 set; otherwise 0. The three tiers are
/// `unit_graphics.xml`'s `AGE0`, `AGE3` and `AGE5` entries.
pub fn unit_tier(ages: i32) -> usize {
    if ages < 5 {
        (ages.max(0) / 3) as usize
    } else {
        2
    }
}

/// **The player profile's `prefs & 2`** (item 4754): `draw_hitpoints`
/// writes the `hits/full` line only when it is set, as `make_options`
/// gives a city centre's panel its four gather buttons only then. Neither
/// is on run1814b's photograph, and no held packet's profile sets it
/// (`docs/CLIENT_INPUT.md` §32.9), so the client's profile has it clear.
pub const PROFILE_PREFS_2: bool = false;

/// **One of `draw_stat`'s figures**: the stat's case (0 `armor` to 19
/// `radius`, its icon `stat_<name>` by [`STAT_ICONS`]) and its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stat {
    pub case: usize,
    pub line: String,
}

/// `on_redraw`'s stat order (its locals at `local_58`, `.rdata`
/// `00b69820` on): the cases `draw_stat` is asked for, in turn.
pub const STAT_ORDER: [usize; 20] = [
    11, 1, 2, 0, 3, 15, 12, 13, 7, 8, 9, 10, 6, 4, 5, 14, 16, 17, 18, 19,
];

/// **Each case's icon**: `draw_stat`'s texture names, `int_str_array
/// +0x16288` on, 20 bytes apart, in `internal_strings.xml`'s order.
pub const STAT_ICONS: [&str; 20] = [
    "stat_armor",
    "stat_attack",
    "stat_antiair",
    "stat_range",
    "stat_cloak",
    "stat_blowncloak",
    "stat_entrench",
    "stat_garrison",
    "stat_power",
    "stat_craft",
    "stat_supplies",
    "stat_decoy",
    "stat_airbase",
    "stat_splash",
    "stat_infiltrated",
    "stat_buildings",
    "stat_in_supply",
    "stat_out_of_supply",
    "stat_attrition",
    "stat_radius",
];

/// **Where `on_redraw` lays one figure**: a `stat_short` slot, `(row,
/// column)`, or a whole row's `stat_long` (case 9, item 4913).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Short(usize, usize),
    Long(usize),
}

/// **`on_redraw`'s slot fill**: each stat drawn, in turn, takes the first
/// free `stat_short` slot, row by row and column 0 before column 1. Case 9
/// (`craft`, item 4913) takes the first row whose two slots are both free,
/// and marks both (`on_redraw@00826420`, `local_78[r]` and `[r + 4]`).
/// Where a stat finds no place the loop ends, and no later stat is laid.
pub fn fill(stats: &[Stat]) -> Vec<(Place, &Stat)> {
    let mut taken = [[false; 2]; 4];
    let mut v = Vec::new();
    for s in stats {
        let place = if s.case == 9 {
            (0..4)
                .find(|&r| !taken[r][0] && !taken[r][1])
                .map(Place::Long)
        } else {
            (0..4)
                .flat_map(|r| (0..2).map(move |c| (r, c)))
                .find(|&(r, c)| !taken[r][c])
                .map(|(r, c)| Place::Short(r, c))
        };
        let Some(place) = place else {
            break;
        };
        match place {
            Place::Short(r, c) => taken[r][c] = true,
            Place::Long(r) => taken[r] = [true; 2],
        }
        v.push((place, s));
    }
    v
}

/// **The panel's layout**, in the window's own coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedLayout {
    /// `misc_border`'s corners 0..3 and edges 0..3 (top, right, bottom,
    /// left), `TEX_CIV`.
    pub corner: [Crop; 4],
    pub edge: [Crop; 4],
    /// The two `misc_border` rectangles.
    pub borders: Vec<Span>,
    /// `name`, which the owner's colour fills.
    pub name: Span,
    /// `player_color`'s rectangle and crop (`TEX_CIV`).
    pub player_color: (Span, Crop),
    /// `capital_star`'s rectangle and crop (`TEX_COMMON`).
    pub capital_star: (Span, Crop),
    /// `misc_tile` and `misc`, each rectangle with its texture.
    pub tiles: Vec<Piece>,
    pub misc: Vec<Piece>,
    /// Item 4750: `stat_short`'s rectangles, column 0's four rows then
    /// column 1's; `stat_left` and `stat_right` (`TEX_CIV`); each case's
    /// icon off `TEX_COMMON`, `None` where its tag does not parse.
    pub stat_short: Vec<Span>,
    pub stat_left: Crop,
    pub stat_right: Crop,
    /// Item 4913: `stat_long`'s four rectangles (string `+0x164b8`), and
    /// `stat_large` (`+0x1642c`, `TEX_CIV`), case 9's back.
    pub stat_long: Vec<Span>,
    pub stat_large: Crop,
    pub stat_icons: [Option<Crop>; 20],
    /// Item 4752: `hitpoints`, `draw_hitpoints`' rectangle.
    pub hitpoints: Span,
    /// Item 4754: `<BUTTON name="object">`, the selected object's picture.
    pub object: Span,
    /// Item 4908: the window's width and height, its `main` rectangle's
    /// (`GraphicWin::get_width`, `get_height`).
    pub size: (i32, i32),
    /// Item 4952: `<BUTTON name="disband">` (string `+0x16224`, 101, 55,
    /// 21 × 22) and its `tex` off `TEX_COMMON` ((370, 136), 21 × 22),
    /// drawn 1:1 with no overlay: run1935's skull is the crop, 462 of 462
    /// pixels exactly.
    pub disband: (Span, Crop),
    /// Item 4975: `text` (string `+0x1374`), the rectangle
    /// `on_redraw@00826420` hands `draw_text` with no progress bar:
    /// (139, 125) to the window's right less 5, 33 high.
    pub text: Span,
    /// Item 4986: the opened window's progress rectangles,
    /// `progress_bar_text` (`int_str_array +0x16148`, (139, 26), 153 × 9)
    /// where `draw_progress@00823080` writes the line, and `progress_bar`
    /// (`+0x16170`, (139, 79), 135 × 9), the `progress_rect`
    /// `setup_progress_bar_and_button@00825c60` lays; and the bar's two
    /// textures off `TEX_COMMON`, `progress_bar0` and `progress_bar1`
    /// (`+0x16260`, `+0x16274`).
    pub progress_text: Span,
    pub progress_bar: Span,
    pub progress_tex: [Crop; 2],
}

/// **`draw_build_text@0081f0c0`'s face** (item 4975): `FontFamily::get(
/// fonts, int_str_array +0x16490, 10, 1, 1)`, the string overload, whose
/// tag is `unit_info`; `fonts.xml` gives it 14 at 1280 with no style, and
/// the 1280 list's first size-14 entry of style `""` is `georgia.ttf`.
/// Georgia's ascent and descent (1,878 and 449 of 2,048) are 12.8 and 3.1
/// pixels at 14, rounded: 13, and 16 high.
pub const NOTE_FACE: (&str, i32, i32, i32) = ("georgia.ttf", 14, 13, 16);
/// **The note's ink**: `draw_build_text` stores `0xffcfcfcf` in the
/// buffer's `text_color[0]` (`+0x90`) and black in `text_shadow[0]`
/// (`+0xcc`), with `shadow_x_off[0]` and `shadow_y_off[0]` (`+0x108`,
/// `+0x10d`) both 0 (the listing at `0x81f1c6..0x81f20d`): the shadow, if
/// the writer lays one, lies under the glyph ([`NOTE_SHADOW`]).
pub const NOTE_INK: [u8; 3] = [0xcf; 3];
/// Whether the note's black is laid under it at (0, 0) before the ink.
/// Chosen on run1947's pixels (item 4975's journal), not read.
pub const NOTE_SHADOW: bool = true;
/// `loc_str_array +0xa398`, `translated_strings.xml`'s 2094th: the
/// Market's note to the console with one city and no Caravan.
pub const CARAVAN_NOTE: &str = "To gain Wealth: build a Caravan here then build a new City.";
/// `+0xa3ac`, the string after it (item 4977): the Market's note to the
/// console with more than one city and no Caravan.
pub const CARAVANS_NOTE: &str = "Build Caravans to gain Wealth.";
/// `+0xa384`, the string before it (item 4977): the Library's note,
/// `String::parse` putting the next age's name (`TechTypeData::say_name`,
/// an age's own `NAME`) for `$AGENAME0`.
pub const AGE_NOTE: &str = "Advance to $AGENAME0 available.";

/// **The progress line's face** (item 4986): `draw_progress@00823080`
/// asks `FontFamily::get(fonts, 12, 0)`, the integer overload, `arial.ttf`
/// at 12 as [`super::left::PANEL_FACES`]' plain entry is at 10; Arial's
/// ascent and descent round to 11 and 3 at 12 pixels an em. Under
/// `small_progress_text` it asks 10, that plain entry.
pub const PROGRESS_FACE: (&str, i32, i32, i32) = ("arial.ttf", 12, 11, 14);
/// **The line's ink** (item 4986): the listing at `0x8230fd..0x823168`
/// stores `0xffcfcfcf` in the buffer's `text_color[0]` (`+0x1e4`, the
/// buffer at `+0x154`), black in `text_shadow[0]` (`+0x220`), and −1 in
/// both `shadow_x_off[0]` and `shadow_y_off[0]` (`+0x25c`, `+0x261`): the
/// shadow one pixel left of and above the glyph.
pub const PROGRESS_INK: [u8; 3] = [0xcf; 3];
pub const PROGRESS_SHADOW: (i32, i32) = (-1, -1);
/// `loc_str_array +0xa154`: `update_progress@00824d20`'s line for an
/// unfinished building, `String::parse` putting its name (`+0x10c`) for
/// `$BUILDINGNAME0`.
pub const CONSTRUCTING: &str = "Constructing $BUILDINGNAME0";
/// `loc_str_array +0xa1cc` and `+0xa1e0`: its lines for a unit that packs
/// and one that unpacks, the unit's `say_name` for `$UNITTYPE0` (item 5643).
pub const PACKING: &str = "Packing $UNITTYPE0";
pub const DEPLOYING: &str = "Deploying $UNITTYPE0";
/// `loc_str_array +0xa168`: its line for a city not yet assimilated (item
/// 5644).
pub const ASSIMILATING: &str = "Assimilating City";

/// **What `update_progress@00824d20` hands the panel** (item 4986): the
/// `progress_string` `setup_progress_bar_and_button@00825c60` makes of
/// `msg` (`msg + " " + percent + "%"`, `+0xa118` and `+0xa140`), and the
/// figure `progress_percent` as `done` over `of`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub line: String,
    pub done: i64,
    pub of: i64,
}

impl Progress {
    /// `msg`'s progress string at `done` of `of`, and at 0 of a whole of 0:
    /// a cast whose `JOB_TIME` is 0 (`825b32`-`825b40`, item 5666).
    pub fn new(msg: &str, done: i64, of: i64) -> Progress {
        let done = if of == 0 { 0 } else { done };
        let mut p = Progress {
            line: String::new(),
            done,
            of: of.max(1),
        };
        p.line = format!("{msg} {}%", p.percent());
        p
    }

    /// The line with `XXX%` for its figure, whose width chooses its face.
    pub fn probe(&self) -> String {
        let msg = self.line.rsplit_once(' ').map_or("", |(m, _)| m);
        format!("{msg} XXX%")
    }

    /// `(int)(progress_percent * 100.0)`.
    pub fn percent(&self) -> i64 {
        self.done * 100 / self.of
    }

    /// `draw_progress`' filled width of a `w`-wide bar: `(int)((float)w *
    /// progress_percent)`, held to the bar.
    pub fn filled(&self, w: i32) -> i32 {
        let f = i64::from(w) * self.done / self.of;
        i32::try_from(f.clamp(0, i64::from(w.max(0)))).unwrap_or(0)
    }
}

/// **`draw_progress@00823080`'s line** in `rect` (`progress_bar_text`,
/// item 4986): `write_multi_font_raw_l` at the rectangle's left and its
/// bottom less `text_line_height` (the font's `+0x24`; taken as the
/// face's height), in [`PROGRESS_INK`] over [`PROGRESS_SHADOW`].
pub fn write_progress(
    win: &mut crate::selection::Texels,
    face: &crate::selection::PlateFace,
    rect: Span,
    line: &str,
) {
    let at = (rect.0, rect.3 - face.height());
    super::left::write_l_ink(win, face, at, line, PROGRESS_INK, Some(PROGRESS_SHADOW));
}

/// **One of `draw_build_text`'s notes** (items 4975, 4977): its line, and
/// whether the arm raises the rectangle's top to fit it (`wrap_height`
/// before `wrap`). The lone-city Market's and the Library's raise; the
/// many-city Market's writes at the pen's top as it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub line: String,
    pub raise: bool,
}

/// **The blink** the Library's and the many-city Market's arms share:
/// each writes only while `GameAccessConst::gamec->graphic_tick & 8` is
/// clear (`0x81f9..`, `0x81fe..` of `draw_build_text@0081f0c0`).
pub fn blink_on(graphic_tick: i64) -> bool {
    graphic_tick & 8 == 0
}

/// **`Buffer::wrap`'s lines** (item 4975): `line` broken at its spaces
/// into the longest runs whose `text_width` fits `width`, each next run
/// starting past the space it broke at; a word wider than `width` stands
/// alone. `Font::find_line_break_l@0053e770`'s whole grammar (its `[`,
/// `{` and icon escapes, and the EA breaking) is not read: no note this
/// draws carries them.
pub fn wrap(face: &crate::selection::PlateFace, line: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in line.split(' ') {
        let next = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if !cur.is_empty() && face.text_width(&next).unwrap_or(i32::MAX) > width {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// **`draw_build_text`'s note written** into `win` in `rect` (item 4975):
/// where the arm raises ([`Note::raise`]), `Buffer::wrap_height` of the
/// lines at `rect`'s width, and where that passes the rectangle's height
/// the top is raised to its bottom less it; then `Buffer::wrap` lays each
/// line at the left, the pen moving down by the face's height, in
/// [`NOTE_INK`].
pub fn write_note(
    win: &mut crate::selection::Texels,
    face: &crate::selection::PlateFace,
    rect: Span,
    note: &Note,
) {
    let (x0, y0, x1, y1) = rect;
    let lines = wrap(face, &note.line, x1 - x0);
    let h = face.height() * lines.len() as i32;
    let top = if note.raise && h > y1 - y0 {
        y1 - h
    } else {
        y0
    };
    let shadow = NOTE_SHADOW.then_some((0, 0));
    for (i, l) in lines.iter().enumerate() {
        let at = (x0, top + face.height() * i as i32);
        super::left::write_l_ink(win, face, at, l, NOTE_INK, shadow);
    }
}

/// The window's size: `IFaceMain::position_windows@00809250` sizes it
/// from its `main` rectangle, 294 × 158.
fn rect_named(tags: &[&str], name: &str, parent: (i32, i32)) -> Result<Span, String> {
    tags.iter()
        .find(|t| t.starts_with("IFACERECT ") && attr(t, "name") == Some(name))
        .and_then(|t| resolve(t, parent))
        .ok_or(format!("IFACESELECTED: no rectangle {name}"))
}

fn common_tex(tags: &[&str], name: &str) -> Result<Crop, String> {
    tags.iter()
        .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
        .and_then(|t| super::caps::common_crop(t))
        .ok_or(format!("IFACESELECTED: no texture {name} off TEX_COMMON"))
}

/// **`draw_border@0051d260`** around `r` with `corner` and `side` (top,
/// right, bottom, left): the corners 1:1 at the rectangle's corners, the
/// top and bottom sides tiled between them, then the left and right sides
/// between the corners' heights, each from its first texel (item 4742's).
pub fn border(corner: [Crop; 4], side: [Crop; 4], r: Span) -> Vec<Piece> {
    let (l, t, rt, b) = r;
    let [c0, c1, c2, c3] = corner.map(|c| (c.2 as i32, c.3 as i32, c));
    let [s0, s1, s2, s3] = side;
    let one = |crop: Crop, x: i32, y: i32| Piece {
        crop,
        span: (x, y, x + crop.2 as i32, y + crop.3 as i32),
        fill: Fill::Tile,
    };
    let tile = |crop: Crop, span: Span| Piece {
        crop,
        span,
        fill: Fill::Tile,
    };
    vec![
        one(c0.2, l, t),
        one(c1.2, rt - c1.0, t),
        one(c2.2, rt - c2.0, b - c2.1),
        one(c3.2, l, b - c3.1),
        tile(s0, (l + c0.0, t, rt - c1.0, t + s0.3 as i32)),
        tile(s2, (l + c3.0, b - s2.3 as i32, rt - c2.0, b)),
        tile(s3, (l, t + c0.1, l + s3.2 as i32, b - c3.1)),
        tile(s1, (rt - s1.2 as i32, t + c1.1, rt, b - c2.1)),
    ]
}

impl SelectedLayout {
    /// The panel of `xml`'s `<IFACESELECTED name="main">`.
    pub fn parse(xml: &str) -> Result<SelectedLayout, String> {
        let sel = tags(block(
            xml,
            "<IFACESELECTED name=\"main\"",
            "</IFACESELECTED>",
        )?);
        let main = rect_named(&sel, "main", (0, 0))?;
        let parent = (main.2 - main.0, main.3 - main.1);
        let frame = tags(block(
            xml,
            "<IFACEBORDER name=\"misc_border\">",
            "</IFACEBORDER>",
        )?);
        let tex = |name: &str| named_tex(&frame, name);
        let corner = [
            tex("corner0")?,
            tex("corner1")?,
            tex("corner2")?,
            tex("corner3")?,
        ];
        let edge = [tex("edge0")?, tex("edge1")?, tex("edge2")?, tex("edge3")?];
        let borders: Vec<Span> = sel
            .iter()
            .filter(|t| t.starts_with("IFACERECT ") && attr(t, "name") == Some("misc_border"))
            .map(|t| resolve(t, parent).ok_or("misc_border: a rectangle that does not resolve"))
            .collect::<Result<_, _>>()?;
        Ok(SelectedLayout {
            corner,
            edge,
            borders,
            name: rect_named(&sel, "name", parent)?,
            player_color: (
                rect_named(&sel, "player_color", parent)?,
                named_tex(&sel, "player_color")?,
            ),
            capital_star: (
                rect_named(&sel, "capital_star", parent)?,
                common_tex(&sel, "capital_star")?,
            ),
            tiles: pairs(&sel, "misc_tile", parent, (0, 0), Fill::Tile)?,
            misc: pairs(&sel, "misc", parent, (0, 0), Fill::Tile)?,
            stat_short: sel
                .iter()
                .filter(|t| t.starts_with("IFACERECT ") && attr(t, "name") == Some("stat_short"))
                .map(|t| resolve(t, parent).ok_or("stat_short: a rectangle that does not resolve"))
                .collect::<Result<_, _>>()?,
            stat_left: named_tex(&sel, "stat_left")?,
            stat_right: named_tex(&sel, "stat_right")?,
            stat_long: sel
                .iter()
                .filter(|t| t.starts_with("IFACERECT ") && attr(t, "name") == Some("stat_long"))
                .map(|t| resolve(t, parent).ok_or("stat_long: a rectangle that does not resolve"))
                .collect::<Result<_, _>>()?,
            stat_large: named_tex(&sel, "stat_large")?,
            stat_icons: STAT_ICONS.map(|n| common_tex(&sel, n).ok()),
            hitpoints: rect_named(&sel, "hitpoints", parent)?,
            object: sel
                .iter()
                .find(|t| t.starts_with("BUTTON ") && attr(t, "name") == Some("object"))
                .and_then(|t| resolve(t, parent))
                .ok_or("IFACESELECTED: no BUTTON object")?,
            size: parent,
            disband: {
                let at = sel
                    .iter()
                    .position(|t| t.starts_with("BUTTON ") && attr(t, "name") == Some("disband"))
                    .ok_or("IFACESELECTED: no BUTTON disband")?;
                let span =
                    resolve(sel[at], parent).ok_or("disband: a rectangle that does not resolve")?;
                let crop = sel[at + 1..]
                    .iter()
                    .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some("tex"))
                    .and_then(|t| super::caps::common_crop(t))
                    .ok_or("IFACESELECTED: no disband tex off TEX_COMMON")?;
                (span, crop)
            },
            text: rect_named(&sel, "text", parent)?,
            progress_text: rect_named(&sel, "progress_bar_text", parent)?,
            progress_bar: rect_named(&sel, "progress_bar", parent)?,
            progress_tex: [
                common_tex(&sel, "progress_bar0")?,
                common_tex(&sel, "progress_bar1")?,
            ],
        })
    }

    /// **The progress bar's pieces** over `bar` at `at` (item 4986):
    /// `draw_progress@00823080` adds `progress_bar0`'s first `filled`
    /// columns over the bar's first `filled`, then `progress_bar1` from its
    /// own column `filled` to its right edge over the rest, each through
    /// `IFaceRenderManager::add_smooth` in `WHITE`. The textures are 153
    /// wide and the bar 135, so the second is squeezed.
    pub fn progress_pieces(&self, bar: Span, at: (i32, i32), p: &Progress) -> Vec<Piece> {
        let (l, t, r, b) = bar;
        let f = p.filled(r - l);
        let [c0, c1] = self.progress_tex;
        let fu = usize::try_from(f).unwrap_or(0);
        let mut v = Vec::new();
        if f > 0 {
            v.push(Piece {
                crop: (c0.0, c0.1, fu.min(c0.2), c0.3),
                span: (l, t, l + f, b),
                fill: Fill::Tile,
            });
        }
        if l + f < r && fu < c1.2 {
            v.push(Piece {
                crop: (c1.0 + fu, c1.1, c1.2 - fu, c1.3),
                span: (l + f, t, r, b),
                fill: Fill::Stretch,
            });
        }
        v.into_iter()
            .map(|p| Piece {
                span: (
                    p.span.0 + at.0,
                    p.span.1 + at.1,
                    p.span.2 + at.0,
                    p.span.3 + at.1,
                ),
                ..p
            })
            .collect()
    }

    /// **A group's buttons** (item 4908, `docs/RENDERER.md` §6.28):
    /// `IFaceSelected::update_selected@00823790`'s `multi` arm for `n`
    /// members, each rectangle in the window's own coordinates, in the
    /// selection's order.
    /// - The grid: `num_multi_x = (spacing_x + width) / (button_w +
    ///   spacing_x)`, and the same in y, the button being the template
    ///   `object` (string 1761).
    /// - Item 4936: the first cell at [`MULTI_ORIGIN`], not at `object`'s
    ///   place: `first_object_rect` is the template's surface rectangle,
    ///   whose corner is (0, 0).
    /// - Column-major: down a column of `num_multi_y`, then the next.
    /// - `text_wrap_y_offset` is 0: only a building's progress line sets it
    ///   (`setup_progress_bar_and_button@00825c60`).
    ///
    /// More members than cells is not built, and lays none: the fresh
    /// profile's `prefs & 0x20000` lays one button per type with its count,
    /// and a selection of one type subdivides the grid (`use_small_icon`).
    /// A hotkey group's name row (`group_name_rect`, `draw_group_name`) is
    /// not built either: the client's selection is never a hotkey group's.
    pub fn multi_buttons(&self, n: usize) -> Vec<Span> {
        let (sx, sy) = MULTI_SPACING;
        let (l, t, r, b) = self.object;
        let (bw, bh) = (r - l, b - t);
        let (ox, oy) = MULTI_ORIGIN;
        let nx = (sx + self.size.0) / (bw + sx);
        let ny = (sy + self.size.1) / (bh + sy);
        if nx <= 0 || ny <= 0 || n > (nx * ny) as usize {
            return Vec::new();
        }
        (0..n as i32)
            .map(|i| {
                let (col, row) = (i / ny, i % ny);
                let x = ox + col * (bw + sx);
                let y = oy + row * (bh + sy);
                (x, y, x + bw, y + bh)
            })
            .collect()
    }

    /// **The figures' places** at `at`: each stat [`fill`] places, its
    /// back's piece (`TEX_CIV`), its icon's (`TEX_COMMON`) and the span
    /// its line is centred in, and the stat. A long place (`draw_stat`'s
    /// `param_4`) takes column 0's pattern with `stat_large` over its
    /// `stat_long` rectangle.
    pub fn stat_pieces<'a>(
        &self,
        at: (i32, i32),
        stats: &'a [Stat],
    ) -> Vec<(Piece, Option<Piece>, Span, &'a Stat)> {
        let piece = |crop: Crop, x: i32, y: i32| Piece {
            crop,
            span: (
                at.0 + x,
                at.1 + y,
                at.0 + x + crop.2 as i32,
                at.1 + y + crop.3 as i32,
            ),
            fill: Fill::Tile,
        };
        fill(stats)
            .into_iter()
            .filter_map(|(place, s)| {
                let ((l, t, rt, _), c, back) = match place {
                    Place::Short(r, c) => (
                        *self.stat_short.get(c * 4 + r)?,
                        c,
                        if c == 0 {
                            self.stat_left
                        } else {
                            self.stat_right
                        },
                    ),
                    Place::Long(r) => (*self.stat_long.get(r)?, 0, self.stat_large),
                };
                let bx = if c == 0 { rt - back.2 as i32 } else { l };
                let icon = self.stat_icons[s.case].map(|i| {
                    let ix = if c == 0 { l } else { rt - i.2 as i32 };
                    piece(i, ix, t)
                });
                let b = piece(back, bx, t);
                Some((b, icon, b.span, s))
            })
            .collect()
    }

    /// **The panel's layers** at `at`, in drawing order, for an object
    /// whose owner's colour is `team` and which is a capital or not.
    pub fn layers(
        &self,
        at: (i32, i32),
        team: [u8; 3],
        capital: bool,
        stats: &[Stat],
    ) -> Vec<Layer> {
        let mv = |p: Piece| Piece {
            span: (
                p.span.0 + at.0,
                p.span.1 + at.1,
                p.span.2 + at.0,
                p.span.3 + at.1,
            ),
            ..p
        };
        let one = |(span, crop): (Span, Crop)| {
            mv(Piece {
                crop,
                span,
                fill: Fill::Tile,
            })
        };
        let white = |atlas, pieces| Layer {
            atlas,
            tint: Tint::White,
            pieces,
        };
        let frame: Vec<Piece> = self
            .borders
            .iter()
            .flat_map(|&r| border(self.corner, self.edge, r))
            .map(mv)
            .collect();
        let mut v = vec![white(Atlas::Civ, frame)];
        v.push(Layer {
            atlas: Atlas::Solid(team),
            tint: Tint::White,
            pieces: vec![mv(Piece {
                crop: (0, 0, 1, 1),
                span: self.name,
                fill: Fill::Tile,
            })],
        });
        v.push(Layer {
            atlas: Atlas::Civ,
            tint: Tint::Modulate(team),
            pieces: vec![one(self.player_color)],
        });
        if capital {
            v.push(Layer {
                atlas: Atlas::Common,
                tint: Tint::Modulate(team),
                pieces: vec![one(self.capital_star)],
            });
        }
        v.push(white(
            Atlas::Civ,
            self.tiles.iter().copied().map(mv).collect(),
        ));
        v.push(white(
            Atlas::Civ,
            self.misc.iter().copied().map(mv).collect(),
        ));
        // Item 4750: each figure's back, then its icon.
        for (back, icon, _, _) in self.stat_pieces(at, stats) {
            v.push(white(Atlas::Civ, vec![back]));
            v.extend(icon.map(|i| white(Atlas::Common, vec![i])));
        }
        v
    }
}

/// `GREEN`, `YELLOW` and `RED`, the bar's colours by
/// [`crate::selection::health_level`]: 0, 1 to 3, and the rest.
fn bar_colour(level: i32) -> [u8; 3] {
    match level {
        0 => [0, 255, 0],
        1..=3 => [255, 255, 0],
        _ => [255, 0, 0],
    }
}

/// **`clip_scale`'s cut** (`IFaceButton::on_redraw@007fc730`, item 4939):
/// what of a picture's `cell` its button of `w × h` draws. With
/// `clip_scale` set, `clip` carries the type's `tex_clip`: a cell wider
/// than the button keeps its left `w` columns (`tex_clip` below 0), its
/// middle ones (0) or its right ones (above 0), and a cell taller keeps its
/// middle `h` rows, each halving truncated. With it clear (`None`) the cell
/// is kept whole. `add_smooth` then stretches what is kept to the button
/// ([`stretched`]), so a cut to the button's size lands 1:1.
///
/// Who sets it: the arms `IFACEBUTTON_TECH` and `IFACEBUTTON_AGE` of
/// `on_redraw` (the Library's buttons), and `IFaceSelected::init@00826160`
/// on the `object` template. `IFaceButton::clear@007fbb00` clears it, and
/// `IFaceButtonPool::get_button@007fe870` clears every pooled button, so a
/// group's members (`update_selected@00823790`'s `multi` arm) draw their
/// cells whole.
pub fn clip_scale(cell: Crop, (w, h): (usize, usize), clip: Option<i32>) -> Crop {
    let (mut l, mut t, mut cw, mut ch) = cell;
    if let Some(k) = clip {
        if cw > w {
            l += match k.signum() {
                -1 => 0,
                0 => (cw - w) / 2,
                _ => cw - w,
            };
            cw = w;
        }
        if ch > h {
            t += (ch - h) / 2;
            ch = h;
        }
    }
    (l, t, cw, ch)
}

/// **The straight-alpha bilinear sample** of `crop` on `page`, stretched to
/// `w × h`, at the destination's texel `(u, v)`: texel centres, each
/// channel filtered alone, clamped inside the crop. A crop of `w × h`
/// samples its own texels.
pub(super) fn stretched(
    page: &render::tga::Image,
    crop: Crop,
    size: (usize, usize),
    at: (usize, usize),
) -> [u8; 4] {
    let (l, t, cw, ch) = crop;
    stretched_from(page, (l as isize, t as isize, cw, ch), size, at)
}

/// [`stretched`] from a crop whose corner may lie off the page (a disabled
/// button's (−1, −1) move off the page's first row or column, item 4955):
/// a texel off the page is transparent black.
pub(super) fn stretched_from(
    page: &render::tga::Image,
    crop: (isize, isize, usize, usize),
    (w, h): (usize, usize),
    (u, v): (usize, usize),
) -> [u8; 4] {
    let (l, t, cw, ch) = crop;
    let along = |d: usize, n: usize, cn: usize| {
        let s = ((d as f32 + 0.5) * cn as f32 / n as f32 - 0.5).clamp(0.0, (cn - 1) as f32);
        let i = s.floor() as usize;
        (i, (i + 1).min(cn - 1), s - i as f32)
    };
    let (x0, x1, fx) = along(u, w, cw);
    let (y0, y1, fy) = along(v, h, ch);
    let at = |x: usize, y: usize, c: usize| {
        let (x, y) = (l + x as isize, t + y as isize);
        let on = (0..page.width as isize).contains(&x) && (0..page.height as isize).contains(&y);
        if on {
            f32::from(page.rgba[(y as usize * page.width + x as usize) * 4 + c])
        } else {
            0.0
        }
    };
    std::array::from_fn(|c| {
        let top = at(x0, y0, c) * (1.0 - fx) + at(x1, y0, c) * fx;
        let bottom = at(x0, y1, c) * (1.0 - fx) + at(x1, y1, c) * fx;
        (top * (1.0 - fy) + bottom * fy).round() as u8
    })
}

/// **`IFaceButton::on_redraw@007fc730` for an `IFACEBUTTON_BUILDING`**
/// (item 4754) into `win`, whose corner is `origin`, over the button at
/// `button` on the screen:
/// - the type's picture: the `tex` cell [`clip_scale`] cuts to the button
///   under `clip` (the `object` button's, set), stretched to the button
///   (a group's members, `clip` clear, item 4939);
/// - the default overlay (`def_overlay_texs0`), stretched to the button
///   (`add_smooth` at its width and height), its colour ×`0x80`/`0xff`;
/// - the bar, while the building is seen (`BuildData::is_now_seen`): black
///   over the button less 3 at the left, right and bottom, 5 rows tall, and
///   inside it less 1 the hits left's share of its width, truncated, in
///   [`crate::selection::health_level`]'s colour;
/// - the craft's bar (item 4981), `on_redraw`'s next block for a unit: the
///   hits bar's rectangle moved up by its height less 1 (its bottom row
///   the hits bar's top, which both draw black), black, and inside it less
///   1 `mana_left / mana` of its width, truncated, in `BLUE`. `mana` is
///   `Some` only where that block passes ([`crate::frame`]'s
///   `craft_bar`); it is drawn only with the hits bar.
#[allow(clippy::too_many_arguments)]
pub fn object_button(
    win: &mut crate::selection::Texels,
    origin: (i32, i32),
    button: Span,
    picture: Option<(&render::tga::Image, Crop)>,
    clip: Option<i32>,
    overlay: Option<(&render::tga::Image, Crop)>,
    health: Option<(i32, i32)>,
    mana: Option<(i32, i32)>,
) {
    let look = Look::default();
    object_button_as(
        look, win, origin, button, picture, clip, overlay, health, mana,
    );
}

/// How a button is drawn (item 5619): `dark` disabled, its picture and its
/// overlay at half; `small` on a divided cell (`use_small_icon`), its bar
/// 1 in and 2 rows tall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub dark: bool,
    pub small: bool,
}

/// [`object_button`] with its [`Look`].
#[allow(clippy::too_many_arguments)]
pub fn object_button_as(
    look: Look,
    win: &mut crate::selection::Texels,
    origin: (i32, i32),
    button: Span,
    picture: Option<(&render::tga::Image, Crop)>,
    clip: Option<i32>,
    overlay: Option<(&render::tga::Image, Crop)>,
    health: Option<(i32, i32)>,
    mana: Option<(i32, i32)>,
) {
    let at = |c: u8, k: u32| ((u32::from(c) * k + 127) / 255) as u8;
    let (face, over) = if look.dark {
        (0x80, 0x40)
    } else {
        (0xff, 0x80)
    };
    let (bl, bt, br, bb) = button;
    let (bw, bh) = ((br - bl).max(0) as usize, (bb - bt).max(0) as usize);
    let mut put = |x: i32, y: i32, src: [u8; 4]| {
        let (u, v) = (x - origin.0, y - origin.1);
        if (0..win.w as i32).contains(&u) && (0..win.h as i32).contains(&v) {
            let j = (v as usize * win.w + u as usize) * 4;
            super::left::over(&mut win.rgba[j..j + 4], src);
        }
    };
    if let Some((page, cell)) = picture {
        let crop = clip_scale(cell, (bw, bh), clip);
        for v in 0..bh {
            for u in 0..bw {
                let [r, g, b, a] = stretched(page, crop, (bw, bh), (u, v));
                let k = |c: u8| at(c, face);
                put(bl + u as i32, bt + v as i32, [k(r), k(g), k(b), a]);
            }
        }
    }
    if let Some((page, crop)) = overlay {
        for v in 0..bh {
            for u in 0..bw {
                let [r, g, b, a] = stretched(page, crop, (bw, bh), (u, v));
                let k = |c: u8| at(c, over);
                put(bl + u as i32, bt + v as i32, [k(r), k(g), k(b), a]);
            }
        }
    }
    if let Some((left, full)) = health.filter(|&(_, f)| f > 0) {
        let (edge, tall) = if look.small { (1, 2) } else { (3, 5) };
        let (x0, x1, y1) = (bl + edge, br - edge, bb - edge);
        let y0 = y1 - tall;
        for y in y0..y1 {
            for x in x0..x1 {
                put(x, y, [0, 0, 0, 255]);
            }
        }
        let inner = x1 - x0 - 2;
        let n = inner * left.clamp(0, full) / full;
        let [r, g, b] = bar_colour(crate::selection::health_level(left, full));
        // One row at the least.
        for y in y0 + 1..(y1 - 1).max(y0 + 2) {
            for x in x0 + 1..x0 + 1 + n {
                put(x, y, [r, g, b, 255]);
            }
        }
        if let Some((left, full)) = mana.filter(|&(_, f)| f > 0) {
            // `sVar29 = 1 - (bottom - top)`, added to both edges.
            let (m0, m1) = (y0 + 1 - (y1 - y0), y0 + 1);
            for y in m0..m1 {
                for x in x0..x1 {
                    put(x, y, [0, 0, 0, 255]);
                }
            }
            let n = inner * left.clamp(0, full) / full;
            for y in m0 + 1..m1 - 1 {
                for x in x0 + 1..x0 + 1 + n {
                    put(x, y, [0, 0, 255, 255]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout as interface.xml writes it, on a cut of its own text.
    #[test]
    fn the_panel_lays_out() {
        let xml = r#"<IFACESELECTED name="main" left="0" top="0" width="294" height="161">
    <IFACERECT name="main" left="0" top="0" width="294" height="158"/>
    <IFACERECT name="name" left="0" top="0" width="292" height="14"/>
    <IFACETEX name="player_color" texture="TEX_CIV" left="386" top="84" width="126" height="46"/>
    <IFACETEX name="capital_star" texture="TEX_COMMON" left="278" top="158" width="22" height="21"/>
    <IFACERECT name="player_color" left="0" top="18" width="126" height="46"/>
    <IFACERECT name="capital_star" left="54" top="71" width="22" height="21"/>
    <IFACERECT name="misc_border" left="0" top="18" width="129" height="142"/>
    <IFACERECT name="misc_border" left="133" top="18" width="159" height="142"/>
    <IFACERECT name="misc" left="0" top="12" width="6" height="8"/>
    <IFACERECT name="misc" left="127" bottom_inverse="-1" width="8" height="-6"/>
    <IFACETEX name="misc" texture="TEX_CIV" left="10" top="17" width="6" height="8"/>
    <IFACETEX name="misc" texture="TEX_CIV" left="17" top="34" width="8" height="6"/>
    <IFACERECT name="misc_tile" left="6" top="14" width="284" height="4"/>
    <IFACETEX name="misc_tile" texture="TEX_CIV" left="51" top="0" width="103" height="4"/>
    <IFACERECT name="hitpoints" left="30" top="60" width="62" height="13"/>
    <IFACERECT name="text" left="139" top="125" height="33" right_inverse="5"/>
    <BUTTON name="object" left="33" top="22" width="60" height="35"/>
    <BUTTON name="disband" left="101" top="55" width="21" height="22">
      <IFACETEX name="tex" texture="TEX_COMMON" left="370" top="136" width="21" height="22"/>
    </BUTTON>
    <IFACERECT name="stat_short" left="1" top="94" width="63" height="17"/>
    <IFACERECT name="stat_short" left="1" top="111" width="63" height="17"/>
    <IFACERECT name="stat_short" left="1" top="128" width="63" height="17"/>
    <IFACERECT name="stat_short" left="1" top="145" width="63" height="17"/>
    <IFACERECT name="stat_short" left="65" top="94" width="63" height="17"/>
    <IFACERECT name="stat_short" left="65" top="111" width="63" height="17"/>
    <IFACERECT name="stat_short" left="65" top="128" width="63" height="17"/>
    <IFACERECT name="stat_short" left="65" top="145" width="63" height="17"/>
    <IFACETEX name="stat_left" texture="TEX_CIV" left="211" top="115" width="47" height="17"/>
    <IFACETEX name="stat_right" texture="TEX_CIV" left="211" top="97" width="47" height="17"/>
    <IFACERECT name="stat_long" left="1" top="94" width="105" height="17"/>
    <IFACERECT name="stat_long" left="1" top="111" width="105" height="17"/>
    <IFACERECT name="stat_long" left="1" top="128" width="105" height="17"/>
    <IFACERECT name="stat_long" left="1" top="145" width="105" height="17"/>
    <IFACERECT name="progress_bar" left="139" top="79" width="135" height="9"/>
    <IFACERECT name="progress_bar_text" left="139" top="26" width="153" height="9"/>
    <IFACETEX name="progress_bar0" texture="TEX_COMMON" left="308" top="236" width="153" height="9"/>
    <IFACETEX name="progress_bar1" texture="TEX_COMMON" left="308" top="246" width="153" height="9"/>
    <IFACETEX name="stat_large" texture="TEX_CIV" left="298" top="128" width="87" height="17"/>
    <IFACETEX name="stat_craft" texture="TEX_COMMON" left="478" top="42" width="20" height="20"/>
    <IFACETEX name="stat_armor" texture="TEX_COMMON" left="30" top="105" width="20" height="20"/>
    <IFACETEX name="stat_attack" texture="TEX_COMMON" left="30" top="0" width="20" height="20"/>
    <IFACETEX name="stat_splash" texture="TEX_COMMON" left="72" top="42FS" width="20" height="20"/>
  </IFACESELECTED>
  <IFACEBORDER name="misc_border">
      <IFACETEX name="corner0" texture="TEX_CIV" left="0" top="293" width="25" height="25"/>
      <IFACETEX name="corner1" texture="TEX_CIV" left="52" top="293" width="25" height="25"/>
      <IFACETEX name="corner2" texture="TEX_CIV" left="52" top="345" width="25" height="25"/>
      <IFACETEX name="corner3" texture="TEX_CIV" left="0" top="345" width="25" height="25"/>
      <IFACETEX name="edge0" texture="TEX_CIV" left="26" top="293" width="25" height="25"/>
      <IFACETEX name="edge1" texture="TEX_CIV" left="52" top="319" width="25" height="25"/>
      <IFACETEX name="edge2" texture="TEX_CIV" left="26" top="345" width="25" height="25"/>
      <IFACETEX name="edge3" texture="TEX_CIV" left="0" top="319" width="25" height="25"/>
  </IFACEBORDER>"#;
        let l = SelectedLayout::parse(xml).expect("the panel parses");
        assert_eq!(l.borders, vec![(0, 18, 129, 160), (133, 18, 292, 160)]);
        assert_eq!(l.name, (0, 0, 292, 14));
        assert_eq!(l.hitpoints, (30, 60, 92, 73));
        // Item 4975: `text`, 5 in from the window's right.
        assert_eq!(l.text, (139, 125, 289, 158));
        // Item 4986: the progress line's and bar's rectangles and textures.
        assert_eq!(l.progress_text, (139, 26, 292, 35));
        assert_eq!(l.progress_bar, (139, 79, 274, 88));
        assert_eq!(l.progress_tex, [(308, 236, 153, 9), (308, 246, 153, 9)]);
        assert_eq!(l.object, (33, 22, 93, 57));
        // Item 4952: the skull, at its own rectangle, off `TEX_COMMON`.
        assert_eq!(l.disband, ((101, 55, 122, 77), (370, 136, 21, 22)));
        // Item 4908: a group's grid, `(2 + 294) / (60 + 2)` = 4 columns of
        // `(2 + 158) / (35 + 2)` = 4, column-major. Item 4936: from
        // `MULTI_ORIGIN`, the `object` button's size alone, (33, 22) → (4, 4).
        assert_eq!(l.size, (294, 158));
        assert_eq!(
            l.multi_buttons(5),
            vec![
                (4, 4, 64, 39),
                (4, 41, 64, 76),
                (4, 78, 64, 113),
                (4, 115, 64, 150),
                (66, 4, 126, 39)
            ]
        );
        assert_eq!(l.multi_buttons(16).last(), Some(&(190, 115, 250, 150)));
        assert!(l.multi_buttons(17).is_empty(), "past the grid: not built");
        assert_eq!(l.player_color, ((0, 18, 126, 64), (386, 84, 126, 46)));
        assert_eq!(l.capital_star, ((54, 71, 76, 92), (278, 158, 22, 21)));
        // `bottom_inverse="-1"` against the window's 158 rows, six back.
        assert_eq!(l.misc[1].span, (127, 153, 135, 159));
        assert_eq!(l.tiles[0].span, (6, 14, 290, 18));
        // The corners at the rectangle's corners, the edges between.
        let b = border(l.corner, l.edge, l.borders[0]);
        assert_eq!(b[2].span, (104, 135, 129, 160));
        assert_eq!(b[4].span, (25, 18, 104, 43));
        assert_eq!(b[7].span, (104, 43, 129, 135));
        let layers = l.layers((655, 917), [255, 0, 0], true, &[]);
        assert_eq!(layers.len(), 6);
        assert_eq!(layers[1].atlas, Atlas::Solid([255, 0, 0]));
        assert_eq!(layers[1].pieces[0].span, (655, 917, 947, 931));
        assert_eq!(l.layers((0, 0), [255, 0, 0], false, &[]).len(), 5);
        // Item 4750: the icons by name; `42FS` does not parse.
        assert_eq!(l.stat_icons[0], Some((30, 105, 20, 20)));
        assert_eq!(l.stat_icons[1], Some((30, 0, 20, 20)));
        assert_eq!(l.stat_icons[13], None);
        let stat = |case: usize, line: &str| Stat {
            case,
            line: line.to_string(),
        };
        // run1814b's capital: attack, armor, range, garrison, power, radius.
        let stats = [
            stat(1, "8"),
            stat(0, "3"),
            stat(3, "10"),
            stat(7, "0/10"),
            stat(8, "0/2"),
            stat(19, "20"),
        ];
        let places: Vec<Place> = fill(&stats).iter().map(|&(p, _)| p).collect();
        use Place::Short;
        assert_eq!(
            places,
            [
                Short(0, 0),
                Short(0, 1),
                Short(1, 0),
                Short(1, 1),
                Short(2, 0),
                Short(2, 1)
            ]
        );
        let p = l.stat_pieces((655, 917), &stats);
        // Column 0: the back at the slot's right less 47, the icon at its left.
        assert_eq!(p[0].0.span, (672, 1011, 719, 1028));
        assert_eq!(p[0].0.crop, (211, 115, 47, 17));
        assert_eq!(p[0].1.map(|i| i.span), Some((656, 1011, 676, 1031)));
        // Column 1: the back at the slot's left, the icon at its right less 20.
        assert_eq!(p[1].0.span, (720, 1011, 767, 1028));
        assert_eq!(p[1].0.crop, (211, 97, 47, 17));
        assert_eq!(p[1].1.map(|i| i.span), Some((763, 1011, 783, 1031)));
        assert_eq!(p[1].2, p[1].0.span);
        // A case with no icon parsed draws its back alone.
        assert_eq!(
            l.layers((0, 0), [255, 0, 0], false, &stats).len(),
            5 + 6 + 2
        );
        // Item 4913: run1913's Scout, the armor then the craft. The armor
        // takes row 0's column 0, so the craft takes row 1 whole, and a
        // short figure after it row 0's column 1.
        assert_eq!(l.stat_long[1], (1, 111, 106, 128));
        assert_eq!(l.stat_large, (298, 128, 87, 17));
        assert_eq!(l.stat_icons[9], Some((478, 42, 20, 20)));
        let scout = [stat(0, "0"), stat(9, "500/500"), stat(13, "1")];
        let places: Vec<Place> = fill(&scout).iter().map(|&(p, _)| p).collect();
        assert_eq!(places, [Short(0, 0), Place::Long(1), Short(0, 1)]);
        let p = l.stat_pieces((655, 917), &scout);
        // The back at the long rectangle's right less 87, the icon at its
        // left, the line over the back.
        assert_eq!(p[1].0.span, (655 + 106 - 87, 1028, 761, 1045));
        assert_eq!(p[1].0.crop, (298, 128, 87, 17));
        assert_eq!(p[1].1.map(|i| i.span), Some((656, 1028, 676, 1048)));
        assert_eq!(p[1].2, p[1].0.span);
        // No row with both slots free: the loop ends there.
        let full = [
            stat(1, "1"),
            stat(0, "0"),
            stat(3, "1"),
            stat(13, "1"),
            stat(7, "0/1"),
            stat(8, "0/1"),
            stat(10, "1"),
            stat(19, "1"),
            stat(9, "5/5"),
            stat(6, "1"),
        ];
        assert_eq!(fill(&full).len(), 8);
        let one_short = &full[..7];
        let mut late = one_short.to_vec();
        late.push(stat(9, "5/5"));
        late.push(stat(6, "1"));
        let laid: Vec<Place> = fill(&late).iter().map(|&(p, _)| p).collect();
        assert_eq!(
            (laid.len(), laid.last()),
            (7, Some(&Short(3, 0))),
            "row 3 has a free slot but not two: the craft ends the loop, (3, 1) stays free"
        );
    }
}
