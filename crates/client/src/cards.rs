//! **A button's hover card, as `Options::describe@00724460` opens it**
//! (item 5742, `docs/CLIENT_INPUT.md` §154.6): the first line for the state
//! of the selection, and the help `Scene::set_help_type@008be140` names.
//!
//! Every word is read off the install: an option's name and its line from
//! `options.xml`, the states' from `translated_strings.xml` and the help's
//! keys from `internal_strings.xml`, each by its slot.
use crate::frame::buttons;
use crate::frame::slots::{self, Slot};
use crate::hud::Names;
use crate::input;
use rondata::help::Help;
use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
use rondata::rules_section::FIRST_EPOCH_TECH;
use sim::ids::spell;
use sim::observe::ObjId;

/// `translated_strings.xml`'s slots.
mod word {
    pub const UPGRADE_TO: usize = 2764;
    pub const EXPLORE: usize = 2779;
    pub const OFF: usize = 2780;
    pub const EXPLORE_ON: usize = 2781;
    pub const ON: usize = 2782;
    pub const EXPLORE_OFF: usize = 2783;
    /// A Dock's title, and why its button or a unit's is greyed: without
    /// the Science and a Dock, the Science, a Dock, or neither.
    pub const TROOPS: usize = 2790;
    pub const NEEDS_BOTH: usize = 2791;
    pub const NEEDS_SCIENCE: usize = 2792;
    pub const NEEDS_DOCK: usize = 2793;
    pub const NO_NEED: usize = 2794;
    pub const TRANSPORT_OFF: usize = 2795;
    pub const TRANSPORT_TURN_ON: usize = 2796;
    pub const TRANSPORT_NEVER: usize = 2797;
    pub const TRANSPORT_ON: usize = 2798;
    pub const TRANSPORT_TURN_OFF: usize = 2799;
    pub const COLON: usize = 2806;
    /// A typed button's line, plain and at the help's level 1.
    pub const BUILD: [usize; 2] = [2703, 2702];
    pub const CREATE: [usize; 2] = [2705, 2704];
    pub const RESEARCH: [usize; 2] = [2706, 2708];
    pub const CITY: usize = 2728;
    pub const COMMA: usize = 2731;
    pub const RESEARCHING: usize = 2734;
    pub const NO_AGE: usize = 2735;
    pub const REQUIRES: usize = 2736;
    pub const MORE_AND_AGES: usize = 2737;
    pub const MORE: usize = 2738;
    pub const AGES: usize = 2739;
    pub const END: usize = 2740;
    pub const SAME_COLOR: usize = 2741;
    pub const WANTS_UPGRADE: usize = 2742;
    pub const LINE_AT_LIBRARY_LONG: usize = 2743;
    pub const LINE_AT_LIBRARY: usize = 2744;
    pub const LINE: usize = 2745;
    pub const END_SPACE: usize = 2747;
    pub const RESEARCHED: usize = 2748;
    pub const SILO_FULL: usize = 2749;
    pub const ASSIMILATE_FIRST: usize = 2750;
    pub const AUTOMATIC: usize = 2751;
    pub const AT_THE: usize = 2752;
    pub const LINE_LONG: usize = 2753;
    pub const KINDS: usize = 2757;
    pub const AND_KINDS: usize = 2758;
    pub const CITY_LIMIT: usize = 2759;
    pub const INFINITE: usize = 2787;
    pub const INFINITE_ON: usize = 2788;
    pub const INFINITE_OFF: usize = 2789;
    pub const BRACE: usize = 2855;
    pub const UNBRACE: usize = 2856;
    pub const SELECT_ONLY: usize = 2857;
    pub const UNSELECT: usize = 2859;
    pub const FUELING: usize = 2864;
    pub const READY: usize = 2865;
    pub const INSIDE: usize = 2866;
    pub const EJECT: usize = 2867;
    pub const EJECT_ONE: usize = 2868;
    /// What `Scene::prepare_mouseover_text@008b9520` adds behind the line.
    pub const PAREN: usize = 3180;
    pub const UNPAREN: usize = 3181;
    pub const HOTKEY: usize = 3187;
    pub const COST: usize = 3191;
    pub const CRAFT: usize = 3202;
    pub const GARRISON: usize = 2890;
    pub const GARRISON_ONE: usize = 2891;
    pub const GARRISON_SOME: usize = 2892;
    pub const LEVEL: usize = 3527;
    pub const OPEN: usize = 3528;
    pub const SHUT: usize = 3529;
    pub const CANCEL_SITE: usize = 3930;
}

/// `internal_strings.xml`'s slot of the colon REPEAT's name is given.
const REPEAT_COLON: usize = 74;
/// The rally pick's key where every selected building is an Airbase.
const KEY_RALLY_AIR: usize = 5765;
/// The key of several buildings' `DISBAND`.
const KEY_RAZE: usize = 5786;

