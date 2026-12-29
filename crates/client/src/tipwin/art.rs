//! **The tips' window in its art** (item 5765, `docs/CLIENT_INPUT.md`
//! §162.5): the ground, the title, the text's border, the three buttons and
//! the check, each piece where the original drew it
//! (`pass-1244/runner-6/tipdraw.py`, `../tips_draw_run1629.tsv`), and the
//! bar of a tip taller than its box, a reading. The crops and the pages are
//! the install's `Data/interface.xml`'s.
use super::{Laid, Spot, TipWin};
use crate::frame::left::{
    self, CLOCK_FACE, Crop, Fill, Piece, Span, block, over, write_cent, write_l_ink,
};
use crate::frame::load_page;
use crate::hud::Rect;
use crate::selection::{PlateFace, SCROLL_PAD, Texels, attr};
use render::tga::Image;
use std::path::Path;

/// The title's: `FontFamily::get(24, -1)`, which no list has, so the
/// nearest under it (one reading).
const TITLE_FACE: (&str, i32, i32, i32) = ("georgiab.ttf", 22, 20, 25);
/// How far the check's words stand from its left.
const CHECK_WORDS: i32 = 30;
/// How far a held button's words are moved, right and down.
const HELD: i32 = 2;

/// The pages and what is cut from each.
#[derive(Clone, Debug)]
pub(super) struct Art {
    /// `TEX_CIV` where the player's nation has none.
    civ: Image,
    diplo: Image,
    /// `TEX_WRAPPER_0` and `_1`.
    wrapper: [Image; 2],
    /// `IFaceRenderManager::scroll_tex`, row by row.
    scroll: Vec<Crop>,
    /// `text_border`'s corners from the top left round, and its edges from
    /// the top: **the right side is `edge1` and the left `edge3`**, by the
    /// digit of the name (`IFaceBorder::get@0051ff80`, read), which on this
    /// page are each other's.
    corners: Vec<Crop>,
    edges: Vec<Crop>,
    /// Left, middle and right of a button as it stands, under the pointer
    /// and held.
    normal: Vec<Crop>,
    lit: Vec<Crop>,
    down: Vec<Crop>,
    check_off: Crop,
    check_on: Crop,
    /// The bar's ground and its thumb, top to bottom, and its arrows.
    back: Vec<Crop>,
    thumb: Vec<Crop>,
    arrows: [Crop; 2],
    title: PlateFace,
    label: PlateFace,
}

impl Art {
    pub(super) fn load(root: &Path, xml: &str) -> Result<Art, String> {
        let window = left::tags(block(xml, "<IFACETIPWIN ", "</IFACETIPWIN>")?);
        let manager = left::tags(block(xml, "<IFACERENDERMANAGER>", "</IFACERENDERMANAGER>")?);
        let bar = left::tags(block(xml, "<SCROLLCLASS>", "</SCROLLCLASS>")?);
        let numbered = |name: &str, n: usize| -> Result<Vec<Crop>, String> {
            (0..n)
                .map(|i| Ok(crops(&window, &format!("{name}{i}"), 1)?[0]))
                .collect()
        };
        let face = |(file, ppem, ascent, height): (&str, i32, i32, i32)| {
            PlateFace::load_face(root, file, ppem, ascent, height)
        };
        Ok(Art {
            civ: load_page(root, xml, "TEX_CIV")?,
            diplo: load_page(root, xml, "TEX_DIPLO")?,
            wrapper: [
                load_page(root, xml, "TEX_WRAPPER_0")?,
                load_page(root, xml, "TEX_WRAPPER_1")?,
            ],
            scroll: crops(&manager, "scroll", 9)?,
            corners: numbered("corner", 4)?,
            edges: numbered("edge", 4)?,
            normal: numbered("butnormal", 3)?,
            lit: numbered("buthighlight", 3)?,
            down: numbered("butdown", 3)?,
            check_off: crops(&window, "check_off", 1)?[0],
            check_on: crops(&window, "check_on", 1)?[0],
            back: crops(&bar, "back_vert", 3)?,
            thumb: crops(&bar, "slider_vert", 3)?,
            arrows: [
                crops(&bar, "button_up", 1)?[0],
                crops(&bar, "button_down", 1)?[0],
            ],
            title: face(TITLE_FACE)?,
            label: face(CLOCK_FACE)?,
        })
    }
}

