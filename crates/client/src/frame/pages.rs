//! **The score list's pages of plain lines** (item 5601,
//! `docs/CLIENT_INPUT.md` §137.4): technology and diplomacy, and item 5602's
//! (§137.6): library, market and economy. Item 5624's (§137.7): wonders.
//!
//! `StatWin::setup_entries@007ed7b0` leaves a line an entry, its text, its
//! flags, whom it is of and a picture's number, and `on_redraw@007f0e70`
//! walks them from the last up: each ends 3 px short of the window's right
//! edge, behind its letters and its picture, and lays its `Spot`. The rows,
//! the strings' corners, the pictures' and the rectangles are held to the
//! original's own run of the pages (`tools/recomp/stat_pages.py`).

use super::score::{Item, Leader, Line, Rules, Spot};
use super::tally::{INSET, WIDTH};
use crate::hud::Names;
use sim::leaders::stat_pages::{Economy, Library, Market, Wonders};

/// `stat_mode` of the economy page, alt shift 2.
pub const ECONOMY: u32 = 2;
/// `stat_mode` of the market page, 3.
pub const MARKET: u32 = 3;
/// `stat_mode` of the library page, 5.
pub const LIBRARY: u32 = 4;
/// `stat_mode` of the technology page, alt shift 6.
pub const TECHNOLOGY: u32 = 5;
/// `stat_mode` of the diplomacy page, alt shift 8.
pub const DIPLOMACY: u32 = 7;
/// `stat_mode` of the wonders page, alt shift 9.
pub const WONDERS: u32 = 8;

/// One `StatWinEntry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub text: String,
    /// `flags & 2`: a letter a leader, the first the rightmost.
    pub letters: Vec<(usize, char)>,
    pub spot: Option<Spot>,
    /// `flags & 4`: the picture's number, down `first_group_icon`'s sheet.
    pub icon: Option<i32>,
}

/// `first_group_icon`'s side, and the gap ahead of it.
const PICTURE: i32 = 20;
const PICTURE_GAP: i32 = 2;

impl Row {
    fn of(text: impl Into<String>, spot: Option<Spot>) -> Row {
        Row {
            text: text.into(),
            spot,
            ..Row::default()
        }
    }
}

/// **The technology page** (:576 to :665): the heading, whose `Spot` is of
/// no building, and for each building type with something to order its name
/// and how much. `open` is [`sim::Sim::upgrades_open`]'s.
pub fn technology(open: &[(usize, usize)], builds: &[String]) -> Vec<Row> {
    let mut rows = vec![Row::of("UPGRADES AVAIL.", Some(Spot::Upgrades(None)))];
    rows.extend(open.iter().filter_map(|&(ty, n)| {
        let text = format!("{} ({n})", builds.get(ty)?);
        Some(Row::of(text, Some(Spot::Upgrades(Some(ty)))))
    }));
    rows
}

/// **The diplomacy page** (:375 to :457): the heading, and a line for each
/// leader but the seat's own. A rolled leader's name is kept back as page
/// 0 keeps it, and its nation until the two have met.
pub fn diplomacy(rules: Rules, leaders: &[Leader]) -> Vec<Row> {
    let own_team = leaders.iter().find(|l| l.who == rules.seat).map(|l| l.team);
    let mut rows = vec![Row::of("DIPLOMATIC STATUS", None)];
    for l in leaders.iter().filter(|l| l.who != rules.seat) {
        let mut text = match l.hidden(rules, own_team) {
            true => "Computer".to_string(),
            false => l.name.clone(),
        };
        if l.met {
            text.push_str(&format!(" ({})", l.tribe));
        }
        text.push_str(match l.letter(rules.seat) {
            'A' => ": Ally ",
            'P' => ": Peace ",
            _ => ": War ",
        });
        let mut row = Row::of(text, Some(Spot::Leader(l.who)));
        if rules.lettered() {
            let seated = leaders.iter().filter(|m| !m.defeated);
            row.letters = seated.map(|m| (m.who, l.letter(m.who))).collect();
        }
        rows.push(row);
    }
    rows
}

/// A page of a heading and lines, none a spot.
fn plain(heading: &str, lines: impl IntoIterator<Item = String>) -> Vec<Row> {
    let heading = std::iter::once(heading.to_string());
    heading.chain(lines).map(|l| Row::of(l, None)).collect()
}

/// **The library page** (:666 to :923), what stands by its type's name.
pub fn library(l: &Library, builds: &[String]) -> Vec<Row> {
    let of = |&(ty, n): &(usize, i32)| Some(format!("{}: {n}", builds.get(ty)?));
    let points = format!("Wonder Points: {}", l.wonders);
    let lines = l.cities.iter().filter_map(of).chain([points]);
    plain("CITIES", lines.chain(l.makers.iter().filter_map(of)))
}

/// The Commerce line's second, `BUY_SELL`'s prerequisite.
pub const COINAGE: sim::tech::TypeId = 0x22f;

/// Each good's name, by its place in the leader's record.
const GOODS: [&str; 6] = ["Food", "Timber", "Wealth", "Knowledge", "Metal", "Oil"];

