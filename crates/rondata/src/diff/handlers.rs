//! **The order arms a scored game enters** (item 5513, `docs/RECGAME.md`
//! §214): of the original's 83 `CommandPackage::process_*` handlers, the
//! ones the take of a game scored on the twelve state checksums enters.
//!
//! [`scored_takes`] is the denominator, off the constants that pin the
//! scores and never a list kept by hand. `tools/trace/handlers.py` reads
//! each take's log, warm or cold, for the handlers' coverage records.

use super::held_fought::FOUGHT_RUN;
use super::held_orders::RULE_RUNS;
use super::held_out::{BATTERIES, Battery, folded};
use super::held_thirty_fourth::{VALUE_FOUND, value_run};
use super::held_thirty_third::{SWEEP_FOUND, SWEEP_ROWS, sweep_run};
use super::recording_orders::ORDERS;
use super::start::by_size::takes_of;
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
/// the six others, the sample, the Mesa game).
/// Each is the take its own test scores: `checksum_frames`' run1578, the
/// four windows of `checksum::playback`, `start_walk`'s run1691,
/// `twins::tests::OTHERS`' two.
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
    ]
}

/// **Every take a state score reads**, in the order a handler's first take
/// is looked for: the headline's (the others, then each folded battery's
/// scored rows), the client's kept game (`combat.rs`), `held_fought`'s own,
/// `start_walk`'s run1683, the row sweep's and the value sweep's taken rows, the
/// orders' files, the starts by size, scored on their first state, then the
/// human's rule: its two files (`held_orders.rs`) and each battery not yet
/// folded that a take has scored.
fn scored_takes() -> Vec<Take> {
    let mut out = others();
    for b in folded() {
        let b: &Battery = b;
        for k in (0..b.table.len()).filter(|&k| b.scores[k].is_some()) {
            out.push(Take::run(b.label, b.run_of(k)));
        }
    }
    out.extend([
        Take::run("kept game", "2849b"),
        Take::run("fought game", FOUGHT_RUN),
        Take::run("demand's first file", 1683),
    ]);
    for k in (0..SWEEP_ROWS.len()).filter(|&k| SWEEP_FOUND[k].is_some()) {
        out.push(Take::run("row sweep", sweep_run(k)));
    }
    for (k, found) in VALUE_FOUND.iter().enumerate() {
        if found.is_some_and(|f| !f.contains("refused")) {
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
    for size in [3, 0, 1, 4, 5, 6] {
        let taken = takes_of(size).into_iter().filter(|t| t.3.is_some());
        out.extend(taken.map(|t| Take::run("start by size", t.2)));
    }
    out.extend(RULE_RUNS.map(|r| Take::run("human's rule", r)));
    let folded: Vec<&str> = folded().iter().map(|b| b.label).collect();
    for b in BATTERIES.iter().filter(|b| !folded.contains(&b.label)) {
        for k in (0..b.table.len()).filter(|&k| b.scores[k].is_some()) {
            out.push(Take::run("open battery", b.run_of(k)));
        }
    }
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

/// **The handlers a scored game enters**, each with the first take of
/// [`scored_takes`]' order that enters it. A floor: a name leaves only
/// when its take leaves the scored set.
///
/// **32 -> 56 by the pass of 2026-12-23.** 50 of them were entered before
/// the thirty-ninth was taken: run2866 enters eighteen that no take of the
/// list did, and [`scored_takes`] omitted it. The thirty-ninth's own are six
/// (`held_orders::SIX`), each first by run2890. **The battery's fold (item
/// 5568) moves no count**: its takes stand before run2866 in the order, so
/// eighteen names' first take is run2890.
///
/// **56 -> 63 by the forty-second's takes** (2026-12-25), the ceiling of a solo
/// file (`docs/RECGAME.md` §263.2): the purse's two first by run2976, the
/// window's five by run2978.
pub(super) const ENTERED: &[(&str, &str)] = &[
    ("process_accept", "run2890"),
    ("process_alarm", "run2890"),
    ("process_all", "run1578"),
    ("process_attack", "window-a"),
    ("process_attack_ground", "run2890"),
    ("process_build", "run1578"),
    ("process_buildmask", "run1662"),
    ("process_buy", "run1662"),
    ("process_camera", "run1662"),
    ("process_chat", "run1901"),
    ("process_chat_set", "run2890"),
    ("process_cheat_ai_toggle", "run1901"),
    ("process_cheat_increase_buckets", "run2976"),
    ("process_cheat_view_all", "run2978"),
    ("process_cheat_zero_buckets", "run2976"),
    ("process_city_gather", "run1662"),
    ("process_clear_all", "run2890"),
    ("process_clear_tributes", "run2890"),
    ("process_come_out", "run1662"),
    ("process_declare", "run2890"),
    ("process_demand_tribute", "run2890"),
    ("process_disband", "window-long"),
    ("process_eject_all", "run2890"),
    ("process_flight", "run2890"),
    ("process_follow", "run1901"),
    ("process_form", "run2890"),
    ("process_garrison", "run1662"),
    ("process_gather", "run1662"),
    ("process_gather_point", "run1662"),
    ("process_group", "run1578"),
    ("process_guard", "run1662"),
    ("process_halt", "run2890"),
    ("process_hotkey", "run1662"),
    ("process_launch_patrol", "run2890"),
    ("process_leader_options", "run1578"),
    ("process_move_to", "run1578"),
    ("process_patrol", "run2890"),
    ("process_pause", "window-long"),
    ("process_ping", "run2890"),
    ("process_player_speed", "run1662"),
    ("process_propose_attack", "run2890"),
    ("process_queue_up", "run1578"),
    ("process_recall", "run2890"),
    ("process_reject", "run2890"),
    ("process_rename_city", "run1901"),
    // The thirty-eighth folded (item 5539; pinned by 5532): row 2023 resigns.
    ("process_resign", "run2865"),
    ("process_scramble", "run2890"),
    ("process_sell", "run1662"),
    ("process_set_transport", "run1886"),
    ("process_siege_attack", "run2890"),
    ("process_speed_down", "run2978"),
    ("process_speed_set", "run2978"),
    ("process_speed_up", "run2978"),
    ("process_spell", "run1662"),
    ("process_spline", "run2978"),
    ("process_stance", "run1662"),
    ("process_stop_spell", "run2890"),
    ("process_swarm_around", "run1662"),
    ("process_trade", "run2890"),
    ("process_treaty", "run2890"),
    ("process_tribute", "run2890"),
    ("process_unitmask", "run1662"),
    ("process_unqueue", "run1662"),
];

/// **The handlers no scored game enters**, by name. An order minted into a
/// scored game leaves this list in the landing that scores it
/// (`docs/RECGAME.md` §214.4 sorts them).
pub(super) const NEVER: &[&str] = &[
    "process_begin",
    "process_board_ship",
    "process_cannon_time",
    "process_cheat_ai_speed_increase",
    "process_cheat_ai_speed_normal",
    "process_cheat_give_techs",
    "process_cheat_init_unit",
    "process_cheat_zero_techs",
    "process_check_random",
    "process_check_sums",
    "process_console_cmd",
    "process_marwan",
    "process_move_near",
    "process_mp_log",
    "process_next_check_sum",
    "process_quit",
    "process_repair",
    "process_transport",
    "process_turn_data",
    "process_ungraceful_player_drop",
];

/// The kept digest's rows, `name -> (coverage records, handlers)`.
type Digest = std::collections::HashMap<String, (u64, Vec<String>)>;

fn parse(text: &str) -> Digest {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let names = f[4].split(',').filter(|h| !h.is_empty());
            let names = names.map(|h| h.split('@').next().unwrap().to_string());
            (
                f[1].to_string(),
                (f[2].parse().unwrap_or(0), names.collect()),
            )
        })
        .collect()
}

/// `(the first take of each entered handler, the takes the digest lacks)`.
/// **A take with no coverage is owed too** (item 5529): its log is gone or
/// was made without `cover=1`, and the 0 records it has say nothing about
/// what it enters.
fn table(takes: &[Take], digest: &Digest) -> (Vec<(String, String)>, Vec<String>) {
    let mut first = std::collections::BTreeMap::new();
    let mut owed = Vec::new();
    for t in takes {
        let Some((_, names)) = digest.get(&t.name).filter(|d| d.0 > 0) else {
            owed.push(t.name.clone());
            continue;
        };
        for h in names {
            first.entry(h.clone()).or_insert_with(|| t.name.clone());
        }
    }
    (first.into_iter().collect(), owed)
}

/// **The table is the takes' own** (item 5513): off the digest
/// `tools/trace/handlers.py` keeps of every scored take's coverage. A take
/// scored since the digest was written is red and names the command. The
/// digest stands for the logs, which are cold and are not read here.
#[test]
fn the_handlers_a_scored_game_enters_are_the_pinned_ones() {
    let golden = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("ron-golden");
    let Some(path) = crate::testenv::experiment(&golden, "order-handlers.tsv") else {
        eprintln!("skipping: no ~/ron-golden/order-handlers.tsv (tools/trace/handlers.py)");
        return;
    };
    let text = std::fs::read_to_string(path).unwrap();
    let digest = parse(&text);
    // The reader's known positive: run1668's minted `set_transport`.
    assert!(
        digest["run1668"]
            .1
            .iter()
            .any(|h| h == "process_set_transport"),
        "the digest is blind: run1668 enters process_set_transport"
    );
    let (entered, owed) = table(&scored_takes(), &digest);
    assert!(
        owed.is_empty(),
        "{} scored takes have no digest or no coverage in it ({}): write the list with RON_SCORED_TAKES=<file> on \
         `the_scored_takes_are_the_pins_own`, then `python3 tools/trace/handlers.py <file> --out \
         ~/ron-golden/order-handlers.tsv`",
        owed.len(),
        owed.join(", ")
    );
    let pinned: Vec<(String, String)> = ENTERED
        .iter()
        .map(|(h, t)| (h.to_string(), t.to_string()))
        .collect();
    assert_eq!(
        entered, pinned,
        "the entered handlers moved: re-pin ENTERED"
    );
    // Every name is the export's own, and stands on one list.
    let all: Vec<&str> = text
        .lines()
        .find_map(|l| l.strip_prefix("#handlers\t"))
        .expect("the digest names the handlers")
        .split(',')
        .collect();
    let mut both: Vec<&str> = ENTERED
        .iter()
        .map(|e| e.0)
        .chain(NEVER.iter().copied())
        .collect();
    both.sort_unstable();
    assert_eq!(both, all, "a handler on neither list, on both or misnamed");
    assert_eq!((ENTERED.len(), all.len()), (63, 83));
}

/// A take the digest holds without coverage, `-` for no log and `0` for a
/// log made at `cover=0`, is owed; one with it is not.
#[test]
fn a_take_without_coverage_is_owed() {
    let takes = ["1", "2", "3", "4"].map(|r| Take::run("a set", r));
    let row = |run: &str, n: &str, h: &str| format!("a set\t{run}\t{n}\t-\t{h}\n");
    let text =
        row("run1", "12", "process_halt@00949140") + &row("run2", "0", "") + &row("run3", "-", "");
    let (entered, owed) = table(&takes, &parse(&text));
    assert_eq!(entered, [("process_halt".into(), "run1".into())]);
    assert_eq!(owed, ["run2", "run3", "run4"]);
}

/// **Every take `held_orders` scores is a scored take** (the pass of
/// 2026-12-23): the runs its `scores_as_pinned` calls name, off its source.
/// run2866 and run2877 were scored from items 5537 and 5546 on and stood in
/// no list, so [`NEVER`] named eighteen handlers both of them enter.
#[test]
fn every_take_the_orders_files_are_scored_on_is_listed() {
    let source = include_str!("held_orders.rs");
    let runs: Vec<&str> = source
        .split("scores_as_pinned(")
        .skip(1)
        .filter_map(|call| call.split(')').next()?.split('"').nth(1))
        .filter(|word| word.starts_with("run"))
        .collect();
    assert!(runs.len() >= 2, "the scan is blind: {runs:?}");
    let takes = scored_takes();
    let missing: Vec<&&str> = runs
        .iter()
        .filter(|run| !takes.iter().any(|t| t.name == **run))
        .collect();
    assert!(missing.is_empty(), "scored and in no list: {missing:?}");
}
