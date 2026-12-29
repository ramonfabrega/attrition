//! **The tips' window** (item 5736, `docs/CLIENT_INPUT.md` §162.5):
//! `IFaceTipWin`, which a solo game's first frame opens where the profile's
//! `show_tips` is set, and the game menu's Show Tips at any time. Its places
//! and words are the install's `Data/interface.xml`'s and its tips
//! `Data/help.xml`'s, both read as it first opens; what each key and button
//! writes is run (`pass-1242/runner-6/r5697b.py`). Its art is [`art`]'s.
mod art;

use crate::frame::left::write_l_ink;
use crate::hud::Rect;
use crate::optionswin::{attribute, tags};
use crate::selection::{PlateFace, SCROLL_PAD, Texels, layers_of};
use std::path::Path;

/// `tip_size` at 1280 wide and up: `georgia.ttf` at 18, 21 a line. Its
/// ascent and descent are [`crate::frame::market::LABEL_FACE`]'s.
const FACE: (&str, i32, i32, i32) = ("georgia.ttf", 18, 17, 21);
/// The title's entry of `Data/translated_strings.xml`, from 0.
const TITLE: usize = 2152;
/// The bullet's piece, `bullet_tex`: a bulleted line's words stand past it.
const BULLET: i32 = 17;
/// What a box that scrolls loses of its width to its bar.
const BAR: i32 = 24;
const WHITE: [u8; 3] = [255; 3];
/// A `[ ]` run's.
const GREEN: [u8; 3] = [0, 255, 0];

/// What takes the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// The box, "show tips at game start".
    Show,
    Previous,
    Next,
    Close,
}

/// The window as the install has it.
#[derive(Clone, Debug, Default)]
struct Laid {
    size: (i32, i32),
    title: (String, Rect),
    tip: Rect,
    spots: Vec<(Spot, String, Rect)>,
    /// `T0` and on, each its entry's lines; `num_tips` is their count.
    tips: Vec<Vec<String>>,
    face: Option<PlateFace>,
    art: Option<std::sync::Arc<art::Art>>,
}

/// One run of a line in one ink, at its left in the box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub x: i32,
    pub words: String,
    pub green: bool,
}

/// The window, and the profile's two words it reads and writes. The
/// profile lives as long as the client: ours writes no `Player.dat`.
#[derive(Clone, Debug)]
pub struct TipWin {
    /// `player_profile.show_tips`: a solo game opens on a tip.
    pub show: bool,
    /// `player_profile.tip_index`.
    pub index: i32,
    pub open: bool,
    /// The box as it stands, the profile's until the window shuts.
    pub checked: bool,
    /// `Window::internal_capture`: what a press went down on.
    pub held: Option<Option<Spot>>,
    /// Where the keyboard stands, the box as the window opens; no mouse
    /// moves it (run, `item-5751/tipmouse.py`).
    pub focus: Spot,
    laid: Option<Laid>,
    /// The tip shown, as laid in its box, and the first line drawn.
    pub lines: Vec<Vec<Run>>,
    pub top: usize,
    /// The box's text as pixels.
    ink: Option<Texels>,
}

impl Default for TipWin {
    /// `PlayerProfile::default_profile@005ceca0`.
    fn default() -> TipWin {
        TipWin {
            show: true,
            index: 0,
            open: false,
            checked: false,
            held: None,
            focus: Spot::Show,
            laid: None,
            lines: Vec::new(),
            top: 0,
            ink: None,
        }
    }
}

impl Laid {
    /// With a file that does not read the window has nothing in it, and
    /// still opens and shuts on its keys.
    fn read(install: &Path) -> Laid {
        let text = std::fs::read(install.join("Data/interface.xml")).unwrap_or_default();
        let text = String::from_utf8_lossy(&text);
        let mut w = Laid::parse(&text);
        let art = art::Art::load(install, &text).map_err(|e| eprintln!("the tips' window: {e}"));
        w.art = art.ok().map(std::sync::Arc::new);
        let words = rondata::help::translated_strings(install).unwrap_or_default();
        w.title.0 = words.get(TITLE).cloned().unwrap_or_default();
        if let Some(help) = rondata::help::Help::load(install) {
            let tip = |n| help.entry(&format!("TIPS/T{n}")).map(<[_]>::to_vec);
            w.tips = (0..).map_while(tip).collect();
        }
        let (file, ppem, ascent, height) = FACE;
        w.face = PlateFace::load_face(install, file, ppem, ascent, height).ok();
        w
    }