/// Each option's key, by `internal_strings.xml`'s slot, and whether its
/// line has the option's own words after its name. The three pages have no
/// key.
const OPTIONS: [(i32, Option<usize>, bool); 27] = [
    (input::OPTION_BUILD, None, true),
    (input::OPTION_BUILD_MILITARY, None, true),
    (input::OPTION_BUILD_WONDER, None, true),
    (input::OPTION_REPAIR, Some(5815), true),
    (input::OPTION_MOVE_TO, Some(5755), true),
    (input::OPTION_ATTACK_TO, Some(5756), true),
    (slots::OPTION_DISBAND, Some(5787), true),
    (input::OPTION_HALT, Some(5799), true),
    (input::OPTION_ALARM_PEASANT, Some(5792), true),
    (slots::OPTION_ALARM, Some(5793), true),
    (slots::OPTION_ALL_CLEAR, Some(5794), true),
    (input::OPTION_BACK_TO_WORK, Some(5795), true),
    (input::OPTION_EJECT_ALL, Some(5771), true),
    (input::OPTION_DISEMBARK, Some(5814), true),
    (input::OPTION_ATTACK_GROUND, Some(5813), true),
    (input::OPTION_TRANSFER, Some(5817), false),
    (input::OPTION_AIRSTRIKE, Some(5816), false),
    (slots::OPTION_SCRAMBLE, Some(5827), false),
    (input::OPTION_RETURN, Some(5825), false),
    (slots::OPTION_RECALL, Some(5826), false),
    (slots::OPTION_GATHER, Some(5766), true),
    (slots::OPTION_CLEAR_GATHER, Some(5812), false),
    (input::OPTION_NEXT, Some(5809), false),
    (input::OPTION_BACK, Some(5810), false),
    (input::OPTION_CANCEL, Some(5808), false),
    (slots::OPTION_RENAME_CITY, Some(5811), true),
    (slots::OPTION_ASSIMILATE, Some(5804), false),
];
const KEY_GARRISON: usize = 5798;
const KEY_EXPLORE: usize = 5763;
const KEY_REPEAT: usize = 5824;

const KEY_EJECT: &str = "EJECTS/EJECT";
const KEY_FUELING: &str = "AIRFUELING";
const KEY_READY: &str = "AIRREADY";
const KEY_INFINITE: &str = "INFINITEQUEUE";

/// The City line's three, whose first is called a City.
const VILLAGE: i32 = 0x19e;
const TOWN: i32 = 0x19f;
/// The Civic line's place in `rules.xml`'s `tech_cats`.
const CIVIC: usize = 1;

/// The raze a lone building's `DISBAND` is described as.
const RAZE: i32 = 0x286;
/// The crafts whose card is another's: the radar's upgrade names the
/// building, and a building's disband has the raze's help.
const GO_RADAR: i32 = 0x299;
const DISBAND: i32 = 0x29a;
const RAZE_BUILDING: i32 = 0x29b;
const AIR_DEFENSE: i32 = 0x20b;

/// The words the cards are made of. Empty with no install.
#[derive(Debug, Default)]
pub struct Cards {
    help: Option<Help>,
    /// `options.xml`'s `NAME` and `DESC`, by option.
    options: Vec<(String, String)>,
    words: Vec<String>,
    /// `rules.xml`'s `tech_cats`, by name.
    sciences: Vec<String>,
    /// `alternatenames.xml`'s eight names of each of the Library's 28.
    alternates: Vec<Vec<String>>,
    keys: crate::keymap::Keys,
}

/// What a card says of the selection `sel` of slot `player`'s.
pub struct Of<'a> {
    pub names: &'a Names,
    pub sim: &'a sim::Sim,
    pub player: sim::Player,
    pub verbosity: i32,
    pub sel: &'a [ObjId],
}

/// The first line and the help under it.
pub type Card = (String, Vec<String>);

/// `line` with its marks of colour gone, and its icons with the space that
/// parts each from the next word. Ours: the card draws one ink, no icon.
pub fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut parts = line.split("#ICON");
    out.push_str(parts.next().unwrap_or(""));
    for part in parts {
        let rest = part.trim_start_matches(|c: char| c.is_ascii_digit());
        match rest.strip_prefix(' ') {
            Some(rest) => out.push_str(rest),
            None => {
                out.truncate(out.trim_end().len());
                out.push_str(rest);
            }
        }
    }
    // `{*N` is a mark with its colour's number.
    let mut shown = String::new();
    let mut rest = out.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '{' if rest.peek() == Some(&'*') => {
                rest.next();
                rest.next_if(char::is_ascii_digit);
            }
            '{' | '}' | '[' | ']' => {}
            _ => shown.push(c),
        }
    }
    shown
}

fn is_age(ty: i32) -> bool {
    (BASE_TECHTYPES..FIRST_EPOCH_TECH).contains(&ty)
}

