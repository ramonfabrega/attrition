//! **The Options window over a game** (item 5735, `docs/CLIENT_INPUT.md`
//! §162.5, `docs/ORDERS.md` §42.5): `OptionsWin::exec@0082a6e0`, its Game
//! and Control tabs. The controls, their places and their words are read
//! from the install's `Data/optionswin.xml` at run time, which is what the
//! original lays them from; what each writes on OK is run
//! (`pass-1243/runner-5/opts2.py`). The tabs' names, the areas' faces and
//! every colour are ours'.
use crate::hud::Rect;
use crate::overlay::{self, Painter};
use rondata::commands::Command;
use rondata::prefs::{LeaderOption, Prefs};
use std::path::Path;

/// The window's six tabs, in the original's order (`OptionsWin::windows`).
/// Game and Control are built; Player is shut in a game (run).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Game,
    HotKeys,
    Control,
    Graphics,
    Sound,
    Player,
}

/// Every tab and the pane's element in the layout, where it is built.
const TABS: [(Tab, &str, Option<&str>); 6] = [
    (Tab::Game, "Game", Some("GAMEPANE")),
    (Tab::HotKeys, "Hot Keys", None),
    (Tab::Control, "Control", Some("CONTROLPANE")),
    (Tab::Graphics, "Graphics", None),
    (Tab::Sound, "Sound", None),
    (Tab::Player, "Player", None),
];

/// The window's three buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Ok,
    Reset,
    Cancel,
}

/// What the pointer is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Tab(Tab),
    Button(Button),
    /// A control, by its place in [`OptionsWin::controls`].
    Control(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A checkbox, its value 0 or 1.
    Check,
    /// A slider's ends and its caret's width.
    Slider { min: i32, max: i32, caret: i32 },
}

/// One control as the layout has it, and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub tab: Tab,
    pub name: String,
    /// The `id` that tells the boxes of one name apart, or −1.
    pub id: i32,
    pub words: String,
    /// Its place in the window.
    pub at: Rect,
    pub kind: Kind,
    pub value: i32,
}

/// The profile's fields the two tabs write that no other part of the
/// client holds: `message_length`, `scroll_speed` and `game_params[1][5]`,
/// the speed the next lobby opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub message_length: i32,
    pub scroll_speed: i32,
    pub speed: Option<i32>,
}

impl Default for Profile {
    /// `default_game@005d0220` and `default_mouse@005d01f0`.
    fn default() -> Profile {
        Profile {
            message_length: 5,
            scroll_speed: 6,
            speed: None,
        }
    }
}

/// The running game's words the window opens on and OK writes.
pub struct Game<'a> {
    pub prefs: &'a mut Prefs,
    pub verbosity: &'a mut i32,
    /// `TurnControl::speed`.
    pub speed: i32,
    /// `Game.info.difficulty`, read alone: DECISIONS 220 §5.
    pub difficulty: i32,
    /// The console's leader, the order's `who`.
    pub who: i32,
}

/// The profile's bit each lone check of the two tabs is (run, `opts2.py`).
const BITS: [(&str, u32); 15] = [
    ("advanced_menu", 0x2),
    ("friend_foe_color", 0x100),
    ("auto_transport", 0x4000),
    ("craft_as_group", 0x8000),
    ("research_progress_bars", 0x40),
    ("names_on_zoom_out", 0x4_0000),
    ("start_paused", 0x1_0000),
    ("auto_deploy", 0x8_0000),
    ("auto_all_clear", 0x80_0000),
    ("always_combine", 0x2_0000),
    ("record_games", 0x100_0000),
    ("left_click_interface", 0x400),
    ("one_click_garrison", 0x200),
    ("right_click_execute", 0x20),
    ("drag_military", 0x20_0000),
];

/// The leader's option's own bit of the four checks that are one.
const LEADER_BITS: [(&str, u8); 4] = [
    ("craft_as_group", 0x01),
    ("auto_transport", 0x02),
    ("auto_deploy", 0x08),
    ("auto_all_clear", 0x20),
];

/// The two groups whose boxes are one choice (`OptionsWinGame::
/// on_check_clicked@0082d050`): a press sets its own box and clears the
/// others, and never clears its own.
const CHOICES: [&str; 2] = ["auto_peasants", "building_stances"];

/// `OptionsWinGame::do_load` hides it; no person sees it.
const HIDDEN: &str = "disable_cross_network_play";

