//! **The siblings of nine mended reads, listed and read at their addresses**
//! (item 5062; DECISIONS 162 §3, 163 §3, 175 §5, 176 §4).
//!
//! Nine rules each moved one read and left its siblings unread. A leaf whose
//! fix moves one read is booked with a lister of every such read, crate-wide:
//! this file is that lister, and its tests hold it to the source.
//!
//! - [`SITES`] names every site of each family, by file and enclosing
//!   function, beside the original's read at the same place and the verdict
//!   of reading the two side by side.
//! - [`every_site_of_a_listed_family_is_a_row`] scans the crate's production
//!   source for each greppable family's spelling and fails on a site no row
//!   names, or a row that names no site: a new caller of `Sim::active` lands
//!   with its reading or the build is red.
//! - [`the_lister_s_count_is_pinned`] holds the item's count: the sites read
//!   at their address, of the lister's total.
//! - [`every_row_cites_its_function_by_the_export`] checks each address
//!   against the decompile export's `INDEX.tsv` where the export is on the
//!   machine.
//!
//! The families (the item's three, as the readings found them):
//!
//! 1. **A live test.** `Sim::active` / `Sim::struck` / `Sim::slot_live`
//!    against the slot's `ObjectData +0x8 & 1` (items 5041, 5044; parked
//!    5044a), and a dead slot's fields read past `alive()` (5059, 5076;
//!    parked 5076a, 5070a).
//! 2. **A read off the wrong holder.** A unit's attack copy
//!    (`combat.target`, `combat.mandatory`) where the original reads an
//!    order (5029a); the units' chain without its buildings (5050b).
//! 3. **A slot where the original holds an object number** (5054a, 5069a,
//!    5073a, 5075a).
//! 4. **`World::tregion_alt`'s callers** against `get_tregion`'s unbounded
//!    flat read (5030a).

use crate::no_float::source_files;

/// A family of sibling reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Family {
    /// A caller of `Sim::active(Obj)`.
    Active,
    /// A caller of `Sim::struck(Obj)`.
    Struck,
    /// A caller of `Sim::slot_live(Obj)`.
    SlotLive,
    /// A caller of `Sim::collider_of` (a collider's slot, alive or not).
    ColliderOf,
    /// A read of a unit's attack copy, `combat.target` / `combat.mandatory`.
    AttackCopy,
    /// A walker of the units-only chain, `Sim::cell_chain`.
    CellChain,
    /// A caller of `World::tregion_alt`.
    Tregion,
    /// A slot where the original holds an object number — named sites, not
    /// a spelling: held by their needle's presence, not exhaustively.
    ObjectNumber,
}

impl Family {
    /// The spellings that make a production line a site of the family, and
    /// the spellings that exempt it (a definition, a write). `None`: the
    /// family is not greppable and its rows are held by their needle alone.
    fn spelling(self) -> Option<(&'static [&'static str], &'static [&'static str])> {
        Some(match self {
            Family::Active => (
                &[
                    "self.active(",
                    "sim.active(",
                    "self.s.active(",
                    "Self::active(",
                ],
                &["fn active("],
            ),
            Family::Struck => (&[".struck(", "Self::struck("], &["fn struck("]),
            Family::SlotLive => (&[".slot_live(", "Self::slot_live("], &["fn slot_live("]),
            Family::ColliderOf => (&["collider_of("], &["fn collider_of("]),
            Family::AttackCopy => (
                &["combat.target", "combat.mandatory"],
                &["combat.target =", "combat.mandatory ="],
            ),
            Family::CellChain => (&["cell_chain("], &["fn cell_chain("]),
            Family::Tregion => (&["tregion_alt("], &["fn tregion_alt("]),
            Family::ObjectNumber => return None,
        })
    }
}

/// What reading the site beside the original's found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The same predicate on the same holder; the family's corner cannot
    /// part it here.
    Agrees,
    /// The original's read differs and this crate now reads it (the item
    /// that built it named).
    Built(&'static str),
    /// Read at its address: no original at this site (a view, a seam that
    /// answers in place of an arm this crate does not carry).
    NoCounterpart,
    /// The original's read differs and is not built; the input that parts
    /// them, and why it stands (a build that parts a whole game stops the
    /// item; a corner no run reaches is parked).
    Differs(&'static str),
    /// Not yet read at its address.
    Unread,
}

impl Verdict {
    /// A site read at its address: every verdict but [`Verdict::Unread`].
    fn read(self) -> bool {
        !matches!(self, Verdict::Unread)
    }
}

/// One site: `hits` lines of `family` in `file`'s function `func`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Site {
    pub family: Family,
    /// Relative to `crates/sim/src/`.
    pub file: &'static str,
    /// The enclosing `fn`'s name.
    pub func: &'static str,
    /// The family's lines in the function (an [`Family::ObjectNumber`]
    /// row: 1, its needle's presence).
    pub hits: usize,
    /// The original's read at the same place: `Name@address:line`, or the
    /// instruction address; empty for [`Verdict::NoCounterpart`].
    pub original: &'static str,
    pub verdict: Verdict,
    /// [`Family::ObjectNumber`] only: a spelling the function must hold.
    pub needle: &'static str,
}

const fn site(
    family: Family,
    file: &'static str,
    func: &'static str,
    hits: usize,
    original: &'static str,
    verdict: Verdict,
) -> Site {
    Site {
        family,
        file,
        func,
        hits,
        original,
        verdict,
        needle: "",
    }
}

use Family::*;
use Verdict::*;

/// Every site, family by family, at the tree of item 5062.
pub(crate) const SITES: &[Site] = &[];

/// The item's count: the sites read at their address, of the lister's
/// total (rows; a row is one function's lines of one family).
const READ_AT_ADDRESS: (usize, usize) = (0, 0);

