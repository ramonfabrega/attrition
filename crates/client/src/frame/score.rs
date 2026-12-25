//! **The score list** (item 5566, `docs/CLIENT_INPUT.md` §136): `StatWin`'s
//! page at `stat_mode` 0, the page of a fresh profile. A line a leader, its
//! columns laid from the window's right edge leftward, and each line's
//! rectangle, which takes the mouse.
//!
//! `StatWin::setup_normal_entries@007ecc40` writes and orders the entries,
//! `calc_column_widths@007eff90` measures the columns, and
//! `draw_normal_stats@007ebd20` lays them from the last entry up. The
//! window is the military page's ([`super::tally`]). The columns, the
//! strings, the order and the rectangles are held to the original's own
//! `on_redraw`, run on 217 packets (`tools/recomp/score_list.py`).

use super::left::{Crop, over, stretched, write_cent_ink, write_l_ink};
use super::tally::{BOTTOM_MARGIN, INSET, WIDTH, origin};
use crate::selection::{PlateFace, Texels};

/// `player_profile.prefs.stat_mode` at a fresh profile
/// (`PlayerProfile::default_profile@005ceca0`): this page.
pub const DEFAULT_MODE: u32 = 0;
/// The capture lanes' profile's, the military page of the photographs.
pub const PHOTOGRAPH_MODE: u32 = 1;

/// The gap after each column.
const GAP: i32 = 5;
/// The gap over a team's first line.
const TEAM_GAP: i32 = 9;
/// The wonder icon's tag in a string, `icon_texs.xml`'s 46th.
const WONDER: &str = "#ICON46";
/// Its place in the file, from one: `Buffer::icon_texs`' 46 on run2886's
/// packet is (100, 19) to (117, 36), and the file's next is `mvp`.
const WONDER_AT: usize = 46;
/// What `Font::get_width@0053e460` adds to an icon's own width.
const ICON_PAD: i32 = 4;

/// One leader as the page reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Leader {
    pub who: usize,
    pub name: String,
    /// `leader_flags & 0x10`: its nation was rolled, not chosen.
    pub rolled: bool,
    /// `leader_flags & 4`: a person plays it.
    pub person: bool,
    /// `leader_flags & 0x40`: the line is struck through.
    pub defeated: bool,
    /// Bit 0 of the seat's word toward it (`+0x94`): the two have met.
    pub met: bool,
    pub score: i32,
    pub team_score: i32,
    /// `LeaderData::get_team`.
    pub team: i32,
    /// `+0x7dc` is 6 or 7: it resigned, or its connection was lost.
    pub left: bool,
    /// Its team's share of the land, in whole hundredths.
    pub share: i32,
    /// Its own `territory`, and `get_team_terr`, in cells.
    pub land: (i32, i32),
    /// `get_economic` and `get_team_economic`.
    pub income: (i32, i32),
    pub wonders: i32,
    pub age: usize,
    /// Its next age is queued.
    pub advancing: bool,
    /// The four counts a playback of a revealed game shows.
    pub techs: Option<String>,
    /// Its `diplos` toward each slot, and each slot's toward it.
    pub stands: Vec<(i32, i32)>,
    /// Its nation's name, the diplomacy page's.
    pub tribe: String,
}

impl Leader {
    /// It has a letter on each line: in play (`leader_flags & 2`), or gone
    /// by its own hand or its connection's (`draw_normal_stats@007ebd20`
    /// :197, and the diplomacy page's loop, `on_redraw@007f0e70` :132).
    pub(super) fn lettered(&self) -> bool {
        !self.defeated || self.left
    }

    pub(super) fn allied(&self, l: usize) -> bool {
        l == self.who || self.stands.get(l) == Some(&(2, 2))
    }

    /// One whose nation was rolled and whom the seat, of `own_team`, has
    /// not met: its name, which would tell the nation, is kept back. A
    /// person's never is (`setup_normal_entries@007ecc40` :177, item 5620).
    pub(super) fn hidden(&self, rules: Rules, own_team: Option<i32>) -> bool {
        self.rolled
            && !self.person
            && self.who != rules.seat
            && Some(self.team) != own_team
            && !self.met
            && rules.team_style != 3
    }

