//! Independent of Play's coverage count. The table pins evidence states,
//! including unknowns, so an omitted row cannot improve the inventory.
use std::path::Path;

const STATES: [&str; 5] = [
    "Verified",
    "Provisional",
    "Divergent",
    "Unverified",
    "Missing",
];
// [6, 12, 8, 13, 3] → [6, 13, 7, 13, 3] on the merge of items 5480 (F41) and 5482 (F09), each of which
// moved one row from Divergent to Provisional on its own branch; the driver re-pins on the merged tree.
// [6, 13, 7, 13, 3] → [6, 10, 10, 13, 3] at the pass of 2026-12-21, second: F09, F41 and F42 back to Divergent,
// each on a ledger row read at the address inside its question (DECISIONS 206 §3).
// [6, 10, 10, 13, 3] → [6, 11, 9, 13, 3] at the pass of 2026-12-22: F42 up to Provisional on its reader's run
// (DECISIONS 209 §3); F09, F06, F38 and F41 stay Divergent, each on an arm run in the original.
// [6, 11, 9, 13, 3] → [6, 10, 10, 13, 3] at the pass of 2026-12-25: F22 down to Divergent on reader E's run of a
// building selection's cursor (the readings' ledger, A-23), an arm inside its question that ours answers with -1.
// [6, 10, 10, 13, 3] → [6, 10, 10, 13, 4] at the pass of 2026-12-25, evening: F43, the end window's reason line,
// a new row and Missing (the readings' ledger, A-24, reader A's A10).
// [6, 10, 10, 13, 4] → [6, 9, 11, 13, 4] at the same pass: F21 down to Divergent, the enemy's cursor being in its
// own question and the original's run parting ours on 4 of 8 cells (A-24, reader D's D2; DECISIONS 216 §1).
// [6, 9, 11, 13, 4] → [6, 9, 12, 13, 3] at the pass of 2026-12-27, evening: F43 up from Missing to Divergent, the
// line drawn (item 5679) and a loser's text parting on 1,728 of 1,728 cells of reader E's run (DECISIONS 217).
// [6, 9, 12, 13, 3] → [6, 10, 13, 13, 4] at the pass of 2026-12-28 (DECISIONS 218): F43 up to Provisional (item 5693),
// F44 cut from it and Missing, a scenario's line and Conquer the World's; F45, the options' grid, and F46, the Repair
// pick, two new rows and Divergent; F26, the confirmation pulse, Unverified to Divergent on runner 7's run (218 §1).
// [6, 10, 14, 12, 4] → [6, 10, 15, 12, 4] at the pass of 2026-12-28, evening (DECISIONS 220): F47, the game menu over a
// game, a new row and Divergent on reader F's run of a second button (the readings' ledger, A-27); F26 stays Divergent.
// [6, 10, 15, 12, 4] → [6, 9, 19, 11, 4] at the pass of 2026-12-29, morning (DECISIONS 221): F10 down from Provisional
// (a refused trade's drag speaks, run), F24 from Unverified (the hover line as drawn, run), and F48, the Options window,
// and F49, the tips' window, two new rows and Divergent; F16 stays Verified, F22, F26 and F45 to F47 Divergent.
// [6, 9, 19, 11, 4] → [6, 10, 18, 11, 4] at item 5752: F11, the pan's rate, up to Provisional on the original's own run.
const COUNTS: [usize; 5] = [6, 10, 18, 11, 4];

fn inventory(text: &str) -> Result<[usize; 5], String> {
    let mut counts = [0; 5];
    let rows = text.lines().filter(|line| line.starts_with("| F"));
    for (next, line) in (1..).zip(rows) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        if cols.len() != 6
            || cols[1] != format!("F{next:02}")
            || cols[2].is_empty()
            || cols[4].is_empty()
        {
            return Err(format!("expected F{next:02} and evidence in {line}"));
        }
        let i = STATES
            .iter()
            .position(|s| *s == cols[3])
            .ok_or_else(|| format!("unknown evidence state in {line}"))?;
        counts[i] += 1;
    }
    Ok(counts)
}

#[test]
fn fidelity_inventory_matches_the_queue() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let read = |name: &str| std::fs::read_to_string(docs.join(name)).unwrap();
    let counts = inventory(&read("CLIENT_FIDELITY.md")).unwrap();
    assert_eq!(counts, COUNTS);
    let expected = counts
        .iter()
        .zip(STATES)
        .map(|(n, s)| format!("{n} {}", s.to_lowercase()))
        .collect::<Vec<_>>()
        .join(", ");
    let queue = read("QUEUE.md");
    let lines: Vec<_> = queue
        .lines()
        .filter_map(|s| s.strip_prefix("Client fidelity: "))
        .collect();
    assert_eq!(lines, [expected]);
}

#[test]
fn reject_inventory_gaps_and_unlabelled_evidence() {
    for bad in [
        "| F02 | box | Verified | test |",
        "| F01 | box | Done | test |",
        "| F01 | box | Verified | |",
    ] {
        assert!(inventory(bad).is_err(), "{bad}");
    }
}