    fn parse(xml: &str) -> Laid {
        let mut w = Laid::default();
        let all = tags(xml).into_iter();
        let window = all
            .skip_while(|t| !t.starts_with("IFACETIPWIN "))
            .take_while(|t| *t != "/IFACETIPWIN");
        for tag in window {
            let name = attribute(tag, "name").unwrap_or_default();
            let at = |key: &str| attribute(tag, key).and_then(|v| v.trim().parse::<i32>().ok());
            let n = |key: &str| at(key).unwrap_or(0);
            // A far edge is given by its place, or by its gap from the
            // window's.
            let right = at("right").or(at("right_inverse").map(|v| w.size.0 - v));
            let rect = Rect {
                x: n("left"),
                y: n("top"),
                w: at("width").or(right.map(|r| r - n("left"))).unwrap_or(0),
                h: at("height")
                    .or(at("bottom").map(|b| b - n("top")))
                    .unwrap_or(0),
            };
            let spot = match name.as_str() {
                "tipwin" => {
                    w.size = (rect.w, rect.h);
                    None
                }
                "title" => {
                    w.title.1 = rect;
                    None
                }
                "tip" => {
                    w.tip = rect;
                    None
                }
                "showtips" => Some(Spot::Show),
                "prevtip" => Some(Spot::Previous),
                "nexttip" => Some(Spot::Next),
                "close" => Some(Spot::Close),
                _ => None,
            };
            let title = attribute(tag, "title").unwrap_or_default();
            w.spots.extend(spot.map(|s| (s, title, rect)));
        }
        w
    }
}

/// **An entry's lines laid at `width`** (`Buffer::write_strings`): broken at
/// the spaces, a bulleted one behind its bullet, `{ }` and `[ ]` told and
/// not drawn. A `{ }` run looks as the rest (run: one face, one colour), so
/// it is no run of its own.
pub fn lay(advance: impl Fn(char) -> i32, entry: &[String], width: i32) -> Vec<Vec<Run>> {
    let mut lines = Vec::new();
    for text in entry {
        let (left, text) = match text.strip_prefix("• ") {
            Some(rest) => (BULLET, rest),
            None => (0, text.as_str()),
        };
        // Each letter with its ink, the marks gone.
        let mut green = false;
        let mut letters = Vec::new();
        for c in text.chars() {
            match c {
                '[' => green = true,
                ']' => green = false,
                '{' | '}' => {}
                c => letters.push((c, green)),
            }
        }
        let first = lines.len();
        let mut line: Vec<(char, bool)> = Vec::new();
        let wide = |l: &[(char, bool)]| l.iter().map(|l| advance(l.0)).sum::<i32>();
        let mut rows = Vec::new();
        for word in letters.split(|l| l.0 == ' ') {
            let gap = if line.is_empty() { 0 } else { advance(' ') };
            if !line.is_empty() && left + wide(&line) + gap + wide(word) > width {
                rows.push(std::mem::take(&mut line));
            }
            if let Some(&(_, ink)) = line.last() {
                line.push((' ', ink && word.first().is_some_and(|l| l.1)));
            }
            line.extend(word);
        }
        rows.push(line);
        for row in rows {
            let mut x = left;
            let mut runs = Vec::new();
            for run in row.chunk_by(|a, b| a.1 == b.1) {
                let words: String = run.iter().map(|l| l.0).collect();
                let green = run[0].1;
                runs.push(Run { x, words, green });
                x += wide(run);
            }
            lines.push(runs);
        }
        if left > 0 {
            let bullet = Run {
                x: 0,
                words: "•".into(),
                green: false,
            };
            lines[first].insert(0, bullet);
        }
    }
    lines
}

impl TipWin {
    fn laid(&self) -> Option<&Laid> {
        self.laid.as_ref()
    }

    /// `num_tips`, the entries `init` counts.
    pub fn count(&self) -> i32 {
        self.laid().map_or(0, |w| w.tips.len() as i32)
    }

    /// **`IFaceTipWin::exec@008281b0`** and its `init`: the profile's tip,
    /// and the box as the profile has it.
    pub fn exec(&mut self, install: &Path) {
        self.laid.get_or_insert_with(|| Laid::read(install));
        (self.open, self.held, self.checked) = (true, None, self.show);
        self.focus = Spot::Show;
        self.load();
    }

    /// **`IFaceTipWin::load_tip`** (run, `pass-1243/runner-5/tips.py`): the
    /// entry `T<tip_index>`, from its top; an index with none leaves the box
    /// as it was.
    fn load(&mut self) {
        let Some(laid) = &self.laid else {
            return;
        };
        let at = usize::try_from(self.index).ok();
        let Some(tip) = at.and_then(|at| laid.tips.get(at)) else {
            return;
        };
        self.top = 0;
        if let Some(face) = &laid.face {
            let advance = |c| face.advance(c).unwrap_or(0);
            self.lines = lay(advance, tip, laid.tip.w);
            if self.lines.len() as i32 * face.height() > laid.tip.h {
                self.lines = lay(advance, tip, laid.tip.w - BAR);
            }
        }
        self.set();
    }

    /// The last line the box can stand on as its first.
    fn last_top(&self) -> usize {
        let rows = self.laid().map_or(0, |w| w.tip.h / FACE.3);
        self.lines.len().saturating_sub(rows as usize)
    }

    /// Ours' scroll: the wheel's notches, a line each.
    pub fn scroll(&mut self, by: i32) {
        let to = self.top as i32 + by;
        self.top = to.clamp(0, self.last_top() as i32) as usize;
        self.set();
    }