    /// What it is to `l`: itself, `is_ally`, `is_peace`, or neither.
    pub(super) fn letter(&self, l: usize) -> char {
        match self.stands.get(l).copied().unwrap_or_default() {
            _ if l == self.who => '*',
            (2, 2) => 'A',
            (a, b) if a != 0 && b != 0 => 'P',
            _ => 'W',
        }
    }
}

/// The game's own words the page asks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    pub seat: usize,
    /// `Game::semaphore[0] & 0x80` ([`sim::Sim::is_team_game`]).
    pub team_game: bool,
    pub team_style: i32,
    pub starting: i32,
    pub ending: i32,
    pub victory: i32,
}

impl Rules {
    /// The styles whose lines carry a letter a leader.
    pub(super) fn lettered(self) -> bool {
        matches!(self.team_style, 0 | 7 | 8 | 11)
    }
}

/// One line's strings, `StatWinEntry2`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub who: usize,
    pub defeated: bool,
    pub name: String,
    pub age: String,
    pub techs: String,
    pub land: String,
    pub score: String,
    pub team_score: String,
    pub income: String,
    pub team_income: String,
    pub wonder: String,
    /// The line has letters, if none is left to have one, and no gradient.
    pub lettered: bool,
    /// A letter a leader in the game: its slot, and what the line's leader
    /// is to it.
    pub letters: Vec<(usize, char)>,
}

/// `Game::say_age@00592be0`.
fn say_age(n: usize) -> &'static str {
    ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"][n.min(7)]
}

/// **`setup_normal_entries`**: the entries, the first at the top. By the
/// team's score and then the team, most first, and in one team by the
/// leader's own; under `victory` 7 by the land, both counts raw (:103), and
/// under 8 by the income (:111).
///
/// The score, the strike and the letters are one arm's (:353 to :401): under
/// 8 the income stands in the score's place, under 9 nothing does, and
/// neither page has a letter or a line through it.
pub fn entries(rules: Rules, leaders: &[Leader]) -> Vec<Entry> {
    let own_team = leaders.iter().find(|l| l.who == rules.seat).map(|l| l.team);
    let mut order: Vec<&Leader> = leaders.iter().collect();
    order.sort_by_key(|l| {
        let of = |team: i32| team.wrapping_mul(8).wrapping_add(l.team);
        std::cmp::Reverse(match rules.victory {
            7 => (of(l.land.1), l.land.0),
            // The team *times* its income (`0x7ecdb0`, an `imul`), so team
            // 0's leaders stand under every other's.
            8 => (l.team.wrapping_mul(l.income.1).wrapping_mul(8), l.income.0),
            _ => (of(l.team_score), l.score),
        })
    });
    let of = |l: &&Leader| {
        let mut age = String::new();
        if rules.starting < rules.ending {
            age.push_str(say_age(l.age));
            if l.advancing {
                age.push('-');
                age.push_str(say_age(l.age + 1));
            }
        }
        let scored = !matches!(rules.victory, 8 | 9);
        let lettered = scored && rules.lettered();
        let number = |shown: bool, n: i32| match shown {
            true => n.to_string(),
            false => String::new(),
        };
        let earns = rules.victory == 8;
        Entry {
            who: l.who,
            defeated: scored && l.defeated,
            lettered,
            name: if l.hidden(rules, own_team) {
                "Computer"
            } else {
                &l.name
            }
            .to_string(),
            age,
            techs: l.techs.clone().unwrap_or_default(),
            land: match rules.victory {
                0 | 1 | 7 => format!("{}%", l.share),
                _ => String::new(),
            },
            score: number(scored, l.score),
            team_score: number(scored && rules.team_game, l.team_score),
            income: number(earns, l.income.0),
            team_income: number(earns && rules.team_game, l.income.1),
            wonder: match rules.victory {
                0 | 1 | 6 if l.wonders != 0 => format!("{} {WONDER}", l.wonders),
                _ => String::new(),
            },
            letters: leaders
                .iter()
                .filter(|m| lettered && m.lettered())
                .map(|m| (m.who, l.letter(m.who)))
                .collect(),
        }
    };
    order.iter().map(of).collect()
}

