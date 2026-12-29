//! **The feedback line** (item 5685, `docs/CLIENT_INPUT.md` §155.4): what
//! `MessageWin::add_feedback@007e9ab0` holds and `MessageWin::on_redraw
//! @007ea640` draws, a line of text in a box under the banner.
//!
//! Every value was run on run1164's packet (`pass-1241/runner-3/`,
//! `feedback.py`; the camps' cells `pass-1240/runner-2/`). The sentences are
//! the install's, read at run time by their slot ([`Words::read`]).
//!
//! The setter is handed `RED` at every call here. It is stored and never
//! drawn: the line is white, and so ours keeps no colour.
//!
//! The instruction line (`MessageWin::add_instructions@007e9850`), which the
//! same function draws in the same box, is every armed option's (items 5718 and
//! 5754, §155.5). Not ours: the copy a modal diplomacy screen takes.
use super::left::{self, Crop, Fill, Piece, Span};
use crate::input::Arm;
use crate::selection::{PlateFace, Texels};
use sim::economy::caravan::NoTrade;
use sim::observe::Underfoot;

/// `feedback_duration` with a duration of −1: the profile's
/// `message_length` times 45, in `graphic_tick`s of 66 ms.
pub const DURATION: i64 = 45 * crate::minimap::pings::MESSAGE_LENGTH as i64;

/// `SoundGlobal::play(S_INVALID_ORDER)`, global sound 0x40, by its key in
/// `soundglobals.xml`.
pub const INVALID_ORDER: &str = "INVALID_ORDER";

/// `S_GARRISON_ORDER_ACK`, global sound 0x13c, TRANSFER's pick; and
/// `S_DISEMBARK_ACK`, 0xae, DISEMBARK's (item 5718, §32.16).
pub const GARRISON_ORDER_ACK: &str = "GARRISON_ORDER_ACK";
pub const DISEMBARK_ACK: &str = "DISEMBARK_ACK";

/// `S_UNIVERSITY_GATHER_ACK`, global sound 0xab, after a full University's
/// refusal of a Scholar (item 5732, §6.1).
pub const UNIVERSITY_GATHER_ACK: &str = "UNIVERSITY_GATHER_ACK";

/// `S_INVALID_TRADE`, global sound 0x11f, a refused trade's in place of
/// [`INVALID_ORDER`]; and `S_TRADE_ACK`, 0xad (item 5716, §157.4).
pub const INVALID_TRADE: &str = "INVALID_TRADE";
pub const TRADE_ACK: &str = "TRADE_ACK";

/// `S_ECON_CAP`, with the line of a gatherers' building armed at its good's
/// Commerce Cap (`Options::exec@007188c0` :1742; read, item 5754).
pub const ECON_CAP: &str = "ECON_CAP";

/// `feedback_size`'s face, as [`super::banner::CAPTION_FACE`]: Georgia
/// Bold at 16, its line 19.
pub const FACE: (&str, i32, i32, i32) = ("georgiab.ttf", 16, 15, 19);

/// The first line's top.
pub const TOP: i32 = 45;

/// What the box stands out from the text: at the sides, and above and below.
pub const OUT: (i32, i32) = (8, 4);

/// **`translated_strings.xml`'s slots** of the lines (`loc_str_array`, 20
/// bytes an entry), in [`Words`]' order: no war's four, the full camp's, the
/// camps' five, the repair's two, the garrison pick's three, TRANSFER's and
/// DISEMBARK's instructions, the University's to a Citizen, a refused
/// trade's four, a building's press past its planes' reach, on a
/// University and on itself, and the other instructions, by slot.
pub const SLOTS: [usize; 42] = [
    687, 1218, 1217, 1216, 692, 695, 696, 697, 699, 698, 2954, 694, 1645, 1644, 1643, 2989, 2990,
    693, 683, 684, 685, 686, 689, 690, 691, 2969, 2971, 2972, 2973, 2974, 2975, 2976, 2979, 2980,
    2983, 2985, 2987, 2988, 2991, 2992, 3015, 3016,
];

/// The key that opens the diplomacy screen, which the first line names.
const DIPLOMACY_KEY: &str = "F9";

