//! **The start, by size** (item 5095; DECISIONS 177 §7): every start on
//! disk but the sixteenth's eight is `MAP_SIZE 2`, the Small map. This is
//! the census of the other six: each of the fifteen maps `Mapgen:`
//! composes ([`crate::lobby::WHOLE_GAME_STYLES`]) at each `mapsizes` entry
//! but the Small, ninety lobbies, each built by [`crate::diff::from_lobby`]
//! from its block alone or refused by the refusal's name.
//!
//! **The lobby** is the harness's (`Choices::harness`: run53's choices,
//! seed 12345, a person's Nubians against the computer's British) with
//! `MAP_STYLE` set to the map, `MAP_SIZE` to the size, and computers added
//! to the size's seats, [`SIZE_SEATS`]: `Map::get_player_overage@0068b280`'s
//! nations for the size ([`crate::mapgen::overage_allowance`]). Each added
//! seat takes the next of [`ADDED_TRIBES`]; no seat is on a team. The
//! client mints the same lobby from the same choices
//! (`client --page-of <run53's capture> --set MAP_STYLE=<s> --set
//! MAP_SIZE=<k> --seat <t>…`), so a take of it is the original's state 0
//! of exactly the block this census builds.

use crate::lobby::{Choices, Event, Roster, SETTINGS};

/// The six `mapsizes` entries other than the Small (2), in the page's
/// order: Tiny 40, Arena 50, Standard 70, Large 80, Huge 90, Big Huge 100.
pub(crate) const SIZES: [u8; 6] = [0, 1, 3, 4, 5, 6];

/// The seats a lobby of each of [`SIZES`] holds: the size's nations by
/// `Map::get_player_overage` (Tiny and Arena 2, Standard 4, Large 6, Huge
/// and Big Huge 8).
pub(crate) const SIZE_SEATS: [usize; 6] = [2, 2, 4, 6, 8, 8];

/// The added computers' nations, in seat order after the harness's two:
/// Americans and Indians (the sixteenth's), then Germans, French, Chinese
/// and Egyptians — every one a nation the captures on disk seat.
pub(crate) const ADDED_TRIBES: [u8; 6] = [20, 21, 12, 10, 14, 7];

/// The census's lobbies: the fifteen maps at the six sizes.
pub(crate) const BY_SIZE_LOBBIES: usize = 90;

/// **Of [`BY_SIZE_LOBBIES`], those [`census`] calls built** (item 5095:
/// 90 at its first act, every `from_lobby` step carried on each).
pub(crate) const BY_SIZE_BUILT: usize = 90;

/// **The Standard size's takes** (item 5095), row for row with
/// [`crate::lobby::WHOLE_GAME_STYLES`]: the run the original plays each
/// map's file as, `run2098` to `run2112`. The file is the client's idle
/// draft of [`sized`]'s lobby at size 3, closing on [`TAKE_FRAMES`]
/// ([`file_name`]).
pub(crate) const STANDARD_RUNS: [usize; 15] = [
    2098, 2099, 2100, 2101, 2102, 2103, 2104, 2105, 2106, 2107, 2108, 2109, 2110, 2111, 2112,
];

/// The frame each take's file closes on: past `unattended_capture.py`'s
/// least end frame (36); only state 0 is scored.
pub(crate) const TAKE_FRAMES: i32 = 100;

/// **Each Standard take's state 0**, row for row with [`STANDARD_RUNS`]:
/// the lines that part there, by `CHECKSUM_LINES`' name, `None` while
/// untaken (item 5095: thirteen of fifteen whole; Mediterranean parted on
/// `items`, New World, 78 a side, on `units`, `items` and `goods`). Item
/// 5099, from run2113's and run2114's start dumps: fourteen. A goody box
/// `move_goody` closed and found no cell for keeps its slot, dead
/// (Mediterranean's slot 16), and a dead goods slot is laid (New World's
/// 83), so the boxes and goods after each keep the original's index;
/// New World parts on `units` alone.
pub(crate) const STANDARD_STATE0: [Option<&[&str]>; 15] = [
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&["units"]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
    Some(&[]),
];

/// The Standard takes whose state 0 agrees on all twelve lines, and the
/// takes: the count's two sides, from the pins alone.
pub(crate) fn standard_line() -> (usize, usize) {
    let taken = STANDARD_STATE0.iter().flatten().count();
    let whole = STANDARD_STATE0
        .iter()
        .flatten()
        .filter(|p| p.is_empty())
        .count();
    (whole, taken)
}

/// Map `style`'s Standard file's name under `~/ron-golden/recordings`.
pub(crate) fn file_name(style: i32) -> String {
    format!("item5095-style{style:02}-standard-{TAKE_FRAMES}.rcx")
}

