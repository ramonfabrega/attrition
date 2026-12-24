//! **The score list's pages of plain lines** (item 5601,
//! `docs/CLIENT_INPUT.md` §137.4): technology and diplomacy.
//!
//! `StatWin::setup_entries@007ed7b0` leaves a line an entry, its text, its
//! flags, whom it is of and a picture's number, and `on_redraw@007f0e70`
//! walks them from the last up: each ends 3 px short of the window's right
//! edge, behind its letters and its picture, and lays its `Spot`. The rows,
//! the strings' corners, the pictures' and the rectangles are held to the
//! original's own run of the pages (`tools/recomp/stat_pages.py`).

use super::score::{Item, Leader, Line, Rules, Spot};
use super::tally::{INSET, WIDTH};

/// `stat_mode` of the technology page, alt shift 6.
pub const TECHNOLOGY: u32 = 5;
/// `stat_mode` of the diplomacy page, alt shift 8.
pub const DIPLOMACY: u32 = 7;

/// One `StatWinEntry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub text: String,
    /// `flags & 2`: a letter a leader, the first the rightmost.
    pub letters: Vec<(usize, char)>,
    pub spot: Option<Spot>,
}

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
            (of, (x, y, WIDTH, y + face))
        });
        Line { spot, items }
    };
    rows.iter().rev().map(laid).collect()
}

#[cfg(test)]
pub(crate) mod tests;