/// **The lines' words**, read from an install.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// [`SLOTS`]' entries; empty without an install, and then nothing is
    /// drawn.
    lines: Vec<String>,
    /// The buildings' names, by type.
    pub builds: Vec<String>,
}

/// A line the person is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// `Console::tell_no_war@007cb6e0`.
    NoWar(NoWar),
    /// The camp of the ground, or the one pressed, has no room: the
    /// building's type.
    Full(usize),
    /// The gatherers go to the camp of a forest or a mountain.
    Goes(Underfoot),
    /// The ground has no camp.
    Build(Underfoot),
    /// The Repair pick on a foreigner's land (`Options::picked_spot
    /// @00721c40`; item 5701, §32.10.6).
    RepairPicked,
    /// The right press there (`Console::execute_at_cursor@007c6630` :1206):
    /// the same words with no full stop.
    RepairPressed,
    /// The garrison pick refused (item 5703, §23.6).
    Garrison(NoRoom),
    /// A Citizen's press on a University (item 5715, §6.1).
    Study,
    /// A trader's press refused (`Console::verify_trade@007c4fa0`; item 5716,
    /// §157.4), with the name of the technology another's city wants.
    NoTrade(NoTrade, String),
    /// A loaded Airbase's or silo's press on an enemy past its reach (item
    /// 5729, §155.4).
    NoReach,
    /// A city's press on a University of its slot's own.
    Scholars,
    /// A building's press on itself, or on another of the selection.
    Inside,
}

impl Said {
    pub fn no_trade(no: NoTrade, sim: &sim::Sim) -> Said {
        let tree = &sim.tables.tech_tree;
        let wants = (tree.roles.ally_caravan_preq).and_then(|t| tree.types.get(t));
        Said::NoTrade(no, wants.map(|t| t.name.clone()).unwrap_or_default())
    }
}

/// **Why a garrison pick orders nothing**: `Options::picked_spot@00721c40`'s
/// garrison limit of 0, then `GroupData::test_garrison@0070b320`'s three
/// lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoRoom {
    /// The building holds nobody: the sound, and no line.
    HoldsNone,
    /// The first member admitted does not fit.
    Full,
    /// None is admitted, and one could enter a city, a Tower or a Fort
    /// (`unit_flags & 0x1800`): a site has this too.
    NotHere,
    /// None is admitted, and none could.
    Never,
}

/// `tell_no_war`'s four texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoWar {
    /// War is allowed, and none is declared.
    Declare,
    /// Rush rules 1 to 7: not before that age, by name.
    Until(String),
    /// Rush rules 8: never.
    Never,
    /// Rush rules past 8: not before their minutes have run.
    Timer,
}

impl NoWar {
    /// The text by `GameOptions::rush_rules`, the leaders' highest age and
    /// the frame, the last two [`sim::Sim::war_allowed`]'s.
    pub fn of(sim: &sim::Sim) -> NoWar {
        if sim.war_allowed() {
            return NoWar::Declare;
        }
        match sim.ai.lobby.rush_rules {
            8 => NoWar::Never,
            9.. => NoWar::Timer,
            age => {
                let tree = &sim.tables.tech_tree;
                let name = usize::try_from(age - 1)
                    .ok()
                    .and_then(|i| *tree.ages.get(i)?)
                    .and_then(|t| Some(tree.types.get(t)?.name.clone()));
                NoWar::Until(name.unwrap_or_default())
            }
        }
    }
}

impl Words {
    pub fn read(install: &std::path::Path, builds: Vec<String>) -> Words {
        let all = rondata::help::translated_strings(install).unwrap_or_default();
        let lines = SLOTS.iter().map_while(|&s| all.get(s).cloned()).collect();
        Words { lines, builds }
    }

