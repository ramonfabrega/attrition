//! **Peace, war and alliance played back on both sides** (item 5336,
//! `docs/CLIENT_INPUT.md` §56, `docs/PLAY.md` P26, §50.4's step 3): the
//! orders the window's diplomacy screen mints ([`crate::script::negotiated`],
//! a peace asked and a food tribute, slot 0 to slot 1 on frame 5) minted
//! into the harness lobby's file, round-tripped, played by the original on
//! the click-free lane, and each order's effect read on both sides: the two
//! seats' `DIPLOMACY` records toward each other, whole, and their buckets.

use super::minted::{built_start, minted, tick_to, walk_minted};
use super::testkit::trace;
use crate::recgame::Order;
use crate::script::{NEGOTIATE_FRAME, negotiated};

/// One frame of the negotiation's effect: for each of the two seats, its
/// six buckets and its `DIPLOMACY` record toward the other, every word the
/// level-9 record prints (`agree`, `any_offer`, `treaty`, `offers[6]`,
/// `attacks[8]`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Effect {
    frame: i64,
    seats: [Seat; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Seat {
    bucket: [i64; 6],
    agree: i64,
    any_offer: i64,
    treaty: i64,
    offers: [i64; 6],
    attacks: [i64; 8],
}

/// Ours: the built start walked under `orders`' file, the two seats on
/// each frame of `at`.
fn effects_ours(orders: &[Order], at: &[i64]) -> Vec<Effect> {
    let (_, mut built, _) = built_start().unwrap();
    let mut stream = crate::input::Stream::pump(&minted(orders).unwrap());
    let mut out = Vec::new();
    for &n in at {
        tick_to(&mut built, Some(&mut stream), n);
        let sim = &built.sim;
        let seat = |me: usize, other: usize| {
            let d = &sim.leaders.tribute[me].dip[other];
            Seat {
                bucket: sim.economy.ledgers[me].bucket.map(i64::from),
                agree: d.agree.into(),
                any_offer: d.any_offer.into(),
                treaty: d.treaty.into(),
                offers: d.offers.map(i64::from),
                attacks: d.attacks.map(i64::from),
            }
        };
        out.push(Effect {
            frame: n,
            seats: [seat(0, 1), seat(1, 0)],
        });
    }
    out
}

/// The frames the effects are read on: the package's frame, the two after
/// it (the orders are consumed by the tick that reaches 6), and the last
/// frame of the take's record window.
const READ_AT: [i64; 4] = [5, 6, 7, 60];

/// The original's: the take's `LEADERS=9` records, each seat's six
/// `bucket` lines and its `DIPLOMACY` block toward the other (the blocks
/// print in slot order, so seat 0's toward 1 is its second and seat 1's
/// toward 0 its first), on each frame of `at`. `None` when the take is not
/// filed; a frame of `at` the take does not print panics.
fn effects_theirs(take: &str, at: &[i64]) -> Option<Vec<Effect>> {
    let path = crate::testenv::dump(take)?;
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let blocks: Vec<i64> = ix.frames().iter().map(|f| f.number).collect();
    let mut out = Vec::new();
    for &n in at {
        let k = blocks
            .iter()
            .position(|&b| b == n)
            .unwrap_or_else(|| panic!("{take}: no block {n}"));
        let raw = ix.read_frame(k).unwrap();
        let log = crate::gamelog::Log::parse(&raw);
        let seat = |me: i64, other: usize| -> Seat {
            let block = log
                .leader_block(n, me)
                .unwrap_or_else(|| panic!("{take}: no who {me} on {n}"));
            let ints = |b: &crate::gamelog::Block<'_>, k: &str| -> Vec<i64> {
                b.all(k).iter().map(|v| v.trim().parse().unwrap()).collect()
            };
            let dip = block
                .kids("DIPLOMACY")
                .nth(other)
                .unwrap_or_else(|| panic!("{take}: no DIPLOMACY {other} for {me} on {n}"));
            let one = |k: &str| ints(&dip, k)[0];
            Seat {
                bucket: ints(&block, "bucket").try_into().unwrap(),
                agree: one("agree"),
                any_offer: one("any_offer"),
                treaty: one("treaty"),
                offers: ints(&dip, "offers[scan]").try_into().unwrap(),
                attacks: ints(&dip, "attacks[scan]").try_into().unwrap(),
            }
        };
        out.push(Effect {
            frame: n,
            seats: [seat(0, 1), seat(1, 0)],
        });
    }
    Some(out)
}