    /// The box's lines from `top`, as pixels on nothing.
    fn set(&mut self) {
        let laid = self.laid.as_ref();
        let Some((tip, face)) = laid.and_then(|w| Some((w.tip, w.face.as_ref()?))) else {
            return;
        };
        let (w, h) = (tip.w.max(0) as usize, tip.h.max(0) as usize);
        let rgba = vec![0; 4 * w * h];
        let mut t = Texels { w, h, rgba };
        for (n, line) in self.lines[self.top..].iter().enumerate() {
            for run in line {
                let ink = if run.green { GREEN } else { WHITE };
                let at = (run.x, n as i32 * face.height());
                write_l_ink(&mut t, face, at, &run.words, ink, Some((1, 1)));
            }
        }
        self.ink = Some(t);
    }

    /// **`on_button_clicked`** and **`on_key_click`** (run): Close, and
    /// Enter and Escape with it, keeps the box's word in the profile, steps
    /// `tip_index` round and shuts it; Previous and Next turn the tip.
    pub fn press(&mut self, spot: Spot) {
        let count = self.count().max(1);
        match spot {
            Spot::Show => self.checked = !self.checked,
            Spot::Close => {
                self.show = self.checked;
                self.index = if self.index + 1 >= count {
                    0
                } else {
                    self.index + 1
                };
                (self.open, self.held) = (false, None);
            }
            Spot::Previous | Spot::Next => {
                let by = if spot == Spot::Next { 1 } else { count - 1 };
                self.index = (self.index + by) % count;
                self.load();
            }
        }
    }

    /// **Tab and shift Tab** (run, `pass-1244/runner-6/tipkeys.py`): the
    /// box, Previous, Next, Close and round, the layout's order; the tip's
    /// scroll bar is no stop (`item-5751/tipmouse.py`).
    pub fn walk(&mut self, back: bool) {
        let Some(spots) = self.laid().map(|w| &w.spots) else {
            return;
        };
        let n = spots.len();
        let Some(at) = spots.iter().position(|s| s.0 == self.focus) else {
            return;
        };
        self.focus = spots[(at + if back { n - 1 } else { 1 }) % n].0;
    }

    /// The window's corner, centred (`Window::center`).
    fn corner(&self, size: (i32, i32)) -> (i32, i32) {
        let own = self.laid().map_or((0, 0), |w| w.size);
        ((size.0 - own.0) / 2, (size.1 - own.1) / 2)
    }

    /// Everything that takes the mouse, its words and its place on the
    /// screen.
    pub fn spots(&self, size: (i32, i32)) -> Vec<(Spot, &str, Rect)> {
        let (x, y) = self.corner(size);
        let on = |r: Rect| Rect {
            x: x + r.x,
            y: y + r.y,
            ..r
        };
        let all = self.laid().into_iter().flat_map(|w| &w.spots);
        all.map(|(s, words, r)| (*s, words.as_str(), on(*r)))
            .collect()
    }

    pub fn hit(&self, size: (i32, i32), (x, y): (i32, i32)) -> Option<Spot> {
        let mut all = self.spots(size).into_iter();
        all.find(|s| s.2.contains(x, y)).map(|s| s.0)
    }
}

/// **The window's layers**, over everything (item 5765): its art and its
/// words ([`TipWin::image`]), the control under `hover` lit, the game seen
/// through the ground as its page's alpha says. `civ` is the nation's page.
pub fn layers(
    size: (i32, i32),
    w: &TipWin,
    hover: Option<(i32, i32)>,
    civ: Option<&render::tga::Image>,
) -> Vec<crate::gpu::ScreenLayer> {
    let pointed = hover.and_then(|h| w.hit(size, h));
    let Some(image) = w.image(civ, pointed, true) else {
        return Vec::new();
    };
    let (x, y) = w.corner(size);
    let (x, y) = (x - SCROLL_PAD.0, y - SCROLL_PAD.1);
    let (x1, y1) = (x + image.w as i32, y + image.h as i32);
    layers_of(size, (x, x1, y, y1), |u, v| {
        Some(image.at((u - x) as usize, (v - y) as usize))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The marks are told and not drawn, a break is at a space, a bulleted
    /// line stands behind its bullet, and a word too wide stands alone. A
    /// letter is 10 wide.
    #[test]
    fn a_tip_s_lines_are_broken_at_its_spaces_and_its_marks_are_not_drawn() {
        let run = |x, words: &str, green| Run {
            x,
            words: words.into(),
            green,
        };
        let lay = |text: &str, width| lay(|_| 10, &[text.to_string()], width);
        assert_eq!(
            lay("ab {cd} [ef gh] i", 80),
            [
                vec![run(0, "ab cd ", false), run(60, "ef", true)],
                vec![run(0, "gh", true), run(20, " i", false)],
            ]
        );
        assert_eq!(
            lay("• ab cd", 40),
            [
                vec![run(0, "•", false), run(BULLET, "ab", false)],
                vec![run(BULLET, "cd", false)],
            ]
        );
        assert_eq!(
            lay("abcdef g", 30),
            [vec![run(0, "abcdef", false)], vec![run(0, "g", false)]]
        );
    }
}