fn is_epoch(ty: i32) -> bool {
    (FIRST_EPOCH_TECH..FIRST_EPOCH_TECH + 28).contains(&ty)
}

/// The Library's line of one of its 28, by `rules.xml`'s `tech_cats`.
fn line_of(ty: i32) -> usize {
    rondata::rules_section::tech_cat(ty) as usize
}

impl Of<'_> {
    /// The selection is of buildings, by its first member.
    pub(crate) fn buildings(&self) -> bool {
        self.sel
            .first()
            .is_some_and(|id| self.sim.building_by_o(id.who, id.o).is_some())
    }

    /// The selection's units, in its order.
    pub(crate) fn units(&self) -> Vec<usize> {
        let of = |id: &ObjId| {
            let this = |u: &sim::Unit| u.alive() && u.owner == id.who && u.index == id.o;
            self.sim.units.iter().position(this)
        };
        self.sel.iter().filter_map(of).collect()
    }

    /// `ObjectData`'s repeat bit of `GroupData::get_o@0070f8b0`: the first
    /// building, or the units' leader.
    fn repeats(&self) -> Option<bool> {
        let first = self.sel.first()?;
        if let Some(b) = self.sim.building_by_o(first.who, first.o) {
            return Some(self.sim.buildings[b].repeat_air);
        }
        let mut group = sim::groups::group::Group::stack(first.who);
        group.list = self.units();
        let u = self.sim.group_find_leader(&group)?;
        Some(self.sim.unit_repeats_air(u))
    }

    /// `GroupData::can_transport@0070b5b0`: each member on the map, and each
    /// plane, has it on, and one there is.
    fn transports(&self) -> bool {
        let units = self.units();
        let mut may = units
            .iter()
            .filter(|&&u| self.sim.units[u].on_map || self.sim.is_plane(u))
            .peekable();
        may.peek().is_some() && may.all(|&u| self.sim.unit_can_transport(u))
    }
}

impl Cards {
    pub fn load(install: &std::path::Path) -> Cards {
        let data = install.join("Data");
        let read = |file: &str| {
            let bytes = std::fs::read(data.join(file)).unwrap_or_default();
            String::from_utf8_lossy(&bytes).into_owned()
        };
        let options = rondata::help::options(install).unwrap_or_default();
        let rules = read("rules.xml");
        let list = rules.split("id=\"tech_cats\"").nth(1).unwrap_or("");
        let list = list.split("</CATEGORIES>").next().unwrap_or("");
        let name = |c: &str| c.split('"').next().unwrap_or("").to_string();
        let names = |r: &rondata::table::Record| {
            let strings = r.fields.iter().filter(|f| f.tag == "STRING");
            strings.map(|f| f.text.trim().to_string()).collect()
        };
        let tables = rondata::Install::new(install);
        let alternates = tables.alternate_names();
        Cards {
            alternates: alternates
                .map(|t| t.iter().map(|(_, r)| names(r)).collect())
                .unwrap_or_default(),
            keys: crate::keymap::Keys::load(install),
            help: Help::load(install),
            options,
            words: rondata::help::translated_strings(install).unwrap_or_default(),
            sciences: list.split("name=\"").skip(1).map(name).collect(),
        }
    }

    fn word(&self, slot: usize) -> &str {
        self.words.get(slot).map_or("", String::as_str)
    }

    /// The help under the key in `internal_strings.xml`'s `slot`: none
    /// under a level of 2, where `Scene::set_help_type` reads none.
    fn help(&self, slot: usize, verbosity: i32) -> Vec<String> {
        let Some(help) = self.help.as_ref().filter(|_| verbosity >= 2) else {
            return Vec::new();
        };
        help.lines(help.slot(slot), verbosity)
    }

    /// **What the original's window draws behind a card's line**
    /// (`Scene::prepare_mouseover_text@008b9520`, item 5753): a craft's cost
    /// under units, then the button's key, each named from the help's level
    /// 2 up.
    pub fn tail(&self, slot: &Slot, of: &Of) -> String {
        let long = of.verbosity >= 2;
        let mut out = String::new();
        let craft = usize::try_from(slot.ty - spell::FIRST).ok();
        let craft = craft.and_then(|c| of.sim.orders.spells.get(c));
        let mana = craft.map_or(0, |c| c.mana);
        // `GroupData::get_spellcaster@0070ca10`: a member of a type it is
        // cast from, or none is asked for its price.
        let from = craft.into_iter().flat_map(|c| c.from).flatten();
        let from = Vec::from_iter(from.map(|t| of.names.tree_id_of_type_index(t as i32)));
        let casts = |&u: &usize| {
            let own = of.names.tree_id_of_type_index(of.sim.units[u].type_index);
            let is = |t, x| of.sim.tables.tech_tree.is(t, x, false);
            from.iter()
                .any(|x| own.zip(*x).is_some_and(|(t, x)| is(t, x)))
        };
        if mana != 0 && of.units().iter().any(casts) && !self.words.is_empty() {
            out.push_str(self.word(word::PAREN));
            out.push_str(if long { self.word(word::COST) } else { "" });
            out.push_str(&format!("{mana} {}", self.word(word::CRAFT)));
            out.push_str(self.word(word::UNPAREN));
        }
        let object = if slot.ty >= 0 { slot.ty } else { -1 };
        let key = self.keys.of(slot.option, object, of, &self.words);
        if !key.is_empty() {
            out.push_str(self.word([word::PAREN, word::HOTKEY][usize::from(long)]));
            out.push_str(&key);
            out.push_str(self.word(word::UNPAREN));
        }
        out
    }

