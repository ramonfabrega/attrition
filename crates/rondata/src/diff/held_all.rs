//! **Every held-out game's sums and end, read from its one row** (item 5768;
//! `docs/TEST_PERFORMANCE.md`, "One walk a game"): one reader of the batteries'
//! score pins and one of `game_end`'s, a test a battery each. The 263 score tests and
//! `diff::game_end` stand beside them. **Three more score a game of no battery** and
//! have no reader (`held_fought`'s run2470, `held_orders`' run2866 and run2877): an ask
//! is a battery's, and they stay tests (item 5776).
//!
//! **A game has one ask** ([`asks`]): its battery's module's, where that has an
//! `asks()` ([`OWN`]), and one of the sums and the end alone where it has none. Two
//! readers that asked one game differently would each walk it again.
//!
//! One walker over them all, then every reader on its rows:
//!
//! ```text
//! export RON_WALK_STRIDE='16 on units, guys, world, leaders, builds'   # `walk::LANDING`; none: dense
//! RON_WALK_ASKS=<asks> <rondata's test binary> --ignored --exact diff::held_all::the_asks_are_written
//! target/release/walk --install <install> --out <rows> --threads 12 <asks>/*.ask
//! RON_WALK_ROWS=<rows> <the tests>
//! ```

use super::held_out::{BATTERIES, Battery, Score, held_verdict};
use crate::walk::Ask;
use crate::walk::reader::{self, Row};

/// What a battery's module asks of its games, each beside its place.
type Asks = fn() -> Vec<(usize, Ask)>;

/// The batteries whose module asks its own games' walks, by number.
const OWN: &[(usize, Asks)] = &[
    (37, || super::held_thirty_seventh::tests::HELD.asks()),
    (38, || super::held_thirty_eighth::tests::HELD.asks()),
    (39, || super::held_thirty_ninth::tests::HELD.asks()),
    (40, || super::held_fortieth::tests::HELD.asks()),
    (41, || super::held_forty_first::tests::HELD.asks()),
    (42, || super::held_forty_second::tests::HELD.asks()),
    (43, || super::held_forty_third::tests::HELD.asks()),
    (44, || super::held_forty_fourth::tests::HELD.asks()),
    (45, super::held_forty_fifth::tests::asks),
    (46, || super::held_forty_sixth::tests::HELD.asks()),
];

/// The first battery whose kinds have arms to read (`held_orders::KINDS`).
const ARMED: usize = 39;

/// What battery `n`'s games are asked, each beside its place, for every reader. One
/// this machine has no recording of is left out.
pub(crate) fn asks(n: usize) -> Vec<(usize, Ask)> {
    if let Some(own) = OWN.iter().find(|o| o.0 == n) {
        return own.1();
    }
    let b = BATTERIES[n - 1];
    let kinds = if n < ARMED {
        Vec::new()
    } else {
        reader::kinds()
    };
    let ask = |k: usize| {
        // The other riders stop where the original's game does.
        let to = b.scores[k].as_ref().and_then(|p| p.last);
        Some((k, reader::ask(b, k, to, &kinds)?))
    };
    (0..8).filter_map(ask).collect()
}

