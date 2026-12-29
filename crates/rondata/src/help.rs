//! **A button's help, as the original reads it** (`docs/PLAY.md` P23;
//! items 5304, 5305).
//!
//! The table is `Data/help.xml`, read by path (`HelpXML::get_element
//! @0092d340`): a key is upper-cased, split at its last `/`, and looked up as
//! `<sections>/ENTRY[@name="<last>"]/STRING` (`internal_strings.xml` slots
//! 3956 and 3957 wrap the name), the first `STRING` of the entry.
//!
//! A typed button's key (`Scene::set_help_type@008be140`, kinds 0 and 0xe)
//! is a section prefix plus the type's `help_name` (`TypeData +0x9c`):
//!
//! - a building: slot [`SLOT_BUILDINGS`], `help_name` its `GRAPH`
//!   (`BuildType::init@00632340`, pass 0);
//! - a unit: slot [`SLOT_UNITS`], `help_name` the `GRAPH` of the first
//!   unit of its `NAME` (item 5753, 364 of 364 off a packet)
//!   (`UnitType::init@0061ab50`, pass 2);
//! - an age (`TypeData::is_age_type@00470820`: `0x220..=0x226`): slot
//!   [`SLOT_AGES`] plus the decimal `type − 0x21f`;
//! - any other technology: slot [`SLOT_TECHCAT`] alone, which names no
//!   entry: the branch beside it (slot 5658 plus `type − 0x220`) is behind
//!   a second `is_tech_type` call on the same object, so it is never taken
//!   (`0x8be617` in the listing);
//! - a craft (`0x275..=0x2ab`): slot [`SLOT_CRAFTS`], `help_name` its `GRAPH`
//!   (run, item 5742; under a building the transport's is slot
//!   [`SLOT_TRANSPORT_DOCK`] whole).
//!
//! `Type::set_help_name@00663b90` has no reference anywhere in the
//! executable: each kind's `init` writes `+0x9c` inline.
//!
//! `Scene::load_help_key@008bd7f0` reads three entries and keeps those that
//! exist: the key, the key plus [`SLOT_MV`] (verbosity 2 or more) or
//! [`SLOT_LV`], and the key plus [`SLOT_V`] (verbosity 3 or more) or
//! [`SLOT_NV`]. A new profile's verbosity is 2
//! (`PlayerProfile::default_game@005d0220`): [`DEFAULT_VERBOSITY`].
//!
//! Nothing of either file is in this module: every section name and suffix
//! is read from the install by its slot.

use std::collections::HashMap;
use std::path::Path;

/// `internal_strings.xml`'s slot of the buildings' prefix (`+0x53c0`).
pub const SLOT_BUILDINGS: usize = 1072;
/// The units' prefix (`+0x5744`).
pub const SLOT_UNITS: usize = 1117;
/// The ages' prefix (`+0x1b9e0`).
pub const SLOT_AGES: usize = 5656;
/// The technologies' category prefix (`+0x1b9f4`), taken alone.
pub const SLOT_TECHCAT: usize = 5657;
/// The crafts' prefix.
pub const SLOT_CRAFTS: usize = 5659;
/// The transport's whole key where a building is selected.
pub const SLOT_TRANSPORT_DOCK: usize = 5660;
/// The second entry's suffix at verbosity 2 or more (`+0x1b954`).
pub const SLOT_MV: usize = 5649;
/// The second entry's suffix under verbosity 2 (`+0x1b968`).
pub const SLOT_LV: usize = 5650;
/// The third entry's suffix at verbosity 3 or more (`+0x1b97c`).
pub const SLOT_V: usize = 5651;
/// The third entry's suffix under verbosity 3 (`+0x1b990`).
pub const SLOT_NV: usize = 5652;
/// A new profile's `prefs.verbosity`.
pub const DEFAULT_VERBOSITY: i32 = 2;

/// The first type index of an age, and one past the last.
const AGES: std::ops::Range<i32> = 0x220..0x227;

/// `internal_strings.xml` by slot: every `STRING` in file order, an empty
/// `<STRING/>` taking its slot (the loader is positional).
pub fn internal_strings(install: &Path) -> Option<Vec<String>> {
    strings(&install.join("Data/internal_strings.xml"))
}

/// `translated_strings.xml` by slot (`loc_str_array`), read the same way.
pub fn translated_strings(install: &Path) -> Option<Vec<String>> {
    strings(&install.join("Data/translated_strings.xml"))
}

/// `options.xml` by option: each one's `NAME` and `DESC`, as the file has
/// them.
pub fn options(install: &Path) -> Option<Vec<(String, String)>> {
    let path = install.join("Data/options.xml");
    let text = crate::read(&path).ok()?;
    let doc = crate::parse(&path, &text).ok()?;
    let of = |n: roxmltree::Node, tag: &str| {
        let child = n.children().find(|c| c.has_tag_name(tag));
        child.and_then(|c| c.text()).unwrap_or("").to_string()
    };
    Some(
        doc.descendants()
            .filter(|n| n.has_tag_name("OPTION"))
            .map(|n| (of(n, "NAME"), of(n, "DESC")))
            .collect(),
    )
}

fn strings(path: &Path) -> Option<Vec<String>> {
    let text = crate::read(path).ok()?;
    let doc = crate::parse(path, &text).ok()?;
    Some(
        doc.descendants()
            .filter(|n| n.has_tag_name("STRING"))
            .map(|n| n.text().unwrap_or("").to_string())
            .collect(),
    )
}