/// Row `k`'s file and its run's trace, each when on disk.
fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let style = crate::lobby::WHOLE_GAME_STYLES[k];
    let rcx = crate::testenv::experiment(&home.join("ron-golden/recordings"), &file_name(style));
    let run = home.join(format!("ron-golden/run{}", STANDARD_RUNS[k]));
    let take = crate::testenv::experiment(&run.join(format!("map-{style}")), "rontrace.log");
    (rcx, take)
}

/// The lobby of map `style` at size `size`: the harness's choices, the
/// size and the map set, then the seats added.
pub(crate) fn sized(roster: &Roster, style: i32, size: u8) -> Result<Choices, String> {
    let k = SIZES
        .iter()
        .position(|&s| s == size)
        .ok_or(format!("size {size} is not one of the six"))?;
    let at = |name: &str| SETTINGS.iter().position(|s| *s == name).expect(name);
    let mut c = Choices::harness(roster)?;
    let mut events = vec![
        Event::Set {
            setting: at("MAP_STYLE"),
            value: u8::try_from(style).map_err(|e| e.to_string())?,
        },
        Event::Set {
            setting: at("MAP_SIZE"),
            value: size,
        },
    ];
    for (i, &tribe) in ADDED_TRIBES
        .iter()
        .enumerate()
        .take(SIZE_SEATS[k].saturating_sub(c.seats.len()))
    {
        events.push(Event::AddSeat);
        events.push(Event::Nation { seat: 2 + i, tribe });
    }
    for e in events {
        c.apply(&e, roster).map_err(|why| format!("{e:?}: {why}"))?;
    }
    Ok(c)
}

/// What the builder made of one lobby: built, or the first step it did
/// not carry with the walk's notes, or a panic's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Census {
    Built,
    Refused { step: String, notes: Vec<String> },
    Panicked(String),
}

