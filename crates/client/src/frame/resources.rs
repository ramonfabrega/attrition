//! **The resources box at the top left of the screen** (item 4742;
//! `docs/RENDERER.md` §6.16): `IFaceResources::on_redraw@0081b3b0`, which
//! draws `draw_market_area@00818f20`, `draw_resource_area@00818cc0` and
//! `draw_infra_area@00818270` in that order, then its three button windows
//! (`on_button_redraw@0081af70`).
//!
//! `<IFACERESOURCES>`'s rectangles are moved by `adjust_rects@00819a90` for
//! the goods the leader has (`LeaderData::type_avail`): the resource area
//! grows to the goods' rows and moves right of the market area, the infra
//! area right of the resource area. With the resource area open and the
//! other two closed, as on run1814b's photograph, three goods put the box
//! at (0..147, 0..86), the market area (0..17, 0..66), the resource area
//! (16..131, 0..86) and the infra area (130..147, 21..86).
//!
//! Each area is framed by the render manager's `draw_border@0051d260`
//! (`corner_tex0..3`, `side_tex0..3`). The resource area's top row is the
//! fold button, a thick divider, and `draw_cap@00819370`'s commerce cap;
//! a thick divider under it; then a row per good (`draw_resource@00818840`)
//! in `IFaceMainBase::good_order` (food, timber, metal, oil, wealth,
//! knowledge), thin dividers between.

use super::caps::{Atlas, BACK_GREY, CapLayout, Layer, Tint, common_crop, paint_layers, txt_crop};
use super::left::{Crop, Fill, Piece, Span, block, tags};
use crate::selection::{PlateFace, Texels, attr};

/// `IFaceMainBase::init@00812360`'s `good_order`: the order the rows are
/// drawn in, by `TypeIndex` (food 0, timber 1, wealth 2, knowledge 3,
/// metal 4, oil 5).
pub const GOOD_ORDER: [usize; 6] = [0, 1, 4, 5, 2, 3];

/// The goods `draw_resource` and `draw_cap` count out of `type_avail`:
/// `TypeIndex` 2 and 3, which `on_redraw` leaves out of the market's.
const WEALTH: usize = 2;
const KNOWLEDGE: usize = 3;

/// `GREY`, the colour `draw_resource` writes a good's rate in.
pub const GREY: [u8; 3] = [0x80, 0x80, 0x80];
/// `GREEN`, the colour `draw_cap` writes the commerce cap in. The
/// photograph's brightest texel of `+70` is (0, 255, 0).
pub const GREEN: [u8; 3] = [0, 255, 0];

/// A purchase's colour, `0xff006c1e`, and a sale's, `0xff007b9b`
/// (`draw_market_button@00817ba0`), red the low byte: a green and a brown.
pub const BUY_INK: [u8; 3] = [0x1e, 0x6c, 0];
pub const SELL_INK: [u8; 3] = [0x9b, 0x7b, 0];
/// The headings, `loc_str_array +0xa0f0` and `+0xa104`:
/// `translated_strings.xml`'s 2061st and 2062nd.
pub const HEADINGS: [&str; 2] = ["Buy", "Sell"];

/// `IFaceResources::flags` on run1814b's photograph: the resource area
/// open (`& 2`), the market and infra areas closed. It is also where a fresh
/// profile starts them (item 5560: `IFaceResources::init@0081ac10` makes
/// the word of the profile's three `_open` fields, which
/// `default_profile@005ceca0` leaves at resources 1, market 0 and
/// infrastructure 0).
pub const PHOTOGRAPH_FLAGS: u32 = 2;

/// **An area of the strip that opens and closes** (item 5560,
/// `docs/CLIENT_INPUT.md` §124), in the order of its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// The first button, `OPTION_TOGGLE_IFACE_MARKET` (315).
    Market,
    /// The second, `OPTION_TOGGLE_IFACE_RESOURCES` (314).
    Resource,
    /// The third, `OPTION_TOGGLE_IFACE_INFRA` (316).
    Infra,
}

impl Area {
    pub const ALL: [Area; 3] = [Area::Market, Area::Resource, Area::Infra];

    /// What `flags` holds, whole, while the area shows open: the market and
    /// the infrastructure stand inside an open resource area alone.
    fn mask(self) -> u32 {
        match self {
            Area::Market => 3,
            Area::Resource => 2,
            Area::Infra => 6,
        }
    }

    pub fn shows_open(self, flags: u32) -> bool {
        flags & self.mask() == self.mask()
    }

