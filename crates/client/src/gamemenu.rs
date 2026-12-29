//! **The game menu** (items 5697 and 5713, `docs/CLIENT_INPUT.md` §162):
//! the items `MainMenu::go@00599e20` lays in each state of a solo game,
//! their order and their rows' places, run whole on two packets, the focus
//! the keys walk and the item the mouse holds. The words are the
//! install's, read at run time and held here by their entry. The panel's
//! width, its face and its colours are ours'.
use crate::hud::Rect;
use crate::overlay::{self, Painter};
use crate::window::modal::Answer;

/// The items a solo game's menu can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Return,
    /// Its window is not built: pressed, the menu closes.
    Options,
    Save,
    Load,
    /// `AchieveWin::exec`, the end window's statistics (F40). Its window is
    /// not built: pressed, the menu closes.
    Stats,
    /// Its window is not built: pressed, the menu closes.
    Tips,
    /// Asks question 3.
    Resign,
    /// Asks question 4, ctrl Q's own.
    Quit,
}

/// Every item, in the order the original adds them.
const ALL: [Item; 8] = [
    Item::Return,
    Item::Options,
    Item::Save,
    Item::Load,
    Item::Stats,
    Item::Tips,
    Item::Resign,
    Item::Quit,
];

/// What `MainMenu::go` asks of a solo game. A scenario, a campaign, a
/// tutorial and a network game have items and words of their own, which v1
/// has no game for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// `Game::semaphore[0] & 0x10`: a file is playing.
    pub playback: bool,
    /// `& 0x02`: the start's reveal.
    pub reveal: bool,
    /// `& 0x40`, the game decided, or the person's seat out of it.
    pub over: bool,
}

impl State {
    /// **The items laid in this state**, top to bottom (run, 14 states on
    /// two packets; item 5713, §162.6): a playback has no Save, Load or
    /// Resign, a game that is over no Resign, and either has Game Stats, as
    /// a revealed one has.
    fn items(self) -> Vec<Item> {
        let laid = |item: &Item| match item {
            Item::Save | Item::Load => !self.playback,
            Item::Stats => self.playback || self.reveal || self.over,
            Item::Resign => !self.playback && !self.over,
            Item::Return | Item::Options | Item::Tips | Item::Quit => true,
        };
        ALL.into_iter().filter(laid).collect()
    }
}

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
            Item::Stats => 5,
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
            Item::Stats => 3899,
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
    items: [String; 8],
    resign: String,
    quit: String,
}

impl Words {
    pub fn read(install: &std::path::Path) -> Words {
        let all = rondata::help::translated_strings(install).unwrap_or_default();
        let at = |entry: usize, or: String| all.get(entry).cloned().unwrap_or(or);
        Words {
            title: at(TITLE, String::new()),
            items: ALL.map(|i| at(i.entry(), format!("{i:?}"))),
            resign: at(RESIGN_ASKED, format!("{:?}?", Item::Resign)),
            quit: at(QUIT_ASKED, format!("{:?}?", Item::Quit)),
        }
    }

    /// An item's words.
    pub fn item(&self, item: Item) -> &str {
        let at = ALL.iter().position(|&i| i == item);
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

/// The menu's words, its items, its focus and the mouse's hold; whether it
/// is open is `Input::menu`.
#[derive(Clone, Debug, Default)]
pub struct GameMenu {
    pub words: Words,
    /// The rows, top to bottom, as the last opening laid them.
    pub items: Vec<Item>,
    /// **`Window::focus` under the menu**, a row of `items`. It opens on
    /// the first; a key the `~` console captures clears it, and nothing
    /// sets it again until the menu opens anew (run).
    pub focus: Option<usize>,
    /// What a press went down on, whichever mouse button's
    /// (`Window::internal_capture`): an item, or `Some(None)` the menu off
    /// them.
    pub held: Option<Option<Item>>,
}

impl GameMenu {
    /// The menu laid for the game's state, its focus on the first row
    /// (`MainMenuBase::exec@0059ac80`).
    pub fn open(&mut self, state: State) {
        self.items = state.items();
        (self.focus, self.held) = (Some(0), None);
    }

    /// The item that has the focus.
    pub fn focused(&self) -> Option<Item> {
        self.items.get(self.focus?).copied()
    }

    /// The focus to the next row, or the one before, round the ends. With
    /// none it stays none.
    pub fn walk(&mut self, back: bool) {
        let n = self.items.len().max(1);
        let by = if back { n - 1 } else { 1 };
        self.focus = self.focus.map(|at| (at + by) % n);
    }

    /// The menu's panel, centred.
    fn panel(&self, size: (i32, i32)) -> Rect {
        let h = STEP * self.items.len() as i32 + TITLE_H;
        Rect {
            x: (size.0 - WIDTH) / 2,
            y: (size.1 - h) / 2,
            w: WIDTH,
            h,
        }
    }

    /// Each item and its button.
    pub fn buttons(&self, size: (i32, i32)) -> Vec<(Item, Rect)> {
        let p = self.panel(size);
        let first = p.y + TITLE_H + EDGE;
        let row = |(&item, y)| {
            let r = Rect {
                x: p.x + EDGE,
                y,
                w: p.w - 2 * EDGE,
                h: ROW,
            };
            (item, r)
        };
        let tops = (first..).step_by(STEP as usize);
        self.items.iter().zip(tops).map(row).collect()
    }

    /// The item under a pixel.
    pub fn hit(&self, size: (i32, i32), (x, y): (i32, i32)) -> Option<Item> {
        self.buttons(size)
            .into_iter()
            .find(|(_, r)| r.contains(x, y))
            .map(|(item, _)| item)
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

/// The menu drawn: the title, the rows, the focused one's border
/// whole and the hovered one lit.
pub fn paint(p: &mut Painter, size: (i32, i32), menu: &GameMenu, hover: Option<(i32, i32)>) {
    let scale = crate::hud::SCALE;
    let at = menu.panel(size);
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
    for (item, r) in menu.buttons(size) {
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
        let mut menu = GameMenu::default();
        menu.open(State::default());
        let p = menu.panel(size);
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
        let place = |(i, r): (Item, Rect)| (i.id(), r.y - p.y, r.y + r.h - p.y);
        let ours: Vec<_> = menu.buttons(size).into_iter().map(place).collect();
        assert_eq!(ours, want);
        for (item, r) in menu.buttons(size) {
            assert_eq!(menu.hit(size, (r.x + r.w / 2, r.y + r.h / 2)), Some(item));
        }
        assert_eq!(menu.hit(size, (0, 0)), None);
        // Between two rows.
        assert_eq!(menu.hit(size, (960, p.y + 72)), None);
        let mut painter = Painter::new(size);
        paint(&mut painter, size, &menu, Some((960, 540)));
        assert!(!painter.pos.is_empty());
    }
}