/// What a line lays, each at its corner in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// White over a black shadow.
    Text(i32, i32, String),
    /// A letter centred in a column so wide, in its leader's text colour.
    Letter(i32, i32, i32, char, usize),
    /// The two pointers, the second in the leader's unit colour.
    Pointer(i32, i32, usize),
    /// The gradient behind the name, to the window's edge: its left, its
    /// top and its height, in the leader's neon.
    Glow(i32, i32, i32, usize),
    /// The groups page's picture: its corner and its number.
    Picture(i32, i32, i32),
    /// The red line through a defeated leader's.
    Strike(i32, i32),
}

/// What a line's `Spot` is of, its `kind` and its `who`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Kind 0, a leader's line.
    Leader(usize),
    /// Kind 1, a line of the groups page: its slot, `who × 18` and the key.
    Group(u16),
    /// Kind 2, a line of the technology page: the building type's record,
    /// none for the heading's.
    Upgrades(Option<usize>),
}

/// A line laid: its `Spot` in the window's pixels, left, top, right and
/// bottom, where it has one, and what it draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub spot: Option<(Spot, (i32, i32, i32, i32))>,
    pub items: Vec<Item>,
}

/// An entry's string for one column.
type Column = fn(&Entry) -> &str;

/// **`draw_normal_stats`' layout** in a window `h` high, the lowest line
/// first. `width` is `Buffer::text_width`, `face` the face's height and
/// `pointer` the pointer's size. `teamed` is `LeaderData::is_team` of a
/// line's leader and the one above it, asked in a game with teams,
/// `team_game`.
pub fn lay(
    entries: &[Entry],
    h: i32,
    width: &dyn Fn(&str) -> i32,
    face: i32,
    pointer: (i32, i32),
    team_game: bool,
    teamed: &dyn Fn(usize, usize) -> bool,
) -> Vec<Line> {
    let widest = |f: Column| entries.iter().map(|e| width(f(e))).max().unwrap_or(0);
    let names = widest(|e| &e.name);
    // The income's pair and the score's, the team's first, and what stands
    // before each number.
    let pairs: [(&str, Column, Column); 2] = [
        ("+", |e| &e.team_income, |e| &e.income),
        ("", |e| &e.team_score, |e| &e.score),
    ];
    let pairs = pairs.map(|(sign, team, own)| (sign, (widest(team), team), (widest(own), own)));
    let columns: [(i32, Column); 3] = [
        (widest(|e| &e.land), |e| &e.land),
        (widest(|e| &e.techs), |e| &e.techs),
        (widest(|e| &e.age), |e| &e.age),
    ];
    let letter = ["*", "A", "P", "W"]
        .map(width)
        .into_iter()
        .max()
        .unwrap_or(0);
    let step = face.max(pointer.1);
    let mut y = h - step - INSET;
    let mut out = Vec::new();
    for (i, e) in entries.iter().enumerate().rev() {
        let mut items = Vec::new();
        let mut x = WIDTH - INSET;
        for &(who, c) in e.letters.iter().rev() {
            x -= letter;
            items.push(Item::Letter(x, y, letter, c, who));
        }
        if e.lettered {
            x -= GAP;
        }
        let mut text = |x: i32, s: &str| {
            if !s.is_empty() {
                items.push(Item::Text(x - width(s), y, s.to_string()));
            }
        };
        for (sign, team, own) in pairs {
            if team.0 == 0 && own.0 == 0 {
                continue;
            }
            if team_game {
                text(x, &format!("{sign}{}", team.1(e)));
                x -= GAP + width(sign) + team.0;
                text(x, "/");
                x -= GAP + width("/");
            }
            text(x, &format!("{sign}{}", own.1(e)));
            x -= GAP + width(sign) + own.0;
        }
        for (w, of) in columns {
            if w > 0 {
                text(x, of(e));
                x -= GAP + w;
            }
        }
        x -= pointer.0;
        let at = (x, (face - pointer.1) / 2 + y);
        items.push(Item::Pointer(at.0, at.1, e.who));
        x -= GAP;
        if !e.lettered {
            items.push(Item::Glow(x - names, y + 1, face - 2, e.who));
        }
        let mut name = e.name.clone();
        if !e.wonder.is_empty() {
            name.push_str(&format!(" ({})", e.wonder));
        }
        x -= width(&name);
        items.push(Item::Text(x, y, name));
        if e.defeated {
            items.push(Item::Strike(x, face / 2 + y));
        }
        let spot = Some((Spot::Leader(e.who), (x, y + 1, WIDTH, y + face - 1)));
        out.push(Line { spot, items });
        y -= step;
        if team_game && i > 0 && !teamed(e.who, entries[i - 1].who) {
            y -= TEAM_GAP;
        }
    }
    out
}