/// Two asks of one row's name that are not one ask.
fn parted(asks: &[(String, Ask)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (i, (who, ask)) in asks.iter().enumerate() {
        if let Some((first, _)) = asks[..i]
            .iter()
            .find(|(_, a)| a.name == ask.name && a != ask)
        {
            wrong.push(format!(
                "{} is asked two things, by {first} and {who}",
                ask.name
            ));
        }
    }
    wrong
}

/// What a row's sums say against battery `b`'s pin of game `k`: a dense row by the
/// scorer's own verdict, one compared on some states alone by [`Row::sampled`]. A
/// dense row's score is printed as the old tests print it, which is what
/// `tools/repin_held.py` and `tools/pin_found.py` write a pin from.
pub(crate) fn judge_sums(b: &Battery, k: usize, row: &Row) -> Vec<String> {
    let score = row.dense().then(|| row.score());
    if let Some(Ok((states, agreed, first, over))) = &score {
        let (row, run) = (b.table[k].row, b.run_of(k));
        eprintln!(
            "HELD OUT row {row} run{run}: states {states} agreed {agreed:?} first {first:?} over {over:?}"
        );
    }
    let Some(pin) = &b.scores[k] else {
        return vec![format!(
            "it is taken and {}[{k}] is unpinned",
            b.scores_name
        )];
    };
    let last = pin.last.unwrap_or(b.frames);
    let want: Score = pin.moved.unwrap_or(pin.found);
    let mut wrong: Vec<String> = row.bounded("sums", last).into_iter().collect();
    let Some(score) = score else {
        wrong.extend(row.sampled(&want));
        return wrong;
    };
    match score {
        Ok(got) => {
            let (fails, drift) = held_verdict(&want, &got);
            for d in &drift {
                eprintln!("HELD OUT DRIFT run{}: {d} (printed, not held)", b.run_of(k));
            }
            if !fails.is_empty() {
                wrong.push(format!("{}; got {got:?}", fails.join("; ")));
            }
        }
        Err(why) => wrong.push(why),
    }
    wrong
}

/// Battery `n`'s games against their score pins, off their rows. What the old tests
/// skip is skipped: a game with no file or no take, and a take that is not this
/// tree's to pin.
fn scores(n: usize) {
    use super::held_out::tests::{Unpinned, under_a_gate, unpinned_take};
    if crate::testenv::install().is_none() {
        return;
    }
    let b = BATTERIES[n - 1];
    let (mut wrong, mut asked) = (Vec::new(), Vec::new());
    for (k, ask) in asks(n) {
        let (row, run) = (b.table[k].row, b.run_of(k));
        let Some(take) = &ask.take else {
            eprintln!("skipping: row {row} has no run{run} take");
            continue;
        };
        if b.scores[k].is_none() {
            let ledger = crate::corpus::Ledger::of_tree();
            match unpinned_take(ledger, row, run, take, under_a_gate()) {
                Unpinned::Score => {}
                Unpinned::Skip(why) => {
                    eprintln!("skipping: {why}");
                    continue;
                }
                Unpinned::Unfiled(why) => {
                    wrong.push(why);
                    continue;
                }
            }
        }
        asked.push((k, ask));
    }
    let (places, asked): (Vec<usize>, Vec<Ask>) = asked.into_iter().unzip();
    for (k, row) in places.into_iter().zip(reader::rows(&asked)) {
        let faults = row.map_or_else(|why| vec![why], |r| judge_sums(b, k, &r));
        let of = format!("row {} run{}", b.table[k].row, b.run_of(k));
        wrong.extend(faults.iter().map(|why| format!("{of}: {why}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Battery `n`'s games against `game_end::ENDS`, off their rows.
fn ends(n: usize) {
    if crate::testenv::install().is_none() {
        return;
    }
    let faults = super::game_end::tests::rows_end(BATTERIES[n - 1], asks(n));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A module a battery, so that each has a slot of its own where rows are walked as
/// they are asked for: the 368 behind one test are 80 minutes of one core.
macro_rules! batteries {
    ($($name:ident: $n:literal,)*) => {
        const LISTED: &[(&str, usize)] = &[$((stringify!($name), $n)),*];
        $(mod $name {
            #[test]
            fn the_rows_score_as_pinned() {
                super::scores($n);
            }

            #[test]
            fn the_rows_end_as_the_original_s_games_do() {
                super::ends($n);
            }
        })*
    };
}

batteries! {
    first: 1,
    second: 2,
    third: 3,
    fourth: 4,
    fifth: 5,
    sixth: 6,
    seventh: 7,
    eighth: 8,
    ninth: 9,
    tenth: 10,
    eleventh: 11,
    twelfth: 12,
    thirteenth: 13,
    fourteenth: 14,
    fifteenth: 15,
    sixteenth: 16,
    seventeenth: 17,
    eighteenth: 18,
    nineteenth: 19,
    twentieth: 20,
    twenty_first: 21,
    twenty_second: 22,
    twenty_third: 23,
    twenty_fourth: 24,
    twenty_fifth: 25,
    twenty_sixth: 26,
    twenty_seventh: 27,
    twenty_eighth: 28,
    twenty_ninth: 29,
    thirtieth: 30,
    thirty_first: 31,
    thirty_second: 32,
    thirty_third: 33,
    thirty_fourth: 34,
    thirty_fifth: 35,
    thirty_sixth: 36,
    thirty_seventh: 37,
    thirty_eighth: 38,
    thirty_ninth: 39,
    fortieth: 40,
    forty_first: 41,
    forty_second: 42,
    forty_third: 43,
    forty_fourth: 44,
    forty_fifth: 45,
    forty_sixth: 46,
}

/// **Every battery is read**, under its own ordinal.
#[test]
fn every_battery_s_rows_are_read() {
    let ordinal = |b: &&Battery| match b.label.rsplit_once(", ") {
        Some((_, ordinal)) => ordinal.replace('-', "_"),
        None => "first".to_owned(),
    };
    let want: Vec<(String, usize)> = BATTERIES.iter().map(ordinal).zip(1..).collect();
    let listed = LISTED.iter().map(|(name, n)| ((*name).to_owned(), *n));
    assert_eq!(listed.collect::<Vec<_>>(), want);
}

/// **Two readers that name one game ask it the same thing**: every module with an
/// `asks()` or a `HELD` (`held_rows`) is in [`OWN`], no other file makes an ask of a battery's game, and no two
/// asks of a name differ. Seen red on a module not in the list and on an ask that
/// stops a frame later.
#[test]
fn a_game_is_asked_one_thing() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/diff");
    let mut wrong = Vec::new();
    for file in std::fs::read_dir(dir).expect("src/diff") {
        let path = file.expect("a file").path();
        // The modules under directories are no battery's.
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let own = LISTED.iter().find(|l| name == format!("held_{}", l.0));
        let own = own.is_some_and(|l| OWN.iter().any(|o| o.0 == l.1));
        // This file makes the rest, and `held_rows` those of a `HELD`.
        let form = ["held_all", "held_rows"].iter().any(|f| name == *f);
        if !form && unlisted(&text, own) {
            wrong.push(format!(
                "{name}.rs asks a walk and is not in diff::held_all::OWN"
            ));
        }
    }
    let own = OWN.iter().flat_map(|(n, asks)| {
        asks()
            .into_iter()
            .map(move |(_, a)| (format!("battery {n}'s module"), a))
    });
    let read = (1..=BATTERIES.len()).flat_map(|n| {
        let of = asks(n).into_iter();
        of.map(move |(_, a)| (format!("battery {n}'s reader"), a))
    });
    let mut all: Vec<(String, Ask)> = own.chain(read).collect();
    wrong.extend(parted(&all));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(unlisted(
        "let a = reader::ask(&FORTIETH, 0, None, &[]);",
        false
    ));
    if let Some((_, first)) = all.first().cloned() {
        let to = Some(first.to.unwrap_or(0) + 1);
        all.push(("another".to_owned(), Ask { to, ..first }));
        assert_eq!(parted(&all).len(), 1);
    }
}

/// Whether a source makes an ask of a battery's game and is not one of [`OWN`]'s.
fn unlisted(source: &str, own: bool) -> bool {
    let words = ["fn asks(", "reader::ask(", "const HELD: "];
    !own && words.iter().any(|w| source.contains(w))
}

/// **The asks as the walker's files**, under `RON_WALK_ASKS`: every held-out game's
/// that this machine has a file of, at `RON_WALK_STRIDE`. It counts them against the
/// batteries' games, and a game not asked is one with no recording here, by name.
#[test]
#[ignore = "writes the asks a walk of every game takes; RON_WALK_ASKS names where"]
fn the_asks_are_written() {
    let dir = std::env::var_os("RON_WALK_ASKS").expect("RON_WALK_ASKS names a directory");
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the directory");
    let mut asked = 0;
    for (b, n) in BATTERIES.iter().zip(1..) {
        let all = asks(n);
        for k in 0..8 {
            if let Some((_, ask)) = all.iter().find(|(place, _)| *place == k) {
                let path = dir.join(format!("{}.ask", ask.name));
                crate::walk::leave(&path, &ask.text()).expect("an ask");
                asked += 1;
                continue;
            }
            let (recording, _) = super::held_out::tests::paths(b, k);
            assert_eq!(recording, None, "run{} is not asked", b.run_of(k));
            println!("UNASKED run{}: no recording of it here", b.run_of(k));
        }
    }
    println!("ASKS {asked} of {}", BATTERIES.len() * 8);
}

/// The fields of a row's sums and end that neither reader turns red on, by section,
/// word and place: how and by whom a loser past the lowest fell, which `ENDS` never
/// held, and the army of the fallen, which the chairs' reader holds on two games
/// (`game_end`).
const UNREAD: &[(&str, &str, usize)] = &[("end", "fell", 3), ("end", "fell", 4)];

/// **Each field of the sums and the end is seen red by another value in it**, on some
/// line of some game's of the thirty-sixth, all eight closed by the original, or is
/// named in [`UNREAD`]. No walk but the rows'. The other sections are read by the
/// modules that ask for them.
#[test]
fn every_field_of_the_sums_and_the_end_is_read() {
    use super::game_end::tests::judge_ends;
    if crate::testenv::install().is_none() {
        return;
    }
    let b = BATTERIES[35];
    let (places, asked): (Vec<usize>, Vec<Ask>) = asks(36).into_iter().unzip();
    let mut read = std::collections::BTreeMap::new();
    for (k, row) in places.into_iter().zip(reader::rows(&asked)) {
        let row = row.unwrap_or_else(|why| panic!("run{}: {why}", b.run_of(k)));
        for (at, field, other) in row.perturbed() {
            if at.0 != "sums" && at.0 != "end" {
                continue;
            }
            // The one game: its battery's others are missing recordings to it.
            let red = !judge_sums(b, k, &other).is_empty();
            let red = red || !judge_ends(b, &[(k, Ok(other))]).is_empty();
            *read.entry((at.0, at.1, field)).or_insert(false) |= red;
        }
    }
    let unread = read.iter().filter(|(_, red)| !**red);
    let unread: Vec<_> = unread
        .map(|((s, w, n), _)| (s.as_str(), w.as_str(), *n))
        .collect();
    println!("READ {read:?}");
    assert!(read.is_empty() || unread == UNREAD, "{unread:?}");
}