/// **The negotiated script's effects on our walk** (item 5336), pinned
/// before the original's playback was read. Both orders are consumed by
/// the tick that reaches 6: `treaty` 1 written into both records
/// (`Leader::action_treaty@006d1570`), and the 200 food put on the table,
/// `offers[food]` +200 on slot 0's record and −200 on slot 1's
/// (`Leader::action_offer@006d1780`); the buckets do not move, since a
/// tribute is paid only when both sides commit. Slot 1, a computer, never
/// answers: its `Leader::diplomacy` pass skips a partner whose `treaties`
/// bit 1 is clear, and this lobby sets none (our walk to 7,000 frames moves
/// no diplomacy word after 6). Seen red first: pinned empty.
fn negotiated_effects() -> Vec<Effect> {
    let none = [0; 8];
    let seat = |bucket, treaty, food| Seat {
        bucket,
        agree: 0,
        any_offer: 0,
        treaty,
        offers: [food, 0, 0, 0, 0, 0],
        attacks: none,
    };
    let at = |frame, b0, b1, treaty, food| Effect {
        frame,
        seats: [seat(b0, treaty, food), seat(b1, treaty, -food)],
    };
    vec![
        at(5, [200, 200, 100, 0, 0, 0], [2, 28, 50, 0, 0, 0], -1, 0),
        at(6, [200, 200, 100, 0, 0, 0], [2, 28, 50, 0, 0, 0], 1, 200),
        at(7, [200, 200, 100, 0, 0, 0], [2, 28, 50, 0, 0, 0], 1, 200),
        at(60, [204, 203, 101, 0, 0, 0], [5, 29, 50, 0, 0, 0], 1, 200),
    ]
}

/// The negotiated file's gzip length (item 5336). Seen red first: pinned
/// 0, it printed 59,234.
const NEGOTIATED_RCX_BYTES: usize = 59_234;

/// **The negotiated script, minted** (item 5336): the harness lobby's
/// frame-0 leader options, the window's one package on
/// [`NEGOTIATE_FRAME`], and the closing package; it round-trips through
/// the file byte for byte and each package's orders decode as the script's.
/// With `RON_RCX_OUT=<file>` it writes the `.rcx` the playback takes open.
#[test]
fn the_negotiated_minted_packages_round_trip() {
    let Some(rec) = minted(&negotiated()) else {
        eprintln!("skipping: no recording of the lobby on disk");
        return;
    };
    let bytes = crate::recgame::write(&rec);
    let back = crate::recgame::parse(&bytes, "negotiated").expect("the file parses");
    assert_eq!(
        crate::recgame::write(&back),
        bytes,
        "re-writes byte for byte"
    );
    let carried: Vec<Order> = back.packages[1..back.packages.len() - 1]
        .iter()
        .map(|p| {
            (
                p.frame,
                p.play,
                crate::commands::decode(&p.data).expect("the package decodes"),
            )
        })
        .collect();
    assert_eq!(carried, negotiated(), "the file carries the script");
    let stamps: Vec<(i32, u32)> = back.packages.iter().map(|p| (p.frame, p.stamp)).collect();
    assert_eq!(
        stamps,
        vec![(0, 1), (NEGOTIATE_FRAME, 2), (24_000, 3)],
        "the leader options, the window's package and the closing one"
    );
    let gz = crate::recgame::write_gz(&rec);
    eprintln!("NEGOTIATED RCX {} bytes", gz.len());
    assert_eq!(gz.len(), NEGOTIATED_RCX_BYTES, "NEGOTIATED_RCX_BYTES");
    if let Some(out) = std::env::var_os("RON_RCX_OUT") {
        std::fs::write(&out, &gz).unwrap();
        eprintln!("wrote {}", out.to_string_lossy());
    }
}

/// **What the negotiated orders do on our walk** (item 5336), on
/// [`READ_AT`]; and without them (the leader options alone), the value
/// diff on our side: the two records stay cleared.
#[test]
fn the_negotiated_script_s_effects_on_our_walk() {
    if built_start().is_none() || minted(&negotiated()).is_none() {
        eprintln!("skipping: no install, no lobby or no recording");
        return;
    }
    let ours = effects_ours(&negotiated(), &READ_AT);
    let without = effects_ours(&[], &READ_AT);
    for (e, w) in ours.iter().zip(&without) {
        eprintln!("NEGOTIATED EFFECT ours {e:?} without {w:?}");
    }
    assert_eq!(ours, negotiated_effects());
    assert_eq!(ours[0], without[0], "nothing moves before the package");
    for (e, w) in ours[1..].iter().zip(&without[1..]) {
        assert_ne!(
            e.seats, w.seats,
            "the orders move the records on {}",
            e.frame
        );
    }
}

/// The negotiated file's playback (`docs/RUNS.md` run2523): `(take, trace,
/// frames agreeing, frames walked, records, parted)`. Pinned before run2523
/// was read, from our walk: whole to the take's end, none of its records
/// parted. Pinned 61 records, it read 60: the window `0 61` prints frames
/// 1 to 60, frame 0 having no block.
const NEGOTIATED_WALKED: &[(&str, &str, i64, i64, usize, usize)] = &[(
    "gamelog-run2523-greatlakes-playback-of-negotiated-1000.txt",
    "rontrace-run2523.log",
    1000,
    1000,
    60,
    0,
)];