    /// **`toggle_market@00480f50`, `toggle_resource@00480fa0` and
    /// `toggle_infra@00480f00`**: an area that shows open loses its own bit,
    /// and any other gains it. So a market pressed by its key while the
    /// resources are closed is left set, whatever it was (run on a packet,
    /// each key under each word: `driven::grid`).
    pub fn toggled(self, flags: u32) -> u32 {
        let own = match self {
            Area::Market => 1,
            Area::Resource => 2,
            Area::Infra => 4,
        };
        if self.shows_open(flags) {
            flags & !own
        } else {
            flags | own
        }
    }
}

/// **A button of the strip** (item 5561, `docs/CLIENT_INPUT.md` §135).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// It opens and closes an area.
    Toggle(Area),
    /// It buys or sells `good`, by `TypeIndex`, in the open market.
    Trade { good: usize, buy: bool },
}

/// **The goods the box shows**, by `TypeIndex`: each available good's
/// stockpile and income (`LeaderDataEncrypt::bucket`, `::income` in
/// sixteenths), and the least `resource_cap` of the available goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goods {
    pub shown: [Option<(i32, i32)>; 6],
    /// `draw_cap`'s minimum, from 15,984 (999 × 16), in sixteenths.
    pub cap: i32,
    /// **What the open market asks and gives**, `(to buy, to sell)` a good
    /// (item 5595): `None` for a good with no price, and for every good of
    /// a leader with no finished Market or no right to trade.
    pub prices: [Option<(i32, i32)>; 6],
    /// **What the open infrastructure writes**, `(count, most)` a good
    /// (item 5598, [`sim::Sim::gatherers`]).
    pub gatherers: [(i32, i32); 6],
}

impl Goods {
    /// **What a sale's or a purchase's button writes, and whether it is
    /// lit** (`IFaceResources::update_visibility@0081ba60`): lit with the
    /// wealth for the price, or with a hundred of the good to sell. With no
    /// price it is dark and writes nothing.
    pub fn trade(&self, good: usize, buy: bool) -> (Option<i32>, bool) {
        let Some((ask, bid)) = self.prices[good] else {
            return (None, false);
        };
        let held = |g: usize| self.shown[g].map_or(0, |s| s.0);
        if buy {
            (Some(ask), held(WEALTH) >= ask)
        } else {
            (Some(bid), held(good) >= 100)
        }
    }

    /// `draw_cap`'s figure: the least cap over sixteen, toward zero.
    pub fn cap_shown(&self) -> i32 {
        self.cap / 16
    }

    /// `draw_cap`'s line: a `+` before a positive figure.
    pub fn cap_line(&self) -> String {
        let c = self.cap_shown();
        if c > 0 {
            format!("+{c}")
        } else {
            c.to_string()
        }
    }
}

/// **The box's layout**: `<IFACERESOURCES>`'s rectangles and crops, and
/// the render manager's bars and tees off `interface.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceLayout {
    /// The digits (`numbers_texs[0]`) and the item back, as the population
    /// box reads them.
    pub caps: CapLayout,
    pub rects: std::collections::BTreeMap<String, Span>,
    pub corner: [Crop; 4],
    pub side: [Crop; 4],
    pub resource_button_tex: Crop,
    pub up_arrow_tex: Crop,
    pub down_arrow_tex: Crop,
    /// Item 4895: the closed areas' buttons' arrows, `left_arrow_tex`
    /// while the area is open and `right_arrow_tex` while it is closed.
    pub left_arrow_tex: Crop,
    pub right_arrow_tex: Crop,
    pub cap_tex: Crop,
    pub first_good_tex: Crop,
    /// The gatherers' icons, the food's, each good's one further right.
    pub first_good_cap_tex: Crop,
    /// `top_vert_button_tex0`, `mid_vert_button_tex0`,
    /// `bottom_vert_button_tex0`.
    pub vert_button: [Crop; 3],
    /// The render manager's `THICK_VERT_BAR`, `THICK_HORIZ_BAR`,
    /// `THIN_HORIZ_BAR`.
    pub thick_vert_bar: Crop,
    pub thick_horiz_bar: Crop,
    pub thin_horiz_bar: Crop,
    /// `THIN_VERT_BAR`, between the open market's columns (item 5595).
    pub thin_vert_bar: Crop,
    /// `cross`, where the market's dividers meet.
    pub cross: Crop,
    /// `market_button_tex<k><0..2>`: the left end, the middle and the right
    /// end of a trade's button, lit (`k` 0) and dark (1).
    pub market_button: [[Crop; 3]; 2],
    /// `NUMBERS_TEX[1]`, `0` to `9`, a trade's price.
    pub price_digits: [Crop; 10],
    /// `THICK_TEE[0..3]` and `THIN_TEE[0..3]`.
    pub thick_tee: [Crop; 4],
    pub thin_tee: [Crop; 4],
}