/// The page's own art: `<STATWIN>`'s two pointers and gradient, and the
/// wonder icon.
pub struct ScoreArt {
    pointers: [Crop; 2],
    gradient: (render::tga::Image, Crop),
    icon: (render::tga::Image, Crop),
    /// `first_group_icon`, the top of a column of them.
    group: (render::tga::Image, Crop),
}

impl ScoreArt {
    pub fn load(root: &std::path::Path, xml: &str) -> Result<ScoreArt, String> {
        let block = xml
            .split("<STATWIN")
            .nth(1)
            .and_then(|b| b.split("</STATWIN>").next())
            .ok_or("interface.xml: no STATWIN")?;
        let crop = |t: &str| {
            let n = |k| super::attr(t, k).and_then(|v| v.trim().parse::<usize>().ok());
            Some((n("left")?, n("top")?, n("width")?, n("height")?))
        };
        let named = |name: &str| -> Vec<Crop> {
            block
                .split('<')
                .filter(|t| t.starts_with("IFACETEX ") && super::attr(t, "name") == Some(name))
                .filter_map(crop)
                .collect()
        };
        let page = |id: &str| super::load_page(root, xml, id);
        let icons = std::fs::read_to_string(root.join("Data").join("icon_texs.xml"))
            .map_err(|e| format!("icon_texs.xml: {e}"))?;
        let icon = icons
            .split('<')
            .filter(|t| t.starts_with("IFACETEX "))
            .nth(WONDER_AT - 1)
            .ok_or("icon_texs.xml: no 46th")?;
        let of = super::attr(icon, "texture").ok_or("icon_texs.xml: no texture")?;
        let pointers = named("pointer_tex");
        Ok(ScoreArt {
            pointers: [0, 1].map(|k| pointers.get(k).copied().unwrap_or_default()),
            gradient: (
                page("TEX_STATWIN_GRADIENT")?,
                named("gradient").first().copied().unwrap_or_default(),
            ),
            icon: (
                page(of.trim())?,
                crop(icon).ok_or("icon_texs.xml: the 46th's crop")?,
            ),
            group: (
                page("TEX_ALERTS")?,
                named("first_group_icon")
                    .first()
                    .copied()
                    .unwrap_or_default(),
            ),
        })
    }

    /// The pointer's width and height.
    pub fn pointer(&self) -> (i32, i32) {
        (self.pointers[0].2 as i32, self.pointers[0].3 as i32)
    }

    /// **`Buffer::text_width`**: the characters' advances, and an icon's
    /// width and 4.
    pub fn width(&self, face: &PlateFace, line: &str) -> i32 {
        let words: i32 = line
            .split(WONDER)
            .map(|s| face.text_width(s).unwrap_or(0))
            .sum();
        words + line.matches(WONDER).count() as i32 * (self.icon.1.2 as i32 + ICON_PAD)
    }