    /// `TechTypeData::say_name@0066d440` of one of the Library's 28: its
    /// line and level, and its name for the ages the game starts and ends
    /// at.
    fn epoch(&self, ty: i32, of: &Of) -> String {
        let setup = &of.sim.tables.setup;
        let at = ty - FIRST_EPOCH_TECH;
        let (cat, age) = (rondata::rules_section::tech_cat(ty) as usize, at % 7);
        let start = match setup.rules {
            sim::tech::Rules::BarbariansAtTheGates => setup.starting_age.min(setup.starting_age2),
            _ => setup.starting_age,
        };
        let name = if start == 0 && setup.ending == 7 {
            None
        } else {
            let start = start.min(7);
            let k = if start <= age && start <= setup.ending {
                age.min(setup.ending)
            } else {
                start
            };
            let names = self.alternates.get(at as usize);
            names.and_then(|n| n.get(k as usize)).cloned()
        };
        [
            &self.level(word::LEVEL, cat, age),
            self.word(word::OPEN),
            &name.unwrap_or_else(|| of.names.of_type_index(ty)),
            self.word(word::SHUT),
        ]
        .concat()
    }

    /// The word in `slot` for the line `cat` at the level of `age`.
    fn level(&self, slot: usize, cat: usize, age: i32) -> String {
        let name = self.sciences.get(cat).map_or("", String::as_str);
        let line = self.word(slot).replace("$TECHCATEGORY0", name);
        let line = line.replace("$NUMBER0", &(age + 1).to_string());
        line.replace("$SYMBOL1", &format!("#ICON{}", 24 + cat))
    }

    /// **A typed button's line** (`Options::describe@00724460`, item 5753):
    /// what the press does, the type, and what holds it off. `None` for an
    /// option that is none of the three verbs, and with no install.
    pub fn typed(&self, slot: &Slot, of: &Of) -> Option<Card> {
        let ty = slot.ty;
        let words = match slot.option {
            input::OPTION_BUILD | input::OPTION_BUILD_MILITARY | input::OPTION_BUILD_WONDER => {
                word::BUILD
            }
            input::OPTION_TRAIN => word::CREATE,
            input::OPTION_RESEARCH | slots::OPTION_UPGRADE => word::RESEARCH,
            _ => return None,
        };
        let t = of.names.tree_id_of_type_index(ty)?;
        if self.words.is_empty() || !(BASE_UNITTYPES..spell::FIRST).contains(&ty) {
            return None;
        }
        let tree = &of.sim.tables.tech_tree;
        let (setup, p) = (&of.sim.tables.setup, &of.sim.tech[of.player as usize]);
        let greyed = slot.disable & !slots::DARK;
        let avail = of.sim.type_avail(of.player, t);
        let tech = ty >= BASE_TECHTYPES;
        let held = tech && tree.has_tech(setup, p, t);
        let running = tech && of.sim.researching(of.player, t);
        let name = match ty {
            VILLAGE => self.word(word::CITY).to_string(),
            FIRST_EPOCH_TECH.. if is_epoch(ty) => {
                format!("#ICON{} {}", 24 + line_of(ty), self.epoch(ty, of))
            }
            _ if is_age(ty) => format!("#ICON{} {}", ty - 0x204, of.names.of_type_index(ty)),
            _ => of.names.of_type_index(ty),
        };
        let press = of.verbosity >= 2 && !held && !running;
        let mut line = self.word(words[usize::from(press)]).to_string();
        for mark in ["$BUILDINGTYPE0", "$UNITTYPE0", "$TECHNOLOGY0"] {
            line = line.replace(mark, &name);
        }
        if held {
            line.push_str(self.word(word::RESEARCHED));
        } else if running {
            line.push_str(self.word(word::RESEARCHING));
        } else if tech && (greyed != 0 || avail == 0) {
            line.push_str(&self.tech_wants(ty, t, greyed, of));
        }
        if greyed & 0x20 != 0 {
            line.push_str(self.word(word::SILO_FULL));
        }
        if !tech {
            line.push_str(&self.type_wants(slot, t, greyed, avail, of));
        }
        Some((plain(&line), of.names.help_at(ty, of.verbosity)))
    }