/// The functions the two orders run on the original's side, by entry
/// address: the package's two arms (`docs/CLIENT_INPUT.md` §51.1) and the
/// leader's two actions.
const NEGOTIATE_FUNCTIONS: [(u32, &str); 4] = [
    (0x0094_73c0, "CommandPackage::process_treaty"),
    (0x006d_1570, "Leader::action_treaty"),
    (0x0094_6d70, "CommandPackage::process_tribute"),
    (0x006d_1780, "Leader::action_offer"),
];

/// run2523's first entry into each of [`NEGOTIATE_FUNCTIONS`], in the
/// trace's sim-frames: all four on 4, the trace's number for the tick that
/// consumes [`NEGOTIATE_FRAME`]'s package. Pinned 5 before it was read, it
/// read 4: the convention run1604 already showed (a sale on 6714 entered
/// its arm on 6713), mis-copied into the pin.
const NEGOTIATE_ENTRIES: [Option<i64>; 4] = [Some(4); 4];

/// **The original plays the negotiated file, and each order's effect is
/// equal on both sides** (item 5336, `docs/PLAY.md` P26): the built start
/// walked under the pump against run2523, every frame's draws against its
/// trace and every record of its window ([`NEGOTIATED_WALKED`]); the four
/// functions entered ([`NEGOTIATE_ENTRIES`]); and the two seats' buckets
/// and `DIPLOMACY` records toward each other on [`READ_AT`], read off the
/// take's `LEADERS=9` records, equal to our walk's
/// ([`negotiated_effects`]).
#[test]
fn the_original_s_playback_of_the_negotiated_file_is_ours() {
    let script = negotiated();
    let mut walked = Vec::new();
    for &(take, take_trace, ..) in NEGOTIATED_WALKED {
        let Some((w, _)) = walk_minted(&script, take, take_trace) else {
            return;
        };
        eprintln!(
            "NEGOTIATED WALK {take}: to {}; draws part (count) {:?}, (sequence) {:?}; records {} of which {} part, first {:?}",
            w.last, w.first_count, w.first_sequence, w.records, w.records_parted, w.first_record
        );
        walked.push((
            take,
            take_trace,
            w.first_sequence.unwrap_or(w.last),
            w.last,
            w.records,
            w.records_parted,
        ));
    }
    let (take, take_trace, ..) = NEGOTIATED_WALKED[0];
    let tr = trace(take_trace).expect("the take's trace");
    let entries = NEGOTIATE_FUNCTIONS.map(|(va, _)| tr.first_entry(va));
    for ((_, name), f) in NEGOTIATE_FUNCTIONS.iter().zip(&entries) {
        eprintln!("NEGOTIATE ENTRY {name}: {f:?}");
    }
    let theirs = effects_theirs(take, &READ_AT).expect("the take is filed");
    for t in &theirs {
        eprintln!("NEGOTIATED EFFECT theirs {t:?}");
    }
    assert_eq!(walked, NEGOTIATED_WALKED, "the walked table");
    assert_eq!(entries, NEGOTIATE_ENTRIES, "the orders' functions");
    assert_eq!(theirs, negotiated_effects(), "the original's effects");
    // Each order's effect equal on both sides, our walk taken now rather
    // than through the pin.
    let ours = effects_ours(&script, &READ_AT);
    assert_eq!(theirs, ours, "the two sides' records");
    // Made to fail: without the two orders the records stay cleared, so an
    // original that ignored them would part here.
    let without = effects_ours(&[], &READ_AT);
    assert_ne!(theirs[1..], without[1..], "the orders' effect is visible");
}

/// A probe, not a pin: our walk's two seats on every frame where either
/// moves, to `RON_NEGOTIATE_PROBE` frames.
#[test]
fn probe_the_negotiation_on_our_walk() {
    let Ok(to) = std::env::var("RON_NEGOTIATE_PROBE") else {
        return;
    };
    let to: i64 = to.parse().unwrap();
    if built_start().is_none() {
        return;
    }
    let at: Vec<i64> = (0..=to).collect();
    let ours = effects_ours(&negotiated(), &at);
    let mut last: Option<&Effect> = None;
    for e in &ours {
        let moved = last.is_none_or(|l| {
            l.seats.iter().zip(&e.seats).any(|(a, b)| {
                (a.agree, a.any_offer, a.treaty, a.offers, a.attacks)
                    != (b.agree, b.any_offer, b.treaty, b.offers, b.attacks)
            })
        });
        if moved || e.frame <= i64::from(NEGOTIATE_FRAME) + 2 {
            eprintln!("NEGOTIATE {e:?}");
        }
        last = Some(e);
    }
}