#[derive(Clone, Debug, Default)]
pub struct OptionsWin {
    pub open: bool,
    /// `current_pane`: the tab it last stood on, which it opens on again.
    pub tab: Tab,
    pub controls: Vec<Control>,
    buttons: Vec<(Button, String, Rect)>,
    /// The areas' titles and places.
    areas: Vec<(Tab, String, Rect)>,
    size: (i32, i32),
    first_tab: Rect,
    /// `Window::internal_capture`: what a press went down on.
    pub held: Option<Option<Spot>>,
    pub profile: Profile,
    /// **`MiscAccess::my_leader_option`**, the running game's staging
    /// record; `None` until the window first writes it in this game, when
    /// it is the profile's as the game's start left it.
    pub staged: Option<LeaderOption>,
}

impl OptionsWin {
    /// The window as the install lays it; with no layout to read it has no
    /// control and still opens and shuts.
    pub fn read(install: &Path) -> OptionsWin {
        let text = std::fs::read(install.join("Data/optionswin.xml")).unwrap_or_default();
        OptionsWin::laid(&String::from_utf8_lossy(&text))
    }

    fn laid(xml: &str) -> OptionsWin {
        let mut w = OptionsWin::default();
        // Where the walk stands: each open element's origin, and the step
        // its next child takes.
        struct Level {
            name: String,
            at: (i32, i32),
            step: i32,
            next: i32,
        }
        let mut open: Vec<Level> = Vec::new();
        let mut tab = None;
        for tag in tags(xml) {
            if let Some(name) = tag.strip_prefix('/') {
                let shut = open.pop();
                debug_assert!(shut.is_none_or(|l| l.name == name.trim()));
                if TABS.iter().any(|t| t.2 == Some(name.trim())) {
                    tab = None;
                }
                continue;
            }
            let (body, leaf) = match tag.strip_suffix('/') {
                Some(body) => (body, true),
                None => (tag, false),
            };
            let name = body.split_whitespace().next().unwrap_or("");
            let text = |key: &str| attribute(body, key).unwrap_or_default();
            let n = |key: &str| text(key).trim().parse::<i32>().unwrap_or(0);
            let origin = open.last().map_or((0, 0), |l| l.at);
            let place = |down: i32| Rect {
                x: origin.0 + n("left"),
                y: origin.1 + down + n("top"),
                w: n("width"),
                h: n("height"),
            };
            let mut level = Level {
                name: name.to_string(),
                at: origin,
                step: 0,
                next: 0,
            };
            match name {
                "OPTIONSWIN" => w.size = (n("width"), n("height")),
                "IFACERECT" if text("name") == "first_tab" => w.first_tab = place(0),
                "IFACETEX" if text("name") == "caret" => {
                    let last = w.controls.last_mut();
                    if let Some(Kind::Slider { caret, .. }) = last.map(|c| &mut c.kind) {
                        *caret = n("width");
                    }
                }
                "POSITIONING" => {
                    level.at = (origin.0 + n("x"), origin.1 + n("y"));
                    level.step = n("inc_y");
                }
                "AREA" => w.areas.extend(tab.map(|t| (t, text("title"), place(0)))),
                "BUTTON" if tab.is_none() => {
                    let button = match text("name").as_str() {
                        "ok" => Some(Button::Ok),
                        "reset" => Some(Button::Reset),
                        "cancel" => Some(Button::Cancel),
                        _ => None,
                    };
                    let laid = button.map(|b| (b, text("title"), place(0)));
                    w.buttons.extend(laid);
                }
                "CHECKBOX" | "SLIDER" => {
                    let down = open.last_mut().map_or(0, |l| {
                        l.next += l.step;
                        l.next - l.step
                    });
                    let kind = if name == "CHECKBOX" {
                        Kind::Check
                    } else {
                        Kind::Slider {
                            min: n("min"),
                            max: n("max"),
                            caret: 0,
                        }
                    };
                    let id = attribute(body, "id").and_then(|v| v.parse().ok());
                    if let Some(tab) = tab.filter(|_| text("name") != HIDDEN) {
                        w.controls.push(Control {
                            tab,
                            name: text("name"),
                            id: id.unwrap_or(-1),
                            words: text("title"),
                            at: place(down),
                            kind,
                            value: 0,
                        });
                    }
                }
                _ => {
                    if let Some(t) = TABS.iter().find(|t| t.2 == Some(name)) {
                        tab = Some(t.0);
                        level.at = (origin.0 + n("left"), origin.1 + n("top"));
                    }
                }
            }
            if !leaf {
                open.push(level);
            }
        }
        w
    }

