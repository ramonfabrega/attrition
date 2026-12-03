//! **`Leader::produce_building`'s candidates on the packets, cell for cell**
//! (item 5008, `docs/RECGAME.md` §22).
//!
//! Every call a packet's state names — each seated leader, each of its live
//! cities with the city's centre as the anchor, each building type the tech
//! tree carries — is made on both sides on the same state: theirs by
//! `tools/recomp/candidates.py` on the packet (`step4.py`'s machinery, one
//! load, every write undone between calls), ours on a clone of our walk's
//! state on the packet's frame, with `sim::ai::ai_place::compares` armed.
//! The list is every candidate that reaches the spiral's `score < best`
//! test, `(cell x, cell y, score)` in order — theirs read at `006e23e7`.
//! A call **agrees** when the two lists are equal, entry for entry.
//!
//! The tables live outside the repository
//! (`$RON_CANDIDATES_DIR/<run>/theirs.tsv`, default under
//! `~/ron-data/lab-experiments/2026-12-03-item-5008/candidates`); a machine
//! without one skips that packet and says so. `RON_CANDIDATES_CALLS=1`
//! writes `<run>/calls.tsv` from our walk — the input the tool takes.

use crate::diff::Built;

/// One call of `produce_building(t, near, escrow)` on seat `who`'s leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Call {
    pub who: u8,
    pub t: i32,
    pub near: i32,
    pub escrow: i32,
}

/// `(cell x, cell y, score)`, one candidate at the spiral's compare.
type Compare = (i32, i32, i32);

/// Theirs: one call's list, its return and how the run stopped.
#[derive(Debug)]
pub(super) struct TheirCall {
    pub call: Call,
    pub stop: String,
    pub list: Vec<Compare>,
    /// `site t x y`: where the call reached `Objects::init_build`
    /// (`006e2ca3`), a table written since item 5011; `None` in an older
    /// table, or a call that placed nothing.
    pub site: Option<Site>,
}

/// `(tree id, x, y)`, as `Objects::init_build` takes them.
type Site = (i32, i32, i32);

fn dir() -> std::path::PathBuf {
    std::env::var_os("RON_CANDIDATES_DIR").map_or_else(
        || {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
                .join("ron-data/lab-experiments/2026-12-03-item-5008/candidates")
        },
        std::path::PathBuf::from,
    )
}