/// The rectangles `adjust_rects` leaves, in the box's coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rects {
    pub main: Span,
    pub market: Span,
    pub market_button: Span,
    pub resource: Span,
    pub resource_button: Span,
    pub infra: Span,
    pub infra_button: Span,
}

impl Rects {
    /// **The strip's buttons that show under `flags`** (item 5560):
    /// `adjust_buttons@00819660` hides the first and the third while the
    /// resources are closed.
    pub fn buttons(&self, flags: u32) -> impl Iterator<Item = (Area, Span)> {
        let spans = [self.market_button, self.resource_button, self.infra_button];
        let resource = Area::Resource;
        let shown = move |a: Area| a == resource || resource.shows_open(flags);
        Area::ALL.into_iter().zip(spans).filter(move |b| shown(b.0))
    }
}

fn n(tag: &str, k: &str) -> Option<i32> {
    attr(tag, k)?.trim().parse().ok()
}

fn tex_of(tag: &str, texture: &str) -> Option<Crop> {
    (attr(tag, "texture").map(str::trim) == Some(texture)).then_some(())?;
    let u = |k| n(tag, k).and_then(|v| usize::try_from(v).ok());
    Some((u("left")?, u("top")?, u("width")?, u("height")?))
}

impl ResourceLayout {
    /// The box of `xml`'s `<IFACERESOURCES>` and `txt`, `interface.txt`.
    pub fn parse(xml: &str, txt: &str) -> Result<ResourceLayout, String> {
        let caps = CapLayout::parse(xml, txt)?;
        let res = tags(block(xml, "<IFACERESOURCES ", "</IFACERESOURCES>")?);
        let mut rects = std::collections::BTreeMap::new();
        for t in res.iter().filter(|t| t.starts_with("IFACERECT ")) {
            let (Some(name), Some(l), Some(tp), Some(w), Some(h)) = (
                attr(t, "name"),
                n(t, "left"),
                n(t, "top"),
                n(t, "width"),
                n(t, "height"),
            ) else {
                continue;
            };
            rects.insert(name.to_string(), (l, tp, l + w, tp + h));
        }
        let tex = |name: &str, texture: &str| {
            res.iter()
                .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
                .and_then(|t| tex_of(t, texture))
                .ok_or(format!("interface.xml: no {name} off {texture}"))
        };
        let civ = |name: &str| tex(name, "TEX_CIV");
        let common = |name: &str| {
            res.iter()
                .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
                .and_then(|t| common_crop(t))
                .ok_or(format!("interface.xml: no {name} off TEX_COMMON"))
        };
        let four = |stem: &str| -> Result<[Crop; 4], String> {
            Ok([
                civ(&format!("{stem}0"))?,
                civ(&format!("{stem}1"))?,
                civ(&format!("{stem}2"))?,
                civ(&format!("{stem}3"))?,
            ])
        };
        let ends = |k: &str| -> Result<[Crop; 3], String> {
            let end = |i: u8| civ(&format!("market_button_tex{k}{i}"));
            Ok([end(0)?, end(1)?, end(2)?])
        };
        let tees = |stem: &str| -> Result<[Crop; 4], String> {
            Ok([
                txt_crop(txt, &format!("{stem}[0]"), "TEX_CIV")?,
                txt_crop(txt, &format!("{stem}[1]"), "TEX_CIV")?,
                txt_crop(txt, &format!("{stem}[2]"), "TEX_CIV")?,
                txt_crop(txt, &format!("{stem}[3]"), "TEX_CIV")?,
            ])
        };
        let layout = ResourceLayout {
            caps,
            rects,
            corner: four("corner_tex")?,
            side: four("side_tex")?,
            resource_button_tex: civ("resource_button_tex")?,
            up_arrow_tex: civ("up_arrow_tex")?,
            down_arrow_tex: civ("down_arrow_tex")?,
            left_arrow_tex: civ("left_arrow_tex")?,
            right_arrow_tex: civ("right_arrow_tex")?,
            cap_tex: common("cap_tex")?,
            first_good_tex: common("first_good_tex")?,
            first_good_cap_tex: common("first_good_cap_tex")?,
            vert_button: [
                civ("top_vert_button_tex0")?,
                civ("mid_vert_button_tex0")?,
                civ("bottom_vert_button_tex0")?,
            ],
            thick_vert_bar: txt_crop(txt, "THICK_VERT_BAR", "TEX_CIV")?,
            thick_horiz_bar: txt_crop(txt, "THICK_HORIZ_BAR", "TEX_CIV")?,
            thin_horiz_bar: txt_crop(txt, "THIN_HORIZ_BAR", "TEX_CIV")?,
            thin_vert_bar: txt_crop(txt, "THIN_VERT_BAR", "TEX_CIV")?,
            cross: civ("cross")?,
            market_button: [ends("0")?, ends("1")?],
            price_digits: {
                let mut d = [Crop::default(); 10];
                for (k, c) in d.iter_mut().enumerate() {
                    *c = txt_crop(txt, &format!("NUMBERS_TEX[1][{k}]"), "TEX_COMMON")?;
                }
                d
            },
            thick_tee: tees("THICK_TEE")?,
            thin_tee: tees("THIN_TEE")?,
        };
        for name in [
            "market_rect0",
            "market_rect1",
            "market_button_rect0",
            "market_button_rect1",
            "market_title_rect",
            "market_sell_rect",
            "market_buy_rect",
            "resource_rect0",
            "resource_rect1",
            "resource_button_rect0",
            "resource_button_rect1",
            "resource_cap_rect",
            "resource_item_rect",
            "infra_rect0",
            "infra_rect1",
            "infra_button_rect0",
            "infra_button_rect1",
            "infra_item_rect",
        ] {
            layout.rect(name)?;
        }
        Ok(layout)
    }