    /// The window's place, centred (`Window::center`).
    fn panel(&self, size: (i32, i32)) -> Rect {
        Rect {
            x: (size.0 - self.size.0) / 2,
            y: (size.1 - self.size.1) / 2,
            w: self.size.0,
            h: self.size.1,
        }
    }

    /// Everything that takes the mouse on the open tab, on the screen.
    pub fn spots(&self, size: (i32, i32)) -> Vec<(Spot, Rect)> {
        let p = self.panel(size);
        let on = |r: Rect| Rect {
            x: p.x + r.x,
            y: p.y + r.y,
            ..r
        };
        let tab = |(n, t): (usize, &(Tab, &str, Option<&str>))| {
            let x = self.first_tab.x + n as i32 * self.first_tab.w;
            (
                Spot::Tab(t.0),
                on(Rect {
                    x,
                    ..self.first_tab
                }),
            )
        };
        let controls = self.controls.iter().enumerate();
        TABS.iter()
            .enumerate()
            .map(tab)
            .chain(
                self.buttons
                    .iter()
                    .map(|&(b, _, r)| (Spot::Button(b), on(r))),
            )
            .chain(
                controls
                    .filter(|(_, c)| c.tab == self.tab)
                    .map(|(n, c)| (Spot::Control(n), on(c.at))),
            )
            .collect()
    }

    pub fn hit(&self, size: (i32, i32), (x, y): (i32, i32)) -> Option<Spot> {
        let mut spots = self.spots(size).into_iter();
        spots.find(|(_, r)| r.contains(x, y)).map(|(s, _)| s)
    }

    /// The words a spot is drawn with.
    pub fn words(&self, spot: Spot) -> &str {
        match spot {
            Spot::Tab(t) => TABS.iter().find(|x| x.0 == t).map_or("", |x| x.1),
            Spot::Button(b) => {
                let of = self.buttons.iter().find(|x| x.0 == b);
                of.map_or("", |x| &x.1)
            }
            Spot::Control(n) => &self.controls[n].words,
        }
    }

    /// A tab pressed: whether it opened.
    pub fn turn(&mut self, tab: Tab) -> bool {
        let built = TABS.iter().any(|t| t.0 == tab && t.2.is_some());
        if built {
            self.tab = tab;
        }
        built
    }

    /// A check clicked.
    pub fn check(&mut self, at: usize) {
        let (name, id) = (self.controls[at].name.clone(), self.controls[at].id);
        if !CHOICES.contains(&name.as_str()) {
            self.controls[at].value ^= 1;
            return;
        }
        for c in self.controls.iter_mut().filter(|c| c.name == name) {
            c.value = i32::from(c.id == id);
        }
    }

    /// **The slider held follows the pointer** (`Slider::on_mouse_move
    /// @005411b0`): the nearest of its steps, held to its ends.
    pub fn slide(&mut self, size: (i32, i32), x: i32) {
        let left = self.panel(size).x;
        let Some(Some(Spot::Control(at))) = self.held else {
            return;
        };
        let c = &mut self.controls[at];
        if let Kind::Slider { min, max, caret } = c.kind {
            let run = (c.at.w - caret).max(1);
            let x = (x - left - c.at.x - caret / 2).clamp(0, run);
            let range = max - min;
            c.value = (run / range.max(1) / 2 + x) * range / run + min;
        }
    }

    /// The caret's left on a slider, in the window.
    fn caret(c: &Control) -> i32 {
        match c.kind {
            Kind::Check => c.at.x,
            Kind::Slider { min, max, caret } => {
                c.at.x + (c.at.w - caret) / (max - min).max(1) * (c.value - min)
            }
        }
    }

    fn value(&self, name: &str) -> Option<i32> {
        let mut all = self.controls.iter();
        all.find(|c| c.name == name).map(|c| c.value)
    }

    /// The id of the box set in one of [`CHOICES`].
    fn choice(&self, name: &str) -> Option<i32> {
        let mut all = self.controls.iter();
        all.find(|c| c.name == name && c.value != 0).map(|c| c.id)
    }