/// The `n` `IFACETEX`s of `name`, in the file's order.
fn crops(tags: &[&str], name: &str, n: usize) -> Result<Vec<Crop>, String> {
    let all: Vec<Crop> = tags
        .iter()
        .filter(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
        .filter_map(|t| {
            let at = |k| attr(t, k).and_then(|v| v.parse::<usize>().ok());
            Some((at("left")?, at("top")?, at("width")?, at("height")?))
        })
        .collect();
    if all.len() != n {
        return Err(format!("interface.xml: {} of the {n} of {name}", all.len()));
    }
    Ok(all)
}

/// A crop at its own size with its corner at `(x, y)`.
fn whole(crop: Crop, (x, y): (i32, i32)) -> Piece {
    tiled(crop, (x, y, x + crop.2 as i32, y + crop.3 as i32))
}

fn tiled(crop: Crop, span: Span) -> Piece {
    let fill = Fill::Tile;
    Piece { crop, span, fill }
}

/// `r` in the image, whose corner is the window's less the pads.
fn moved(r: Rect) -> Rect {
    Rect {
        x: r.x + SCROLL_PAD.0,
        y: r.y + SCROLL_PAD.1,
        ..r
    }
}

fn span(r: Rect) -> Span {
    (r.x, r.y, r.x + r.w, r.y + r.h)
}

/// **`IFaceRenderManager::draw_scroll`**: the nine pieces over the window
/// `w × h` and its pads, each tiled from its first texel.
fn ground(scroll: &[Crop], (w, h): (i32, i32)) -> Vec<Piece> {
    let (left, top, right, bottom) = SCROLL_PAD;
    let (cw, ch) = (scroll[0].2 as i32, scroll[0].3 as i32);
    let (all_w, all_h) = (w + left + right, h + top + bottom);
    let xs = [0, cw, all_w - scroll[2].2 as i32, all_w];
    let ys = [0, ch, all_h - scroll[6].3 as i32, all_h];
    let at = |i: usize| (xs[i % 3], ys[i / 3], xs[i % 3 + 1], ys[i / 3 + 1]);
    let all = scroll.iter().enumerate();
    all.map(|(i, &crop)| tiled(crop, at(i))).collect()
}

/// **`IFaceRenderManager::draw_border`** in `(x0, y0, x1, y1)`.
fn border(art: &Art, (x0, y0, x1, y1): Span) -> Vec<Piece> {
    let [c, e] = [&art.corners, &art.edges];
    let wide = |c: Crop| c.2 as i32;
    let high = |c: Crop| c.3 as i32;
    let (l, r) = (x0 + wide(c[0]), x1 - wide(c[1]));
    let (t, b) = (y0 + high(c[0]), y1 - high(c[3]));
    vec![
        whole(c[0], (x0, y0)),
        whole(c[1], (r, y0)),
        whole(c[2], (r, b)),
        whole(c[3], (x0, b)),
        tiled(e[0], (l, y0, r, y0 + high(e[0]))),
        tiled(e[2], (l, y1 - high(e[2]), r, y1)),
        tiled(e[3], (x0, t, x0 + wide(e[3]), b)),
        tiled(e[1], (x1 - wide(e[1]), t, x1, b)),
    ]
}

/// **`IFaceRenderManager::draw_expander`** on a button `r`: its two ends,
/// and the middle repeated between them and cut at the right one; the
/// crop's 32 rows on the button's own.
fn expander(three: &[Crop], r: Rect) -> Vec<Piece> {
    let fill = Fill::Stretch;
    let (x0, y0, x1, y1) = span(r);
    let end = x1 - three[2].2 as i32;
    let mut at = x0 + three[0].2 as i32;
    let mut all = vec![
        Piece {
            crop: three[0],
            span: (x0, y0, at, y1),
            fill,
        },
        Piece {
            crop: three[2],
            span: (end, y0, x1, y1),
            fill,
        },
    ];
    while at < end {
        let (l, t, w, h) = three[1];
        let w = w.min((end - at) as usize);
        all.push(Piece {
            crop: (l, t, w, h),
            span: (at, y0, at + w as i32, y1),
            fill,
        });
        at += w as i32;
    }
    all
}

/// **`IFaceRenderManager::draw_vert_expander`**: the same down, unstretched.
fn vertical(three: &[Crop], (x, y, h): (i32, i32, i32)) -> Vec<Piece> {
    let (top, bottom) = (three[0].3 as i32, y + h - three[2].3 as i32);
    vec![
        whole(three[0], (x, y)),
        whole(three[2], (x, bottom)),
        tiled(three[1], (x, y + top, x + three[1].2 as i32, bottom)),
    ]
}

/// A crop with its corner at `at`, twice its colour times (200, 200, 200)
/// where the focus stands on it: `TOP_MODULATE2X`, held at white.
fn check(out: &mut Texels, page: &Image, crop: Crop, at: (i32, i32), focus: bool) {
    let Some(mut t) = Texels::crop(page, crop) else {
        return;
    };
    if focus {
        for c in t.rgba.as_chunks_mut::<4>().0 {
            for v in &mut c[..3] {
                *v = ((u32::from(*v) * 400 + 127) / 255).min(255) as u8;
            }
        }
    }
    lay(out, &t, at);
}

/// `t` over `out` with its corner at `(x, y)`.
fn lay(out: &mut Texels, t: &Texels, (x, y): (i32, i32)) {
    for (n, c) in t.rgba.as_chunks::<4>().0.iter().enumerate() {
        let (u, v) = (x + (n % t.w) as i32, y + (n / t.w) as i32);
        if (0..out.w as i32).contains(&u) && (0..out.h as i32).contains(&v) {
            let i = (v as usize * out.w + u as usize) * 4;
            over(&mut out.rgba[i..i + 4], *c);
        }
    }
}

impl TipWin {
    /// **The window as pixels**, its corner [`SCROLL_PAD`] out from the
    /// window's: its art from the nation's page `civ`, `pointed` the
    /// control under the pointer; then, with `words`, what is written.
    pub fn image(&self, civ: Option<&Image>, pointed: Option<Spot>, words: bool) -> Option<Texels> {
        let laid = self.laid.as_ref()?;
        let art = laid.art.as_ref()?;
        let civ = civ.unwrap_or(&art.civ);
        let (left, top, right, bottom) = SCROLL_PAD;
        let (w, h) = (laid.size.0 + left + right, laid.size.1 + top + bottom);
        let mut out = Texels {
            w: w.max(0) as usize,
            h: h.max(0) as usize,
            rgba: vec![0; (w.max(0) * h.max(0) * 4) as usize],
        };
        self.pieces(laid, art, civ, pointed, &mut out)
            .map_err(|e| eprintln!("the tips' window: {e}"))
            .ok()?;
        if words {
            self.write(laid, art, &mut out);
        }
        Some(out)
    }

    fn pieces(
        &self,
        laid: &Laid,
        art: &Art,
        civ: &Image,
        pointed: Option<Spot>,
        out: &mut Texels,
    ) -> Result<(), String> {
        left::paint(out, &ground(&art.scroll, laid.size), civ)?;
        let title = moved(laid.title.1);
        let black = Texels {
            w: title.w.max(0) as usize,
            h: title.h.max(0) as usize,
            rgba: [0, 0, 0, 255].repeat((title.w.max(0) * title.h.max(0)) as usize),
        };
        lay(out, &black, (title.x, title.y));
        // 5 out from the box.
        let tip = moved(laid.tip);
        let (x0, y0, x1, y1) = span(tip);
        left::paint(out, &border(art, (x0 - 5, y0 - 5, x1 + 5, y1 + 5)), civ)?;
        if self.last_top() > 0 {
            self.bar(art, tip, out)?;
        }
        for (spot, _, r) in &laid.spots {
            let r = moved(*r);
            if *spot == Spot::Show {
                let (page, focus) = (&art.wrapper[1], self.focus == Spot::Show);
                let at = (r.x, r.y + (r.h - art.check_off.3 as i32) / 2);
                check(out, page, art.check_off, at, focus);
                if self.checked {
                    check(out, page, art.check_on, at, focus);
                }
                continue;
            }
            let three = match (self.held == Some(Some(*spot)), pointed == Some(*spot)) {
                (true, _) => &art.down,
                (_, true) => &art.lit,
                _ => &art.normal,
            };
            left::paint(out, &expander(three, r), &art.diplo)?;
        }
        Ok(())
    }

    /// **The bar of a tip taller than its box** (`Scroll::on_redraw`,
    /// `compute_thumb_rect` and `on_button_redraw`, one reading each): as
    /// wide as its ground's crop, an arrow's square at each end, the thumb
    /// one more, a pixel under the upper arrow at the top and against the
    /// lower one at the end.
    fn bar(&self, art: &Art, tip: Rect, out: &mut Texels) -> Result<(), String> {
        let side = art.back[0].2 as i32;
        let x = tip.x + tip.w - side;
        let track = tip.h - 3 * side - 1;
        let down = side + 1 + track * self.top as i32 / self.last_top() as i32;
        let inner = x + (side - art.thumb[0].2 as i32) / 2;
        let mut all = vertical(&art.back, (x, tip.y, tip.h));
        all.extend(vertical(&art.thumb, (inner, tip.y + down, side)));
        left::paint(out, &all, &art.wrapper[0])?;
        let ends = [tip.y, tip.y + tip.h - side];
        let arrow = |(crop, y): (Crop, i32)| {
            let gap = (side - crop.2 as i32) / 2;
            whole(crop, (x + gap, y + gap))
        };
        let arrows = [(art.arrows[0], ends[0]), (art.arrows[1], ends[1])].map(arrow);
        left::paint(out, &arrows, &art.wrapper[1])
    }

    fn write(&self, laid: &Laid, art: &Art, out: &mut Texels) {
        let (title, r) = &laid.title;
        write_cent(out, &art.title, span(moved(*r)), title, true);
        if let Some(ink) = &self.ink {
            let tip = moved(laid.tip);
            lay(out, ink, (tip.x, tip.y));
        }
        for (spot, words, r) in &laid.spots {
            let mut r = moved(*r);
            if *spot == Spot::Show {
                let y = r.y + (r.h - art.label.height()) / 2;
                let at = (r.x + CHECK_WORDS, y);
                write_l_ink(out, &art.label, at, words, [255; 3], Some((1, 1)));
                continue;
            }
            if self.held == Some(Some(*spot)) {
                (r.x, r.y) = (r.x + HELD, r.y + HELD);
            }
            write_cent(out, &art.label, span(r), words, true);
        }
    }
}