    /// The text of `said`; `None` without the install's words, and for a
    /// line the original has not (a well with room says nothing).
    pub fn text(&self, said: &Said) -> Option<String> {
        let line = |i: usize| self.lines.get(i).cloned();
        match said {
            Said::NoWar(NoWar::Declare) => Some(line(0)?.replace("$HOTKEY0", DIPLOMACY_KEY)),
            Said::NoWar(NoWar::Until(age)) => Some(line(1)?.replace("$CLASSICALAGE0", age)),
            Said::NoWar(NoWar::Never) => line(2),
            Said::NoWar(NoWar::Timer) => line(3),
            Said::Full(ty) => Some(line(4)?.replace("$BUILDINGNAME0", self.builds.get(*ty)?)),
            Said::Goes(Underfoot::Tree) => line(5),
            Said::Goes(Underfoot::Mountain) => line(6),
            Said::Goes(Underfoot::Oil) => None,
            Said::Build(Underfoot::Tree) => line(7),
            Said::Build(Underfoot::Mountain) => line(8),
            Said::Build(Underfoot::Oil) => line(9),
            Said::RepairPicked => line(10),
            Said::RepairPressed => line(11),
            Said::Garrison(NoRoom::HoldsNone) => None,
            Said::Garrison(NoRoom::Full) => line(12),
            Said::Garrison(NoRoom::NotHere) => line(13),
            Said::Garrison(NoRoom::Never) => line(14),
            Said::Study => line(17),
            Said::NoTrade(NoTrade::Enemy, _) => line(18),
            Said::NoTrade(NoTrade::Unlearned, tech) => Some(line(19)?.replace("$TECHNAME0", tech)),
            Said::NoTrade(NoTrade::NoneMine, _) => line(20),
            Said::NoTrade(NoTrade::Full, _) => line(21),
            Said::NoReach => line(22),
            Said::Scholars => line(23),
            Said::Inside => line(24),
        }
    }

    /// What the person is asked for once `arm` is armed: `None` without the
    /// install's words, and for an option of no line. `flies` is an attack by
    /// aircraft alone ([`crate::input::Input::flies_attack`]), and `capped` the
    /// name of a gatherers' building's good at its Commerce Cap.
    pub fn asks(&self, arm: Arm, flies: bool, capped: Option<&str>) -> Option<String> {
        use crate::input as i;
        let slot = match arm {
            Arm::Site(_) if capped.is_some() => 3015,
            Arm::Site(_) => 3016,
            Arm::Craft(0x275) => 2969,
            Arm::Craft(0x276) => 2972,
            Arm::Craft(0x27f) => 2971,
            Arm::Craft(0x280) => 2973,
            Arm::Craft(i::PARADROP) => 2974,
            Arm::Craft(_) => 2975,
            Arm::Garrison => 2976,
            Arm::Pick(i::OPTION_REPAIR) => 2987,
            Arm::Pick(i::OPTION_PATROL) => 2983,
            Arm::Pick(i::OPTION_MOVE_TO) => 2979,
            Arm::Pick(i::OPTION_ATTACK_TO) if flies => 2988,
            Arm::Pick(i::OPTION_ATTACK_TO) => 2980,
            Arm::Pick(i::OPTION_ATTACK_GROUND) => 2991,
            Arm::Pick(i::OPTION_AIRSTRIKE) => 2988,
            Arm::Pick(i::OPTION_TRANSFER) => 2989,
            Arm::Pick(i::OPTION_DISEMBARK) => 2990,
            Arm::Pick(i::OPTION_GATHER) => 2985,
            Arm::Pick(i::OPTION_PING) => 2992,
            Arm::Pick(_) => return None,
        };
        let line = self.lines.get(SLOTS.iter().position(|&s| s == slot)?)?;
        Some(line.replace("$RESOURCENAME0", capped.unwrap_or_default()))
    }
}

/// **The line that stands**: `feedback_message`, `feedback_clock` and
/// `feedback_duration`, with the words it is made of and the sounds the
/// window has yet to play.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feedback {
    pub words: Words,
    pub text: String,
    pub clock: i64,
    pub duration: i64,
    /// `instructions_message`, empty where none stands. It has no clock, and
    /// is drawn where no feedback line is.
    pub asks: String,
    /// [`INVALID_ORDER`] once a line said, and a pick's own, until the window
    /// plays it.
    pub sounds: Vec<&'static str>,
}

impl Feedback {
    /// `add_feedback(text, −1, RED)` at `graphic_tick` `tick`, with
    /// `S_INVALID_ORDER`: it takes the place of whatever stood.
    pub fn say(&mut self, said: &Said, tick: i64) {
        self.sounds.push(match said {
            Said::NoTrade(..) => INVALID_TRADE,
            _ => INVALID_ORDER,
        });
        if let Some(text) = self.words.text(said) {
            (self.text, self.clock, self.duration) = (text, tick, DURATION);
            self.asks.clear();
        }
    }

