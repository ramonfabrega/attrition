//! Every range that differs over a window of states (the pass of
//! 2026-11-27).
//!
//! The scorer names one leaf a line: the first range that parts on the
//! line's first parted state. A landing wants the states round it — what
//! parted a tick earlier on another line, whether a record is absent on
//! one side, the whole of one record on both. Each row landing answered
//! that with a probe test cherry-picked from the landing before, pointed
//! at its row by hand and reverted before its gate; sixteen journals name
//! it. This is that printer, kept: [`print_ranges`], and the example
//! `print_ranges` over it.
use crate::checksum::CHECKSUM_LINES;
use crate::checksum::fields::{differing_fields, range_fields};
use crate::checksum::state;
use crate::trace::ranges::{OVER, Record};
use std::collections::HashMap;
use std::path::Path;

/// What to print: the states `lo..=hi`, one record's fields on both
/// sides whenever its line is read (`record`, a line's name and a
/// record), and every field of a parted range, not only the differing
/// ones (`all`).
pub struct Window<'a> {
    pub lo: i32,
    pub hi: i32,
    pub record: Option<(&'a str, i16)>,
    pub all: bool,
}

/// How far a lost pairing looks for four ranges running that agree.
const RESYNC: usize = 40;

/// The fields a record one side alone holds is read by: whose it is,
/// which, how old, and whether its hits are spent.
const LONE_FIELDS: [&str; 6] = ["who", "o", "uid", "myhits", "damage", "damage_frame"];

/// **Which of ours' fields each of the original's call sites folds**,
/// learned from the ranges a window pairs at one length. The original's
/// ranges carry a call site and no name, so a record the original alone
/// holds printed as bytes; item 5314's first act read such a record as a
/// unit made, where its uid and its hits said a slot one side still
/// walked (parked 5314a). A site that folds several of ours' fields at
/// one length names none.
#[derive(Default)]
pub(crate) struct Sites(HashMap<(usize, u32, usize), Vec<&'static str>>);

impl Sites {
    pub(crate) fn learn(&mut self, line: usize, site: u32, len: usize, field: &'static str) {
        let fields = self.0.entry((line, site, len)).or_default();
        if !fields.contains(&field) {
            fields.push(field);
        }
    }

    /// The one field of ours a site folds at this length.
    pub(crate) fn field(&self, line: usize, site: u32, len: usize) -> Option<&'static str> {
        match self.0.get(&(line, site, len))?.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// What follows a lone range's bytes: ours' name for it and its
    /// [`LONE_FIELDS`], or nothing for a site the window never paired.
    pub(crate) fn note(&self, line: usize, name: &str, site: u32, bytes: &[u8]) -> String {
        let Some(field) = self.field(line, site, bytes.len()) else {
            return String::new();
        };
        let read: Vec<String> = range_fields(name, field, bytes)
            .unwrap_or_default()
            .into_iter()
            .filter(|(n, _)| LONE_FIELDS.contains(&n.as_str()))
            .map(|(n, v)| format!("{n} {v}"))
            .collect();
        if read.is_empty() {
            format!("; ours' {field}")
        } else {
            format!("; ours' {field}: {}", read.join(", "))
        }
    }
}

/// One step of the pairing: a range on both sides, or one a side holds
/// alone.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Step {
    Both(usize, usize),
    Ours(usize),
    Theirs(usize),
}

