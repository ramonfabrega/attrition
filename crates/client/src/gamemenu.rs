//! **The game menu** (item 5697, `docs/CLIENT_INPUT.md` §162): the seven
//! items `MainMenu::go@00599e20` lays in an ordinary solo game, their order
//! and their rows' places, run whole on two packets, and the focus the
//! keys walk. The words are the install's, read at run time and held here
//! by their entry. The panel's width, its face and its colours are ours'.
use crate::hud::Rect;
use crate::overlay::{self, Painter};
use crate::window::modal::Answer;

/// The items, in the order the original adds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Return,
    /// Its window is not built: pressed, the menu closes.
    Options,
    Save,
    Load,
    /// Its window is not built: pressed, the menu closes.
    Tips,
    /// Asks question 3.
    Resign,
    /// Asks question 4, ctrl Q's own.
    Quit,
}

/// The menu's rows, top to bottom.
pub const ITEMS: [Item; 7] = [
    Item::Return,
    Item::Options,
    Item::Save,
    Item::Load,
    Item::Tips,
    Item::Resign,
    Item::Quit,
];

/// The title's entry of `Data/translated_strings.xml`, from 0.
const TITLE: usize = 2602;
/// Question 3's sentence, and question 4's in a solo game
/// (`Options::exec@007188c0`, `OPTION_RESIGN` and `OPTION_QUIT`; read).
const RESIGN_ASKED: usize = 2994;
const QUIT_ASKED: usize = 3002;

impl Item {
    /// The item's number, `MainMenuBase::add_item`'s and `result`'s.
    pub fn id(self) -> i32 {
        match self {
            Item::Return => 0,
            Item::Options => 1,
            Item::Save => 2,
            Item::Load => 3,
            Item::Tips => 6,
            Item::Resign => 4,
            Item::Quit => 9,
        }
    }

    /// Its words' entry of `Data/translated_strings.xml`, from 0.
    fn entry(self) -> usize {
        match self {
            Item::Return => 2603,
            Item::Options => 2604,
            Item::Save => 2605,
            Item::Load => 2606,
            Item::Tips => 2608,
            Item::Resign => 2610,
            Item::Quit => 2614,
        }
    }
}

/// The menu's words, read from an install; an item's own name in the code
/// stands where the install has none.
#[derive(Clone, Debug, Default)]
pub struct Words {
    title: String,
    items: [String; 7],
    resign: String,
    quit: String,
}

impl Words {
    pub fn read(install: &std::path::Path) -> Words {
        let all = rondata::help::translated_strings(install).unwrap_or_default();
        let at = |entry: usize, or: String| all.get(entry).cloned().unwrap_or(or);
        Words {
            title: at(TITLE, String::new()),
            items: ITEMS.map(|i| at(i.entry(), format!("{i:?}"))),
            resign: at(RESIGN_ASKED, format!("{:?}?", Item::Resign)),
            quit: at(QUIT_ASKED, format!("{:?}?", Item::Quit)),
        }
    }

    /// An item's words.
    pub fn item(&self, item: Item) -> &str {
        let at = ITEMS.iter().position(|&i| i == item);
        at.map_or("", |at| &self.items[at])
    }

    /// The standing question's sentence, and ours' word on its two keys,
    /// the button with the focus marked as a declaration's is.
    pub fn question(&self, resigning: bool, focus: Option<Answer>) -> String {
        let asked = if resigning { &self.resign } else { &self.quit };
        let mark = |a| if focus == Some(a) { "> " } else { "" };
        let (yes, no) = (mark(Answer::Yes), mark(Answer::No));
        format!("{asked}  {yes}ENTER YES  {no}ESC NO")
    }
}

/// The menu's words and its focus; whether it is open is `Input::menu`.
#[derive(Clone, Debug, Default)]
pub struct GameMenu {
    pub words: Words,
    /// **`Window::focus` under the menu**, a row of [`ITEMS`]. It opens on
    /// the first; a key the `~` console captures clears it, and nothing
    /// sets it again until the menu opens anew (run).
    pub focus: Option<usize>,
}

impl GameMenu {
    /// The item that has the focus.
    pub fn focused(&self) -> Option<Item> {
        self.focus.map(|at| ITEMS[at])
    }

    /// The focus to the next row, or the one before, round the ends. With
    /// none it stays none.
    pub fn walk(&mut self, back: bool) {
        let n = ITEMS.len();
        let by = if back { n - 1 } else { 1 };
        self.focus = self.focus.map(|at| (at + by) % n);
    }
}

