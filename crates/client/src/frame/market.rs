//! **A Market's sales drawn** (item 4961; `docs/RENDERER.md` §6.28).
//! [`super::slots::market_lay`] lays a Market's `SELL` and `BUY` in rows 2
//! and 3 by good (item 4960); `IFaceMarket::on_button_redraw@008131e0`
//! draws each one, in place of the options' own picture:
//!
//! - **the good's picture**: `base_good_tex` (`interface.txt`'s
//!   `#IFACEMARKET` `BASE_GOOD_TEX`, `TEX_SPECIAL_RESOURCES` (62, 160),
//!   61 × 39) moved right by (width + 1) × the good's `TypeIndex`, put on
//!   the button's rectangle in `WHITE`, or `GREY` when the button is
//!   disabled or held by the mouse (`state & 1`; item 5755);
//! - **the price**, the button's number (the sell or the buy price),
//!   in `numbers_texs[1]`, centred on the rectangle: x by
//!   `write_width`, y by the digit `0`'s height; `WHITE`, or `RED`
//!   disabled or held;
//! - **the arrow**, by the sign of `Game::delta_flux[good]`:
//!   `ARROW_DOWN_TEX` below zero, `NEUTRAL_TEX` at zero, `ARROW_UP_TEX`
//!   above, `add_smooth`ed to two thirds of its width and height
//!   (truncated) with its corner at (right − w′ − 4, bottom − h′ − 4)
//!   (the listing at `0x813412..0x813494`: the decompiler loses the two
//!   register arguments), in `WHITE`.
//!
//! The colours are the executable's `Color` globals (`.data`, the PDB's
//! `S_GDATA32`): `GREY` `0x80` grey, `RED` (255, 0, 0), `WHITE`.
//!
//! **The labels** (item 4963): `IFaceMarket::on_redraw@00812d20` writes
//! `Sell:` and `Buy:` (`loc_str_array +0xa014` and `+0xa028`,
//! `translated_strings.xml`'s 2049th and 2050th) by `Buffer::write_cent_l`
//! centred in column 0 of rows 2 and 3, in `FontFamily::get(fonts, 0x12,
//! -1)` ([`LABEL_FACE`]), `LIGHT_GREY` over a `BLACK` shadow, when the
//! console owns the Market, holds the tribe bonus 4 or `BUY_SELL`, and is
//! under no nuclear embargo ([`labels`]).
//!
//! **Why it does not sell** (item 5755; run, `docs/CLIENT_INPUT.md` §145.6):
//! the same function writes [`NEED`] while its leader may not trade, and
//! else, under an embargo, [`embargo_line`], in the labels' face and ink,
//! centred and wrapped in the options' window ([`says`], [`write`]).

use super::left::{Crop, Span, over, stretched};
use super::slots::{OPTION_BUY, OPTION_SELL, Slot, SlotArt};
use crate::selection::Texels;

/// `GREY`, the good's picture on a disabled sale.
pub const GREY: u8 = 0x80;
/// `RED`, the price on a disabled sale.
pub const RED: [u8; 3] = [255, 0, 0];
/// The arrow's inset from the button's right and bottom.
const ARROW_INSET: i32 = 4;
/// `LIGHT_GREY` (`0xb4` grey), the labels' ink.
pub const LIGHT_GREY: [u8; 3] = [0xb4; 3];
/// **The labels' face**, `(file, ppem, mAscent, mFontHeight)` as
/// [`super::left::CLOCK_FACE`]: `FontFamily::get(fonts, 0x12, -1)` asks
/// size 18 in `def_style` 1, bold, and `fonts.xml`'s first such entry at
/// 1280 is `georgiab.ttf` at 18. Georgia's ascent and descent (1,878 and
/// 449 of 2,048) are 16.5 and 3.9 pixels at 18: 17 and 4 rounded or
/// ceilinged alike, so 21 high.
pub const LABEL_FACE: (&str, i32, i32, i32) = ("georgiab.ttf", 18, 17, 21);
/// The labels and their cells: `Sell:` in (0, 2), `Buy:` in (0, 3).
pub const LABELS: [(&str, (i32, i32)); 2] = [("Sell:", (0, 2)), ("Buy:", (0, 3))];