    /// **The window written**, `lines` as [`lay`] left them: under each
    /// line its glow and pointers, then its strings.
    pub fn compose(
        &self,
        size: (i32, i32),
        face: &PlateFace,
        common: &render::tga::Image,
        lines: &[Line],
    ) -> Texels {
        let (w, h) = (WIDTH, (size.1 - BOTTOM_MARGIN).max(0));
        let mut t = Texels {
            w: w as usize,
            h: h as usize,
            rgba: vec![0; (w * h * 4) as usize],
        };
        for line in lines {
            for item in &line.items {
                match *item {
                    Item::Glow(x, y, gh, who) => {
                        let ink = neon(who);
                        let (art, crop) = &self.gradient;
                        lay_art(&mut t, art, *crop, (x, y, w - x, gh), ink);
                    }
                    Item::Picture(x, y, n) => {
                        let (art, (l, top, w, h)) = &self.group;
                        let crop = (*l, top + (h + 1) * n.max(0) as usize, *w, *h);
                        lay_art(&mut t, art, crop, (x, y, *w as i32, *h as i32), [255; 3]);
                    }
                    Item::Pointer(x, y, who) => {
                        let unit = render::silhouette::team_unit(who as u8);
                        for (crop, ink) in self.pointers.iter().zip([[255; 3], unit]) {
                            let at = (x, y, crop.2 as i32, crop.3 as i32);
                            lay_art(&mut t, common, *crop, at, ink);
                        }
                    }
                    _ => {}
                }
            }
            for item in &line.items {
                match item {
                    Item::Text(x, y, s) => self.write(&mut t, face, (*x, *y), s),
                    Item::Letter(x, y, wide, c, who) => {
                        let ink = crate::minimap::circles::TEXT_COLOURS
                            .get(*who)
                            .copied()
                            .unwrap_or([255; 3]);
                        let rect = (*x, *y, x + wide, y + face.height());
                        write_cent_ink(&mut t, face, rect, &c.to_string(), ink, true);
                    }
                    Item::Strike(x, y) => {
                        for x in *x..w {
                            put(&mut t, (x, *y), [255, 0, 0, 255]);
                        }
                    }
                    _ => {}
                }
            }
        }
        t
    }

    /// `write_multi_font_raw_l`: white over its shadow; an icon where its
    /// tag stands, 2 px in and at the pen's own top
    /// (`Buffer::write_raw_l@0050e470`), its page opaque about it.
    fn write(&self, t: &mut Texels, face: &PlateFace, (mut x, y): (i32, i32), line: &str) {
        for (k, s) in line.split(WONDER).enumerate() {
            if k > 0 {
                let (art, crop) = &self.icon;
                let (iw, ih) = (crop.2 as i32, crop.3 as i32);
                let at = (x + ICON_PAD / 2, y, iw, ih);
                lay_art(t, art, *crop, at, [255; 3]);
                x += iw + ICON_PAD;
            }
            write_l_ink(t, face, (x, y), s, [255; 3], Some((1, 1)));
            x += face.text_width(s).unwrap_or(0);
        }
    }
}

/// `TeamColor::get_neon`.
fn neon(who: usize) -> [u8; 3] {
    let neon = crate::minimap::pings::NEON.get(who);
    neon.copied().unwrap_or([255; 3])
}

fn put(t: &mut Texels, (x, y): (i32, i32), src: [u8; 4]) {
    if (0..t.w as i32).contains(&x) && (0..t.h as i32).contains(&y) {
        let i = (y as usize * t.w + x as usize) * 4;
        over(&mut t.rgba[i..i + 4], src);
    }
}

/// `crop` stretched over `at`, each texel times `ink`.
fn lay_art(
    t: &mut Texels,
    art: &render::tga::Image,
    crop: Crop,
    at: (i32, i32, i32, i32),
    ink: [u8; 3],
) {
    let (x0, y0, w, h) = at;
    for y in 0..h {
        for x in 0..w {
            let p = stretched(art, crop, (w.into(), h.into()), (x.into(), y.into()));
            let [r, g, b] = [0, 1, 2].map(|k| super::caps::modulate(p[k], ink[k]));
            put(t, (x0 + x, y0 + y), [r, g, b, p[3]]);
        }
    }
}