    fn put(&mut self, name: &str, value: i32) {
        for c in self.controls.iter_mut().filter(|c| c.name == name) {
            c.value = match c.kind {
                Kind::Check if c.id >= 0 => i32::from(c.id == value),
                Kind::Check => i32::from(value != 0),
                Kind::Slider { min, max, .. } => value.clamp(min, max),
            };
        }
    }

    /// **`do_load`'s arm in a game**: the leader's own controls open on the
    /// staging record, the speed on the clock's, the rest on the profile.
    pub fn load(&mut self, game: &Game) {
        let o = self.staged.unwrap_or_else(|| game.prefs.leader_option());
        self.staged = Some(o);
        for (name, bit) in BITS {
            self.put(name, i32::from(game.prefs.prefs & bit != 0));
        }
        for (name, bit) in LEADER_BITS {
            self.put(name, i32::from(o.ptr[0] & bit != 0));
        }
        self.put("auto_peasants", o.peasants);
        self.put("auto_peasants_timing", o.peasants_wait);
        self.put("building_stances", o.buildings);
        self.put("game_speed", game.speed);
        self.put("diff_level", game.difficulty);
        self.put("message_detail", *game.verbosity);
        self.put("message_duration", self.profile.message_length);
        self.put("scroll_speed", self.profile.scroll_speed);
    }

    /// `OptionsWin::exec`: opened on its last tab.
    pub fn exec(&mut self, game: &Game) {
        self.load(game);
        (self.open, self.held) = (true, None);
    }

    /// **OK** (`do_save`'s arm in a game, run): the profile written and the
    /// orders it sends, the speed's and then the leader's. The difficulty
    /// goes nowhere.
    pub fn save(&mut self, game: &mut Game) -> Vec<Command> {
        for (name, bit) in BITS {
            match self.value(name) {
                Some(0) => game.prefs.prefs &= !bit,
                Some(_) => game.prefs.prefs |= bit,
                None => {}
            }
        }
        let mut o = self.staged.unwrap_or_else(|| game.prefs.leader_option());
        for (name, bit) in LEADER_BITS {
            match self.value(name) {
                Some(0) => o.ptr[0] &= !bit,
                Some(_) => o.ptr[0] |= bit,
                None => {}
            }
        }
        // The mask's own word, which the last box read leaves (run).
        o.flags = if o.ptr[0] & 0x20 != 0 { 0 } else { 2 };
        o.peasants = self.choice("auto_peasants").unwrap_or(o.peasants);
        o.buildings = self.choice("building_stances").unwrap_or(o.buildings);
        let wait = self.value("auto_peasants_timing");
        o.peasants_wait = wait.unwrap_or(o.peasants_wait);
        game.prefs.peasants = o.peasants;
        game.prefs.buildings = o.buildings;
        game.prefs.peasants_wait = o.peasants_wait;
        self.staged = Some(o);
        if let Some(v) = self.value("message_detail") {
            *game.verbosity = v;
        }
        let p = self.profile;
        self.profile = Profile {
            message_length: self.value("message_duration").unwrap_or(p.message_length),
            scroll_speed: self.value("scroll_speed").unwrap_or(p.scroll_speed),
            speed: self.value("game_speed").or(p.speed),
        };
        let speed = self
            .value("game_speed")
            .map(|speed| Command::SpeedSet { speed });
        speed.into_iter().chain([o.issue(game.who)]).collect()
    }

    /// **Reset Defaults** on the open tab (read: `on_button_clicked
    /// @0082a250`, the two panes' `do_reset`): the window stays and the
    /// profile takes its defaults at once. The Game tab's sends the
    /// leader's options again; the Control tab's sends nothing.
    pub fn reset(&mut self, game: &mut Game) -> Vec<Command> {
        // `default_video`'s bits, whichever the tab.
        game.prefs.prefs = game.prefs.prefs & 0x7dbf_ffff | 0x200_0000;
        let mut orders = Vec::new();
        if self.tab == Tab::Game {
            *game.prefs = Prefs {
                prefs: game.prefs.prefs & 0xff6e_fefd | 0x0d0e_4045,
                ..Prefs::FRESH
            };
            *game.verbosity = 2;
            self.profile.message_length = Profile::default().message_length;
            self.profile.speed = Some(2);
            let o = game.prefs.leader_option();
            self.staged = Some(o);
            orders.push(o.issue(game.who));
        } else {
            game.prefs.prefs = game.prefs.prefs & 0xffff_f1df | 0x20_0000;
            self.profile.scroll_speed = Profile::default().scroll_speed;
        }
        // Only the open pane loads again: the other keeps what is set in it.
        let kept: Vec<i32> = self.controls.iter().map(|c| c.value).collect();
        self.load(game);
        for (c, was) in self.controls.iter_mut().zip(kept) {
            if c.tab != self.tab {
                c.value = was;
            }
        }
        orders
    }
}