    /// The `TypeIndex` of a tree id.
    fn type_index(of: &Of, t: usize) -> Option<i32> {
        let at = |table: &[usize], base: i32| {
            let i = table.iter().position(|&x| x == t);
            i.map(|i| base + i as i32)
        };
        at(&of.names.tech_tree, BASE_TECHTYPES)
            .or_else(|| at(&of.names.build_tree, BASE_BUILDTYPES))
            .or_else(|| at(&of.names.unit_tree, BASE_UNITTYPES))
    }

    /// What a technology that cannot be researched wants.
    fn tech_wants(&self, ty: i32, t: usize, greyed: i32, of: &Of) -> String {
        let tree = &of.sim.tables.tech_tree;
        let (setup, p) = (&of.sim.tables.setup, &of.sim.tech[of.player as usize]);
        if is_age(ty) {
            let age = ty - BASE_TECHTYPES;
            if setup.ending < age + 1 {
                return self.word(word::NO_AGE).to_string();
            }
            let more = (tree.techs_per_age(setup, p, t) - p.epochs).max(0);
            let ages = p.ages < age;
            let what = match (more, ages) {
                (0, true) => self.word(word::AGES).to_string(),
                (0, false) => String::new(),
                (n, ages) => {
                    let slot = [word::MORE, word::MORE_AND_AGES][usize::from(ages)];
                    self.word(slot).replace("$NUMBER0", &n.to_string())
                }
            };
            return [self.word(word::REQUIRES), &what, self.word(word::END)].concat();
        }
        if is_epoch(ty) {
            return self.word(word::SAME_COLOR).to_string();
        }
        if greyed & 4 != 0 {
            let at = tree.types[t].where_.and_then(|w| Self::type_index(of, w));
            let line = |w| {
                let name = of.names.of_type_index(w);
                self.word(word::WANTS_UPGRADE)
                    .replace("$BUILDINGTYPE0", &name)
            };
            return at.map_or(String::new(), line);
        }
        let wanting = (0..3).filter_map(|i| tree.preq_wanting(setup, p, t, i));
        let wanting = wanting.filter_map(|q| Self::type_index(of, q));
        let slot = [word::LINE_AT_LIBRARY, word::LINE_AT_LIBRARY_LONG];
        let list = Vec::from_iter(wanting.map(|q| self.wanted(q, slot, of)));
        if list.is_empty() {
            return String::new();
        }
        let list = list.join(self.word(word::COMMA));
        [self.word(word::REQUIRES), &list, self.word(word::END_SPACE)].concat()
    }

    /// A prerequisite as a clause lists it: an age, a level of one of the
    /// Library's lines in the words of `slots` (the second at the help's
    /// level 3), or a technology's own name. Ours: at level 1 the original
    /// draws an age's and a line's icon alone, and ours, which draws no
    /// icon, has their words.
    fn wanted(&self, q: i32, slots: [usize; 2], of: &Of) -> String {
        if is_epoch(q) {
            let slot = match of.verbosity {
                ..2 => word::LINE,
                2 => slots[0],
                _ => slots[1],
            };
            self.level(slot, line_of(q), (q - FIRST_EPOCH_TECH) % 7)
        } else if is_age(q) {
            format!("#ICON{} {}", q - 0x204, of.names.of_type_index(q))
        } else {
            of.names.of_type_index(q)
        }
    }