/// **The leaders of `sim` as the page reads them**, `seat` looking on.
pub fn leaders(
    sim: &sim::Sim,
    seat: sim::Player,
    nations: &[rondata::lobby::Nation],
) -> Vec<Leader> {
    let (seats, me) = (sim.leaders.endgame.len().min(8), usize::from(seat));
    let tree = &sim.tables.tech_tree;
    let land = sim.land_size();
    let human = |w: usize| sim.cities.nation.get(w).is_some_and(|n| n.human);
    let tribe = |w: usize| sim.tech.get(w).map(|p| p.tribe);
    let stand = |a: usize, b: usize| {
        let of = |m: &[Vec<bool>]| m.get(a).and_then(|r| r.get(b)).copied().unwrap_or(false);
        match (of(&sim.leaders.allied), of(&sim.leaders.at_war)) {
            (true, _) => 2,
            (_, true) => 0,
            _ => 1,
        }
    };
    let name = |w: usize| {
        let list = tribe(w)
            .and_then(|t| nations.get(t))
            .map(|n| &n.leaders)
            .filter(|l| !l.is_empty());
        match list {
            Some(l) if !human(w) => {
                let before = (0..w)
                    .filter(|&p| !human(p) && tribe(p) == tribe(w))
                    .count();
                l[(sim.info_seed() as u32 as usize + before) % l.len()].clone()
            }
            _ => rondata::lobby::PERSON.to_string(),
        }
    };
    (0..seats)
        .map(|w| {
            let who = w as sim::Player;
            let age = sim.tech.get(w).map_or(0, |p| p.ages.max(0) as usize);
            let next = tree.ages.get(age).copied().flatten();
            let met = &sim.leaders.treaties;
            Leader {
                who: w,
                name: name(w),
                rolled: sim.leaders.random_tribe.get(w).copied().unwrap_or(false),
                person: human(w),
                defeated: sim.leaders.defeated.get(w).copied().unwrap_or(false),
                met: met
                    .get(me)
                    .and_then(|r| r.get(w))
                    .is_some_and(|t| t & 1 != 0),
                score: sim.leader_score(who).score,
                team_score: sim.team_score(who),
                team: sim.get_team(who),
                left: matches!(sim.leader_endgame(who).defeat_type, 6 | 7),
                land: (sim.territory_of(who), sim.team_terr(who)),
                income: (sim.mean_income(who), sim.team_income(who)),
                share: match land {
                    0 => 0,
                    l => sim.team_terr(who).wrapping_mul(100) / l,
                },
                wonders: sim.wonder_net(who),
                age,
                advancing: next.is_some_and(|t| sim.researching(who, t)),
                techs: None,
                stands: (0..seats).map(|l| (stand(w, l), stand(l, w))).collect(),
                tribe: tribe(w)
                    .and_then(|t| nations.get(t))
                    .map(|n| n.name.clone())
                    .unwrap_or_default(),
            }
        })
        .collect()
}

/// The page's rules in `sim`, `seat` looking on.
pub fn rules(sim: &sim::Sim, seat: sim::Player) -> Rules {
    let lobby = &sim.ai.lobby;
    Rules {
        seat: seat.into(),
        team_game: sim.is_team_game(),
        team_style: lobby.team_style,
        starting: lobby.starting_technology,
        ending: lobby.ending_technology,
        victory: lobby.victory,
    }
}

/// **The page laid** for `seat` on a screen `size`.
pub fn lines(
    sim: &sim::Sim,
    seat: sim::Player,
    size: (i32, i32),
    nations: &[rondata::lobby::Nation],
    face: &PlateFace,
    art: &ScoreArt,
) -> Vec<Line> {
    let (rules, leaders) = (rules(sim, seat), leaders(sim, seat, nations));
    let teamed = |a: usize, b: usize| leaders.iter().any(|l| l.who == a && l.allied(b));
    lay(
        &entries(rules, &leaders),
        size.1 - BOTTOM_MARGIN,
        &|s| art.width(face, s),
        face.height(),
        art.pointer(),
        rules.team_game,
        &teamed,
    )
}

/// **The lines' rectangles on the screen**, each with what it is of: what
/// `StatWin::check_mouse_accept@007f0e40` accepts and nothing else.
pub fn spots(size: (i32, i32), lines: &[Line]) -> Vec<(Spot, crate::hud::Rect)> {
    let (ox, oy) = origin(size);
    let on = |l: &Line| {
        let (of, (x0, y0, x1, y1)) = l.spot?;
        let rect = crate::hud::Rect {
            x: ox + x0,
            y: oy + y0,
            w: x1 - x0,
            h: y1 - y0,
        };
        Some((of, rect))
    };
    lines.iter().filter_map(on).collect()
}

#[cfg(test)]
mod tests;