    /// `add_instructions` as an option is armed: it empties the feedback
    /// line, as that empties it.
    pub fn instruct(&mut self, line: Option<String>) {
        self.clear();
        self.asks = line.unwrap_or_default();
    }

    /// Both lines emptied, as `Options::reset@0072c040`, `Options::set_mode`,
    /// `Options::exec`'s common block and `picked_spot`'s head empty them.
    pub fn empty(&mut self) {
        self.clear();
        self.asks.clear();
    }

    /// `MessageWin::clear_feedback@007e97e0`: the instruction line stands.
    pub fn clear(&mut self) {
        self.text.clear();
        (self.clock, self.duration) = (0, 0);
    }

    /// The line `on_redraw` draws at `tick`: through the last of its ticks,
    /// with no fade, and not the one after.
    pub fn standing(&self, tick: i64) -> Option<&str> {
        (!self.text.is_empty() && self.duration > 0 && tick - self.clock <= self.duration)
            .then_some(self.text.as_str())
    }
}

/// **Where a line stands** on a window `width` wide: its text's corner, its
/// lines and the box round them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laid {
    pub at: (i32, i32),
    pub lines: Vec<String>,
    pub span: Span,
}

/// The line laid out: wrapped at half the window, centred by its width and
/// one more. With the mini library open the original's stands 55 lower; ours
/// has no such window (§155.5).
pub fn lay(face: &PlateFace, text: &str, width: i32) -> Option<Laid> {
    let half = width / 2;
    let w = face.text_width(text)?.min(half) + 1;
    let lines = super::selected::wrap(face, text, half);
    let at = ((width - w) / 2, TOP);
    let bottom = TOP + face.height() * lines.len() as i32;
    let span = (at.0 - OUT.0, TOP - OUT.1, at.0 + w + OUT.0, bottom + OUT.1);
    Some(Laid { at, lines, span })
}

/// **The box's nine `scroll` pieces**: `<IFACERENDERMANAGER>`'s crops of
/// `TEX_CIV`, row by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scroll([Crop; 9]);

impl Scroll {
    pub fn parse(xml: &str) -> Result<Scroll, String> {
        let body = left::block(xml, "<IFACERENDERMANAGER", "</IFACERENDERMANAGER>")?;
        let crops: Vec<Crop> = left::tags(body)
            .into_iter()
            .filter(|t| crate::selection::attr(t, "name") == Some("scroll"))
            .map(|t| left::named_tex(&[t], "scroll"))
            .collect::<Result<_, _>>()?;
        let n = crops.len();
        crops
            .try_into()
            .map(Scroll)
            .map_err(|_| format!("interface.xml: {n} scroll pieces, not nine"))
    }

    /// The box over `span`: the corners as they are, the sides and the
    /// middle tiled from their first texel and cut at the far edge.
    pub fn pieces(&self, (l, t, r, b): Span) -> Vec<Piece> {
        let (first, last) = (self.0[0], self.0[8]);
        let xs = [l, l + first.2 as i32, r - last.2 as i32, r];
        let ys = [t, t + first.3 as i32, b - last.3 as i32, b];
        (0..9)
            .map(|i| Piece {
                crop: self.0[i],
                span: (xs[i % 3], ys[i / 3], xs[i % 3 + 1], ys[i / 3 + 1]),
                fill: Fill::Tile,
            })
            .collect()
    }
}

/// **The box and its text painted**: the picture, whose corner is
/// `laid.span`'s. White, a feedback line's over a black shadow one right and
/// one down, an instruction's with none.
pub fn compose(
    scroll: &Scroll,
    atlas: &render::tga::Image,
    face: &PlateFace,
    laid: &Laid,
    shadow: bool,
) -> Result<Texels, String> {
    let (l, t, r, b) = laid.span;
    let mut p = left::compose((r - l, b - t), &scroll.pieces((0, 0, r - l, b - t)), atlas)?;
    for (i, line) in laid.lines.iter().enumerate() {
        let at = (laid.at.0 - l, laid.at.1 - t + face.height() * i as i32);
        left::write_l_ink(&mut p, face, at, line, [255; 3], shadow.then_some((1, 1)));
    }
    Ok(p)
}

#[cfg(test)]
mod tests;
