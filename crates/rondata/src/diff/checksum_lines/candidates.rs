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
}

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
    sim::ai::ai_place::compares::start();
    s.produce_building(call.who, rec, near, city, call.escrow != 0);
    sim::ai::ai_place::compares::take()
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
            }),
            Some(&"cmp") => out.last_mut()?.list.push((n(1)?, n(2)?, n(3)?)),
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
    pub parted: Vec<String>,
}

/// Each of theirs' calls made on ours, the lists compared entry for entry.
pub(super) fn tally(sim: &sim::Sim, theirs: &[TheirCall]) -> Tally {
    let mut t = Tally::default();
    for th in theirs {
        t.made += 1;
        let Some(o) = ours(sim, th.call) else {
            t.parted.push(format!("{:?}: ours has no such call", th.call));
            continue;
        };
        if o == th.list {
            t.agree += 1;
            continue;
        }
        let i = o.iter().zip(&th.list).take_while(|(a, b)| a == b).count();
        let theirs_has = |c: &Compare| th.list.iter().any(|x| (x.0, x.1) == (c.0, c.1));
        let ours_has = |c: &Compare| o.iter().any(|x| (x.0, x.1) == (c.0, c.1));
        let only_theirs: Vec<_> = th.list.iter().filter(|c| !ours_has(c)).collect();
        let only_ours: Vec<_> = o.iter().filter(|c| !theirs_has(c)).collect();
        t.parted.push(format!(
            "{:?} ({}): ours {} theirs {} compares, first parted at {i}: ours {:?} theirs {:?}; \
             theirs alone {:?}; ours alone {:?}",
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
}

impl Walk {
    fn to(&self, frame: i64) -> Option<Built> {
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
                while built.sim.frame < frame {
                    stream.apply(built.sim.frame as i32, &mut built);
                    built.sim.command().tick();
                }
                Some(built)
            }
        }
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

/// Hold one packet: skip without its table (writing the calls when asked),
/// else every call compared and the count held against its pin.
pub(super) fn hold(p: &Packet) {
    let path = dir().join(p.run).join("theirs.tsv");
    let text = std::fs::read_to_string(&path).ok();
    let want_calls = std::env::var_os("RON_CANDIDATES_CALLS").is_some();
    if text.is_none() && !want_calls {
        eprintln!(
            "skipping {}: no candidates table at {} (RON_CANDIDATES_DIR)",
            p.run,
            path.display()
        );
        return;
    }
    let Some(built) = p.walk.to(p.frame) else {
        eprintln!("skipping {}: no install or recording", p.run);
        return;
    };
    assert_eq!(built.sim.frame, p.frame, "{}: the walk's frame", p.run);
    if want_calls {
        let calls = calls(&built.sim);
        let mut out = format!("# {} frame {}\n", p.run, p.frame);
        for c in &calls {
            out.push_str(&format!("{}\t{}\t{}\t{}\n", c.who, c.t, c.near, c.escrow));
        }
        let at = dir().join(p.run);
        std::fs::create_dir_all(&at).expect("the candidates directory");
        std::fs::write(at.join("calls.tsv"), out).expect("calls.tsv");
        eprintln!("{}: {} calls written", p.run, calls.len());
    }
    let Some(text) = text else { return };
    let (frame, theirs) = read_theirs(&text).expect("theirs.tsv parses");
    assert_eq!(frame, p.frame, "{}: the table's logger frame", p.run);
    let t = tally(&built.sim, &theirs);
    for line in &t.parted {
        eprintln!("CANDIDATES {} {line}", p.run);
    }
    eprintln!(
        "CANDIDATES {}: {} of {} calls agree",
        p.run, t.agree, t.made
    );
    assert_eq!(
        (t.agree, t.made),
        p.pinned,
        "{}: (calls agreeing, calls made)",
        p.run
    );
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
/// ours.
#[test]
fn row_136_s_candidates_on_run1967() {
    hold(&Packet {
        run: "run1967",
        frame: 22560,
        walk: Walk::Row(&crate::diff::held_out::TENTH, 6),
        pinned: (0, 0),
    });
}