/// **The market page** (:924 to :1013): each good's two prices and the
/// markets, or what a market still asks. `coinage` is `BUY_SELL`'s
/// prerequisite's name.
pub fn market(m: &Market, builds: &[String], coinage: &str) -> Vec<Row> {
    let level = format!("Commerce Level 2 ({coinage})");
    let lines = match m {
        Market::Closed { market, ability } => vec![match (market, ability) {
            (false, _) => format!("[(Requires: {level})]"),
            (true, false) => "[(Requires: a Market)]".to_string(),
            (true, true) => format!("[(Requires: a Market, and {level})]"),
        }],
        Market::Open { prices, markets } => {
            let priced = |&(g, buy, sell): &(usize, i32, i32)| {
                format!("{}  Buy: {buy} / Sell: {sell}", GOODS[g])
            };
            let held = builds.get(markets.0).map(|b| format!("{} {b}", markets.1));
            prices.iter().map(priced).chain(held).collect()
        }
    };
    plain("MARKET", lines)
}

/// **The economy page** (:1014 to :1419): who is at what, and the room left.
pub fn economy(e: &Economy, names: &Names) -> Vec<Row> {
    let build = |r: usize| names.builds.get(r).map_or("", |s| s);
    let unit = |t: sim::tech::TypeId| {
        let at = names.unit_tree.iter().position(|&u| u == t);
        at.and_then(|r| names.units.get(r)).map_or("", |s| s)
    };
    let some = |n: i32, words: String| (n != 0).then(|| format!("{words}: {n}"));
    let worked = |what: &str, n: i32, good: usize, room: String| {
        let slots = e.slots[good];
        // **The original's own slip** (:1332): the drillers' line asks for
        // fewer slots than none where the rest ask for more.
        let open = if good == 5 { slots < 0 } else { slots > 0 };
        (n != 0 || open).then(|| match n < slots {
            true => format!("{what}: {n} ({room}: {})", slots - n),
            false => format!("{what}: {n}"),
        })
    };
    let slots = || "Open Slots".to_string();
    let routes = match e.routes < e.route_limit {
        true => format!("Trade Routes: {} (Max: {})", e.routes, e.route_limit),
        false => format!("Trade Routes: {}", e.routes),
    };
    let lines = [
        (e.routes != 0 || e.route_limit != 0).then_some(routes),
        some(e.idle_caravans, format!("Idle {}", unit(e.caravan))),
        some(e.fishermen, "Fishermen".to_string()),
        worked("Farmers", e.farmers, 0, format!("Idle {}", build(3))),
        worked("Lumberjacks", e.lumberjacks, 1, slots()),
        worked("Scholars", e.scholars, 3, "Open Seats".to_string()),
        worked("Miners", e.miners, 4, slots()),
        worked("Oil Drillers", e.drillers, 5, format!("Idle {}", build(7))),
        some(e.builders, "Builders".to_string()),
        some(e.repairers, "Repairers".to_string()),
        some(e.garrison, "Garrison".to_string()),
        some(e.rares, "Rare Resources".to_string()),
        some(e.idle_merchants, "Idle Merchants".to_string()),
        some(e.idle_scholars, format!("Idle {}", unit(e.scholar))),
        Some(format!("Idle {}: {}", unit(e.citizen), e.idle_citizens)),
    ];
    plain("ECONOMY", lines.into_iter().flatten())
}

/// **The wonders page** (:182 to :374): a leader's name and points, what it
/// holds and what it builds. `name` is `get_name`, **asked with no unmet
/// test**: a rolled leader the seat has not met is named here and `Computer`
/// on pages 0 and 7. The original's empty line between two blocks takes no
/// height, so there is none here.
pub fn wonders(
    blocks: &[Wonders],
    name: &dyn Fn(usize) -> String,
    builds: &[String],
) -> Vec<Row> {
    let of = |ty: usize| builds.get(ty).map_or("", |s| s);
    let lines = blocks.iter().flat_map(|w| {
        let held = w.held.iter().map(|&(ty, n)| format!("{} ({n})", of(ty)));
        let sites = w.sites.iter().map(|&(ty, n)| format!("{} ({n}%)", of(ty)));
        let head = format!("{}: {}", name(w.who), w.points);
        std::iter::once(head).chain(held).chain(sites)
    });
    plain("WONDERS", lines)
}

/// **`on_redraw`'s loop** in a window `h` high, the lowest line first.
/// `width` is `Buffer::text_width`, `face` the face's height and `pointer`
/// the pointer's width, whose top is the line's. A defeated leader's line asks `data_defeat_size`,
/// which `fonts.xml` gives the same face.
pub fn lay(
    rows: &[Row],
    h: i32,
    width: &dyn Fn(&str) -> i32,
    face: i32,
    pointer: i32,
) -> Vec<Line> {
    let mut y = h - INSET;
    let laid = |row: &Row| {
        y -= face;
        let mut items = Vec::new();
        let mut x = WIDTH - INSET;
        // Centred on the line, and so 2 px over it under a face of 16.
        let top = y + (face - PICTURE) / 2;
        if let Some(n) = row.icon {
            x -= PICTURE;
            items.push(Item::Picture(x, top, n));
            x -= PICTURE_GAP;
        }
        for &(who, c) in &row.letters {
            let wide = width(&c.to_string());
            x -= wide;
            items.push(Item::Letter(x, y, wide, c, who));
        }
        x -= width(&row.text);
        items.push(Item::Text(x, y, row.text.clone()));
        let spot = row.spot.map(|of| {
            if let Spot::Leader(who) = of {
                x -= pointer + 1;
                items.push(Item::Pointer(x, y, who));
            }
            match row.icon {
                Some(_) => (of, (x, top, WIDTH, top + PICTURE)),
                None => (of, (x, y, WIDTH, y + face)),
            }
        });
        Line { spot, items }
    };
    rows.iter().rev().map(laid).collect()
}

#[cfg(test)]
pub(crate) mod tests;