    /// What a unit or a building that cannot be made wants. The clauses not
    /// built are `docs/CLIENT_INPUT.md` §154.6's.
    fn type_wants(&self, slot: &Slot, t: usize, greyed: i32, avail: i32, of: &Of) -> String {
        let ty = slot.ty;
        let tree = &of.sim.tables.tech_tree;
        let (setup, p) = (&of.sim.tables.setup, &of.sim.tech[of.player as usize]);
        let building = ty >= BASE_BUILDTYPES;
        let grows = |x: i32| {
            let x = of.names.tree_id_of_type_index(x);
            building && ty != VILLAGE && x.is_some_and(|x| tree.is(t, x, false))
        };
        if !building
            && slot.option == input::OPTION_TRAIN
            && greyed != 0
            && avail == sim::tech::RESEARCHABLE
            && tree.types[t].from.is_some()
        {
            let captured = greyed & 0x20 == 0;
            return if captured {
                self.word(word::ASSIMILATE_FIRST).to_string()
            } else {
                String::new()
            };
        }
        let mut asks = !building && greyed != 0;
        if building {
            asks = avail == 0 || greyed != 0 && grows(TOWN);
            if !asks && greyed != 0 {
                let limit = ty == VILLAGE && p.epoch[CIVIC] < 7;
                return if limit {
                    self.word(word::CITY_LIMIT).to_string()
                } else {
                    String::new()
                };
            }
        }
        if !asks {
            return String::new();
        }
        let mut out = String::new();
        // A level behind a later one of its own line is not listed.
        let preqs = Vec::from_iter((0..3).map(|i| match tree.get_preq(setup, Some(p), t, i) {
            sim::tech::Preq::Of(q) => Self::type_index(of, q),
            _ => None,
        }));
        let behind = |i: usize, q: i32| {
            let line = |q: i32| is_epoch(q).then(|| line_of(q));
            line(q).is_some()
                && preqs.iter().enumerate().any(|(j, &o)| {
                    let o = o.filter(|&o| line(o) == line(q));
                    o.is_some_and(|o| j != i && (q < o || q == o && j <= i))
                })
        };
        let at = |w: Option<i32>| {
            let name = w
                .filter(|_| of.verbosity >= 2)
                .map(|w| of.names.of_type_index(w));
            name.map_or(String::new(), |n| {
                self.word(word::AT_THE).replace("$BUILDING0", &n)
            })
        };
        let (mut n, mut last) = (0, None);
        for i in 0..3 {
            let q = tree.preq_wanting(setup, p, t, i);
            let Some((q, id)) = q.and_then(|q| Some((q, Self::type_index(of, q)?))) else {
                continue;
            };
            if behind(i, id) {
                continue;
            }
            let place = tree.types[q].where_.and_then(|w| Self::type_index(of, w));
            if n == 0 {
                let auto = building && slot.option != input::OPTION_BUILD && {
                    [input::OPTION_RESEARCH, slots::OPTION_UPGRADE].contains(&slot.option)
                };
                out.push_str(self.word([word::REQUIRES, word::AUTOMATIC][usize::from(auto)]));
            } else {
                if last != place {
                    out.push_str(&at(place));
                }
                out.push_str(self.word(word::COMMA));
            }
            out.push_str(&self.wanted(id, [word::LINE, word::LINE_LONG], of));
            (n, last) = (n + 1, place);
            if n == 2 {
                out.push_str(&at(place));
            }
        }
        if n == 1 {
            out.push_str(&at(last));
        }
        if greyed != 0 && grows(TOWN) {
            let tuning = &of.sim.tables.tuning;
            let kinds = match ty {
                TOWN => tuning.city_buildings,
                _ => tuning.metro_buildings,
            };
            let line = self.word([word::KINDS, word::AND_KINDS][usize::from(n > 0)]);
            out.push_str(&line.replace("$NUMBER0", &kinds.to_string()));
        }
        if n > 0 {
            out.push_str(self.word(word::END));
        }
        out
    }

    /// **A panel's own button's card** (`MouseOver::describe@007d09b0`, item
    /// 5753): the garrison's, the infinite queue's, a queue's entry's and a
    /// site's or a member's. `None` for any other.
    fn panel(&self, slot: &Slot, of: &Of) -> Option<Card> {
        let v = of.verbosity;
        let long = |key: &str| {
            let help = self.help.as_ref().filter(|_| v >= 2);
            help.map_or(Vec::new(), |h| h.lines(key, v))
        };
        let braced = |name: &str| [self.word(word::BRACE), name, self.word(word::UNBRACE)].concat();
        let sim = of.sim;
        let first = of.sel.first();
        let building = first.and_then(|id| sim.building_by_o(id.who, id.o));
        match slot.option {
            buttons::OPTION_EJECT => {
                let k = usize::try_from(slot.grid.0).ok()?;
                let inside = match building {
                    Some(b) => sim.buildings[b].garrison.clone(),
                    None => {
                        let host = *of.units().first()?;
                        let of = |u: &usize| sim.units[*u].inside_unit == Some(host);
                        (0..sim.units.len()).filter(of).collect()
                    }
                };
                let mut inside = inside.iter().filter(|&&u| sim.units[u].alive());
                let u = *inside.nth(k)?;
                let one = slot.grid.1 < 0;
                let ty = [slot.grid.1, sim.units[u].type_index][usize::from(one)];
                let mut line = braced(&of.names.of_type_index(ty));
                let mut key = KEY_EJECT;
                if sim.is_plane(u) {
                    if one {
                        let burnt = sim.units[u].mana_burn != 0;
                        line.push_str(self.word([word::READY, word::FUELING][usize::from(burnt)]));
                        key = [KEY_READY, KEY_FUELING][usize::from(burnt)];
                    }
                } else {
                    if building.is_some() {
                        line.push_str(self.word(word::INSIDE));
                    }
                    if v >= 2 {
                        line.push_str(self.word(word::COLON));
                        line.push_str(self.word([word::EJECT_ONE, word::EJECT][usize::from(one)]));
                    }
                }
                Some((line, long(key)))
            }
            buttons::OPTION_INFINITE => {
                // `GroupData::get_infinite_queue@0070c380`: the training
                // buildings with something queued.
                let of_sel = |id: &ObjId| {
                    let b = &sim.buildings[sim.building_by_o(id.who, id.o)?];
                    let trains = sim::cities::build::is_training_building;
                    let counts =
                        trains(&sim.tables.build_types, b.ty?) && !b.queue.items.is_empty();
                    counts.then_some(b.queue.infinite)
                };
                let bits = Vec::from_iter(of.sel.iter().filter_map(of_sel));
                let set = bits.iter().filter(|&&b| b).count();
                let all = set > 0 && set == bits.len();
                let state = match (bits.is_empty(), all) {
                    (false, true) => self.word(word::ON),
                    (false, false) if set == 0 => self.word(word::OFF),
                    _ => "",
                };
                let turn = self.word([word::INFINITE_ON, word::INFINITE_OFF][usize::from(all)]);
                let line = [self.word(word::INFINITE), state, turn].concat();
                Some((line, long(KEY_INFINITE)))
            }
            buttons::OPTION_QUEUE => {
                let k = usize::try_from(slot.grid.0).ok()?;
                let item = sim.buildings[building?].queue.items.get(k)?;
                let ty = if item.disband {
                    RAZE_BUILDING
                } else if let Some(t) = item.tech {
                    Self::type_index(of, t)?
                } else {
                    BASE_UNITTYPES + item.ty as i32
                };
                let (_, desc) = self.options.get(slot.option as usize)?;
                let line = [desc, " -- ", &of.names.of_type_index(ty)].concat();
                Some((line, of.names.help_at(ty, v)))
            }
            buttons::OPTION_OBJECT => {
                let here = |id: &&ObjId| i32::from(id.o) == slot.grid.0;
                let id = of.sel.iter().find(here).or(first)?;
                let unit = |u: &&sim::Unit| u.alive() && u.owner == id.who && u.index == id.o;
                let build = sim.building_by_o(id.who, id.o);
                let (ty, words) = match build {
                    Some(b) => (
                        BASE_BUILDTYPES + sim.buildings[b].ty? as i32,
                        self.word(word::CANCEL_SITE).to_string(),
                    ),
                    None => (
                        sim.units.iter().find(unit)?.type_index,
                        [self.word(word::SELECT_ONLY), self.word(word::UNSELECT)].concat(),
                    ),
                };
                let line = [
                    &braced(&of.names.of_type_index(ty)),
                    self.word(word::COLON),
                    &words,
                ]
                .concat();
                Some((line, of.names.help_at(ty, v)))
            }
            _ => None,
        }
    }

