//! **The order arms a scored game enters** (item 5513, `docs/RECGAME.md`
//! §214): of the original's 83 `CommandPackage::process_*` handlers, the
//! ones the take of a game scored on the twelve state checksums enters.
//!
//! [`scored_takes`] is the denominator, off the constants that pin the
//! scores and never a list kept by hand. `tools/trace/handlers.py` reads
//! each take's log, warm or cold, for the handlers' coverage records.

use super::held_out::{Battery, folded};
use super::held_thirty_fourth::{VALUE_FOUND, VALUE_SWEEP, value_run};
use super::recording_orders::ORDERS;
use std::path::PathBuf;

/// One scored take: the set that scores it, its name, and its log's path
/// from the home directory without the map's (`{dir}/map-*/rontrace.log`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Take {
    set: String,
    name: String,
    dir: String,
}

impl Take {
    fn run(set: &str, run: impl std::fmt::Display) -> Take {
        Take {
            set: set.to_string(),
            name: format!("run{run}"),
            dir: format!("ron-golden/run{run}"),
        }
    }
}

/// The headline's eight games outside the batteries (`sample::parity_count`:
/// the six others, the sample, the Mesa game), and the client's kept game.
/// Each is the take its own test scores: `checksum_frames`' run1578, the
/// four windows of `checksum::playback`, `start_walk`'s run1691,
/// `twins::tests::OTHERS`' two, and `combat.rs`'s run2849b.
fn others() -> Vec<Take> {
    let lab = |day: &str, w: &str| Take {
        set: "headline".into(),
        name: format!("window-{w}"),
        dir: format!("ron-data/lab-experiments/{day}/oracle-{w}"),
    };
    let live = "2026-11-17-codex-live-recording";
    let combat = "2026-11-18-codex-combat-replays";
    vec![
        Take::run("headline", 1578),
        lab(live, "short"),
        lab(live, "long"),
        lab(combat, "a"),
        lab(combat, "b"),
        Take::run("headline", 1691),
        Take::run("headline", 1662),
        Take::run("headline", 1915),
        Take::run("kept game", "2849b"),
    ]
}

/// **Every take a state score reads**, in the order a handler's first take
/// is looked for: the headline's (the others, then each folded battery's
/// scored rows), the value sweep's taken values, the orders' files.
fn scored_takes() -> Vec<Take> {
    let mut out = others();
    for b in folded() {
        let b: &Battery = b;
        for k in (0..b.table.len()).filter(|&k| b.scores[k].is_some()) {
            out.push(Take::run(b.label, b.run_of(k)));
        }
    }
    for k in 0..VALUE_SWEEP.len() {
        if VALUE_FOUND[k].is_some_and(|f| !f.contains("refused")) {
            out.push(Take::run("value sweep", value_run(k)));
        }
    }
    out.extend(ORDERS.iter().map(|o| Take::run("order file", o.sums)));
    // The lockstep take of the same file: `Recording:`'s runs, on which the
    // sums take may have been made without coverage.
    out.extend(
        ORDERS
            .iter()
            .map(|o| Take::run("order lockstep", o.lockstep)),
    );
    let mut seen = std::collections::BTreeSet::new();
    out.retain(|t| seen.insert(t.dir.clone()));
    out
}

/// **The take list** `tools/trace/handlers.py` reads: `set<TAB>name<TAB>dir`
/// a line, written to `RON_SCORED_TAKES=<file>`. The headline's part is
/// held to `Parity:`'s own count.
#[test]
fn the_scored_takes_are_the_pins_own() {
    let takes = scored_takes();
    let headline = takes
        .iter()
        .filter(|t| t.set == "headline" || t.set.starts_with("Parity held out"))
        .count();
    let rows: usize = folded().iter().map(|b| b.table.len()).sum();
    assert_eq!(headline, 8 + rows, "a folded row has no take of its own");
    let lines: Vec<String> = takes
        .iter()
        .map(|t| format!("{}\t{}\t{}\n", t.set, t.name, t.dir))
        .collect();
    if let Some(out) = std::env::var_os("RON_SCORED_TAKES") {
        std::fs::write(PathBuf::from(out), lines.concat()).unwrap();
    }
    eprintln!("{} scored takes, {headline} of the headline", takes.len());
}