/// The calls a state names: each seated leader's live cities, each city's
/// centre the anchor (`make_this`'s `place_building` arm passes it), and
/// every building type with a tech-tree id, `escrow` 0. The set is ours to
/// choose — the item's "every building type a leader may place" taken
/// whole, the original's `produce_building` asking no prerequisite of its
/// own; what the callers never ask is called anyway, and named so.
pub(super) fn calls(sim: &sim::Sim) -> Vec<Call> {
    let mut out = Vec::new();
    for c in &sim.cities.cities {
        if !c.alive {
            continue;
        }
        let Some(b) = sim.buildings.get(c.building) else {
            continue;
        };
        for bt in &sim.tables.build_types {
            let Some(t) = bt.tree else { continue };
            out.push(Call {
                who: c.owner,
                t: t as i32,
                near: i32::from(b.index),
                escrow: 0,
            });
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Ours: `call` made on a clone of `sim`, the compare list recorded.
/// `None` when the state names no such building or type.
pub(super) fn ours(sim: &sim::Sim, call: Call) -> Option<Vec<Compare>> {
    ours_placed(sim, call).map(|o| o.0)
}

/// [`ours`], and the site the call placed at (`None`: it placed nothing).
fn ours_placed(sim: &sim::Sim, call: Call) -> Option<(Vec<Compare>, Option<Site>)> {
    let rec = sim
        .tables
        .build_types
        .iter()
        .position(|b| b.tree.is_some_and(|t| t as i32 == call.t))?;
    let near = (0..sim.buildings.len()).find(|&h| {
        let b = &sim.buildings[h];
        b.owner == call.who && i32::from(b.index) == call.near && b.alive
    })?;
    let city = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.building == near);
    let mut s = sim.clone();
    sim::ai::ai_place::compares::take_site();
    sim::ai::ai_place::compares::start();
    s.produce_building(call.who, rec, near, city, call.escrow != 0);
    let list = sim::ai::ai_place::compares::take()?;
    Some((list, sim::ai::ai_place::compares::take_site()))
}

/// `theirs.tsv`, as the tool writes it: the logger frame, and the calls.
pub(super) fn read_theirs(text: &str) -> Option<(i64, Vec<TheirCall>)> {
    let mut lines = text.lines();
    let frame = lines
        .next()?
        .strip_prefix("# frame ")?
        .split(' ')
        .next()?
        .parse()
        .ok()?;
    let mut out: Vec<TheirCall> = Vec::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let n = |i: usize| f.get(i).and_then(|x| x.parse::<i32>().ok());
        match f.first() {
            Some(&"call") => out.push(TheirCall {
                call: Call {
                    who: u8::try_from(n(1)?).ok()?,
                    t: n(2)?,
                    near: n(3)?,
                    escrow: n(4)?,
                },
                stop: f.get(6)?.to_string(),
                list: Vec::new(),
                site: None,
            }),
            Some(&"cmp") => out.last_mut()?.list.push((n(1)?, n(2)?, n(3)?)),
            Some(&"site") => out.last_mut()?.site = Some((n(1)?, n(2)?, n(3)?)),
            _ => return None,
        }
    }
    Some((frame, out))
}

/// One packet's tally: calls made, calls whose lists agree, and each
/// parted call's first differing entry.
#[derive(Debug, Default)]
pub(super) struct Tally {
    pub made: usize,
    pub agree: usize,
    /// Calls whose run stopped before the spiral's tail in theirs.
    pub unfinished: usize,
    pub parted: Vec<String>,
}

/// Each of theirs' calls made on ours, the lists compared entry for entry.
pub(super) fn tally(sim: &sim::Sim, theirs: &[TheirCall]) -> Tally {
    let mut t = Tally::default();
    for th in theirs {
        t.made += 1;
        // A list theirs did not finish is no list (`candidates.py`'s
        // `before-tail`): counted made, never agreeing, and named.
        if th.stop.starts_with("before-tail") {
            t.unfinished += 1;
            t.parted
                .push(format!("{:?}: theirs stopped at {}", th.call, th.stop));
            continue;
        }
        let Some((o, placed)) = ours_placed(sim, th.call) else {
            t.parted
                .push(format!("{:?}: ours has no such call", th.call));
            continue;
        };
        // A table that names the site holds ours' to it: the oil arm
        // compares nothing, and its site is the call's whole answer.
        let site_agrees = th.site.is_none() || th.site == placed;
        if o == th.list && site_agrees {
            t.agree += 1;
            continue;
        }
        if o == th.list {
            t.parted.push(format!(
                "{:?}: the lists agree ({} compares); the site parts, ours {placed:?} theirs {:?}",
                th.call,
                o.len(),
                th.site
            ));
            continue;
        }
        let i = o.iter().zip(&th.list).take_while(|(a, b)| a == b).count();
        let theirs_has = |c: &Compare| th.list.iter().any(|x| (x.0, x.1) == (c.0, c.1));
        let ours_has = |c: &Compare| o.iter().any(|x| (x.0, x.1) == (c.0, c.1));
        let only_theirs: Vec<_> = th.list.iter().filter(|c| !ours_has(c)).collect();
        let only_ours: Vec<_> = o.iter().filter(|c| !theirs_has(c)).collect();
        let ident = sim
            .tables
            .build_types
            .iter()
            .find(|b| b.tree.is_some_and(|x| x as i32 == th.call.t))
            .map(|b| b.ident);
        let name = usize::try_from(th.call.t)
            .ok()
            .and_then(|t| sim.tables.tech_tree.types.get(t))
            .map_or("?", |d| d.name.as_str());
        t.parted.push(format!(
            "{:?} {ident:?} {name} ({}): ours {} theirs {} compares, first parted at {i}: ours {:?} \
             theirs {:?}; theirs alone {:?}; ours alone {:?}",
            th.call,
            th.stop,
            o.len(),
            th.list.len(),
            o.get(i),
            th.list.get(i),
            only_theirs.iter().take(8).collect::<Vec<_>>(),
            only_ours.iter().take(8).collect::<Vec<_>>(),
        ));
    }
    t
}

/// A walk to a packet's frame: the game's own state on it.
pub(super) enum Walk {
    /// A held-out battery's row `k`, played from its recording.
    Row(&'static crate::diff::held_out::Battery, usize),
    /// A held word's or melee's lobby from its long capture's built start,
    /// a melee's script staged (`packets::built_to`, the walk its packets'
    /// own tests hold; item 5011).
    Built {
        name: &'static str,
        long: (&'static str, &'static str),
        staged: Option<fn() -> crate::golden::Script>,
    },
    /// A golden chapter's script walked from its lobby's built start
    /// (`golden::walk_script_built_to`, `packets::hold_chapter`'s walk).
    Chapter {
        golden: &'static str,
        stem: &'static str,
    },
}

impl Walk {
    /// The walk ticked to each of `frames` (ascending), the probe handed
    /// the state on each. `None` on a machine without the install or the
    /// captures; `Some(Some(why))` when the walk's draws part from its
    /// trace before the last frame — its packets' own tests hold it in
    /// lockstep, so that is the lane's stop, never a count.
    fn each(&self, frames: &[i64], probe: &mut dyn FnMut(i64, &Built)) -> Option<Option<String>> {
        match *self {
            Walk::Row(b, k) => {
                let inst = crate::testenv::install()?;
                let (Some(rcx), _) = crate::diff::held_out::tests::paths(b, k) else {
                    return None;
                };
                let rec = crate::recgame::read(&rcx.to_string_lossy()).ok()?;
                let loaded = crate::load::load(&inst).ok()?;
                let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
                let mut stream = crate::input::Stream::pump(&rec);
                for &frame in frames {
                    while built.sim.frame < frame {
                        stream.apply(built.sim.frame as i32, &mut built);
                        built.sim.command().tick();
                    }
                    probe(frame, &built);
                }
                Some(None)
            }
            Walk::Built { name, long, staged } => {
                let parts = super::packets::built_to(name, long, staged, frames, probe)?;
                Some(parts.map(|at| format!("the built start's draws part on {at}")))
            }
            Walk::Chapter { golden, stem } => {
                let parts = crate::diff::golden::walk_script_built_to(golden, stem, frames, probe)?;
                Some(parts.map(|p| {
                    format!(
                        "the built start's draws part on {}: ours {} theirs {} at {}, ours {} theirs {}",
                        p.0, p.1, p.2, p.3, p.4, p.5
                    )
                }))
            }
        }
    }

    fn to(&self, frame: i64) -> Option<Built> {
        let mut out = None;
        self.each(&[frame], &mut |_, b| out = Some(b.clone()))?;
        out
    }
}

/// One packet the instrument reads: its run, logger frame, walk, and the
/// pinned `(calls whose lists agree, calls made)` — as found, a regression
/// gate rather than a target.
pub(super) struct Packet {
    pub run: &'static str,
    pub frame: i64,
    pub walk: Walk,
    pub pinned: (usize, usize),
}

/// A packet's table of theirs, when it is on disk.
fn table(run: &str) -> Option<String> {
    std::fs::read_to_string(dir().join(run).join("theirs.tsv")).ok()
}

/// `RON_CANDIDATES_CALLS=1`: `<run>/calls.tsv`, the calls our state names.
fn write_calls(run: &str, frame: i64, sim: &sim::Sim) {
    let calls = calls(sim);
    let mut out = format!("# {run} frame {frame}\n");
    for c in &calls {
        out.push_str(&format!("{}\t{}\t{}\t{}\n", c.who, c.t, c.near, c.escrow));
    }
    let at = dir().join(run);
    std::fs::create_dir_all(&at).expect("the candidates directory");
    std::fs::write(at.join("calls.tsv"), out).expect("calls.tsv");
    eprintln!("{run}: {} calls written", calls.len());
}

/// One packet's tally on our state, its partings printed: `(agree, made)`.
fn measure(run: &str, frame: i64, sim: &sim::Sim, text: &str) -> (usize, usize) {
    let (logged, theirs) = read_theirs(text).expect("theirs.tsv parses");
    assert_eq!(logged, frame, "{run}: the table's logger frame");
    let t = tally(sim, &theirs);
    for line in &t.parted {
        eprintln!("CANDIDATES {run} {line}");
    }
    eprintln!(
        "CANDIDATES {run}: {} of {} calls agree ({} unfinished in theirs)",
        t.agree, t.made, t.unfinished
    );
    eprintln!("CPIN\t(\"{run}\", {}, {}),", t.agree, t.made);
    (t.agree, t.made)
}

/// Hold one packet: skip without its table (writing the calls when asked),
/// else every call compared and the count held against its pin.
pub(super) fn hold(p: &Packet) {
    let text = table(p.run);
    let want_calls = std::env::var_os("RON_CANDIDATES_CALLS").is_some();
    if text.is_none() && !want_calls {
        eprintln!(
            "skipping {}: no candidates table at {} (RON_CANDIDATES_DIR)",
            p.run,
            dir().join(p.run).display()
        );
        return;
    }
    let Some(built) = p.walk.to(p.frame) else {
        eprintln!("skipping {}: no install or recording", p.run);
        return;
    };
    assert_eq!(built.sim.frame, p.frame, "{}: the walk's frame", p.run);
    if want_calls {
        write_calls(p.run, p.frame, &built.sim);
    }
    let Some(text) = text else { return };
    let got = measure(p.run, p.frame, &built.sim, &text);
    assert_eq!(got, p.pinned, "{}: (calls agreeing, calls made)", p.run);
}

/// One game's packets: its name, its walk and `(run, logger frame)` each.
type Family = (&'static str, Walk, &'static [(&'static str, i64)]);

/// Every held word's packets (`packets::WORD_WALKS`), walked from the
/// built start.
fn words() -> Vec<Family> {
    super::packets::WORD_WALKS
        .iter()
        .map(|&(name, long, packets)| {
            (
                name,
                Walk::Built {
                    name,
                    long,
                    staged: None,
                },
                packets,
            )
        })
        .collect()
}

/// Every chapter's packets (`packets::CHAPTER_WALKS`).
fn chapters() -> Vec<Family> {
    super::packets::CHAPTER_WALKS
        .iter()
        .map(|&(golden, stem, packets)| (stem, Walk::Chapter { golden, stem }, packets))
        .collect()
}

/// Every melee's packets (`packets::MELEE_WALKS`), its script staged.
fn melees() -> Vec<Family> {
    super::packets::MELEE_WALKS
        .iter()
        .map(|&(name, long, script, packets)| {
            (
                name,
                Walk::Built {
                    name,
                    long,
                    staged: Some(script),
                },
                packets,
            )
        })
        .collect()
}

/// **Each packet's count, as found** (item 5011): `(run, calls whose lists
/// agree, calls made)`, a packet of a whole game's walk. A regression gate
/// rather than a target; a packet on disk with no row is red.
///
/// Item 5011: every packet of a word's, a chapter's and a melee's walk, 106
/// rows, 66,950 of 66,951 calls agree. The one parted call was run1166's
/// Oil Platform from `1/2015` (theirs compares (41, 58) at 1334, ours
/// nothing; `docs/RECGAME.md` §22.2). Item 5012: run1166 644 → 645 of 645,
/// the platform's gather arm built (`docs/RECGAME.md` §22.3); all 106 rows
/// whole.
const PINNED: &[(&str, usize, usize)] = &[
    ("ch94p", 258, 258),
    ("ch95pkt", 258, 258),
    ("run1001d", 645, 645),
    ("run1007b", 645, 645),
    ("run1011b", 645, 645),
    ("run1011c", 645, 645),
    ("run1011d", 645, 645),
    ("run1011e", 645, 645),
    ("run1015b", 645, 645),
    ("run1155c", 516, 516),
    ("run1161", 258, 258),
    ("run1164", 645, 645),
    ("run1165", 645, 645),
    ("run1166", 645, 645),
    ("run1169", 516, 516),
    ("run1185", 516, 516),
    ("run1186b", 387, 387),
    ("run1217", 1161, 1161),
    ("run1220b", 516, 516),
    ("run1221", 774, 774),
    ("run1224b", 1161, 1161),
    ("run1235b", 645, 645),
    ("run1236", 903, 903),
    ("run1237", 516, 516),
    ("run1238c", 903, 903),
    ("run1247", 774, 774),
    ("run1254c", 516, 516),
    ("run1263", 1032, 1032),
    ("run1264b", 774, 774),
    ("run1266c", 1161, 1161),
    ("run1268", 645, 645),
    ("run1293", 516, 516),
    ("run1294", 516, 516),
    ("run1296", 516, 516),
    ("run1304", 645, 645),
    ("run1305b", 645, 645),
    ("run1320b", 903, 903),
    ("run1323b", 516, 516),
    ("run1324c", 516, 516),
    ("run1325c", 903, 903),
    ("run1326", 645, 645),
    ("run1327", 1161, 1161),
    ("run1332a", 645, 645),
    ("run1351", 645, 645),
    ("run1351c", 645, 645),
    ("run1355", 516, 516),
    ("run1357", 645, 645),
    ("run1359", 903, 903),
    ("run1359b", 903, 903),
    ("run1359c", 903, 903),
    ("run1361", 645, 645),
    ("run1381", 516, 516),
    ("run1382", 516, 516),
    ("run1383", 258, 258),
    ("run1385p", 516, 516),
    ("run1391", 645, 645),
    ("run1416", 645, 645),
    ("run1417", 774, 774),
    ("run1419b", 516, 516),
    ("run1420", 774, 774),
    ("run1424", 516, 516),
    ("run1426b", 516, 516),
    ("run1437", 645, 645),
    ("run1438", 387, 387),
    ("run1440", 387, 387),
    ("run1441", 645, 645),
    ("run1451", 387, 387),
    ("run1457", 387, 387),
    ("run1459", 387, 387),
    ("run1460", 387, 387),
    ("run1469", 387, 387),
    ("run1469b", 387, 387),
    ("run1472", 387, 387),
    ("run1484", 387, 387),
    ("run1487", 645, 645),
    ("run1496", 645, 645),
    ("run1559b", 645, 645),
    ("run1564", 645, 645),
    ("run1570", 645, 645),
    ("run785", 774, 774),
    ("run789", 903, 903),
    ("run795", 903, 903),
    ("run810", 1161, 1161),
    ("run823", 1161, 1161),
    ("run825", 1161, 1161),
    ("run839", 258, 258),
    ("run842", 387, 387),
    ("run842b", 387, 387),
    ("run854", 774, 774),
    ("run865", 1161, 1161),
    ("run870", 258, 258),
    ("run882b", 1161, 1161),
    ("run883b", 1161, 1161),
    ("run893b", 387, 387),
    ("run912e", 516, 516),
    ("run938b", 258, 258),
    ("run943c", 516, 516),
    ("run946", 516, 516),
    ("run954b", 516, 516),
    ("run958b", 258, 258),
    ("run959", 387, 387),
    ("run973g", 645, 645),
    ("run984b", 387, 387),
    ("run984c", 387, 387),
    ("run985b", 774, 774),
    ("run991d", 645, 645),
];

/// **The count over every packet a whole game holds** (item 5011):
/// `(calls whose lists agree, calls made)`, [`PINNED`] and run1967's row.
/// Item 5012: 67,853 → 67,854 of 67,854, run1166's Oil Platform.
const TOTAL: (usize, usize) = (67_854, 67_854);

/// **Every held packet is pinned, once, and the total is theirs**: the
/// rows are exactly the word, chapter and melee packets the packet tests
/// hold, and with run1967's (903, 903) they sum to [`TOTAL`].
#[test]
fn every_held_packet_s_candidates_are_pinned() {
    let mut held: Vec<&str> = super::packets::WORD_WALKS
        .iter()
        .flat_map(|w| w.2.iter().map(|p| p.0))
        .chain(
            super::packets::CHAPTER_WALKS
                .iter()
                .flat_map(|c| c.2.iter().map(|p| p.0)),
        )
        .chain(
            super::packets::MELEE_WALKS
                .iter()
                .flat_map(|m| m.3.iter().map(|p| p.0)),
        )
        .collect();
    held.sort_unstable();
    let mut pinned: Vec<&str> = PINNED.iter().map(|p| p.0).collect();
    pinned.sort_unstable();
    assert_eq!(pinned, held, "the pinned packets are the held ones");
    let sum = PINNED
        .iter()
        .fold((903, 903), |(a, m), p| (a + p.1, m + p.2));
    assert_eq!(sum, TOTAL, "the candidates over every packet");
}

/// Hold every packet of `families` against [`PINNED`], one walk a game.
/// `RON_CANDIDATES_CALLS=1` writes each packet's calls; `RON_CANDIDATES_PRINT`
/// prints the counts (`CPIN` lines) and asserts none. A game whose walk
/// parts from its trace before its last packet is red whatever is printed.
fn sweep(families: &[Family]) {
    let want_calls = std::env::var_os("RON_CANDIDATES_CALLS").is_some();
    let print = std::env::var_os("RON_CANDIDATES_PRINT").is_some();
    let mut wrong: Vec<String> = Vec::new();
    let mut parted: Vec<String> = Vec::new();
    for (name, walk, packets) in families {
        let tables: Vec<Option<String>> = packets.iter().map(|p| table(p.0)).collect();
        if !want_calls && tables.iter().all(Option::is_none) {
            eprintln!("skipping {name}: no candidates table (RON_CANDIDATES_DIR)");
            continue;
        }
        let frames: Vec<i64> = packets.iter().map(|p| p.1).collect();
        let mut at = 0;
        let mut here: Vec<String> = Vec::new();
        let walked = walk.each(&frames, &mut |f, built| {
            let (run, frame) = packets[at];
            assert_eq!(
                (f, built.sim.frame),
                (frame, frame),
                "{run}: the walk's frame"
            );
            if want_calls {
                write_calls(run, frame, &built.sim);
            }
            if let Some(text) = &tables[at] {
                let got = measure(run, frame, &built.sim, text);
                match PINNED.iter().find(|p| p.0 == run) {
                    Some(p) if (p.1, p.2) == got => {}
                    Some(p) => here.push(format!("{run}: {got:?}, pinned {:?}", (p.1, p.2))),
                    None => here.push(format!("{run}: {got:?}, no pinned row")),
                }
            }
            at += 1;
        });
        match walked {
            None => eprintln!("skipping {name}: no install or captures"),
            Some(Some(why)) => parted.push(format!("{name}: {why}")),
            Some(None) => wrong.extend(here),
        }
    }
    assert!(
        parted.is_empty(),
        "a walk parts from its trace: {parted:#?}"
    );
    if !print {
        assert!(wrong.is_empty(), "the candidates' counts: {wrong:#?}");
    }
}

/// The held words, split eight ways so the gate's threads share them.
fn word_shard(k: usize) {
    let all = words();
    let mine: Vec<Family> = all
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % 8 == k)
        .map(|(_, f)| f)
        .collect();
    sweep(&mine);
}

#[test]
fn word_packets_0() {
    word_shard(0);
}
#[test]
fn word_packets_1() {
    word_shard(1);
}
#[test]
fn word_packets_2() {
    word_shard(2);
}
#[test]
fn word_packets_3() {
    word_shard(3);
}
#[test]
fn word_packets_4() {
    word_shard(4);
}
#[test]
fn word_packets_5() {
    word_shard(5);
}
#[test]
fn word_packets_6() {
    word_shard(6);
}
#[test]
fn word_packets_7() {
    word_shard(7);
}

#[test]
fn chapter_packets() {
    sweep(&chapters());
}

#[test]
fn melee_packets() {
    sweep(&melees());
}

#[test]
fn a_parted_list_is_counted_parted() {
    let text = "# frame 5 x\ncall\t2\t439\t2000\t0\t0\treturned\ncmp\t1\t2\t300\n";
    let (frame, theirs) = read_theirs(text).expect("parses");
    assert_eq!(frame, 5);
    assert_eq!(theirs.len(), 1);
    assert_eq!(theirs[0].list, vec![(1, 2, 300)]);
    assert_eq!(theirs[0].call.near, 2000);
}

/// **The tenth's row 136 on run1967's packet** (item 5008's first act,
/// parked 4999a): who=2's Tower call scores (11, 34) in theirs and not in
/// ours. 889 → 896 (item 5010, `docs/RECGAME.md` §22.1): the Red Fort's
/// seven calls agree once the city-radius halving reads the cell's centre
/// tile; the seven left are `t` 418's, unfinished in theirs. 896 → 903
/// (item 5011, `docs/RECGAME.md` §22.2): `t` 418's seven lists agree once
/// the tool reads the thread's TEB (`calc_gather`'s static guard read
/// `fs:[0x2c]` as 0, parked 5008a).
#[test]
fn row_136_s_candidates_on_run1967() {
    hold(&Packet {
        run: "run1967",
        frame: 22560,
        walk: Walk::Row(&crate::diff::held_out::TENTH, 6),
        pinned: (903, 903),
    });
}

/// **Parked 4999a, read** (item 5008): who=2's Tower call from `2/2000`
/// scores (11, 34) at 16255 on both sides on the tick's input, and the
/// head's Stable (`t` 428), placed first on 22560, keeps (11, 34) as its
/// last best on both. Ours' Tower call **after** ours' Stable call has no
/// (11, 34): item 4999 put ours' mid-tick list beside theirs' on the
/// packet, so the cell was the order inside the tick, not a rule.
#[test]
fn parked_4999a_is_the_stable_placed_first() {
    let path = dir().join("run1967").join("theirs.tsv");
    let Some(text) = std::fs::read_to_string(&path).ok() else {
        eprintln!("skipping: no candidates table at {}", path.display());
        return;
    };
    let (_, theirs) = read_theirs(&text).expect("theirs.tsv parses");
    let Some(built) = Walk::Row(&crate::diff::held_out::TENTH, 6).to(22560) else {
        eprintln!("skipping: no install or recording");
        return;
    };
    let call = |t| Call {
        who: 2,
        t,
        near: 2000,
        escrow: 0,
    };
    let list = |t| {
        &theirs
            .iter()
            .find(|c| c.call == call(t))
            .expect("the call in theirs")
            .list
    };
    let last_best = |l: &[Compare]| {
        let mut best = (0, 0, i32::MIN);
        for &c in l {
            if c.2 >= best.2 {
                best = c;
            }
        }
        best
    };
    let (stable, tower) = (428, 439);
    assert_eq!(last_best(list(stable)), (11, 34, 4255), "theirs' Stable");
    assert_eq!(
        ours(&built.sim, call(stable)).as_deref(),
        Some(&list(stable)[..])
    );
    assert!(list(tower).contains(&(11, 34, 16255)), "theirs' Tower");
    assert_eq!(
        ours(&built.sim, call(tower)).as_deref(),
        Some(&list(tower)[..])
    );
    // Ours, in the tick's order: the Stable placed, then the Tower.
    let mut s = built.sim.clone();
    let rec = |t: i32| {
        s.tables
            .build_types
            .iter()
            .position(|b| b.tree.is_some_and(|x| x as i32 == t))
            .expect("the type")
    };
    let (rs, rt) = (rec(stable), rec(tower));
    let near = (0..s.buildings.len())
        .find(|&h| s.buildings[h].owner == 2 && s.buildings[h].index == 2000)
        .expect("2/2000");
    let city = s
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.building == near);
    assert!(
        s.produce_building(2, rs, near, city, false),
        "the Stable placed"
    );
    sim::ai::ai_place::compares::start();
    s.produce_building(2, rt, near, city, false);
    let after = sim::ai::ai_place::compares::take().expect("armed");
    assert!(
        !after.iter().any(|c| (c.0, c.1) == (11, 34)),
        "ours' Tower after the Stable scores no (11, 34)"
    );
    assert_ne!(&after[..], &list(tower)[..], "the mid-tick list parts");
}

/// **run1166's Oil Platform, the gather arm** (item 5012, `docs/RECGAME.md`
/// §22.3): who 1's `produce_building(422, 1/2015, 0)` on the Russian Modern
/// word's packet (logger frame 3920). Theirs (`candidates.py`, re-run with
/// the site hook) makes one compare, (41, 58) at 1334 —
/// `(333 · 2² + 2) · 1`: the cell is more than four from the anchor, oil's
/// neighbourhood amount is 2 and `econ[OIL] & 8` puts it in `plenty` — and
/// places the platform at `(422, 31872, 44928)`, that cell padded. Ours
/// made no compare until the arm read `World::gather_at`.
#[test]
fn run1166_s_oil_platform_is_scored_by_its_oil() {
    let walk = Walk::Built {
        name: crate::diff::russian_modern_pair::RUSSIAN_MODERN.name,
        long: crate::diff::russian_modern_pair::RUSSIAN_MODERN.long,
        staged: None,
    };
    let Some(built) = walk.to(3920) else {
        eprintln!("skipping: no install or captures");
        return;
    };
    let call = Call {
        who: 1,
        t: 422,
        near: 2015,
        escrow: 0,
    };
    let got = ours_placed(&built.sim, call).expect("the call is ours to make");
    assert_eq!(
        got,
        (vec![(41, 58, 1334)], Some((422, 31872, 44928))),
        "who 1's Oil Platform from 1/2015: the compares and the site"
    );
}