    /// **An option's card**, `None` for one no bar lays and with no
    /// install.
    pub fn option(&self, slot: &Slot, of: &Of) -> Option<Card> {
        if let Some((line, help)) = self.panel(slot, of) {
            return Some((plain(&line), help));
        }
        let (name, desc) = self.options.get(usize::try_from(slot.option).ok()?)?;
        let v = of.verbosity;
        let on = |on: bool| self.word(if on { word::ON } else { word::OFF });
        let (line, help) = match slot.option {
            input::OPTION_TRANSPORT => self.transport(slot, of),
            input::OPTION_AUTO_EXPLORE => {
                // `GroupData::get_auto_explore@0070c1b0`: a mixed group has
                // no word, and reads as one to turn on.
                let units = of.units();
                let n = units.iter().filter(|&&u| of.sim.units[u].auto_explore);
                let n = n.count();
                let all = n > 0 && n == units.len();
                let state = if n == 0 || all { on(all) } else { "" };
                let turn = [word::EXPLORE_ON, word::EXPLORE_OFF][usize::from(all)];
                let line = [self.word(word::EXPLORE), state, self.word(turn)].concat();
                (line, self.help(KEY_EXPLORE, v))
            }
            slots::OPTION_REPEAT => {
                let colon = self.help.as_ref().map_or("", |h| h.slot(REPEAT_COLON));
                let state = of.repeats().map(|r| [colon, on(r)].concat());
                let line = [name, state.as_deref().unwrap_or("")].concat();
                (line, self.help(KEY_REPEAT, v))
            }
            input::OPTION_GARRISON => {
                // `GroupData::one_member@0046f820` counts the captains.
                let units = of.units();
                let n = units.iter().filter(|&&u| of.sim.units[u].captain).count();
                let whom = [word::GARRISON_SOME, word::GARRISON_ONE][usize::from(n == 1)];
                let whom = if v < 2 { "" } else { self.word(whom) };
                let line = [self.word(word::GARRISON), whom].concat();
                (line, self.help(KEY_GARRISON, v))
            }
            slots::OPTION_DISBAND if of.buildings() && of.sel.len() == 1 => {
                (of.names.of_type_index(RAZE), of.names.help_at(RAZE, v))
            }
            option => {
                let &(_, key, says) = OPTIONS.iter().find(|o| o.0 == option)?;
                let rally = |id: &ObjId| {
                    let b = of.sim.building_by_o(id.who, id.o);
                    let ty = b.and_then(|b| of.sim.buildings[b].ty);
                    ty.is_some_and(|t| t as i32 + rondata::load::BASE_BUILDTYPES == input::AIRPORT)
                };
                let key = match option {
                    slots::OPTION_DISBAND if of.buildings() => Some(KEY_RAZE),
                    slots::OPTION_GATHER if !of.sel.is_empty() && of.sel.iter().all(rally) => {
                        Some(KEY_RALLY_AIR)
                    }
                    _ => key,
                };
                let line = if says && v >= 2 {
                    [name, self.word(word::COLON), desc].concat()
                } else {
                    name.clone()
                };
                (line, key.map_or(Vec::new(), |k| self.help(k, v)))
            }
        };
        Some((plain(&line), help))
    }