/// `help.xml`'s entries by upper-cased path, and the prefixes read by slot.
#[derive(Debug, Default)]
pub struct Help {
    entries: HashMap<String, Vec<String>>,
    strings: Vec<String>,
}

/// An entry's first `STRING` as lines: text runs with their whitespace
/// collapsed, a new line at each `BULLET` (led by `"• "`), `LINE` and
/// `SPACE`. The line layout is ours (`XMLNode::fill` is not read); the
/// words and their order are the entry's.
fn lines_of(string: roxmltree::Node) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    for n in string.descendants().skip(1) {
        if n.is_text() {
            let words = n.text().unwrap_or("").split_whitespace();
            let last = out.last_mut().expect("one line at least");
            for w in words {
                if !last.is_empty() && !last.ends_with("• ") {
                    last.push(' ');
                }
                last.push_str(w);
            }
        } else if n.has_tag_name("BULLET") {
            out.push("• ".to_string());
        } else if n.has_tag_name("LINE") || n.has_tag_name("SPACE") {
            out.push(String::new());
        }
    }
    out.retain(|l| !l.is_empty() && l != "• ");
    out
}

impl Help {
    /// Read `Data/help.xml` and `Data/internal_strings.xml` from an install.
    pub fn load(install: &Path) -> Option<Help> {
        let strings = internal_strings(install)?;
        let path = install.join("Data/help.xml");
        let text = crate::read(&path).ok()?;
        let doc = crate::parse(&path, &text).ok()?;
        let mut entries = HashMap::new();
        for e in doc.descendants().filter(|n| n.has_tag_name("ENTRY")) {
            let Some(name) = e.attribute("name") else {
                continue;
            };
            let mut path: Vec<String> = e
                .ancestors()
                .skip(1)
                .filter(|a| a.is_element() && a.parent().is_some_and(|p| p.is_element()))
                .map(|a| a.tag_name().name().to_uppercase())
                .collect();
            path.reverse();
            path.push(name.to_uppercase());
            let key = path.join("/");
            let Some(s) = e.children().find(|c| c.has_tag_name("STRING")) else {
                continue;
            };
            // `get_element` returns the first match.
            entries.entry(key).or_insert_with(|| lines_of(s));
        }
        Some(Help { entries, strings })
    }

    /// An `internal_strings.xml` slot's text.
    pub fn slot(&self, slot: usize) -> &str {
        self.strings.get(slot).map_or("", String::as_str)
    }

    /// One entry by key, as `HelpXML::get_element` finds it.
    pub fn entry(&self, key: &str) -> Option<&[String]> {
        self.entries.get(&key.to_uppercase()).map(Vec::as_slice)
    }

    /// The key `Scene::set_help_type` builds for a typed button: `graph` is
    /// the type's `GRAPH` column (its `help_name`), unused for a technology.
    pub fn type_key(&self, ty: i32, graph: &str) -> Option<String> {
        use crate::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
        if AGES.contains(&ty) {
            Some(format!("{}{}", self.slot(SLOT_AGES), ty - 0x21f))
        } else if ty >= sim::ids::spell::FIRST {
            Some(format!("{}{graph}", self.slot(SLOT_CRAFTS)))
        } else if ty >= BASE_TECHTYPES {
            Some(self.slot(SLOT_TECHCAT).to_string())
        } else if ty >= BASE_BUILDTYPES {
            Some(format!("{}{graph}", self.slot(SLOT_BUILDINGS)))
        } else if ty >= BASE_UNITTYPES {
            Some(format!("{}{graph}", self.slot(SLOT_UNITS)))
        } else {
            None
        }
    }

    /// `Scene::load_help_key`'s three reads at `verbosity`, the lines of
    /// those entries that exist, in order.
    pub fn lines(&self, key: &str, verbosity: i32) -> Vec<String> {
        let second = self.slot(if verbosity < 2 { SLOT_LV } else { SLOT_MV });
        let third = self.slot(if verbosity < 3 { SLOT_NV } else { SLOT_V });
        [
            key.to_string(),
            format!("{key}{second}"),
            format!("{key}{third}"),
        ]
        .iter()
        .filter_map(|k| self.entry(k))
        .flatten()
        .cloned()
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader with no install: a path is its sections and name, the
    /// first `STRING` wins, the markup breaks lines, and the three reads
    /// keep what exists.
    #[test]
    fn a_help_key_reads_three_entries_by_path() {
        let xml = r#"<ROOT><A><B><ENTRY name="k"><STRING>one
            two<BULLET/>three</STRING><STRING>no</STRING></ENTRY>
            <ENTRY name="kNV"><STRING>four</STRING></ENTRY></B></A></ROOT>"#;
        let doc = roxmltree::Document::parse(xml).unwrap();
        let mut h = Help {
            strings: vec![String::new(); 6000],
            ..Help::default()
        };
        h.strings[SLOT_MV] = "MV".into();
        h.strings[SLOT_LV] = "LV".into();
        h.strings[SLOT_V] = "V".into();
        h.strings[SLOT_NV] = "NV".into();
        for e in doc.descendants().filter(|n| n.has_tag_name("ENTRY")) {
            let name = e.attribute("name").unwrap().to_uppercase();
            let s = e.children().find(|c| c.has_tag_name("STRING")).unwrap();
            h.entries.insert(format!("A/B/{name}"), lines_of(s));
        }
        assert_eq!(h.entry("a/b/k").unwrap(), ["one two", "• three"]);
        assert_eq!(h.lines("A/B/K", 2), ["one two", "• three", "four"]);
        assert_eq!(h.lines("A/B/K", 3), ["one two", "• three"]);
    }
}