/// **What the window writes without Coinage**: `translated_strings.xml`'s
/// entry 2046 from 0, "Need $TECHNAME0 To Buy/Sell Resources", its name
/// entry 2047's "$TECHCATEGORY0 Level $NUMBER0" of `BUY_SELL`'s prerequisite.
pub const NEED: &str = "Need Commerce Level 2 To Buy/Sell Resources";
/// Entry 2048, ahead of the timer.
pub const EMBARGO: &str = "Nuclear Embargo: ";

/// **The line under an embargo of `frames`**: [`EMBARGO`] and
/// `say_short_timer@007f1c60`, the minutes and the seconds, 15 frames each
/// (run: 3,218 is `03:34`, 900 `01:00`, 14 `00:00`).
pub fn embargo_line(frames: i32) -> String {
    let s = frames / 15;
    format!("{EMBARGO}{:02}:{:02}", s / 60, s % 60)
}

/// **What the window of `sel` writes for the console's leader `who`**,
/// `IFaceMarket::on_redraw@00812d20` where `IFaceMain::update_visibility
/// @00809980` opens it: one finished Market of his, of an ally's or one that
/// [`super::slots::shows`], whatever pick is armed. In no city nothing; its
/// own leader's right to trade and embargo are asked, the labels are the
/// console's alone, and a captured city's says nothing of Coinage.
pub fn says(
    sim: &sim::Sim,
    roster: &crate::input::Roster,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> Says {
    const TYPE: usize = (super::slots::MARKET - rondata::load::BASE_BUILDTYPES) as usize;
    let [id] = sel else {
        return Says::Nothing;
    };
    let Some(gi) = sim.building_by_o(id.who, id.o) else {
        return Says::Nothing;
    };
    let (b, owner) = (&sim.buildings[gi], id.who);
    let opens = sim.is_ally(who, owner) || super::slots::shows(sim, who, owner, b.infiltrated);
    if b.ty != Some(TYPE) || !b.active || b.city.is_none() || !opens {
        return Says::Nothing;
    }
    if !super::slots::trades(sim, roster, owner) {
        return if sim.building_unassimilated(gi) {
            Says::Nothing
        } else {
            Says::Line(NEED.into())
        };
    }
    match sim.nuke_embargo(owner) {
        0 if owner == who => Says::Labels,
        0 => Says::Nothing,
        n => Says::Line(embargo_line(n)),
    }
}

/// **`#IFACEMARKET`'s four textures and `numbers_texs[1]`**, off
/// `interface.txt` (`IFaceMarket::setup_sizes@008137e0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Art {
    /// `BASE_GOOD_TEX` on `TEX_SPECIAL_RESOURCES`: food's cell.
    pub good: Crop,
    /// `ARROW_UP_TEX`, `ARROW_DOWN_TEX`, `NEUTRAL_TEX` on `TEX_COMMON`.
    pub up: Crop,
    pub down: Crop,
    pub neutral: Crop,
    /// `NUMBERS_TEX[1][0..9]` on `TEX_COMMON`.
    pub digits: [Crop; 10],
}

impl Art {
    /// The art of `txt`, `interface.txt`.
    pub fn parse(txt: &str) -> Result<Art, String> {
        let crop = |k: &str, tex: &str| super::caps::txt_crop(txt, k, tex);
        let mut digits = [(0, 0, 0, 0); 10];
        for (i, d) in digits.iter_mut().enumerate() {
            *d = crop(&format!("NUMBERS_TEX[1][{i}]"), "TEX_COMMON")?;
        }
        Ok(Art {
            good: crop("BASE_GOOD_TEX", "TEX_SPECIAL_RESOURCES")?,
            up: crop("ARROW_UP_TEX", "TEX_COMMON")?,
            down: crop("ARROW_DOWN_TEX", "TEX_COMMON")?,
            neutral: crop("NEUTRAL_TEX", "TEX_COMMON")?,
            digits,
        })
    }