    /// `OPTION_TRANSPORT`'s line and help: a Dock's, or the units' state and
    /// what a greyed one wants.
    fn transport(&self, slot: &Slot, of: &Of) -> Card {
        let help = self.craft_help(spell::TRANSPORT, of);
        let held = of.sim.transport_preq_held(of.player);
        if of.buildings() {
            let civilian = sim::ai::transport::TransportType::Civilian;
            let why = if of.sim.transport_level(of.player) < civilian {
                self.wants(of)
            } else {
                self.word(word::NO_NEED).to_string()
            };
            return ([self.word(word::TROOPS), &why].concat(), help);
        }
        let greyed = slot.disable & !slots::DARK != 0;
        if !greyed && of.transports() {
            let line = [word::TRANSPORT_ON, word::TRANSPORT_TURN_OFF];
            return (line.map(|w| self.word(w)).concat(), help);
        }
        let mut line = [word::TRANSPORT_OFF, word::TRANSPORT_TURN_ON]
            .map(|w| self.word(w))
            .concat();
        let first = of.units().first().copied();
        if greyed && held {
            line.push_str(self.word(word::NEEDS_DOCK));
        } else if greyed {
            line.push_str(&self.wants(of));
        } else if first.is_some_and(|u| of.sim.units[u].never_transport) {
            line.push_str(self.word(word::TRANSPORT_NEVER));
        }
        (line, help)
    }

    /// The Science the transports want, and a Dock where none stands. Ours:
    /// the Science is named at every level, where the original's lowest
    /// draws its icon alone.
    fn wants(&self, of: &Of) -> String {
        let roles = &of.sim.tables.tech_tree.roles;
        let mut tech = String::new();
        let at = |t: usize| of.names.tech_tree.iter().position(|&x| x == t);
        if let Some(i) = roles.transport_preq.and_then(at) {
            let ty = rondata::load::BASE_TECHTYPES + i as i32;
            tech = self.epoch(ty, of);
        }
        let docks = of.sim.dock_count(of.player) != 0;
        let line = self.word([word::NEEDS_BOTH, word::NEEDS_SCIENCE][usize::from(docks)]);
        line.replace("$TECHNOLOGY0", &tech)
    }

    /// **A craft's card**: its name, the radar's upgrade by the building it
    /// makes, and its help. `None` for any other type.
    pub fn craft(&self, ty: i32, of: &Of) -> Option<Card> {
        if ty < spell::FIRST {
            return None;
        }
        let mut line = of.names.of_type_index(ty);
        let tree = of.names.tree_id_of_type_index(AIR_DEFENSE);
        if let (GO_RADAR, Some(t), false) = (ty, tree, self.words.is_empty()) {
            let tech = &of.sim.tech[of.player as usize];
            let tables = &of.sim.tables;
            let now = tables.tech_tree.current_upgrade(&tables.setup, tech, t);
            if let Some(i) = of.names.build_tree.iter().position(|&x| x == now) {
                let line_of = self.word(word::UPGRADE_TO);
                line = line_of.replace("$BUILDING0", &of.names.builds[i]);
            }
        }
        Some((line, self.craft_help(ty, of)))
    }

    /// A craft's help; under a building the transport's is the Dock's own
    /// and the disband's the raze's.
    fn craft_help(&self, ty: i32, of: &Of) -> Vec<String> {
        match ty {
            spell::TRANSPORT if of.buildings() => {
                self.help(rondata::help::SLOT_TRANSPORT_DOCK, of.verbosity)
            }
            DISBAND if of.buildings() => of.names.help_at(RAZE_BUILDING, of.verbosity),
            _ => of.names.help_at(ty, of.verbosity),
        }
    }
}

#[cfg(test)]
mod tests {
    /// The marks go, and an icon goes with one space.
    #[test]
    fn a_card_s_line_is_shown_without_its_marks() {
        let of = super::plain;
        assert_eq!(of("{Halt}: Click."), "Halt: Click.");
        assert_eq!(of(" [(A (B) #ICON27 and C)]"), " (A (B) and C)");
        assert_eq!(of(" [(A (B) #ICON27)]"), " (A (B))");
        assert_eq!(of("#ICON3 Wealth"), "Wealth");
    }
}