/// The layout's tags without their brackets, its comments left out: a
/// control in a comment is no control.
pub(crate) fn tags(mut xml: &str) -> Vec<&str> {
    let mut out = Vec::new();
    while let Some(at) = xml.find('<') {
        xml = &xml[at + 1..];
        let end = if xml.starts_with("!--") { "-->" } else { ">" };
        let Some(to) = xml.find(end) else {
            break;
        };
        if !xml.starts_with(['!', '?']) {
            out.push(&xml[..to]);
        }
        xml = &xml[to + end.len()..];
    }
    out
}

/// An attribute's value, in either quote.
pub(crate) fn attribute(tag: &str, key: &str) -> Option<String> {
    let mut rest = tag;
    loop {
        let at = rest.find('=')?;
        let name = rest[..at].split_whitespace().last()?;
        let after = rest[at + 1..].trim_start();
        let quote = after.chars().next()?;
        let value = &after[1..];
        let to = value.find(quote)?;
        if name == key {
            return Some(value[..to].to_string());
        }
        rest = &value[to + 1..];
    }
}

/// The window drawn. Its places are the layout's; its faces, its colours
/// and where a title and a value stand are ours'.
pub fn paint(p: &mut Painter, size: (i32, i32), w: &OptionsWin, hover: Option<(i32, i32)>) {
    let at = w.panel(size);
    let ink = overlay::INK;
    let dim = [0.45, 0.45, 0.50];
    p.rect(at.x, at.y, at.w, at.h, overlay::PANEL);
    p.rect(at.x, at.y, at.w, 2, ink);
    p.rect(at.x, at.y + at.h - 2, at.w, 2, ink);
    for (_, title, r) in w.areas.iter().filter(|a| a.0 == w.tab) {
        let (x, y) = (at.x + r.x, at.y + r.y);
        for (dx, dy, dw, dh) in [
            (0, 0, r.w, 1),
            (0, r.h - 1, r.w, 1),
            (0, 0, 1, r.h),
            (r.w - 1, 0, 1, r.h),
        ] {
            p.rect(x + dx, y + dy, dw, dh, dim);
        }
        p.text(x + 6, y + 4, title, 1, ink);
    }
    let over = hover.and_then(|h| w.hit(size, h));
    for (spot, r) in w.spots(size) {
        let words = w.words(spot);
        let ty = r.y + (r.h - 7) / 2;
        match spot {
            Spot::Tab(_) | Spot::Button(_) => {
                let lit = over == Some(spot) || spot == Spot::Tab(w.tab);
                let built = match spot {
                    Spot::Tab(t) => TABS.iter().any(|x| x.0 == t && x.2.is_some()),
                    _ => true,
                };
                let back = if lit {
                    [0.24, 0.28, 0.36]
                } else {
                    [0.12, 0.14, 0.18]
                };
                p.rect(r.x + 1, r.y, r.w - 2, r.h, back);
                let wide = words.chars().count() as i32 * overlay::advance(1);
                let c = if built { ink } else { dim };
                p.text(r.x + (r.w - wide) / 2, ty, words, 1, c);
            }
            Spot::Control(n) => {
                let c = &w.controls[n];
                if let Kind::Slider { caret, .. } = c.kind {
                    p.rect(r.x, r.y + r.h / 2 - 1, r.w, 2, dim);
                    p.rect(at.x + OptionsWin::caret(c), r.y, caret, r.h, ink);
                    p.text(r.x + r.w + 8, ty, &c.value.to_string(), 1, ink);
                    continue;
                }
                let side = r.h.min(13);
                let y = r.y + (r.h - side) / 2;
                p.rect(r.x, y, side, side, dim);
                p.rect(r.x + 1, y + 1, side - 2, side - 2, overlay::PANEL);
                if c.value != 0 {
                    p.rect(r.x + 3, y + 3, side - 6, side - 6, ink);
                }
                p.text(r.x + side + 8, ty, words, 1, ink);
            }
        }
    }
}