/// The production lines of `text` up to an inline `#[cfg(test)] mod`, each
/// with its 1-based number and its enclosing function's name.
fn production_lines(text: &str) -> Vec<(usize, &str, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut func = String::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t == "#[cfg(test)]"
            && lines.get(i + 1).is_some_and(|n| {
                n.trim_start().starts_with("mod ") || n.trim_start().starts_with("pub mod ")
            })
        {
            break;
        }
        if t.starts_with("//") {
            continue;
        }
        if let Some(at) = fn_name_at(t) {
            func = at;
        }
        out.push((i + 1, *line, func.clone()));
    }
    out
}

/// The name a line declares with `fn`, if it does.
fn fn_name_at(t: &str) -> Option<String> {
    let mut rest = t;
    loop {
        let at = rest.find("fn ")?;
        let before_ok = at == 0
            || !rest.as_bytes()[at - 1].is_ascii_alphanumeric() && rest.as_bytes()[at - 1] != b'_';
        let after = &rest[at + 3..];
        if before_ok {
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && after[name.len()..].starts_with(['(', '<']) {
                return Some(name);
            }
        }
        rest = after;
    }
}

/// Every site the source holds for a greppable family:
/// `(family, file, func) → lines`.
fn scan() -> std::collections::BTreeMap<(Family, String, String), Vec<usize>> {
    let families = [
        Active, Struck, SlotLive, ColliderOf, AttackCopy, CellChain, Tregion,
    ];
    let mut out = std::collections::BTreeMap::new();
    for (file, test, text) in source_files() {
        if test || file == "sibling_reads.rs" {
            continue;
        }
        for (n, line, func) in production_lines(&text) {
            let code = line.split("//").next().unwrap_or("");
            for f in families {
                let (spell, exempt) = f.spelling().expect("greppable");
                let hit = spell.iter().any(|s| code.contains(s))
                    && !exempt
                        .iter()
                        .any(|e| code.contains(e) && !code.contains(&format!("{e}=")));
                if hit {
                    out.entry((f, file.clone(), func.clone()))
                        .or_insert_with(Vec::new)
                        .push(n);
                }
            }
        }
    }
    out
}

#[test]
fn every_site_of_a_listed_family_is_a_row() {
    let found = scan();
    let mut failures = Vec::new();
    for ((f, file, func), lines) in &found {
        let rows: Vec<&Site> = SITES
            .iter()
            .filter(|s| s.family == *f && s.file == file && s.func == func)
            .collect();
        let listed: usize = rows.iter().map(|s| s.hits).sum();
        if listed != lines.len() {
            failures.push(format!(
                "{f:?} {file} `{func}`: {} line(s) {lines:?}, the lister names {listed}",
                lines.len()
            ));
        }
    }
    for s in SITES.iter().filter(|s| s.family.spelling().is_some()) {
        if !found.contains_key(&(s.family, s.file.to_string(), s.func.to_string())) {
            failures.push(format!(
                "{:?} {} `{}`: a row with no site (moved or gone: re-read it)",
                s.family, s.file, s.func
            ));
        }
    }
    let sources: std::collections::BTreeMap<String, String> =
        source_files().into_iter().map(|(f, _, t)| (f, t)).collect();
    for s in SITES.iter().filter(|s| s.family == ObjectNumber) {
        let held = sources.get(s.file).is_some_and(|t| {
            production_lines(t)
                .iter()
                .any(|(_, l, func)| func == s.func && l.contains(s.needle))
        });
        if !held {
            failures.push(format!(
                "ObjectNumber {} `{}`: needle `{}` not in the function",
                s.file, s.func, s.needle
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "item 5062's lister and the source disagree ({}); a new site lands with its reading \
         at the original's address (`crates/sim/src/sibling_reads.rs`):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn the_lister_s_count_is_pinned() {
    let read = SITES.iter().filter(|s| s.verdict.read()).count();
    assert_eq!(
        (read, SITES.len()),
        READ_AT_ADDRESS,
        "the sites read at their address, of the lister's total"
    );
    for s in SITES {
        let cited = !s.original.is_empty();
        match s.verdict {
            NoCounterpart | Unread => {}
            _ => assert!(
                cited,
                "{:?} {} `{}`: a verdict with no address",
                s.family, s.file, s.func
            ),
        }
    }
}

#[test]
fn every_row_cites_its_function_by_the_export() {
    let home = std::env::var("HOME").unwrap_or_default();
    let index_path = format!("{home}/ghidra-projects/decomp/INDEX.tsv");
    let Ok(index) = std::fs::read_to_string(&index_path) else {
        eprintln!("skipping: no {index_path} (the Ghidra export is not on this machine)");
        return;
    };
    let mut funcs = std::collections::BTreeMap::new();
    for line in index.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(n)) = (it.next(), it.next()) {
            if let Ok(a) = u32::from_str_radix(a, 16) {
                funcs.insert(a, n.to_string());
            }
        }
    }
    let mut failures = Vec::new();
    for s in SITES {
        for cite in s.original.split([';', ',']) {
            let cite = cite.trim();
            let Some((name, rest)) = cite.split_once('@') else {
                continue;
            };
            let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            let Ok(addr) = u32::from_str_radix(&hex, 16) else {
                failures.push(format!("{cite}: no address"));
                continue;
            };
            match funcs.get(&addr) {
                Some(n) if n.ends_with(name.trim()) || name.trim().ends_with(n.as_str()) => {}
                Some(n) => failures.push(format!("{cite}: the export names {addr:08x} `{n}`")),
                None => failures.push(format!("{cite}: {addr:08x} is no function of the export")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
