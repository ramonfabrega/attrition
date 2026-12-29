//! **A button's hover card, as `Options::describe@00724460` opens it**
//! (item 5742, `docs/CLIENT_INPUT.md` §154.6): the first line for the state
//! of the selection, and the help `Scene::set_help_type@008be140` names.
//!
//! Every word is read off the install: an option's name and its line from
//! `options.xml`, the states' from `translated_strings.xml` and the help's
//! keys from `internal_strings.xml`, each by its slot.
use crate::frame::slots::{self, Slot};
use crate::hud::Names;
use crate::input;
use rondata::help::Help;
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
    pub const GARRISON: usize = 2890;
    pub const GARRISON_ONE: usize = 2891;
    pub const GARRISON_SOME: usize = 2892;
    pub const LEVEL: usize = 3527;
    pub const OPEN: usize = 3528;
    pub const SHUT: usize = 3529;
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
    out.retain(|c| !matches!(c, '{' | '}' | '[' | ']'));
    out
}

impl Of<'_> {
    /// The selection is of buildings, by its first member.
    fn buildings(&self) -> bool {
        self.sel
            .first()
            .is_some_and(|id| self.sim.building_by_o(id.who, id.o).is_some())
    }

    /// The selection's units, in its order.
    fn units(&self) -> Vec<usize> {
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
        Cards {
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

    /// **An option's card**, `None` for one no bar lays and with no
    /// install.
    pub fn option(&self, slot: &Slot, of: &Of) -> Option<Card> {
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
            let cat = rondata::rules_section::tech_cat(ty) as usize;
            let level = (ty - rondata::rules_section::FIRST_EPOCH_TECH) % 7 + 1;
            let line = self.word(word::LEVEL);
            let line = line.replace("$NUMBER0", &level.to_string());
            let cat = self.sciences.get(cat).map_or("", String::as_str);
            tech = line.replace("$TECHCATEGORY0", cat);
            tech.push_str(self.word(word::OPEN));
            tech.push_str(&of.names.of_type_index(ty));
            tech.push_str(self.word(word::SHUT));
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
