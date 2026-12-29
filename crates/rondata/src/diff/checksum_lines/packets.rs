//! **Step P: the twelve state lines on every packet on disk** (item 4188,
//! `docs/CHECKSUM.md` §23; `docs/DECISIONS.md` entry 129 §5). Each
//! `frame-snapshot.bin` under `~/ron-golden` is the original's memory at
//! one frame boundary of a captured game. The instrument's stream of each
//! (`tools/recomp/checksum.py --stream`, kept outside git under
//! `RON_PACKETS_DIR`) is held range by range against our walk's twelve
//! lines on the same frame of the same game: the word's game ticked to the
//! packet's logger frame. Since item 4205 (§23.7) a word's game stands up
//! from its lobby's **built start** ([`super::super::third::stand_up_built`],
//! `docs/START.md` §7) where the draws hold lockstep from it to every
//! packet, and from the dump's seat ([`super::super::third::stand_up_from`],
//! the state the word's own floor walks from) where they do not
//! ([`SEATED_WORDS`]).

mod building_slots;
pub(in crate::diff) mod city_names;

use super::*;
use crate::diff::third::stand_up_from;

/// The twelve state lines, in `CheckSums::check_all@00936560`'s order.
pub(in crate::diff) const STATE_LINES: [&str; 12] = [
    "units", "builds", "walls", "ammo", "deaths", "groups", "guys", "leaders", "cities", "items",
    "goods", "world",
];

/// The directory the instrument's streams of the packets are kept in, one
/// `<run>/stream.tsv` and `<run>/values.tsv` a packet.
fn packets_dir() -> String {
    std::env::var("RON_PACKETS_DIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{home}/ron-data/lab-experiments/2026-11-12-item-4188")
    })
}

/// The instrument's twelve state lines of one packet, and the logger frame
/// its values file names. `None` on a machine without them.
fn packet_stream(run: &str) -> Option<(i64, std::collections::BTreeMap<String, StreamRows>)> {
    packet_stream_in(&packets_dir(), run)
}

/// [`packet_stream`] from another directory of `<run>/values.tsv` and
/// `<run>/stream.tsv` (item 4214's minted packets).
pub(in crate::diff) fn packet_stream_in(
    dir: &str,
    run: &str,
) -> Option<(i64, std::collections::BTreeMap<String, StreamRows>)> {
    let values = std::fs::read_to_string(format!("{dir}/{run}/values.tsv")).ok()?;
    let frame = values
        .lines()
        .next()?
        .strip_prefix("# packet logger frame ")?
        .split(',')
        .next()?
        .trim()
        .parse()
        .ok()?;
    let text = std::fs::read_to_string(format!("{dir}/{run}/stream.tsv")).ok()?;
    Some((frame, stream_lines(&text, |l| STATE_LINES.contains(&l))))
}

/// One line's outcome on one packet: the stream's ranges, ours, the ranges
/// that part, and the first differing byte in walk order.
#[derive(Clone, Debug)]
pub(in crate::diff) struct LineOutcome {
    pub theirs: usize,
    pub ours: usize,
    pub parted: usize,
    pub first: Option<FirstDifference>,
    /// The parted ranges by field, most first (ties by name): the lister's
    /// `FIELDS` row (item 4885, `tools/packet_leaves.py`).
    pub fields: Vec<(String, usize)>,
}

impl LineOutcome {
    /// A line with a range on either side is counted (`docs/DECISIONS.md`
    /// entry 120 §2); it agrees when no range parts.
    pub fn counted(&self) -> bool {
        self.theirs > 0 || self.ours > 0
    }
    pub fn agrees(&self) -> bool {
        self.counted() && self.parted == 0
    }
}

/// The data layer the builds line reads its pieces from, read once a walk.
pub(in crate::diff) struct Pieces {
    look: crate::artdata::BuildLook,
    tribes: Vec<crate::TribeDef>,
}

impl Pieces {
    pub fn read() -> Option<Pieces> {
        let inst = crate::testenv::install()?;
        let loaded = crate::load::load(&inst).unwrap();
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        Some(Pieces { look, tribes })
    }
}

/// Our walk's twelve lines, in [`STATE_LINES`]' order. Unavailable record shapes contribute
/// no ranges, so every opposing range counts as differing.
pub(in crate::diff) fn our_lines(sim: &sim::Sim, pieces: &Pieces) -> Vec<Line> {
    crate::checksum::state::ranges(sim, &pieces.look, &pieces.tribes)
        .map(Option::unwrap_or_default)
        .into()
}

pub(in crate::diff) fn our_line_at(sim: &sim::Sim, pieces: &Pieces, index: usize) -> Line {
    crate::checksum::state::line_at(sim, &pieces.look, &pieces.tribes, index).unwrap_or_default()
}

/// The builds line's Adler-32 without materialising ranges.
pub(in crate::diff) fn our_builds_adler(sim: &sim::Sim, pieces: &Pieces) -> u32 {
    let bp = crate::checksum::state::build_pieces_vec(sim, &pieces.look, &pieces.tribes);
    sim.checksum_builds_adler(&|b| bp.get(b).copied().filter(|&v| v != i32::MIN).unwrap_or(-1))
}

/// Keep the first pair of byte strings for field decoders used by recorded-frame tests.
#[derive(Clone, Debug)]
pub(in crate::diff) struct FirstDifference {
    pub index: usize,
    pub record: i16,
    pub field: String,
    pub offset: usize,
    pub ours: Option<Vec<u8>>,
    pub theirs: Option<Vec<u8>>,
}

impl FirstDifference {
    fn at(line: &Line, stream: &StreamRows, index: usize) -> Self {
        let o = line.ranges.get(index);
        let t = stream.get(index);
        let offset = match (o, t) {
            (Some(a), Some(b)) => a
                .bytes
                .iter()
                .zip(&b.2)
                .position(|(x, y)| x != y)
                .unwrap_or_else(|| a.bytes.len().min(b.2.len())),
            _ => 0,
        };
        let field = o
            .map(|r| r.field)
            .unwrap_or_else(|| t.expect("a differing range exists on one side").0.as_str());
        Self {
            index,
            record: o.map_or(-1, |r| r.record),
            field: field.to_owned(),
            offset,
            ours: o.map(|r| r.bytes.clone()),
            theirs: t.map(|r| r.2.clone()),
        }
    }
}

impl std::fmt::Display for FirstDifference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = |range: Option<&[u8]>| match range {
            None => "absent".to_owned(),
            Some(bytes) => bytes
                .get(self.offset)
                .map_or_else(|| "end".to_owned(), |x| format!("{x:02x}")),
        };
        write!(
            f,
            "range {} record {} {} byte {}: ours {} theirs {}",
            self.index,
            self.record,
            self.field,
            self.offset,
            value(self.ours.as_deref()),
            value(self.theirs.as_deref())
        )
    }
}

/// The twelve lines held range by range against a packet's stream.
pub(in crate::diff) fn compare(
    ours: &[Line],
    theirs: &std::collections::BTreeMap<String, StreamRows>,
) -> Vec<LineOutcome> {
    let empty = StreamRows::new();
    STATE_LINES
        .iter()
        .zip(ours)
        .map(|(name, o)| {
            let t = theirs.get(*name).unwrap_or(&empty);
            let parted: Vec<usize> = differing_ranges(o, t).collect();
            let first = parted.first().map(|&i| FirstDifference::at(o, t, i));
            let mut fields = std::collections::BTreeMap::<String, usize>::new();
            for &i in &parted {
                let field = o.ranges.get(i).map_or_else(
                    || t.get(i).map_or("-".to_owned(), |r| r.0.clone()),
                    |r| r.field.to_owned(),
                );
                *fields.entry(field).or_default() += 1;
            }
            let mut fields: Vec<(String, usize)> = fields.into_iter().collect();
            fields.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            LineOutcome {
                theirs: t.len(),
                ours: o.ranges.len(),
                parted: parted.len(),
                first,
                fields,
            }
        })
        .collect()
}

#[test]
fn packet_first_difference_distinguishes_bytes_ends_and_absent_ranges() {
    let common = vec![0x24; 80];
    let mut late = common.clone();
    late[71] = 0x52;
    for (ours, theirs, expected, count) in [
        (
            vec![common.clone(), vec![]],
            vec![late, vec![1]],
            "range 0 record 12 field byte 71: ours 24 theirs 52",
            2,
        ),
        (
            vec![vec![1]],
            vec![vec![1, 2]],
            "range 0 record 12 field byte 1: ours end theirs 02",
            1,
        ),
        (
            vec![vec![1, 2]],
            vec![vec![1]],
            "range 0 record 12 field byte 1: ours 02 theirs end",
            1,
        ),
        (
            vec![common.clone()],
            vec![common.clone(), vec![]],
            "range 1 record -1 original byte 0: ours absent theirs end",
            1,
        ),
        (
            vec![common.clone(), vec![]],
            vec![common.clone()],
            "range 1 record 12 field byte 0: ours end theirs absent",
            1,
        ),
        (vec![common.clone()], vec![common], "", 0),
    ] {
        let line = Line {
            name: "units",
            ranges: ours
                .into_iter()
                .map(|bytes| sim::checksum::Range {
                    record: 12,
                    field: "field",
                    bytes,
                })
                .collect(),
        };
        let stream: StreamRows = theirs
            .into_iter()
            .map(|bytes| ("original".into(), String::new(), bytes))
            .collect();
        let detailed = parting(&line, &stream);
        let original = std::collections::BTreeMap::from([("units".into(), stream)]);
        let result = compare(&[line], &original);
        assert_eq!((detailed.len(), result[0].parted), (count, count));
        assert_eq!(
            result[0].first.as_ref().map(ToString::to_string).as_deref(),
            (count > 0).then_some(expected)
        );
    }
}

/// One game our walk holds: a word on the scoreboard — its name, its start
/// sibling, its long capture and the length its word is pinned whole to.
pub(super) struct Game {
    pub name: &'static str,
    pub start: &'static str,
    pub long: (&'static str, &'static str),
    pub length: i64,
}

/// A packet's pinned outcome: `(run, logger frame, each line's (the stream's
/// ranges, ours, ranges parted) in [`STATE_LINES`]' order)`, pinned as found
/// first — a regression gate, not a target.
pub(super) type Pinned = (&'static str, i64, [(usize, usize, usize); 12]);

/// One packet walked: its run, frame, the twelve outcomes and the leaders
/// line's leaf rows.
pub(super) struct Walked {
    pub run: &'static str,
    pub frame: i64,
    pub lines: Vec<LineOutcome>,
    pub leaves: Vec<LeafRow>,
    /// Each live city's name, theirs against ours ([`city_names`], item
    /// 4416); `None` on a packet with no names file.
    pub names: Option<Vec<city_names::NameRow>>,
}

/// Walk `game` from its frame zero to each of `packets`' frames (ascending)
/// and hold the twelve lines there against the packet's stream. `None`,
/// saying why, on a machine without the captures, the install or a stream.
pub(super) fn walk_packets(game: &Game, packets: &[(&'static str, i64)]) -> Option<Vec<Walked>> {
    walk_packets_with(game.name, game.length, packets, &mut |frames, probe| {
        let (built, _) = stand_up_from(game.start, game.long)?;
        // Each run-up compares nothing: in a group's process it rides the
        // game's trunk (`harness::trunk`, item 4220).
        let mut rider = crate::diff::harness::trunk::Rider::new(built);
        for &f in frames {
            assert!(rider.state().sim.frame <= f, "the packets ascend");
            rider.advance(f);
            probe(f, rider.state());
        }
        Some(())
    })
}

/// A walk that hands its probe the state on each of the frames asked for.
type Walker<'a> = dyn FnMut(&[i64], &mut dyn FnMut(i64, &crate::diff::Built)) -> Option<()> + 'a;

/// [`walk_packets`] on any walk: `walk` stands its game up and hands the
/// probe the state on each packet's frame, ascending.
pub(super) fn walk_packets_with(
    name: &str,
    length: i64,
    packets: &[(&'static str, i64)],
    walk: &mut Walker<'_>,
) -> Option<Vec<Walked>> {
    let mut streams = Vec::new();
    for &(run, frame) in packets {
        let Some((logged, s)) = packet_stream(run) else {
            eprintln!(
                "skipping {name}: no instrument stream for {run} ({}/{run}, RON_PACKETS_DIR)",
                packets_dir()
            );
            return None;
        };
        assert_eq!(logged, frame, "{run}: the packet's logger frame");
        assert!(
            frame <= length,
            "{run}: frame {frame} past {name}'s pinned length {length}"
        );
        let names = city_names::packet_names(run).map(|(at, rows)| {
            assert_eq!(at, frame, "{run}: names.tsv's logger frame");
            rows
        });
        streams.push((run, frame, s, names));
    }
    let pieces = Pieces::read()?;
    let frames: Vec<i64> = streams.iter().map(|s| s.1).collect();
    let mut out = Vec::new();
    let mut at = 0;
    walk(&frames, &mut |f, built| {
        let (run, frame, theirs, names) = &streams[at];
        assert_eq!(
            (f, built.sim.frame),
            (*frame, *frame),
            "{run}: the walk's frame"
        );
        at += 1;
        let ours = our_lines(&built.sim, &pieces);
        let world = ours.iter().find(|l| l.name == "world").expect("world line");
        let detailed = built.sim.world_image();
        assert_eq!(
            world.ranges.len(),
            detailed.len(),
            "{run} world range count"
        );
        for (i, (range, fields)) in world.ranges.iter().zip(detailed).enumerate() {
            assert_eq!(
                (range.record, range.field),
                (fields.record, fields.field),
                "{run} world range {i}"
            );
            assert!(
                range.bytes == fields.bytes(),
                "{run} world range {i} {}",
                range.field
            );
        }
        let lines = compare(&ours, theirs);
        let empty = StreamRows::new();
        // `RON_PACKETS_RANGES=<run>`: every parted range of that packet,
        // `RANGE <run> <line> <index> <record> <field> <ours> <theirs>` in
        // hex (item 4885, the lister's detail).
        if std::env::var("RON_PACKETS_RANGES").is_ok_and(|r| r == *run) {
            for (n, o) in STATE_LINES.iter().zip(&ours) {
                let t = theirs.get(*n).unwrap_or(&empty);
                for (i, rec, field, a, b) in super::parting(o, t) {
                    eprintln!("RANGE\t{run}\t{n}\t{i}\t{rec}\t{field}\t{a}\t{b}");
                }
            }
        }
        let leaves = leader_leaf_rows(&built.sim, theirs.get("leaders").unwrap_or(&empty));
        let names = names
            .as_deref()
            .map(|rows| city_names::name_rows(&built.sim, rows));
        out.push(Walked {
            run,
            frame: *frame,
            lines,
            leaves,
            names,
        });
    })?;
    Some(out)
}

/// One chapter's packets held: `golden` the chapter's capture under
/// `RON_GOLDEN_DIR`, `stem` its script, `length` the frame its word is
/// closed to. **Walked from the lobby's built start** with the script
/// staged (item 4891, `docs/CHECKSUM.md` §23.16;
/// [`crate::diff::golden::walk_script_built_to`]), the draw count held
/// against the golden trace to the last packet; a chapter whose built
/// start parts before its packets is a [`SEATED_CHAPTERS`] row, walked
/// from the dump's seat, and its parting is asserted where the row names
/// it, so the row leaves when the parting does.
pub(super) fn hold_chapter(golden: &str, stem: &str, length: i64, packets: &[(&'static str, i64)]) {
    if let Some((_, at, site)) = SEATED_CHAPTERS.iter().find(|(n, ..)| *n == stem) {
        let Some(parts) =
            crate::diff::golden::walk_script_built_to(golden, stem, &[*at + 1], &mut |_, _| {})
        else {
            return;
        };
        let parts = parts.map(|p| (p.0, p.5));
        assert_eq!(
            parts,
            Some((*at, site.to_string())),
            "{stem}: a seated chapter's built start parts where SEATED_CHAPTERS names it \
             (None: it holds, and the row leaves)"
        );
        eprintln!("{stem}: dump-seated (the built start parts on {at}, theirs {site})");
        let Some(walked) = walk_packets_with(stem, length, packets, &mut |frames, probe| {
            crate::diff::golden::walk_script_to(golden, stem, frames, probe)
        }) else {
            return;
        };
        check(stem, &walked);
        return;
    }
    let mut parts = None;
    let Some(walked) = walk_packets_with(stem, length, packets, &mut |frames, probe| {
        parts = crate::diff::golden::walk_script_built_to(golden, stem, frames, probe)?;
        Some(())
    }) else {
        return;
    };
    assert_eq!(
        parts, None,
        "{stem}: the built start's draws part from the golden trace before the last packet \
         (a chapter that does not hold lockstep from the built start is named in SEATED_CHAPTERS)"
    );
    check(stem, &walked);
}

/// **The chapters whose packets stay dump-seated** (item 4891,
/// `docs/CHECKSUM.md` §23.16): walked from the lobby's built start their
/// draw count parts from the golden trace before their first packet.
/// `(the script, the frame it parts, theirs' site at the first parted
/// draw)`. **None is left since item 4897**: chapter 65's row (620, ours 9
/// draws theirs 13, theirs `Unit::find_attack_pos+0xea9 <
/// Group::action_attack+0x41a`) was the walk reading the frame before its
/// `@attack`'s pump had folded the order's draws in
/// ([`crate::diff::golden::walk_script_built_to`]).
pub(super) const SEATED_CHAPTERS: &[(&str, i64, &str)] = &[];

/// The twelve outcomes as a pin's array.
fn pin_of(lines: &[LineOutcome]) -> [(usize, usize, usize); 12] {
    let mut a = [(0, 0, 0); 12];
    for (slot, l) in a.iter_mut().zip(lines) {
        *slot = (l.theirs, l.ours, l.parted);
    }
    a
}

/// Hold one game's walked packets against [`PINNED`] and
/// [`PACKET_LEAF_PARTINGS`]: each line's ranges and partings, and every leaf
/// of the leaders line that parts outside [`LEADERS_HELD_OUT`].
/// `RON_PACKETS_PRINT` prints the pins and every leaf row, asserts none,
/// and prints a `MOVED` line for each pin the walk moved.
pub(super) fn hold(game: &Game, packets: &[(&'static str, i64)]) {
    if std::env::var_os("RON_PACKETS_BUILT").is_some() {
        let Some((walked, parts)) = walk_packets_built(game, packets) else {
            return;
        };
        for w in &walked {
            let agree = w.lines.iter().filter(|l| l.agrees()).count();
            let counted = w.lines.iter().filter(|l| l.counted()).count();
            let pinned = PINNED.iter().find(|p| p.0 == w.run).map(|p| {
                let c = p.2.iter().filter(|l| l.0 > 0 || l.1 > 0).count();
                let a =
                    p.2.iter()
                        .filter(|l| (l.0 > 0 || l.1 > 0) && l.2 == 0)
                        .count();
                (a, c)
            });
            let held: std::collections::BTreeSet<&str> =
                LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
            eprintln!(
                "BUILT\t{}\t{}\t{}\tlockstep parts {:?}\tbuilt {agree} of {counted}\tseated {:?}\tpin {:?}\textra {}",
                game.name,
                w.run,
                w.frame,
                parts,
                pinned,
                pin_of(&w.lines),
                extra_leaves(w, &held)
            );
        }
        return;
    }
    if let Some((_, why)) = SEATED_WORDS.iter().find(|(n, _)| *n == game.name) {
        eprintln!("{}: dump-seated ({why})", game.name);
        let Some(walked) = walk_packets(game, packets) else {
            return;
        };
        check(game.name, &walked);
        return;
    }
    let Some((walked, parts)) = walk_packets_built(game, packets) else {
        return;
    };
    assert_eq!(
        parts, None,
        "{}: the built start's draws part from the long trace before the last packet \
         (a word that does not hold lockstep from the built start is named in SEATED_WORDS)",
        game.name
    );
    check(game.name, &walked);
}

/// **The words whose packets stay dump-seated** (item 4205,
/// `docs/CHECKSUM.md` §23.7): walked from the lobby's built start their
/// draw stream parts from the long trace before their first packet, so
/// the lines would be read off a walk out of step. `(the word, why)`, the
/// why the journal's parked finding. **None is left since item 4210**:
/// every word walks from the built start ([`walk_packets_built`]) and
/// holds the draws to every packet's frame. The 24 East Indies words of
/// **4205a** left at item 4208: their whales had no piece, so each kept an
/// idle variant its packet lacks and wrapped on frame 2 (`Sim::gaia_piece`,
/// `docs/START.md` §6). The five Great Lakes Modern and Information words
/// of **4205b** left at item 4210. They parted on frame 0
/// (`Unit::think_scout+0x64c` against `+0x436`) because a starting
/// citizen's step off its building lit no disc (`Sim::come_out_own_point`,
/// `docs/START.md` §7.2): run1429's four `seen2` cells, fog (101, 49),
/// (102, 50), (103, 51) and (104, 51), built 0 against the dump's 2.
pub(super) const SEATED_WORDS: &[(&str, &str)] = &[];

/// The word packets by their walk: `((words, packets) from the built
/// start, (words, packets) dump-seated)` (item 4205). ((30, 41), (29, 46))
/// at item 4205; ((54, 79), (5, 8)) at item 4208, the 24 East Indies
/// words and their 38 packets walked from the built start; **((59, 87),
/// (0, 0))** at item 4210, 4205b's five words and their 8 packets.
const BY_START: ((usize, usize), (usize, usize)) = ((59, 87), (0, 0));

/// Where a built start's draws first part from `tr`'s by frame `to`:
/// `(frame, ours, theirs, the draw, our site, theirs)`.
type BuiltParting = (i64, usize, usize, usize, String, String);

/// **The seat is named, and the built start's lockstep can fail** (item
/// 4205): every [`SEATED_WORDS`] row is a held word, the counts are
/// [`BY_START`]'s. run1149's game, which parted on frame 2 (ours 7 draws
/// theirs 4) until item 4208 gave the built start's whales their piece,
/// holds to frame 4; so does run1429's, which parted on frame 0 (ours 142
/// theirs 141, at draw 37, `Unit::think_scout+0x64c` against `+0x436`)
/// until item 4210 lit a starting citizen's disc where it steps off its
/// building. With that reveal removed the case goes red on that frame and
/// draw again, so [`hold`]'s lockstep assertion is sighted.
#[test]
fn the_seated_words_part_from_the_built_start() {
    let words: std::collections::BTreeMap<&str, usize> =
        HELD.iter().fold(Default::default(), |mut m, h| {
            *m.entry(h.2).or_default() += 1;
            m
        });
    for (w, why) in SEATED_WORDS {
        assert!(words.contains_key(w), "{w} is a held word");
        assert_eq!(*why, "4205b", "{w}");
    }
    let seated = |w: &str| SEATED_WORDS.iter().any(|(n, _)| *n == w);
    let count = |pick: bool| {
        let ws: Vec<usize> = words
            .iter()
            .filter(|(w, _)| seated(w) == pick)
            .map(|(_, n)| *n)
            .collect();
        (ws.len(), ws.iter().sum::<usize>())
    };
    assert_eq!(
        (count(false), count(true)),
        BY_START,
        "the word packets by their walk"
    );
    type Want = (i64, usize, usize, usize, &'static str, &'static str);
    let cases: [((&str, &str), Option<Want>); 2] = [
        (crate::diff::russian_modern_pair::RUSSIAN_MODERN.long, None),
        (crate::diff::aztec_modern_pair::AZTEC_MODERN.long, None),
    ];
    for (long, want) in cases {
        let Some(got) = built_parting(long, 4) else {
            return;
        };
        let got = got
            .as_ref()
            .map(|g| (g.0, g.1, g.2, g.3, g.4.as_str(), g.5.as_str()));
        assert_eq!(got, want, "{}: where the built start's draws part", long.0);
    }
}

/// A word's built start ticked to frame `to` at most, and where its draw
/// count first parts from the long trace's (`Some(None)`: the draws hold
/// to `to`). `None` on a machine without the captures.
fn built_parting(long: (&str, &str), to: i64) -> Option<Option<BuiltParting>> {
    let (mut built, tr) = crate::diff::third::stand_up_built(long)?;
    built.sim.trace.trace_phases = true;
    while built.sim.frame < to {
        built.tick();
        let (at, ours) = built.frame_sites.pop().expect("the frame's draws");
        let theirs = tr.labels(at);
        if ours.len() != theirs.len() {
            let i = (0..ours.len().max(theirs.len()))
                .find(|&i| ours.get(i) != theirs.get(i))
                .unwrap_or(0);
            let name = |v: &[String]| v.get(i).cloned().unwrap_or_default();
            return Some(Some((
                at,
                ours.len(),
                theirs.len(),
                i,
                name(&ours),
                name(&theirs),
            )));
        }
    }
    Some(None)
}

/// [`walk_packets`] from the lobby's **built start**
/// ([`crate::diff::third::stand_up_built`], item 4205) in place of the
/// dump's seat, and the first frame to the last packet's whose draw count
/// parts from the long trace's (`None`: the draw stream holds lockstep to
/// every packet).
pub(super) fn walk_packets_built(
    game: &Game,
    packets: &[(&'static str, i64)],
) -> Option<(Vec<Walked>, Option<i64>)> {
    walk_built(game.name, game.length, game.long, None, packets)
}

/// [`walk_packets_built`] on any lobby: the long capture `long`'s built
/// start, with `staged`'s script handed to [`crate::diff::setup::Built::tick`]
/// as [`crate::diff::setup::with_staged_script`] hands it to a dump's seat
/// (a melee's grants and spawns, item 4885).
fn walk_built(
    name: &str,
    length: i64,
    long: (&str, &str),
    staged: Option<fn() -> crate::golden::Script>,
    packets: &[(&'static str, i64)],
) -> Option<(Vec<Walked>, Option<i64>)> {
    let mut parts = None;
    let walked = walk_packets_with(name, length, packets, &mut |frames, probe| {
        parts = built_to(name, long, staged, frames, probe)?;
        Some(())
    })?;
    Some((walked, parts))
}

/// [`walk_built`]'s walk with no stream read: the long capture `long`'s
/// built start (with `staged`'s script) ticked to each of `frames`,
/// ascending, the probe handed the state on each; `Some(parts)`, the first
/// frame whose draw count parts from the long trace's, `None` inside.
/// Item 5011's candidates walk a word's and a melee's packets by it.
pub(super) fn built_to(
    name: &str,
    long: (&str, &str),
    staged: Option<fn() -> crate::golden::Script>,
    frames: &[i64],
    probe: &mut dyn FnMut(i64, &crate::diff::Built),
) -> Option<Option<i64>> {
    let mut parts = None;
    let (mut built, tr) = crate::diff::third::stand_up_built(long)?;
    built.sim.trace.trace_phases = true;
    if let Some(script) = staged {
        let loaded = crate::load::load(&crate::testenv::install()?).unwrap();
        built.staged = Some(crate::diff::setup::Staging {
            script: script(),
            loaded: std::sync::Arc::new(loaded),
            applied: crate::golden::Applied::default(),
        });
    }
    for &f in frames {
        assert!(built.sim.frame <= f, "the packets ascend");
        while built.sim.frame < f {
            built.tick();
            if let Some((at, ours)) = built.frame_sites.pop()
                && parts.is_none()
                && ours.len() != tr.labels(at).len()
            {
                let theirs = tr.labels(at);
                let i = (0..ours.len().max(theirs.len()))
                    .find(|&i| ours.get(i) != theirs.get(i))
                    .unwrap_or(0);
                eprintln!(
                    "BUILT-PARTS\t{}\tframe {at}: ours {} theirs {} at {i}, ours {:?} theirs {:?}",
                    name,
                    ours.len(),
                    theirs.len(),
                    ours.get(i),
                    theirs.get(i)
                );
                parts = Some(at);
            }
        }
        probe(f, &built);
    }
    Some(parts)
}

/// The leaves of a packet's leaders line that part outside the held-out
/// list, on any slot: their held-out names, sorted, space-separated.
fn extra_leaves(w: &Walked, held: &std::collections::BTreeSet<&str>) -> String {
    let names: std::collections::BTreeSet<String> = w
        .leaves
        .iter()
        .filter(|(_, _, _, ours, t, _)| ours.as_ref() != Some(t))
        .map(|(_, field, leaf, ours, _, _)| leader_held_name(field, leaf, ours.is_none()))
        .filter(|n| !held.contains(n.as_str()))
        .collect();
    names.into_iter().collect::<Vec<_>>().join(" ")
}

/// [`hold`]'s comparison of walked packets against the pins.
pub(super) fn check(name: &str, walked: &[Walked]) {
    let print = std::env::var_os("RON_PACKETS_PRINT").is_some();
    let held: std::collections::BTreeSet<&str> = LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
    for w in walked {
        let agree = w.lines.iter().filter(|l| l.agrees()).count();
        let counted = w.lines.iter().filter(|l| l.counted()).count();
        eprintln!(
            "{} {} f{}: {agree} of {counted} counted lines agree",
            name, w.run, w.frame
        );
        for (n, l) in STATE_LINES.iter().zip(&w.lines) {
            if let Some(f) = &l.first {
                eprintln!("  {n}: {} of {} ranges part; first {f}", l.parted, l.theirs);
            }
        }
        if let Some((agree, of)) = city_names::tally(w) {
            let first = city_names::first_parting(w);
            eprintln!(
                "NAMES\t{}\t{}\t{agree}\t{of}\tfirst {:?}",
                w.run, w.frame, first
            );
        }
        if print {
            eprintln!("PIN\t(\"{}\", {}, {:?}),", w.run, w.frame, pin_of(&w.lines));
            print_fields(w);
            for (slot, field, leaf, ours, t, _) in &w.leaves {
                let verdict = match ours {
                    None => "unheld",
                    Some(o) if o == t => "agree",
                    Some(_) => "part",
                };
                eprintln!(
                    "LEAF\t{}\t{}\t{slot}\t{}\t{verdict}\t{}\t{}",
                    w.run,
                    w.frame,
                    leader_held_name(field, leaf, false),
                    leaf_text(t),
                    ours.as_deref().map_or("-".into(), leaf_text)
                );
            }
            eprintln!("EXTRA\t(\"{}\", \"{}\"),", w.run, extra_leaves(w, &held));
            // Printing is the measurement, every packet of the walk: the
            // pins are read off it, so they are not held here. It says so,
            // and names a pin the walk moved (item 4238 read a print run
            // as "nothing moved" and its lane gate went red on two rows).
            match PINNED.iter().find(|p| p.0 == w.run) {
                Some(p) if (p.1, p.2) != (w.frame, pin_of(&w.lines)) => {
                    eprintln!("MOVED\t{}\tpinned {:?}", w.run, p.2);
                }
                Some(_) => {}
                None => eprintln!("MOVED\t{}\tno pinned outcome", w.run),
            }
            eprintln!(
                "PRINT\t{}\tRON_PACKETS_PRINT asserts no pin: a MOVED line is a pin this walk moved",
                w.run
            );
            continue;
        }
        let pinned = PINNED
            .iter()
            .find(|p| p.0 == w.run)
            .unwrap_or_else(|| panic!("{}: no pinned outcome", w.run));
        assert_eq!(
            (pinned.1, pinned.2),
            (w.frame, pin_of(&w.lines)),
            "{} {}: each line's (the stream's ranges, ours, ranges parted)",
            name,
            w.run
        );
        let want = PACKET_LEAF_PARTINGS
            .iter()
            .find(|p| p.0 == w.run)
            .map_or("", |p| p.1);
        assert_eq!(
            extra_leaves(w, &held),
            want,
            "{} {}: the leaders line's leaves parting outside LEADERS_HELD_OUT",
            name,
            w.run
        );
        if let Some((agree, of)) = city_names::tally(w) {
            let want = city_names::NAMES_PARTING
                .iter()
                .find(|p| p.0 == w.run)
                .map_or(0, |p| p.1);
            assert_eq!(
                of - agree,
                want,
                "{} {}: the city names parting (NAMES_PARTING), first {:?}",
                name,
                w.run,
                city_names::first_parting(w)
            );
        }
        hold_released(w, &held);
    }
}

/// **The lister's rows** (item 4885, `tools/packet_leaves.py`): per parted
/// line, `FIRST` — the first parted range's record, field, byte offset and
/// the aligned word round it on each side, little-endian hex — and
/// `FIELDS`, the parted ranges by field.
fn print_fields(w: &Walked) {
    for (n, l) in STATE_LINES.iter().zip(&w.lines) {
        let Some(f) = &l.first else { continue };
        let word = |b: Option<&[u8]>| match b {
            None => "absent".to_owned(),
            Some(b) => {
                let at = f.offset & !3;
                let w: String = b
                    .iter()
                    .skip(at)
                    .take(4)
                    .rev()
                    .map(|x| format!("{x:02x}"))
                    .collect();
                if w.is_empty() { "end".to_owned() } else { w }
            }
        };
        eprintln!(
            "FIRST\t{}\t{}\t{n}\t{}\t{}\t{}\t{}\t{}\t{}",
            w.run,
            w.frame,
            f.record,
            f.field,
            f.offset,
            word(f.ours.as_deref()),
            word(f.theirs.as_deref()),
            l.parted
        );
        let fields: Vec<String> = l.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
        eprintln!("FIELDS\t{}\t{}\t{n}\t{}", w.run, w.frame, fields.join(" "));
    }
}

/// A leaf row's original value is its seated image: all 0, or all −1 for
/// the two `last_*_finished` arrays (`Leader::init`'s fill).
fn at_init_image(leaf: &str, theirs: &[i64]) -> bool {
    let init = if leaf.starts_with("last_") { -1 } else { 0 };
    theirs.iter().all(|&v| v == init)
}

/// **Entry 129 §5's witnesses on one walked packet** (item 4187): each
/// [`PACKET_RELEASED`] leaf whose witness is this packet holds a value off
/// its seated image there, ours equal to it — and bent on our side, it
/// joins the leaves parting outside the list (the comparison can fail).
fn hold_released(w: &Walked, held: &std::collections::BTreeSet<&str>) {
    hold_witnesses(w, held, PACKET_RELEASED);
}

/// [`hold_released`] over any list of `(leaf, run, slot)` witnesses.
fn hold_witnesses(
    w: &Walked,
    held: &std::collections::BTreeSet<&str>,
    witnesses: &[(&str, &str, i16)],
) {
    for &(leaf, run, slot) in witnesses {
        if run != w.run {
            continue;
        }
        let row = w
            .leaves
            .iter()
            .find(|r| r.0 == slot && r.1 == "who..ally_mask" && r.2 == leaf)
            .unwrap_or_else(|| panic!("{run}: slot {slot}'s {leaf}"));
        assert!(
            !at_init_image(leaf, &row.4),
            "{run}: slot {slot}'s {leaf} is its seated image, no witness"
        );
        assert_eq!(row.3.as_ref(), Some(&row.4), "{run}: slot {slot}'s {leaf}");
        let mut bent = Walked {
            run: w.run,
            frame: w.frame,
            lines: w.lines.clone(),
            leaves: w.leaves.clone(),
            names: w.names.clone(),
        };
        for r in bent.leaves.iter_mut() {
            if r.0 == slot && r.1 == "who..ally_mask" && r.2 == leaf {
                r.3.as_mut().unwrap()[0] ^= 1;
            }
        }
        assert!(
            extra_leaves(&bent, held).split(' ').any(|n| n == leaf),
            "{run}: a bent {leaf} parts"
        );
    }
}

/// **The unprinted leaves released by `docs/DECISIONS.md` entry 129 §5**
/// (item 4187, `docs/LEADERS.md` §18, §19): each agrees on every held packet
/// (it parts on none, so no [`PACKET_LEAF_PARTINGS`] entry names it), and
/// `(leaf, run, slot)` is a packet on which the original's value is off its
/// seated image — the witness [`hold_released`] holds.
pub(super) const PACKET_RELEASED: &[(&str, &str, i16)] = &[
    // run958b, frame 375, leader 1: cell 3 holds 2006, the rest −1.
    ("last_building_finished", "run958b", 1),
    // run958b, frame 375, leader 1: cell 0 (the Citizen) holds 7.
    ("last_unit_finished", "run958b", 1),
    // run1161, frame 4, leader 0: 123.
    ("score_territory", "run1161", 0),
    // run1161, frame 4, leader 0: 68.
    ("score_buildings", "run1161", 0),
    // run1161, frame 4, leader 0: 6.
    ("score_economy", "run1161", 0),
    // run938b, frame 630, leader 1: 208.
    ("score_unit_upgrades", "run938b", 1),
    // run1161, frame 4, leader 1: 56.
    ("score_research", "run1161", 1),
    // run1487, frame 1980, leader 2: 666.
    ("score_wonders", "run1487", 2),
    // Item 4159's residue: run1496, frame 1539, leader 1: 84 (was ours 96,
    // the empty Transport Freighter sunk on 818 priced at 12).
    ("score_combat", "run1496", 1),
    // run912e, frame 12753, leader 1: 672 and 549 (was ours 665 and 532,
    // stale since the Merchant Fleet's close on 12610 raised no bit).
    ("score_units", "run912e", 1),
    ("score_units_2", "run912e", 1),
    // Item 4159's ninth residue, the thirteen combat leaves (released by
    // entry 131 §1's first way: no record diff parts them; each agrees on
    // all 226 walked leaders). run1496, frame 1539, leader 1: killed 4,
    // lost 5; the averages 55 (death), 287 (damage), 131 (hit); this
    // frame's hits 1 and damage 1; the fifteen-second deaths 5, kills 4,
    // hits 132, damage 195.
    ("units_killed", "run1496", 1),
    ("units_lost", "run1496", 1),
    ("average_death_rate", "run1496", 1),
    ("average_damage_rate", "run1496", 1),
    ("average_hit_rate", "run1496", 1),
    ("hits_current_frame", "run1496", 1),
    ("damage_current_frame", "run1496", 1),
    ("deaths_fifteen_seconds", "run1496", 1),
    ("kills_fifteen_seconds", "run1496", 1),
    ("hits_fifteen_seconds", "run1496", 1),
    ("damage_fifteen_seconds", "run1496", 1),
    // run1570, frame 3331: leader 0's death this frame (1), leader 1's
    // kill (1); ten of the 226 leaders hold either word off zero.
    ("deaths_current_frame", "run1570", 0),
    ("kills_current_frame", "run1570", 1),
    // Item 4159's sixteenth residue (4159r15a), the score (released by
    // entry 131 §1's first way: no record diff parts it; it agrees on all
    // 226 walked leaders, non-zero on all 226). run1161, frame 4, leader 0:
    // 280.
    ("score", "run1161", 0),
    // Item 4159's seventeenth residue, the three victim stamps (released
    // by entry 131 §1's first way: no record diff parts a cell; each agrees
    // on all 226 walked leaders, non-zero on 95, 66 and 34). run1359,
    // frame 5619, leader 0: `attack_stamp[1]` and `raid_stamp[1]` 5568,
    // `ally_stamp[1]` 5394.
    ("attack_stamp", "run1359", 0),
    ("raid_stamp", "run1359", 0),
    ("ally_stamp", "run1359", 0),
];

/// Every [`PACKET_RELEASED`] witness is a held packet, no pinned parting
/// names a released leaf, and every released leaf is off the held-out list.
#[test]
fn the_packet_releases_are_witnessed() {
    let held: Vec<&str> = every_held().iter().map(|h| h.0).collect();
    for &(leaf, run, _) in PACKET_RELEASED {
        assert!(held.contains(&run), "{leaf}'s witness {run} is held");
        assert!(
            !PACKET_LEAF_PARTINGS
                .iter()
                .any(|p| p.1.split(' ').any(|n| n == leaf)),
            "{leaf} parts on no packet"
        );
        assert!(
            !LEADERS_HELD_OUT
                .iter()
                .any(|(n, _)| n.trim_end_matches(" (unheld)") == leaf),
            "{leaf} left the held-out list"
        );
    }
}

/// One held word's walk: `(the word, its long capture, its packets)`.
pub(super) type WordWalk = (
    &'static str,
    (&'static str, &'static str),
    &'static [(&'static str, i64)],
);

/// The games our walk holds and their packets, and one test a game: the
/// word's own walk ticked to each packet's frame (ascending) and held there.
macro_rules! held_packets {
    ($($test:ident: $row:path => [$(($run:literal, $frame:literal)),* $(,)?];)*) => {
        /// Every held packet: `(run, logger frame, the game's name, the
        /// length its word is pinned whole to)`.
        pub(super) const HELD: &[(&str, i64, &str, i64)] =
            &[$($(($run, $frame, $row.name, $row.length)),*,)*];
        /// Every held word's walk (item 5011's candidates): `(the word,
        /// its long capture, its packets)`, the built start's.
        pub(super) const WORD_WALKS: &[WordWalk] =
            &[$(($row.name, $row.long, &[$(($run, $frame)),*])),*];
        $(
            #[test]
            fn $test() {
                let g = Game {
                    name: $row.name,
                    start: $row.start,
                    long: $row.long,
                    length: $row.length,
                };
                hold(&g, &[$(($run, $frame)),*]);
            }
        )*
    };
}

held_packets! {
    american_enlightenment_pair_packets: crate::diff::american_enlightenment_pair::AMERICAN_ENLIGHTENMENT => [("run1325c", 5578)];
    aztec_ancient_pair_packets: crate::diff::aztec_ancient_pair::AZTEC_ANCIENT => [("run1266c", 8700)];
    bantu_ancient_pair_packets: crate::diff::bantu_ancient_pair::BANTU_ANCIENT => [("run1236", 4179), ("run1238c", 5021)];
    british_classical_pair_packets: crate::diff::british_classical_pair::BRITISH_CLASSICAL => [("run1326", 4567)];
    british_enlightenment_pair_packets: crate::diff::british_enlightenment_pair::BRITISH_ENLIGHTENMENT => [("run1185", 4582)];
    german_word_packets: crate::diff::german_word::GERMAN => [("run893b", 3975), ("run912e", 12753)];
    greek_classical_pair_packets: crate::diff::greek_classical_pair::GREEK_CLASSICAL => [("run1217", 7728)];
    indian_enlightenment_pair_packets: crate::diff::indian_enlightenment_pair::INDIAN_ENLIGHTENMENT => [("run1324c", 4904)];
    iroquois_enlightenment_pair_packets: crate::diff::iroquois_enlightenment_pair::IROQUOIS_ENLIGHTENMENT => [("run1320b", 5066)];
    japanese_ancient_pair_packets: crate::diff::japanese_ancient_pair::JAPANESE_ANCIENT => [("run1264b", 4919)];
    japanese_industrial_pair_packets: crate::diff::japanese_industrial_pair::JAPANESE_INDUSTRIAL => [("run1169", 3769)];
    korean_ancient_pair_packets: crate::diff::korean_ancient_pair::KOREAN_ANCIENT => [("run1221", 4287)];
    lakota_medieval_pair_packets: crate::diff::lakota_medieval_pair::LAKOTA_MEDIEVAL => [("run1235b", 4127)];
    lakota_pair_packets: crate::diff::lakota_pair::LAKOTA => [("run854", 3301), ("run865", 4859), ("run882b", 6808), ("run883b", 6821)];
    maya_ancient_pair_packets: crate::diff::maya_ancient_pair::MAYA_ANCIENT => [("run1247", 4306)];
    mongol_pair_packets: crate::diff::mongol_pair::MONGOL => [("run785", 2178), ("run795", 2681), ("run789", 2799), ("run810", 3631), ("run825", 4204), ("run823", 4238)];
    mongol_gunpowder_pair_packets: crate::diff::mongol_gunpowder_pair::MONGOL_GUNPOWDER => [("run1294", 4473), ("run1296", 4632)];
    mongol_medieval_pair_packets: crate::diff::mongol_medieval_pair::MONGOL_MEDIEVAL => [("run1391", 4174)];
    persian_gunpowder_pair_packets: crate::diff::persian_gunpowder_pair::PERSIAN_GUNPOWDER => [("run1383", 1180), ("run1385p", 2775)];
    roman_medieval_pair_packets: crate::diff::roman_medieval_pair::ROMAN_MEDIEVAL => [("run1293", 3606)];
    roman_word_packets: crate::diff::roman_word::ROMAN => [("run959", 18368)];
    russian_modern_pair_packets: crate::diff::russian_modern_pair::RUSSIAN_MODERN => [("run1161", 4), ("run1165", 3719), ("run1166", 3920)];
    spanish_gunpowder_pair_packets: crate::diff::spanish_gunpowder_pair::SPANISH_GUNPOWDER => [("run1304", 3865)];
    spanish_modern_pair_packets: crate::diff::spanish_modern_pair::SPANISH_MODERN => [("run1416", 4016)];
    american_information_pair_packets: crate::diff::american_information_pair::AMERICAN_INFORMATION => [("run1437", 3894)];
    aztec_modern_pair_packets: crate::diff::aztec_modern_pair::AZTEC_MODERN => [("run1441", 3294), ("run1559b", 3294), ("run1564", 3294), ("run1570", 3331)];
    chinese_enlightenment_pair_packets: crate::diff::chinese_enlightenment_pair::CHINESE_ENLIGHTENMENT => [("run1381", 3262)];
    egyptian_information_pair_packets: crate::diff::egyptian_information_pair::EGYPTIAN_INFORMATION => [("run1419b", 3212)];
    egyptian_modern_pair_packets: crate::diff::egyptian_modern_pair::EGYPTIAN_MODERN => [("run1426b", 3722)];
    german_industrial_pair_packets: crate::diff::german_industrial_pair::GERMAN_INDUSTRIAL => [("run1351c", 3521), ("run1351", 4303)];
    german_modern_pair_packets: crate::diff::german_modern_pair::GERMAN_MODERN => [("run1417", 4016), ("run1420", 4586)];
    iroquois_word_packets: crate::diff::iroquois_word::IROQUOIS => [("run943c", 10674), ("run946", 10842), ("run954b", 12155)];
    japanese_modern_pair_packets: crate::diff::japanese_modern_pair::JAPANESE_MODERN => [("run1424", 3156)];
    korean_medieval_pair_packets: crate::diff::korean_medieval_pair::KOREAN_MEDIEVAL => [("run1332a", 3627)];
    mongol_enlightenment_pair_packets: crate::diff::mongol_enlightenment_pair::MONGOL_ENLIGHTENMENT => [("run1361", 4840)];
    persian_classical_pair_packets: crate::diff::persian_classical_pair::PERSIAN_CLASSICAL => [("run1327", 10930)];
    persian_word_packets: crate::diff::persian_word::PERSIAN => [("run984b", 6011), ("run984c", 6251)];
    russian_gunpowder_pair_packets: crate::diff::russian_gunpowder_pair::RUSSIAN_GUNPOWDER => [("run1357", 3439)];
    spanish_industrial_pair_packets: crate::diff::spanish_industrial_pair::SPANISH_INDUSTRIAL => [("run1382", 3228)];
    american_industrial_pair_packets: crate::diff::american_industrial_pair::AMERICAN_INDUSTRIAL => [("run1359", 5619), ("run1359b", 5677), ("run1359c", 5678)];
    american_modern_pair_packets: crate::diff::american_modern_pair::AMERICAN_MODERN => [("run1164", 4528)];
    british_industrial_pair_packets: crate::diff::british_industrial_pair::BRITISH_INDUSTRIAL => [("run1355", 2933)];
    chinese_industrial_pair_packets: crate::diff::chinese_industrial_pair::CHINESE_INDUSTRIAL => [("run1155c", 3003)];
    chinese_medieval_pair_packets: crate::diff::chinese_medieval_pair::CHINESE_MEDIEVAL => [("run1220b", 2976)];
    egyptian_gunpowder_pair_packets: crate::diff::egyptian_gunpowder_pair::EGYPTIAN_GUNPOWDER => [("run1254c", 3115)];
    french_word_packets: crate::diff::french_word::FRENCH => [("run985b", 16762)];
    inca_enlightenment_pair_packets: crate::diff::inca_enlightenment_pair::INCA_ENLIGHTENMENT => [("run1323b", 3052)];
    inca_sahara_word_packets: crate::diff::inca_sahara_word::INCA_SAHARA => [("run1011b", 13105), ("run1011c", 13225), ("run1011d", 13277), ("run1011e", 13296), ("run1015b", 13392)];
    indian_sahara_word_packets: crate::diff::indian_sahara_word::INDIAN_SAHARA => [("run1007b", 15915)];
    iroquois_sahara_word_packets: crate::diff::iroquois_sahara_word::IROQUOIS_SAHARA => [("run1001d", 13760)];
    japanese_gunpowder_pair_packets: crate::diff::japanese_gunpowder_pair::JAPANESE_GUNPOWDER => [("run1237", 2674)];
    korean_classical_pair_packets: crate::diff::korean_classical_pair::KOREAN_CLASSICAL => [("run1263", 8362)];
    korean_word_packets: crate::diff::korean_word::KOREAN => [("run991d", 15256)];
    lakota_gunpowder_pair_packets: crate::diff::lakota_gunpowder_pair::LAKOTA_GUNPOWDER => [("run1305b", 4181)];
    maya_word_packets: crate::diff::maya_word::MAYA => [("run973g", 12286)];
    mongol_classical_pair_packets: crate::diff::mongol_classical_pair::MONGOL_CLASSICAL => [("run1224b", 9745)];
    russian_medieval_pair_packets: crate::diff::russian_medieval_pair::RUSSIAN_MEDIEVAL => [("run1268", 3347)];
    spanish_word_packets: crate::diff::spanish_word::SPANISH => [("run958b", 375)];
    turkish_enlightenment_pair_packets: crate::diff::turkish_enlightenment_pair::TURKISH_ENLIGHTENMENT => [("run1186b", 1377)];
}

/// The minted game's packet, frame 91 of run 1562's playback: our walk is
/// the minted walk ([`ours_at_packet`]), the one every line's own test reads.
pub(super) const MINTED: (&str, i64) = ("run1562", 91);

/// **The minted packet among the others**: run 1562's frame 91 held by the
/// same comparison as every other packet, from the same directory.
#[test]
fn minted_packet() {
    let Some((logged, theirs)) = packet_stream(MINTED.0) else {
        eprintln!(
            "skipping: no instrument stream for {} (RON_PACKETS_DIR)",
            MINTED.0
        );
        return;
    };
    assert_eq!(logged, MINTED.1, "the packet's logger frame");
    let (Some(sim), Some(pieces)) = (ours_at_packet(), Pieces::read()) else {
        eprintln!("skipping: no install or lobby dump (RON_INSTALL, RON_GAMELOG_DIR)");
        return;
    };
    let lines = compare(&our_lines(&sim, &pieces), &theirs);
    let empty = StreamRows::new();
    let leaves = leader_leaf_rows(&sim, theirs.get("leaders").unwrap_or(&empty));
    check(
        "the minted game",
        &[Walked {
            run: MINTED.0,
            frame: MINTED.1,
            lines,
            leaves,
            names: city_names::packet_names(MINTED.0)
                .map(|(_, rows)| city_names::name_rows(&sim, &rows)),
        }],
    );
}

/// The golden chapters our walk holds and their packets, one test a
/// chapter: the chapter's own walk (`diff::golden`'s `walk_script`, the
/// Leader AI silenced and the script staged) to each packet's frame. Each
/// packet's `rontrace.cmd` is the chapter's script up to its frame.
macro_rules! held_chapters {
    ($($test:ident: $golden:literal, $stem:literal, $length:literal => [$(($run:literal, $frame:literal)),* $(,)?];)*) => {
        /// Every chapter packet: `(run, logger frame, the chapter's script,
        /// the frame its word is closed to)`.
        pub(super) const CHAPTERS_HELD: &[(&str, i64, &str, i64)] =
            &[$($(($run, $frame, $stem, $length)),*,)*];
        /// Every chapter's walk (item 5011's candidates): `(its golden
        /// capture, its script, its packets)`.
        pub(super) const CHAPTER_WALKS: &[(&str, &str, &[(&str, i64)])] =
            &[$(($golden, $stem, &[$(($run, $frame)),*])),*];
        $(
            #[test]
            fn $test() {
                hold_chapter($golden, $stem, $length, &[$(($run, $frame)),*]);
            }
        )*
    };
}

held_chapters! {
    chapter64_packets: "ch64", "chapter64", 820 => [("run839", 634)];
    chapter65_packets: "ch65", "chapter65", 1100 => [("run842b", 776), ("run842", 777)];
    chapter75_packets: "ch75", "chapter75", 960 => [("run870", 901)];
    chapter94_packets: "ch94", "chapter94", 1200 => [("ch94p", 846)];
    chapter95_packets: "ch95", "chapter95", 1200 => [("ch95pkt", 1117)];
    chapter100_packets: "ch100", "chapter100", 2600 => [("run938b", 630)];
}

/// One melee's packets held: the melee's lobby **built** from its long
/// capture's `GAMEINFO` with the melee's script staged by the tick (its
/// grants on 600 and 602, its spawns from 610), to each packet's frame,
/// with the draw count held against the long trace on every frame (item
/// 4885, `docs/CHECKSUM.md` §23.16). It was the word's dump-seated
/// stand-up (`stand_up_from` on the melee's `DUMP_ALL` start) until item
/// 4885: a seat no dump prints whole — the world's start arrays, every
/// object's `uid` and cell chain — parted on four lines of every packet.
pub(super) fn hold_melee(
    name: &str,
    script: fn() -> crate::golden::Script,
    long: (&str, &str),
    length: i64,
    packets: &[(&'static str, i64)],
) {
    let Some((walked, parts)) = walk_built(name, length, long, Some(script), packets) else {
        return;
    };
    assert_eq!(
        parts, None,
        "{name}: the built start's draws part from the long trace before the last packet"
    );
    check(name, &walked);
}

/// One melee's walk: `(the melee, its long capture, its script, its
/// packets)`.
pub(super) type MeleeWalk = (
    &'static str,
    (&'static str, &'static str),
    fn() -> crate::golden::Script,
    &'static [(&'static str, i64)],
);

/// The melees our walk holds and their packets, one test a melee. Each
/// packet's `rontrace.cmd` is the melee's script.
macro_rules! held_melees {
    ($($test:ident: $m:ident, $row:ident => [$(($run:literal, $frame:literal)),* $(,)?];)*) => {
        /// Every melee packet: `(run, logger frame, the melee, the length
        /// its word is whole to)`.
        pub(super) const MELEES_HELD: &[(&str, i64, &str, i64)] =
            &[$($(($run, $frame, stringify!($m), crate::diff::$m::$row.length)),*,)*];
        /// Every melee's walk (item 5011's candidates): `(the melee, its
        /// long capture, its script, its packets)`.
        pub(super) const MELEE_WALKS: &[MeleeWalk] = &[$((
            stringify!($m),
            crate::diff::$m::MELEE_LONG,
            crate::diff::$m::melee_script,
            &[$(($run, $frame)),*],
        )),*];
        $(
            #[test]
            fn $test() {
                use crate::diff::$m as m;
                hold_melee(
                    stringify!($m),
                    m::melee_script,
                    m::MELEE_LONG,
                    m::$row.length,
                    &[$(($run, $frame)),*],
                );
            }
        )*
    };
}

held_melees! {
    gunpowder_melee_packets: gunpowder_melee, GUNPOWDER_MELEE =>
        [("run1438", 684), ("run1440", 809), ("run1451", 945)];
    classical_melee_packets: classical_melee, CLASSICAL_MELEE =>
        [("run1457", 700), ("run1460", 760), ("run1459", 780)];
    information_melee_packets: information_melee, INFORMATION_MELEE =>
        [("run1469", 627), ("run1469b", 628), ("run1472", 707)];
    sea_melee_packets: sea_melee, SEA_MELEE => [("run1484", 676), ("run1487", 1980)];
    airbase_melee_packets: airbase_melee, AIRBASE_MELEE => [("run1496", 1539)];
}

/// **Every packet our walk does not hold**, with why: `(run, logger frame,
/// why)` (`docs/CHECKSUM.md` §23.1).
pub(super) const NOT_HELD: &[(&str, i64, &str)] = &[
    (
        "run3073",
        1190,
        "run1629's packet taken again after a rig wrote over it (the pass of 2026-12-29, morning, \
         DECISIONS 221 §4): one file with run1629's, which `run1629_take_packet` walks",
    ),
    (
        "run1100",
        5408,
        "run1090's lobby with `100 ally 1` and `5404 explore all` staged; no word walks it",
    ),
    (
        "run1603",
        6860,
        "the rallied file's playback (item 4256): its ammo pool is held by \
         `minted::the_rallied_game_s_round_in_flight_is_the_packet_s`; no word walks it",
    ),
    (
        "run1612",
        3294,
        "run1559b's take with `early_autumn`'s tint zeroed (item 4272): a renderer's \
         packet beside its photograph; no word walks it",
    ),
    (
        "run1608",
        2553,
        "run1075's line with a packet at 2553 (item 4159's eighth residue): read by \
         step4 for the chase's re-pushed goal; no word walks it",
    ),
    (
        "run1615",
        6865,
        "the buildmasked file's playback, take 1 (item 4277): its ammo pool empty, as \
         ours; no word walks it",
    ),
    (
        "run1615b",
        6869,
        "the buildmasked file's playback, take 2 (item 4277): its ammo pool is held by \
         `minted::the_buildmasked_game_s_round_in_flight_is_the_packet_s`, piece 384's \
         bays swept on it; no word walks it",
    ),
    (
        "run1640",
        6079,
        "run1575's lobby at DIFFICULTY 4 with no script (item 4300a): read by step4 for \
         the demand arm's war branch; our walk parts on frame 5; no word walks it",
    ),
    (
        "run1655",
        5621,
        "run1646's lobby with a packet at 5621 (item 4354): army 2/1's target, point and \
         muster read off it, the value diff behind RUN1646_WORD 5668; no word walks it",
    ),
    (
        "run1655b",
        5496,
        "run1646's lobby with a packet at 5496 (item 4354): Army::find_target stepped on \
         it, 13 of 13 draws, the French 1/2040 chosen; no word walks it",
    ),
    (
        "run1665",
        3294,
        "run1564's take with fast-forward ended at 3194 (item 4358): a renderer's packet \
         beside its photograph, the settled border strip read off it; no word walks it",
    ),
    (
        "run1667",
        5667,
        "run1646's lobby with a packet at 5667 (item 4374): Ammo::do_damage stepped on \
         it, 13 of 13 find_target draws, the nuke's first strike 1/2033; no word walks it",
    ),
    (
        "run1715",
        3294,
        "run1564's take with `camera 212,128` (item 4433): a renderer's packet beside its \
         photograph of Teayo's plate, its camera's `loc` read off it; no word walks it",
    ),
    (
        "run1800",
        1563,
        "the sixth battery's row 73 with a packet at 1563 (item 4583): Unit::process stepped \
         on it for who=2's Caravan 2/31, do_trade's link gate refusing at 5ed9b9; no word walks it",
    ),
    (
        "run1803",
        2685,
        "the sixth battery's row 93 with a packet at 2685 (item 4590): find_new_target stepped \
         on it for who=1's Bazooka 1/31, compare_target's raid /20 skipped for the unfinished \
         Small City 2/2027 (1613); no word walks it",
    ),
    (
        "run1830",
        2963,
        "the sixth battery's row 93 with a packet at 2963 (item 4654): Unit::process stepped \
         on it for who=2's Infantry 2/51 with game->frame poked to 2964, a tick early; \
         ObjectData::attack 240 read off get_damage's decoy step; no word walks it",
    ),
    (
        "run1830b",
        2964,
        "the sixth battery's row 93 with a packet at 2964 (item 4654): Unit::process stepped \
         on it for who=2's Infantry 2/51, compare_target's nine candidates, 1/38 20,000 on a \
         blow of 24,132 (ObjectData::attack 240 at the decoy step); no word walks it",
    ),
    (
        "run1832",
        3357,
        "the sixth battery's row 53 with a packet at 3357 (item 4609): read, not stepped; \
         who=2's standing Phalanxes 2/76 and 2/91 stand on no world cell's chain, where cell \
         (49, 25) holds 2/130 and 2/34, so Wall::init's update_z loop cannot reach them; \
         no word walks it",
    ),
    (
        "run1814",
        3294,
        "the harness's lobby with the reveal off (item 4612): its photograph was lost, \
         run1814b is its twin; no word walks it",
    ),
    (
        "run1814b",
        3294,
        "the harness's lobby with the reveal off (item 4612): a renderer's packet beside \
         its photograph of slot 0's fog; no word walks it",
    ),
    (
        "run1892",
        3294,
        "run1814b's line with the console's select of unit 1 (item 4883): the select did not \
         take, the capital stands selected; no word walks it",
    ),
    (
        "run1893",
        3294,
        "run1892's line with the select bare, `select 1` (item 4887): the select did not \
         take either, the capital stands selected; no word walks it",
    ),
    (
        "run1899",
        3294,
        "run1814b's line with the DLL's own click at (1080, 515) on 3292 (item 4903): bare \
         ground, the capital deselected; no word walks it",
    ),
    (
        "run1900",
        3294,
        "run1899's line clicking (839, 530) on pool lane 2 (item 4903): another game, \
         its Market selected (4903a); no word walks it",
    ),
    (
        "run1913",
        3294,
        "run1900's line pinned to lane 1 (item 4903): the Scout selected; the packet is \
         truncated, the photograph is the product; no word walks it",
    ),
    (
        "run1923",
        3294,
        "run1913's line clicking (790, 285) on lane 1 (item 4926): the camera sat 83 px \
         higher than run1913's and the click took a Farm; no word walks it",
    ),
    (
        "run1923b",
        3294,
        "run1923's line with OPTION_CYCLE_LIBRARY_NOZOOM bound to F9 and pressed (item \
         4926): F9 is the shipped Diplomacy key, its window opened; no word walks it",
    ),
    (
        "run1923c",
        3294,
        "run1923b's line on F13 (item 4926): the press reached nothing, the capital stands \
         selected; no word walks it",
    ),
    (
        "run1935",
        3294,
        "run1923c's line with OPTION_CYCLE_LIBRARY bound to F13 (item 4931): the Library 0/2005 \
         selected, the original's IFACELIBRARY page photographed; no word walks it",
    ),
    (
        "run1936",
        3294,
        "run1923c's line with F13 Find Any Citizen and F14 Select All (item 4931): the five \
         Citizens 0/1 to 0/5 selected, a group's grid photographed; no word walks it",
    ),
    (
        "run1947",
        3294,
        "run1935's line with OPTION_CYCLE_MARKET bound to F13 (item 4961): the Market 0/2006 \
         selected, its sales photographed; no word walks it",
    ),
    (
        "run1816",
        3955,
        "the seventh battery's row 28 with a packet at 3955 (item 4619): Objects::process_all \
         stepped on it, 1/25's think_attack handing group 66 the Special Forces 0/0 and five \
         Bazookas yielding their chase of 0/7; no word walks it",
    ),
    (
        "run1819",
        2375,
        "the sixth battery's row 133 with a packet at 2375 (item 4628): Ammo::do_damage \
         stepped on it for the Redoubt 1/2025's round at 2/0, get_damage's rocky step \
         taking 18 to 11; no word walks it",
    ),
    (
        "run1822",
        7611,
        "2017 sample, Merchant birth and the visibility predicate (item 4641)",
    ),
    (
        "run1823",
        7934,
        "2017 sample, group 2 before its muster (item 4642)",
    ),
    (
        "run1824",
        8522,
        "2017 sample before its recorded group spell (item 4643); the sample walk compares the accompanying field ranges",
    ),
    (
        "run1826",
        9601,
        "2017 sample, factory rally and hot-key slot 55 (item 4646)",
    ),
    (
        "run1827",
        10206,
        "2017 sample, Senator and city predicate controls (item 4647); the sample walk compares the accompanying field ranges",
    ),
    (
        "run1844",
        11687,
        "2017 sample, siege garrison package (item 4698); the sample walk holds the accompanying ranges",
    ),
    (
        "run1845",
        3715,
        "the fifth battery's row 83 with a packet at 3715 (item 4717): Unit::process stepped \
         on it for who=2's Anti-tank Rifle 2/125, compare_target's decoy 1/38 1 (detected) on \
         a blow of 52,100 and 1/24 104,679; no word walks it",
    ),
    (
        "run1852",
        4582,
        "the sixth battery's row 133 with a packet at 4582 (item 4777): Leader::use_market \
         stepped on it for who=1, 45 food sells as theirs' trace, need timber 5130 and metal \
         260 where ours prices the SAM at 270/270 against 180/180; no word walks it",
    ),
    (
        "run1853",
        5182,
        "the sixth battery's row 133 with a packet at 5182 (item 4792): Objects::inc_time \
         stepped on it, Armies::emergency(2) once, both who=2 armies take (2001, 2) at \
         (10848, 33120) as ours does on 5183; no word walks it",
    ),
    (
        "run1854",
        10437,
        "the seventh battery's row 48 with a packet at 10437 (item 4815): Objects::process_all \
         stepped on it, who=2's Phalanx 2/219 mirrors its captain's Capital 1/2044 and \
         find_attack_pos returns 0 through 602ba2 with no draw; no word walks it",
    ),
    (
        "run1855",
        6397,
        "the sixth battery's row 53 with a dead packet at 6397 (item 4836): the tracer's \
         5,000 ms copy budget landed 477 of 855 MB under a loaded host; run1855b is its \
         twin; nothing reads it",
    ),
    (
        "run1855b",
        6397,
        "the sixth battery's row 53 with a packet at 6397 (item 4836): Objects::process_all \
         then Objects::inc_time, kill_contents brings 2/188 out of the barge 2/144 and \
         find_ordered_collision refuses (9240, 18408) on the barge itself; no word walks it",
    ),
    (
        "run1856",
        5188,
        "the sixth battery's row 133 with a packet at 5188 (item 4823): Armies::process_all \
         then Objects::process_all, who=2's Rocket Artillery 2/19 fires on 1/2044 and writes \
         army 2's (2044, 1) at fight+0x1f36, so the Heavy Tank 2/51 joins army 1; no word walks it",
    ),
    (
        "run1857",
        17341,
        "the 2017 sample with a dead packet at 17341 (item 4853): the tracer's 5,000 ms copy \
         budget landed 399 of 993 MB beside two gates; run1857b is its twin; nothing reads it",
    ),
    (
        "run1857b",
        17341,
        "the 2017 sample with a packet at 17341 (item 4853): Objects::process_all then \
         Objects::inc_time, 2/42's find prunes the dead 2/103 from group 128 and 2/87 slides \
         under Group::target_opportunity's index; no word walks it",
    ),
    (
        "run1858",
        4950,
        "the seventh battery's row 88 with a packet at 4950 (item 4839): read, not stepped, the \
         dead city 2/2032's +0x32 93 held by its landed arrow (ammo slot 6, +0x24 137), so \
         who=2's Village on 4952 takes 2037; no word walks it",
    ),
    (
        "run1859",
        5757,
        "the sixth battery's row 133 with a packet at 5757 (item 4857): get_cost prices who=2's \
         Flamethrower at 158/118, has_wonder(2, 0x217) 1 off 2/2014 carrying its food base into \
         the ramp as 60; no word walks it",
    ),
    (
        "run1920",
        3180,
        "the eighth battery's row 38 with a packet at 3180 (item 4921): Objects::process_all, \
         come_out re-seats the Citizen 0/19 three times, the third on 0/1 at the Farm's point \
         (619be7), so the lone arm's sweep counts it at (11064, 10872); no word walks it",
    ),
    (
        "run1948",
        9357,
        "the eighth battery's row 98 with a packet at 9357 (item 4959): produce_tech(555) picks \
         2/2051 at 3,000,000 over 2/2029 at 2,000,000 and get_first_library answers 2029, \
         where queue_up sends the research; no word walks it",
    ),
    (
        "run1959",
        9782,
        "the eighth battery's row 98 with a packet at 9782 (item 4987): produce_building(446, \
         2004) scores the Redoubt's (18, 12) at 560168, its +0x10 byte -2 taking the x 8, over \
         (16, 8)'s 35240; no word walks it",
    ),
    (
        "run1961",
        2785,
        "the second battery's row 110 with a packet at 2785 (item 4990): gain_tech(568) on the \
         Russian who=2 runs the Civic-4 arm with ATTRITION3's preq Patriotism unheld, att 4, \
         and gains Patriotism after it at 6df620; no word walks it",
    ),
    (
        "run1962",
        9466,
        "the ninth battery's row 86 with a packet at 9466 (item 4992): find_leader answers 1/145 \
         on every call, categorize's water arm leads with 1/88, and add_group_move_order takes \
         list[form+0x34]; built, row 86 whole, so no word walks it",
    ),
    (
        "run1965",
        22560,
        "the tenth battery's row 136 with a dead packet at 22560 (item 4994): the tracer's \
         5,000 ms copy budget landed 587 of about 844 MB; run1965b is its successor; nothing \
         reads it",
    ),
    (
        "run1965b",
        22561,
        "the tenth battery's row 136 with a packet at 22561, the first parted state (item \
         4994): who=2's Tower 2/2031 stands at (5760, 28800) in the Lumbermill 2/2026's city \
         where ours puts it at (9600, 34944) beside the Senate 2/2025; no word walks it",
    ),
    (
        "run1966",
        2489,
        "the tenth battery's row 96 with a packet at 2489 (item 4997): the original's world \
         line parts from ours on two bytes, tile (148, 44)'s BAD_PATH and cell 697's bad, the \
         Chinese Town's remask; no word walks it",
    ),
    (
        "run1967",
        22560,
        "the tenth battery's row 136 with a packet at 22560, the deciding tick's input (item \
         4999): step4.py on produce_building for who=2's Tower scores (12, 45) 12753 under the \
         near-Tower eighth and keeps (7, 37); no word walks it",
    ),
    (
        "run1968",
        3604,
        "the tenth battery's row 96 with a packet at 3604 (item 5001): the Bomber 1/105's \
         bomb, ammo record 0's launch_y 28723 against ours' 28724, and piece 254's ten launch \
         keys swept at 361 headings; no word walks it",
    ),
    (
        "run1973",
        12991,
        "the tenth battery's row 96 with a packet at 12991, the deciding tick's input (item \
         5006): step4.py over the tick's three halves finds find_building's tower 2/2021 \
         under do_forming and army 0's siege arm; no word walks it",
    ),
    (
        "run1992",
        6909,
        "the eleventh battery's row 41 with a packet at 6909, the deciding tick's input (item \
         5024): step4.py on the Bark 1/36's process values the Merchant Fleets 2/162 and 2/92 \
         both at 152,320, compare_target's hit-point gate on the type's attack; no word walks it",
    ),
    (
        "run2031",
        7361,
        "the thirteenth battery's row 57 with a packet at 7361 (item 5043): get_position.py's \
         entries for piece 2122, the Armed Caravan's (4, 0, 0) node (-0.04, 0.59) its turret \
         bears from; no word walks it",
    ),
    (
        "run2030",
        13126,
        "the eleventh battery's row 81 with a packet at 13126 (taken by item 5052, item 5054's \
         packet): Build::find_target's search on who 2's city 2/2042, 1/83 against 1/116; no word \
         walks it",
    ),
    (
        "run2058",
        10496,
        "the thirteenth battery's row 57 with a packet at 10496 (item 5068): the Spy 2/203's \
         Bribe on 1/192, paid in do_cast, re-read to the barge 1/180 by get_inside, refused by \
         is_valid_target and handed back; no word walks it",
    ),
    (
        "run2230",
        2636,
        "the eighteenth battery's row 52 with a packet at 2636, the deciding tick's input (item \
         5111): step4.py over Objects::process_all watches tile (143, 84) take BAD_PATH from \
         set_blocked_at's neighbour arm under Build::close's re-mask of who=3's city; no word \
         walks it",
    ),
    (
        "run2266",
        8889,
        "the eighteenth battery's row 112 with a packet at 8889, the blow's own tick (item \
         5127): step4.py over Objects::process_all then inc_time watches who=5's cast_bribe \
         swap 2/130 and Unit::close clear its decoy bit before its round strikes 5/122; no word \
         walks it",
    ),
    (
        "run2268",
        3152,
        "the eighteenth battery's row 132 with a packet at 3152, the deciding tick's input (item \
         5128): step4.py over Objects::process_all and inc_time watches who 5's Shipyard 5/2028 \
         take eject_pending from do_damage's dock arm under the dead Mig 1/117's crash round; no \
         word walks it",
    ),
    (
        "run2272",
        3464,
        "the eighteenth battery's row 132 with a packet at 3464, the deciding tick's input (item \
         5130): who 6's Citizen 6/36 leaves the Oil Platform 6/2031 aboard a new Freighter 6/247 \
         on that tick (come_out's oil-platform arm); step4.py over Objects::process_all stops in \
         find_upath before the caller; no word walks it",
    ),
    (
        "run2283",
        3562,
        "the nineteenth battery's row 80 with a packet at 3562 (item 5134): get_position.py's \
         entries and pivot cells for piece 148, the Royal Mameluke's two CHAR_ATTACKWALK keys \
         (parked 4559a); no word walks it",
    ),
    (
        "run2319",
        5137,
        "the nineteenth battery's row 40 with a packet at 5137 (item 5153): step4.py over \
         Build::find_target on who 4's capital 4/2000 reads get_damage's attack 90 and \
         BuildData::attack's General counted as the Goths' graft 0x39; no word walks it",
    ),
    (
        "run2332",
        5338,
        "the eighteenth battery's row 132 with a packet at 5338, the parting tick's input (item \
         5158): step4.py over Army::process on who 6's army 7 reads normalize count army 10's \
         shared group 415 to num_standard 3, release_mustering let it go, and do_transporting's \
         find_target draw and close it; no word walks it",
    ),
    (
        "run2339",
        8039,
        "the nineteenth battery's row 40 with a packet at 8039 (item 5165): step4.py over \
         Build::process on who 5's 5/2073 runs the city capture that hands it to who 1 as \
         1/2042, and Objects::process_all never sets the Granary 2/2042's 0x100 or 0x4000; \
         no word walks it",
    ),
    (
        "run2342",
        6404,
        "the eighteenth battery's row 132 with a packet at 6404, the repair charge's price \
         (item 5168): step4.py over TypeData::get_cost on 0x21d for who 5 answers 2720, its \
         wonder counters held 2, unbuilt 0, team 4, so has_unbuilt_wonder's has_wonder half \
         makes the count 8; no word walks it",
    ),
    (
        "run2382",
        6582,
        "the twenty-first battery's row 65 with a packet at 6582, army 4's charge (item \
         5200): step4.py over Objects::process_all then Objects::inc_time names who 6's \
         group 387's one Group::action_attack, finish_insert's re-issue of its leader 6/14's \
         copied ATTACK on 1/46 (uid 323, dead); no word walks it",
    ),
    (
        "run2365",
        4957,
        "the twentieth battery's row 30 with a packet at 4957, who 2's site refused (item \
         5184): step4.py with a hook at 006e250c reads enemy_object_in_cell walking cell \
         (11, 52)'s object chain to who 4's dead 4/29; the lane filed it with no section in \
         docs/RUNS.md, so no tree counted it until the pass of 2026-12-11 headed it \
         (DECISIONS 183 §7); no word walks it",
    ),
    (
        "run2386",
        11123,
        "the twenty-first battery's row 65 with a packet at 11123, who 4's 4/284 (TI 136) \
         retargets (item 5203): step4.py with a hook on Unit::kill_current_order names \
         Unit::change_target from Unit::do_move's captain retarget, from 7/38 to near's \
         7/116, the number's holder uid 647; no word walks it",
    ),
    (
        "run2393",
        9706,
        "the twenty-first battery's row 45 with a packet at 9706, who 5's 5/235 (TI 133) \
         retargets (item 5208): step4.py with a watch on its head AttackOrder names \
         add_attack_order writing the group's 2/82 (uid 114) and then Unit::fight+0xaea and \
         +0xb17 writing the re-search's 2/40 (uid 67) over it; no word walks it",
    ),
    (
        "run2423",
        6582,
        "the twenty-third battery's row 103 with a packet at 6582, cell (82, 37)'s block \
         (item 5224): step4.py with a watch on its body names the galleon 5/70's move_unit \
         setting column 1313 and the Battleship 5/84's birth clearing it from the reused \
         figure's point (1306, 601), size 7; no word walks it",
    ),
    (
        "run2468",
        5610,
        "the twenty-seventh battery's row 26 with a packet at 5610, group 356's attack order \
         (item 5259): step4.py with a hook on Group::action_attack names Army::engagement+0x2e9 \
         re-issuing who 5's army 1 the dead unit 1/92 (uid 130); no word walks it",
    ),
    (
        "run2538",
        2,
        "the thirty-second battery's row 19 with a packet at 2, seat 0's Woodcutter's Camp \
         (item 5371): step4.py on Build::update_max_gatherers writes 0 for it and 5 for seat \
         1's, total_gather_access 0 of 58 tiles, every cell seat 6's; no word walks it",
    ),
    (
        "run2817",
        2,
        "a fresh game with a varied rise2.ini and a packet at 2, F04 on the oracle host \
         (item 5422): click_drag.py --held reads the console's ClickDrag fields (-12, 30, 0, 9) \
         off it; a client fidelity row's, not a checksum line's; no word walks it",
    ),
    (
        "run2820",
        2,
        "a fresh game with a rise2.ini of the forms run2817 left and a packet at 2, F04 on the \
         oracle host (item 5430): click_drag.py --held reads the console's ClickDrag fields \
         (2147483647, 11, 40, 6) off it; a client fidelity row's, not a checksum line's; no \
         word walks it",
    ),
    (
        "run2821",
        14317,
        "the thirty-third battery's row 29 with a packet at 14317, who 4's o 42's target \
         (item 5426): step4.py on Objects::process_all names 4/43's Group::target_opportunity \
         asking 4/42 on the slot's bit, its search agreeing with ours; no word walks it",
    ),
    (
        "run2822",
        50,
        "the value sweep's value 22 (STARTING_TOWN 0) with a packet at 50, who 6's pool \
         (item 5443): ticks 50 and 51 under step4.py name the script's citizen_repair_order \
         pushing each Citizen into a record of its own; a sweep leaf's, no word walks it",
    ),
    (
        "run2824",
        5347,
        "the thirty-fourth battery's row 42 with a packet at 5347, who 7's armies 0 and 3 \
         on record 448 (item 5453): ticks 5347 and 5348 under step4.py name army 0's \
         Army::process merge walking the record into army 1's full group 451; no word walks it",
    ),
    (
        "run2880",
        4528,
        "run1164's line with the resources strip closed on 4510 (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2880b",
        4528,
        "run1164's line with the strip's three buttons clicked, flags 5 (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2881",
        4528,
        "run1164's line with the strip's market open (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2924",
        4528,
        "run2881's line held on the packet's frame for its photograph, the market open (item 5595): \
         the strip's picture, not its bytes, is read by driven::grid; no word walks it",
    ),
    (
        "run2925",
        4528,
        "run2882's line held on the packet's frame for its photograph, the infrastructure open \
         (item 5598): no word walks it",
    ),
    (
        "run2939",
        1200,
        "run1164's lobby with four Citizens garrisoned and four queued, held for its photograph, \
         the bar open (item 5605): no word walks it",
    ),
    (
        "run2940",
        1200,
        "run2939's game with the bar closed, held for its photograph (item 5605): \
         no word walks it",
    ),
    (
        "run2882",
        4528,
        "run1164's line with the strip's infrastructure open (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2883",
        1090,
        "run1575's line with the bar closed on 1084, nobody selected (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2883b",
        4528,
        "run1164's line with the bar closed under a city (item 5554): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2886",
        4528,
        "run1164's line with the score list at stat_mode 0 (item 5555): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2887",
        4528,
        "run1164's line under VICTORY 4, the time limit's clock up (item 5555): \
         its grid read by driven::grid; no word walks it",
    ),
    (
        "run2906",
        14001,
        "the thirty-ninth's row 2024 past its parting (item 5568): the nodes of \
         pieces 575 and 4234 and 4234's walk entries are read off it; no word walks it",
    ),
];

/// **The takes' packets** (item 4159, step VII-b2): held by a take's walk
/// (`diff::diplomacy_take`), which stages a computer's decision off the
/// record, so no scoreboard line counts them (`docs/DECISIONS.md` entry
/// 132 §1) and [`PINNED`] does not hold them. `(run, logger frame, the
/// take, the length its staged walk is whole to)`.
pub(super) const TAKES_HELD: &[(&str, i64, &str, i64)] = &[
    ("run1575", 1090, "the diplomacy take (1099 computed)", 1150),
    ("run1629", 1190, "the attack deal's take (item 4298)", 1300),
    (
        "run1645",
        1000,
        "the reseated taunt's take (item 4313)",
        1100,
    ),
];

/// The census's counts: `(packets on disk, held by a word's walk, by a
/// chapter's, by a melee's, by the minted walk, by a take's, not held)`.
// Item 4206: (108, …, 1) → (109, …, 2), run1575's packet at 1090 named.
// Item 4159, step VII-b2: run1575's packet held by its take, (…, 1, 1).
// Item 4256: run1603's packet at 6860 named, not held, (110, …, 2).
// Item 4272: run1612's packet at 3294 named, not held, (111, …, 3).
// Item 4159's eighth residue: run1608's packet at 2553 named, not held, (112, …, 4).
// Item 4277: run1615's at 6865 and run1615b's at 6869 named, not held, (114, …, 6).
// Item 4300a: run1640's packet at 6079 named, not held, (115, …, 7).
// Item 4298: run1629's packet at 1190 held by its take, (116, …, 2, 7).
// Item 4313: run1645's packet at 1000 held by its take, (117, …, 3, 7).
// Item 4354: run1655's at 5621 and run1655b's at 5496 named, not held, (119, …, 9).
// Item 4358: run1665's packet at 3294 named, not held, (120, …, 10).
// Item 4374: run1667's packet at 5667 named, not held, (121, …, 11).
// Item 4433: run1715's packet at 3294 named, not held, (122, …, 12).
// Item 4583: run1800's packet at 1563 named, not held, (123, …, 13).
// Item 4590: run1803's packet at 2685 named, not held, (124, …, 14).
// Item 4612: run1814's and run1814b's at 3294 named, not held, (126, …, 16).
// Item 4619: run1816's packet at 3955 named, not held, (127, …, 17).
// Item 4628: run1819's packet at 2375 named, not held, (128, …, 18).
// Items 4641–4648: five sample packets named, (133, …, 23).
// Item 4654: run1830's at 2963 and run1830b's at 2964 named, not held, (135, …, 25).
// Item 4609: run1832's at 3357 named, not held, (136, …, 26).
// Item 4717: run1845's packet at 3715 named, not held, (138, …, 28).
// Item 4777: run1852's packet at 4582 named, not held, (139, …, 29).
// Item 4815: run1854's packet at 10437 named, not held, (140, …, 30).
// Item 4792: run1853's packet at 5182 named, not held, (141, …, 31).
// Item 4836: run1855's dead packet and run1855b's at 6397 named, not held, (143, …, 33).
// Item 4823: run1856's packet at 5188 named, not held, (144, …, 34).
// Item 4839: run1858's packet at 4950 named, not held, (145, …, 35).
// Item 4853: run1857's dead packet and run1857b's at 17341 named, not held, (147, …, 37).
// Item 4857: run1859's packet at 5757 named, not held, (148, …, 38).
// Item 4883: run1892's packet at 3294 named, not held, (149, …, 39).
// Item 4887: run1893's packet at 3294 named, not held, (150, …, 40).
// Item 4903: run1899's, run1900's and run1913's at 3294 named, not held, (153, …, 43).
// Item 4921: run1920's packet at 3180 named, not held, (154, …, 44).
// Item 4926: run1923's, run1923b's and run1923c's at 3294 named, not held, (157, …, 47).
// Item 4931: run1935's and run1936's at 3294 named, not held, (159, …, 49).
// Item 4961: run1947's at 3294 named, not held, (160, …, 50).
// Item 4959: run1948's packet at 9357 named, not held, (161, …, 51).
// Item 4987: run1959's packet at 9782 named, not held, (162, …, 52).
// Item 4990: run1961's packet at 2785 named, not held, (163, …, 53).
// Item 4994: run1965's dead packet at 22560 and run1965b's at 22561 named, not held, (165, …, 55).
// Item 4992: run1962's packet at 9466 named, not held, (166, …, 56).
// Item 4997: run1966's packet at 2489 named, not held, (167, …, 57).
// Item 4999: run1967's packet at 22560 named, not held, (168, …, 58).
// Item 5001: run1968's packet at 3604 named, not held, (169, …, 59).
// Item 5006: run1973's packet at 12991 named, not held, (170, …, 60).
// Item 5024: run1992's packet at 6909 named, not held, (171, …, 61).
// Item 5043: run2031's packet at 7361 named, not held, (172, …, 62).
// Item 5052: run2030's packet at 13126 named, not held, (173, …, 63).
// Item 5068: run2058's packet at 10496 named, not held, (174, …, 64).
// Item 5111: run2230's packet at 2636 named, not held, (175, …, 65).
// Item 5127: run2266's packet at 8889 named, not held, (176, …, 66).
// Item 5128: run2268's packet at 3152 named, not held, (177, …, 67).
// Item 5130: run2272's packet at 3464 named, not held, (178, …, 68).
// Item 5134: run2283's packet at 3562 named, not held, (179, …, 69).
// Item 5153: run2319's packet at 5137 named, not held, (180, …, 70).
// Item 5158: run2332's packet at 5338 named, not held, (181, …, 71).
// Item 5165: run2339's packet at 8039 named, not held, (182, …, 72).
// Item 5168: run2342's packet at 6404 named, not held, (183, …, 73).
// Item 5200: run2382's packet at 6582 named, not held, (184, …, 74).
// The pass of 2026-12-11: item 5184's run2365 packet at 4957 named, not held, (185, …, 75).
// Item 5203: run2386's packet at 11123 named, not held, (186, …, 76).
// Item 5208: run2393's packet at 9706 named, not held, (187, …, 77).
// Item 5224: run2423's packet at 6582 named, not held, (188, …, 78).
// Item 5259: run2468's packet at 5610 named, not held, (189, …, 79).
// Item 5371: run2538's packet at 2 named, not held, (190, …, 80).
// Item 5422: run2817's packet at 2 named, not held, (191, …, 81).
// Item 5426: run2821's packet at 14317 named, not held, (192, …, 82).
// Item 5430: run2820's packet at 2 named, not held, (193, …, 83).
// Item 5443: run2822's packet at 50 named, not held, (194, …, 84).
// Item 5453: run2824's packet at 5347 named, not held, (195, …, 85).
// Item 5554: run2880's, run2880b's, run2881's, run2882's and run2883b's at 4528 and run2883's
// at 1090 named, not held, (201, …, 91).
// Item 5555: run2886's and run2887's at 4528 named, not held, (203, …, 93).
// Item 5568: run2906's at 14001 named, not held, (204, …, 94).
// Item 5595: run2924's at 4528 named, not held, (205, …, 95).
// Item 5598's photograph: run2925's at 4528 named, not held, (206, …, 96).
// Item 5605's photographs: run2939's and run2940's at 1200 named, not held, (208, …, 98).
// The pass of 2026-12-29, morning: run3073's at 1190, run1629's taken again, named, not held, (209, …, 99).
const CENSUS: (usize, usize, usize, usize, usize, usize, usize) = (209, 87, 7, 12, 1, 3, 99);

/// Every held packet's `(run, logger frame, game, the length its walk is
/// whole to)`: a word's, a chapter's and the minted one.
fn every_held() -> Vec<(&'static str, i64, &'static str, i64)> {
    HELD.iter()
        .copied()
        .chain(CHAPTERS_HELD.iter().copied())
        .chain(MELEES_HELD.iter().copied())
        .chain(std::iter::once((
            MINTED.0,
            MINTED.1,
            "the minted game",
            24_000,
        )))
        .collect()
}

/// **Every packet on disk is wired to its game and frame, or named**
/// (item 4188, `docs/CHECKSUM.md` §23.1): the held, the minted and the
/// not-held name each run once, a held packet's frame is inside its word's
/// pinned length, and — on a machine with them — the packets under
/// `RON_GOLDEN_DIR` are exactly these runs, each instrument values file
/// naming the frame the table does.
#[test]
fn every_packet_is_wired_to_its_game_or_named() {
    let held = every_held();
    let mut runs: Vec<&str> = held.iter().map(|h| h.0).collect();
    runs.extend(TAKES_HELD.iter().map(|t| t.0));
    runs.extend(NOT_HELD.iter().map(|n| n.0));
    let mut sorted = runs.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), runs.len(), "a run named twice");
    assert_eq!(
        (
            runs.len(),
            HELD.len(),
            CHAPTERS_HELD.len(),
            MELEES_HELD.len(),
            1,
            TAKES_HELD.len(),
            NOT_HELD.len()
        ),
        CENSUS,
        "the census's counts"
    );
    for (run, frame, game, length) in held.iter().chain(TAKES_HELD) {
        assert!(frame <= length, "{run}: {frame} past {game}'s {length}");
    }
    let frames: std::collections::BTreeMap<&str, i64> = held
        .iter()
        .map(|h| (h.0, h.1))
        .chain(TAKES_HELD.iter().map(|t| (t.0, t.1)))
        .chain(NOT_HELD.iter().map(|n| (n.0, n.1)))
        .collect();
    let root = std::env::var("RON_GOLDEN_DIR")
        .unwrap_or_else(|_| format!("{}/ron-golden", std::env::var("HOME").unwrap_or_default()));
    // The tree's packets, not the machine's: a packet another worktree
    // filed and this tree's `docs/RUNS.md` does not head is skipped and
    // named (`crate::corpus`, the pass of 2026-11-13).
    let ledger = crate::corpus::Ledger::of_tree();
    let Ok(listed) = crate::corpus::listed(root.as_ref(), ledger, crate::corpus::is_packet) else {
        eprintln!("skipping the disk's half: no {root} (RON_GOLDEN_DIR)");
        return;
    };
    let on_disk = listed.kept;
    // Step H's packets of the minted game (item 4214) are held by
    // `diff::checksum_frames`, each on a line's first parting, and are not
    // step P's: the disk is the census's and theirs, each named once.
    let minted: std::collections::BTreeSet<&str> = super::super::checksum_frames::MINTED_PACKETS
        .iter()
        .map(|p| p.0)
        .collect();
    for run in &minted {
        assert!(
            on_disk.iter().any(|d| d == run),
            "{run}: a minted packet checksum_frames holds is on disk"
        );
    }
    assert_eq!(
        on_disk
            .iter()
            .map(String::as_str)
            .filter(|d| !minted.contains(d))
            .collect::<Vec<_>>(),
        sorted,
        "the packets on disk are the census's and checksum_frames'"
    );
    let mut read = 0;
    for (run, frame) in &frames {
        if let Some((logged, _)) = packet_stream(run) {
            assert_eq!(logged, *frame, "{run}: the values file's logger frame");
            read += 1;
        }
    }
    eprintln!(
        "{} packets on disk, {read} with the instrument's stream",
        on_disk.len()
    );
}

/// **The score**: `(packets compared, lines agreeing, lines counted)` summed
/// over [`PINNED`], a line counted when either side walks a range of it
/// (`docs/DECISIONS.md` entry 120 §2). The queue's `Checksum:` clause.
/// 147 at item 4188; **150** at item 4205, the 41 packets of the 30 words
/// that hold lockstep from the built start walked from it: run958b's world
/// line (7,291 ranges, 3,748 parting → 0), and run1237's and run1382's
/// cities lines (27 ranges, 1 → 0; 20 ranges, 1 → 0). **153** at item
/// 4208, the 38 packets of the 24 East Indies words walked from the built
/// start once its whales carry their piece: run1161's builds line (520
/// ranges, 13 parting → 0) and world line (8,850 ranges, 4,860 → 0), and
/// run1385p's cities line (27 ranges, 2 → 0). **280 of 1,053** at item
/// 4209, the taken box's `Item::close` (`docs/GOODY.md` §4): the items line
/// agrees on 102 of 102 packets, 11 before (on run1186b (105, 110, 25) →
/// (105, 105, 0): box 2, taken on frame 1134, is walked no more), and the
/// five where theirs walks no box leave the count (run1217, run865, run882b,
/// run883b and run959, (0, 35, 35) → (0, 0, 0)); the world line agrees on
/// 39 of 107, 3 before (run1186b (7361, 7361, 1) → 0, its one range record
/// 1787's `down` ours −3 theirs −1, `down_who` 2 both). **285** at item
/// 4222, a queue's vacated slots walked as the array holds them, a removed
/// last entry's `job_counter` zeroed and the tech arm's unqueue after
/// `gain_tech` (`docs/PRODUCTION.md` "The queue record"): the builds line
/// agrees on run1247 (1692 ranges, 27 parting → 0), run893b (709, 7 → 0),
/// run958b (455, 2 → 0), run984b (789, 7 → 0) and run984c (827, 8 → 0), and
/// parts on fewer ranges on 92 more, none on more. **314** at item 4226,
/// the units and guys lines walking slots 0 to 8 as
/// `CheckSums::check_units@009371d0` and `check_guys@00937430` do, so a
/// bird (slot 9) is on neither: on 106 of the 107 the guys line's ranges
/// are now the stream's count, and it agrees whole on 28 (run1161's
/// (924, 994, 70) → (924, 924, 0) among them); the units line agrees on
/// run1161 (2760 ranges, 205 parting → 0). **318** at item 4228, a unit's
/// path stack walking the `size` it grew to (`sim::orders::PathStack`):
/// the units line agrees on run893b (2652 ranges, 6 parting → 0), run958b
/// (490, 1 → 0), run1186b (1060, 10 → 0) and run1383 (2933, 13 → 0), and
/// parts on fewer ranges on 92 more. On run1460 it parts on 2 more (1872 →
/// 1874), three ranges of the units ours walks out of step with theirs (ours
/// 2,275 ranges, theirs 2,380: our `1/10`, `2/6`, `2/8` against their `1/8`,
/// `2/3`, `2/5`) against the one aligned range now agreeing (`0/2`, 30).
/// **421** at item 4229: the cities line agrees on 77 more packets
/// (`City::new_caravan`'s bit, the partner's index in its owner's cities)
/// and the goods line on 30 more (`Animal::work`'s herd arm); the goods
/// line parts on one more range on four, run1484, run1487, run1496 and
/// run839, each a walk whose units line already parts on most of its
/// ranges (a named regression, `docs/journal/2026-11-14-item-4229.md`).
/// **422** at item 4238, an age's seating writing each figure's `last`:
/// the guys line agrees on run1236 (2070 ranges, 33 parting → 0), and
/// parts on fewer on run1238c (7 → 1) and run1264b (20 → 12); the units
/// line parts on fewer on run1236 (149 → 116) and run1238c (4079 → 4073).
/// **425** at item 4244, a mine keeping `MiningList::mtn`/`cliff`: the
/// builds line agrees on run1237 (1650 ranges, 1 parting → 0), run1383
/// (1184, 1 → 0) and run1186b (1164, 1 → 0), and parts on fewer on 78 more
/// packets and run1575's take (27 → 26), none on more: 154 ranges fewer
/// over 82 rows.
/// **433** at item 4253, a scholar's seating setting its figure's angle
/// (`Unit::go_inside@0061a2e0`'s `set_angle(0, _, 1)`): the guys line
/// agrees on eight more packets — run985b (1 → 0), run1007b (5 → 0),
/// run1001d (1 → 0), run954b (4 → 0), run991d (4 → 0), run1263 (5 → 0),
/// run1224b (7 → 0), run959 (14 → 0) — and parts on fewer on nine
/// (run1266c 21 → 9, run882b 33 → 26, run883b 31 → 24, the most); the
/// units line parts on fewer on seven (run959 3128 → 3114, the most).
/// **446** at item 4255, `equals_group`'s `get_num` zeroing an emptied last
/// slot's `ox`/`oy`: the groups line agrees on 13 more packets (run1457,
/// run1460, run1459, run1417, run1420, run1438, run1440, run1451, run1237,
/// run1263, run1361, run1224b, run1304) and parts on fewer on 27 more, none
/// on more: 55 ranges fewer over 40 rows.
/// **452** at item 4257, the garrison chain's order
/// (`Object::insert_inside@00647e90` appends at the bottom): the builds
/// line agrees on six more packets — run912e (2 → 0), run1007b (4 → 0),
/// run943c (2 → 0), run991d (2 → 0), run959 (2 → 0), run954b (2 → 0) —
/// and 40 rows fall, none rises (units on ten, run1011b 1854 → 1830 the
/// most).
/// **453** at item 4260, a trackless crew figure's `last_angle` read after
/// guy 0's turn (`Guy::do_turn@005d97a0`): the guys line agrees on run1254c
/// (2 → 0); no other row moved.
/// **455** at item 4262, a wonder's `BuildData::wonder` its entry in its
/// owner's wonder list (`Build::activate@00623e20`'s store of
/// `Wonders::init_wonder@0073c860`): the builds line agrees on run1305b
/// (2 → 0) and run1235b (1 → 0), and parts on fewer on 27 more, none on
/// more: 63 ranges fewer over 29 rows, all in the builds slot.
/// **458** at item 4298, `hire_stamp`, `hire_who` and `tributes` on the
/// line (`hire_who`'s −1 per slot, `Leader::init`'s fill, emitted): the
/// leaders line agrees on run1562 (267 ranges, 2 parting → 0), run984b
/// (271, 2 → 0) and run984c (271, 2 → 0), and parts on fewer on 78 more
/// (73 by one range, 5 by two), none on more: 89 ranges fewer over 81
/// rows, all in the leaders slot. Each of the three agrees with leaves still
/// held, at their reset on both sides.
/// **466** at item 4324, `resources_controlled` (`+0x850`) the census's
/// bit count of `rare` (`plan_strategy`'s inlined `BitMask<44>::count`;
/// it wrote 0): the leaders line agrees on run1001d, run1007b, run1011c,
/// run1011d, run1011e, run1015b, run985b and run991d (271 ranges, 1 → 0
/// each), and parts on one range fewer on 23 more, none on more: 31
/// ranges fewer over 31 rows, all in the leaders slot.
/// **467** at item 4328, `reg_unpack_merch` (`+0x5d4`) leaving a packed
/// merchant out (`plan_strategy:654`–`660`; it counted every merchant):
/// the leaders line agrees on run973g (271 ranges, 1 → 0), and parts on
/// one range fewer on 38 more, none on more: 39 ranges fewer over 39
/// rows, all in the leaders slot.
/// **482** at item 4332, `Unit::think`'s citizen bit (`leader_flags &
/// 0x80000`) emitted: the leaders line agrees on 15 more packets (run954b,
/// run1011b, run1155c, run1186b, run1220b, run1237, run1254c, run1268,
/// run1305b, run1323b, run1351, run1355, run1357, run1381, run1383), and
/// parts on fewer ranges on 32 more, none on more: 50 ranges fewer over 47
/// rows, all in the leaders slot.
/// Item 4348: lines agreeing 482 → 499 of 1,053: gaia's angles from the
/// start dump, the `guys` line whole on seventeen packets.
/// Item 4363: chapter 94 adds the occupied deaths line (16 of 16 ranges).
/// Item 4365 adds 43 whole occupied ammo lines and six whole casualty lines.
/// Item 4366 adds four whole units lines and nine whole builds lines.
/// Item 4368 adds 22 whole casualty lines.
/// Item 4369 adds six whole casualty lines.
/// Item 4370 closes the last two newly emitted casualty lines.
/// Item 4372 adds 16 whole building lines from fort, well and platform slots.
/// **651** at item 4400, the `leader_flags` bits the crate held and the
/// line left out (`docs/CHECKSUM.md` §23.8): the transport level's
/// `0x700`, the jammer pair `0x20000`/`0x40000`, the bonus bits `0x800`,
/// `0x1000`, `0x2000`, Ambush's `0x4000` and Forced March's `0x8000`. The
/// leaders line agrees on 43 more packets and parts on fewer ranges on 24
/// more, none on more: 104 ranges fewer over 67 rows, all in the leaders
/// slot.
/// **659** at item 4396: eight whole units lines (the captain mirror's retarget kept
/// in the order: run985b, run1011c, d, e, run1015b, run1001d, run946, run954b).
/// **661** at item 4397: run1381's builds line (`Setup::reinit_game_units`,
/// a start building's `z`) and run854's leaders line (`oil_patches`, the
/// start's walk leaving the oil to `compute_all_territory`).
/// **662** at item 4404: run1011e's ammo line (a gone target's `whom`/`ox`
/// kept on the round until `Ammo::do_damage`), the packet whole on all
/// twelve.
/// **677** at item 4411: 15 whole guys lines, a unit inside something
/// taking `last_z = z` (`Unit::process@00610bc0`'s `inside_up >= 0` arm,
/// `docs/CHECKSUM.md` §23.9); the guys line parts on fewer ranges on 12
/// more packets and the units line on 22, none on more.
/// **690** at item 4412: thirteen whole builds lines (a detector building's
/// `SubObjectData::flags & 0x40`, `Object::init`'s `DETECT`: run1217,
/// run1221, run1224b, run1236, run1238c, run1263, run1264b, run1266c,
/// run1294, run1296, run1327, run1361, run985b).
/// **773** at item 4436: run1381's and run1220b's world lines whole (the
/// Chinese village a Large City before its start, its third behind-ring
/// marked).
/// **784** at item 4441: eleven whole world lines (run1437, run1355,
/// run1155c, run1419b, run1351c, run1351, run1417, run1420, run1424,
/// run1169, run1382) and 22 more parting on fewer world ranges, none on
/// more: `BuildType::mask_me` walks a footprint column by column, so
/// `BAD_PATH` stays on the corners the original leaves it on.
/// **786** at item 4430: run1351's and run1426b's guys lines whole, and
/// their units lines one and two ranges fewer: a `sim::data::pivot`
/// `SAME_AS` piece keeps its own `RData +0x88`, so the A7V's 192 and the
/// `CHURCHILLDES`'s 195 bear their turrets from the node at 0.9.
/// **803** at item 4443: nineteen whole units lines (run1355, run1381,
/// run1220b, run1254c, run1419b, run1351c, run1417, run1323b, run1007b,
/// run1237, run1424, run1332a, run991d, run1305b, run854, run1385p, run959,
/// run1357, run1382) and 42 more parting on fewer units ranges, none on
/// more: the units line folds `cavarch_o` −2, `Unit::cavarch_fight`'s
/// `0xfffe`, which the sim held as `cavarch_idle`.
/// **806** on item 4430's tip: run1351's and run1426b's guys lines whole
/// (4430), and run1426b's units line too, whose last ranges were 4430's
/// turrets and 4443's `cavarch_o`; run1351's units line parts on one.
/// **815** on item 4450's tip (+2): run1235b's and run1320b's cities lines
/// whole, `City::calc_gather`'s enhancer bytes kept to the reassembly.
/// **816** at item 4448, on 815's tip: run1263's units line whole and
/// run1224b's parting on one range fewer: `detect_unit_collision`'s guard
/// arm runs `update_action` on the blocker, so a bumped guard's
/// `dest_angle` takes its turn.
/// **817** on item 4453's (+1): run1296's guys line whole, a push after the
/// pushed unit's walk leaving `guy_flags & 2`.
/// **823** at item 4455 (+6): the builds lines of run1325c, run1324c,
/// run1169, run1385p, run1293 and run1304 whole, and six more packets'
/// parting on fewer builds ranges, none on more:
/// `check_orphaned_buildings` marks a computer's site with no builder and
/// no recruit (`build_masks |= 0x2000`), and `BUILD_AT`'s swarm clears it.
/// **844** at item 4461 (+1, on 4468's 843): run1437's guys line whole, a
/// military type's gender piece named `-PACKED`, so the Assault Marines'
/// `-FEMALE` entry is no piece (`docs/CHECKSUM.md` §23.13).
/// **847** at item 4476 (+3): the units lines of run1224b, run1351 and
/// run1361 whole, and eight more packets parting on fewer units ranges,
/// none on more: `cavarch_uid` is carried and kept past a dropped target.
/// **853** at item 4477 (+6): the groups lines of run854, run865, run882b,
/// run883b and run823 whole, the farmer's turn east toggling its group's
/// `facing` (`Unit::set_angle` whole, `docs/CHECKSUM.md` §23.14), and
/// run865's units line whole with item 4474's.
/// **881** at item 4480 (+28): the world lines of twenty-eight packets whole,
/// none on more ranges, run985b, run1224b, run1263 and run1327 whole with
/// them: a `DETECT` building lights `seen3` over its disc
/// (`Object::init`'s `has_objmask(0x2000000)` for a building too).
/// Item 4478: 881 -> 883, deaths whole on run785 and run865 (4 and 7
/// ranges parted before): the nuke strikes its units in
/// `Objects::find_units`' order.
/// Item 4481: 883 -> 886, groups whole on run1469, run1469b and run1472
/// (4 ranges each before): a plane-led group's move writes nothing.
/// Item 4491: 886 -> 892, units whole on run1420, run1437, run1570, run785,
/// run789 and run795, and seven more packets parting on fewer units
/// ranges: the units line walks a strafe's own ranges.
/// Item 4497: 897 -> 899, ammo whole on run882b and run883b (5 ranges
/// parted before on each, one body a round): a bomb's round carries its
/// pool slot's last `accuracy`.
/// Item 4499: 899 -> 908, leaders whole on run785, run789, run795, run810,
/// run823, run825, run865, run882b and run883b (`reg_gatherers` one range
/// each before): `reg_xport_peasants` is indexed without a bound, so a
/// rider bound for a sea region counts in `reg_gatherers`.
/// Item 4483: 908 -> 919, builds whole on run785, run789, run795, run810,
/// run823, run825, run854, run865, run882b, run883b and run1166 (one or
/// two ranges each before), and run1359, run1359b and run1359c 13 -> 12:
/// an AIRDEFENSE-line building finishes with `job_counter` `0x40000000`
/// (`Wall::activate@0063e4b0:54`).
/// Item 4505: 947 -> 948, units whole on run1304 (`507 9 gather_down` ours
/// -1, theirs 21 the one range left after item 4511): a gatherer chain is
/// one link a unit (`Build::add_gatherer@0062f640`).
/// The merge under item 4535 (4537's guided rounds, by its subject; not
/// bisected): 948 -> 950, ammo whole on run1487 and run1496.
/// Item 4592: 950 -> 951, cities whole on run1325c (two ranges before): a
/// city's `vans` stand in the order the links were made
/// (`ArrayBase<CaravanLink>::add@0046e550` appends).
/// Item 4660: 951 -> 955, units and guys whole on run1264b and run1320b
/// (two ranges and one before): a terraform rewrites only the heights
/// `Wall::init@0063e9b0`'s `update_z` walk refreshes, the chained land
/// units round the building (`docs/COLLISION.md` §3.3).
/// Item 4637: 955 -> 959, units whole on run1441, run1559b and run1564
/// (one range each before) and run1266c (two): the Aztec slayer's mark,
/// `unit_masks & 0x4000` (`take_damage@00652020`, `0x6529da`).
/// Item 4753: 959 -> 960, ammo whole on run1416 (one range before): a
/// round leaves from its figure's own point (`docs/COMBAT.md` §22.7).
/// Item 4854: 960 -> 962, builds and leaders whole on run1320b (two ranges
/// and one before): `get_cost`'s Versailles term halves `1/2005`'s epoch.
/// Item 4857: 962 -> 968, builds and leaders whole on run1359, run1359b and
/// run1359c (twelve ranges and two before each): Angkor Wat's quarter off
/// who=1's Barracks, Stable and Auto Plant units (`get_cost:313`–`:319`).
pub(crate) const PACKETS_SCORE: (usize, usize, usize) = (107, 1053, 1053);

/// The packets on disk, the census's first count: the `Checksum:` line's
/// `of` (`diff::floors::checksum_line`).
pub(crate) const PACKETS_ON_DISK: usize = CENSUS.0;

/// The pins' sum is [`PACKETS_SCORE`], and every held packet has its pin.
#[test]
fn the_packets_score_is_the_pins() {
    let mut runs: Vec<&str> = every_held().iter().map(|h| h.0).collect();
    runs.sort_unstable();
    let mut pinned: Vec<&str> = PINNED.iter().map(|p| p.0).collect();
    pinned.sort_unstable();
    assert_eq!(pinned, runs, "a pin a held packet");
    let (mut agree, mut counted) = (0, 0);
    for (_, _, lines) in PINNED {
        for &(theirs, ours, parted) in lines {
            if theirs > 0 || ours > 0 {
                counted += 1;
                agree += usize::from(parted == 0);
            }
        }
    }
    assert_eq!(
        (PINNED.len(), agree, counted),
        PACKETS_SCORE,
        "the packets' score"
    );
}

/// **The comparison can part** (item 4188): on run1161's packet (the
/// Russians at a held Modern age, East Indies, logger frame 4 — the
/// cheapest walk on disk) one bent byte of our items line parts on that
/// range alone; our walk one frame early or late is not the packet's
/// outcome and agrees on no more lines; and the same game's later packet,
/// run1165's frame 3719, against our frame 4 agrees on fewer.
#[test]
fn a_packet_s_comparison_can_part() {
    use crate::diff::russian_modern_pair::RUSSIAN_MODERN as G;
    let (Some((_, theirs)), Some((_, later))) =
        (packet_stream("run1161"), packet_stream("run1165"))
    else {
        eprintln!("skipping: no instrument stream for run1161 or run1165 (RON_PACKETS_DIR)");
        return;
    };
    let Some(pieces) = Pieces::read() else {
        return;
    };
    // The packet's own walk: the word holds from the built start since item
    // 4208, so its pin is the built start's.
    let Some((mut built, _)) = crate::diff::third::stand_up_built(G.long) else {
        return;
    };
    let agreeing = |o: &[LineOutcome]| o.iter().filter(|l| l.agrees()).count();
    let mut at = std::collections::BTreeMap::new();
    while built.sim.frame < 5 {
        built.tick();
        if built.sim.frame >= 3 {
            at.insert(built.sim.frame, our_lines(&built.sim, &pieces));
        }
    }
    let four = compare(&at[&4], &theirs);
    let pinned = PINNED
        .iter()
        .find(|p| p.0 == "run1161")
        .expect("run1161's pin");
    assert_eq!(pin_of(&four), pinned.2, "frame 4 is the packet's outcome");
    for f in [3, 5] {
        let off = compare(&at[&f], &theirs);
        assert_ne!(pin_of(&off), pinned.2, "frame {f} is not the packet's");
        assert!(
            agreeing(&off) <= agreeing(&four),
            "frame {f} agrees on more"
        );
    }
    let items = STATE_LINES.iter().position(|l| *l == "items").unwrap();
    assert!(four[items].agrees(), "the items line agrees on frame 4");
    let mut bent = at[&4].clone();
    bent[items].ranges[7].bytes[0] ^= 1;
    let p = parting(&bent[items], &theirs["items"]);
    assert_eq!(
        p.iter().map(|x| x.0).collect::<Vec<_>>(),
        [7],
        "the bent range alone"
    );
    let wrong = compare(&at[&4], &later);
    assert!(
        agreeing(&wrong) < agreeing(&four),
        "run1165's frame 3719 against our frame 4: {} lines agree",
        agreeing(&wrong)
    );
}

/// The pinned outcomes, one a packet, pinned as found first (item 4188).
pub(super) const PINNED: &[Pinned] = &[
    // Item 4218, the idle latch (`flags & 0x08`): units (1116, 1296, 309) -> (1116, 1296, 306).
    // Item 4226, a bird walked on neither line: units (1116, 1296, 306) -> (1116, 1116, 126), guys (382, 445, 99) -> (382, 382, 36).
    // Item 4228, a path stack's `size` its high water: units (1116, 1116, 126) -> (1116, 1116, 125).
    // Item 4348, gaia's angles from the start dump: units (1116, 1116, 125) -> (1116, 1116, 89), guys (382, 382, 36) -> (382, 382, 0).
    // Item 4728, a caster in range on an enemy holds `flags & 0x80`, which holds off the 32-frame `visible` clear: units (1116, 1116, 89) -> (1116, 1116, 88); range 163, record 7, `visible` (`myhits..launch_frames` byte 32) ours 0x00, theirs 0x02, as theirs now.
    // Item 4891, the chapter walked from its lobby's built start: units (1116, 1116, 88) -> (1116, 1116, 2), builds (517, 517, 13) -> (517, 517, 0), leaders (271, 271, 3) -> (271, 271, 1), world (7996, 7277, 4488) -> (7996, 7996, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4900, a golden line's group writes play: units (1116, 1116, 2) -> (1116, 1116, 0).
    (
        "ch94p",
        846,
        [
            (1116, 1116, 0),
            (517, 517, 0),
            (0, 0, 0),
            (0, 0, 0),
            (16, 16, 0),
            (538, 538, 0),
            (382, 382, 0),
            (271, 271, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (7996, 7996, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1284, 1426, 1224) -> (1284, 1426, 1222).
    // Item 4226, a bird walked on neither line: units (1284, 1426, 1222) -> (1284, 1266, 1080), guys (417, 473, 92) -> (417, 417, 36).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1284, 1266, 1080) -> (1284, 1266, 1079).
    // Item 4348, gaia's angles from the start dump: guys (417, 417, 36) -> (417, 417, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (1284, 1284, 90) -> (1284, 1284, 87).
    // Item 4891, the chapter walked from its lobby's built start: units (1284, 1284, 87) -> (1284, 1284, 1), builds (517, 517, 13) -> (517, 517, 0), leaders (271, 271, 3) -> (271, 271, 1), world (7994, 7275, 4482) -> (7994, 7994, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4900, a golden line's group writes play: units (1284, 1284, 1) -> (1284, 1284, 0).
    (
        "ch95pkt",
        1117,
        [
            (1284, 1284, 0),
            (517, 517, 0),
            (0, 0, 0),
            (0, 0, 0),
            (10, 10, 0),
            (538, 538, 0),
            (417, 417, 0),
            (271, 271, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (7994, 7994, 0),
        ],
    ),
    // Item 4205, the built start: units (2445, 2672, 1998) -> (2445, 2672, 1966); builds (2028,
    // 2028, 49) -> (2028, 2028, 36); world (7581, 7565, 4436) -> (7581, 7581, 20).
    // Item 4209, the box's `clear_down`: builds (2028, 2028, 36) -> (2028, 2028, 35); items (5, 110,
    // 107) -> (5, 5, 0); world (7581, 7581, 20) -> (7581, 7581, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2028, 2028, 35)
    // -> (2028, 2028, 5).
    // Item 4226, a bird walked on neither line: units (2445, 2672, 1966) -> (2445, 2367, 1742), guys (701, 806, 106) -> (701, 701, 1).
    // Item 4228, a path stack's `size` its high water: units (2445, 2367, 1742) -> (2445, 2367, 1733).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2445, 2367, 1733) -> (2445, 2376, 1454).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (2445, 2376, 1454) -> (2445, 2376, 1453).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2445, 2376, 1453) -> (2445, 2376, 1450).
    // Item 4244, a mine's `mtn`: builds (2028, 2028, 5) -> (2028, 2028, 3).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (701, 701, 1) -> (701, 701, 0).
    // Item 4257, the garrison chain's order: units (2445, 2376, 1450) -> (2445, 2376, 1439); builds (2028, 2028, 3) -> (2028, 2028, 1).
    // Item 4266, a guard order's walker: units (2445, 2376, 1439) -> (2445, 2421, 1413).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2445, 2445, 2) -> (2445, 2445, 0).
    (
        "run1001d",
        13760,
        [
            (2445, 2445, 0),
            (2028, 2028, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (544, 544, 0),
            (701, 701, 0),
            (271, 271, 0),
            (30, 30, 0),
            (5, 5, 0),
            (120, 120, 0),
            (7581, 7581, 0),
        ],
    ),
    // Item 4205, the built start: units (2939, 3438, 2660) -> (2939, 3438, 2627); builds (2417,
    // 2417, 58) -> (2417, 2417, 45); world (7537, 7521, 4313) -> (7537, 7537, 12).
    // Item 4209, the box's `clear_down`: units (2939, 3438, 2627) -> (2939, 3438, 2626); items (45,
    // 110, 83) -> (45, 45, 0); world (7537, 7537, 12) -> (7537, 7537, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2417, 2417, 45)
    // -> (2417, 2417, 5).
    // Item 4226, a bird walked on neither line: units (2939, 3438, 2626) -> (2939, 2828, 2137), guys (916, 1126, 215) -> (916, 916, 5).
    // Item 4228, a path stack's `size` its high water: units (2939, 2828, 2137) -> (2939, 2828, 2131).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2939, 2828, 2131) -> (2939, 2837, 1616).
    // Item 4234, a cast's three ranges walked: units (2939, 2837, 1616) -> (2939, 2840, 1600).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (2939, 2840, 1600) -> (2939, 2840, 1598).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (2939, 2840, 1598) -> (2939, 2843, 1618).
    // Item 4244, a mine's `mtn`: builds (2417, 2417, 5) -> (2417, 2417, 4).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (916, 916, 5) -> (916, 916, 0).
    // Item 4257, the garrison chain's order: units (2939, 2843, 1618) -> (2939, 2843, 1601); builds (2417, 2417, 4) -> (2417, 2417, 0).
    // Item 4266, a guard order's walker: units (2939, 2843, 1601) -> (2939, 2933, 1108).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (2939, 2939, 3) -> (2939, 2939, 0).
    (
        "run1007b",
        15915,
        [
            (2939, 2939, 0),
            (2417, 2417, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (916, 916, 0),
            (271, 271, 0),
            (30, 30, 0),
            (45, 45, 0),
            (120, 120, 0),
            (7537, 7537, 0),
        ],
    ),
    // Item 4205, the built start: units (3219, 3345, 2625) -> (3219, 3345, 2592); builds (2060,
    // 2060, 49) -> (2060, 2060, 36); world (7479, 7463, 4220) -> (7479, 7479, 11).
    // Item 4209, the box's `clear_down`: builds (2060, 2060, 36) -> (2060, 2060, 35); items (50, 110,
    // 77) -> (50, 50, 0); world (7479, 7479, 11) -> (7479, 7479, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3219, 3345, 2592) -> (3219, 3345, 2593).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2060, 2060, 35)
    // -> (2060, 2060, 5).
    // Item 4226, a bird walked on neither line: units (3219, 3345, 2593) -> (3219, 3045, 2483), guys (870, 975, 105) -> (870, 870, 0).
    // Item 4228, a path stack's `size` its high water: units (3219, 3045, 2483) -> (3219, 3045, 2475).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3219, 3045, 2475) -> (3219, 3054, 1858).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3219, 3054, 1858) -> (3219, 3054, 1856).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3219, 3054, 1856) -> (3219, 3054, 1854).
    // Item 4244, a mine's `mtn`: builds (2060, 2060, 5) -> (2060, 2060, 3).
    // Item 4257, the garrison chain's order: units (3219, 3054, 1854) -> (3219, 3054, 1830); builds (2060, 2060, 3) -> (2060, 2060, 1).
    // Item 4266, a guard order's walker: units (3219, 3054, 1830) -> (3219, 3198, 1420).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run1011b",
        13105,
        [
            (3219, 3219, 0),
            (2060, 2060, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (538, 538, 0),
            (870, 870, 0),
            (271, 271, 0),
            (30, 30, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7479, 7479, 0),
        ],
    ),
    // Item 4205, the built start: units (3193, 3298, 2619) -> (3193, 3298, 2588); builds (2080,
    // 2080, 47) -> (2080, 2080, 34); world (7537, 7521, 4366) -> (7537, 7537, 11).
    // Item 4209, the box's `clear_down`: builds (2080, 2080, 34) -> (2080, 2080, 33); items (50, 110,
    // 77) -> (50, 50, 0); world (7537, 7537, 11) -> (7537, 7537, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3193, 3298, 2588) -> (3193, 3298, 2589).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2080, 2080, 33)
    // -> (2080, 2080, 5).
    // Item 4226, a bird walked on neither line: units (3193, 3298, 2589) -> (3193, 2998, 2492), guys (861, 966, 105) -> (861, 861, 0).
    // Item 4228, a path stack's `size` its high water: units (3193, 2998, 2492) -> (3193, 2998, 2485).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3193, 2998, 2485) -> (3193, 3007, 1823).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3193, 3007, 1823) -> (3193, 3007, 1821).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3193, 3007, 1821) -> (3193, 3007, 1818).
    // Item 4244, a mine's `mtn`: builds (2080, 2080, 5) -> (2080, 2080, 3).
    // Item 4257, the garrison chain's order: units (3193, 3007, 1818) -> (3193, 3007, 1794); builds (2080, 2080, 3) -> (2080, 2080, 1).
    // Item 4266, a guard order's walker: units (3193, 3007, 1794) -> (3193, 3151, 1830).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3193, 3193, 1) -> (3193, 3193, 0).
    (
        "run1011c",
        13225,
        [
            (3193, 3193, 0),
            (2080, 2080, 0),
            (0, 0, 0),
            (6, 6, 0),
            (4, 4, 0),
            (538, 538, 0),
            (861, 861, 0),
            (271, 271, 0),
            (30, 30, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7537, 7537, 0),
        ],
    ),
    // Item 4205, the built start: units (3158, 3250, 2530) -> (3158, 3250, 2498); builds (2080,
    // 2080, 47) -> (2080, 2080, 34); world (7553, 7537, 4393) -> (7553, 7553, 10).
    // Item 4209, the box's `clear_down`: builds (2080, 2080, 34) -> (2080, 2080, 33); items (50, 110,
    // 77) -> (50, 50, 0); world (7553, 7553, 10) -> (7553, 7553, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2080, 2080, 33)
    // -> (2080, 2080, 5).
    // Item 4226, a bird walked on neither line: units (3158, 3250, 2498) -> (3158, 2945, 2416), guys (861, 966, 105) -> (861, 861, 0).
    // Item 4228, a path stack's `size` its high water: units (3158, 2945, 2416) -> (3158, 2945, 2409).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3158, 2945, 2409) -> (3158, 2954, 1814).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3158, 2954, 1814) -> (3158, 2954, 1812).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3158, 2954, 1812) -> (3158, 2954, 1810).
    // Item 4244, a mine's `mtn`: builds (2080, 2080, 5) -> (2080, 2080, 3).
    // Item 4257, the garrison chain's order: units (3158, 2954, 1810) -> (3158, 2954, 1786); builds (2080, 2080, 3) -> (2080, 2080, 1).
    // Item 4266, a guard order's walker: units (3158, 2954, 1786) -> (3158, 3098, 1723).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3158, 3158, 2) -> (3158, 3158, 0).
    (
        "run1011d",
        13277,
        [
            (3158, 3158, 0),
            (2080, 2080, 0),
            (0, 0, 0),
            (12, 12, 0),
            (4, 4, 0),
            (538, 538, 0),
            (861, 861, 0),
            (271, 271, 0),
            (30, 30, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7553, 7553, 0),
        ],
    ),
    // Item 4205, the built start: units (3117, 3189, 2465) -> (3117, 3189, 2437); builds (2080,
    // 2080, 47) -> (2080, 2080, 34); world (7517, 7501, 4316) -> (7517, 7517, 11).
    // Item 4209, the box's `clear_down`: builds (2080, 2080, 34) -> (2080, 2080, 33); items (50, 110,
    // 77) -> (50, 50, 0); world (7517, 7517, 11) -> (7517, 7517, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2080, 2080, 33)
    // -> (2080, 2080, 5).
    // Item 4226, a bird walked on neither line: units (3117, 3189, 2437) -> (3117, 2889, 2395), guys (854, 959, 105) -> (854, 854, 0).
    // Item 4228, a path stack's `size` its high water: units (3117, 2889, 2395) -> (3117, 2889, 2389).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3117, 2889, 2389) -> (3117, 2898, 1789).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3117, 2898, 1789) -> (3117, 2898, 1787).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3117, 2898, 1787) -> (3117, 2898, 1784).
    // Item 4244, a mine's `mtn`: builds (2080, 2080, 5) -> (2080, 2080, 3).
    // Item 4257, the garrison chain's order: units (3117, 2898, 1784) -> (3117, 2898, 1760); builds (2080, 2080, 3) -> (2080, 2080, 1).
    // Item 4266, a guard order's walker: units (3117, 2898, 1760) -> (3117, 3042, 1752).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4320, the score's dirty bits (`0x800000`, `0x1000000`) emitted, leader 0's 0x2800007 agreeing: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3117, 3117, 2) -> (3117, 3117, 0).
    // Item 4404, a gone target's pair kept on the round until it lands: ammo (9, 9, 2) -> (9, 9, 0).
    (
        "run1011e",
        13296,
        [
            (3117, 3117, 0),
            (2080, 2080, 0),
            (0, 0, 0),
            (9, 9, 0),
            (6, 6, 0),
            (538, 538, 0),
            (854, 854, 0),
            (271, 271, 0),
            (30, 30, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7517, 7517, 0),
        ],
    ),
    // Item 4205, the built start: units (3139, 3183, 2492) -> (3139, 3183, 2464); builds (2080,
    // 2080, 46) -> (2080, 2080, 33); world (7419, 7403, 4096) -> (7419, 7419, 11).
    // Item 4209, the box's `clear_down`: builds (2080, 2080, 33) -> (2080, 2080, 32); items (50, 110,
    // 77) -> (50, 50, 0); world (7419, 7419, 11) -> (7419, 7419, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2080, 2080, 32)
    // -> (2080, 2080, 6).
    // Item 4226, a bird walked on neither line: units (3139, 3183, 2464) -> (3139, 2878, 2441), guys (847, 952, 105) -> (847, 847, 0).
    // Item 4228, a path stack's `size` its high water: units (3139, 2878, 2441) -> (3139, 2878, 2435).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3139, 2878, 2435) -> (3139, 2887, 1877).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3139, 2887, 1877) -> (3139, 2887, 1875).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3139, 2887, 1875) -> (3139, 2887, 1872).
    // Item 4244, a mine's `mtn`: builds (2080, 2080, 6) -> (2080, 2080, 4).
    // Item 4257, the garrison chain's order: units (3139, 2887, 1872) -> (3139, 2887, 1848); builds (2080, 2080, 4) -> (2080, 2080, 2).
    // Item 4266, a guard order's walker: units (3139, 2887, 1848) -> (3139, 3028, 1823).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3139, 3139, 7) -> (3139, 3139, 0).
    (
        "run1015b",
        13392,
        [
            (3139, 3139, 0),
            (2080, 2080, 0),
            (0, 0, 0),
            (27, 27, 0),
            (4, 4, 0),
            (538, 538, 0),
            (847, 847, 0),
            (271, 271, 0),
            (30, 30, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7419, 7419, 0),
        ],
    ),
    // Item 4205, the built start: units (4193, 4310, 3311) -> (4193, 4310, 3249); builds (2371,
    // 2371, 68) -> (2371, 2371, 52); cities (27, 27, 2) -> (27, 27, 1); world (7583, 7567,
    // 4490) -> (7583, 7583, 8).
    // Item 4209, the box's `clear_down`: items (75, 110, 56) -> (75, 75, 0); world (7583, 7583, 8) ->
    // (7583, 7583, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (4193, 4310, 3249) -> (4193, 4310, 3246).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2371, 2371, 52)
    // -> (2371, 2371, 9).
    // Item 4226, a bird walked on neither line: units (4193, 4310, 3246) -> (4193, 4010, 3162), guys (1129, 1234, 106) -> (1129, 1129, 1).
    // Item 4228, a path stack's `size` its high water: units (4193, 4010, 3162) -> (4193, 4010, 3143).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4193, 4010, 3143) -> (4193, 4019, 3082).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4193, 4019, 3082) -> (4193, 4022, 3121).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4193, 4022, 3121) -> (4193, 4022, 3120).
    // Item 4244, a mine's `mtn`: builds (2371, 2371, 9) -> (2371, 2371, 7).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 2) -> (550, 550, 1).
    // Item 4257, the garrison chain's order: builds (2371, 2371, 7) -> (2371, 2371, 4).
    // Item 4266, a guard order's walker: units (4193, 4022, 3120) -> (4193, 4187, 2787).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4415, the oil-well stand's cur_time: units (4193, 4193, 5) -> (4193, 4193, 4), guys (1129, 1129, 1) -> (1129, 1129, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (7583, 7583, 2) -> (7583, 7583, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4193, 4193, 4) -> (4193, 4193, 1).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (4193, 4193, 1) -> (4193, 4193, 0).
    (
        "run1155c",
        3003,
        [
            (4193, 4193, 0),
            (2371, 2371, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1129, 1129, 0),
            (271, 271, 0),
            (27, 27, 0),
            (75, 75, 0),
            (120, 120, 0),
            (7583, 7583, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (2760, 2965, 535) -> (2760, 2965, 213); builds (520, 520,
    // 13) -> (520, 520, 0); guys (924, 994, 174) -> (924, 994, 70); world (8850, 7263, 4860) -> (8850,
    // 8850, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2760, 2965, 213) -> (2760, 2965, 205).
    // Item 4226, a bird walked on neither line: units (2760, 2965, 205) -> (2760, 2760, 0), guys (924, 994, 70) -> (924, 924, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (263, 263, 4) -> (263, 263, 2).
    // Item 4400, the `leader_flags` bits: leaders (263, 263, 2) -> (263, 263, 0).
    (
        "run1161",
        4,
        [
            (2760, 2760, 0),
            (520, 520, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (526, 526, 0),
            (924, 924, 0),
            (263, 263, 0),
            (6, 6, 0),
            (35, 35, 0),
            (330, 330, 0),
            (8850, 8850, 0),
        ],
    ),
    // Item 4205, the built start: units (6053, 5910, 5313) -> (6053, 5910, 5268); builds (2140,
    // 2136, 820) -> (2140, 2136, 811); cities (30, 30, 3) -> (30, 30, 2); world (7597, 7581,
    // 4525) -> (7597, 7597, 22).
    // Item 4209, the box's `clear_down`: items (75, 110, 56) -> (75, 75, 0); world (7597, 7597, 22) ->
    // (7597, 7597, 15).
    // Item 4218, the idle latch (`flags & 0x08`): units (6053, 5910, 5268) -> (6053, 5910, 5265).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2140, 2136, 811)
    // -> (2140, 2136, 782).
    // Item 4226, a bird walked on neither line: units (6053, 5910, 5265) -> (6053, 5443, 5319), guys (1321, 1475, 158) -> (1321, 1321, 4).
    // Item 4228, a path stack's `size` its high water: units (6053, 5443, 5319) -> (6053, 5443, 5305).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 2) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6053, 5443, 5305) -> (6053, 5452, 5251).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6053, 5452, 5251) -> (6053, 5629, 5302).
    // Item 4244, a mine's `mtn`: builds (2140, 2136, 782) -> (2140, 2136, 781).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (6053, 5629, 5302) -> (6053, 5629, 5301); guys (1321, 1321, 4) -> (1321, 1321, 3).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 2) -> (550, 550, 1).
    // Item 4266, a guard order's walker: units (6053, 5629, 5301) -> (6053, 5923, 4240).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 6) -> (271, 271, 5).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 5) -> (271, 271, 3).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (1321, 1321, 3) -> (1321, 1321, 1).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: guys (1321, 1321, 1) -> (1321, 1321, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (7597, 7597, 15) -> (7597, 7597, 14).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2140, 2136, 777) -> (2140, 2140, 3), leaders (271, 271, 3) -> (271, 271, 2), world (7597, 7597, 14) -> (7597, 7597, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (6053, 5923, 4240) -> (6053, 6035, 1632).
    // Item 4491, the strafe's ranges walked: units (6053, 6035, 1632) -> (6053, 6053, 1).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6053, 6053, 1) -> (6053, 6053, 0).
    // Item 4902, an American Bomber line's count less one per Airbase (get_support_count's tail): builds (2140, 2140, 3) -> (2140, 2140, 0), leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run1164",
        4528,
        [
            (6053, 6053, 0),
            (2140, 2140, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1321, 1321, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (120, 120, 0),
            (7597, 7597, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6004, 6418, 5320) -> (6004, 6418, 5252); builds (2267,
    // 2266, 445) -> (2267, 2266, 431); groups (676, 676, 3) -> (676, 676, 1); guys (1890, 2051, 263)
    // -> (1890, 2051, 163); world (9290, 7703, 6027) -> (9290, 9290, 15).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9290, 9290, 15) ->
    // (9290, 9290, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (6004, 6418, 5252) -> (6004, 6418, 5248).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2267, 2266, 431)
    // -> (2267, 2266, 384).
    // Item 4226, a bird walked on neither line: units (6004, 6418, 5248) -> (6004, 5953, 4838), guys (1890, 2051, 163) -> (1890, 1890, 2).
    // Item 4228, a path stack's `size` its high water: units (6004, 5953, 4838) -> (6004, 5953, 4824).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6004, 5953, 4824) -> (6004, 5962, 4707).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6004, 5962, 4707) -> (6004, 5962, 4706).
    // Item 4159's third residue: guys (1890, 1890, 2) -> (1890, 1890, 1), a newborn ship's turret at its rest (the Battleship and Cruisers at `[0, 0, 180°]`).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6004, 5962, 4706) -> (6004, 5962, 4704).
    // Item 4244, a mine's `mtn`: builds (2267, 2266, 384) -> (2267, 2266, 383).
    // Item 4257, the garrison chain's order: builds (2267, 2266, 383) -> (2267, 2266, 382).
    // Item 4262, a wonder's entry in its wonder list: builds (2267, 2266, 382) -> (2267, 2266, 381).
    // Item 4266, a guard order's walker: units (6004, 5962, 4704) -> (6004, 6001, 4367).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6004, 6004,
    // 22) -> (6004, 6004, 21); guys (1890, 1890, 1) -> (1890, 1890, 0).
    // Item 4422, the swarm's form -1: groups (676, 676, 1) -> (676, 676, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6004, 6004, 21) -> (6004, 6004, 17).
    // Item 4441, `mask_me` walks a footprint column by column: world (9290, 9290, 11) -> (9290, 9290, 10).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6004, 6004, 17) -> (6004, 6004, 6).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2267, 2266, 377) -> (2267, 2266, 375).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2267, 2266, 375) -> (2267, 2267, 0), world (9290, 9290, 10) -> (9290, 9290, 0).
    // Item 4468, a nuke strike's round keeps its spline and the ammo line walks its SplineData: ammo (287, 9, 286) -> (287, 287, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6004, 6004, 6) -> (6004, 6004, 5).
    // Item 4511, a unit host's chain is the order of entry: units (6004, 6004, 5) -> (6004, 6004, 0).
    (
        "run1165",
        3719,
        [
            (6004, 6004, 0),
            (2267, 2267, 0),
            (0, 0, 0),
            (287, 287, 0),
            (0, 0, 0),
            (676, 676, 0),
            (1890, 1890, 0),
            (271, 271, 0),
            (30, 30, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9290, 9290, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6004, 6310, 5126) -> (6004, 6310, 5070); builds (2247,
    // 2246, 508) -> (2247, 2246, 498); groups (688, 688, 3) -> (688, 688, 1); guys (1935, 2061, 229)
    // -> (1935, 2061, 129); world (9262, 7675, 5955) -> (9262, 9262, 17).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9262, 9262, 17) ->
    // (9262, 9262, 13).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2247, 2246, 498)
    // -> (2247, 2246, 442).
    // Item 4226, a bird walked on neither line: units (6004, 6310, 5070) -> (6004, 5950, 4771), guys (1935, 2061, 129) -> (1935, 1935, 3).
    // Item 4228, a path stack's `size` its high water: units (6004, 5950, 4771) -> (6004, 5950, 4756).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6004, 5950, 4756) -> (6004, 5959, 4748).
    // Item 4234, a cast's three ranges walked: units (6004, 5959, 4748) -> (6004, 5962, 4744).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6004, 5962, 4744) -> (6004, 5962, 4743).
    // Item 4159's third residue: guys (1935, 1935, 3) -> (1935, 1935, 2), a newborn ship's turret at its rest.
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6004, 5962, 4743) -> (6004, 5962, 4742).
    // Item 4244, a mine's `mtn`: builds (2247, 2246, 442) -> (2247, 2246, 441).
    // Item 4257, the garrison chain's order: builds (2247, 2246, 441) -> (2247, 2246, 440).
    // Item 4262, a wonder's entry in its wonder list: builds (2247, 2246, 440) -> (2247, 2246, 439).
    // Item 4266, a guard order's walker: units (6004, 5962, 4742) -> (6004, 6001, 4403).
    // Item 4159's twelfth residue, the CEO's tile step dirties the economy: leaders (271, 271, 7) -> (271, 271, 4).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6004, 6004,
    // 24) -> (6004, 6004, 23); guys (1935, 1935, 2) -> (1935, 1935, 1).
    // Item 4422, the swarm's form -1: groups (688, 688, 1) -> (688, 688, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (6004, 6004, 23) -> (6004, 6004, 22), guys (1935, 1935, 1) -> (1935, 1935, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6004, 6004, 22) -> (6004, 6004, 18).
    // Item 4441, `mask_me` walks a footprint column by column: world (9262, 9262, 13) -> (9262, 9262, 12).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6004, 6004, 18) -> (6004, 6004, 7).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2247, 2246, 434) -> (2247, 2246, 432).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2247, 2246, 432) -> (2247, 2247, 1), leaders (271, 271, 1) -> (271, 271, 0), world (9262, 9262, 12) -> (9262, 9262, 1).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (6004, 6004, 7) -> (6004, 6004, 6).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9262, 9262, 1) -> (9262, 9262, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2247, 2247, 1) -> (2247, 2247, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6004, 6004, 6) -> (6004, 6004, 5).
    // Item 4511, a unit host's chain is the order of entry: units (6004, 6004, 5) -> (6004, 6004, 0).
    (
        "run1166",
        3920,
        [
            (6004, 6004, 0),
            (2247, 2247, 0),
            (0, 0, 0),
            (0, 0, 0),
            (10, 10, 0),
            (688, 688, 0),
            (1935, 1935, 0),
            (271, 271, 0),
            (30, 30, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9262, 9262, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (7749, 8143, 6789) -> (7749, 8143, 6726); builds (1813,
    // 1813, 87) -> (1813, 1813, 73); groups (628, 628, 7) -> (628, 628, 5); guys (1934, 2095, 277) ->
    // (1934, 2095, 177); world (9438, 7851, 6516) -> (9438, 9438, 4).
    // Item 4209, the box's `clear_down`: items (20, 35, 22) -> (20, 20, 0); world (9438, 9438, 4) ->
    // (9438, 9438, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (7749, 8143, 6726) -> (7749, 8143, 6718).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1813, 1813, 73)
    // -> (1813, 1813, 14).
    // Item 4226, a bird walked on neither line: units (7749, 8143, 6718) -> (7749, 7683, 6335), guys (1934, 2095, 177) -> (1934, 1934, 16).
    // Item 4228, a path stack's `size` its high water: units (7749, 7683, 6335) -> (7749, 7683, 6302).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 3) -> (27, 27, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (7749, 7683, 6302) -> (7749, 7692, 6191).
    // Item 4234, a cast's three ranges walked: units (7749, 7692, 6191) -> (7749, 7737, 5516).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (7749, 7737, 5516) -> (7749, 7737, 5515).
    // Item 4159's third residue: guys (1934, 1934, 16) -> (1934, 1934, 11), a newborn ship's turret at its rest; units (7749, 7737, 5515) -> (7749, 7737, 5513), measured on the tree merged with item 4234's.
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (7749, 7737, 5513) -> (7749, 7737, 5512).
    // Item 4244, a mine's `mtn`: builds (1813, 1813, 14) -> (1813, 1813, 13).
    // Item 4266, a guard order's walker: units (7749, 7737, 5512) -> (7749, 7740, 5515).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (7749, 7749,
    // 100) -> (7749, 7749, 90); guys (1934, 1934, 11) -> (1934, 1934, 1).
    // Item 4415, the oil-well stand's cur_time: units (7749, 7749, 90) -> (7749, 7749, 89), guys (1934, 1934, 1) -> (1934, 1934, 0).
    // Item 4422, the swarm's form -1: groups (628, 628, 5) -> (628, 628, 4).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (628, 628, 4) -> (628, 628, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (7749, 7749, 89) -> (7749, 7749, 65).
    // Item 4441, `mask_me` walks a footprint column by column: world (9438, 9438, 1) -> (9438, 9438, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (7749, 7749, 65) -> (7749, 7749, 51).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (1813, 1813, 6) -> (1813, 1813, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (7749, 7749, 51) -> (7749, 7749, 50).
    // Item 4511, a unit host's chain is the order of entry: units (7749, 7749, 50) -> (7749, 7749, 0).
    (
        "run1169",
        3769,
        [
            (7749, 7749, 0),
            (1813, 1813, 0),
            (0, 0, 0),
            (12, 12, 0),
            (0, 0, 0),
            (628, 628, 0),
            (1934, 1934, 0),
            (271, 271, 0),
            (27, 27, 0),
            (20, 20, 0),
            (330, 330, 0),
            (9438, 9438, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6735, 7099, 6040) -> (6735, 7099, 5981); builds (1911,
    // 1911, 73) -> (1911, 1911, 59); groups (640, 640, 9) -> (640, 640, 5); guys (1962, 2123, 268) ->
    // (1962, 2123, 168); cities (27, 27, 2) -> (27, 27, 1); world (9268, 7681, 6012) -> (9268, 9268,
    // 5).
    // Item 4209, the box's `clear_down`: units (6735, 7099, 5981) -> (6735, 7099, 5980); items (5, 35,
    // 31) -> (5, 5, 0); world (9268, 9268, 5) -> (9268, 9268, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (6735, 7099, 5980) -> (6735, 7099, 5978).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1911, 1911, 59)
    // -> (1911, 1911, 7).
    // Item 4226, a bird walked on neither line: units (6735, 7099, 5978) -> (6735, 6639, 5619), guys (1962, 2123, 168) -> (1962, 1962, 7).
    // Item 4228, a path stack's `size` its high water: units (6735, 6639, 5619) -> (6735, 6639, 5596).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6735, 6639, 5596) -> (6735, 6648, 5629).
    // Item 4234, a cast's three ranges walked: units (6735, 6648, 5629) -> (6735, 6651, 5597).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6735, 6651, 5597) -> (6735, 6657, 5587).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6735, 6657, 5587) -> (6735, 6657, 5586).
    // Item 4244, a mine's `mtn`: builds (1911, 1911, 7) -> (1911, 1911, 5).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (640, 640, 5) -> (640, 640, 4).
    // Item 4262, a wonder's entry in its wonder list: builds (1911, 1911, 5) -> (1911, 1911, 3).
    // Item 4266, a guard order's walker: units (6735, 6657, 5586) -> (6735, 6732, 3976).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6735, 6735,
    // 67) -> (6735, 6735, 60); guys (1962, 1962, 7) -> (1962, 1962, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (640, 640, 4) -> (640, 640, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6735, 6735, 60) -> (6735, 6735, 48).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6735, 6735, 48) -> (6735, 6735, 36).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (6735, 6735, 36) -> (6735, 6735, 35).
    // Item 4511, a unit host's chain is the order of entry: units (6735, 6735, 35) -> (6735, 6735, 0).
    (
        "run1185",
        4582,
        [
            (6735, 6735, 0),
            (1911, 1911, 0),
            (0, 0, 0),
            (3, 3, 0),
            (4, 4, 0),
            (640, 640, 0),
            (1962, 1962, 0),
            (271, 271, 0),
            (27, 27, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9268, 9268, 0),
        ],
    ),
    // Item 4205, the built start: units (1060, 1345, 381) -> (1060, 1345, 303); builds (1164,
    // 1164, 23) -> (1164, 1164, 9); world (7361, 7345, 3930) -> (7361, 7361, 1).
    // Item 4209, the box's `clear_down`: items (105, 110, 25) -> (105, 105, 0); world (7361, 7361, 1)
    // -> (7361, 7361, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (1060, 1345, 303) -> (1060, 1345, 295).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1164, 1164, 9) ->
    // (1164, 1164, 1).
    // Item 4226, a bird walked on neither line: units (1060, 1345, 295) -> (1060, 1060, 10), guys (309, 407, 98) -> (309, 309, 0).
    // Item 4228, a path stack's `size` its high water: units (1060, 1060, 10) -> (1060, 1060, 0).
    // Item 4244, a mine's `mtn`: builds (1164, 1164, 1) -> (1164, 1164, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run1186b",
        1377,
        [
            (1060, 1060, 0),
            (1164, 1164, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (309, 309, 0),
            (271, 271, 0),
            (9, 9, 0),
            (105, 105, 0),
            (120, 120, 0),
            (7361, 7361, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (10607, 10674, 9119) -> (10607, 10674, 9057); builds (3412,
    // 3412, 141) -> (3412, 3412, 126); groups (700, 700, 12) -> (700, 700, 9); guys (3247, 3436, 299)
    // -> (3247, 3436, 199); world (9486, 7899, 6514) -> (9486, 9486, 5).
    // Item 4209, the box's `clear_down`: units (10607, 10674, 9057) -> (10607, 10674, 9056); builds
    // (3412, 3412, 126) -> (3412, 3412, 124); items (0, 35, 35) -> (0, 0, 0); world (9486, 9486, 5)
    // -> (9486, 9486, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (10607, 10674, 9056) -> (10607, 10674, 9057).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (3412, 3412, 124)
    // -> (3412, 3412, 24).
    // Item 4226, a bird walked on neither line: units (10607, 10674, 9057) -> (10607, 10124, 9079), guys (3247, 3436, 199) -> (3247, 3247, 10).
    // Item 4228, a path stack's `size` its high water: units (10607, 10124, 9079) -> (10607, 10124, 9057).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (56, 56, 5) -> (56, 56, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (10607, 10124, 9057) -> (10607, 10145, 9335).
    // Item 4234, a cast's three ranges walked: units (10607, 10145, 9335) -> (10607, 10154, 9295).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (10607, 10154, 9295) -> (10607, 10166, 9259).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (10607, 10166, 9259) -> (10607, 10166, 9258).
    // Item 4244, a mine's `mtn`: builds (3412, 3412, 24) -> (3412, 3412, 16).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (700, 700, 9) -> (700, 700, 8).
    // Item 4262, a wonder's entry in its wonder list: builds (3412, 3412, 16) -> (3412, 3412, 13).
    // Item 4266, a guard order's walker: units (10607, 10166, 9258) -> (10607, 10550, 8527).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (10607, 10607, 67) -> (10607, 10607, 66).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (10607,
    // 10607, 66) -> (10607, 10607, 58); guys (3247, 3247, 10) -> (3247, 3247, 2).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (3412, 3412, 11) -> (3412, 3412, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (700, 700, 8) -> (700, 700, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (10607, 10607, 58) -> (10607, 10607, 44).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (10607, 10607, 44) -> (10607, 10607, 37).
    // Item 4451, a reused number keeps its figure array's allocation: units (10607, 10607, 37) -> (10607, 10607, 35), guys (3247, 3247, 2) -> (3247, 3247, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9486, 9486, 1) -> (9486, 9486, 0).
    // Item 4511, a unit host's chain is the order of entry: units (10607, 10607, 35) -> (10607, 10607, 0).
    (
        "run1217",
        7728,
        [
            (10607, 10607, 0),
            (3412, 3412, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (700, 700, 0),
            (3247, 3247, 0),
            (271, 271, 0),
            (56, 56, 0),
            (0, 0, 0),
            (330, 330, 0),
            (9486, 9486, 0),
        ],
    ),
    // Item 4205, the built start: units (4091, 4338, 3359) -> (4091, 4338, 3296); builds (1817,
    // 1817, 43) -> (1817, 1817, 28); cities (27, 27, 2) -> (27, 27, 1); world (7663, 7647,
    // 4673) -> (7663, 7663, 4).
    // Item 4209, the box's `clear_down`: items (90, 110, 44) -> (90, 90, 0); world (7663, 7663, 4) ->
    // (7663, 7663, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (4091, 4338, 3296) -> (4091, 4338, 3291).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1817, 1817, 28)
    // -> (1817, 1817, 2).
    // Item 4226, a bird walked on neither line: units (4091, 4338, 3291) -> (4091, 3833, 3064), guys (1099, 1274, 175) -> (1099, 1099, 0).
    // Item 4228, a path stack's `size` its high water: units (4091, 3833, 3064) -> (4091, 3833, 3048).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4091, 3833, 3048) -> (4091, 3842, 3104).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4091, 3842, 3104) -> (4091, 3851, 3100).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4091, 3851, 3100) -> (4091, 3851, 3098).
    // Item 4244, a mine's `mtn`: builds (1817, 1817, 2) -> (1817, 1817, 1).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 2) -> (550, 550, 1).
    // Item 4266, a guard order's walker: units (4091, 3851, 3098) -> (4091, 4064, 3095).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4436, the Chinese village a Large City before its start: world (7663, 7663, 1) -> (7663, 7663, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4091, 4091, 1) -> (4091, 4091, 0).
    (
        "run1220b",
        2976,
        [
            (4091, 4091, 0),
            (1817, 1817, 0),
            (0, 0, 0),
            (9, 9, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1099, 1099, 0),
            (271, 271, 0),
            (27, 27, 0),
            (90, 90, 0),
            (120, 120, 0),
            (7663, 7663, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6445, 6949, 5946) -> (6445, 6949, 5874); builds (1719,
    // 1719, 44) -> (1719, 1719, 30); groups (592, 592, 5) -> (592, 592, 4); guys (1768, 1992, 339) ->
    // (1768, 1992, 239); world (9162, 7575, 5806) -> (9162, 9162, 4).
    // Item 4209, the box's `clear_down`: items (10, 35, 29) -> (10, 10, 0); world (9162, 9162, 4) ->
    // (9162, 9162, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (6445, 6949, 5874) -> (6445, 6949, 5873).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1719, 1719, 30)
    // -> (1719, 1719, 6).
    // Item 4226, a bird walked on neither line: units (6445, 6949, 5873) -> (6445, 6304, 5383), guys (1768, 1992, 239) -> (1768, 1768, 15).
    // Item 4228, a path stack's `size` its high water: units (6445, 6304, 5383) -> (6445, 6304, 5370).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (33, 33, 3) -> (33, 33, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6445, 6304, 5370) -> (6445, 6313, 5367).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6445, 6313, 5367) -> (6445, 6349, 5430).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6445, 6349, 5430) -> (6445, 6349, 5428).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6445, 6445,
    // 69) -> (6445, 6445, 54); guys (1768, 1768, 15) -> (1768, 1768, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (1719, 1719, 6) -> (1719, 1719, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (592, 592, 4) -> (592, 592, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6445, 6445, 54) -> (6445, 6445, 45).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9162, 9162, 1) -> (9162, 9162, 0).
    // Item 4511, a unit host's chain is the order of entry: units (6445, 6445, 45) -> (6445, 6445, 0).
    (
        "run1221",
        4287,
        [
            (6445, 6445, 0),
            (1719, 1719, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (592, 592, 0),
            (1768, 1768, 0),
            (271, 271, 0),
            (33, 33, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9162, 9162, 0),
        ],
    ),
    // Item 4205, the built start: units (11740, 11409, 10463) -> (11740, 11409, 10402); builds
    // (4271, 4271, 126) -> (4271, 4271, 112); cities (62, 62, 7) -> (62, 62, 3); world (7873,
    // 7857, 4963) -> (7873, 7873, 17).
    // Item 4209, the box's `clear_down`: items (30, 110, 91) -> (30, 30, 0); world (7873, 7873, 17) ->
    // (7873, 7873, 1).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (4271, 4271, 112)
    // -> (4271, 4271, 30).
    // Item 4226, a bird walked on neither line: units (11740, 11409, 10402) -> (11740, 10894, 10415), guys (2735, 2910, 182) -> (2735, 2735, 7).
    // Item 4228, a path stack's `size` its high water: units (11740, 10894, 10415) -> (11740, 10894, 10396).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (62, 62, 3) -> (62, 62, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (11740, 10894, 10396) -> (11740, 10915, 10395).
    // Item 4234, a cast's three ranges walked: units (11740, 10915, 10395) -> (11740, 10927, 10351).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (11740, 10927, 10351) -> (11740, 10933, 10441).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (11740, 10933, 10441) -> (11740, 10933, 10438).
    // Item 4244, a mine's `mtn`: builds (4271, 4271, 30) -> (4271, 4271, 25).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (2735, 2735, 7) -> (2735, 2735, 0).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 1) -> (556, 556, 0).
    // Item 4257, the garrison chain's order: builds (4271, 4271, 25) -> (4271, 4271, 24).
    // Item 4262, a wonder's entry in its wonder list: builds (4271, 4271, 24) -> (4271, 4271, 21).
    // Item 4266, a guard order's walker: units (11740, 10933, 10438) -> (11740, 11677, 10203).
    // Item 4159r14, the Mongol stable arm of `get_cost`: builds (4271, 4271, 21) -> (4271, 4271, 13),
    // leaders (271, 271, 6) -> (271, 271, 4) (`encrypt.bucket[0]`/`[1]` agree).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (4271, 4271, 12) -> (4271, 4271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (11740, 11740, 3) -> (11740, 11740, 2).
    // Item 4448, a bumped guard's `update_action` (`detect_unit_collision`'s `0xc` arm): units (11740, 11740, 2) -> (11740, 11740, 1).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (11740, 11740, 1) -> (11740, 11740, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (7873, 7873, 1) -> (7873, 7873, 0).
    (
        "run1224b",
        9745,
        [
            (11740, 11740, 0),
            (4271, 4271, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (556, 556, 0),
            (2735, 2735, 0),
            (271, 271, 0),
            (62, 62, 0),
            (30, 30, 0),
            (120, 120, 0),
            (7873, 7873, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (7490, 7627, 6531) -> (7490, 7627, 6482); builds (1733,
    // 1733, 57) -> (1733, 1733, 46); groups (646, 646, 10) -> (646, 646, 7); guys (2097, 2188, 197) ->
    // (2097, 2188, 97); world (9352, 7765, 6266) -> (9352, 9352, 3).
    // Item 4209, the box's `clear_down`: builds (1733, 1733, 46) -> (1733, 1733, 45); items (15, 35,
    // 26) -> (15, 15, 0); world (9352, 9352, 3) -> (9352, 9352, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (7490, 7627, 6482) -> (7490, 7627, 6479).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1733, 1733, 45)
    // -> (1733, 1733, 3).
    // Item 4226, a bird walked on neither line: units (7490, 7627, 6479) -> (7490, 7367, 6367), guys (2097, 2188, 97) -> (2097, 2097, 6).
    // Item 4228, a path stack's `size` its high water: units (7490, 7367, 6367) -> (7490, 7367, 6354).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 2) -> (30, 30, 1).
    // Item 4230, a trade order walked and a road stack's doubled size: units (7490, 7367, 6354) -> (7490, 7376, 6438).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (7490, 7376, 6438) -> (7490, 7376, 6434).
    // Item 4244, a mine's `mtn`: builds (1733, 1733, 3) -> (1733, 1733, 1).
    // Item 4262, a wonder's entry in its wonder list: builds (1733, 1733, 1) -> (1733, 1733, 0).
    // Item 4266, a guard order's walker: units (7490, 7376, 6434) -> (7490, 7412, 6594).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (7490, 7490,
    // 63) -> (7490, 7490, 57); guys (2097, 2097, 6) -> (2097, 2097, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (646, 646, 7) -> (646, 646, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (7490, 7490, 57) -> (7490, 7490, 38).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (7490, 7490, 38) -> (7490, 7490, 30).
    // Item 4450, `City::calc_gather`'s bytes kept to the reassembly: cities (30, 30, 1) -> (30, 30, 0).
    // Item 4511, a unit host's chain is the order of entry: units (7490, 7490, 30) -> (7490, 7490, 0).
    (
        "run1235b",
        4127,
        [
            (7490, 7490, 0),
            (1733, 1733, 0),
            (0, 0, 0),
            (12, 12, 0),
            (4, 4, 0),
            (646, 646, 0),
            (2097, 2097, 0),
            (271, 271, 0),
            (30, 30, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9352, 9352, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6610, 7349, 5833) -> (6610, 7349, 5764); builds (1762,
    // 1762, 58) -> (1762, 1762, 44); groups (658, 658, 7) -> (658, 658, 4); guys (2070, 2329, 392) ->
    // (2070, 2329, 292); cities (44, 44, 4) -> (44, 44, 1); world (9312, 7725, 6216) -> (9312, 9312,
    // 5).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9312, 9312, 5) ->
    // (9312, 9312, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (6610, 7349, 5764) -> (6610, 7349, 5753).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1762, 1762, 44)
    // -> (1762, 1762, 5).
    // Item 4226, a bird walked on neither line: units (6610, 7349, 5753) -> (6610, 6595, 5014), guys (2070, 2329, 292) -> (2070, 2070, 33).
    // Item 4228, a path stack's `size` its high water: units (6610, 6595, 5014) -> (6610, 6595, 4954).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (44, 44, 1) -> (44, 44, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6610, 6595, 4954) -> (6610, 6607, 3799).
    // Item 4234, a cast's three ranges walked: units (6610, 6607, 3799) -> (6610, 6610, 152).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6610, 6610, 152) -> (6610, 6610, 149).
    // Item 4238, the age's seating writes each figure's `last`: units (6610, 6610, 149) -> (6610, 6610, 116); guys (2070, 2070, 33) -> (2070, 2070, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (1762, 1762, 5) -> (1762, 1762, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (658, 658, 4) -> (658, 658, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6610, 6610, 116) -> (6610, 6610, 94).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6610, 6610, 94) -> (6610, 6610, 90).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9312, 9312, 1) -> (9312, 9312, 0).
    // Item 4511, a unit host's chain is the order of entry: units (6610, 6610, 90) -> (6610, 6610, 0).
    (
        "run1236",
        4179,
        [
            (6610, 6610, 0),
            (1762, 1762, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (658, 658, 0),
            (2070, 2070, 0),
            (271, 271, 0),
            (44, 44, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9312, 9312, 0),
        ],
    ),
    // Item 4205, the built start: units (3448, 3542, 2712) -> (3448, 3542, 2651); builds (1650,
    // 1650, 35) -> (1650, 1650, 18); cities (27, 27, 1) -> (27, 27, 0); world (7703, 7687,
    // 4645) -> (7703, 7703, 5).
    // Item 4209, the box's `clear_down`: items (85, 110, 48) -> (85, 85, 0); world (7703, 7703, 5) ->
    // (7703, 7703, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3448, 3542, 2651) -> (3448, 3542, 2644).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1650, 1650, 18)
    // -> (1650, 1650, 1).
    // Item 4226, a bird walked on neither line: units (3448, 3542, 2644) -> (3448, 3262, 2574), guys (892, 990, 98) -> (892, 892, 0).
    // Item 4228, a path stack's `size` its high water: units (3448, 3262, 2574) -> (3448, 3262, 2558).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3448, 3262, 2558) -> (3448, 3271, 2559).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (3448, 3271, 2559) -> (3448, 3274, 2560).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3448, 3274, 2560) -> (3448, 3274, 2558).
    // Item 4244, a mine's `mtn`: builds (1650, 1650, 1) -> (1650, 1650, 0).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (538, 538, 1) -> (538, 538, 0).
    // Item 4266, a guard order's walker: units (3448, 3274, 2558) -> (3448, 3436, 2641).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3448, 3448, 3) -> (3448, 3448, 0).
    (
        "run1237",
        2674,
        [
            (3448, 3448, 0),
            (1650, 1650, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (538, 538, 0),
            (892, 892, 0),
            (271, 271, 0),
            (27, 27, 0),
            (85, 85, 0),
            (120, 120, 0),
            (7703, 7703, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6417, 7136, 5611) -> (6417, 7136, 5546); builds (2494,
    // 2494, 58) -> (2494, 2494, 44); groups (646, 646, 7) -> (646, 646, 4); guys (2151, 2410, 366) ->
    // (2151, 2410, 266); cities (49, 49, 4) -> (49, 49, 1); world (9318, 7731, 6179) -> (9318, 9318,
    // 5).
    // Item 4209, the box's `clear_down`: builds (2494, 2494, 44) -> (2494, 2494, 43); items (10, 35,
    // 29) -> (10, 10, 0); world (9318, 9318, 5) -> (9318, 9318, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (6417, 7136, 5546) -> (6417, 7136, 5516).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2494, 2494, 43)
    // -> (2494, 2494, 8).
    // Item 4226, a bird walked on neither line: units (6417, 7136, 5516) -> (6417, 6387, 4797), guys (2151, 2410, 266) -> (2151, 2151, 7).
    // Item 4228, a path stack's `size` its high water: units (6417, 6387, 4797) -> (6417, 6387, 4737).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (49, 49, 1) -> (49, 49, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6417, 6387, 4737) -> (6417, 6402, 4082).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6417, 6402, 4082) -> (6417, 6402, 4079).
    // Item 4238, the age's seating writes each figure's `last`: units (6417, 6402, 4079) -> (6417, 6402, 4073); guys (2151, 2151, 7) -> (2151, 2151, 1).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6417, 6402, 4073) -> (6417, 6402, 4070).
    // Item 4244, a mine's `mtn`: builds (2494, 2494, 8) -> (2494, 2494, 6).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6417, 6417,
    // 37) -> (6417, 6417, 36); guys (2151, 2151, 1) -> (2151, 2151, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2494, 2494, 6) -> (2494, 2494, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (646, 646, 4) -> (646, 646, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6417, 6417, 36) -> (6417, 6417, 29).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6417, 6417, 29) -> (6417, 6417, 25).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9318, 9318, 1) -> (9318, 9318, 0).
    // Item 4511, a unit host's chain is the order of entry: units (6417, 6417, 25) -> (6417, 6417, 0).
    (
        "run1238c",
        5021,
        [
            (6417, 6417, 0),
            (2494, 2494, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (646, 646, 0),
            (2151, 2151, 0),
            (271, 271, 0),
            (49, 49, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9318, 9318, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5942, 6521, 5260) -> (5942, 6521, 5195); builds (1692,
    // 1692, 41) -> (1692, 1692, 27); groups (622, 622, 7) -> (622, 622, 6); guys (1748, 1972, 325) ->
    // (1748, 1972, 225); world (9158, 7571, 5816) -> (9158, 9158, 5).
    // Item 4209, the box's `clear_down`: items (10, 35, 29) -> (10, 10, 0); world (9158, 9158, 5) ->
    // (9158, 9158, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5942, 6521, 5195) -> (5942, 6521, 5183).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1692, 1692, 27)
    // -> (1692, 1692, 0).
    // Item 4226, a bird walked on neither line: units (5942, 6521, 5183) -> (5942, 5876, 4615), guys (1748, 1972, 225) -> (1748, 1748, 1).
    // Item 4228, a path stack's `size` its high water: units (5942, 5876, 4615) -> (5942, 5876, 4589).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (38, 38, 3) -> (38, 38, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5942, 5876, 4589) -> (5942, 5888, 4481).
    // Item 4234, a cast's three ranges walked: units (5942, 5888, 4481) -> (5942, 5891, 4670).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5942, 5891, 4670) -> (5942, 5897, 4766).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5942, 5897, 4766) -> (5942, 5897, 4764).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (622, 622, 6) -> (622, 622, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (5942, 5942,
    // 8) -> (5942, 5942, 7); guys (1748, 1748, 1) -> (1748, 1748, 0).
    // Item 4422, the swarm's form -1: groups (622, 622, 5) -> (622, 622, 4).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (622, 622, 4) -> (622, 622, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5942, 5942, 7) -> (5942, 5942, 5).
    // Item 4511, a unit host's chain is the order of entry: units (5942, 5942, 5) -> (5942, 5942, 0).
    (
        "run1247",
        4306,
        [
            (5942, 5942, 0),
            (1692, 1692, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (622, 622, 0),
            (1748, 1748, 0),
            (271, 271, 0),
            (38, 38, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9158, 9158, 0),
        ],
    ),
    // Item 4205, the built start: units (4388, 4364, 3447) -> (4388, 4364, 3388); builds (1674,
    // 1674, 54) -> (1674, 1674, 37); cities (27, 27, 2) -> (27, 27, 1); world (7669, 7653,
    // 4540) -> (7669, 7669, 5).
    // Item 4209, the box's `clear_down`: items (85, 110, 49) -> (85, 85, 0); world (7669, 7669, 5) ->
    // (7669, 7669, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4388, 4364, 3388) -> (4388, 4364, 3384).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1674, 1674, 37)
    // -> (1674, 1674, 2).
    // Item 4226, a bird walked on neither line: units (4388, 4364, 3384) -> (4388, 4064, 3405), guys (1134, 1239, 107) -> (1134, 1134, 2).
    // Item 4228, a path stack's `size` its high water: units (4388, 4064, 3405) -> (4388, 4064, 3385).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4388, 4064, 3385) -> (4388, 4073, 3409).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4388, 4073, 3409) -> (4388, 4085, 3386).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4388, 4085, 3386) -> (4388, 4085, 3383).
    // Item 4244, a mine's `mtn`: builds (1674, 1674, 2) -> (1674, 1674, 1).
    // Item 4260, a trackless crew's `last_angle` after guy 0's turn: guys (1134, 1134, 2) -> (1134, 1134, 0).
    // Item 4266, a guard order's walker: units (4388, 4085, 3383) -> (4388, 4340, 3257).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (4388, 4388, 8) -> (4388, 4388, 7).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4388, 4388, 7) -> (4388, 4388, 0).
    (
        "run1254c",
        3115,
        [
            (4388, 4388, 0),
            (1674, 1674, 0),
            (0, 0, 0),
            (9, 9, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1134, 1134, 0),
            (271, 271, 0),
            (27, 27, 0),
            (85, 85, 0),
            (120, 120, 0),
            (7669, 7669, 0),
        ],
    ),
    // Item 4205, the built start: units (11229, 10998, 9898) -> (11229, 10998, 9831); builds
    // (3789, 3789, 109) -> (3789, 3789, 92); world (7867, 7851, 5107) -> (7867, 7867, 10).
    // Item 4209, the box's `clear_down`: builds (3789, 3789, 92) -> (3789, 3789, 90); items (50, 110,
    // 77) -> (50, 50, 0); world (7867, 7867, 10) -> (7867, 7867, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (11229, 10998, 9831) -> (11229, 10998, 9830).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (3789, 3789, 90)
    // -> (3789, 3789, 23).
    // Item 4226, a bird walked on neither line: units (11229, 10998, 9830) -> (11229, 10383, 9863), guys (2913, 3123, 215) -> (2913, 2913, 5).
    // Item 4228, a path stack's `size` its high water: units (11229, 10383, 9863) -> (11229, 10383, 9845).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (54, 54, 5) -> (54, 54, 0), goods (120, 120, 1) -> (120, 120, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (11229, 10383, 9845) -> (11229, 10401, 9771).
    // Item 4234, a cast's three ranges walked: units (11229, 10401, 9771) -> (11229, 10407, 9827).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (11229, 10407, 9827) -> (11229, 10431, 9895).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (11229, 10431, 9895) -> (11229, 10431, 9894).
    // Item 4244, a mine's `mtn`: builds (3789, 3789, 23) -> (3789, 3789, 20).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (2913, 2913, 5) -> (2913, 2913, 0).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 1) -> (556, 556, 0).
    // Item 4257, the garrison chain's order: builds (3789, 3789, 20) -> (3789, 3789, 19).
    // Item 4262, a wonder's entry in its wonder list: builds (3789, 3789, 19) -> (3789, 3789, 16).
    // Item 4266, a guard order's walker: units (11229, 10431, 9894) -> (11229, 11202, 6921).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (3789, 3789, 15) -> (3789, 3789, 0).
    // Item 4448, a bumped guard's `update_action` (`detect_unit_collision`'s `0xc` arm): units (11229, 11229, 1) -> (11229, 11229, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (7867, 7867, 1) -> (7867, 7867, 0).
    (
        "run1263",
        8362,
        [
            (11229, 11229, 0),
            (3789, 3789, 0),
            (0, 0, 0),
            (9, 9, 0),
            (0, 0, 0),
            (556, 556, 0),
            (2913, 2913, 0),
            (271, 271, 0),
            (54, 54, 0),
            (50, 50, 0),
            (120, 120, 0),
            (7867, 7867, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6468, 7014, 5960) -> (6468, 7014, 5902); builds (1770,
    // 1770, 57) -> (1770, 1770, 43); groups (586, 586, 8) -> (586, 586, 7); guys (1895, 2119, 344) ->
    // (1895, 2119, 244); world (9330, 7743, 6143) -> (9330, 9330, 5).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9330, 9330, 5) ->
    // (9330, 9330, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (6468, 7014, 5902) -> (6468, 7014, 5901).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1770, 1770, 43)
    // -> (1770, 1770, 4).
    // Item 4226, a bird walked on neither line: units (6468, 7014, 5901) -> (6468, 6369, 5365), guys (1895, 2119, 244) -> (1895, 1895, 20).
    // Item 4228, a path stack's `size` its high water: units (6468, 6369, 5365) -> (6468, 6369, 5344).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (43, 43, 4) -> (43, 43, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6468, 6369, 5344) -> (6468, 6384, 5412).
    // Item 4234, a cast's three ranges walked: units (6468, 6384, 5412) -> (6468, 6387, 5338).
    // Item 4238, the age's seating writes each figure's `last`: guys (1895, 1895, 20) -> (1895, 1895, 12).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6468, 6387, 5338) -> (6468, 6387, 5331).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (6468, 6468, 108) -> (6468, 6468, 99).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6468, 6468,
    // 99) -> (6468, 6468, 88); guys (1895, 1895, 12) -> (1895, 1895, 1).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (1770, 1770, 4) -> (1770, 1770, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (586, 586, 7) -> (586, 586, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6468, 6468, 88) -> (6468, 6468, 72).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9330, 9330, 1) -> (9330, 9330, 0).
    // Item 4511, a unit host's chain is the order of entry: units (6468, 6468, 72) -> (6468, 6468, 2).
    // Item 4660, the stored heights (`Wall::init`'s `update_z` walk on the chained units alone):
    // units (6468, 6468, 2) -> (6468, 6468, 0); guys (1895, 1895, 1) -> (1895, 1895, 0).
    (
        "run1264b",
        4919,
        [
            (6468, 6468, 0),
            (1770, 1770, 0),
            (0, 0, 0),
            (3, 3, 0),
            (2, 2, 0),
            (586, 586, 0),
            (1895, 1895, 0),
            (271, 271, 0),
            (43, 43, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9330, 9330, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (11161, 11622, 10287) -> (11161, 11622, 10220); builds
    // (3796, 3796, 114) -> (3796, 3796, 100); groups (682, 682, 11) -> (682, 682, 10); guys (3210,
    // 3413, 324) -> (3210, 3413, 224); world (9704, 8117, 6778) -> (9704, 9704, 6).
    // Item 4209, the box's `clear_down`: items (5, 35, 31) -> (5, 5, 0); world (9704, 9704, 6) ->
    // (9704, 9704, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (11161, 11622, 10220) -> (11161, 11622, 10213).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (3796, 3796, 100)
    // -> (3796, 3796, 26).
    // Item 4226, a bird walked on neither line: units (11161, 11622, 10213) -> (11161, 10999, 9763), guys (3210, 3413, 224) -> (3210, 3210, 21).
    // Item 4228, a path stack's `size` its high water: units (11161, 10999, 9763) -> (11161, 10999, 9745).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (54, 54, 5) -> (54, 54, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (11161, 10999, 9745) -> (11161, 11017, 7744).
    // Item 4234, a cast's three ranges walked: units (11161, 11017, 7744) -> (11161, 11026, 7710).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (11161, 11026, 7710) -> (11161, 11026, 7705).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (11161, 11026, 7705) -> (11161, 11053, 7581).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (11161, 11053, 7581) -> (11161, 11053, 7561).
    // Item 4244, a mine's `mtn`: builds (3796, 3796, 26) -> (3796, 3796, 17).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (3210, 3210, 21) -> (3210, 3210, 9).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (682, 682, 10) -> (682, 682, 8).
    // Item 4257, the garrison chain's order: builds (3796, 3796, 17) -> (3796, 3796, 14).
    // Item 4262, a wonder's entry in its wonder list: builds (3796, 3796, 14) -> (3796, 3796, 11).
    // Item 4266, a guard order's walker: units (11161, 11053, 7561) -> (11161, 11131, 7339).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (11161, 11161, 78) -> (11161, 11161, 77).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (11161,
    // 11161, 77) -> (11161, 11161, 68); guys (3210, 3210, 9) -> (3210, 3210, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (3796, 3796, 10) -> (3796, 3796, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (682, 682, 8) -> (682, 682, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (11161, 11161, 68) -> (11161, 11161, 49).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (11161, 11161, 49) -> (11161, 11161, 42).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9704, 9704, 1) -> (9704, 9704, 0).
    // Item 4511, a unit host's chain is the order of entry: units (11161, 11161, 42) -> (11161, 11161, 2).
    // Item 4637, the Aztec slayer's mark (`unit_masks & 0x4000`): units (11161, 11161, 2) -> (11161, 11161, 0).
    (
        "run1266c",
        8700,
        [
            (11161, 11161, 0),
            (3796, 3796, 0),
            (0, 0, 0),
            (6, 6, 0),
            (0, 0, 0),
            (682, 682, 0),
            (3210, 3210, 0),
            (271, 271, 0),
            (54, 54, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9704, 9704, 0),
        ],
    ),
    // Item 4205, the built start: units (4744, 4798, 3764) -> (4744, 4798, 3708); builds (1908,
    // 1908, 65) -> (1908, 1908, 50); cities (30, 30, 3) -> (30, 30, 1); world (7773, 7757,
    // 4828) -> (7773, 7773, 4).
    // Item 4209, the box's `clear_down`: items (90, 110, 42) -> (90, 90, 0); world (7773, 7773, 4) ->
    // (7773, 7773, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4744, 4798, 3708) -> (4744, 4798, 3699).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1908, 1908, 50)
    // -> (1908, 1908, 6).
    // Item 4226, a bird walked on neither line: units (4744, 4798, 3699) -> (4744, 4393, 3674), guys (1246, 1386, 141) -> (1246, 1246, 1).
    // Item 4228, a path stack's `size` its high water: units (4744, 4393, 3674) -> (4744, 4393, 3651).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 1) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4744, 4393, 3651) -> (4744, 4402, 3711).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4744, 4402, 3711) -> (4744, 4420, 3685).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4744, 4420, 3685) -> (4744, 4420, 3684).
    // Item 4244, a mine's `mtn`: builds (1908, 1908, 6) -> (1908, 1908, 5).
    // Item 4262, a wonder's entry in its wonder list: builds (1908, 1908, 5) -> (1908, 1908, 3).
    // Item 4266, a guard order's walker: units (4744, 4420, 3684) -> (4744, 4693, 3664).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (4744, 4744, 8) -> (4744, 4744, 5).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4744, 4744, 5) -> (4744, 4744, 1).
    // Item 4446, piece 138's (4, 0, 0) node row, the Cavalry Archer's turret from its saddle: units (4744, 4744, 1) -> (4744, 4744, 0), guys (1246, 1246, 1) -> (1246, 1246, 0).
    (
        "run1268",
        3347,
        [
            (4744, 4744, 0),
            (1908, 1908, 0),
            (0, 0, 0),
            (24, 24, 0),
            (4, 4, 0),
            (544, 544, 0),
            (1246, 1246, 0),
            (271, 271, 0),
            (30, 30, 0),
            (90, 90, 0),
            (120, 120, 0),
            (7773, 7773, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (9512, 9862, 8627) -> (9512, 9862, 8560); builds (1938,
    // 1938, 64) -> (1938, 1938, 50); guys (2191, 2345, 265) -> (2191, 2345, 165); cities (25, 25, 2)
    // -> (25, 25, 1); world (9230, 7643, 5878) -> (9230, 9230, 3).
    // Item 4209, the box's `clear_down`: items (20, 35, 22) -> (20, 20, 0); world (9230, 9230, 3) ->
    // (9230, 9230, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (9512, 9862, 8560) -> (9512, 9862, 8555).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1938, 1938, 50)
    // -> (1938, 1938, 6).
    // Item 4226, a bird walked on neither line: units (9512, 9862, 8555) -> (9512, 9422, 8205), guys (2191, 2345, 165) -> (2191, 2191, 11).
    // Item 4228, a path stack's `size` its high water: units (9512, 9422, 8205) -> (9512, 9422, 8166).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (25, 25, 1) -> (25, 25, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (9512, 9422, 8166) -> (9512, 9428, 7294).
    // Item 4234, a cast's three ranges walked: units (9512, 9428, 7294) -> (9512, 9503, 7181).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (9512, 9503, 7181) -> (9512, 9503, 7180).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (9512, 9503, 7180) -> (9512, 9512, 120).
    // Item 4244, a mine's `mtn`: builds (1938, 1938, 6) -> (1938, 1938, 4).
    // Item 4262, a wonder's entry in its wonder list: builds (1938, 1938, 4) -> (1938, 1938, 2).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (9512, 9512,
    // 120) -> (9512, 9512, 109); guys (2191, 2191, 11) -> (2191, 2191, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (586, 586, 4) -> (586, 586, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (9512, 9512, 109) -> (9512, 9512, 73).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (9512, 9512, 73) -> (9512, 9512, 55).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (1938, 1938, 1) -> (1938, 1938, 0).
    // Item 4511, a unit host's chain is the order of entry: units (9512, 9512, 55) -> (9512, 9512, 0).
    (
        "run1293",
        3606,
        [
            (9512, 9512, 0),
            (1938, 1938, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (586, 586, 0),
            (2191, 2191, 0),
            (271, 271, 0),
            (25, 25, 0),
            (20, 20, 0),
            (330, 330, 0),
            (9230, 9230, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (8216, 8852, 7275) -> (8216, 8852, 7208); builds (2123,
    // 2123, 74) -> (2123, 2123, 59); groups (688, 688, 12) -> (688, 688, 11); guys (2242, 2473, 338)
    // -> (2242, 2473, 238); world (9490, 7903, 6488) -> (9490, 9490, 5).
    // Item 4209, the box's `clear_down`: items (10, 35, 28) -> (10, 10, 0); world (9490, 9490, 5) ->
    // (9490, 9490, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (8216, 8852, 7208) -> (8216, 8852, 7202).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2123, 2123, 59)
    // -> (2123, 2123, 18).
    // Item 4226, a bird walked on neither line: units (8216, 8852, 7202) -> (8216, 8162, 6573), guys (2242, 2473, 238) -> (2242, 2242, 7).
    // Item 4228, a path stack's `size` its high water: units (8216, 8162, 6573) -> (8216, 8162, 6548).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 3) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (8216, 8162, 6548) -> (8216, 8171, 7049).
    // Item 4234, a cast's three ranges walked: units (8216, 8171, 7049) -> (8216, 8183, 6974).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (8216, 8183, 6974) -> (8216, 8189, 7046).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (8216, 8189, 7046) -> (8216, 8189, 7044).
    // Item 4244, a mine's `mtn`: builds (2123, 2123, 18) -> (2123, 2123, 16).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (688, 688, 11) -> (688, 688, 10).
    // Item 4258, `Group::add`'s OR of its new member's role: groups (688, 688, 10) -> (688, 688, 9).
    // Item 4262, a wonder's entry in its wonder list: builds (2123, 2123, 16) -> (2123, 2123, 14).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2123, 2123, 14) -> (2123, 2123, 4), leaders (271, 271, 8) -> (271, 271, 4).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (8216, 8216,
    // 68) -> (8216, 8216, 61); guys (2242, 2242, 7) -> (2242, 2242, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2123, 2123, 2) -> (2123, 2123, 0).
    // Item 4422, the swarm's form -1: groups (688, 688, 9) -> (688, 688, 8).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (688, 688, 8) -> (688, 688, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (8216, 8216, 61) -> (8216, 8216, 36).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (8216, 8216, 36) -> (8216, 8216, 25).
    // Item 4511, a unit host's chain is the order of entry: units (8216, 8216, 25) -> (8216, 8216, 0).
    (
        "run1294",
        4473,
        [
            (8216, 8216, 0),
            (2123, 2123, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (688, 688, 0),
            (2242, 2242, 0),
            (271, 271, 0),
            (27, 27, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9490, 9490, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (9905, 10501, 9382) -> (9905, 10501, 9324); builds (2163,
    // 2163, 80) -> (2163, 2163, 64); groups (682, 682, 11) -> (682, 682, 10); guys (2172, 2403, 340)
    // -> (2172, 2403, 240); world (9470, 7883, 6497) -> (9470, 9470, 5).
    // Item 4209, the box's `clear_down`: items (5, 35, 32) -> (5, 5, 0); world (9470, 9470, 5) ->
    // (9470, 9470, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (9905, 10501, 9324) -> (9905, 10501, 9322).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2163, 2163, 64)
    // -> (2163, 2163, 22).
    // Item 4226, a bird walked on neither line: units (9905, 10501, 9322) -> (9905, 9836, 8734), guys (2172, 2403, 240) -> (2172, 2172, 9).
    // Item 4228, a path stack's `size` its high water: units (9905, 9836, 8734) -> (9905, 9836, 8715).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 3) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (9905, 9836, 8715) -> (9905, 9845, 7275).
    // Item 4234, a cast's three ranges walked: units (9905, 9845, 7275) -> (9905, 9854, 8666).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (9905, 9854, 8666) -> (9905, 9866, 8616).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (9905, 9866, 8616) -> (9905, 9866, 8613).
    // Item 4244, a mine's `mtn`: builds (2163, 2163, 22) -> (2163, 2163, 20).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (682, 682, 10) -> (682, 682, 9).
    // Item 4262, a wonder's entry in its wonder list: builds (2163, 2163, 20) -> (2163, 2163, 17).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2163, 2163, 17) -> (2163, 2163, 7), leaders (271, 271, 8) -> (271, 271, 4).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (9905, 9905,
    // 58) -> (9905, 9905, 52); guys (2172, 2172, 9) -> (2172, 2172, 3).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2163, 2163, 4) -> (2163, 2163, 0).
    // Item 4422, the swarm's form -1: groups (682, 682, 9) -> (682, 682, 8).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (682, 682, 8) -> (682, 682, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (9905, 9905, 52) -> (9905, 9905, 34).
    // Item 4439, a passenger lands with its figures' `last` on its seat (`come_out`'s
    // `set_new_location(…, 1, 1)`): units (9905, 9905, 34) -> (9905, 9905, 33); guys (2172, 2172,
    // 3) -> (2172, 2172, 2).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (9905, 9905, 33) -> (9905, 9905, 22).
    // Item 4453, a push after the pushed unit's walk leaves guy_flags 0x2: units (9905, 9905, 22) -> (9905, 9905, 20), guys (2172, 2172, 2) -> (2172, 2172, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9470, 9470, 1) -> (9470, 9470, 0).
    // Item 4511, a unit host's chain is the order of entry: units (9905, 9905, 20) -> (9905, 9905, 0).
    (
        "run1296",
        4632,
        [
            (9905, 9905, 0),
            (2163, 2163, 0),
            (0, 0, 0),
            (0, 0, 0),
            (6, 6, 0),
            (682, 682, 0),
            (2172, 2172, 0),
            (271, 271, 0),
            (27, 27, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9470, 9470, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5488, 5902, 4705) -> (5488, 5902, 4638); builds (2029,
    // 2029, 78) -> (2029, 2029, 64); groups (616, 616, 4) -> (616, 616, 1); guys (1616, 1784, 269) ->
    // (1616, 1784, 169); cities (23, 23, 2) -> (23, 23, 1); world (9448, 7861, 6596) -> (9448, 9448,
    // 4).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9448, 9448, 4) ->
    // (9448, 9448, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5488, 5902, 4638) -> (5488, 5902, 4636).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2029, 2029, 64)
    // -> (2029, 2029, 7).
    // Item 4226, a bird walked on neither line: units (5488, 5902, 4636) -> (5488, 5422, 4233), guys (1616, 1784, 169) -> (1616, 1616, 1).
    // Item 4228, a path stack's `size` its high water: units (5488, 5422, 4233) -> (5488, 5422, 4208).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (23, 23, 1) -> (23, 23, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5488, 5422, 4208) -> (5488, 5425, 4035).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5488, 5425, 4035) -> (5488, 5431, 4036).
    // Item 4244, a mine's `mtn`: builds (2029, 2029, 7) -> (2029, 2029, 4).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (616, 616, 1) -> (616, 616, 0).
    // Item 4262, a wonder's entry in its wonder list: builds (2029, 2029, 4) -> (2029, 2029, 2).
    // Item 4266, a guard order's walker: units (5488, 5431, 4036) -> (5488, 5485, 3903).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (5488, 5488,
    // 20) -> (5488, 5488, 19); guys (1616, 1616, 1) -> (1616, 1616, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5488, 5488, 19) -> (5488, 5488, 13).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5488, 5488, 13) -> (5488, 5488, 6).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2029, 2029, 1) -> (2029, 2029, 0).
    // Item 4511, a unit host's chain is the order of entry: units (5488, 5488, 6) -> (5488, 5488, 1).
    // Item 4505, a gatherer chain is one link a unit (`Build::add_gatherer`):
    // units (5488, 5488, 1) -> (5488, 5488, 0), `507 9 gather_down` ours -1,
    // theirs 21 -> agree.
    (
        "run1304",
        3865,
        [
            (5488, 5488, 0),
            (2029, 2029, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (616, 616, 0),
            (1616, 1616, 0),
            (271, 271, 0),
            (23, 23, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9448, 9448, 0),
        ],
    ),
    // Item 4205, the built start: units (4968, 4832, 4109) -> (4968, 4832, 4054); builds (1882,
    // 1882, 53) -> (1882, 1882, 42); cities (35, 35, 3) -> (35, 35, 1); world (7585, 7569,
    // 4445) -> (7585, 7585, 8).
    // Item 4209, the box's `clear_down`: items (70, 110, 62) -> (70, 70, 0); world (7585, 7585, 8) ->
    // (7585, 7585, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4968, 4832, 4054) -> (4968, 4832, 4048).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1882, 1882, 42)
    // -> (1882, 1882, 3).
    // Item 4226, a bird walked on neither line: units (4968, 4832, 4048) -> (4968, 4632, 4065), guys (1327, 1397, 70) -> (1327, 1327, 0).
    // Item 4228, a path stack's `size` its high water: units (4968, 4632, 4065) -> (4968, 4632, 4050).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (35, 35, 1) -> (35, 35, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4968, 4632, 4050) -> (4968, 4644, 4065).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4968, 4644, 4065) -> (4968, 4662, 4059).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4968, 4662, 4059) -> (4968, 4662, 4058).
    // Item 4244, a mine's `mtn`: builds (1882, 1882, 3) -> (1882, 1882, 2).
    // Item 4262, a wonder's entry in its wonder list: builds (1882, 1882, 2) -> (1882, 1882, 0).
    // Item 4266, a guard order's walker: units (4968, 4662, 4058) -> (4968, 4965, 3669).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4968, 4968, 5) -> (4968, 4968, 0).
    (
        "run1305b",
        4181,
        [
            (4968, 4968, 0),
            (1882, 1882, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1327, 1327, 0),
            (271, 271, 0),
            (35, 35, 0),
            (70, 70, 0),
            (120, 120, 0),
            (7585, 7585, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (8490, 8757, 7447) -> (8490, 8757, 7392); builds (2140,
    // 2140, 78) -> (2140, 2140, 67); groups (652, 652, 10) -> (652, 652, 5); guys (2197, 2323, 235) ->
    // (2197, 2323, 135); cities (39, 39, 3) -> (39, 39, 1); world (9476, 7889, 6506) -> (9476, 9476,
    // 7).
    // Item 4209, the box's `clear_down`: items (5, 35, 31) -> (5, 5, 0); world (9476, 9476, 7) ->
    // (9476, 9476, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (8490, 8757, 7392) -> (8490, 8757, 7384).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2140, 2140, 67)
    // -> (2140, 2140, 13).
    // Item 4226, a bird walked on neither line: units (8490, 8757, 7384) -> (8490, 8397, 7122), guys (2197, 2323, 135) -> (2197, 2197, 9).
    // Item 4228, a path stack's `size` its high water: units (8490, 8397, 7122) -> (8490, 8397, 7078).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (330, 330, 4) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (8490, 8397, 7078) -> (8490, 8406, 7172).
    // Item 4234, a cast's three ranges walked: units (8490, 8406, 7172) -> (8490, 8445, 7099).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (8490, 8445, 7099) -> (8490, 8448, 7112).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (8490, 8448, 7112) -> (8490, 8448, 7106).
    // Item 4244, a mine's `mtn`: builds (2140, 2140, 13) -> (2140, 2140, 11).
    // Item 4258, `Group::add`'s OR of its new member's role: groups (652, 652, 5) -> (652, 652, 4).
    // Item 4262, a wonder's entry in its wonder list: builds (2140, 2140, 11) -> (2140, 2140, 9).
    // Item 4266, a guard order's walker: units (8490, 8448, 7106) -> (8490, 8451, 7004).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (8490, 8490,
    // 86) -> (8490, 8490, 78); guys (2197, 2197, 9) -> (2197, 2197, 1).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2140, 2140, 4) -> (2140, 2140, 3).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (652, 652, 4) -> (652, 652, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (8490, 8490, 78) -> (8490, 8490, 47).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (8490, 8490, 47) -> (8490, 8490, 42).
    // Item 4450, `City::calc_gather`'s bytes kept to the reassembly: cities (39, 39, 1) -> (39, 39, 0).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2140, 2140, 3) -> (2140, 2140, 2).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9476, 9476, 1) -> (9476, 9476, 0).
    // Item 4511, a unit host's chain is the order of entry: units (8490, 8490, 42) -> (8490, 8490, 2).
    // Item 4660, the stored heights (`Wall::init`'s `update_z` walk on the chained units alone):
    // units (8490, 8490, 2) -> (8490, 8490, 0); guys (2197, 2197, 1) -> (2197, 2197, 0).
    // Item 4854, `get_cost`'s Versailles term (who=1's `1/2005` epoch at half its wealth):
    // builds (2140, 2140, 2) -> (2140, 2140, 0); leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run1320b",
        5066,
        [
            (8490, 8490, 0),
            (2140, 2140, 0),
            (0, 0, 0),
            (9, 9, 0),
            (2, 2, 0),
            (652, 652, 0),
            (2197, 2197, 0),
            (271, 271, 0),
            (39, 39, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9476, 9476, 0),
        ],
    ),
    // Item 4205, the built start: units (3933, 4098, 3225) -> (3933, 4098, 3168); builds (1792,
    // 1792, 44) -> (1792, 1792, 28); cities (27, 27, 2) -> (27, 27, 1); world (7615, 7599,
    // 4535) -> (7615, 7615, 4).
    // Item 4209, the box's `clear_down`: items (90, 110, 44) -> (90, 90, 0); world (7615, 7615, 4) ->
    // (7615, 7615, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3933, 4098, 3168) -> (3933, 4098, 3164).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1792, 1792, 28)
    // -> (1792, 1792, 2).
    // Item 4226, a bird walked on neither line: units (3933, 4098, 3164) -> (3933, 3708, 3025), guys (1029, 1162, 133) -> (1029, 1029, 0).
    // Item 4228, a path stack's `size` its high water: units (3933, 3708, 3025) -> (3933, 3708, 3005).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3933, 3708, 3005) -> (3933, 3717, 2990).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (3933, 3717, 2990) -> (3933, 3720, 3013).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3933, 3720, 3013) -> (3933, 3720, 3008).
    // Item 4244, a mine's `mtn`: builds (1792, 1792, 2) -> (1792, 1792, 1).
    // Item 4266, a guard order's walker: units (3933, 3720, 3008) -> (3933, 3903, 2974).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3933, 3933, 5) -> (3933, 3933, 0).
    (
        "run1323b",
        3052,
        [
            (3933, 3933, 0),
            (1792, 1792, 0),
            (0, 0, 0),
            (3, 3, 0),
            (2, 2, 0),
            (544, 544, 0),
            (1029, 1029, 0),
            (271, 271, 0),
            (27, 27, 0),
            (90, 90, 0),
            (120, 120, 0),
            (7615, 7615, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (7276, 7557, 6190) -> (7276, 7557, 6127); builds (1918,
    // 1918, 87) -> (1918, 1918, 75); guys (2055, 2188, 242) -> (2055, 2188, 142); cities (27, 27, 2)
    // -> (27, 27, 1); world (9466, 7879, 6370) -> (9466, 9466, 4).
    // Item 4209, the box's `clear_down`: items (20, 35, 21) -> (20, 20, 0); world (9466, 9466, 4) ->
    // (9466, 9466, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (7276, 7557, 6127) -> (7276, 7557, 6122).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1918, 1918, 75)
    // -> (1918, 1918, 13).
    // Item 4226, a bird walked on neither line: units (7276, 7557, 6122) -> (7276, 7177, 5851), guys (2055, 2188, 142) -> (2055, 2055, 9).
    // Item 4228, a path stack's `size` its high water: units (7276, 7177, 5851) -> (7276, 7177, 5824).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0), goods (330, 330, 4) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (7276, 7177, 5824) -> (7276, 7186, 6191).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (7276, 7186, 6191) -> (7276, 7198, 6066).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (7276, 7198, 6066) -> (7276, 7198, 6063).
    // Item 4244, a mine's `mtn`: builds (1918, 1918, 13) -> (1918, 1918, 11).
    // Item 4262, a wonder's entry in its wonder list: builds (1918, 1918, 11) -> (1918, 1918, 9).
    // Item 4266, a guard order's walker: units (7276, 7198, 6063) -> (7276, 7237, 5305).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (7276, 7276,
    // 94) -> (7276, 7276, 85); guys (2055, 2055, 9) -> (2055, 2055, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (1918, 1918, 4) -> (1918, 1918, 2).
    // Item 4422, the swarm's form -1: groups (676, 676, 9) -> (676, 676, 8).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (676, 676, 8) -> (676, 676, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (7276, 7276, 85) -> (7276, 7276, 56).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (7276, 7276, 56) -> (7276, 7276, 45).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (1918, 1918, 2) -> (1918, 1918, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9466, 9466, 1) -> (9466, 9466, 0).
    // Item 4511, a unit host's chain is the order of entry: units (7276, 7276, 45) -> (7276, 7276, 0).
    (
        "run1324c",
        4904,
        [
            (7276, 7276, 0),
            (1918, 1918, 0),
            (0, 0, 0),
            (15, 15, 0),
            (2, 2, 0),
            (676, 676, 0),
            (2055, 2055, 0),
            (271, 271, 0),
            (27, 27, 0),
            (20, 20, 0),
            (330, 330, 0),
            (9466, 9466, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (10367, 11043, 9354) -> (10367, 11043, 9288); builds (2521,
    // 2521, 93) -> (2521, 2521, 79); groups (682, 682, 13) -> (682, 682, 8); guys (2706, 2965, 373) ->
    // (2706, 2965, 273); world (9666, 8079, 6675) -> (9666, 9666, 6).
    // Item 4209, the box's `clear_down`: items (10, 35, 27) -> (10, 10, 0); world (9666, 9666, 6) ->
    // (9666, 9666, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (10367, 11043, 9288) -> (10367, 11043, 9283).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2521, 2521, 79)
    // -> (2521, 2521, 12).
    // Item 4226, a bird walked on neither line: units (10367, 11043, 9283) -> (10367, 10283, 8611), guys (2706, 2965, 273) -> (2706, 2706, 14).
    // Item 4228, a path stack's `size` its high water: units (10367, 10283, 8611) -> (10367, 10283, 8564).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (43, 43, 5) -> (43, 43, 2), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (10367, 10283, 8564) -> (10367, 10298, 7068).
    // Item 4234, a cast's three ranges walked: units (10367, 10298, 7068) -> (10367, 10352, 6938).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (10367, 10352, 6938) -> (10367, 10352, 6935).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (10367, 10352, 6935) -> (10367, 10352, 6933).
    // Item 4244, a mine's `mtn`: builds (2521, 2521, 12) -> (2521, 2521, 10).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (10367, 10352, 6933) -> (10367, 10352, 6932); guys (2706, 2706, 14) -> (2706, 2706, 13).
    // Item 4262, a wonder's entry in its wonder list: builds (2521, 2521, 10) -> (2521, 2521, 7).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (10367,
    // 10367, 132) -> (10367, 10367, 119); guys (2706, 2706, 13) -> (2706, 2706, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2521, 2521, 4) -> (2521, 2521, 2).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (682, 682, 8) -> (682, 682, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (10367, 10367, 119) -> (10367, 10367, 82).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (10367, 10367, 82) -> (10367, 10367, 70).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2521, 2521, 2) -> (2521, 2521, 0).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (10367, 10367, 70) -> (10367, 10367, 68).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9666, 9666, 1) -> (9666, 9666, 0).
    // Item 4511, a unit host's chain is the order of entry: units (10367, 10367, 68) -> (10367, 10367, 3).
    // Item 4592, a city's `vans` in the order the links were made (theirs'
    // who=1 city 3 holds `(4,1) (3,1)`, which a walk by slot wrote `(3,1)
    // (4,1)`): cities (43, 43, 2) -> (43, 43, 0).
    // Item 4907, the resource cheat raises no economy flag; a reused number keeps its trench_angle: units (10367, 10367, 3) -> (10367, 10367, 0).
    (
        "run1325c",
        5578,
        [
            (10367, 10367, 0),
            (2521, 2521, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (682, 682, 0),
            (2706, 2706, 0),
            (271, 271, 0),
            (43, 43, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9666, 9666, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6268, 6911, 5540) -> (6268, 6911, 5474); builds (2161,
    // 2161, 86) -> (2161, 2161, 72); groups (616, 616, 9) -> (616, 616, 7); guys (1993, 2224, 341) ->
    // (1993, 2224, 241); cities (30, 30, 2) -> (30, 30, 1); world (9244, 7657, 5995) -> (9244, 9244,
    // 3).
    // Item 4209, the box's `clear_down`: builds (2161, 2161, 72) -> (2161, 2161, 71); items (15, 35,
    // 26) -> (15, 15, 0); world (9244, 9244, 3) -> (9244, 9244, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (6268, 6911, 5474) -> (6268, 6911, 5466).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2161, 2161, 71)
    // -> (2161, 2161, 8).
    // Item 4226, a bird walked on neither line: units (6268, 6911, 5466) -> (6268, 6241, 4824), guys (1993, 2224, 241) -> (1993, 1993, 10).
    // Item 4228, a path stack's `size` its high water: units (6268, 6241, 4824) -> (6268, 6241, 4790).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 1) -> (30, 30, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6268, 6241, 4790) -> (6268, 6250, 5138).
    // Item 4234, a cast's three ranges walked: units (6268, 6250, 5138) -> (6268, 6256, 5148).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6268, 6256, 5148) -> (6268, 6256, 5147).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6268, 6256, 5147) -> (6268, 6256, 5145).
    // Item 4244, a mine's `mtn`: builds (2161, 2161, 8) -> (2161, 2161, 5).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (616, 616, 7) -> (616, 616, 4).
    // Item 4262, a wonder's entry in its wonder list: builds (2161, 2161, 5) -> (2161, 2161, 3).
    // Item 4266, a guard order's walker: units (6268, 6256, 5145) -> (6268, 6259, 5141).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6268, 6268,
    // 81) -> (6268, 6268, 71); guys (1993, 1993, 10) -> (1993, 1993, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (616, 616, 4) -> (616, 616, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6268, 6268, 71) -> (6268, 6268, 50).
    // Item 4511, a unit host's chain is the order of entry: units (6268, 6268, 50) -> (6268, 6268, 0).
    (
        "run1326",
        4567,
        [
            (6268, 6268, 0),
            (2161, 2161, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (616, 616, 0),
            (1993, 1993, 0),
            (271, 271, 0),
            (30, 30, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9244, 9244, 0),
        ],
    ),
    // Item 4205, the built start: units (13393, 13427, 11988) -> (13393, 13427, 11927); builds
    // (4230, 4230, 113) -> (4230, 4230, 98); guys (3459, 3774, 361) -> (3459, 3774, 325); world
    // (8592, 7873, 5834) -> (8592, 8592, 16).
    // Item 4209, the box's `clear_down`: builds (4230, 4230, 98) -> (4230, 4230, 97); items (25, 110,
    // 94) -> (25, 25, 0); world (8592, 8592, 16) -> (8592, 8592, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (13393, 13427, 11927) -> (13393, 13427, 11925).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (4230, 4230, 97)
    // -> (4230, 4230, 23).
    // Item 4226, a bird walked on neither line: units (13393, 13427, 11925) -> (13393, 12502, 11980), guys (3459, 3774, 325) -> (3459, 3459, 10).
    // Item 4228, a path stack's `size` its high water: units (13393, 12502, 11980) -> (13393, 12502, 11962).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (59, 59, 6) -> (59, 59, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (13393, 12502, 11962) -> (13393, 12523, 12044).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (13393, 12523, 12044) -> (13393, 12535, 12068).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (13393, 12535, 12068) -> (13393, 12535, 12067).
    // Item 4244, a mine's `mtn`: builds (4230, 4230, 23) -> (4230, 4230, 19).
    // Item 4262, a wonder's entry in its wonder list: builds (4230, 4230, 19) -> (4230, 4230, 16).
    // Item 4266, a guard order's walker: units (13393, 12535, 12067) -> (13393, 13375, 4046).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (4230, 4230, 14) -> (4230, 4230, 0).
    // Item 4422, the swarm's form -1: groups (574, 574, 2) -> (574, 574, 0).
    // Item 4451, a reused number keeps its figure array's allocation: units (13393, 13393, 10) -> (13393, 13393, 0), guys (3459, 3459, 10) -> (3459, 3459, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (8592, 8592, 1) -> (8592, 8592, 0).
    (
        "run1327",
        10930,
        [
            (13393, 13393, 0),
            (4230, 4230, 0),
            (0, 0, 0),
            (0, 0, 0),
            (4, 4, 0),
            (574, 574, 0),
            (3459, 3459, 0),
            (271, 271, 0),
            (59, 59, 0),
            (25, 25, 0),
            (180, 180, 0),
            (8592, 8592, 0),
        ],
    ),
    // Item 4205, the built start: units (5746, 5891, 4421) -> (5746, 5891, 4373); builds (2354,
    // 2354, 75) -> (2354, 2354, 59); guys (1463, 1638, 211) -> (1463, 1638, 175); world (8244,
    // 7525, 5179) -> (8244, 8244, 5).
    // Item 4209, the box's `clear_down`: builds (2354, 2354, 59) -> (2354, 2354, 58); items (80, 110,
    // 54) -> (80, 80, 0); world (8244, 8244, 5) -> (8244, 8244, 0).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2354, 2354, 58)
    // -> (2354, 2354, 7).
    // Item 4226, a bird walked on neither line: units (5746, 5891, 4373) -> (5746, 5386, 4498), guys (1463, 1638, 175) -> (1463, 1463, 0).
    // Item 4228, a path stack's `size` its high water: units (5746, 5386, 4498) -> (5746, 5386, 4477).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5746, 5386, 4477) -> (5746, 5395, 4711).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5746, 5395, 4711) -> (5746, 5407, 4697).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5746, 5407, 4697) -> (5746, 5407, 4694).
    // Item 4244, a mine's `mtn`: builds (2354, 2354, 7) -> (2354, 2354, 5).
    // Item 4266, a guard order's walker: units (5746, 5407, 4694) -> (5746, 5653, 4838).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (5746, 5746, 2) -> (5746, 5746, 1).
    // Item 4422, the swarm's form -1: groups (580, 580, 5) -> (580, 580, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5746, 5746, 1) -> (5746, 5746, 0).
    (
        "run1332a",
        3627,
        [
            (5746, 5746, 0),
            (2354, 2354, 0),
            (0, 0, 0),
            (48, 48, 0),
            (14, 14, 0),
            (580, 580, 0),
            (1463, 1463, 0),
            (271, 271, 0),
            (30, 30, 0),
            (80, 80, 0),
            (180, 180, 0),
            (8244, 8244, 0),
        ],
    ),
    // Item 4205, the built start: units (4745, 4928, 3951) -> (4745, 4928, 3885); builds (2237,
    // 2237, 74) -> (2237, 2237, 60); guys (1352, 1492, 179) -> (1352, 1492, 143); world (8328,
    // 7609, 5258) -> (8328, 8328, 7).
    // Item 4209, the box's `clear_down`: builds (2237, 2237, 60) -> (2237, 2237, 59); items (75, 110,
    // 56) -> (75, 75, 0); world (8328, 8328, 7) -> (8328, 8328, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (4745, 4928, 3885) -> (4745, 4928, 3883).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2237, 2237, 59)
    // -> (2237, 2237, 10).
    // Item 4226, a bird walked on neither line: units (4745, 4928, 3883) -> (4745, 4523, 3712), guys (1352, 1492, 143) -> (1352, 1352, 3).
    // Item 4228, a path stack's `size` its high water: units (4745, 4523, 3712) -> (4745, 4523, 3686).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0), goods (180, 180, 1) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4745, 4523, 3686) -> (4745, 4532, 3677).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4745, 4532, 3677) -> (4745, 4541, 3675).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4745, 4541, 3675) -> (4745, 4541, 3673).
    // Item 4244, a mine's `mtn`: builds (2237, 2237, 10) -> (2237, 2237, 9).
    // Item 4257, the garrison chain's order: builds (2237, 2237, 9) -> (2237, 2237, 6).
    // Item 4262, a wonder's entry in its wonder list: builds (2237, 2237, 6) -> (2237, 2237, 5).
    // Item 4266, a guard order's walker: units (4745, 4541, 3673) -> (4745, 4718, 3501).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4415, the oil-well stand's cur_time: units (4745, 4745, 11) -> (4745, 4745, 10), guys (1352, 1352, 3) -> (1352, 1352, 2).
    // Item 4422, the swarm's form -1: groups (562, 562, 2) -> (562, 562, 0).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: units (4745, 4745, 10) -> (4745, 4745, 9), guys (1352, 1352, 2) -> (1352, 1352, 1).
    // Item 4441, `mask_me` walks a footprint column by column: world (8328, 8328, 2) -> (8328, 8328, 0).
    // Item 4430, a SAME_AS piece's own RData +0x88, the A7V's turret vector at 0.9: units (4745, 4745, 9) -> (4745, 4745, 8), guys (1352, 1352, 1) -> (1352, 1352, 0).
    // Item 4443 (on 4430), the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4745, 4745, 8) -> (4745, 4745, 1).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (4745, 4745, 1) -> (4745, 4745, 0).
    (
        "run1351",
        4303,
        [
            (4745, 4745, 0),
            (2237, 2237, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (562, 562, 0),
            (1352, 1352, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8328, 8328, 0),
        ],
    ),
    // Item 4205, the built start: units (4512, 4732, 3134) -> (4512, 4732, 3067); builds (2143,
    // 2143, 75) -> (2143, 2143, 61); guys (1286, 1426, 176) -> (1286, 1426, 140); cities (30,
    // 30, 2) -> (30, 30, 1); world (8298, 7579, 5257) -> (8298, 8298, 7).
    // Item 4209, the box's `clear_down`: builds (2143, 2143, 61) -> (2143, 2143, 60); items (75, 110,
    // 56) -> (75, 75, 0); world (8298, 8298, 7) -> (8298, 8298, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (4512, 4732, 3067) -> (4512, 4732, 3062).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2143, 2143, 60)
    // -> (2143, 2143, 7).
    // Item 4226, a bird walked on neither line: units (4512, 4732, 3062) -> (4512, 4332, 2977), guys (1286, 1426, 140) -> (1286, 1286, 0).
    // Item 4228, a path stack's `size` its high water: units (4512, 4332, 2977) -> (4512, 4332, 2952).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 1) -> (30, 30, 0), goods (180, 180, 1) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4512, 4332, 2952) -> (4512, 4341, 3401).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4512, 4341, 3401) -> (4512, 4341, 3400).
    // Item 4244, a mine's `mtn`: builds (2143, 2143, 7) -> (2143, 2143, 6).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 3) -> (556, 556, 2).
    // Item 4257, the garrison chain's order: builds (2143, 2143, 6) -> (2143, 2143, 4).
    // Item 4266, a guard order's walker: units (4512, 4341, 3400) -> (4512, 4509, 3036).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (556, 556, 2) -> (556, 556, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8298, 8298, 1) -> (8298, 8298, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4512, 4512, 11) -> (4512, 4512, 0).
    (
        "run1351c",
        3521,
        [
            (4512, 4512, 0),
            (2143, 2143, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (556, 556, 0),
            (1286, 1286, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8298, 8298, 0),
        ],
    ),
    // Item 4205, the built start: units (3610, 3841, 2961) -> (3610, 3841, 2904); builds (1836,
    // 1836, 45) -> (1836, 1836, 29); cities (27, 27, 2) -> (27, 27, 1); world (7777, 7761,
    // 4777) -> (7777, 7777, 6).
    // Item 4209, the box's `clear_down`: items (80, 110, 51) -> (80, 80, 0); world (7777, 7777, 6) ->
    // (7777, 7777, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (3610, 3841, 2904) -> (3610, 3841, 2898).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1836, 1836, 29)
    // -> (1836, 1836, 6).
    // Item 4226, a bird walked on neither line: units (3610, 3841, 2898) -> (3610, 3427, 2696), guys (902, 1042, 140) -> (902, 902, 0).
    // Item 4228, a path stack's `size` its high water: units (3610, 3427, 2696) -> (3610, 3427, 2682).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3610, 3427, 2682) -> (3610, 3436, 2699).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (3610, 3436, 2699) -> (3610, 3439, 2708).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3610, 3439, 2708) -> (3610, 3439, 2704).
    // Item 4244, a mine's `mtn`: builds (1836, 1836, 6) -> (1836, 1836, 5).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 4) -> (556, 556, 2).
    // Item 4257, the garrison chain's order: builds (1836, 1836, 5) -> (1836, 1836, 3).
    // Item 4266, a guard order's walker: units (3610, 3439, 2704) -> (3610, 3595, 2753).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3610, 3610, 6) -> (3610, 3610, 4).
    // Item 4422, the swarm's form -1: groups (556, 556, 2) -> (556, 556, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (7777, 7777, 1) -> (7777, 7777, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3610, 3610, 4) -> (3610, 3610, 0).
    (
        "run1355",
        2933,
        [
            (3610, 3610, 0),
            (1836, 1836, 0),
            (0, 0, 0),
            (3, 3, 0),
            (2, 2, 0),
            (556, 556, 0),
            (902, 902, 0),
            (271, 271, 0),
            (27, 27, 0),
            (80, 80, 0),
            (120, 120, 0),
            (7777, 7777, 0),
        ],
    ),
    // Item 4205, the built start: units (5707, 5937, 4835) -> (5707, 5937, 4771); builds (1977,
    // 1977, 59) -> (1977, 1977, 43); guys (1427, 1602, 211) -> (1427, 1602, 175); cities (30,
    // 30, 3) -> (30, 30, 1); world (8528, 7809, 5790) -> (8528, 8528, 7).
    // Item 4209, the box's `clear_down`: items (75, 110, 59) -> (75, 75, 0); world (8528, 8528, 7) ->
    // (8528, 8528, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5707, 5937, 4771) -> (5707, 5937, 4766).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1977, 1977, 43)
    // -> (1977, 1977, 3).
    // Item 4226, a bird walked on neither line: units (5707, 5937, 4766) -> (5707, 5422, 4648), guys (1427, 1602, 175) -> (1427, 1427, 0).
    // Item 4228, a path stack's `size` its high water: units (5707, 5422, 4648) -> (5707, 5422, 4629).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 1) -> (30, 30, 0), goods (180, 180, 1) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5707, 5422, 4629) -> (5707, 5431, 4576).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5707, 5431, 4576) -> (5707, 5434, 4597).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5707, 5434, 4597) -> (5707, 5434, 4595).
    // Item 4244, a mine's `mtn`: builds (1977, 1977, 3) -> (1977, 1977, 2).
    // Item 4262, a wonder's entry in its wonder list: builds (1977, 1977, 2) -> (1977, 1977, 1).
    // Item 4266, a guard order's walker: units (5707, 5434, 4595) -> (5707, 5701, 4203).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4320, the score's dirty bits (`0x800000`, `0x1000000`) emitted, leader 1's 0x800003 agreeing: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (568, 568, 2) -> (568, 568, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5707, 5707, 10) -> (5707, 5707, 0).
    (
        "run1357",
        3439,
        [
            (5707, 5707, 0),
            (1977, 1977, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (568, 568, 0),
            (1427, 1427, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8528, 8528, 0),
        ],
    ),
    // Item 4205, the built start: units (6464, 6432, 5647) -> (6464, 6432, 5603); builds (2974,
    // 2974, 108) -> (2974, 2974, 94); cities (48, 48, 4) -> (48, 48, 3); world (8007, 7991,
    // 5220) -> (8007, 8007, 12).
    // Item 4209, the box's `clear_down`: items (60, 110, 69) -> (60, 60, 0); world (8007, 8007, 12) ->
    // (8007, 8007, 2).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2974, 2974, 94)
    // -> (2974, 2974, 33).
    // Item 4226, a bird walked on neither line: units (6464, 6432, 5603) -> (6464, 6023, 5643), guys (1584, 1724, 144) -> (1584, 1584, 4).
    // Item 4228, a path stack's `size` its high water: units (6464, 6023, 5643) -> (6464, 6023, 5626).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (48, 48, 3) -> (48, 48, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6464, 6023, 5626) -> (6464, 6041, 5597).
    // Item 4234, a cast's three ranges walked: units (6464, 6041, 5597) -> (6464, 6044, 5583).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6464, 6044, 5583) -> (6464, 6137, 5632).
    // Item 4244, a mine's `mtn`: builds (2974, 2974, 33) -> (2974, 2974, 31).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (6464, 6137, 5632) -> (6464, 6137, 5631); guys (1584, 1584, 4) -> (1584, 1584, 3).
    // Item 4257, the garrison chain's order: builds (2974, 2974, 31) -> (2974, 2974, 29).
    // Item 4262, a wonder's entry in its wonder list: builds (2974, 2974, 29) -> (2974, 2974, 25).
    // Item 4266, a guard order's walker: units (6464, 6137, 5631) -> (6464, 6455, 3439).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2974, 2974, 15) -> (2974, 2974, 13).
    // Item 4415, the oil-well stand's cur_time: units (6464, 6464, 9) -> (6464, 6464, 7), guys (1584, 1584, 3) -> (1584, 1584, 1).
    // Item 4422, the swarm's form -1: groups (568, 568, 3) -> (568, 568, 0).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: units (6464, 6464, 7) -> (6464, 6464, 6), guys (1584, 1584, 1) -> (1584, 1584, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8007, 8007, 2) -> (8007, 8007, 1).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6464, 6464, 6) -> (6464, 6464, 1).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (8007, 8007, 1) -> (8007, 8007, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2974, 2974, 13) -> (2974, 2974, 12).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6464, 6464, 1) -> (6464, 6464, 0).
    // Item 4857, Angkor Wat's quarter off who=1's Barracks, Stable and Auto Plant units (`get_cost:313`–`:319`): builds (2974, 2974, 12) -> (2974, 2974, 0), leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run1359",
        5619,
        [
            (6464, 6464, 0),
            (2974, 2974, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (568, 568, 0),
            (1584, 1584, 0),
            (271, 271, 0),
            (48, 48, 0),
            (60, 60, 0),
            (120, 120, 0),
            (8007, 8007, 0),
        ],
    ),
    // Item 4205, the built start: units (6408, 6424, 5583) -> (6408, 6424, 5539); builds (2974,
    // 2974, 110) -> (2974, 2974, 96); cities (48, 48, 4) -> (48, 48, 3); world (7717, 7701,
    // 4791) -> (7717, 7717, 13).
    // Item 4209, the box's `clear_down`: items (55, 110, 74) -> (55, 55, 0); world (7717, 7717, 13) ->
    // (7717, 7717, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (6408, 6424, 5539) -> (6408, 6424, 5541).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2974, 2974, 96)
    // -> (2974, 2974, 33).
    // Item 4226, a bird walked on neither line: units (6408, 6424, 5541) -> (6408, 6009, 5562), guys (1598, 1738, 144) -> (1598, 1598, 4).
    // Item 4228, a path stack's `size` its high water: units (6408, 6009, 5562) -> (6408, 6009, 5546).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (48, 48, 3) -> (48, 48, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6408, 6009, 5546) -> (6408, 6027, 5594).
    // Item 4234, a cast's three ranges walked: units (6408, 6027, 5594) -> (6408, 6030, 5584).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6408, 6030, 5584) -> (6408, 6102, 5553).
    // Item 4244, a mine's `mtn`: builds (2974, 2974, 33) -> (2974, 2974, 31).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (6408, 6102, 5553) -> (6408, 6102, 5552); guys (1598, 1598, 4) -> (1598, 1598, 3).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 4) -> (556, 556, 3).
    // Item 4257, the garrison chain's order: builds (2974, 2974, 31) -> (2974, 2974, 29).
    // Item 4262, a wonder's entry in its wonder list: builds (2974, 2974, 29) -> (2974, 2974, 25).
    // Item 4266, a guard order's walker: units (6408, 6102, 5552) -> (6408, 6399, 3362).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2974, 2974, 15) -> (2974, 2974, 13).
    // Item 4415, the oil-well stand's cur_time: units (6408, 6408, 9) -> (6408, 6408, 7), guys (1598, 1598, 3) -> (1598, 1598, 1).
    // Item 4422, the swarm's form -1: groups (556, 556, 3) -> (556, 556, 0).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: units (6408, 6408, 7) -> (6408, 6408, 6), guys (1598, 1598, 1) -> (1598, 1598, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (7717, 7717, 2) -> (7717, 7717, 1).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6408, 6408, 6) -> (6408, 6408, 1).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (7717, 7717, 1) -> (7717, 7717, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2974, 2974, 13) -> (2974, 2974, 12).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6408, 6408, 1) -> (6408, 6408, 0).
    // Item 4857, Angkor Wat's quarter off who=1's Barracks, Stable and Auto Plant units (`get_cost:313`–`:319`): builds (2974, 2974, 12) -> (2974, 2974, 0), leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run1359b",
        5677,
        [
            (6408, 6408, 0),
            (2974, 2974, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (556, 556, 0),
            (1598, 1598, 0),
            (271, 271, 0),
            (48, 48, 0),
            (55, 55, 0),
            (120, 120, 0),
            (7717, 7717, 0),
        ],
    ),
    // Item 4205, the built start: units (6407, 6423, 5580) -> (6407, 6423, 5536); builds (2974,
    // 2974, 110) -> (2974, 2974, 96); cities (48, 48, 4) -> (48, 48, 3); world (7715, 7699,
    // 4789) -> (7715, 7715, 13).
    // Item 4209, the box's `clear_down`: items (55, 110, 74) -> (55, 55, 0); world (7715, 7715, 13) ->
    // (7715, 7715, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (6407, 6423, 5536) -> (6407, 6423, 5538).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2974, 2974, 96)
    // -> (2974, 2974, 33).
    // Item 4226, a bird walked on neither line: units (6407, 6423, 5538) -> (6407, 6008, 5559), guys (1598, 1738, 144) -> (1598, 1598, 4).
    // Item 4228, a path stack's `size` its high water: units (6407, 6008, 5559) -> (6407, 6008, 5543).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (48, 48, 3) -> (48, 48, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6407, 6008, 5543) -> (6407, 6026, 5590).
    // Item 4234, a cast's three ranges walked: units (6407, 6026, 5590) -> (6407, 6029, 5580).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6407, 6029, 5580) -> (6407, 6101, 5554).
    // Item 4244, a mine's `mtn`: builds (2974, 2974, 33) -> (2974, 2974, 31).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (6407, 6101, 5554) -> (6407, 6101, 5553); guys (1598, 1598, 4) -> (1598, 1598, 3).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 4) -> (556, 556, 3).
    // Item 4257, the garrison chain's order: builds (2974, 2974, 31) -> (2974, 2974, 29).
    // Item 4262, a wonder's entry in its wonder list: builds (2974, 2974, 29) -> (2974, 2974, 25).
    // Item 4266, a guard order's walker: units (6407, 6101, 5553) -> (6407, 6398, 3362).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2974, 2974, 15) -> (2974, 2974, 13).
    // Item 4415, the oil-well stand's cur_time: units (6407, 6407, 9) -> (6407, 6407, 7), guys (1598, 1598, 3) -> (1598, 1598, 1).
    // Item 4422, the swarm's form -1: groups (556, 556, 3) -> (556, 556, 0).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: units (6407, 6407, 7) -> (6407, 6407, 6), guys (1598, 1598, 1) -> (1598, 1598, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (7715, 7715, 2) -> (7715, 7715, 1).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6407, 6407, 6) -> (6407, 6407, 1).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (7715, 7715, 1) -> (7715, 7715, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2974, 2974, 13) -> (2974, 2974, 12).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6407, 6407, 1) -> (6407, 6407, 0).
    // Item 4857, Angkor Wat's quarter off who=1's Barracks, Stable and Auto Plant units (`get_cost:313`–`:319`): builds (2974, 2974, 12) -> (2974, 2974, 0), leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run1359c",
        5678,
        [
            (6407, 6407, 0),
            (2974, 2974, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (556, 556, 0),
            (1598, 1598, 0),
            (271, 271, 0),
            (48, 48, 0),
            (55, 55, 0),
            (120, 120, 0),
            (7715, 7715, 0),
        ],
    ),
    // Item 4205, the built start: units (6810, 6671, 5784) -> (6810, 6671, 5721); builds (2544,
    // 2544, 72) -> (2544, 2544, 57); guys (1847, 1952, 141) -> (1847, 1952, 105); cities (37,
    // 37, 3) -> (37, 37, 2); world (8476, 7757, 5586) -> (8476, 8476, 10).
    // Item 4209, the box's `clear_down`: builds (2544, 2544, 57) -> (2544, 2544, 56); items (50, 110,
    // 78) -> (50, 50, 0); world (8476, 8476, 10) -> (8476, 8476, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (6810, 6671, 5721) -> (6810, 6671, 5720).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2544, 2544, 56)
    // -> (2544, 2544, 25).
    // Item 4226, a bird walked on neither line: units (6810, 6671, 5720) -> (6810, 6366, 5744), guys (1847, 1952, 105) -> (1847, 1847, 0).
    // Item 4228, a path stack's `size` its high water: units (6810, 6366, 5744) -> (6810, 6366, 5722).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (37, 37, 2) -> (37, 37, 0), goods (180, 180, 2) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6810, 6366, 5722) -> (6810, 6381, 5712).
    // Item 4234, a cast's three ranges walked: units (6810, 6381, 5712) -> (6810, 6384, 5684).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6810, 6384, 5684) -> (6810, 6393, 5700).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6810, 6393, 5700) -> (6810, 6393, 5699).
    // Item 4244, a mine's `mtn`: builds (2544, 2544, 25) -> (2544, 2544, 22).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 1) -> (556, 556, 0).
    // Item 4262, a wonder's entry in its wonder list: builds (2544, 2544, 22) -> (2544, 2544, 19).
    // Item 4266, a guard order's walker: units (6810, 6393, 5699) -> (6810, 6783, 5665).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2544, 2544, 19) -> (2544, 2544, 3), leaders (271, 271, 8) -> (271, 271, 4).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2544, 2544, 1) -> (2544, 2544, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6810, 6810, 15) -> (6810, 6810, 1).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (6810, 6810, 1) -> (6810, 6810, 0).
    (
        "run1361",
        4840,
        [
            (6810, 6810, 0),
            (2544, 2544, 0),
            (0, 0, 0),
            (0, 0, 0),
            (4, 4, 0),
            (556, 556, 0),
            (1847, 1847, 0),
            (271, 271, 0),
            (37, 37, 0),
            (50, 50, 0),
            (180, 180, 0),
            (8476, 8476, 0),
        ],
    ),
    // Item 4205, the built start: units (5194, 5195, 3939) -> (5194, 5195, 3876); builds (2147,
    // 2147, 64) -> (2147, 2147, 49); guys (1419, 1517, 134) -> (1419, 1517, 98); cities (27,
    // 27, 3) -> (27, 27, 1); world (8334, 7615, 5331) -> (8334, 8334, 3).
    // Item 4209, the box's `clear_down`: builds (2147, 2147, 49) -> (2147, 2147, 48); items (90, 110,
    // 44) -> (90, 90, 0); world (8334, 8334, 3) -> (8334, 8334, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (5194, 5195, 3876) -> (5194, 5195, 3875).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2147, 2147, 48)
    // -> (2147, 2147, 5).
    // Item 4226, a bird walked on neither line: units (5194, 5195, 3875) -> (5194, 4915, 3902), guys (1419, 1517, 98) -> (1419, 1419, 0).
    // Item 4228, a path stack's `size` its high water: units (5194, 4915, 3902) -> (5194, 4915, 3872).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0), goods (180, 180, 1) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5194, 4915, 3872) -> (5194, 4924, 3964).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5194, 4924, 3964) -> (5194, 4942, 3888).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5194, 4942, 3888) -> (5194, 4942, 3883).
    // Item 4244, a mine's `mtn`: builds (2147, 2147, 5) -> (2147, 2147, 3).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 2) -> (556, 556, 1).
    // Item 4262, a wonder's entry in its wonder list: builds (2147, 2147, 3) -> (2147, 2147, 2).
    // Item 4266, a guard order's walker: units (5194, 4942, 3883) -> (5194, 5149, 3945).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (5194, 5194, 9) -> (5194, 5194, 6).
    // Item 4397, `Setup::reinit_game_units` (every start building's `z` off the whole start's ground): builds (2147, 2147, 1) -> (2147, 2147, 0).
    // Item 4422, the swarm's form -1: groups (556, 556, 1) -> (556, 556, 0).
    // Item 4436, the Chinese village a Large City before its start: world (8334, 8334, 1) -> (8334, 8334, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5194, 5194, 6) -> (5194, 5194, 0).
    (
        "run1381",
        3262,
        [
            (5194, 5194, 0),
            (2147, 2147, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (556, 556, 0),
            (1419, 1419, 0),
            (271, 271, 0),
            (27, 27, 0),
            (90, 90, 0),
            (180, 180, 0),
            (8334, 8334, 0),
        ],
    ),
    // Item 4205, the built start: units (5014, 5130, 4171) -> (5014, 5130, 4106); builds (2015,
    // 2015, 67) -> (2015, 2015, 52); guys (1349, 1482, 169) -> (1349, 1482, 133); cities (20,
    // 20, 1) -> (20, 20, 0); world (8340, 7621, 5320) -> (8340, 8340, 7).
    // Item 4209, the box's `clear_down`: items (70, 110, 61) -> (70, 70, 0); world (8340, 8340, 7) ->
    // (8340, 8340, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (5014, 5130, 4106) -> (5014, 5130, 4101).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2015, 2015, 52)
    // -> (2015, 2015, 7).
    // Item 4226, a bird walked on neither line: units (5014, 5130, 4101) -> (5014, 4750, 3998), guys (1349, 1482, 133) -> (1349, 1349, 0).
    // Item 4228, a path stack's `size` its high water: units (5014, 4750, 3998) -> (5014, 4750, 3975).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5014, 4750, 3975) -> (5014, 4753, 4000).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5014, 4753, 4000) -> (5014, 4759, 4044).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5014, 4759, 4044) -> (5014, 4759, 4043).
    // Item 4244, a mine's `mtn`: builds (2015, 2015, 7) -> (2015, 2015, 6).
    // Item 4257, the garrison chain's order: builds (2015, 2015, 6) -> (2015, 2015, 3).
    // Item 4266, a guard order's walker: units (5014, 4759, 4043) -> (5014, 5002, 3308).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (5014, 5014, 7) -> (5014, 5014, 5).
    // Item 4441, `mask_me` walks a footprint column by column: world (8340, 8340, 2) -> (8340, 8340, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5014, 5014, 5) -> (5014, 5014, 0).
    (
        "run1382",
        3228,
        [
            (5014, 5014, 0),
            (2015, 2015, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (544, 544, 0),
            (1349, 1349, 0),
            (271, 271, 0),
            (20, 20, 0),
            (70, 70, 0),
            (180, 180, 0),
            (8340, 8340, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (2933, 3253, 650) -> (2933, 3253, 339); builds (1184, 1184,
    // 21) -> (1184, 1184, 7); guys (967, 1079, 213) -> (967, 1079, 112); world (8876, 7289, 4946) ->
    // (8876, 8876, 1).
    // Item 4209, the box's `clear_down`: items (30, 35, 11) -> (30, 30, 0); world (8876, 8876, 1) ->
    // (8876, 8876, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2933, 3253, 339) -> (2933, 3253, 333).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1184, 1184, 7) ->
    // (1184, 1184, 1).
    // Item 4226, a bird walked on neither line: units (2933, 3253, 333) -> (2933, 2933, 13), guys (967, 1079, 112) -> (967, 967, 0).
    // Item 4228, a path stack's `size` its high water: units (2933, 2933, 13) -> (2933, 2933, 0).
    // Item 4244, a mine's `mtn`: builds (1184, 1184, 1) -> (1184, 1184, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (538, 538, 1) -> (538, 538, 0).
    (
        "run1383",
        1180,
        [
            (2933, 2933, 0),
            (1184, 1184, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (538, 538, 0),
            (967, 967, 0),
            (271, 271, 0),
            (6, 6, 0),
            (30, 30, 0),
            (330, 330, 0),
            (8876, 8876, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5193, 5463, 4596) -> (5193, 5463, 4532); builds (1774,
    // 1774, 42) -> (1774, 1774, 28); groups (652, 652, 2) -> (652, 652, 1); guys (1609, 1756, 247) ->
    // (1609, 1756, 147); cities (27, 27, 2) -> (27, 27, 0); world (9252, 7665, 5784) -> (9252, 9252,
    // 3).
    // Item 4209, the box's `clear_down`: items (20, 35, 21) -> (20, 20, 0); world (9252, 9252, 3) ->
    // (9252, 9252, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5193, 5463, 4532) -> (5193, 5463, 4526).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1774, 1774, 28)
    // -> (1774, 1774, 2).
    // Item 4226, a bird walked on neither line: units (5193, 5463, 4526) -> (5193, 5043, 4256), guys (1609, 1756, 147) -> (1609, 1609, 0).
    // Item 4228, a path stack's `size` its high water: units (5193, 5043, 4256) -> (5193, 5043, 4235).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5193, 5043, 4235) -> (5193, 5052, 4073).
    // Item 4244, a mine's `mtn`: builds (1774, 1774, 2) -> (1774, 1774, 1).
    // Item 4266, a guard order's walker: units (5193, 5052, 4073) -> (5193, 5193, 10).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (652, 652, 1) -> (652, 652, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5193, 5193, 10) -> (5193, 5193, 9).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5193, 5193, 9) -> (5193, 5193, 0).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (1774, 1774, 1) -> (1774, 1774, 0).
    (
        "run1385p",
        2775,
        [
            (5193, 5193, 0),
            (1774, 1774, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (652, 652, 0),
            (1609, 1609, 0),
            (271, 271, 0),
            (27, 27, 0),
            (20, 20, 0),
            (330, 330, 0),
            (9252, 9252, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6512, 6830, 5822) -> (6512, 6830, 5761); builds (1830,
    // 1830, 73) -> (1830, 1830, 58); groups (694, 694, 17) -> (694, 694, 14); guys (1927, 2088, 265)
    // -> (1927, 2088, 165); world (9408, 7821, 6277) -> (9408, 9408, 3).
    // Item 4209, the box's `clear_down`: units (6512, 6830, 5761) -> (6512, 6830, 5759); items (10, 35,
    // 28) -> (10, 10, 0); world (9408, 9408, 3) -> (9408, 9408, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (6512, 6830, 5759) -> (6512, 6830, 5755).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1830, 1830, 58)
    // -> (1830, 1830, 15).
    // Item 4226, a bird walked on neither line: units (6512, 6830, 5755) -> (6512, 6365, 5444), guys (1927, 2088, 165) -> (1927, 1927, 4).
    // Item 4228, a path stack's `size` its high water: units (6512, 6365, 5444) -> (6512, 6365, 5422).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (35, 35, 3) -> (35, 35, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6512, 6365, 5422) -> (6512, 6377, 5438).
    // Item 4242, an army's pushed group takes `add_group`'s `get_num_cap`: groups (694, 694, 14) -> (694, 694, 13).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (6512, 6377, 5438) -> (6512, 6386, 5212).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6512, 6386, 5212) -> (6512, 6386, 5209).
    // Item 4244, a mine's `mtn`: builds (1830, 1830, 15) -> (1830, 1830, 14).
    // Item 4262, a wonder's entry in its wonder list: builds (1830, 1830, 14) -> (1830, 1830, 13).
    // Item 4266, a guard order's walker: units (6512, 6386, 5209) -> (6512, 6497, 5472).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (1830, 1830, 13) -> (1830, 1830, 3), leaders (271, 271, 8) -> (271, 271, 4).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6512, 6512,
    // 38) -> (6512, 6512, 34); guys (1927, 1927, 4) -> (1927, 1927, 0).
    // Item 4422, the swarm's form -1: groups (694, 694, 13) -> (694, 694, 12).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (694, 694, 12) -> (694, 694, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6512, 6512, 34) -> (6512, 6512, 22).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6512, 6512, 22) -> (6512, 6512, 15).
    // Item 4511, a unit host's chain is the order of entry: units (6512, 6512, 15) -> (6512, 6512, 0).
    (
        "run1391",
        4174,
        [
            (6512, 6512, 0),
            (1830, 1830, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (694, 694, 0),
            (1927, 1927, 0),
            (271, 271, 0),
            (35, 35, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9408, 9408, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (6953, 7259, 6119) -> (6953, 7259, 6070); builds (2128,
    // 2127, 678) -> (2128, 2127, 669); groups (634, 634, 10) -> (634, 634, 9); guys (1829, 1955, 240)
    // -> (1829, 1955, 140); cities (33, 33, 2) -> (33, 33, 1); world (9554, 7967, 6698) -> (9554,
    // 9554, 15).
    // Item 4209, the box's `clear_down`: units (6953, 7259, 6070) -> (6953, 7259, 6069); items (5, 35,
    // 31) -> (5, 5, 0); world (9554, 9554, 15) -> (9554, 9554, 10).
    // Item 4218, the idle latch (`flags & 0x08`): units (6953, 7259, 6069) -> (6953, 7259, 6066).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2128, 2127, 669)
    // -> (2128, 2127, 613).
    // Item 4226, a bird walked on neither line: units (6953, 7259, 6066) -> (6953, 6899, 5767), guys (1829, 1955, 140) -> (1829, 1829, 14).
    // Item 4228, a path stack's `size` its high water: units (6953, 6899, 5767) -> (6953, 6899, 5737).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (33, 33, 1) -> (33, 33, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (6953, 6899, 5737) -> (6953, 6908, 5824).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (6953, 6908, 5824) -> (6953, 6908, 5823).
    // Item 4159's third residue: guys (1829, 1829, 14) -> (1829, 1829, 12), a newborn ship's turret at its rest.
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (6953, 6908, 5823) -> (6953, 6908, 5819).
    // Item 4244, a mine's `mtn`: builds (2128, 2127, 613) -> (2128, 2127, 611).
    // Item 4266, a guard order's walker: units (6953, 6908, 5819) -> (6953, 6920, 5813).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (6953, 6953,
    // 84) -> (6953, 6953, 73); guys (1829, 1829, 12) -> (1829, 1829, 1).
    // Item 4422, the swarm's form -1: groups (634, 634, 9) -> (634, 634, 8).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (6953, 6953, 73) -> (6953, 6953, 72), guys (1829, 1829, 1) -> (1829, 1829, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (634, 634, 8) -> (634, 634, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (6953, 6953, 72) -> (6953, 6953, 47).
    // Item 4441, `mask_me` walks a footprint column by column: world (9554, 9554, 10) -> (9554, 9554, 8).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (6953, 6953, 47) -> (6953, 6953, 36).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2128, 2127, 608) -> (2128, 2127, 607).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2128, 2127, 607) -> (2128, 2128, 0), world (9554, 9554, 8) -> (9554, 9554, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (6953, 6953, 36) -> (6953, 6953, 35).
    // Item 4511, a unit host's chain is the order of entry: units (6953, 6953, 35) -> (6953, 6953, 0).
    // Item 4753, a round leaves from its figure's own point: ammo (18, 18, 1) -> (18, 18, 0).
    (
        "run1416",
        4016,
        [
            (6953, 6953, 0),
            (2128, 2128, 0),
            (0, 0, 0),
            (18, 18, 0),
            (0, 0, 0),
            (634, 634, 0),
            (1829, 1829, 0),
            (271, 271, 0),
            (33, 33, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9554, 9554, 0),
        ],
    ),
    // Item 4205, the built start: units (4518, 4705, 3767) -> (4518, 4705, 3703); builds (2321,
    // 2321, 75) -> (2321, 2321, 61); guys (1265, 1405, 178) -> (1265, 1405, 141); cities (33,
    // 33, 3) -> (33, 33, 2); world (8274, 7555, 5208) -> (8274, 8274, 8).
    // Item 4209, the box's `clear_down`: items (75, 110, 54) -> (75, 75, 0); world (8274, 8274, 8) ->
    // (8274, 8274, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (4518, 4705, 3703) -> (4518, 4705, 3700).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2321, 2321, 61)
    // -> (2321, 2321, 9).
    // Item 4226, a bird walked on neither line: units (4518, 4705, 3700) -> (4518, 4305, 3524), guys (1265, 1405, 141) -> (1265, 1265, 1).
    // Item 4228, a path stack's `size` its high water: units (4518, 4305, 3524) -> (4518, 4305, 3498).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (33, 33, 2) -> (33, 33, 0), goods (180, 180, 1) -> (180, 180, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4518, 4305, 3498) -> (4518, 4314, 3445).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4518, 4314, 3445) -> (4518, 4326, 3481).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4518, 4326, 3481) -> (4518, 4326, 3480).
    // Item 4244, a mine's `mtn`: builds (2321, 2321, 9) -> (2321, 2321, 8).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (544, 544, 1) -> (544, 544, 0).
    // Item 4257, the garrison chain's order: builds (2321, 2321, 8) -> (2321, 2321, 6).
    // Item 4262, a wonder's entry in its wonder list: builds (2321, 2321, 6) -> (2321, 2321, 5).
    // Item 4266, a guard order's walker: units (4518, 4326, 3480) -> (4518, 4515, 2748).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4415, the oil-well stand's cur_time: units (4518, 4518, 13) -> (4518, 4518, 12), guys (1265, 1265, 1) -> (1265, 1265, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8274, 8274, 1) -> (8274, 8274, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4518, 4518, 12) -> (4518, 4518, 0).
    (
        "run1417",
        4016,
        [
            (4518, 4518, 0),
            (2321, 2321, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (544, 544, 0),
            (1265, 1265, 0),
            (271, 271, 0),
            (33, 33, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8274, 8274, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: builds (2033, 2033, 75) -> (2033, 2033, 74); items (60, 110,
    // 69) -> (60, 60, 0).
    // Item 4210, walked from the built start (4205b's words): units (4406, 4486, 3414) -> (4406,
    // 4486, 3351); builds (2033, 2033, 74) -> (2033, 2033, 56); guys (1231, 1336, 141) -> (1231,
    // 1336, 105); cities (27, 27, 2) -> (27, 27, 1); world (8434, 7715, 5388) -> (8434, 8434, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (4406, 4486, 3351) -> (4406, 4486, 3348).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2033, 2033, 56)
    // -> (2033, 2033, 6).
    // Item 4226, a bird walked on neither line: units (4406, 4486, 3348) -> (4406, 4181, 3413), guys (1231, 1336, 105) -> (1231, 1231, 0).
    // Item 4228, a path stack's `size` its high water: units (4406, 4181, 3413) -> (4406, 4181, 3395).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4406, 4181, 3395) -> (4406, 4190, 3386).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4406, 4190, 3386) -> (4406, 4196, 3407).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4406, 4196, 3407) -> (4406, 4196, 3404).
    // Item 4244, a mine's `mtn`: builds (2033, 2033, 6) -> (2033, 2033, 5).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (544, 544, 2) -> (544, 544, 1).
    // Item 4257, the garrison chain's order: builds (2033, 2033, 5) -> (2033, 2033, 4).
    // Item 4266, a guard order's walker: units (4406, 4196, 3404) -> (4406, 4391, 3423).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (544, 544, 1) -> (544, 544, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8434, 8434, 2) -> (8434, 8434, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4406, 4406, 4) -> (4406, 4406, 0).
    (
        "run1419b",
        3212,
        [
            (4406, 4406, 0),
            (2033, 2033, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (544, 544, 0),
            (1231, 1231, 0),
            (271, 271, 0),
            (27, 27, 0),
            (60, 60, 0),
            (180, 180, 0),
            (8434, 8434, 0),
        ],
    ),
    // Item 4205, the built start: units (5583, 5614, 4645) -> (5583, 5614, 4588); builds (2515,
    // 2513, 751) -> (2515, 2513, 737); guys (1327, 1467, 177) -> (1327, 1467, 141); world
    // (8466, 7747, 5536) -> (8466, 8466, 9).
    // Item 4209, the box's `clear_down`: items (70, 110, 59) -> (70, 70, 0); world (8466, 8466, 9) ->
    // (8466, 8466, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (5583, 5614, 4588) -> (5583, 5614, 4589).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2515, 2513, 737)
    // -> (2515, 2513, 688).
    // Item 4226, a bird walked on neither line: units (5583, 5614, 4589) -> (5583, 5204, 4600), guys (1327, 1467, 141) -> (1327, 1327, 1).
    // Item 4228, a path stack's `size` its high water: units (5583, 5204, 4600) -> (5583, 5204, 4576).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (38, 38, 3) -> (38, 38, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5583, 5204, 4576) -> (5583, 5216, 4625).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5583, 5216, 4625) -> (5583, 5231, 4617).
    // Item 4244, a mine's `mtn`: builds (2515, 2513, 688) -> (2515, 2513, 687).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (544, 544, 1) -> (544, 544, 0).
    // Item 4257, the garrison chain's order: builds (2515, 2513, 687) -> (2515, 2513, 686).
    // Item 4262, a wonder's entry in its wonder list: builds (2515, 2513, 686) -> (2515, 2513, 685).
    // Item 4266, a guard order's walker: units (5583, 5231, 4617) -> (5583, 5423, 1536).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2515, 2513, 683) -> (2515, 2513, 686).
    // Item 4428, an aircraft's figure z, its number's dead occupant's and the ground coming out: units (5583, 5423, 1536) -> (5583, 5423, 1535), guys (1327, 1327, 1) -> (1327, 1327, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8466, 8466, 1) -> (8466, 8466, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5583, 5423, 1535) -> (5583, 5423, 1530).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2515, 2513, 686) -> (2515, 2515, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (5583, 5423, 1530) -> (5583, 5535, 1936).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (5583, 5535, 1936) -> (5583, 5535, 1934) (on 4474's tree).
    // Item 4491, the strafe's ranges walked: units (5583, 5535, 1934) -> (5583, 5583, 0).
    (
        "run1420",
        4586,
        [
            (5583, 5583, 0),
            (2515, 2515, 0),
            (0, 0, 0),
            (0, 0, 0),
            (8, 8, 0),
            (544, 544, 0),
            (1327, 1327, 0),
            (271, 271, 0),
            (38, 38, 0),
            (70, 70, 0),
            (180, 180, 0),
            (8466, 8466, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (90, 110, 44) -> (90, 90, 0).
    // Item 4210, walked from the built start (4205b's words): units (4129, 4318, 3389) -> (4129,
    // 4318, 3325); builds (2025, 2025, 48) -> (2025, 2025, 32); guys (1138, 1278, 177) -> (1138,
    // 1278, 141); cities (27, 27, 3) -> (27, 27, 1); world (8344, 7625, 5328) -> (8344, 8344, 2).
    // Item 4218, the idle latch (`flags & 0x08`): units (4129, 4318, 3325) -> (4129, 4318, 3320).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2025, 2025, 32)
    // -> (2025, 2025, 5).
    // Item 4226, a bird walked on neither line: units (4129, 4318, 3320) -> (4129, 3913, 3142), guys (1138, 1278, 141) -> (1138, 1138, 1).
    // Item 4228, a path stack's `size` its high water: units (4129, 3913, 3142) -> (4129, 3913, 3123).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4129, 3913, 3123) -> (4129, 3922, 3162).
    // Item 4234, a cast's three ranges walked: units (4129, 3922, 3162) -> (4129, 3925, 3156).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4129, 3925, 3156) -> (4129, 3928, 3112).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4129, 3928, 3112) -> (4129, 3928, 3110).
    // Item 4244, a mine's `mtn`: builds (2025, 2025, 5) -> (2025, 2025, 4).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 3) -> (550, 550, 2).
    // Item 4257, the garrison chain's order: builds (2025, 2025, 4) -> (2025, 2025, 3).
    // Item 4266, a guard order's walker: units (4129, 3928, 3110) -> (4129, 4102, 3132).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4415, the oil-well stand's cur_time: units (4129, 4129, 4) -> (4129, 4129, 3), guys (1138, 1138, 1) -> (1138, 1138, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 2) -> (550, 550, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8344, 8344, 2) -> (8344, 8344, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4129, 4129, 3) -> (4129, 4129, 0).
    (
        "run1424",
        3156,
        [
            (4129, 4129, 0),
            (2025, 2025, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (550, 550, 0),
            (1138, 1138, 0),
            (271, 271, 0),
            (27, 27, 0),
            (90, 90, 0),
            (180, 180, 0),
            (8344, 8344, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (80, 110, 52) -> (80, 80, 0).
    // Item 4210, walked from the built start (4205b's words): units (4175, 4291, 3481) -> (4175,
    // 4291, 3429); builds (2266, 2265, 861) -> (2266, 2265, 848); guys (1227, 1332, 146) -> (1227,
    // 1332, 110); cities (27, 27, 3) -> (27, 27, 2); world (8284, 7565, 5190) -> (8284, 8284, 10).
    // Item 4218, the idle latch (`flags & 0x08`): units (4175, 4291, 3429) -> (4175, 4291, 3428).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2266, 2265, 848)
    // -> (2266, 2265, 805).
    // Item 4226, a bird walked on neither line: units (4175, 4291, 3428) -> (4175, 3986, 3329), guys (1227, 1332, 110) -> (1227, 1227, 5).
    // Item 4228, a path stack's `size` its high water: units (4175, 3986, 3329) -> (4175, 3986, 3310).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 2) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4175, 3986, 3310) -> (4175, 3995, 2857).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4175, 3995, 2857) -> (4175, 4001, 3196).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4175, 4001, 3196) -> (4175, 4001, 3194).
    // Item 4244, a mine's `mtn`: builds (2266, 2265, 805) -> (2266, 2265, 804).
    // Item 4266, a guard order's walker: units (4175, 4001, 3194) -> (4175, 4169, 3190).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4415, the oil-well stand's cur_time: units (4175, 4175, 9) -> (4175, 4175, 7), guys (1227, 1227, 5) -> (1227, 1227, 3).
    // Item 4422, the swarm's form -1: groups (544, 544, 1) -> (544, 544, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (4175, 4175, 7) -> (4175, 4175, 6), guys (1227, 1227, 3) -> (1227, 1227, 2).
    // Item 4441, `mask_me` walks a footprint column by column: world (8284, 8284, 10) -> (8284, 8284, 8).
    // Item 4430, a SAME_AS piece's own RData +0x88, the CHURCHILLDES's piece 195 at 0.9: units (4175, 4175, 6) -> (4175, 4175, 4), guys (1227, 1227, 2) -> (1227, 1227, 0).
    // Item 4443 (on 4430), the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4175, 4175, 4) -> (4175, 4175, 0).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2266, 2265, 802) -> (2266, 2266, 0), leaders (271, 271, 1) -> (271, 271, 0), world (8284, 8284, 8) -> (8284, 8284, 0).
    (
        "run1426b",
        3722,
        [
            (4175, 4175, 0),
            (2266, 2266, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (544, 544, 0),
            (1227, 1227, 0),
            (271, 271, 0),
            (27, 27, 0),
            (80, 80, 0),
            (180, 180, 0),
            (8284, 8284, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (85, 110, 49) -> (85, 85, 0).
    // Item 4210, walked from the built start (4205b's words): units (4789, 4721, 3966) -> (4789,
    // 4721, 3908); builds (2154, 2151, 619) -> (2154, 2151, 604); guys (1208, 1348, 183) -> (1208,
    // 1348, 147); cities (30, 30, 3) -> (30, 30, 1); world (8414, 7695, 5513) -> (8414, 8414, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (4789, 4721, 3908) -> (4789, 4721, 3901).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2154, 2151, 604)
    // -> (2154, 2151, 571).
    // Item 4226, a bird walked on neither line: units (4789, 4721, 3901) -> (4789, 4316, 3924), guys (1208, 1348, 147) -> (1208, 1208, 7).
    // Item 4228, a path stack's `size` its high water: units (4789, 4316, 3924) -> (4789, 4316, 3906).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 1) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4789, 4316, 3906) -> (4789, 4325, 3938).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4789, 4325, 3938) -> (4789, 4343, 3883).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4789, 4343, 3883) -> (4789, 4343, 3880).
    // Item 4244, a mine's `mtn`: builds (2154, 2151, 571) -> (2154, 2151, 570).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (4789, 4343, 3880) -> (4789, 4343, 3879); guys (1208, 1208, 7) -> (1208, 1208, 6).
    // Item 4266, a guard order's walker: units (4789, 4343, 3879) -> (4789, 4520, 3877).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 6) -> (271, 271, 5).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4415, the oil-well stand's cur_time: units (4789, 4529, 2797) -> (4789, 4529, 2796), guys (1208, 1208, 6) -> (1208, 1208, 5).
    // Item 4441, `mask_me` walks a footprint column by column: world (8414, 8414, 1) -> (8414, 8414, 0).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2154, 2151, 568) -> (2154, 2154, 8).
    // Item 4461, a military type's gender piece is named -PACKED, so the Assault Marines' -FEMALE is no piece: guys (1208, 1208, 5) -> (1208, 1208, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4789, 4529, 2796) -> (4789, 4711, 3186).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (4789, 4711, 3186) -> (4789, 4711, 3185) (on 4474's tree).
    // Item 4491, the strafe's ranges walked: units (4789, 4711, 3185) -> (4789, 4789, 0).
    // Item 4902, an American Bomber line's count less one per Airbase (get_support_count's tail): builds (2154, 2154, 8) -> (2154, 2154, 0), leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run1437",
        3894,
        [
            (4789, 4789, 0),
            (2154, 2154, 0),
            (0, 0, 0),
            (3, 3, 0),
            (4, 4, 0),
            (538, 538, 0),
            (1208, 1208, 0),
            (271, 271, 0),
            (30, 30, 0),
            (85, 85, 0),
            (180, 180, 0),
            (8414, 8414, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (2475, 2702, 2286) -> (2475, 2702, 2279).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1890, 1890, 26)
    // -> (1890, 1890, 24).
    // Item 4226, a bird walked on neither line: units (2475, 2702, 2279) -> (2475, 2382, 2059), guys (672, 784, 113) -> (672, 672, 1).
    // Item 4228, a path stack's `size` its high water: units (2475, 2382, 2059) -> (2475, 2382, 2058).
    // Item 4231, a QUEUE_FIRST move's `get_num_cap` normalizing its record: groups (574, 574, 2) -> (574, 574, 1).
    // Item 4234, a cast's three ranges walked: units (2475, 2382, 2058) -> (2475, 2385, 2066).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2475, 2385, 2066) -> (2475, 2385, 2065).
    // Item 4244, a mine's `mtn`: builds (1890, 1890, 24) -> (1890, 1890, 21).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (574, 574, 1) -> (574, 574, 0).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (399, 399, 6) -> (399, 399, 5).
    // Item 4348, gaia's angles from the start dump: guys (672, 672, 1) -> (672, 672, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2475, 2475, 104) -> (2475, 2475, 0), builds (1890, 1890, 21) -> (1890, 1890, 0), leaders (399, 399, 5) -> (399, 399, 2), world (7499, 7483, 4263) -> (7499, 7499, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (399, 399, 2) -> (399, 399, 0).
    (
        "run1438",
        684,
        [
            (2475, 2475, 0),
            (1890, 1890, 0),
            (0, 0, 0),
            (15, 15, 0),
            (0, 0, 0),
            (574, 574, 0),
            (672, 672, 0),
            (399, 399, 0),
            (9, 9, 0),
            (135, 135, 0),
            (165, 165, 0),
            (7499, 7499, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 28) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2308, 2539, 2166) -> (2308, 2539, 2160).
    // Item 4226, a bird walked on neither line: units (2308, 2539, 2160) -> (2308, 2194, 1945), guys (638, 757, 120) -> (638, 638, 1).
    // Item 4228, a path stack's `size` its high water: units (2308, 2194, 1945) -> (2308, 2194, 1944).
    // Item 4234, a cast's three ranges walked: units (2308, 2194, 1944) -> (2308, 2197, 1946).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2308, 2197, 1946) -> (2308, 2197, 1945).
    // Item 4244, a mine's `mtn`: builds (1968, 1968, 25) -> (1968, 1968, 22).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (568, 568, 2) -> (568, 568, 0).
    // Item 4266, a guard order's walker: units (2308, 2197, 1945) -> (2308, 2269, 1887).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (399, 399, 6) -> (399, 399, 5).
    // Item 4348, gaia's angles from the start dump: guys (638, 638, 1) -> (638, 638, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (2308, 2308, 105) -> (2308, 2308, 104).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2308, 2308, 104) -> (2308, 2308, 0), builds (1968, 1968, 22) -> (1968, 1968, 0), leaders (399, 399, 5) -> (399, 399, 2), world (7513, 7497, 4347) -> (7513, 7513, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (399, 399, 2) -> (399, 399, 0).
    (
        "run1440",
        809,
        [
            (2308, 2308, 0),
            (1968, 1968, 0),
            (0, 0, 0),
            (18, 18, 0),
            (14, 14, 0),
            (568, 568, 0),
            (638, 638, 0),
            (399, 399, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7513, 7513, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0).
    // Item 4210, walked from the built start (4205b's words): units (4274, 4219, 3527) -> (4274,
    // 4219, 3476); builds (1890, 1887, 527) -> (1890, 1887, 518); guys (1108, 1171, 100) -> (1108,
    // 1171, 64); cities (30, 30, 3) -> (30, 30, 2); world (8276, 7557, 5229) -> (8276, 8276, 9).
    // Item 4218, the idle latch (`flags & 0x08`): units (4274, 4219, 3476) -> (4274, 4219, 3474).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1890, 1887, 518)
    // -> (1890, 1887, 481).
    // Item 4226, a bird walked on neither line: units (4274, 4219, 3474) -> (4274, 4039, 3483), guys (1108, 1171, 64) -> (1108, 1108, 1).
    // Item 4228, a path stack's `size` its high water: units (4274, 4039, 3483) -> (4274, 4039, 3464).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 2) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4274, 4039, 3464) -> (4274, 4048, 3420).
    // Item 4244, a mine's `mtn`: builds (1890, 1887, 481) -> (1890, 1887, 480).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 3) -> (550, 550, 1).
    // Item 4266, a guard order's walker: units (4274, 4048, 3420) -> (4274, 4210, 3390).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (4274, 4240, 907) -> (4274, 4240, 906), guys (1108, 1108, 1) -> (1108, 1108, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8276, 8276, 9) -> (8276, 8276, 8).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4274, 4240, 906) -> (4274, 4240, 900).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (1890, 1887, 478) -> (1890, 1890, 0), world (8276, 8276, 8) -> (8276, 8276, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4274, 4240, 900) -> (4274, 4268, 853).
    // Item 4491, the strafe's ranges walked: units (4274, 4268, 853) -> (4274, 4274, 1).
    // Item 4637, the Aztec slayer's mark (`unit_masks & 0x4000`): units (4274, 4274, 1) -> (4274, 4274, 0).
    (
        "run1441",
        3294,
        [
            (4274, 4274, 0),
            (1890, 1890, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (550, 550, 0),
            (1108, 1108, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8276, 8276, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (125, 135, 37) -> (125, 125, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2022, 2281, 1870) -> (2022, 2281, 1864).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1968, 1968, 29)
    // -> (1968, 1968, 25).
    // Item 4226, a bird walked on neither line: units (2022, 2281, 1864) -> (2022, 1941, 1613), guys (604, 723, 120) -> (604, 604, 1).
    // Item 4228, a path stack's `size` its high water: units (2022, 1941, 1613) -> (2022, 1941, 1612).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2022, 1941, 1612) -> (2022, 1941, 1611).
    // Item 4244, a mine's `mtn`: builds (1968, 1968, 25) -> (1968, 1968, 22).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (568, 568, 2) -> (568, 568, 0).
    // Item 4266, a guard order's walker: units (2022, 1941, 1611) -> (2022, 1965, 1624).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (399, 399, 6) -> (399, 399, 5).
    // Item 4348, gaia's angles from the start dump: guys (604, 604, 1) -> (604, 604, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2022, 2022, 110) -> (2022, 2022, 108).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (2022, 2022, 108) -> (2022, 2022, 107).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2022, 2022, 107) -> (2022, 2022, 0), builds (1968, 1968, 22) -> (1968, 1968, 0), leaders (399, 399, 5) -> (399, 399, 2), world (7585, 7569, 4477) -> (7585, 7585, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (399, 399, 2) -> (399, 399, 0).
    (
        "run1451",
        945,
        [
            (2022, 2022, 0),
            (1968, 1968, 0),
            (0, 0, 0),
            (18, 18, 0),
            (32, 32, 0),
            (568, 568, 0),
            (604, 604, 0),
            (399, 399, 0),
            (9, 9, 0),
            (125, 125, 0),
            (165, 165, 0),
            (7585, 7585, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 30) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2655, 2718, 2286) -> (2655, 2718, 2279).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1144, 1144, 28)
    // -> (1144, 1144, 24).
    // Item 4226, a bird walked on neither line: units (2655, 2718, 2279) -> (2655, 2538, 2239), guys (725, 788, 64) -> (725, 725, 1).
    // Item 4228, a path stack's `size` its high water: units (2655, 2538, 2239) -> (2655, 2538, 2238).
    // Item 4231, a QUEUE_FIRST move's `get_num_cap` normalizing its record: groups (574, 574, 2) -> (574, 574, 1).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2655, 2538, 2238) -> (2655, 2538, 2237).
    // Item 4244, a mine's `mtn`: builds (1144, 1144, 24) -> (1144, 1144, 23).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (574, 574, 1) -> (574, 574, 0).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (399, 399, 4) -> (399, 399, 3).
    // Item 4348, gaia's angles from the start dump: guys (725, 725, 1) -> (725, 725, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2655, 2655, 116) -> (2655, 2655, 112).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2655, 2655, 112) -> (2655, 2655, 0), builds (1144, 1144, 23) -> (1144, 1144, 0), leaders (399, 399, 3) -> (399, 399, 0), world (7525, 7509, 4362) -> (7525, 7525, 0).
    (
        "run1457",
        700,
        [
            (2655, 2655, 0),
            (1144, 1144, 0),
            (0, 0, 0),
            (21, 21, 0),
            (2, 2, 0),
            (574, 574, 0),
            (725, 725, 0),
            (399, 399, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7525, 7525, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 30) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2362, 2425, 1982) -> (2362, 2425, 1974).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1316, 1316, 26)
    // -> (1316, 1316, 24).
    // Item 4226, a bird walked on neither line: units (2362, 2425, 1974) -> (2362, 2245, 1934), guys (665, 728, 64) -> (665, 665, 1).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2362, 2245, 1934) -> (2362, 2245, 1933).
    // Item 4244, a mine's `mtn`: builds (1316, 1316, 24) -> (1316, 1316, 23).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (568, 568, 2) -> (568, 568, 0).
    // Item 4266, a guard order's walker: units (2362, 2245, 1933) -> (2362, 2314, 1927).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (403, 403, 5) -> (403, 403, 3).
    // Item 4348, gaia's angles from the start dump: guys (665, 665, 1) -> (665, 665, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2362, 2362, 115) -> (2362, 2362, 113).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (2362, 2362, 113) -> (2362, 2362, 111).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2362, 2362, 111) -> (2362, 2362, 0), builds (1316, 1316, 23) -> (1316, 1316, 0), leaders (403, 403, 3) -> (403, 403, 0), world (7535, 7519, 4363) -> (7535, 7535, 0).
    (
        "run1459",
        780,
        [
            (2362, 2362, 0),
            (1316, 1316, 0),
            (0, 0, 0),
            (0, 0, 0),
            (22, 22, 0),
            (568, 568, 0),
            (665, 665, 0),
            (403, 403, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7535, 7535, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 30) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2380, 2455, 1949) -> (2380, 2455, 1941).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1296, 1296, 27)
    // -> (1296, 1296, 24).
    // Item 4226, a bird walked on neither line: units (2380, 2455, 1941) -> (2380, 2275, 1872), guys (686, 749, 64) -> (686, 686, 1).
    // Item 4228, a path stack's `size` its high water: units (2380, 2275, 1872) -> (2380, 2275, 1874).
    // Item 4231, a QUEUE_FIRST move's `get_num_cap` normalizing its record: groups (568, 568, 3) -> (568, 568, 2).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2380, 2275, 1874) -> (2380, 2275, 1873).
    // Item 4244, a mine's `mtn`: builds (1296, 1296, 24) -> (1296, 1296, 23).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (568, 568, 2) -> (568, 568, 0).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (403, 403, 5) -> (403, 403, 3).
    // Item 4348, gaia's angles from the start dump: guys (686, 686, 1) -> (686, 686, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2380, 2380, 116) -> (2380, 2380, 111).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2380, 2380, 111) -> (2380, 2380, 0), builds (1296, 1296, 23) -> (1296, 1296, 0), leaders (403, 403, 3) -> (403, 403, 0), world (7523, 7507, 4355) -> (7523, 7523, 0).
    (
        "run1460",
        760,
        [
            (2380, 2380, 0),
            (1296, 1296, 0),
            (0, 0, 0),
            (9, 9, 0),
            (16, 16, 0),
            (568, 568, 0),
            (686, 686, 0),
            (403, 403, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7523, 7523, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 29) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (1392, 1679, 1048) -> (1392, 1679, 1040).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1777, 1777, 29)
    // -> (1777, 1777, 27).
    // Item 4226, a bird walked on neither line: units (1392, 1679, 1040) -> (1392, 1374, 753), guys (413, 518, 106) -> (413, 413, 1).
    // Item 4228, a path stack's `size` its high water: units (1392, 1374, 753) -> (1392, 1374, 747).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1392, 1374, 747) -> (1392, 1374, 746).
    // Item 4244, a mine's `mtn`: builds (1777, 1777, 27) -> (1777, 1777, 25).
    // Item 4348, gaia's angles from the start dump: guys (413, 413, 1) -> (413, 413, 0).
    // Item 4400, the `leader_flags` bits: leaders (399, 399, 6) -> (399, 399, 3).
    // Item 4481, a plane-led group's move writes nothing: groups (556, 556, 4) -> (556, 556, 0).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (228, 0, 228) -> (228, 228, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (1392, 1392, 102) -> (1392, 1392, 0), builds (1777, 1777, 23) -> (1777, 1777, 0), leaders (399, 399, 3) -> (399, 399, 1), world (7475, 7459, 4267) -> (7475, 7475, 0).
    // Item 4907, the resource cheat raises no economy flag; a reused number keeps its trench_angle: leaders (399, 399, 1) -> (399, 399, 0).
    (
        "run1469",
        627,
        [
            (1392, 1392, 0),
            (1777, 1777, 0),
            (0, 0, 0),
            (228, 228, 0),
            (0, 0, 0),
            (556, 556, 0),
            (413, 413, 0),
            (399, 399, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7475, 7475, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 29) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (1401, 1685, 1056) -> (1401, 1685, 1049).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1777, 1777, 29)
    // -> (1777, 1777, 27).
    // Item 4226, a bird walked on neither line: units (1401, 1685, 1049) -> (1401, 1380, 767), guys (413, 518, 106) -> (413, 413, 1).
    // Item 4228, a path stack's `size` its high water: units (1401, 1380, 767) -> (1401, 1380, 761).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1401, 1380, 761) -> (1401, 1380, 760).
    // Item 4244, a mine's `mtn`: builds (1777, 1777, 27) -> (1777, 1777, 25).
    // Item 4348, gaia's angles from the start dump: guys (413, 413, 1) -> (413, 413, 0).
    // Item 4400, the `leader_flags` bits: leaders (399, 399, 6) -> (399, 399, 3).
    // Item 4481, a plane-led group's move writes nothing: groups (556, 556, 4) -> (556, 556, 0).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (190, 0, 190) -> (190, 190, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (1401, 1401, 102) -> (1401, 1401, 0), builds (1777, 1777, 23) -> (1777, 1777, 0), leaders (399, 399, 3) -> (399, 399, 1), world (7475, 7459, 4267) -> (7475, 7475, 0).
    // Item 4907, the resource cheat raises no economy flag; a reused number keeps its trench_angle: leaders (399, 399, 1) -> (399, 399, 0).
    (
        "run1469b",
        628,
        [
            (1401, 1401, 0),
            (1777, 1777, 0),
            (0, 0, 0),
            (190, 190, 0),
            (0, 0, 0),
            (556, 556, 0),
            (413, 413, 0),
            (399, 399, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7475, 7475, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (130, 135, 30) -> (130, 130, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2180, 2393, 2009) -> (2180, 2393, 2002).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1777, 1777, 30)
    // -> (1777, 1777, 27).
    // Item 4226, a bird walked on neither line: units (2180, 2393, 2002) -> (2180, 2093, 1793), guys (612, 717, 106) -> (612, 612, 1).
    // Item 4228, a path stack's `size` its high water: units (2180, 2093, 1793) -> (2180, 2093, 1791).
    // Item 4234, a cast's three ranges walked: units (2180, 2093, 1791) -> (2180, 2096, 1780).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2180, 2096, 1780) -> (2180, 2096, 1779).
    // Item 4244, a mine's `mtn`: builds (1777, 1777, 27) -> (1777, 1777, 25).
    // Item 4348, gaia's angles from the start dump: guys (612, 612, 1) -> (612, 612, 0).
    // Item 4400, the `leader_flags` bits: leaders (399, 399, 6) -> (399, 399, 3).
    // Item 4481, a plane-led group's move writes nothing: groups (568, 568, 4) -> (568, 568, 0).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (339, 0, 339) -> (339, 339, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (2180, 2180, 102) -> (2180, 2180, 0), builds (1777, 1777, 23) -> (1777, 1777, 0), leaders (399, 399, 3) -> (399, 399, 0), world (7527, 7511, 4420) -> (7527, 7527, 0).
    (
        "run1472",
        707,
        [
            (2180, 2180, 0),
            (1777, 1777, 0),
            (0, 0, 0),
            (339, 339, 0),
            (4, 4, 0),
            (568, 568, 0),
            (612, 612, 0),
            (399, 399, 0),
            (9, 9, 0),
            (130, 130, 0),
            (165, 165, 0),
            (7527, 7527, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (25, 45, 28) -> (25, 25, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4145, 4206, 3495) -> (4145, 4206, 3484).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1446, 1446, 28)
    // -> (1446, 1446, 25).
    // Item 4226, a bird walked on neither line: units (4145, 4206, 3484) -> (4145, 4106, 3427), guys (1381, 1416, 159) -> (1381, 1381, 124).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (405, 405, 0) -> (405, 405, 1).
    // Item 4234, a cast's three ranges walked: units (4145, 4106, 3427) -> (4145, 4109, 3247).
    // Item 4244, a mine's `mtn`: builds (1446, 1446, 25) -> (1446, 1446, 24).
    // Item 4348, gaia's angles from the start dump: guys (1381, 1381, 124) -> (1381, 1381, 1).
    // Item 4400, the `leader_flags` bits: leaders (403, 403, 6) -> (403, 403, 3).
    // Item 4415, the oil-well stand's cur_time: units (4145, 4145, 279) -> (4145, 4145, 278), guys (1381, 1381, 1) -> (1381, 1381, 0).
    // Item 4422, the swarm's form -1: groups (562, 562, 2) -> (562, 562, 0).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (4145, 4145, 278) -> (4145, 4145, 277).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (304, 0, 304) -> (304, 304, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (4145, 4145, 277) -> (4145, 4145, 2), builds (1446, 1446, 22) -> (1446, 1446, 0), leaders (403, 403, 3) -> (403, 403, 0), goods (405, 405, 1) -> (405, 405, 0), world (9053, 7519, 5588) -> (9053, 9053, 0).
    // Item 4907, a carrier's unit_masks 0x200000, Unit::init's can_carry(AIR): units (4145, 4145, 2) -> (4145, 4145, 0).
    (
        "run1484",
        676,
        [
            (4145, 4145, 0),
            (1446, 1446, 0),
            (0, 0, 0),
            (304, 304, 0),
            (0, 0, 0),
            (562, 562, 0),
            (1381, 1381, 0),
            (403, 403, 0),
            (9, 9, 0),
            (25, 25, 0),
            (405, 405, 0),
            (9053, 9053, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (25, 45, 28) -> (25, 25, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5340, 5621, 4718) -> (5340, 5621, 4710).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2736, 2736, 66)
    // -> (2736, 2736, 31).
    // Item 4226, a bird walked on neither line: units (5340, 5621, 4710) -> (5340, 5256, 4433), guys (1718, 1844, 247) -> (1718, 1718, 121).
    // Item 4228, a path stack's `size` its high water: units (5340, 5256, 4433) -> (5340, 5256, 4421).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (405, 405, 2) -> (405, 405, 3).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5340, 5256, 4421) -> (5340, 5262, 4360).
    // Item 4234, a cast's three ranges walked: units (5340, 5262, 4360) -> (5340, 5265, 4419).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (5340, 5265, 4419) -> (5340, 5268, 4324).
    // Item 4244, a mine's `mtn`: builds (2736, 2736, 31) -> (2736, 2736, 30).
    // Item 4266, a guard order's walker: units (5340, 5268, 4324) -> (5340, 5337, 2952).
    // Item 4348, gaia's angles from the start dump: guys (1718, 1718, 121) -> (1718, 1718, 0).
    // Item 4400, the `leader_flags` bits: leaders (407, 407, 6) -> (407, 407, 3).
    // Item 4422, the swarm's form -1: groups (610, 610, 2) -> (610, 610, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5340, 5340, 287) -> (5340, 5340, 284).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5340, 5340, 284) -> (5340, 5340, 276).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2736, 2736, 26) -> (2736, 2736, 24).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (5340, 5340, 276) -> (5340, 5340, 275).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (208, 0, 208) -> (208, 208, 28).
    // Item 4537, on item 4535's merged tree (a guided round's re-plan and close test read a unit target's first figure's z; not bisected, the arm of 4535 off moves nothing): ammo (208, 208, 28) -> (208, 208, 0).
    // Item 4514, unit_masks carries the attrition period's 0x80 and the peace arm's 0x400000: units (5340, 5340, 275) -> (5340, 5340, 274).
    // Present on the base f330bc8e, measured by item 4538 with its own update_hits arms reverted: ammo (208, 208, 28) -> (208, 208, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (5340, 5340, 274) -> (5340, 5340, 0), builds (2736, 2736, 24) -> (2736, 2736, 0), leaders (407, 407, 3) -> (407, 407, 0), goods (405, 405, 3) -> (405, 405, 0), world (9267, 7733, 6310) -> (9267, 9267, 0).
    (
        "run1487",
        1980,
        [
            (5340, 5340, 0),
            (2736, 2736, 0),
            (0, 0, 0),
            (208, 208, 0),
            (8, 8, 0),
            (610, 610, 0),
            (1718, 1718, 0),
            (407, 407, 0),
            (31, 31, 0),
            (25, 25, 0),
            (405, 405, 0),
            (9267, 9267, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (25, 45, 28) -> (25, 25, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (5026, 5286, 4896) -> (5026, 5286, 4889).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2180, 2180, 47)
    // -> (2180, 2180, 30).
    // Item 4226, a bird walked on neither line: units (5026, 5286, 4889) -> (5026, 4936, 4629), guys (1577, 1696, 241) -> (1577, 1577, 122).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (405, 405, 2) -> (405, 405, 3).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5026, 4936, 4629) -> (5026, 4939, 4500).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (5026, 4939, 4500) -> (5026, 4939, 4499).
    // Item 4244, a mine's `mtn`: builds (2180, 2180, 30) -> (2180, 2180, 29).
    // Item 4257, the garrison chain's order: builds (2180, 2180, 29) -> (2180, 2180, 27).
    // Item 4266, a guard order's walker: units (5026, 4939, 4499) -> (5026, 5005, 4438).
    // Item 4348, gaia's angles from the start dump: guys (1577, 1577, 122) -> (1577, 1577, 1).
    // Item 4400, the `leader_flags` bits: leaders (407, 407, 6) -> (407, 407, 3).
    // Item 4415, the oil-well stand's cur_time: units (5026, 5026, 287) -> (5026, 5026, 286), guys (1577, 1577, 1) -> (1577, 1577, 0).
    // Item 4422, the swarm's form -1: groups (586, 586, 2) -> (586, 586, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5026, 5026, 286) -> (5026, 5026, 285).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5026, 5026, 285) -> (5026, 5026, 282).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2180, 2180, 24) -> (2180, 2180, 23).
    // Item 4476, `cavarch_uid` kept past a dropped target: units (5026, 5026, 282) -> (5026, 5026, 281).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (230, 0, 230) -> (230, 230, 44).
    // Item 4537, on item 4535's merged tree (a guided round's re-plan and close test read a unit target's first figure's z; not bisected, the arm of 4535 off moves nothing): ammo (230, 230, 44) -> (230, 230, 0).
    // Item 4514, unit_masks carries the attrition period's 0x80 and the peace arm's 0x400000: units (5026, 5026, 281) -> (5026, 5026, 280).
    // Present on the base f330bc8e, measured by item 4538 with its own update_hits arms reverted: ammo (230, 230, 44) -> (230, 230, 0).
    // Item 4885, the melee walked from its lobby's built start with its script staged: units (5026, 5026, 280) -> (5026, 5026, 1), builds (2180, 2180, 23) -> (2180, 2180, 0), leaders (407, 407, 3) -> (407, 407, 0), goods (405, 405, 3) -> (405, 405, 0), world (9183, 7649, 6125) -> (9183, 9183, 0).
    // Item 4907, a carrier's unit_masks 0x200000, Unit::init's can_carry(AIR): units (5026, 5026, 1) -> (5026, 5026, 0).
    (
        "run1496",
        1539,
        [
            (5026, 5026, 0),
            (2180, 2180, 0),
            (0, 0, 0),
            (230, 230, 0),
            (2, 2, 0),
            (586, 586, 0),
            (1577, 1577, 0),
            (407, 407, 0),
            (23, 23, 0),
            (25, 25, 0),
            (405, 405, 0),
            (9183, 9183, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0).
    // Item 4210, walked from the built start (4205b's words): units (4274, 4219, 3527) -> (4274,
    // 4219, 3476); builds (1890, 1887, 527) -> (1890, 1887, 518); guys (1108, 1171, 100) -> (1108,
    // 1171, 64); cities (30, 30, 3) -> (30, 30, 2); world (8276, 7557, 5229) -> (8276, 8276, 9).
    // Item 4218, the idle latch (`flags & 0x08`): units (4274, 4219, 3476) -> (4274, 4219, 3474).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1890, 1887, 518)
    // -> (1890, 1887, 481).
    // Item 4226, a bird walked on neither line: units (4274, 4219, 3474) -> (4274, 4039, 3483), guys (1108, 1171, 64) -> (1108, 1108, 1).
    // Item 4228, a path stack's `size` its high water: units (4274, 4039, 3483) -> (4274, 4039, 3464).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 2) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4274, 4039, 3464) -> (4274, 4048, 3420).
    // Item 4244, a mine's `mtn`: builds (1890, 1887, 481) -> (1890, 1887, 480).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 3) -> (550, 550, 1).
    // Item 4266, a guard order's walker: units (4274, 4048, 3420) -> (4274, 4210, 3390).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (4274, 4240, 907) -> (4274, 4240, 906), guys (1108, 1108, 1) -> (1108, 1108, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8276, 8276, 9) -> (8276, 8276, 8).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4274, 4240, 906) -> (4274, 4240, 900).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (1890, 1887, 478) -> (1890, 1890, 0), world (8276, 8276, 8) -> (8276, 8276, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4274, 4240, 900) -> (4274, 4268, 853).
    // Item 4491, the strafe's ranges walked: units (4274, 4268, 853) -> (4274, 4274, 1).
    // Item 4637, the Aztec slayer's mark (`unit_masks & 0x4000`): units (4274, 4274, 1) -> (4274, 4274, 0).
    (
        "run1559b",
        3294,
        [
            (4274, 4274, 0),
            (1890, 1890, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (550, 550, 0),
            (1108, 1108, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8276, 8276, 0),
        ],
    ),
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (267, 267, 2) -> (267, 267, 0).
    (
        "run1562",
        91,
        [
            (1084, 1084, 0),
            (519, 519, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (556, 556, 0),
            (368, 368, 0),
            (267, 267, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (7994, 7994, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0).
    // Item 4210, walked from the built start (4205b's words): units (4274, 4219, 3527) -> (4274,
    // 4219, 3476); builds (1890, 1887, 527) -> (1890, 1887, 518); guys (1108, 1171, 100) -> (1108,
    // 1171, 64); cities (30, 30, 3) -> (30, 30, 2); world (8276, 7557, 5229) -> (8276, 8276, 9).
    // Item 4218, the idle latch (`flags & 0x08`): units (4274, 4219, 3476) -> (4274, 4219, 3474).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1890, 1887, 518)
    // -> (1890, 1887, 481).
    // Item 4226, a bird walked on neither line: units (4274, 4219, 3474) -> (4274, 4039, 3483), guys (1108, 1171, 64) -> (1108, 1108, 1).
    // Item 4228, a path stack's `size` its high water: units (4274, 4039, 3483) -> (4274, 4039, 3464).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 2) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4274, 4039, 3464) -> (4274, 4048, 3420).
    // Item 4244, a mine's `mtn`: builds (1890, 1887, 481) -> (1890, 1887, 480).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (550, 550, 3) -> (550, 550, 1).
    // Item 4266, a guard order's walker: units (4274, 4048, 3420) -> (4274, 4210, 3390).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4422, the swarm's form -1: groups (550, 550, 1) -> (550, 550, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (4274, 4240, 907) -> (4274, 4240, 906), guys (1108, 1108, 1) -> (1108, 1108, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8276, 8276, 9) -> (8276, 8276, 8).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4274, 4240, 906) -> (4274, 4240, 900).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (1890, 1887, 478) -> (1890, 1890, 0), world (8276, 8276, 8) -> (8276, 8276, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4274, 4240, 900) -> (4274, 4268, 853).
    // Item 4491, the strafe's ranges walked: units (4274, 4268, 853) -> (4274, 4274, 1).
    // Item 4637, the Aztec slayer's mark (`unit_masks & 0x4000`): units (4274, 4274, 1) -> (4274, 4274, 0).
    (
        "run1564",
        3294,
        [
            (4274, 4274, 0),
            (1890, 1890, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (550, 550, 0),
            (1108, 1108, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8276, 8276, 0),
        ],
    ),
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0).
    // Item 4210, walked from the built start (4205b's words): units (4240, 4197, 3409) -> (4240,
    // 4197, 3360); builds (1890, 1887, 528) -> (1890, 1887, 519); guys (1112, 1175, 101) -> (1112,
    // 1175, 65); world (8294, 7575, 5253) -> (8294, 8294, 9).
    // Item 4218, the idle latch (`flags & 0x08`): units (4240, 4197, 3360) -> (4240, 4197, 3359).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1890, 1887, 519)
    // -> (1890, 1887, 481).
    // Item 4226, a bird walked on neither line: units (4240, 4197, 3359) -> (4240, 4017, 3395), guys (1112, 1175, 65) -> (1112, 1112, 2).
    // Item 4228, a path stack's `size` its high water: units (4240, 4017, 3395) -> (4240, 4017, 3377).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4240, 4017, 3377) -> (4240, 4026, 3398).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4240, 4026, 3398) -> (4240, 4029, 3415).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4240, 4029, 3415) -> (4240, 4029, 3414).
    // Item 4244, a mine's `mtn`: builds (1890, 1887, 481) -> (1890, 1887, 480).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (556, 556, 2) -> (556, 556, 1).
    // Item 4266, a guard order's walker: units (4240, 4029, 3414) -> (4240, 4194, 3364).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 2) -> (271, 271, 0).
    // Item 4415, the oil-well stand's cur_time: units (4240, 4200, 432) -> (4240, 4200, 431), guys (1112, 1112, 2) -> (1112, 1112, 1).
    // Item 4422, the swarm's form -1: groups (556, 556, 1) -> (556, 556, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: units (4240, 4200, 431) -> (4240, 4200, 430), guys (1112, 1112, 1) -> (1112, 1112, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (8294, 8294, 9) -> (8294, 8294, 8).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4240, 4200, 430) -> (4240, 4200, 424).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (1890, 1887, 478) -> (1890, 1890, 0), world (8294, 8294, 8) -> (8294, 8294, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4240, 4200, 424) -> (4240, 4228, 963).
    // Item 4491, the strafe's ranges walked: units (4240, 4228, 963) -> (4240, 4240, 0).
    (
        "run1570",
        3331,
        [
            (4240, 4240, 0),
            (1890, 1890, 0),
            (0, 0, 0),
            (0, 0, 0),
            (4, 4, 0),
            (556, 556, 0),
            (1112, 1112, 0),
            (271, 271, 0),
            (30, 30, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8294, 8294, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (4969, 4983, 4166) -> (4969, 4983, 4139); builds (1731,
    // 1729, 965) -> (1731, 1729, 958); guys (1429, 1506, 178) -> (1429, 1506, 78); cities (47, 47, 4)
    // -> (47, 47, 1); world (9108, 7521, 5669) -> (9108, 9108, 14).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9108, 9108, 14) ->
    // (9108, 9108, 10).
    // Item 4218, the idle latch (`flags & 0x08`): units (4969, 4983, 4139) -> (4969, 4983, 4140).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1731, 1729, 958)
    // -> (1731, 1729, 941).
    // Item 4226, a bird walked on neither line: units (4969, 4983, 4140) -> (4969, 4763, 4158), guys (1429, 1506, 78) -> (1429, 1429, 1).
    // Item 4228, a path stack's `size` its high water: units (4969, 4763, 4158) -> (4969, 4763, 4142).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (47, 47, 1) -> (47, 47, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4969, 4763, 4142) -> (4969, 4784, 4300).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (640, 640, 4) -> (640, 640, 3).
    // Item 4266, a guard order's walker: units (4969, 4784, 4300) -> (4969, 4889, 2804).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (1731, 1729, 941) -> (1731, 1729, 939), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (1731, 1729, 937) -> (1731, 1729, 938).
    // Item 4422, the swarm's form -1: groups (640, 640, 3) -> (640, 640, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (1429, 1429, 1) -> (1429, 1429, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (9108, 9108, 10) -> (9108, 9108, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (1731, 1729, 938) -> (1731, 1731, 1), world (9108, 9108, 9) -> (9108, 9108, 1).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (4969, 4889, 2804) -> (4969, 4945, 4289).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9108, 9108, 1) -> (9108, 9108, 0).
    // Item 4478, the nuke strikes its units in find_units' order: deaths (28, 28, 4) -> (28, 28, 0).
    // Item 4491, the strafe's ranges walked: units (4969, 4945, 4289) -> (4969, 4969, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (1731, 1731, 1) -> (1731, 1731, 0).
    (
        "run785",
        2178,
        [
            (4969, 4969, 0),
            (1731, 1731, 0),
            (0, 0, 0),
            (0, 0, 0),
            (28, 28, 0),
            (640, 640, 0),
            (1429, 1429, 0),
            (271, 271, 0),
            (47, 47, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9108, 9108, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5889, 5855, 5006) -> (5889, 5855, 4979); builds (2157,
    // 2155, 1285) -> (2157, 2155, 1278); guys (1765, 1842, 178) -> (1765, 1842, 78); world (9526,
    // 7939, 6468) -> (9526, 9526, 15).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9526, 9526, 15) ->
    // (9526, 9526, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (5889, 5855, 4979) -> (5889, 5855, 4982).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2157, 2155, 1278)
    // -> (2157, 2155, 1258).
    // Item 4226, a bird walked on neither line: units (5889, 5855, 4982) -> (5889, 5635, 5015), guys (1765, 1842, 78) -> (1765, 1765, 1).
    // Item 4228, a path stack's `size` its high water: units (5889, 5635, 5015) -> (5889, 5635, 5001).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (52, 52, 5) -> (52, 52, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5889, 5635, 5001) -> (5889, 5659, 5297).
    // Item 4234, a cast's three ranges walked: units (5889, 5659, 5297) -> (5889, 5662, 5221).
    // Item 4266, a guard order's walker: units (5889, 5662, 5221) -> (5889, 5809, 3724).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2157, 2155, 1258) -> (2157, 2155, 1256), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2157, 2155, 1254) -> (2157, 2155, 1256).
    // Item 4422, the swarm's form -1: groups (664, 664, 2) -> (664, 664, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (1765, 1765, 1) -> (1765, 1765, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (9526, 9526, 11) -> (9526, 9526, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2157, 2155, 1256) -> (2157, 2157, 1), world (9526, 9526, 9) -> (9526, 9526, 1).
    // Item 4468, a nuke strike's round keeps its spline and the ammo line walks its SplineData: ammo (281, 3, 280) -> (281, 281, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (5889, 5809, 3724) -> (5889, 5865, 5207).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9526, 9526, 1) -> (9526, 9526, 0).
    // Item 4491, the strafe's ranges walked: units (5889, 5865, 5207) -> (5889, 5889, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2157, 2157, 1) -> (2157, 2157, 0).
    (
        "run789",
        2799,
        [
            (5889, 5889, 0),
            (2157, 2157, 0),
            (0, 0, 0),
            (281, 281, 0),
            (0, 0, 0),
            (664, 664, 0),
            (1765, 1765, 0),
            (271, 271, 0),
            (52, 52, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9526, 9526, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5860, 5823, 4887) -> (5860, 5823, 4860); builds (2059,
    // 2057, 1209) -> (2059, 2057, 1202); guys (1704, 1781, 178) -> (1704, 1781, 78); world (9420,
    // 7833, 6400) -> (9420, 9420, 15).
    // Item 4209, the box's `clear_down`: items (15, 35, 25) -> (15, 15, 0); world (9420, 9420, 15) ->
    // (9420, 9420, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (5860, 5823, 4860) -> (5860, 5823, 4862).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2059, 2057, 1202)
    // -> (2059, 2057, 1181).
    // Item 4226, a bird walked on neither line: units (5860, 5823, 4862) -> (5860, 5603, 4906), guys (1704, 1781, 78) -> (1704, 1704, 1).
    // Item 4228, a path stack's `size` its high water: units (5860, 5603, 4906) -> (5860, 5603, 4890).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (52, 52, 5) -> (52, 52, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5860, 5603, 4890) -> (5860, 5627, 5173).
    // Item 4234, a cast's three ranges walked: units (5860, 5627, 5173) -> (5860, 5633, 5166).
    // Item 4266, a guard order's walker: units (5860, 5633, 5166) -> (5860, 5780, 3667).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2059, 2057, 1181) -> (2059, 2057, 1179), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2059, 2057, 1177) -> (2059, 2057, 1178).
    // Item 4422, the swarm's form -1: groups (652, 652, 2) -> (652, 652, 0).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (1704, 1704, 1) -> (1704, 1704, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (9420, 9420, 11) -> (9420, 9420, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2059, 2057, 1178) -> (2059, 2059, 1), world (9420, 9420, 9) -> (9420, 9420, 1).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (5860, 5780, 3667) -> (5860, 5836, 5145).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9420, 9420, 1) -> (9420, 9420, 0).
    // Item 4491, the strafe's ranges walked: units (5860, 5836, 5145) -> (5860, 5860, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2059, 2059, 1) -> (2059, 2059, 0).
    (
        "run795",
        2681,
        [
            (5860, 5860, 0),
            (2059, 2059, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (652, 652, 0),
            (1704, 1704, 0),
            (271, 271, 0),
            (52, 52, 0),
            (15, 15, 0),
            (330, 330, 0),
            (9420, 9420, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (9526, 9603, 8636) -> (9526, 9603, 8609); builds (2384,
    // 2381, 1424) -> (2384, 2381, 1417); groups (688, 688, 6) -> (688, 688, 5); guys (2341, 2425, 195)
    // -> (2341, 2425, 95); world (9442, 7855, 6428) -> (9442, 9442, 16).
    // Item 4209, the box's `clear_down`: items (10, 35, 28) -> (10, 10, 0); world (9442, 9442, 16) ->
    // (9442, 9442, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (9526, 9603, 8609) -> (9526, 9603, 8610).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2384, 2381, 1417)
    // -> (2384, 2381, 1400).
    // Item 4226, a bird walked on neither line: units (9526, 9603, 8610) -> (9526, 9363, 8566), guys (2341, 2425, 95) -> (2341, 2341, 11).
    // Item 4228, a path stack's `size` its high water: units (9526, 9363, 8566) -> (9526, 9363, 8551).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (58, 58, 5) -> (58, 58, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (9526, 9363, 8551) -> (9526, 9387, 8667).
    // Item 4234, a cast's three ranges walked: units (9526, 9387, 8667) -> (9526, 9396, 8822).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (9526, 9396, 8822) -> (9526, 9402, 8740).
    // Item 4257, the garrison chain's order: builds (2384, 2381, 1400) -> (2384, 2381, 1399).
    // Item 4266, a guard order's walker: units (9526, 9402, 8740) -> (9526, 9414, 8644).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2384, 2381, 1399) -> (2384, 2381, 1398), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): guys (2341, 2341,
    // 11) -> (2341, 2341, 3).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2384, 2381, 1396) -> (2384, 2381, 1397).
    // Item 4415, the oil-well stand's cur_time: guys (2341, 2341, 3) -> (2341, 2341, 2).
    // Item 4422, the swarm's form -1: groups (688, 688, 5) -> (688, 688, 4).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (2341, 2341, 2) -> (2341, 2341, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (688, 688, 4) -> (688, 688, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (9442, 9442, 11) -> (9442, 9442, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2384, 2381, 1397) -> (2384, 2384, 2), world (9442, 9442, 9) -> (9442, 9442, 1).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (9526, 9426, 7329) -> (9526, 9496, 8813).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9442, 9442, 1) -> (9442, 9442, 0).
    // Item 4491, the strafe's ranges walked: units (9526, 9496, 8813) -> (9526, 9526, 30).
    // Item 4495, a guided round walks calc_from_dir's spline in the recycled Spline's sizes: ammo (156, 0, 156) -> (156, 156, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2384, 2384, 2) -> (2384, 2384, 0).
    // Item 4511, a unit host's chain is the order of entry: units (9526, 9526, 30) -> (9526, 9526, 0).
    (
        "run810",
        3631,
        [
            (9526, 9526, 0),
            (2384, 2384, 0),
            (0, 0, 0),
            (156, 156, 0),
            (0, 0, 0),
            (688, 688, 0),
            (2341, 2341, 0),
            (271, 271, 0),
            (58, 58, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9442, 9442, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (9339, 9413, 8439) -> (9339, 9413, 8412); builds (2473,
    // 2469, 1560) -> (2473, 2469, 1553); guys (2450, 2534, 195) -> (2450, 2534, 95); world (9552,
    // 7965, 6484) -> (9552, 9552, 15).
    // Item 4209, the box's `clear_down`: items (10, 35, 28) -> (10, 10, 0); world (9552, 9552, 15) ->
    // (9552, 9552, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (9339, 9413, 8412) -> (9339, 9413, 8415).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2473, 2469, 1553)
    // -> (2473, 2469, 1532).
    // Item 4226, a bird walked on neither line: units (9339, 9413, 8415) -> (9339, 9173, 8367), guys (2450, 2534, 95) -> (2450, 2450, 11).
    // Item 4228, a path stack's `size` its high water: units (9339, 9173, 8367) -> (9339, 9173, 8350).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (58, 58, 5) -> (58, 58, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (9339, 9173, 8350) -> (9339, 9197, 8567).
    // Item 4257, the garrison chain's order: builds (2473, 2469, 1532) -> (2473, 2469, 1531).
    // Item 4266, a guard order's walker: units (9339, 9197, 8567) -> (9339, 9227, 8404).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2473, 2469, 1531) -> (2473, 2469, 1530), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): guys (2450, 2450,
    // 11) -> (2450, 2450, 4).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2473, 2469, 1528) -> (2473, 2469, 1529).
    // Item 4415, the oil-well stand's cur_time: units (9339, 9227, 8404) -> (9339, 9227, 8403), guys (2450, 2450, 4) -> (2450, 2450, 2).
    // Item 4422, the swarm's form -1: groups (676, 676, 6) -> (676, 676, 5).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (2450, 2450, 2) -> (2450, 2450, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (676, 676, 5) -> (676, 676, 1).
    // Item 4441, `mask_me` walks a footprint column by column: world (9552, 9552, 11) -> (9552, 9552, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2473, 2469, 1529) -> (2473, 2473, 2), world (9552, 9552, 9) -> (9552, 9552, 1).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): groups (676, 676, 1) -> (676, 676, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (9339, 9227, 8403) -> (9339, 9339, 35).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9552, 9552, 1) -> (9552, 9552, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2473, 2473, 2) -> (2473, 2473, 0).
    // Item 4511, a unit host's chain is the order of entry: units (9339, 9339, 35) -> (9339, 9339, 0).
    (
        "run823",
        4238,
        [
            (9339, 9339, 0),
            (2473, 2473, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (676, 676, 0),
            (2450, 2450, 0),
            (271, 271, 0),
            (58, 58, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9552, 9552, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (9362, 9436, 8403) -> (9362, 9436, 8376); builds (2473,
    // 2469, 1560) -> (2473, 2469, 1553); groups (688, 688, 6) -> (688, 688, 5); guys (2471, 2555, 194)
    // -> (2471, 2555, 94); world (9560, 7973, 6527) -> (9560, 9560, 15).
    // Item 4209, the box's `clear_down`: items (10, 35, 28) -> (10, 10, 0); world (9560, 9560, 15) ->
    // (9560, 9560, 11).
    // Item 4218, the idle latch (`flags & 0x08`): units (9362, 9436, 8376) -> (9362, 9436, 8379).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2473, 2469, 1553)
    // -> (2473, 2469, 1532).
    // Item 4226, a bird walked on neither line: units (9362, 9436, 8379) -> (9362, 9196, 8331), guys (2471, 2555, 94) -> (2471, 2471, 10).
    // Item 4228, a path stack's `size` its high water: units (9362, 9196, 8331) -> (9362, 9196, 8314).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (58, 58, 5) -> (58, 58, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (9362, 9196, 8314) -> (9362, 9220, 8572).
    // Item 4257, the garrison chain's order: builds (2473, 2469, 1532) -> (2473, 2469, 1531).
    // Item 4266, a guard order's walker: units (9362, 9220, 8572) -> (9362, 9250, 8445).
    // Item 4159r14, the Mongol Stable arm of `get_cost` (`MONGOL_STABLE_COST`, a tenth off a Stable unit's base): builds (2473, 2469, 1531) -> (2473, 2469, 1530), leaders (271, 271, 7) -> (271, 271, 5).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): guys (2471, 2471,
    // 10) -> (2471, 2471, 3).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2473, 2469, 1528) -> (2473, 2469, 1529).
    // Item 4415, the oil-well stand's cur_time: guys (2471, 2471, 3) -> (2471, 2471, 2).
    // Item 4422, the swarm's form -1: groups (688, 688, 5) -> (688, 688, 4).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (2471, 2471, 2) -> (2471, 2471, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (688, 688, 4) -> (688, 688, 0).
    // Item 4441, `mask_me` walks a footprint column by column: world (9560, 9560, 11) -> (9560, 9560, 9).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2473, 2469, 1529) -> (2473, 2473, 2), world (9560, 9560, 9) -> (9560, 9560, 1).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (9362, 9250, 8445) -> (9362, 9362, 35).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9560, 9560, 1) -> (9560, 9560, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2473, 2473, 2) -> (2473, 2473, 0).
    // Item 4511, a unit host's chain is the order of entry: units (9362, 9362, 35) -> (9362, 9362, 0).
    (
        "run825",
        4204,
        [
            (9362, 9362, 0),
            (2473, 2473, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (688, 688, 0),
            (2471, 2471, 0),
            (271, 271, 0),
            (58, 58, 0),
            (10, 10, 0),
            (330, 330, 0),
            (9560, 9560, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1201, 1312, 1056) -> (1201, 1312, 1053).
    // Item 4226, a bird walked on neither line: units (1201, 1312, 1053) -> (1201, 1192, 944), guys (403, 445, 78) -> (403, 403, 36).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (180, 180, 0) -> (180, 180, 1).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1201, 1192, 944) -> (1201, 1192, 942).
    // Item 4348, gaia's angles from the start dump: guys (403, 403, 36) -> (403, 403, 0).
    // Item 4891, the chapter walked from its lobby's built start: units (1201, 1201, 86) -> (1201, 1201, 0), builds (479, 479, 13) -> (479, 479, 0), leaders (267, 267, 3) -> (267, 267, 1), goods (180, 180, 1) -> (180, 180, 0), world (8020, 7301, 4558) -> (8020, 8020, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (267, 267, 1) -> (267, 267, 0).
    (
        "run839",
        634,
        [
            (1201, 1201, 0),
            (479, 479, 0),
            (0, 0, 0),
            (9, 9, 0),
            (0, 0, 0),
            (526, 526, 0),
            (403, 403, 0),
            (267, 267, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (8020, 8020, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1149, 1303, 1028) -> (1149, 1303, 1027).
    // Item 4226, a bird walked on neither line: units (1149, 1303, 1027) -> (1149, 1143, 875), guys (393, 449, 92) -> (393, 393, 36).
    // Item 4320, the score's dirty bits (`0x800000`, `0x1000000`) emitted, leader 0's 0x800007 agreeing: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4348, gaia's angles from the start dump: guys (393, 393, 36) -> (393, 393, 0).
    // Item 4897, the built walk holds a frame after its issuer's pump (chapter 65 off SEATED_CHAPTERS): units (1149, 1149, 88) -> (1149, 1149, 2), builds (583, 583, 13) -> (583, 583, 0), leaders (271, 271, 3) -> (271, 271, 0), world (8004, 7285, 4510) -> (8004, 8004, 0).
    // Item 4900, a golden line's group writes play: units (1149, 1149, 2) -> (1149, 1149, 0).
    (
        "run842",
        777,
        [
            (1149, 1149, 0),
            (583, 583, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (532, 532, 0),
            (393, 393, 0),
            (271, 271, 0),
            (9, 9, 0),
            (110, 110, 0),
            (180, 180, 0),
            (8004, 8004, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1154, 1308, 1028) -> (1154, 1308, 1027).
    // Item 4226, a bird walked on neither line: units (1154, 1308, 1027) -> (1154, 1148, 875), guys (393, 449, 92) -> (393, 393, 36).
    // Item 4320, the score's dirty bits (`0x800000`, `0x1000000`) emitted, leader 0's 0x800007 agreeing: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4348, gaia's angles from the start dump: guys (393, 393, 36) -> (393, 393, 0).
    // Item 4897, the built walk holds a frame after its issuer's pump (chapter 65 off SEATED_CHAPTERS): units (1154, 1154, 88) -> (1154, 1154, 2), builds (583, 583, 13) -> (583, 583, 0), leaders (271, 271, 3) -> (271, 271, 0), world (8004, 7285, 4510) -> (8004, 8004, 0).
    // Item 4900, a golden line's group writes play: units (1154, 1154, 2) -> (1154, 1154, 0).
    (
        "run842b",
        776,
        [
            (1154, 1154, 0),
            (583, 583, 0),
            (0, 0, 0),
            (0, 0, 0),
            (2, 2, 0),
            (532, 532, 0),
            (393, 393, 0),
            (271, 271, 0),
            (9, 9, 0),
            (110, 110, 0),
            (180, 180, 0),
            (8004, 8004, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (5770, 5833, 4677) -> (5770, 5833, 4618); builds (2095,
    // 2095, 73) -> (2095, 2095, 61); groups (640, 640, 8) -> (640, 640, 7); guys (1794, 1878, 184) ->
    // (1794, 1878, 84); world (9344, 7757, 6056) -> (9344, 9344, 8).
    // Item 4209, the box's `clear_down`: items (5, 35, 32) -> (5, 5, 0); world (9344, 9344, 8) ->
    // (9344, 9344, 2).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2095, 2095, 61)
    // -> (2095, 2095, 15).
    // Item 4226, a bird walked on neither line: units (5770, 5833, 4618) -> (5770, 5593, 4590), guys (1794, 1878, 84) -> (1794, 1794, 0).
    // Item 4228, a path stack's `size` its high water: units (5770, 5593, 4590) -> (5770, 5593, 4579).
    // Item 4229, the herd arm and the caravan's per-leader bit: goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (5770, 5593, 4579) -> (5770, 5602, 4804).
    // Item 4234, a cast's three ranges walked: units (5770, 5602, 4804) -> (5770, 5605, 4899).
    // Item 4244, a mine's `mtn`: builds (2095, 2095, 15) -> (2095, 2095, 13).
    // Item 4257, the garrison chain's order: builds (2095, 2095, 13) -> (2095, 2095, 11).
    // Item 4266, a guard order's walker: units (5770, 5605, 4899) -> (5770, 5770, 21).
    // Item 4388, `Leader::init`'s row on the unseated slots (`diplos[2..7]` 0|1): leaders (271, 271, 5) -> (271, 271, 3).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2095, 2095, 7) -> (2095, 2095, 5).
    // Item 4422, the swarm's form -1: groups (640, 640, 7) -> (640, 640, 5).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (640, 640, 5) -> (640, 640, 1).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (5770, 5770, 21) -> (5770, 5770, 17).
    // Item 4441, `mask_me` walks a footprint column by column: world (9344, 9344, 2) -> (9344, 9344, 1).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (5770, 5770, 17) -> (5770, 5770, 0).
    // Item 4455, `check_orphaned_buildings` marks a site with no builder
    // (`build_masks` `0x2000`): builds (2095, 2095, 5) -> (2095, 2095, 1).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): groups (640, 640, 1) -> (640, 640, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9344, 9344, 1) -> (9344, 9344, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2095, 2095, 1) -> (2095, 2095, 0).
    (
        "run854",
        3301,
        [
            (5770, 5770, 0),
            (2095, 2095, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (640, 640, 0),
            (1794, 1794, 0),
            (271, 271, 0),
            (36, 36, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9344, 9344, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (10342, 10233, 9575) -> (10342, 10233, 9554); builds (2288,
    // 2283, 1566) -> (2288, 2283, 1562); groups (640, 640, 6) -> (640, 640, 5); guys (2210, 2294, 185)
    // -> (2210, 2294, 85); cities (64, 64, 4) -> (64, 64, 1); world (9534, 7947, 6461) -> (9534, 9534,
    // 17).
    // Item 4209, the box's `clear_down`: units (10342, 10233, 9554) -> (10342, 10233, 9553); items (0,
    // 35, 35) -> (0, 0, 0); world (9534, 9534, 17) -> (9534, 9534, 12).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2288, 2283, 1562)
    // -> (2288, 2283, 1536).
    // Item 4226, a bird walked on neither line: units (10342, 10233, 9553) -> (10342, 9993, 9577), guys (2210, 2294, 85) -> (2210, 2210, 1).
    // Item 4228, a path stack's `size` its high water: units (10342, 9993, 9577) -> (10342, 9993, 9567).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (64, 64, 1) -> (64, 64, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (10342, 9993, 9567) -> (10342, 10017, 9652).
    // Item 4234, a cast's three ranges walked: units (10342, 10017, 9652) -> (10342, 10056, 9510).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (10342, 10056, 9510) -> (10342, 10179, 7746).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (640, 640, 5) -> (640, 640, 4).
    // Item 4257, the garrison chain's order: builds (2288, 2283, 1536) -> (2288, 2283, 1535).
    // Item 4258, `Group::add`'s OR of its new member's role: groups (640, 640, 4) -> (640, 640, 3).
    // Item 4266, a guard order's walker: units (10342, 10179, 7746) -> (10342, 10188, 7833).
    // Item 4388, `Leader::init`'s row on the unseated slots: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2288, 2283, 1534) -> (2288, 2283, 1535).
    // Item 4415, the oil-well stand's cur_time: guys (2210, 2210, 1) -> (2210, 2210, 0).
    // Item 4422, the swarm's form -1: groups (640, 640, 3) -> (640, 640, 2).
    // Item 4441, `mask_me` walks a footprint column by column: world (9534, 9534, 12) -> (9534, 9534, 11).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (10342, 10188, 7833) -> (10342, 10188, 7824).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2288, 2283, 1535) -> (2288, 2288, 2), world (9534, 9534, 11) -> (9534, 9534, 1).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (10342, 10188, 7824) -> (10342, 10188, 7823), groups (640, 640, 2) -> (640, 640, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (10342, 10188, 7824) -> (10342, 10342, 2).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (10342, 10342, 2) -> (10342, 10342, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9534, 9534, 1) -> (9534, 9534, 0).
    // Item 4478, the nuke strikes its units in find_units' order: deaths (28, 28, 7) -> (28, 28, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2288, 2288, 2) -> (2288, 2288, 0).
    (
        "run865",
        4859,
        [
            (10342, 10342, 0),
            (2288, 2288, 0),
            (0, 0, 0),
            (0, 0, 0),
            (28, 28, 0),
            (640, 640, 0),
            (2210, 2210, 0),
            (271, 271, 0),
            (64, 64, 0),
            (0, 0, 0),
            (330, 330, 0),
            (9534, 9534, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1636, 1776, 294) -> (1636, 1776, 263).
    // Item 4226, a bird walked on neither line: units (1636, 1776, 263) -> (1636, 1636, 123), guys (578, 627, 85) -> (578, 578, 36).
    // Item 4228, a path stack's `size` its high water: units (1636, 1636, 123) -> (1636, 1636, 122).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 4) -> (271, 271, 3).
    // Item 4348, gaia's angles from the start dump: units (1636, 1636, 122) -> (1636, 1636, 86), guys (578, 578, 36) -> (578, 578, 0).
    // Item 4891, the chapter walked from its lobby's built start: units (1636, 1636, 86) -> (1636, 1636, 0), builds (517, 517, 13) -> (517, 517, 0), leaders (271, 271, 3) -> (271, 271, 1), world (8004, 7285, 4510) -> (8004, 8004, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run870",
        901,
        [
            (1636, 1636, 0),
            (517, 517, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (578, 578, 0),
            (271, 271, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (8004, 8004, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (11125, 10562, 9845) -> (11125, 10562, 9821); builds (2737,
    // 2732, 1950) -> (2737, 2732, 1946); guys (2832, 2923, 224) -> (2832, 2923, 124); cities (64, 64,
    // 7) -> (64, 64, 4); world (9518, 7931, 6568) -> (9518, 9518, 18).
    // Item 4209, the box's `clear_down`: items (0, 35, 35) -> (0, 0, 0); world (9518, 9518, 18) ->
    // (9518, 9518, 12).
    // Item 4218, the idle latch (`flags & 0x08`): units (11125, 10562, 9821) -> (11125, 10562, 9823).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2737, 2732, 1946)
    // -> (2737, 2732, 1918).
    // Item 4226, a bird walked on neither line: units (11125, 10562, 9823) -> (11125, 10302, 9875), guys (2832, 2923, 124) -> (2832, 2832, 33).
    // Item 4228, a path stack's `size` its high water: units (11125, 10302, 9875) -> (11125, 10302, 9851).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (64, 64, 4) -> (64, 64, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (11125, 10302, 9851) -> (11125, 10326, 9965).
    // Item 4234, a cast's three ranges walked: units (11125, 10326, 9965) -> (11125, 10656, 9933).
    // Item 4159's third residue: units (11125, 10656, 9933) -> (11125, 10656, 9930), the bleed reading `anti_att` (measured on the tree merged with item 4234's).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (11125, 10656, 9930) -> (11125, 10662, 9730).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (2832, 2832, 33) -> (2832, 2832, 26).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (616, 616, 10) -> (616, 616, 7).
    // Item 4257, the garrison chain's order: builds (2737, 2732, 1918) -> (2737, 2732, 1917).
    // Item 4266, a guard order's walker: units (11125, 10662, 9730) -> (11125, 10809, 9782).
    // Item 4388, `Leader::init`'s row on the unseated slots: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): guys (2832, 2832,
    // 26) -> (2832, 2832, 5).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2737, 2732, 1916) -> (2737, 2732, 1917).
    // Item 4415, the oil-well stand's cur_time: units (11125, 10815, 9506) -> (11125, 10815, 9505), guys (2832, 2832, 5) -> (2832, 2832, 3).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (2832, 2832, 3) -> (2832, 2832, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (616, 616, 7) -> (616, 616, 3).
    // Item 4441, `mask_me` walks a footprint column by column: world (9518, 9518, 12) -> (9518, 9518, 11).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (11125, 10815, 9505) -> (11125, 10815, 9496).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2737, 2732, 1917) -> (2737, 2737, 2), world (9518, 9518, 11) -> (9518, 9518, 1).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (11125, 10815, 9496) -> (11125, 10815, 9495), groups (616, 616, 3) -> (616, 616, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (11125, 10815, 9496) -> (11125, 11095, 9391).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (11125, 11095, 9391) -> (11125, 11095, 9390).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9518, 9518, 1) -> (9518, 9518, 0).
    // Item 4491, the strafe's ranges walked: units (11125, 11095, 9390) -> (11125, 11125, 76).
    // Item 4497, a bomb's round carries its pool slot's last accuracy: ammo (15, 15, 5) -> (15, 15, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2737, 2737, 2) -> (2737, 2737, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (11125, 11125, 76) -> (11125, 11125, 75).
    // Item 4511, a unit host's chain is the order of entry: units (11125, 11125, 75) -> (11125, 11125, 0).
    (
        "run882b",
        6808,
        [
            (11125, 11125, 0),
            (2737, 2737, 0),
            (0, 0, 0),
            (15, 15, 0),
            (0, 0, 0),
            (616, 616, 0),
            (2832, 2832, 0),
            (271, 271, 0),
            (64, 64, 0),
            (0, 0, 0),
            (330, 330, 0),
            (9518, 9518, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (11180, 10557, 9936) -> (11180, 10557, 9912); builds (2737,
    // 2732, 1951) -> (2737, 2732, 1947); guys (2832, 2923, 222) -> (2832, 2923, 122); cities (64, 64,
    // 7) -> (64, 64, 4); world (9536, 7949, 6589) -> (9536, 9536, 18).
    // Item 4209, the box's `clear_down`: items (0, 35, 35) -> (0, 0, 0); world (9536, 9536, 18) ->
    // (9536, 9536, 12).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2737, 2732, 1947)
    // -> (2737, 2732, 1919).
    // Item 4226, a bird walked on neither line: units (11180, 10557, 9912) -> (11180, 10297, 9964), guys (2832, 2923, 122) -> (2832, 2832, 31).
    // Item 4228, a path stack's `size` its high water: units (11180, 10297, 9964) -> (11180, 10297, 9942).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (64, 64, 4) -> (64, 64, 0), goods (330, 330, 2) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (11180, 10297, 9942) -> (11180, 10321, 10105).
    // Item 4234, a cast's three ranges walked: units (11180, 10321, 10105) -> (11180, 10654, 10052).
    // Item 4159's third residue: units (11180, 10654, 10052) -> (11180, 10654, 10050), the bleed reading `anti_att` (measured on the tree merged with item 4234's).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (11180, 10654, 10050) -> (11180, 10660, 9041).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (11180, 10660, 9041) -> (11180, 10660, 9040).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (2832, 2832, 31) -> (2832, 2832, 24).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (616, 616, 10) -> (616, 616, 7).
    // Item 4257, the garrison chain's order: builds (2737, 2732, 1919) -> (2737, 2732, 1918).
    // Item 4266, a guard order's walker: units (11180, 10660, 9040) -> (11180, 10807, 10077).
    // Item 4388, `Leader::init`'s row on the unseated slots: leaders (271, 271, 5) -> (271, 271, 4).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 4) -> (271, 271, 2).
    // Item 4397, the start's walk leaving the oil to `compute_all_territory` (a capital's disc lists its patches first): leaders one parted range fewer, after item 4400's (the pin below).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): guys (2832, 2832,
    // 24) -> (2832, 2832, 5).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2737, 2732, 1917) -> (2737, 2732, 1918).
    // Item 4415, the oil-well stand's cur_time: units (11180, 10834, 9394) -> (11180, 10834, 9393), guys (2832, 2832, 5) -> (2832, 2832, 3).
    // Item 4420, a dead missile's turret_inc on its slot's next guy 0: guys (2832, 2832, 3) -> (2832, 2832, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (616, 616, 7) -> (616, 616, 3).
    // Item 4441, `mask_me` walks a footprint column by column: world (9536, 9536, 12) -> (9536, 9536, 11).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (11180, 10834, 9393) -> (11180, 10834, 9384).
    // Item 4447, an empty building at its ceiling ejects (`build_masks` `0x4000`): builds (2737, 2732, 1918) -> (2737, 2732, 1917).
    // Item 4465, a hangar's launching walks its array; a nuke's strike writes the silo's visible and relights its fog: builds (2737, 2732, 1917) -> (2737, 2737, 2), world (9536, 9536, 11) -> (9536, 9536, 1).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (11180, 10834, 9384) -> (11180, 10834, 9383), groups (616, 616, 3) -> (616, 616, 0).
    // Item 4474, the units line walks AirPatrolOrder's own ranges; an airbase exit turns through Unit::set_angle; every units count nearer the stream's: units (11180, 10834, 9384) -> (11180, 11114, 9164).
    // Item 4477, the farmer's turn east is Unit::set_angle whole (groups facing): units (11180, 11114, 9164) -> (11180, 11114, 9163).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (9536, 9536, 1) -> (9536, 9536, 0).
    // Item 4491, the strafe's ranges walked: units (11180, 11114, 9163) -> (11180, 11180, 76).
    // Item 4497, a bomb's round carries its pool slot's last accuracy: ammo (36, 36, 5) -> (36, 36, 0).
    // Item 4499, `reg_xport_peasants` indexed without a bound (a rider bound for a sea
    // region counts in `reg_gatherers`): leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4483, an AIRDEFENSE-line building finishes with `job_counter` `0x40000000` (`Wall::activate`): builds (2737, 2737, 2) -> (2737, 2737, 0).
    // Item 4502, the CEO bit, unit_masks2 & 0x10000, at birth and in set_type: units (11180, 11180, 76) -> (11180, 11180, 75).
    // Item 4511, a unit host's chain is the order of entry: units (11180, 11180, 75) -> (11180, 11180, 0).
    (
        "run883b",
        6821,
        [
            (11180, 11180, 0),
            (2737, 2737, 0),
            (0, 0, 0),
            (36, 36, 0),
            (0, 0, 0),
            (616, 616, 0),
            (2832, 2832, 0),
            (271, 271, 0),
            (64, 64, 0),
            (0, 0, 0),
            (330, 330, 0),
            (9536, 9536, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (2652, 2987, 625) -> (2652, 2987, 343); builds (709, 709,
    // 20) -> (709, 709, 7); guys (900, 1012, 212) -> (900, 1012, 112); world (8966, 7379, 5253) ->
    // (8966, 8966, 1).
    // Item 4209, the box's `clear_down`: items (30, 35, 11) -> (30, 30, 0); world (8966, 8966, 1) ->
    // (8966, 8966, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2652, 2987, 343) -> (2652, 2987, 341).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (709, 709, 7) ->
    // (709, 709, 0).
    // Item 4226, a bird walked on neither line: units (2652, 2987, 341) -> (2652, 2652, 6), guys (900, 1012, 112) -> (900, 900, 0).
    // Item 4228, a path stack's `size` its high water: units (2652, 2652, 6) -> (2652, 2652, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run893b",
        3975,
        [
            (2652, 2652, 0),
            (709, 709, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (900, 900, 0),
            (271, 271, 0),
            (9, 9, 0),
            (30, 30, 0),
            (330, 330, 0),
            (8966, 8966, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (4112, 4387, 3652) -> (4112, 4387, 3617); builds (1508,
    // 1508, 40) -> (1508, 1508, 26); guys (1352, 1464, 217) -> (1352, 1464, 117); world (9122, 7535,
    // 5619) -> (9122, 9122, 6).
    // Item 4209, the box's `clear_down`: items (5, 35, 32) -> (5, 5, 0); world (9122, 9122, 6) ->
    // (9122, 9122, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4112, 4387, 3617) -> (4112, 4387, 3620).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1508, 1508, 26)
    // -> (1508, 1508, 5).
    // Item 4226, a bird walked on neither line: units (4112, 4387, 3620) -> (4112, 4067, 3348), guys (1352, 1464, 117) -> (1352, 1352, 5).
    // Item 4228, a path stack's `size` its high water: units (4112, 4067, 3348) -> (4112, 4067, 3338).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 3) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4112, 4067, 3338) -> (4112, 4076, 2883).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (4112, 4076, 2883) -> (4112, 4076, 2882).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (4112, 4076, 2882) -> (4112, 4091, 2837).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (4112, 4091, 2837) -> (4112, 4091, 2835).
    // Item 4244, a mine's `mtn`: builds (1508, 1508, 5) -> (1508, 1508, 2).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (1352, 1352, 5) -> (1352, 1352, 3).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (568, 568, 5) -> (568, 568, 4).
    // Item 4257, the garrison chain's order: units (4112, 4091, 2835) -> (4112, 4091, 2823); builds (1508, 1508, 2) -> (1508, 1508, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4411, a unit inside takes `last_z = z` (`Unit::process`'s inside arm): units (4112, 4112,
    // 18) -> (4112, 4112, 15); guys (1352, 1352, 3) -> (1352, 1352, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (568, 568, 4) -> (568, 568, 0).
    // Item 4435, a transport's birth `form` 0 (`transport_boat`, `Unit::init`'s): units (4112, 4112, 15) -> (4112, 4112, 12).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4112, 4112, 12) -> (4112, 4112, 10).
    // Item 4511, a unit host's chain is the order of entry: units (4112, 4112, 10) -> (4112, 4112, 0).
    (
        "run912e",
        12753,
        [
            (4112, 4112, 0),
            (1508, 1508, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (568, 568, 0),
            (1352, 1352, 0),
            (271, 271, 0),
            (27, 27, 0),
            (5, 5, 0),
            (330, 330, 0),
            (9122, 9122, 0),
        ],
    ),
    // Item 4218, the idle latch (`flags & 0x08`): units (1118, 1235, 925) -> (1118, 1235, 924).
    // Item 4226, a bird walked on neither line: units (1118, 1235, 924) -> (1118, 1115, 808), guys (375, 417, 78) -> (375, 375, 36).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1118, 1115, 808) -> (1118, 1115, 807).
    // Item 4348, gaia's angles from the start dump: guys (375, 375, 36) -> (375, 375, 0).
    // Item 4891, the chapter walked from its lobby's built start: units (1118, 1118, 87) -> (1118, 1118, 0), builds (479, 479, 13) -> (479, 479, 0), leaders (267, 267, 3) -> (267, 267, 1), world (7994, 7275, 4481) -> (7994, 7994, 0).
    // Item 4894, a random seat's leader_flags & 0x10: leaders (267, 267, 1) -> (267, 267, 0).
    (
        "run938b",
        630,
        [
            (1118, 1118, 0),
            (479, 479, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (526, 526, 0),
            (375, 375, 0),
            (267, 267, 0),
            (6, 6, 0),
            (110, 110, 0),
            (180, 180, 0),
            (7994, 7994, 0),
        ],
    ),
    // Item 4205, the built start: units (2726, 3048, 2294) -> (2726, 3048, 2260); builds (1580,
    // 1580, 34) -> (1580, 1580, 21); guys (819, 959, 176) -> (819, 959, 140); cities (27, 27,
    // 2) -> (27, 27, 1); world (8150, 7431, 4899) -> (8150, 8150, 14).
    // Item 4209, the box's `clear_down`: items (40, 110, 84) -> (40, 40, 0); world (8150, 8150, 14) ->
    // (8150, 8150, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2726, 3048, 2260) -> (2726, 3048, 2259).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1580, 1580, 21)
    // -> (1580, 1580, 4).
    // Item 4226, a bird walked on neither line: units (2726, 3048, 2259) -> (2726, 2648, 1940), guys (819, 959, 140) -> (819, 819, 0).
    // Item 4228, a path stack's `size` its high water: units (2726, 2648, 1940) -> (2726, 2648, 1928).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2726, 2648, 1928) -> (2726, 2657, 1897).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (2726, 2657, 1897) -> (2726, 2657, 1896).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2726, 2657, 1896) -> (2726, 2657, 1895).
    // Item 4244, a mine's `mtn`: builds (1580, 1580, 4) -> (1580, 1580, 2).
    // Item 4257, the garrison chain's order: builds (1580, 1580, 2) -> (1580, 1580, 0).
    // Item 4266, a guard order's walker: units (2726, 2657, 1895) -> (2726, 2723, 1530).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    (
        "run943c",
        10674,
        [
            (2726, 2726, 0),
            (1580, 1580, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (819, 819, 0),
            (271, 271, 0),
            (27, 27, 0),
            (40, 40, 0),
            (180, 180, 0),
            (8150, 8150, 0),
        ],
    ),
    // Item 4205, the built start: units (2838, 3119, 2310) -> (2838, 3119, 2277); builds (1580,
    // 1580, 33) -> (1580, 1580, 20); guys (826, 966, 176) -> (826, 966, 140); cities (27, 27,
    // 2) -> (27, 27, 1); world (8164, 7445, 4942) -> (8164, 8164, 14).
    // Item 4209, the box's `clear_down`: items (40, 110, 84) -> (40, 40, 0); world (8164, 8164, 14) ->
    // (8164, 8164, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2838, 3119, 2277) -> (2838, 3119, 2276).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1580, 1580, 20)
    // -> (1580, 1580, 5).
    // Item 4226, a bird walked on neither line: units (2838, 3119, 2276) -> (2838, 2709, 2009), guys (826, 966, 140) -> (826, 826, 0).
    // Item 4228, a path stack's `size` its high water: units (2838, 2709, 2009) -> (2838, 2709, 1995).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 1) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2838, 2709, 1995) -> (2838, 2718, 1493).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (2838, 2718, 1493) -> (2838, 2718, 1492).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2838, 2718, 1492) -> (2838, 2718, 1490).
    // Item 4244, a mine's `mtn`: builds (1580, 1580, 5) -> (1580, 1580, 3).
    // Item 4257, the garrison chain's order: builds (1580, 1580, 3) -> (1580, 1580, 1).
    // Item 4266, a guard order's walker: units (2838, 2718, 1490) -> (2838, 2784, 1839).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2838, 2838, 2) -> (2838, 2838, 0).
    (
        "run946",
        10842,
        [
            (2838, 2838, 0),
            (1580, 1580, 0),
            (0, 0, 0),
            (15, 15, 0),
            (0, 0, 0),
            (532, 532, 0),
            (826, 826, 0),
            (271, 271, 0),
            (27, 27, 0),
            (40, 40, 0),
            (180, 180, 0),
            (8164, 8164, 0),
        ],
    ),
    // Item 4205, the built start: units (2832, 3140, 2431) -> (2832, 3140, 2402); builds (1598,
    // 1598, 36) -> (1598, 1598, 24); guys (875, 1015, 180) -> (875, 1015, 144); world (8096,
    // 7377, 4771) -> (8096, 8096, 15).
    // Item 4209, the box's `clear_down`: items (35, 110, 87) -> (35, 35, 0); world (8096, 8096, 15) ->
    // (8096, 8096, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2832, 3140, 2402) -> (2832, 3140, 2399).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1598, 1598, 24)
    // -> (1598, 1598, 4).
    // Item 4226, a bird walked on neither line: units (2832, 3140, 2399) -> (2832, 2730, 2097), guys (875, 1015, 144) -> (875, 875, 4).
    // Item 4228, a path stack's `size` its high water: units (2832, 2730, 2097) -> (2832, 2730, 2084).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (27, 27, 3) -> (27, 27, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2832, 2730, 2084) -> (2832, 2739, 2054).
    // Item 4234, a cast's three ranges walked: units (2832, 2739, 2054) -> (2832, 2742, 2099).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (2832, 2742, 2099) -> (2832, 2742, 2098).
    // Item 4244, a mine's `mtn`: builds (1598, 1598, 4) -> (1598, 1598, 2).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (875, 875, 4) -> (875, 875, 0).
    // Item 4257, the garrison chain's order: builds (1598, 1598, 2) -> (1598, 1598, 0).
    // Item 4266, a guard order's walker: units (2832, 2742, 2098) -> (2832, 2808, 2022).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4332, `Unit::think`'s citizen bit `0x80000` emitted: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (2832, 2832, 2) -> (2832, 2832, 0).
    (
        "run954b",
        12155,
        [
            (2832, 2832, 0),
            (1598, 1598, 0),
            (0, 0, 0),
            (9, 9, 0),
            (2, 2, 0),
            (532, 532, 0),
            (875, 875, 0),
            (271, 271, 0),
            (27, 27, 0),
            (35, 35, 0),
            (180, 180, 0),
            (8096, 8096, 0),
        ],
    ),
    // Item 4205, the built start: units (490, 550, 108) -> (490, 550, 62); builds (455, 455,
    // 15) -> (455, 455, 2); guys (160, 181, 23) -> (160, 181, 21); world (7291, 7275, 3748) ->
    // (7291, 7291, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (490, 550, 62) -> (490, 550, 61).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (455, 455, 2) ->
    // (455, 455, 0).
    // Item 4226, a bird walked on neither line: units (490, 550, 61) -> (490, 490, 1), guys (160, 181, 21) -> (160, 160, 0).
    // Item 4228, a path stack's `size` its high water: units (490, 490, 1) -> (490, 490, 0).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (267, 267, 3) -> (267, 267, 1).
    // Item 4400, the `leader_flags` bits: leaders (267, 267, 1) -> (267, 267, 0).
    (
        "run958b",
        375,
        [
            (490, 490, 0),
            (455, 455, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (538, 538, 0),
            (160, 160, 0),
            (267, 267, 0),
            (6, 6, 0),
            (110, 110, 0),
            (120, 120, 0),
            (7291, 7291, 0),
        ],
    ),
    // Item 4208, the whales' piece: units (4466, 4844, 3954) -> (4466, 4844, 3921); builds (1832,
    // 1832, 48) -> (1832, 1832, 35); guys (1514, 1668, 268) -> (1514, 1668, 168); cities (17, 17, 2)
    // -> (17, 17, 1); world (9056, 7469, 5567) -> (9056, 9056, 7).
    // Item 4209, the box's `clear_down`: items (0, 35, 35) -> (0, 0, 0); world (9056, 9056, 7) ->
    // (9056, 9056, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (4466, 4844, 3921) -> (4466, 4844, 3924).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (1832, 1832, 35)
    // -> (1832, 1832, 4).
    // Item 4226, a bird walked on neither line: units (4466, 4844, 3924) -> (4466, 4394, 3554), guys (1514, 1668, 168) -> (1514, 1514, 14).
    // Item 4228, a path stack's `size` its high water: units (4466, 4394, 3554) -> (4466, 4394, 3543).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (17, 17, 1) -> (17, 17, 0), goods (330, 330, 1) -> (330, 330, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (4466, 4394, 3543) -> (4466, 4397, 3129).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (4466, 4397, 3129) -> (4466, 4397, 3128).
    // Item 4244, a mine's `mtn`: builds (1832, 1832, 4) -> (1832, 1832, 2).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: units (4466, 4397, 3128) -> (4466, 4397, 3114); guys (1514, 1514, 14) -> (1514, 1514, 0).
    // Item 4255, `equals_group`'s `get_num` on an emptied last slot: groups (562, 562, 5) -> (562, 562, 4).
    // Item 4257, the garrison chain's order: units (4466, 4397, 3114) -> (4466, 4397, 3090); builds (1832, 1832, 2) -> (1832, 1832, 0).
    // Item 4266, a guard order's walker: units (4466, 4397, 3090) -> (4466, 4454, 2964).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 3) -> (271, 271, 2).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4400, the `leader_flags` bits: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4425, a member compute_dests skips keeps its record offset: groups (562, 562, 4) -> (562, 562, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (4466, 4466, 2) -> (4466, 4466, 0).
    (
        "run959",
        18368,
        [
            (4466, 4466, 0),
            (1832, 1832, 0),
            (0, 0, 0),
            (9, 9, 0),
            (0, 0, 0),
            (562, 562, 0),
            (1514, 1514, 0),
            (271, 271, 0),
            (17, 17, 0),
            (0, 0, 0),
            (330, 330, 0),
            (9056, 9056, 0),
        ],
    ),
    // Item 4205, the built start: units (3135, 3263, 2550) -> (3135, 3263, 2517); builds (2052,
    // 2052, 46) -> (2052, 2052, 33); cities (35, 35, 4) -> (35, 35, 3); world (7513, 7497,
    // 4325) -> (7513, 7513, 9).
    // Item 4209, the box's `clear_down`: items (60, 110, 69) -> (60, 60, 0); world (7513, 7513, 9) ->
    // (7513, 7513, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3135, 3263, 2517) -> (3135, 3263, 2518).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2052, 2052, 33)
    // -> (2052, 2052, 5).
    // Item 4226, a bird walked on neither line: units (3135, 3263, 2518) -> (3135, 2958, 2405), guys (941, 1046, 106) -> (941, 941, 1).
    // Item 4228, a path stack's `size` its high water: units (3135, 2958, 2405) -> (3135, 2958, 2399).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (35, 35, 3) -> (35, 35, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3135, 2958, 2399) -> (3135, 2970, 1737).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3135, 2970, 1737) -> (3135, 2970, 1734).
    // Item 4244, a mine's `mtn`: builds (2052, 2052, 5) -> (2052, 2052, 3).
    // Item 4257, the garrison chain's order: units (3135, 2970, 1734) -> (3135, 2970, 1716); builds (2052, 2052, 3) -> (2052, 2052, 1).
    // Item 4266, a guard order's walker: units (3135, 2970, 1716) -> (3135, 3126, 1560).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4328, a packed merchant out of `reg_unpack_merch`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3135, 3135, 4) -> (3135, 3135, 1).
    // Item 4446, piece 138's (4, 0, 0) node row, the Cavalry Archer's turret from its saddle: units (3135, 3135, 1) -> (3135, 3135, 0), guys (941, 941, 1) -> (941, 941, 0).
    (
        "run973g",
        12286,
        [
            (3135, 3135, 0),
            (2052, 2052, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (532, 532, 0),
            (941, 941, 0),
            (271, 271, 0),
            (35, 35, 0),
            (60, 60, 0),
            (120, 120, 0),
            (7513, 7513, 0),
        ],
    ),
    // Item 4205, the built start: units (2003, 2230, 1758) -> (2003, 2230, 1723); builds (789,
    // 789, 20) -> (789, 789, 7); guys (533, 638, 141) -> (533, 638, 105); world (8052, 7333,
    // 4648) -> (8052, 8052, 7).
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0); world (8052, 8052, 7) ->
    // (8052, 8052, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (2003, 2230, 1723) -> (2003, 2230, 1722).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (789, 789, 7) ->
    // (789, 789, 0).
    // Item 4226, a bird walked on neither line: units (2003, 2230, 1722) -> (2003, 1910, 1500), guys (533, 638, 105) -> (533, 533, 0).
    // Item 4228, a path stack's `size` its high water: units (2003, 1910, 1500) -> (2003, 1910, 1495).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (17, 17, 1) -> (17, 17, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (2003, 1910, 1495) -> (2003, 1913, 1531).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (2003, 1913, 1531) -> (2003, 1958, 1484).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (2003, 1958, 1484) -> (2003, 1958, 1482).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run984b",
        6011,
        [
            (2003, 2003, 0),
            (789, 789, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (538, 538, 0),
            (533, 533, 0),
            (271, 271, 0),
            (17, 17, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8052, 8052, 0),
        ],
    ),
    // Item 4205, the built start: units (1903, 2165, 1626) -> (1903, 2165, 1594); builds (827,
    // 827, 21) -> (827, 827, 8); guys (540, 645, 141) -> (540, 645, 105); world (8078, 7359,
    // 4721) -> (8078, 8078, 7).
    // Item 4209, the box's `clear_down`: items (75, 110, 55) -> (75, 75, 0); world (8078, 8078, 7) ->
    // (8078, 8078, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (1903, 2165, 1594) -> (1903, 2165, 1593).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (827, 827, 8) ->
    // (827, 827, 0).
    // Item 4226, a bird walked on neither line: units (1903, 2165, 1593) -> (1903, 1855, 1335), guys (540, 645, 105) -> (540, 540, 0).
    // Item 4228, a path stack's `size` its high water: units (1903, 1855, 1335) -> (1903, 1855, 1329).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (17, 17, 1) -> (17, 17, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (1903, 1855, 1329) -> (1903, 1858, 1372).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (1903, 1858, 1372) -> (1903, 1858, 1369).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 0).
    (
        "run984c",
        6251,
        [
            (1903, 1903, 0),
            (827, 827, 0),
            (0, 0, 0),
            (3, 3, 0),
            (0, 0, 0),
            (538, 538, 0),
            (540, 540, 0),
            (271, 271, 0),
            (17, 17, 0),
            (75, 75, 0),
            (180, 180, 0),
            (8078, 8078, 0),
        ],
    ),
    // Item 4205, the built start: units (3289, 3742, 3058) -> (3289, 3742, 3041); builds (2783,
    // 2783, 54) -> (2783, 2783, 43); world (7443, 7427, 4174) -> (7443, 7443, 15).
    // Item 4209, the box's `clear_down`: items (40, 110, 85) -> (40, 40, 0); world (7443, 7443, 15) ->
    // (7443, 7443, 1).
    // Item 4218, the idle latch (`flags & 0x08`): units (3289, 3742, 3041) -> (3289, 3742, 3042).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2783, 2783, 43)
    // -> (2783, 2783, 7).
    // Item 4226, a bird walked on neither line: units (3289, 3742, 3042) -> (3289, 3103, 2611), guys (1012, 1222, 211) -> (1012, 1012, 1).
    // Item 4228, a path stack's `size` its high water: units (3289, 3103, 2611) -> (3289, 3103, 2604).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (33, 33, 3) -> (33, 33, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3289, 3103, 2604) -> (3289, 3112, 2189).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3289, 3112, 2189) -> (3289, 3112, 2188).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3289, 3112, 2188) -> (3289, 3112, 2186).
    // Item 4244, a mine's `mtn`: builds (2783, 2783, 7) -> (2783, 2783, 4).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (1012, 1012, 1) -> (1012, 1012, 0).
    // Item 4257, the garrison chain's order: units (3289, 3112, 2186) -> (3289, 3112, 2173); builds (2783, 2783, 4) -> (2783, 2783, 2).
    // Item 4266, a guard order's walker: units (3289, 3112, 2173) -> (3289, 3214, 2139).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4396, the captain mirror's retarget kept in the order: units (3289, 3289, 1) -> (3289, 3289, 0).
    // Item 4397, `Setup::reinit_game_units` (every start building's `z` off the whole start's ground): builds (2783, 2783, 2) -> (2783, 2783, 1).
    // Item 4412, a detector building's `flags & 0x40` (`Object::init`'s `DETECT`): builds (2783, 2783, 1) -> (2783, 2783, 0).
    // Item 4422, the swarm's form -1: groups (544, 544, 1) -> (544, 544, 0).
    // Item 4480, a `DETECT` building lights `seen3` over its disc: world (7443, 7443, 1) -> (7443, 7443, 0).
    (
        "run985b",
        16762,
        [
            (3289, 3289, 0),
            (2783, 2783, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (544, 544, 0),
            (1012, 1012, 0),
            (271, 271, 0),
            (33, 33, 0),
            (40, 40, 0),
            (120, 120, 0),
            (7443, 7443, 0),
        ],
    ),
    // Item 4205, the built start: units (3178, 3504, 2770) -> (3178, 3504, 2733); builds (2006,
    // 2006, 47) -> (2006, 2006, 32); world (7461, 7445, 4143) -> (7461, 7461, 11).
    // Item 4209, the box's `clear_down`: items (55, 110, 74) -> (55, 55, 0); world (7461, 7461, 11) ->
    // (7461, 7461, 0).
    // Item 4218, the idle latch (`flags & 0x08`): units (3178, 3504, 2733) -> (3178, 3504, 2735).
    // Item 4222, the building push's normalize and the queue's vacated slots: builds (2006, 2006, 32)
    // -> (2006, 2006, 4).
    // Item 4226, a bird walked on neither line: units (3178, 3504, 2735) -> (3178, 2989, 2426), guys (961, 1136, 179) -> (961, 961, 4).
    // Item 4228, a path stack's `size` its high water: units (3178, 2989, 2426) -> (3178, 2989, 2415).
    // Item 4229, the herd arm and the caravan's per-leader bit: cities (30, 30, 3) -> (30, 30, 0).
    // Item 4230, a trade order walked and a road stack's doubled size: units (3178, 2989, 2415) -> (3178, 2998, 2141).
    // Item 4234, a cast's three ranges walked: units (3178, 2998, 2141) -> (3178, 3004, 2150).
    // Item 4234, a caravan's `unit_masks & 0x200`: units (3178, 3004, 2150) -> (3178, 3004, 2149).
    // Item 4243, a grouped move's `GroupOrder` tail walked: units (3178, 3004, 2149) -> (3178, 3010, 2143).
    // Item 4251, `unit_masks` 0x4 (`in_danger`) emitted: units (3178, 3010, 2143) -> (3178, 3010, 2142).
    // Item 4244, a mine's `mtn`: builds (2006, 2006, 4) -> (2006, 2006, 2).
    // Item 4253, the scholar's seating `set_angle(0, _, 1)`: guys (961, 961, 4) -> (961, 961, 0).
    // Item 4257, the garrison chain's order: units (3178, 3010, 2142) -> (3178, 3010, 2130); builds (2006, 2006, 2) -> (2006, 2006, 0).
    // Item 4266, a guard order's walker: units (3178, 3010, 2130) -> (3178, 3169, 1151).
    // Item 4298, `hire_stamp`, `hire_who` and `tributes` on the line: leaders (271, 271, 2) -> (271, 271, 1).
    // Item 4324, `resources_controlled` counted off `rare`: leaders (271, 271, 1) -> (271, 271, 0).
    // Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3178, 3178, 1) -> (3178, 3178, 0).
    (
        "run991d",
        15256,
        [
            (3178, 3178, 0),
            (2006, 2006, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (532, 532, 0),
            (961, 961, 0),
            (271, 271, 0),
            (30, 30, 0),
            (55, 55, 0),
            (120, 120, 0),
            (7461, 7461, 0),
        ],
    ),
];

/// The leaves of the leaders line that part on a packet outside
/// [`LEADERS_HELD_OUT`], on any slot: `(run, the leaves)`, a packet with
/// none absent. Each is a finding (`docs/CHECKSUM.md` §23.4).
pub(super) const PACKET_LEAF_PARTINGS: &[(&str, &str)] = &[
    // Item 4891: `aggression` and `cities_built` agree on every chapter
    // packet but chapter 65's, walked from its lobby's built start
    // (`docs/CHECKSUM.md` §23.16; chapter 65 is a `SEATED_CHAPTERS` row).
    // Item 4894: `flags.leader_flags` agrees on the five built chapters' and
    // the gunpowder melee's packets, who 1's `0x10` (`Game::init_tribes`'
    // mark on a rolled seat) emitted.
    // Item 4509: `explored` agrees on ch95pkt once a seated squad member
    // lights its disc on a fog-cell crossing (`Unit::set_new_location`'s
    // `+0x174` arm, `docs/GOLDEN.md` §72).
    // Item 4465: `explored` agrees on run1164, run1166 and run1426b once a nuke's
    // launch relights its silo's fog (`update_local_seen_build` with `visible` 0xff).
    // Item 4902: run1164's and run1437's `encrypt.bucket[2]` and `[5]`
    // agree, who=1's Bombers queued at the Airbases priced with one free a
    // base (`LeaderData::get_support_count`'s American tail).
    // Item 4854: run1320b's `encrypt.bucket[2]` agrees, `1/2005`'s epoch at
    // Versailles' half price (`get_cost` `0x666a2b`).
    // Item 4857: run1359, run1359b and run1359c's `encrypt.bucket[0]` and
    // `[1]` agree, who=1's Angkor quarter off its Barracks, Stable and Auto
    // Plant queues (`get_cost:313`–`:319`).
    // Item 4885: `aggression` and `cities_built` agree on every melee
    // packet, walked from its lobby's built start (as on the words' at item
    // 4205, `docs/CHECKSUM.md` §23.7).
    // Item 4907: run1469's and run1469b's `gather_stamp` agree, who=2's
    // `resource` cheat on 602 raising no `0x2000000` (566 both sides).
    // Item 4159's residue: `active` and `num_units` agree on run1484, and
    // `num_units` on run1487 and run1496: the scripted Transport Freighter
    // is in neither count (`num_units[272]` ours 1 theirs 0, each computer).
    // Item 4897: run842's and run842b's leaders lines are whole, chapter 65
    // walked from its lobby's built start.
    // Item 4397: `oil_patches.elements` agrees on every pair packet (the
    // start's walk leaves the oil to `compute_all_territory`), and run854's
    // leaders line is whole (with 4388's `diplos` and 4400's bits).
];

/// **Probe**: walks one word (`RON_PACKET_START`, `_LONG`, `_TRACE`) to a
/// packet's frame (`RON_PACKET_RUN`) and prints the twelve outcomes on the
/// frame before, the frame and the frame after.
#[test]
#[ignore = "a probe: RON_PACKET_RUN, RON_PACKET_START, RON_PACKET_LONG, RON_PACKET_TRACE"]
fn probe_one_packet() {
    let run = std::env::var("RON_PACKET_RUN").expect("RON_PACKET_RUN");
    let start = std::env::var("RON_PACKET_START").expect("RON_PACKET_START");
    let long = std::env::var("RON_PACKET_LONG").expect("RON_PACKET_LONG");
    let tr = std::env::var("RON_PACKET_TRACE").expect("RON_PACKET_TRACE");
    let (frame, theirs) = packet_stream(&run).expect("the packet's stream");
    let pieces = Pieces::read().expect("the install");
    let t0 = std::time::Instant::now();
    let (mut built, _) = stand_up_from(&start, (&long, &tr)).expect("the captures");
    eprintln!(
        "stood up at frame {} in {:?}",
        built.sim.frame,
        t0.elapsed()
    );
    let t1 = std::time::Instant::now();
    while built.sim.frame < frame - 1 {
        built.tick();
    }
    eprintln!("ticked to {} in {:?}", built.sim.frame, t1.elapsed());
    for _ in 0..3 {
        let o = compare(&our_lines(&built.sim, &pieces), &theirs);
        let agree = o.iter().filter(|x| x.agrees()).count();
        let counted = o.iter().filter(|x| x.counted()).count();
        eprintln!("frame {}: {agree} of {counted} counted", built.sim.frame);
        for (n, x) in STATE_LINES.iter().zip(&o) {
            eprintln!(
                "  {n:8} theirs {:5} ours {:5} parted {:5} first {}",
                x.theirs,
                x.ours,
                x.parted,
                x.first
                    .as_ref()
                    .map_or_else(|| "-".into(), ToString::to_string)
            );
        }
        built.tick();
    }
}

/// **Probe** (item 4205): one word's packet walked from the dump-seated
/// start and from the lobby's built start, the twelve lines on the packet's
/// frame from each, and the built walk's draws against the long trace to
/// that frame. `RON_PACKET_WORD=1` walks the built start on to the trace's
/// end for its word.
#[test]
#[ignore = "a probe: RON_PACKET_RUN, RON_PACKET_START, RON_PACKET_LONG, RON_PACKET_TRACE"]
fn probe_built_packet() {
    let run = std::env::var("RON_PACKET_RUN").expect("RON_PACKET_RUN");
    let start = std::env::var("RON_PACKET_START").expect("RON_PACKET_START");
    let long = std::env::var("RON_PACKET_LONG").expect("RON_PACKET_LONG");
    let trl = std::env::var("RON_PACKET_TRACE").expect("RON_PACKET_TRACE");
    let (frame, theirs) = packet_stream(&run).expect("the packet's stream");
    let pieces = Pieces::read().expect("the install");
    let show = |side: &str, o: &[LineOutcome]| {
        let agree = o.iter().filter(|x| x.agrees()).count();
        let counted = o.iter().filter(|x| x.counted()).count();
        eprintln!(
            "{side} frame {frame}: {agree} of {counted} counted; pin {:?}",
            pin_of(o)
        );
        for (n, x) in STATE_LINES.iter().zip(o) {
            eprintln!(
                "  {n:8} theirs {:5} ours {:5} parted {:5} first {}",
                x.theirs,
                x.ours,
                x.parted,
                x.first
                    .as_ref()
                    .map_or_else(|| "-".into(), ToString::to_string)
            );
        }
    };
    let held: std::collections::BTreeSet<&str> = LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
    let (mut seated, _) = stand_up_from(&start, (&long, &trl)).expect("the captures");
    while seated.sim.frame < frame {
        seated.tick();
    }
    let s = compare(&our_lines(&seated.sim, &pieces), &theirs);
    let empty = StreamRows::new();
    let sl = leader_leaf_rows(&seated.sim, theirs.get("leaders").unwrap_or(&empty));
    show("seated", &s);
    drop(seated);
    let (mut built, tr) = crate::diff::third::stand_up_built((&long, &trl)).expect("the captures");
    let mut parts = None;
    while built.sim.frame < frame {
        built.tick();
        if parts.is_none()
            && let Some((f, ours)) = built.frame_sites.last()
            && ours.len() != tr.labels(*f).len()
        {
            parts = Some(*f);
        }
    }
    eprintln!("built: draws to frame {frame} first part (count) at {parts:?}");
    let b = compare(&our_lines(&built.sim, &pieces), &theirs);
    let bl = leader_leaf_rows(&built.sim, theirs.get("leaders").unwrap_or(&empty));
    show("built", &b);
    for (side, leaves) in [("seated", &sl), ("built", &bl)] {
        let w = Walked {
            run: "probe",
            frame,
            lines: vec![],
            leaves: leaves.clone(),
            names: None,
        };
        eprintln!(
            "{side} leaves parting outside the list: {}",
            extra_leaves(&w, &held)
        );
    }
    for (slot, field, leaf, ours, t, _) in &bl {
        if ["cities_built", "aggression", "diplos"].contains(&leaf.as_str()) {
            eprintln!(
                "  built slot {slot} {field} {leaf}: ours {} theirs {}",
                ours.as_deref().map_or("-".into(), leaf_text),
                leaf_text(t)
            );
        }
    }
    if std::env::var_os("RON_PACKET_WORD").is_some() {
        drop(built);
        let (fresh, _) = crate::diff::third::stand_up_built((&long, &trl)).expect("the captures");
        let w = crate::diff::third::walk_word(fresh, &tr, &long);
        eprintln!(
            "built word: count {} sequence {} of {}; {}",
            w.count, w.sequence, w.last, w.row
        );
    }
}

/// **Probe** (item 4205): one word's two frame zeros, the dump-seated and
/// the lobby-built, compared whole (`start_walk::whole_diff`, take by
/// take), and the seated start's corrections by frame. `RON_PACKET_TAKE`
/// filters the takes printed by a substring. `RON_PACKET_FOG` prints each
/// `seen2` cell the two starts differ on, and both sides' buildings and
/// units by fog cell (item 4210); `RON_PACKET_FOGALL` every cell.
#[test]
#[ignore = "a probe: RON_PACKET_START, RON_PACKET_LONG, RON_PACKET_TRACE"]
fn probe_built_start_whole() {
    let start = std::env::var("RON_PACKET_START").expect("RON_PACKET_START");
    let long = std::env::var("RON_PACKET_LONG").expect("RON_PACKET_LONG");
    let trl = std::env::var("RON_PACKET_TRACE").expect("RON_PACKET_TRACE");
    let only = std::env::var("RON_PACKET_TAKE").unwrap_or_default();
    let (seated, _) = stand_up_from(&start, (&long, &trl)).expect("the captures");
    let (built, _) = crate::diff::third::stand_up_built((&long, &trl)).expect("the captures");
    eprintln!(
        "seated corrections: seeds at {:?}; clocks at {:?}",
        seated
            .frame_seeds
            .iter()
            .map(|s| s.0)
            .take(20)
            .collect::<Vec<_>>(),
        seated
            .frame_guys
            .iter()
            .map(|g| (g.0, g.1.len()))
            .take(20)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "rng: seated {:#010x} built {:#010x}",
        seated.sim.rng.seed, built.sim.rng.seed
    );
    if let Ok(prefix) = std::env::var("RON_PACKET_LEAVES") {
        use crate::diff::start_walk::{debug_leaves, keyed};
        let a = keyed(&built.sim, debug_leaves(&format!("{:#?}", built.sim)));
        let b = keyed(&seated.sim, debug_leaves(&format!("{:#?}", seated.sim)));
        let bm: std::collections::HashMap<&str, &str> =
            b.iter().map(|(p, v)| (p.as_str(), v.as_str())).collect();
        for (p, v) in &a {
            if p.starts_with(prefix.as_str()) && bm.get(p.as_str()) != Some(&v.as_str()) {
                eprintln!("LEAF {p}: built {v} seated {:?}", bm.get(p.as_str()));
            }
        }
    }
    if std::env::var_os("RON_PACKET_FOG").is_some() {
        let w = built.sim.world.width() * 2;
        for fy in 0..w {
            for fx in 0..w {
                let (a, b) = (
                    built.sim.world.seen2(fx, fy),
                    seated.sim.world.seen2(fx, fy),
                );
                if a != b {
                    eprintln!("FOG ({fx},{fy}) built {a:?} seated {b:?}");
                }
                if std::env::var_os("RON_PACKET_FOGALL").is_some() {
                    eprintln!("CELL {fx} {fy} {} {}", a.unwrap_or(0), b.unwrap_or(0));
                }
            }
        }
        for (side, s) in [("built", &built.sim), ("seated", &seated.sim)] {
            for (i, b) in s.buildings.iter().enumerate() {
                eprintln!(
                    "BLD {side} {i} {}/{} ty {:?} {:?} fog ({},{}) mylos {} city {}",
                    b.owner,
                    b.index,
                    b.ty,
                    b.ty.map(|t| s.tables.build_types[t].ident),
                    sim::vision::fog_of(b.pos.x),
                    sim::vision::fog_of(b.pos.y),
                    b.mylos,
                    s.building_is_city(i)
                );
            }
            for (i, u) in s.units.iter().enumerate() {
                eprintln!(
                    "UNIT {side} {}/{} ty {:?} TI {:#x} {:?} fog ({},{}) los {}",
                    u.owner,
                    u.index,
                    u.ty,
                    u.type_index,
                    u.kind.domain,
                    sim::vision::fog_of(u.pos.x),
                    sim::vision::fog_of(u.pos.y),
                    s.unit_los(i)
                );
            }
        }
    }
    let d = crate::diff::start_walk::whole_diff(&built.sim, &seated.sim);
    for (take, (n, first, o, t)) in &d {
        if take.contains(only.as_str()) {
            let cut = |s: &Option<String>| {
                s.as_deref()
                    .map_or("-".to_string(), |s| s.chars().take(60).collect())
            };
            eprintln!(
                "TAKE {take}: {n}; first {first}: built {} seated {}",
                cut(o),
                cut(t)
            );
        }
    }
}

/// **Probe** (item 4208): the built and the dump-seated starts ticked to
/// frame 3, every gaia figure's guy 0 clock printed where the two differ.
#[test]
#[ignore = "a probe: RON_PACKET_START, RON_PACKET_LONG, RON_PACKET_TRACE"]
fn probe_built_clocks() {
    let start = std::env::var("RON_PACKET_START").expect("RON_PACKET_START");
    let long = std::env::var("RON_PACKET_LONG").expect("RON_PACKET_LONG");
    let trl = std::env::var("RON_PACKET_TRACE").expect("RON_PACKET_TRACE");
    let (mut seated, _) = stand_up_from(&start, (&long, &trl)).expect("the captures");
    let (mut built, _) = crate::diff::third::stand_up_built((&long, &trl)).expect("the captures");
    let row = |s: &sim::Sim, owner: u8, index: i16| {
        s.units
            .iter()
            .find(|u| u.owner == owner && u.index == index)
            .map(|u| {
                let g = &u.guys[0];
                format!(
                    "ty {} anim {} cur {} end {} last {} piece {}",
                    u.type_index, g.anim, g.cur_time, g.end_time, g.last_time, g.gpiece
                )
            })
    };
    for f in 0..=3 {
        let mut keys: Vec<(u8, i16)> = built
            .sim
            .units
            .iter()
            .chain(seated.sim.units.iter())
            .filter(|u| u.owner >= 8)
            .map(|u| (u.owner, u.index))
            .collect();
        keys.sort();
        keys.dedup();
        for (o, i) in keys {
            let (b, s) = (row(&built.sim, o, i), row(&seated.sim, o, i));
            let strip = |r: &Option<String>| {
                r.as_ref()
                    .map(|r| r.split(" piece").next().unwrap_or("").to_string())
            };
            if strip(&b) != strip(&s) || std::env::var_os("RON_PACKET_ALL").is_some() {
                eprintln!("CLOCK f{f} {o}/{i}: built {b:?}\n                seated {s:?}");
            }
        }
        built.tick();
        seated.tick();
    }
}

/// run1575's packet at 1090, pinned as found (item 4159, step VII-b2):
/// each line's (the stream's ranges, ours, ranges parted), our walk the
/// take's ([`run1575_take_packet`]). One line agrees, the cities' (12
/// ranges). Item 4218, the idle latch (`flags & 0x08`): units (3907, 4015,
/// 3084) -> (3907, 4015, 3077). Item 4159's step VII-c, `action_treaty` and
/// the computed accept: leaders (407, 407, 8) -> (407, 407, 7), the deal
/// records' `treaty` (2 on both seats' records, ours −1 before) agreeing.
/// Item 4222, a queue's vacated slots and the tech arm's unqueue after
/// `gain_tech`: builds (1709, 1709, 35) -> (1709, 1709, 27).
/// Step VII-d, the alliance found short: leaders (407, 407, 7) -> (407, 407,
/// 6), the human's `dip.agree` of the French (theirs 0, ours 1 before)
/// agreeing, and `counteroffer` (the French 1) on the line, agreeing.
/// Item 4226, a bird (slot 9) walked on neither line: units (3907, 4015,
/// 3077) -> (3907, 3895, 2971), guys (1289, 1331, 166) -> (1289, 1289, 124).
/// Item 4228, a path stack's `size` its high water: units (3907, 3895, 2971)
/// -> (3907, 3895, 2964).
// Item 4229, the herd arm: goods (405, 405, 1) -> (405, 405, 2), a named regression
// (the units line already parts on 2,964 of 3,907 ranges).
// Item 4244, a mine's `mtn`: builds (1709, 1709, 27) -> (1709, 1709, 26).
// Item 4266, a guard order's walker: units (3907, 3895, 2964) -> (3907, 3907, 408),
// both sides' ranges one count.
/// Item 4348, gaia's angles from the start dump: units (3907, 3907, 408) -> (3907, 3907, 286), guys (1289, 1289, 124) -> (1289, 1289, 2).
/// Item 4400, the `leader_flags` bits: leaders (407, 407, 6) -> (407, 407, 3).
// Item 4415, the oil-well stand's cur_time: units (3907, 3907, 286) -> (3907, 3907, 284), guys (1289, 1289, 2) -> (1289, 1289, 0).
// Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3907, 3907, 284) -> (3907, 3907, 283).
const TAKE_PINNED: Pinned = (
    "run1575",
    1090,
    [
        (3907, 3907, 283),
        (1709, 1709, 23),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
        // Item 4422, the swarm's form -1: groups (556, 556, 2) -> (556, 556, 0).
        (556, 556, 0),
        (1289, 1289, 0),
        (407, 407, 3),
        (12, 12, 0),
        (25, 25, 0),
        (405, 405, 2),
        (8981, 7447, 5432),
    ],
);

/// The leaves of run1575's leaders line that part outside
/// [`LEADERS_HELD_OUT`] at 1090, as found: `cities_built` (theirs 1, 1, 2
/// on the three seats, ours 0, 0, 1); `diplos` (slots 3..7 read 1 there, `Leader::init`'s peace at style 0 on
/// every slot, which the take's re-read lobby writes on 0..2 only);
/// `flags.leader_flags` (high bits on every seat). Until step VII-c
/// `dip.treaty` parted too (the alliance asked on 1041, ours −1 with no
/// `action_treaty`); until step VII-d `dip.agree` (the human's record of the
/// French: theirs 0, ours 1 — the French answer to the alliance committed
/// on 1051 is found short and withdraws both agreements, which ours now
/// computes).
const TAKE_LEAF_PARTINGS: &str = "cities_built diplos";

/// **The unprinted leaves the take's packet releases** (item 4159, step
/// VII-c; `docs/DECISIONS.md` entry 131 §1): each written on 906 (the
/// ring) or 966 (the drain and the gift) and by nothing after in our walk,
/// which holds the game unstaged to the packet since the French accept of
/// 1027 is computed (entry 132 §1); the accept's exchange gives no goods.
/// `(leaf, run, slot)`, each off its seated image on the packet, ours equal
/// ([`hold_witnesses`]). Held off the line at VII-b2 (the driver's ruling)
/// while 1090 followed a staged decision.
pub(super) const TAKE_RELEASED: &[(&str, &str, i16)] = &[
    // The French ring: the cursor 1, the request 1, due 966.
    ("incoming", "run1575", 1),
    ("incoming_taunt", "run1575", 1),
    ("incoming_taunt_frame", "run1575", 1),
    // The French gave 3,290 food, the human received 1,909.
    ("tribute_sent", "run1575", 1),
    ("tribute_received", "run1575", 0),
];

/// **run1575's packet at 1090, held by the take** (item 4159, step
/// VII-b2): the take's walk (`diff::diplomacy_take`: run1482's start at
/// style 0, the script, the human's window commands off the record, the
/// chat minted) ticked to the packet's frame, its twelve lines against the
/// instrument's stream. Off the scoreboard ([`TAKES_HELD`]). Since step
/// VII-c no decision on the way is staged, and the five unprinted leaves
/// of the taunt's answer are released here ([`TAKE_RELEASED`]).
#[test]
fn run1575_take_packet() {
    use crate::diff::diplomacy_take as take;
    let (run, frame, name, length) = TAKES_HELD[0];
    let (Some(diplomacy), Some(taunts)) = (
        take::take_diplomacy(take::RUN1575.0),
        take::script_taunts("diplomacy4206.cmd"),
    ) else {
        eprintln!("skipping: no {} or install", take::RUN1575.0);
        return;
    };
    let Some(walked) = walk_packets_with(name, length, &[(run, frame)], &mut |frames, probe| {
        let script = take::coverage_script("diplomacy4206.cmd");
        let (_, mut built) = take::stand_up_sea_style_zero(take::RUN1575, script)?;
        for &f in frames {
            while built.sim.frame < f {
                take::stage_frame(&mut built, 3, &[], &diplomacy, &taunts);
                built.tick();
            }
            probe(f, &built);
        }
        Some(())
    }) else {
        return;
    };
    let w = &walked[0];
    let held: std::collections::BTreeSet<&str> = LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
    for (n, l) in STATE_LINES.iter().zip(&w.lines) {
        if let Some(f) = &l.first {
            eprintln!("  {n}: {} of {} ranges part; first {f}", l.parted, l.theirs);
        }
    }
    for (slot, field, leaf, ours, t, _) in &w.leaves {
        if ours.as_ref() != Some(t) {
            eprintln!(
                "LEAF\t{slot}\t{}\t{}\t{}",
                leader_held_name(field, leaf, ours.is_none()),
                leaf_text(t),
                ours.as_deref().map_or("-".into(), leaf_text)
            );
        }
    }
    eprintln!("PIN\t(\"{}\", {}, {:?}),", w.run, w.frame, pin_of(&w.lines));
    eprintln!("EXTRA\t{}", extra_leaves(w, &held));
    assert_eq!(
        (TAKE_PINNED.0, TAKE_PINNED.1, TAKE_PINNED.2),
        (w.run, w.frame, pin_of(&w.lines)),
        "run1575: each line's (the stream's ranges, ours, ranges parted)"
    );
    assert_eq!(
        extra_leaves(w, &held),
        TAKE_LEAF_PARTINGS,
        "run1575: the leaders line's leaves parting outside LEADERS_HELD_OUT"
    );
    hold_witnesses(w, &held, TAKE_RELEASED);
}

/// run1629's packet at 1190, pinned as found (item 4298): each line's (the
/// stream's ranges, ours, ranges parted), our walk the take's
/// ([`run1629_take_packet`]). The leaders line parts on 6 of 407 ranges,
/// run1575's take packet's count, none of them a hire or a tribute.
/// Item 4348, gaia's angles from the start dump: units (3911, 3911, 401) -> (3911, 3911, 279), guys (1289, 1289, 123) -> (1289, 1289, 1).
/// Item 4400, the `leader_flags` bits: leaders (407, 407, 6) -> (407, 407, 3).
// Item 4415, the oil-well stand's cur_time: units (3911, 3911, 279) -> (3911, 3911, 278), guys (1289, 1289, 1) -> (1289, 1289, 0).
// Item 4443, the units line folds `cavarch_o` -2 (`cavarch_fight`'s `0xfffe`): units (3911, 3911, 278) -> (3911, 3911, 277).
const TAKE1629_PINNED: Pinned = (
    "run1629",
    1190,
    [
        (3911, 3911, 277),
        (2015, 2015, 23),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
        // Item 4422, the swarm's form -1: groups (556, 556, 2) -> (556, 556, 0).
        (556, 556, 0),
        (1289, 1289, 0),
        (407, 407, 3),
        (12, 12, 0),
        (25, 25, 0),
        (405, 405, 2),
        (8967, 7433, 5393),
    ],
);

/// The leaves of run1629's leaders line that part outside
/// [`LEADERS_HELD_OUT`] at 1190, as found: run1575's take packet's three
/// ([`TAKE_LEAF_PARTINGS`]) — `cities_built` (theirs 1, 1, 2, ours 0, 0,
/// 1), `diplos` on slots 3..7, `flags.leader_flags`' high bits.
const TAKE1629_LEAF_PARTINGS: &str = "cities_built diplos";

/// **The leaves the attack deal's packet releases** (item 4298;
/// `docs/DECISIONS.md` entry 131 §1): each written on 1186 by the French
/// accept our walk computes (the hire, and the human's attack price left in
/// `tributes`), off its seated image on the packet, ours equal
/// ([`hold_witnesses`]).
pub(super) const TAKE1629_RELEASED: &[(&str, &str, i16)] = &[
    // The human: `hire_stamp[2]` 1186, `hire_who[2]` 1 (the French),
    // `tributes[2]` 640.
    ("hire_stamp", "run1629", 0),
    ("hire_who", "run1629", 0),
    ("tributes", "run1629", 0),
    // The French: `hire_stamp[2]` 1186, `hire_who[2]` 0 (the human).
    ("hire_stamp", "run1629", 1),
    ("hire_who", "run1629", 1),
];

/// **run1629's packet at 1190, held by the attack deal's take** (item
/// 4298): the take's walk (`diff::diplomacy_take`: run1482's start at style
/// 0, `attack4298.cmd`, the human's window commands off the record, each
/// tribute's amount from the script) ticked to the packet's frame, its
/// twelve lines against the instrument's stream. Off the scoreboard
/// ([`TAKES_HELD`]). No decision on the way is staged: the French accept of
/// 1186 is their offers arm's, the attack terms computed.
#[test]
fn run1629_take_packet() {
    use crate::diff::diplomacy_take as take;
    let (run, frame, name, length) = TAKES_HELD[1];
    let (Some(diplomacy), Some(taunts)) = (
        take::run1629_diplomacy(),
        take::script_taunts("attack4298.cmd"),
    ) else {
        eprintln!("skipping: no {} or install", take::RUN1629.0);
        return;
    };
    let Some(walked) = walk_packets_with(name, length, &[(run, frame)], &mut |frames, probe| {
        let script = take::coverage_script("attack4298.cmd");
        let (_, mut built) = take::stand_up_sea_style_zero(take::RUN1629, script)?;
        for &f in frames {
            while built.sim.frame < f {
                take::stage_frame(&mut built, 3, &[], &diplomacy, &taunts);
                built.tick();
            }
            probe(f, &built);
        }
        Some(())
    }) else {
        return;
    };
    let w = &walked[0];
    let held: std::collections::BTreeSet<&str> = LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
    for (n, l) in STATE_LINES.iter().zip(&w.lines) {
        if let Some(f) = &l.first {
            eprintln!("  {n}: {} of {} ranges part; first {f}", l.parted, l.theirs);
        }
    }
    for (slot, field, leaf, ours, t, _) in &w.leaves {
        if ours.as_ref() != Some(t) {
            eprintln!(
                "LEAF\t{slot}\t{}\t{}\t{}",
                leader_held_name(field, leaf, ours.is_none()),
                leaf_text(t),
                ours.as_deref().map_or("-".into(), leaf_text)
            );
        }
    }
    eprintln!("PIN\t(\"{}\", {}, {:?}),", w.run, w.frame, pin_of(&w.lines));
    eprintln!("EXTRA\t{}", extra_leaves(w, &held));
    assert_eq!(
        (TAKE1629_PINNED.0, TAKE1629_PINNED.1, TAKE1629_PINNED.2),
        (w.run, w.frame, pin_of(&w.lines)),
        "run1629: each line's (the stream's ranges, ours, ranges parted)"
    );
    assert_eq!(
        extra_leaves(w, &held),
        TAKE1629_LEAF_PARTINGS,
        "run1629: the leaders line's leaves parting outside LEADERS_HELD_OUT"
    );
    hold_witnesses(w, &held, TAKE1629_RELEASED);
}

/// run1645's packet at 1000, pinned as found (item 4313): each line's (the
/// stream's ranges, ours, ranges parted), our walk the reseated take's
/// ([`run1645_take_packet`]). Walked from the capture's lobby built, with
/// no start dump and no correction: the units, builds, groups, guys and
/// world lines part on 1, 4, 2, 1 and 1 ranges, and the leaders line on 6
/// of 403, each leader's long range, on the three leaves of
/// [`TAKE1645_LEAF_PARTINGS`]. Item 4388: leaders 6 → 3, `ally_mask` and
/// the unseated slots' `diplos` agreeing.
/// Item 4400, the `leader_flags` bits: leaders (403, 403, 3) -> (403, 403, 0).
/// the unseated slots' `diplos` agreeing. Item 4397: builds 1 → 0, the
/// start's buildings' `z` resampled (`Setup::reinit_game_units`).
// Item 4415, the oil-well stand's cur_time: units (3750, 3750, 1) -> (3750, 3750, 0), guys (1261, 1261, 1) -> (1261, 1261, 0).
const TAKE1645_PINNED: Pinned = (
    "run1645",
    1000,
    [
        (3750, 3750, 0),
        (2024, 2024, 0),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
        // Item 4422, the swarm's form -1: groups (556, 556, 2) -> (556, 556, 0).
        (556, 556, 0),
        (1261, 1261, 0),
        (403, 403, 0),
        (9, 9, 0),
        (30, 30, 0),
        (405, 405, 0),
        // Item 4441, `mask_me` walks a footprint column by column: world (8981, 8981, 1) -> (8981, 8981, 0).
        (8981, 8981, 0),
    ],
);

/// The leaves of run1645's leaders line that part outside
/// [`LEADERS_HELD_OUT`] at 1000, as found: `flags.leader_flags`' high
/// bits, as on the two take packets before (`diplos` on slots 3..7 too
/// until item 4392 kept `Leader::init`'s row whole: 6 → 4 ranges parted)
/// ([`TAKE_LEAF_PARTINGS`]), and **`ally_mask`**, the French theirs 3 ours 1:
/// the alliance of 903 still stands at the packet, and the two bits
/// `Leader::set_diplo@006ec6a0` and `Leader::plan_strategy@006b9620:205`
/// give an allied leader under `ALLY_LOS` or `reveal_map` are not carried
/// (item 4313's journal, parked 4313a). `cities_built`, which parts on both
/// take packets before, agrees here. **Item 4388** carried both: the
/// French `ally_mask` 3|1 agrees (`set_diplo`'s bits), and `diplos` on the
/// unseated slots (`Leader::init`'s row, `get_player`'s record 0).
const TAKE1645_LEAF_PARTINGS: &str = "";

/// **The leaf the reseated taunt's packet releases** (item 4313;
/// `docs/DECISIONS.md` entry 131 §1): `incoming_taunt_who`, written on 906
/// by the French `Leader::receive_taunt` from the human seated at who 1
/// (`--human-who 1`), off its seated image (0) on the packet, ours equal
/// ([`hold_witnesses`]).
pub(super) const TAKE1645_RELEASED: &[(&str, &str, i16)] = &[
    // The French (who 0): the ring's first cell holds the sender, 1.
    ("incoming_taunt_who", "run1645", 0),
];

/// **run1645's packet at 1000, held by the reseated taunt's take** (item
/// 4313): the take's walk (`diff::diplomacy_take::stand_up_reseated`: the
/// capture's own lobby built, the human at who 1, `taunt4313.cmd` staged
/// from the console's seat, the chat minted from it) ticked to the
/// packet's frame, its twelve lines against the instrument's stream. Off
/// the scoreboard ([`TAKES_HELD`]). Nothing is staged off the record: the
/// take has no window command, and the French answer of 966 is their
/// drain's.
#[test]
fn run1645_take_packet() {
    use crate::diff::diplomacy_take as take;
    let (run, frame, name, length) = TAKES_HELD[2];
    let Some(taunts) = take::script_taunts_from("taunt4313.cmd", take::RESEATED_HUMAN) else {
        eprintln!("skipping: no install");
        return;
    };
    let Some(walked) = walk_packets_with(name, length, &[(run, frame)], &mut |frames, probe| {
        let script = take::coverage_script("taunt4313.cmd");
        let (_, mut built) = take::stand_up_reseated(take::RUN1645, script)?;
        for &f in frames {
            while built.sim.frame < f {
                take::stage_frame(&mut built, 3, &[], &[], &taunts);
                built.tick();
            }
            probe(f, &built);
        }
        Some(())
    }) else {
        return;
    };
    let w = &walked[0];
    let held: std::collections::BTreeSet<&str> = LEADERS_HELD_OUT.iter().map(|(n, _)| *n).collect();
    for (n, l) in STATE_LINES.iter().zip(&w.lines) {
        if let Some(f) = &l.first {
            eprintln!("  {n}: {} of {} ranges part; first {f}", l.parted, l.theirs);
        }
    }
    for (slot, field, leaf, ours, t, _) in &w.leaves {
        if ours.as_ref() != Some(t) {
            eprintln!(
                "LEAF\t{slot}\t{}\t{}\t{}",
                leader_held_name(field, leaf, ours.is_none()),
                leaf_text(t),
                ours.as_deref().map_or("-".into(), leaf_text)
            );
        }
    }
    eprintln!("PIN\t(\"{}\", {}, {:?}),", w.run, w.frame, pin_of(&w.lines));
    eprintln!("EXTRA\t{}", extra_leaves(w, &held));
    assert_eq!(
        (TAKE1645_PINNED.0, TAKE1645_PINNED.1, TAKE1645_PINNED.2),
        (w.run, w.frame, pin_of(&w.lines)),
        "run1645: each line's (the stream's ranges, ours, ranges parted)"
    );
    assert_eq!(
        extra_leaves(w, &held),
        TAKE1645_LEAF_PARTINGS,
        "run1645: the leaders line's leaves parting outside LEADERS_HELD_OUT"
    );
    hold_witnesses(w, &held, TAKE1645_RELEASED);
}