    /// The good's picture: `base_good_tex` moved by (width + 1) × `good`.
    pub fn good_crop(&self, good: usize) -> Crop {
        let (l, t, w, h) = self.good;
        (l + (w + 1) * good, t, w, h)
    }

    /// The arrow for a `delta_flux` of `flux`.
    pub fn arrow(&self, flux: i32) -> Crop {
        match flux {
            f if f < 0 => self.down,
            0 => self.neutral,
            _ => self.up,
        }
    }

    /// `write_width(line, 1)`: the digits' widths summed.
    pub fn width(&self, line: &str) -> i32 {
        line.chars()
            .map(|c| self.digits[super::caps::char_to_index(c) % 10].2 as i32)
            .sum()
    }
}

/// **One sale as drawn**: its cell, its good (`TypeIndex`), the button's
/// number, whether it is disabled, and the good's `delta_flux`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    pub grid: (i32, i32),
    pub good: usize,
    pub price: i32,
    pub disabled: bool,
    pub flux: i32,
    /// Whether the mouse holds it (`Button::state & 1`, item 5755).
    pub held: bool,
}

/// **What the window writes beside its sales** (item 5755,
/// `docs/RENDERER.md` §6.28; `IFaceMarket::on_redraw@00812d20`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Says {
    #[default]
    Nothing,
    /// [`LABELS`], for the Market's own leader.
    Labels,
    /// Why it does not sell.
    Line(String),
}

/// A Market's window past its options: its sales and its writing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub sales: Vec<Sale>,
    pub says: Says,
}

/// **The sales among `slots`** of the Market's leader `who` on `sim`'s state: each laid
/// `SELL` or `BUY` of a good below 6, its number the sell or the buy price
/// (`LeaderData::calc_market_prices`, [`sim::Sim::calc_market_prices`]'s
/// `(buy, sell)`), and the market's `delta_flux` for its good.
pub fn sales(sim: &sim::Sim, who: sim::Player, slots: &[Slot]) -> Vec<Sale> {
    slots
        .iter()
        .filter(|s| (s.option == OPTION_SELL || s.option == OPTION_BUY) && (0..6).contains(&s.ty))
        .map(|s| {
            let good = s.ty as usize;
            let (buy, sell) = sim.calc_market_prices(who, good);
            Sale {
                grid: s.grid,
                good,
                price: if s.option == OPTION_SELL { sell } else { buy },
                disabled: s.disable != 0,
                held: false,
                flux: sim.economy.market.delta_flux[good],
            }
        })
        .collect()
}

/// Whether `s` is a sale this window draws itself.
pub fn is_sale(s: &Slot) -> bool {
    (s.option == OPTION_SELL || s.option == OPTION_BUY) && (0..6).contains(&s.ty)
}

/// `page`'s `crop` put 1:1 at `(x, y)` in `win`, its colour × `k / 255`
/// per channel.
fn blit(
    win: &mut Texels,
    page: &render::tga::Image,
    crop: Crop,
    (x, y): (i32, i32),
    k: [u8; 3],
    clip: Span,
) {
    let (l, t, w, h) = crop;
    for v in 0..h {
        for u in 0..w {
            let (px, py) = (x + u as i32, y + v as i32);
            if !(clip.0..clip.2).contains(&px) || !(clip.1..clip.3).contains(&py) {
                continue;
            }
            if !(0..win.w as i32).contains(&px) || !(0..win.h as i32).contains(&py) {
                continue;
            }
            if l + u >= page.width || t + v >= page.height {
                continue;
            }
            let i = ((t + v) * page.width + l + u) * 4;
            let c = &page.rgba[i..i + 4];
            let src = [
                super::caps::modulate(c[0], k[0]),
                super::caps::modulate(c[1], k[1]),
                super::caps::modulate(c[2], k[2]),
                c[3],
            ];
            let j = (py as usize * win.w + px as usize) * 4;
            over(&mut win.rgba[j..j + 4], src);
        }
    }
}