/// **The two sides' ranges, paired in fold order.** Equal bytes pair, and
/// so do two ranges of one length past a byte: a record's fields part
/// where its length stands. Where the lengths part, a side holds a range
/// the other does not; the pairing skips up to [`RESYNC`] on one side to
/// where the next four agree, and names what it skipped. With no such
/// place the two are paired as they stand, and the lengths say so.
pub(crate) fn pair(ours: &[&[u8]], theirs: &[&[u8]]) -> Vec<Step> {
    let agree = |a: usize, b: usize| {
        (0..4).all(|t| a + t < ours.len() && b + t < theirs.len() && ours[a + t] == theirs[b + t])
    };
    let mut out = Vec::with_capacity(ours.len().max(theirs.len()));
    let (mut i, mut j) = (0, 0);
    while i < ours.len() && j < theirs.len() {
        let same_shape = ours[i].len() == theirs[j].len() && ours[i].len() > 1;
        if ours[i] == theirs[j] || same_shape {
            out.push(Step::Both(i, j));
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let skip = (1..RESYNC)
            .flat_map(|d| [(d, 0), (0, d)])
            .find(|&(da, db)| agree(i + da, j + db));
        match skip {
            Some((da, db)) => {
                out.extend((0..da).map(|t| Step::Ours(i + t)));
                out.extend((0..db).map(|t| Step::Theirs(j + t)));
                (i, j) = (i + da, j + db);
            }
            None => {
                out.push(Step::Both(i, j));
                (i, j) = (i + 1, j + 1);
            }
        }
    }
    out.extend((i..ours.len()).map(Step::Ours));
    out.extend((j..theirs.len()).map(Step::Theirs));
    out
}

/// How far [`pair_named`] looks: past a whole record and the next one's
/// head.
const REACH: usize = 512;

/// **Which of ours' fields each call site folds**, at a length: what the
/// original's nameless ranges are read by in a line's second pairing. A
/// helper folds several fields from one site, so a site holds a set. It is
/// learned where the first pairing is sure, a pair of equal bytes between
/// two others, never on a parted record, where that pairing slips.
#[derive(Default)]
struct Folds(HashMap<(u32, usize), Vec<&'static str>>);

impl Folds {
    /// `field` of ours' range, `site` and bytes of the original's.
    fn learn(steps: &[Step], ours: &[(&'static str, &[u8])], theirs: &[(u32, &[u8])]) -> Self {
        let equal = |s: &Step| matches!(*s, Step::Both(i, j) if ours[i].1 == theirs[j].1);
        let mut out = Self::default();
        for run in steps.windows(3).filter(|run| run.iter().all(equal)) {
            if let Step::Both(i, j) = run[1] {
                let fields = out.0.entry((theirs[j].0, theirs[j].1.len())).or_default();
                if !fields.contains(&ours[i].0) {
                    fields.push(ours[i].0);
                }
            }
        }
        out
    }

    /// Whether the site folds the field; `None` for a site never learned.
    fn reads(&self, site: u32, len: usize, field: &str) -> Option<bool> {
        Some(self.0.get(&(site, len))?.contains(&field))
    }
}

/// **The two sides' ranges paired by what each is**, not by its bytes: the
/// second pairing of a line whose records say whose they are (`units`,
/// `builds`). [`pair`] resyncs where four ranges running hold equal bytes,
/// which a parted record does not offer: row 2026's unit 75 had a path of
/// one node on our side and none on the original's, and every range after
/// it printed one out ("12 orders, type 1" for one guard order). Here a
/// path node only one side has is that side's own, and any other slip
/// resyncs where four ranges running fold the same fields, a record's
/// head only against the same `who` and `o`.
fn pair_named(ours: &[(&'static str, &[u8])], theirs: &[(u32, &[u8])], folds: &Folds) -> Vec<Step> {
    let reads = |a: usize, b: usize| {
        let (Some(&(field, x)), Some(&(site, y))) = (ours.get(a), theirs.get(b)) else {
            return false;
        };
        // `who` and `o`, the range's first three bytes on both sides.
        if field == "who..y_internal" && x.get(..3) != y.get(..3) {
            return false;
        }
        folds
            .reads(site, y.len(), field)
            .unwrap_or(x.len() == y.len())
    };
    let agree = |a: usize, b: usize| (0..4).all(|t| reads(a + t, b + t));
    let mut out = Vec::with_capacity(ours.len().max(theirs.len()));
    let (mut i, mut j) = (0, 0);
    while i < ours.len() && j < theirs.len() {
        if reads(i, j) {
            out.push(Step::Both(i, j));
            (i, j) = (i + 1, j + 1);
            continue;
        }
        if ours[i].0 == "path[k]" {
            out.push(Step::Ours(i));
            i += 1;
            continue;
        }
        if folds.reads(theirs[j].0, theirs[j].1.len(), "path[k]") == Some(true) {
            out.push(Step::Theirs(j));
            j += 1;
            continue;
        }
        let skip = (1..REACH)
            .flat_map(|d| [(d, 0), (0, d)])
            .find(|&(da, db)| agree(i + da, j + db));
        match skip {
            Some((da, db)) => {
                out.extend((0..da).map(|t| Step::Ours(i + t)));
                out.extend((0..db).map(|t| Step::Theirs(j + t)));
                (i, j) = (i + da, j + db);
            }
            None => {
                out.push(Step::Both(i, j));
                (i, j) = (i + 1, j + 1);
            }
        }
    }
    out.extend((i..ours.len()).map(Step::Ours));
    out.extend((j..theirs.len()).map(Step::Theirs));
    out
}

/// **A line's two sides paired**: by their bytes ([`pair`]), and again by
/// name ([`pair_named`]) where the line parts and its records say whose
/// they are.
fn pair_line(ours: &[(&'static str, &[u8])], theirs: &[(u32, &[u8])]) -> Vec<Step> {
    let a: Vec<&[u8]> = ours.iter().map(|r| r.1).collect();
    let b: Vec<&[u8]> = theirs.iter().map(|r| r.1).collect();
    let steps = pair(&a, &b);
    if a == b || !ours.iter().any(|r| r.0 == "who..y_internal") {
        return steps;
    }
    pair_named(ours, theirs, &Folds::learn(&steps, ours, theirs))
}

/// The bytes of two ranges that differ, where no decoder names a field.
fn bytes_apart(a: &[u8], b: &[u8]) -> String {
    let at = |s: &[u8], n: usize| {
        s.get(n)
            .map_or_else(|| "end".into(), |x| format!("{x:#04x}"))
    };
    let apart: Vec<String> = (0..a.len().max(b.len()))
        .filter(|&n| a.get(n) != b.get(n))
        .take(32)
        .map(|n| format!("{n}: {}|{}", at(a, n), at(b, n)))
        .collect();
    format!("bytes (ours|original) {}", apart.join(", "))
}

/// **Print every range that differs on the states `w.lo..=w.hi`** of
/// `recording`, walked from its lobby, against the original's ranges
/// record, each line handed to `out`. Returns how many ranges differed,
/// a side's own among them. A line the record does not keep, or that
/// ours does not emit, is said once and not counted.
pub fn print_ranges(
    install: &Path,
    recording: &Path,
    ranges: &Path,
    w: &Window,
    out: &mut dyn FnMut(String),
) -> Result<u32, String> {
    if w.lo < 0 || w.hi < w.lo {
        return Err(format!("states {}..={}: not a window", w.lo, w.hi));
    }
    let rec = crate::recgame::read(&recording.to_string_lossy()).map_err(|e| e.to_string())?;
    let mut record = Record::open(ranges).map_err(|e| format!("{}: {e}", ranges.display()))?;
    let inst = crate::Install::new(install);
    let loaded = crate::load::load(&inst).map_err(|e| e.to_string())?;
    let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
    let rules = inst.rules().map_err(|e| e.to_string())?;
    let tribes = inst.tribe_defs(&rules).map_err(|e| e.to_string())?;
    let mut built = super::recording_start(&loaded, &rec);
    let mut stream = crate::input::Stream::pump(&rec);
    let mut differing = 0u32;
    let mut said = [false; 12];
    let mut sites = Sites::default();
    for state in w.lo..=w.hi {
        while built.sim.frame < i64::from(state) {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // The original tags a state's set with the frame that just ran.
        let Some(set) = record.first_of(i64::from(state) - 1).cloned() else {
            out(format!("{state}: the record holds no set"));
            continue;
        };
        if set.flags & OVER != 0 {
            out(format!("{state}: the record's buffer overflowed"));
            continue;
        }
        let all = record.ranges(&set).map_err(|e| e.to_string())?;
        let lines = state::ranges(&built.sim, &look, &tribes);
        for (li, (name, ..)) in CHECKSUM_LINES.iter().take(12).enumerate() {
            let unread = match (&lines[li], record.keeps(li)) {
                (None, _) => Some("ours emits no line"),
                (_, false) => Some("the record keeps no ranges"),
                _ => None,
            };
            if let Some(why) = unread {
                if !std::mem::replace(&mut said[li], true) {
                    out(format!("{name}: {why}"));
                }
                continue;
            }
            let ours = lines[li].as_ref().expect("read above");
            let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
            if ours.ranges.len() != theirs.len() {
                out(format!(
                    "{state} {name}: {} ranges in ours, {} in the original",
                    ours.ranges.len(),
                    theirs.len()
                ));
            }
            let named: Vec<_> = (ours.ranges.iter())
                .map(|r| (r.field, r.bytes.as_slice()))
                .collect();
            let sited: Vec<_> = theirs.iter().map(|r| (r.site, &r.bytes[..])).collect();
            let steps = pair_line(&named, &sited);
            for step in &steps {
                if let Step::Both(i, j) = *step
                    && ours.ranges[i].bytes.len() == theirs[j].bytes.len()
                {
                    let (r, t) = (&ours.ranges[i], theirs[j]);
                    sites.learn(li, t.site, t.bytes.len(), r.field);
                }
            }
            // A units record opens on `who`; the ranges after it are its.
            let mut who = 0u8;
            for step in steps {
                match step {
                    Step::Ours(i) => {
                        differing += 1;
                        let r = &ours.ranges[i];
                        out(format!(
                            "{state} {name} range {i}, record {}, {}: {} bytes in ours alone",
                            r.record,
                            r.field,
                            r.bytes.len()
                        ));
                    }
                    Step::Theirs(j) => {
                        differing += 1;
                        let r = theirs[j];
                        out(format!(
                            "{state} {name} original range {j}: {} bytes in the original alone, \
                             call site {:#x}, {:?}{}",
                            r.bytes.len(),
                            r.site,
                            &r.bytes[..r.bytes.len().min(if w.all { usize::MAX } else { 24 })],
                            sites.note(li, name, r.site, &r.bytes)
                        ));
                    }
                    Step::Both(i, j) => {
                        let (r, t) = (&ours.ranges[i], theirs[j]);
                        if r.field == "who..y_internal" {
                            who = r.bytes[0];
                        }
                        // `--rec LINE:-1`: every record of the line.
                        let wanted =
                            w.record == Some((*name, r.record)) || w.record == Some((*name, -1));
                        let parted = r.bytes != t.bytes;
                        if wanted || (parted && w.all) {
                            for (side, bytes) in [("ours", &r.bytes), ("original", &t.bytes)] {
                                out(format!(
                                    "{state} {name} record {}, {}, {side}: {}",
                                    r.record,
                                    r.field,
                                    // A decoder reads ours' layout: bytes of another
                                    // length are the original's own, and stay bytes.
                                    Some(bytes)
                                        .filter(|b| b.len() == r.bytes.len())
                                        .and_then(|b| range_fields(name, r.field, b))
                                        .map_or_else(|| format!("{bytes:?}"), |f| format!("{f:?}"))
                                ));
                            }
                        }
                        if !parted {
                            continue;
                        }
                        differing += 1;
                        let fields = differing_fields(name, r.field, &r.bytes, &t.bytes);
                        let apart = if fields.is_empty() {
                            bytes_apart(&r.bytes, &t.bytes)
                        } else {
                            fields
                                .iter()
                                .map(|(n, x, y)| format!("{n} ours {x}, original {y}"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        };
                        out(format!(
                            "{state} {name} range {i}, record {}, {}: {apart}",
                            r.record, r.field
                        ));
                        if li == 0
                            && let Some(u) = built.sim.unit_by_o(who, r.record)
                        {
                            let unit = &built.sim.units[u];
                            out(format!(
                                "  who {who}, unit slot {u}, type {}, at ({}, {})",
                                unit.type_index, unit.pos.x, unit.pos.y
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(differing)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The pairing names what a side holds alone and what parts in
    /// place.** Seen red with the resync taken out (the inserted range
    /// then pairs with its neighbour and every later one reads parted).
    #[test]
    fn the_pairing_names_a_side_s_own_range_and_a_parted_one() {
        let r = |k: u8, n: usize| vec![k; n];
        let ours: Vec<Vec<u8>> = (0..8).map(|k| r(k, 4 + k as usize % 3)).collect();
        let same: Vec<&[u8]> = ours.iter().map(Vec::as_slice).collect();
        let whole: Vec<Step> = (0..8).map(|k| Step::Both(k, k)).collect();
        assert_eq!(pair(&same, &same), whole, "equal sides pair one for one");
        // One range parted in place: paired, its bytes for the caller.
        let mut parted = ours.clone();
        parted[3][1] ^= 1;
        let b: Vec<&[u8]> = parted.iter().map(Vec::as_slice).collect();
        assert_eq!(pair(&same, &b), whole);
        // One range the original holds alone, of a length of its own.
        let mut more = ours.clone();
        more.insert(2, vec![9; 11]);
        let b: Vec<&[u8]> = more.iter().map(Vec::as_slice).collect();
        let got = pair(&same, &b);
        assert_eq!(got[2], Step::Theirs(2));
        assert_eq!(got[3], Step::Both(2, 3));
        assert_eq!(got.len(), 9);
        assert_eq!(
            got.iter().filter(|s| matches!(s, Step::Both(..))).count(),
            8
        );
        // And one ours holds alone, at the end, past any resync.
        assert_eq!(
            pair(&b, &same)[2],
            Step::Ours(2),
            "the same range, from the other side"
        );
        let short = &same[..7];
        assert_eq!(pair(&same, short).last(), Some(&Step::Ours(7)));
    }

    /// **A record whose path is empty on one side stays in step** (row
    /// 2026's unit 75: a path of one node and two orders on ours, no path
    /// and one guard order on the original's, printed as "12 orders, type
    /// 1"). Seen red with [`pair_line`] left at [`pair`]: the node
    /// pairs with the original's `orders.count`.
    #[test]
    fn an_empty_path_on_one_side_leaves_the_orders_in_step() {
        type Row = (&'static str, u32, Vec<u8>);
        let int = |v: i32| v.to_le_bytes().to_vec();
        // One helper folds the count and the type: the site tells neither.
        let unit = |o: u8, nodes: usize, orders: &[(i32, u8)]| -> Vec<Row> {
            let mut r: Vec<Row> = vec![
                ("flags", 1, vec![1]),
                ("who..y_internal", 2, [vec![0, o, 0], vec![o; 12]].concat()),
                ("path.size..increment", 3, vec![nodes as u8; 9]),
            ];
            r.extend((0..nodes).map(|k| ("path[k]", 4, vec![k as u8 + 9; 16])));
            r.push(("orders.count", 5, int(orders.len() as i32)));
            for &(kind, salt) in orders {
                r.push(("order.type", 5, int(kind)));
                r.push(("order.node", 6, vec![0]));
                r.push(("order.flags", 7, vec![salt]));
                if kind == 12 {
                    r.push(("order.target", 8, vec![salt; 10]));
                    r.push(("order.guard", 9, vec![salt; 24]));
                } else {
                    r.push(("order.move", 10, vec![salt; 76]));
                }
            }
            r.push(("guys.length", 11, int(1)));
            r.push(("guys.size", 12, int(1)));
            r.push(("guy", 13, vec![o; 148]));
            r
        };
        let line = |mid: Vec<Row>| -> Vec<Row> {
            let whole = |o: u8| unit(o, 2, &[(2, 1), (12, 4)]);
            let mut r: Vec<Row> = (0..20).flat_map(whole).collect();
            r.extend(mid);
            r.extend((80..83).flat_map(whole));
            r
        };
        let ours = line(unit(75, 1, &[(2, 1), (12, 4)]));
        let theirs = line(unit(75, 0, &[(12, 5)]));
        let named: Vec<_> = ours.iter().map(|r| (r.0, r.2.as_slice())).collect();
        let sited: Vec<_> = theirs.iter().map(|r| (r.1, r.2.as_slice())).collect();
        let (mut lone, mut met) = (Vec::new(), 0);
        for step in pair_line(&named, &sited) {
            match step {
                Step::Both(i, j) => {
                    assert_eq!(
                        ours[i].0, theirs[j].0,
                        "ours' range {i}, the original's {j}"
                    );
                    met += 1;
                }
                Step::Ours(i) => lone.push(ours[i].0),
                Step::Theirs(j) => panic!("the original's {} alone", theirs[j].0),
            }
        }
        // The node, and one order of the two.
        assert_eq!(
            lone,
            [
                "path[k]",
                "order.move",
                "order.type",
                "order.node",
                "order.flags"
            ]
        );
        assert_eq!(met, theirs.len());
    }

    /// **A lone range of the original is named by the field its call site
    /// folds on the paired ranges, and read for its uid and hits** (parked
    /// 5314a). A site that folds two of ours' fields at one length names
    /// neither, and a site never paired says nothing. Seen red with
    /// `field` answering a site's first field whatever else it folds.
    #[test]
    fn a_lone_range_is_read_by_its_call_site() {
        use sim::checksum::builds::OBJECT_FIELDS;
        let len = OBJECT_FIELDS
            .iter()
            .map(|&(_, at, w)| at + w)
            .max()
            .unwrap()
            - 0x20;
        let mut body = vec![0u8; len];
        let at = |name: &str| OBJECT_FIELDS.iter().find(|f| f.0 == name).unwrap().1 - 0x20;
        body[at("uid")..at("uid") + 2].copy_from_slice(&256i16.to_le_bytes());
        body[at("myhits")..at("myhits") + 4].copy_from_slice(&(-3i32).to_le_bytes());
        let mut sites = Sites::default();
        sites.learn(0, 0x60cfcd, len, "myhits..launch_frames");
        sites.learn(0, 0x46df67, 4, "path.size");
        sites.learn(0, 0x46df67, 4, "order.kind");
        let note = sites.note(0, "units", 0x60cfcd, &body);
        assert!(
            note.starts_with("; ours' myhits..launch_frames: "),
            "{note}"
        );
        assert!(
            note.contains("uid 256") && note.contains("myhits -3"),
            "{note}"
        );
        assert_eq!(
            sites.note(0, "units", 0x46df67, &[1, 0, 0, 0]),
            "",
            "two fields, one site"
        );
        assert_eq!(
            sites.note(0, "units", 0x999999, &body),
            "",
            "a site never paired"
        );
        assert_eq!(
            sites.note(1, "units", 0x60cfcd, &body),
            "",
            "another line's site"
        );
    }

    /// **The printer reads a state's set as the scorer does**: on the
    /// long window game, whole on every line, no range differs on three
    /// states of the record its army split was taken on. A set read one
    /// frame off parts hundreds (seen red with `state` for `state - 1`).
    #[test]
    fn a_whole_game_prints_no_differing_range() {
        let Some(root) = crate::testenv::install_root() else {
            return;
        };
        let lab = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("ron-data/lab-experiments");
        let game = crate::testenv::experiment(
            &lab.join("2026-11-17-codex-live-recording"),
            "window-long.rcx",
        );
        let ranges = crate::testenv::experiment(
            &lab.join("2026-11-17-codex-window-9211"),
            "map-14/rontrace.ranges",
        );
        let (Some(game), Some(ranges)) = (game, ranges) else {
            return;
        };
        let mut lines = Vec::new();
        let w = Window {
            lo: 9210,
            hi: 9212,
            record: Some(("units", 1)),
            all: false,
        };
        let n = print_ranges(root.as_ref(), &game, &ranges, &w, &mut |l| lines.push(l)).unwrap();
        assert_eq!(n, 0, "{lines:#?}");
        assert!(
            lines
                .iter()
                .any(|l| l.contains("units record 1,") && l.contains("ours")),
            "the asked record is printed on both sides: {lines:#?}"
        );
    }
}