/// The census of one lobby, a panic caught and named.
pub(crate) fn census(loaded: &crate::load::Loaded, c: &Choices) -> Census {
    let page = c.lobby();
    let (info, players) = page.borrowed();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::diff::from_lobby(loaded, &info, &players, sim::Tuning::RON)
    }));
    match got {
        Err(p) => Census::Panicked(
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "a panic with no message".into()),
        ),
        Ok(built) => match built.steps.iter().find(|(_, ok)| !ok) {
            None => Census::Built,
            Some((step, _)) => Census::Refused {
                step: step.to_string(),
                notes: built.notes,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The census, with no game** (item 5095's first act): each of the
    /// fifteen maps at each of the six sizes, built or refused by name.
    /// `RON_BY_SIZE_PRINT=1` prints every lobby's verdict.
    #[test]
    fn the_census_of_the_fifteen_maps_at_the_six_sizes() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(inst.root()).expect("the roster");
        let loaded = crate::load::load(&inst).unwrap();
        let print = std::env::var_os("RON_BY_SIZE_PRINT").is_some();
        let mut built = 0;
        let mut refused = Vec::new();
        for &style in &crate::lobby::WHOLE_GAME_STYLES {
            for (k, &size) in SIZES.iter().enumerate() {
                let c = sized(&roster, style, size).expect("the page holds the lobby");
                assert_eq!(c.seats.len(), SIZE_SEATS[k], "style {style} size {size}");
                let v = census(&loaded, &c);
                if print {
                    println!("style {style:2} size {size}: {v:?}");
                }
                if v == Census::Built {
                    built += 1;
                } else {
                    refused.push(format!("style {style} size {size}: {v:?}"));
                }
            }
        }
        println!("by size: {built} of {} built", BY_SIZE_LOBBIES);
        assert_eq!(
            (built, refused.len()),
            (BY_SIZE_BUILT, BY_SIZE_LOBBIES - BY_SIZE_BUILT),
            "the census moved: {refused:#?}"
        );
    }

    /// **A built lobby is the size's, seated** (item 5095): the start
    /// [`census`] calls built for each of the fifteen maps at each size is
    /// the `mapsizes` row's extent a side (New World, style 16, a tenth
    /// more, even, and capped at 100), carries [`SIZE_SEATS`] nations, and its map chain
    /// laid the start cells of every one.
    #[test]
    fn a_built_lobby_is_the_size_s_extent_and_seats() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(inst.root()).expect("the roster");
        let loaded = crate::load::load(&inst).unwrap();
        for &style in &crate::lobby::WHOLE_GAME_STYLES {
            for (k, &size) in SIZES.iter().enumerate() {
                let c = sized(&roster, style, size).unwrap();
                let page = c.lobby();
                let (info, players) = page.borrowed();
                let b = crate::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
                // `rules.xml`'s `mapsizes` sides, and New World's
                // `× 11 / 10`, even, at most 100, written out: not
                // `world_extent` again, which the walk itself calls.
                let n = if style == 16 {
                    [44, 56, 78, 88, 100, 100][k]
                } else {
                    [40, 50, 70, 80, 90, 100][k]
                };
                assert_eq!(
                    (b.sim.world.width(), b.sim.world.height()),
                    (n, n),
                    "style {style} size {size}: the extent"
                );
                let starts = b
                    .sim
                    .world
                    .record()
                    .starts
                    .as_ref()
                    .map_or(0, |s| s[0].list.len());
                assert!(
                    starts >= SIZE_SEATS[k],
                    "style {style} size {size}: {starts} start cells for {} seats",
                    SIZE_SEATS[k]
                );
            }
        }
    }

    /// **Each Standard file is the census's lobby** (item 5095): the start
    /// [`recording_start`](crate::checksum::playback::recording_start)
    /// builds from a drafted file's header is the start [`census`] built
    /// from [`sized`]'s choices, field for field.
    #[test]
    fn each_standard_file_is_the_census_s_lobby() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(inst.root()).expect("the roster");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &style) in crate::lobby::WHOLE_GAME_STYLES.iter().enumerate() {
            let (Some(rcx), _) = paths(k) else {
                eprintln!("skipping: no {}", file_name(style));
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let theirs = crate::checksum::playback::recording_start(&loaded, &rec);
            let c = sized(&roster, style, 3).unwrap();
            let page = c.lobby();
            let (info, players) = page.borrowed();
            let start = crate::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
            let ours = crate::diff::built_from_lobby(&loaded, start).0;
            let seats = c.seats.len();
            let parted = crate::diff::compare_start(
                &crate::diff::start_block(&ours.sim, seats),
                &crate::diff::start_block(&theirs.sim, seats),
            );
            assert!(
                parted.is_empty(),
                "style {style}: the file's start parts from the census's: {:?}",
                &parted[..parted.len().min(5)]
            );
        }
    }

    /// **The Standard size's takes score as pinned** (item 5095): each
    /// map's file against its run's take, state 0 alone, the lines that
    /// agree held to [`STANDARD_STATE0`]. A take with no pin is red,
    /// unless it is in flight or another tree's.
    #[test]
    fn the_standard_size_s_takes_score_as_pinned() {
        use crate::diff::held_out::tests::{in_flight, unfiled_here};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let mut wrong: Vec<String> = Vec::new();
        for (k, &style) in crate::lobby::WHOLE_GAME_STYLES.iter().enumerate() {
            let run = STANDARD_RUNS[k];
            let (Some(rcx), Some(take)) = paths(k) else {
                eprintln!("skipping: style {style} has no file or no run{run} take");
                continue;
            };
            let pin = STANDARD_STATE0[k];
            if pin.is_none() && in_flight(&take) {
                eprintln!("skipping: style {style} run{run} has no receipt, in flight");
                continue;
            }
            if pin.is_none() && unfiled_here(crate::corpus::Ledger::of_tree(), run) {
                eprintln!("skipping: style {style} run{run} is another tree's take");
                continue;
            }
            let score =
                match crate::checksum::playback::compare_until(inst.root(), &rcx, &take, Some(0)) {
                    Ok(s) => s,
                    Err(e) => {
                        wrong.push(format!("style {style} run{run}: not scored: {e}"));
                        continue;
                    }
                };
            let whole = score.agreed.iter().filter(|&&a| a == score.states).count();
            eprintln!(
                "BY SIZE style {style} run{run}: states {} whole {whole} agreed {:?}",
                score.states, score.agreed
            );
            for ((line, f), d) in crate::checksum::CHECKSUM_LINES
                .iter()
                .zip(&score.first)
                .zip(&score.details)
            {
                if let Some((state, ours, theirs)) = f {
                    eprintln!("  {}: state {state} ours {ours:?} theirs {theirs}", line.0);
                }
                if let Some(d) = d {
                    eprintln!("    {d}");
                }
            }
            if score.states != 1 {
                wrong.push(format!(
                    "style {style} run{run}: {} states scored, not 1",
                    score.states
                ));
            }
            let parted: Vec<&str> = crate::checksum::CHECKSUM_LINES
                .iter()
                .zip(&score.agreed)
                .filter(|(_, a)| **a != score.states)
                .map(|(l, _)| l.0)
                .collect();
            match pin {
                None => wrong.push(format!(
                    "style {style}: run{run} is taken and STANDARD_STATE0[{k}] is unpinned ({parted:?})"
                )),
                Some(p) if p != parted.as_slice() => wrong.push(format!(
                    "style {style} run{run}: parts on {parted:?}, pinned {p:?}"
                )),
                Some(_) => {}
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// **The Standard line, from its pins alone** (item 5095): thirteen
    /// of the fifteen takes whole at state 0; fourteen at item 5099.
    #[test]
    fn the_standard_line_reads_as_pinned() {
        assert_eq!(standard_line(), (14, 15));
    }
}