/// **The sales drawn** into `win`, the composed left window: each sale's
/// good, price and arrow in its button's rectangle (`spans`, row-major,
/// `cols` wide), as `on_button_redraw` draws them.
pub fn draw(
    win: &mut Texels,
    spans: &[Span],
    cols: i32,
    slot_art: &SlotArt,
    art: &Art,
    sales: &[Sale],
) {
    let (Some(common), Some(goods)) = (
        slot_art.page("TEX_COMMON"),
        slot_art.page("TEX_SPECIAL_RESOURCES"),
    ) else {
        return;
    };
    for s in sales {
        let Some(&rect) = usize::try_from(s.grid.1 * cols + s.grid.0)
            .ok()
            .and_then(|i| spans.get(i))
        else {
            continue;
        };
        let (x0, y0, x1, y1) = rect;
        // The good, `add` onto the rectangle.
        let dark = s.disabled || s.held;
        let g = if dark { GREY } else { 255 };
        let crop = art.good_crop(s.good);
        let (bw, bh) = ((x1 - x0) as i64, (y1 - y0) as i64);
        for v in 0..bh {
            for u in 0..bw {
                let (px, py) = (x0 + u as i32, y0 + v as i32);
                if !(0..win.w as i32).contains(&px) || !(0..win.h as i32).contains(&py) {
                    continue;
                }
                let c = if (bw, bh) == (crop.2 as i64, crop.3 as i64) {
                    let i = ((crop.1 + v as usize) * goods.width + crop.0 + u as usize) * 4;
                    [0, 1, 2, 3].map(|k| goods.rgba[i + k])
                } else {
                    stretched(goods, crop, (bw, bh), (u, v))
                };
                let src = [
                    super::caps::modulate(c[0], g),
                    super::caps::modulate(c[1], g),
                    super::caps::modulate(c[2], g),
                    c[3],
                ];
                let j = (py as usize * win.w + px as usize) * 4;
                over(&mut win.rgba[j..j + 4], src);
            }
        }
        // The price, centred.
        let line = s.price.to_string();
        let ink = if dark { RED } else { [255; 3] };
        let tw = art.width(&line);
        let th = art.digits[0].3 as i32;
        let mut x = x0 + (x1 - x0 - tw) / 2;
        let y = y0 + (y1 - y0 - th) / 2;
        for c in line.chars() {
            let d = art.digits[super::caps::char_to_index(c) % 10];
            blit(win, common, d, (x, y), ink, rect);
            x += d.2 as i32;
        }
        // The arrow, two thirds of its size, in the corner.
        let a = art.arrow(s.flux);
        let (aw, ah) = ((a.2 as i32 * 2) / 3, (a.3 as i32 * 2) / 3);
        let (ax, ay) = (x1 - aw - ARROW_INSET, y1 - ah - ARROW_INSET);
        for v in 0..ah {
            for u in 0..aw {
                let (px, py) = (ax + u, ay + v);
                if !(0..win.w as i32).contains(&px) || !(0..win.h as i32).contains(&py) {
                    continue;
                }
                let c = stretched(common, a, (aw as i64, ah as i64), (u as i64, v as i64));
                let j = (py as usize * win.w + px as usize) * 4;
                over(&mut win.rgba[j..j + 4], c);
            }
        }
    }
}