/// The panel's width: ours', the original's being its text's.
const WIDTH: i32 = 360;
/// The title's height, and an item's row and its gap (run: items at 36, 76
/// and on to 276, each 32 high and 4 in from the sides, the menu
/// `40 n + 32` high).
const TITLE_H: i32 = 32;
const EDGE: i32 = 4;
const ROW: i32 = 32;
const STEP: i32 = 40;

/// The menu's panel, centred.
pub fn panel(size: (i32, i32)) -> Rect {
    let h = STEP * ITEMS.len() as i32 + TITLE_H;
    Rect {
        x: (size.0 - WIDTH) / 2,
        y: (size.1 - h) / 2,
        w: WIDTH,
        h,
    }
}

/// Each item and its button.
pub fn buttons(size: (i32, i32)) -> [(Item, Rect); 7] {
    let p = panel(size);
    let mut y = p.y + TITLE_H + EDGE;
    ITEMS.map(|item| {
        let r = Rect {
            x: p.x + EDGE,
            y,
            w: p.w - 2 * EDGE,
            h: ROW,
        };
        y += STEP;
        (item, r)
    })
}

/// The item under a pixel.
pub fn hit(size: (i32, i32), (x, y): (i32, i32)) -> Option<Item> {
    buttons(size)
        .into_iter()
        .find(|(_, r)| r.contains(x, y))
        .map(|(item, _)| item)
}

/// The menu drawn: the title, the seven rows, the focused one's border
/// whole and the hovered one lit.
pub fn paint(p: &mut Painter, size: (i32, i32), menu: &GameMenu, hover: Option<(i32, i32)>) {
    let scale = crate::hud::SCALE;
    let at = panel(size);
    let centred = |p: &mut Painter, r: Rect, text: &str| {
        let w = text.chars().count() as i32 * overlay::advance(scale);
        let (x, y) = (r.x + (r.w - w) / 2, r.y + (r.h - 7 * scale) / 2);
        p.text(x, y, text, scale, overlay::INK);
    };
    p.rect(at.x, at.y, at.w, at.h, overlay::PANEL);
    p.rect(at.x, at.y, at.w, scale, overlay::INK);
    p.rect(at.x, at.y + at.h - scale, at.w, scale, overlay::INK);
    let title = Rect { h: TITLE_H, ..at };
    centred(p, title, &menu.words.title);
    for (item, r) in buttons(size) {
        let hovered = hover.is_some_and(|(x, y)| r.contains(x, y));
        let (back, line) = if hovered {
            ([0.24, 0.28, 0.36], [0.98, 0.92, 0.55])
        } else {
            ([0.12, 0.14, 0.18], [0.45, 0.45, 0.50])
        };
        p.rect(r.x, r.y, r.w, r.h, back);
        p.rect(r.x, r.y, r.w, scale, line);
        if menu.focused() == Some(item) {
            let ink = overlay::INK;
            p.rect(r.x, r.y, r.w, scale, ink);
            p.rect(r.x, r.y + r.h - scale, r.w, scale, ink);
            p.rect(r.x, r.y, scale, r.h, ink);
            p.rect(r.x + r.w - scale, r.y, scale, r.h, ink);
        }
        centred(p, r, menu.words.item(item));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of `acts-menu-run1923b.tsv` on its 1920 by 1080 screen: the
    /// panel's top and bottom, and each item's number and its button's in
    /// the panel's client.
    #[test]
    fn the_rows_stand_where_the_original_lays_them() {
        let size = (1920, 1080);
        let p = panel(size);
        assert_eq!((p.y, p.y + p.h), (384, 696));
        let want = [
            (0, 36, 68),
            (1, 76, 108),
            (2, 116, 148),
            (3, 156, 188),
            (6, 196, 228),
            (4, 236, 268),
            (9, 276, 308),
        ];
        let ours = buttons(size).map(|(i, r)| (i.id(), r.y - p.y, r.y + r.h - p.y));
        assert_eq!(ours, want);
        for (item, r) in buttons(size) {
            assert_eq!(hit(size, (r.x + r.w / 2, r.y + r.h / 2)), Some(item));
        }
        assert_eq!(hit(size, (0, 0)), None);
        // Between two rows.
        assert_eq!(hit(size, (960, p.y + 72)), None);
        let mut painter = Painter::new(size);
        paint(&mut painter, size, &GameMenu::default(), Some((960, 540)));
        assert!(!painter.pos.is_empty());
    }
}