    fn rect(&self, name: &str) -> Result<Span, String> {
        self.rects
            .get(name)
            .copied()
            .ok_or(format!("interface.xml: no rectangle {name}"))
    }

    fn r(&self, name: &str) -> Span {
        self.rects.get(name).copied().unwrap_or_default()
    }

    /// **`adjust_rects@00819a90`** for `goods` goods shown, `market` of
    /// them the market's, under `flags`: the areas' rectangles in the
    /// box, which the window then moves to its own corner.
    pub fn adjust(&self, goods: i32, market: i32, flags: u32) -> Rects {
        let open = flags & 2 != 0;
        let market_open = flags & 3 == 3;
        let infra_open = flags & 6 == 6;
        let pick = |stem: &str, one: bool| self.r(&format!("{stem}{}", u8::from(one)));
        let h = |s: Span| s.3 - s.1;
        let (m0, title, sell) = (
            self.r("market_rect0"),
            self.r("market_title_rect"),
            self.r("market_sell_rect"),
        );
        let top = m0.1 + 12 + h(title);
        let res_bottom = (h(sell) + 3) * goods - 3 + top;
        let market_bottom = (h(sell) + 3) * market - 3 + top;
        let mut market_rect = pick("market_rect", market_open);
        market_rect.3 = market_bottom;
        let mut market_button = pick("market_button_rect", market_open);
        market_button.3 = market_bottom - self.r("market_button_rect0").1;
        let mut resource = pick("resource_rect", open);
        if open {
            resource.3 = res_bottom;
        }
        let dx = if open {
            market_rect.2 - resource.0 - 1
        } else {
            -resource.0
        };
        resource.0 += dx;
        resource.2 += dx;
        let mut infra = pick("infra_rect", infra_open);
        infra.3 = res_bottom;
        let dx = resource.2 - infra.0 - 1;
        infra.0 += dx;
        infra.2 += dx;
        let mut infra_button = pick("infra_button_rect", infra_open);
        let ib0 = self.r("infra_button_rect0");
        let i0 = {
            let mut i = self.r("infra_rect0");
            i.3 = res_bottom;
            i
        };
        infra_button.3 = if infra_open {
            -2 * ib0.1 - i0.1 + infra_button.1 + i0.3
        } else {
            (i0.3 - i0.1) - ib0.1
        };
        let infra_button = (
            infra_button.0 + infra.0,
            infra_button.1 + infra.1,
            infra_button.2 + infra.0,
            infra_button.3 + infra.1,
        );
        let rb = pick("resource_button_rect", open);
        let resource_button = (
            rb.0 + resource.0,
            rb.1 + resource.1,
            rb.2 + resource.0,
            rb.3 + resource.1,
        );
        let union = |a: Span, b: Span| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3));
        let main = union(union(market_rect, resource), infra);
        Rects {
            main,
            market: market_rect,
            market_button,
            resource,
            resource_button,
            infra,
            infra_button,
        }
    }

    /// **`draw_border@0051d260`** around `r`, with the box's own
    /// `corner_tex` and `side_tex` ([`super::caps::border_pieces`]).
    pub fn border(&self, r: Span) -> Vec<Piece> {
        super::caps::border_pieces(self.corner, self.side, r)
    }

    /// **`draw_vert_divider@0051d0d0`, thick**, at `x` from `y` for `h`
    /// rows: `THICK_VERT_BAR` tiled down from its first row, then
    /// `THICK_TEE[0]` and `[2]` centred on it, three rows above its top
    /// and two above its end, as item 4739 registered the thin one's.
    pub fn vert_divider(&self, x: i32, y: i32, h: i32) -> Vec<Piece> {
        self.vert_bar(self.thick_vert_bar, self.thick_tee, (x, y), h)
    }

    /// [`Self::vert_divider`]'s two weights: `bar` and its `tee`s.
    fn vert_bar(&self, bar: Crop, tee: [Crop; 4], (x, y): (i32, i32), h: i32) -> Vec<Piece> {
        let (top, foot) = (tee[0], tee[2]);
        let tx = x + (bar.2 as i32 - top.2 as i32) / 2;
        vec![
            Piece {
                crop: bar,
                span: (x, y, x + bar.2 as i32, y + h),
                fill: Fill::Tile,
            },
            one(top, tx, y - 3),
            one(foot, tx, y + h - 2),
        ]
    }

    /// **`draw_horiz_divider@0051cf80`** from `x` at `y` for `w` columns,
    /// thick or thin: the bar tiled across from its first column, then
    /// the tees `[3]` and `[1]` at its ends, three columns before its left
    /// and two before its right, two rows above, as the photograph
    /// registers them.
    pub fn horiz_divider(&self, x: i32, y: i32, w: i32, thick: bool) -> Vec<Piece> {
        let (bar, tee) = if thick {
            (self.thick_horiz_bar, self.thick_tee)
        } else {
            (self.thin_horiz_bar, self.thin_tee)
        };
        vec![
            Piece {
                crop: bar,
                span: (x, y, x + w, y + bar.3 as i32),
                fill: Fill::Tile,
            },
            one(tee[3], x - 3, y - 2),
            one(tee[1], x + w - 2, y - 2),
        ]
    }

    /// **A closed area's button** (`on_button_redraw@0081af70`'s vertical
    /// arm) in `r`: the top piece at its top, the bottom piece at its foot,
    /// the middle tiled between from its first row; then (item 4895) the
    /// arrow three times, stacked one under the other and centred in the
    /// button, truncated, as the display button's (§6.24):
    /// `left_arrow_tex` while the area is `open` (`flags & 3 == 3` for the
    /// market's, `flags & 6 == 6` for the infra's), else `right_arrow_tex`.
    pub fn vert_button(&self, r: Span, open: bool) -> Vec<Piece> {
        let [top, mid, bottom] = self.vert_button;
        let (l, t, rt, b) = r;
        let mut v = vec![
            one(top, l, t),
            Piece {
                crop: mid,
                span: (l, t + top.3 as i32, l + mid.2 as i32, b - bottom.3 as i32),
                fill: Fill::Tile,
            },
            one(bottom, l, b - bottom.3 as i32),
        ];
        let arrow = if open {
            self.left_arrow_tex
        } else {
            self.right_arrow_tex
        };
        let (aw, ah) = (arrow.2 as i32, arrow.3 as i32);
        let ax = l + (rt - l - aw) / 2;
        let ay = t + (b - t - 3 * ah) / 2;
        v.extend((0..3).map(|k| one(arrow, ax, ay + k * ah)));
        v
    }

    /// **The open market's own lines and heading**
    /// (`draw_market_area@00818f20`, item 5595), in the market's rectangle
    /// `r`: the divider at its button, the one under the title, the title's
    /// back, the thin one between the columns, then one under each row but
    /// the last with its cross.
    fn market_area(&self, r: Span, rows: i32) -> Vec<Layer> {
        let civ = |pieces: Vec<Piece>| Layer {
            atlas: Atlas::Civ,
            tint: Tint::White,
            pieces,
        };
        let at = |s: Span| (s.0 + r.0, s.1 + r.1, s.2 + r.0, s.3 + r.1);
        let (title, buy) = (
            at(self.r("market_title_rect")),
            at(self.r("market_buy_rect")),
        );
        let button = at(self.r("market_button_rect1"));
        let foot = r.3 - self.r("market_button_rect0").1;
        let wide = title.2 - title.0;
        let mut v = vec![
            civ(self.vert_divider(button.2 - 1, button.1 + 1, foot - button.1 - 2)),
            civ(self.horiz_divider(title.0, title.3, wide, true)),
            Layer {
                atlas: Atlas::Common,
                tint: Tint::Highlight([BACK_GREY; 3]),
                pieces: self.caps.back_pieces(title),
            },
            civ(self.vert_bar(
                self.thin_vert_bar,
                self.thin_tee,
                (buy.2, title.3 + 4),
                r.3 - 4 - (title.3 + 4),
            )),
        ];
        let step = buy.3 - buy.1 + 3;
        for y in (0..rows - 1).map(|k| buy.3 + k * step) {
            v.push(civ(self.horiz_divider(title.0, y, wide, false)));
            v.push(civ(vec![one(self.cross, buy.2 - 2, y - 2)]));
        }
        v
    }

    /// **A sale's or a purchase's button** (`draw_market_button@00817ba0`,
    /// item 5595) in `r`: its two ends and the middle tiled between, under
    /// the purchase's green or the sale's brown; then the price, centred, in
    /// `numbers_texs[1]`. A dark one takes the pressed textures, two thirds
    /// of the colour, a grey price, and the price one pixel right and down.
    fn market_button(&self, r: Span, buy: bool, (price, lit): (Option<i32>, bool)) -> Vec<Layer> {
        let [left, mid, right] = self.market_button[usize::from(!lit)];
        let ink = if buy { BUY_INK } else { SELL_INK };
        let ink = if lit {
            ink
        } else {
            ink.map(|c| (u16::from(c) * 2 / 3) as u8)
        };
        let (x0, x1) = (r.0 + left.2 as i32, r.2 - right.2 as i32);
        let mut v = vec![Layer {
            atlas: Atlas::Civ,
            tint: Tint::Highlight(ink),
            pieces: vec![
                one(left, r.0, r.1),
                one(right, x1, r.1),
                Piece {
                    crop: mid,
                    span: (x0, r.1, x1, r.3),
                    fill: Fill::Tile,
                },
            ],
        }];
        if let Some(price) = price {
            let line = price.to_string();
            let glyphs: Vec<Crop> = line
                .chars()
                .map(|c| self.price_digits[super::caps::char_to_index(c) % 10])
                .collect();
            let wide: i32 = glyphs.iter().map(|g| g.2 as i32).sum();
            let high = self.price_digits[0].3 as i32;
            let off = i32::from(!lit);
            let mut x = r.0 + (r.2 - r.0 - wide) / 2 + off;
            let y = r.1 + (r.3 - r.1 - high) / 2 + off;
            let mut pieces = Vec::new();
            for g in glyphs {
                pieces.push(one(g, x, y));
                x += g.2 as i32;
            }
            v.push(Layer {
                atlas: Atlas::Common,
                tint: if lit {
                    Tint::White
                } else {
                    Tint::Modulate(GREY)
                },
                pieces,
            });
        }
        v
    }

    /// **A good's row** (`draw_resource@00818840`'s and
    /// `draw_infra@00817f30`'s, one shape) in `r`: the grey back, its icon
    /// `crop` a pixel in and centred, `line` in white and `rest` after it
    /// in grey.
    fn good_row(&self, r: Span, crop: Crop, line: &str, rest: &str) -> Vec<Layer> {
        let common = |tint: Tint, pieces: Vec<Piece>| Layer {
            atlas: Atlas::Common,
            tint,
            pieces,
        };
        let (w, h) = (crop.2 as i32, crop.3 as i32);
        let icon = one(crop, r.0 + 1, r.1 + (r.3 - r.1 - h) / 2);
        let y = r.1 + (h - self.caps.digits[0].3 as i32) / 2;
        let x = r.0 + 1 + w + 7;
        let after = x + self.caps.width(line);
        vec![
            common(Tint::Highlight([BACK_GREY; 3]), self.caps.back_pieces(r)),
            common(Tint::White, vec![icon]),
            common(Tint::White, self.caps.write(line, (x, y))),
            common(Tint::Modulate(GREY), self.caps.write(rest, (after, y))),
        ]
    }

    /// **The open infrastructure** (`draw_infra_area@00818270`, item 5598)
    /// in its rectangle `r`, its button at `button`: the divider at the
    /// button, then a row a good, `count/most`, with a thin divider under
    /// each but the last.
    ///
    /// **The icon's foot lies on the divider**, though it is added first:
    /// `flush_all@0051fbe0` draws `TEX_CIV`'s packet (20) before
    /// `TEX_COMMON`'s (21), and a row's two stand at one depth, where
    /// `draw_resource` deepens between its own.
    fn infra_area(&self, r: Span, button: Span, shown: &[usize], goods: &Goods) -> Vec<Layer> {
        let civ = |pieces: Vec<Piece>| Layer {
            atlas: Atlas::Civ,
            tint: Tint::White,
            pieces,
        };
        let tall = button.3 - button.1 - 2;
        let mut v = vec![civ(self.vert_divider(button.0 - 3, button.1 + 1, tall))];
        let at = self.r("infra_item_rect");
        let step = at.3 - at.1 + 3;
        let icon = self.first_good_cap_tex;
        for (k, &g) in shown.iter().enumerate() {
            let y = r.1 + k as i32 * step;
            let item = (at.0 + r.0, at.1 + y, at.2 + r.0, at.3 + y);
            let crop = (icon.0 + (icon.2 + 1) * g, icon.1, icon.2, icon.3);
            let (count, most) = goods.gatherers[g];
            let mut row = self.good_row(item, crop, &count.to_string(), &format!("/{most}"));
            if k + 1 < shown.len() {
                // Over the back and under the icon.
                let wide = item.2 - item.0;
                row.insert(1, civ(self.horiz_divider(item.0, item.3, wide, false)));
            }
            v.extend(row);
        }
        v
    }

    /// **The open market's two headings** and the rectangle each is centred
    /// in: the title's halves, the second as wide as the first
    /// (`draw_market_area@00818f20`).
    pub fn market_headings(&self) -> [(&'static str, Span); 2] {
        let (m, t) = (self.r("market_rect1"), self.r("market_title_rect"));
        let half = (t.2 - t.0) / 2;
        let at = |k: i32| {
            let x = m.0 + t.0 + k * half;
            (x, m.1 + t.1, x + half, m.1 + t.3)
        };
        [(HEADINGS[0], at(0)), (HEADINGS[1], at(1))]
    }

    fn shown(goods: &Goods) -> Vec<usize> {
        let order = GOOD_ORDER.into_iter();
        order.filter(|&g| goods.shown[g].is_some()).collect()
    }

    /// [`Self::adjust`] for the goods the box shows (item 5517: the
    /// mouse's hit test asks what the box is drawn in).
    pub fn rects_of(&self, goods: &Goods, flags: u32) -> Rects {
        let shown = Self::shown(goods);
        let market = shown.iter().filter(|&&g| g != WEALTH && g != KNOWLEDGE);
        self.adjust(shown.len() as i32, market.count() as i32, flags)
    }

    /// **The strip's buttons that show** (items 5560 and 5561): the areas'
    /// own ([`Rects::buttons`]), then the open market's, two a good
    /// (`adjust_buttons@00819660`): the purchases' column, then the sales',
    /// a row a good of the market's in [`GOOD_ORDER`], the rows of the
    /// goods beside them.
    pub fn buttons_of(&self, goods: &Goods, flags: u32) -> Vec<(Button, Span)> {
        let rects = self.rects_of(goods, flags);
        let mut v: Vec<_> = rects
            .buttons(flags)
            .map(|(a, s)| (Button::Toggle(a), s))
            .collect();
        if !Area::Market.shows_open(flags) {
            return v;
        }
        let at = self.r("market_rect1");
        for (name, buy) in [("market_buy_rect", true), ("market_sell_rect", false)] {
            let (l, t, r, b) = self.r(name);
            let market = Self::shown(goods).into_iter();
            for (good, k) in market.filter(|g| ![WEALTH, KNOWLEDGE].contains(g)).zip(0..) {
                let y = at.1 + k * (b - t + 3);
                let span = (l + at.0, t + y, r + at.0, b + y);
                v.push((Button::Trade { good, buy }, span));
            }
        }
        v
    }

    /// **The box's layers** for `goods` under `flags`, in the box's
    /// coordinates, in drawing order, and the box's rectangle.
    pub fn layers(&self, goods: &Goods, flags: u32) -> (Span, Vec<Layer>) {
        let shown = Self::shown(goods);
        let n = shown.len() as i32;
        let r = self.rects_of(goods, flags);
        let civ = |pieces: Vec<Piece>| Layer {
            atlas: Atlas::Civ,
            tint: Tint::White,
            pieces,
        };
        let common = |tint: Tint, pieces: Vec<Piece>| Layer {
            atlas: Atlas::Common,
            tint,
            pieces,
        };
        let back =
            |rect: Span| common(Tint::Highlight([BACK_GREY; 3]), self.caps.back_pieces(rect));
        let mut v = Vec::new();
        if flags & 2 != 0 {
            // draw_market_area: the border alone while closed.
            v.push(civ(self.border(r.market)));
        }
        if Area::Market.shows_open(flags) {
            let rows = shown.iter().filter(|&&g| g != WEALTH && g != KNOWLEDGE);
            v.extend(self.market_area(r.market, rows.count() as i32));
        }
        // draw_resource_area.
        let (rl, rt) = (r.resource.0, r.resource.1);
        v.push(civ(self.border(r.resource)));
        let rb = r.resource_button;
        v.push(civ(self.vert_divider(rb.2, rb.1, rb.3 - rb.1)));
        // draw_cap.
        let cr = self.r("resource_cap_rect");
        let cap = (cr.0 + rl, cr.1 + rt, cr.2 + rl, cr.3 + rt);
        v.push(back(cap));
        let ch = cap.3 - cap.1 - 2;
        let ct = self.cap_tex;
        let cw = ch * ct.2 as i32 / ct.3 as i32;
        v.push(common(
            Tint::White,
            vec![Piece {
                crop: ct,
                span: (cap.0 + 1, cap.1 + 1, cap.0 + 1 + cw, cap.1 + 1 + ch),
                fill: Fill::Stretch,
            }],
        ));
        let dh = self.caps.digits[0].3 as i32;
        v.push(common(
            Tint::Modulate(GREEN),
            self.caps.write(
                &goods.cap_line(),
                (cap.0 + 5 + ct.2 as i32, cap.1 + (ch - dh) / 2),
            ),
        ));
        if flags & 2 != 0 {
            let ir = self.r("resource_item_rect");
            let ub = r.resource_button;
            let left = ub.0.min(cap.0);
            let right = ub.2.max(cap.2);
            let bottom = ub.3.max(cap.3);
            v.push(civ(self.horiz_divider(left, bottom, right - left, true)));
            let mut item = (ir.0 + rl, ir.1 + rt, ir.2 + rl, ir.3 + rt);
            for (k, &g) in shown.iter().enumerate() {
                let Some((stock, income)) = goods.shown[g] else {
                    continue;
                };
                let f = self.first_good_tex;
                let crop = (f.0 + (f.2 + 4) * g, f.1, f.2, f.3);
                let rate = format!("/{}", crate::hud::rate_text(crate::hud::shown_rate(income)));
                v.extend(self.good_row(item, crop, &stock.to_string(), &rate));
                if (k as i32) + 1 < n {
                    v.push(civ(self.horiz_divider(
                        item.0,
                        item.3,
                        item.2 - item.0,
                        false,
                    )));
                }
                let step = item.3 - item.1 + 3;
                item.1 += step;
                item.3 += step;
            }
            // draw_infra_area: the border alone while closed.
            v.push(civ(self.border(r.infra)));
        }
        if Area::Infra.shows_open(flags) {
            v.extend(self.infra_area(r.infra, r.infra_button, &shown, goods));
        }
        // The button windows, over their parent: the market's, the
        // fold's, the infra's.
        // Item 5560: the market's and the infra's hidden while the
        // resources are closed ([`Rects::buttons`]).
        if flags & 2 != 0 {
            v.push(civ(self.vert_button(r.market_button, flags & 3 == 3)));
        }
        let rbt = self.resource_button_tex;
        let arrow = if flags & 2 != 0 {
            self.up_arrow_tex
        } else {
            self.down_arrow_tex
        };
        let mut fold = vec![one(rbt, rb.0, rb.1)];
        let aw = arrow.2 as i32;
        let ax = rb.0 + (rb.2 - rb.0 - 3 * aw) / 2;
        let ay = rb.1 + (rb.3 - rb.1 - arrow.3 as i32) / 2;
        fold.extend((0..3).map(|i| one(arrow, ax + i * aw, ay)));
        v.push(civ(fold));
        if flags & 2 != 0 {
            v.push(civ(self.vert_button(r.infra_button, flags & 6 == 6)));
        }
        for (b, span) in self.buttons_of(goods, flags) {
            if let Button::Trade { good, buy } = b {
                v.extend(self.market_button(span, buy, goods.trade(good, buy)));
            }
        }
        (r.main, v)
    }

    /// **The box composed** from `common`, `TEX_COMMON`, and `civ`, the
    /// nation's `TEX_CIV`: the image and its corner on the screen, the
    /// window's own `(0, 0)`. `face`, the banner caption's
    /// ([`super::banner::CAPTION_FACE`], `FontFamily::get(fonts, 14, -1)`),
    /// writes the open market's headings in [`GREY`] with no shadow.
    pub fn compose(
        &self,
        goods: &Goods,
        flags: u32,
        common: &render::tga::Image,
        civ: &render::tga::Image,
        face: Option<&PlateFace>,
    ) -> Result<(Texels, (i32, i32)), String> {
        let (main, layers) = self.layers(goods, flags);
        let mut out = paint_layers(main, &layers, common, civ)?;
        if let (true, Some(face)) = (Area::Market.shows_open(flags), face) {
            for (line, (l, t, r, b)) in self.market_headings() {
                let at = (l - main.0, t - main.1, r - main.0, b - main.1);
                super::left::write_cent_ink(&mut out, face, at, line, GREY, false);
            }
        }
        Ok((out, (main.0, main.1)))
    }
}

fn one(crop: Crop, x: i32, y: i32) -> Piece {
    Piece {
        crop,
        span: (x, y, x + crop.2 as i32, y + crop.3 as i32),
        fill: Fill::Tile,
    }
}