/// **The labels written** into `win`: each of [`LABELS`] centred in its
/// cell's rectangle (`spans`, row-major, `cols` wide) by `write_cent_l`,
/// [`LIGHT_GREY`] over the black shadow one pixel right and one down.
pub fn labels(win: &mut Texels, spans: &[Span], cols: i32, face: &crate::selection::PlateFace) {
    for (line, (c, r)) in LABELS {
        if let Some(&rect) = usize::try_from(r * cols + c)
            .ok()
            .and_then(|i| spans.get(i))
        {
            super::left::write_cent_ink(win, face, rect, line, LIGHT_GREY, true);
        }
    }
}

/// **A line written** in `rect`, the options' window: `Buffer::wrap_height`
/// and `wrap_cent` ([`super::selected::wrap`]) in the labels' face and ink,
/// the block centred down and each line across.
pub fn write(win: &mut Texels, rect: Span, face: &crate::selection::PlateFace, line: &str) {
    let (x0, y0, x1, y1) = rect;
    let lines = super::selected::wrap(face, line, x1 - x0);
    let h = face.height();
    let top = y0 + (y1 - y0 - h * lines.len() as i32) / 2;
    for (i, l) in lines.iter().enumerate() {
        let at = top + h * i as i32;
        super::left::write_cent_ink(win, face, (x0, at, x1, at + h), l, LIGHT_GREY, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three entries as the install ships them, and the run's timers.
    #[test]
    fn the_market_s_lines_are_the_install_s() {
        for (frames, told) in [(3_218, "03:34"), (900, "01:00"), (14, "00:00")] {
            assert_eq!(embargo_line(frames), format!("Nuclear Embargo: {told}"));
        }
        let Some(all) = rondata::help::translated_strings(&crate::driven::install_path()) else {
            println!("skipping: no install");
            return;
        };
        let name = all[2047].replace("$TECHCATEGORY0", "Commerce");
        let name = name.replace("$NUMBER0", "2");
        assert_eq!(all[2046].replace("$TECHNAME0", &name), NEED);
        assert_eq!(all[2048], EMBARGO);
    }

    /// `#IFACEMARKET`'s lines as the install ships them read to their
    /// crops; the good moves by (61 + 1) × its `TypeIndex`.
    #[test]
    fn the_market_s_art_is_interface_txt_s() {
        let txt = "NUMBERS_TEX[1][0],  TEX_COMMON, 473 xleft,  153 ytop,   9 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][1],  TEX_COMMON, 392 xleft,  153 ytop,   7 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][2],  TEX_COMMON, 400 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][3],  TEX_COMMON, 409 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][4],  TEX_COMMON, 418 xleft,  153 ytop,   9 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][5],  TEX_COMMON, 428 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][6],  TEX_COMMON, 437 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][7],  TEX_COMMON, 446 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][8],  TEX_COMMON, 455 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   NUMBERS_TEX[1][9],  TEX_COMMON, 464 xleft,  153 ytop,   8 xwidth,  16 yheight\n\
                   #IFACEMARKET\n\
                   ARROW_UP_TEX,    TEX_COMMON, 301 xleft, 101 ytop,   20 xwidth,  11 yheight\n\
                   ARROW_DOWN_TEX,  TEX_COMMON, 301 xleft, 113 ytop,   20 xwidth,  11 yheight\n\
                   NEUTRAL_TEX,     TEX_COMMON, 301 xleft, 125 ytop,   20 xwidth,   3 yheight\n\
                   BASE_GOOD_TEX,   TEX_SPECIAL_RESOURCES, 62 xleft, 160 ytop,   61 xwidth,  39 yheight\n";
        let art = Art::parse(txt).unwrap();
        assert_eq!(art.good_crop(0), (62, 160, 61, 39));
        assert_eq!(art.good_crop(4), (310, 160, 61, 39));
        assert_eq!(art.arrow(-3), (301, 113, 20, 11));
        assert_eq!(art.arrow(0), (301, 125, 20, 3));
        assert_eq!(art.arrow(2), (301, 101, 20, 11));
        assert_eq!(art.width("83"), 16);
    }
}
