//! **The order arms a scored game enters** (item 5513, `docs/RECGAME.md`
//! §214): of the original's 83 `CommandPackage::process_*` handlers, the
//! ones the take of a game scored on the twelve state checksums enters.
//!
//! [`scored_takes`] is the denominator, off the constants that pin the
//! scores and never a list kept by hand. `tools/trace/handlers.py` reads
//! each take's log, warm or cold, for the handlers' coverage records.

use super::held_fought::FOUGHT_RUN;
use super::held_orders::RULE_RUNS;
use super::held_out::{BATTERIES, Battery, FirstScore, folded};
use super::held_thirty_fourth::{VALUE_FOUND, value_run};
use super::held_thirty_third::{SWEEP_FOUND, SWEEP_ROWS, sweep_run};
use super::recording_orders::{ORDERS, SCORES_ORDERS};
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

/// The kept digest's text; `None`, said on stderr, on a machine without it.
fn digest_text() -> Option<String> {
    let golden = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("ron-golden");
    let Some(path) = crate::testenv::experiment(&golden, "order-handlers.tsv") else {
        eprintln!("skipping: no ~/ron-golden/order-handlers.tsv (tools/trace/handlers.py)");
        return None;
    };
    Some(std::fs::read_to_string(path).unwrap())
}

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
    let Some(text) = digest_text() else {
        return;
    };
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

/// Each handler a take of the original's enters, with the state its package
/// lands on. The digest's frame is the trace's, one behind the package's own:
/// a package of frame 0 is `@-1`, run2866's first `patrol`, of 2,500, is
/// `@2499` (`held_orders`' acts).
fn lands(text: &str) -> std::collections::HashMap<String, Vec<(String, i32)>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let of = |h: &str| {
                let (name, at) = h.split_once('@').expect("a handler and its frame");
                (name.to_string(), at.parse::<i32>().unwrap() + 1)
            };
            let got = f[4].split(',').filter(|h| !h.is_empty()).map(of);
            (f[1].to_string(), got.collect())
        })
        .collect()
}

/// The states the rule's two files first parted on **as found**
/// (`docs/RECGAME.md` §215): run2866 on `leaders`, run2877 on `units`.
const RULE_FOUND: [i32; 2] = [1_721, 2_501];

/// **Each scored take that has a found column, with the first state it parted
/// on as found**; `None` is a take whole as found, whose bound is its last
/// state. In [`scored_takes`]' order. Left out, since no pin holds what they
/// first parted on: the headline's eight outside the batteries, the kept game,
/// the fought game, the demand's first file, the order files' lockstep takes
/// and the starts by size, scored on one state.
///
/// With `now`, the state each parts on today: the pins' second column, and no
/// parting on the rule's two files. A sweep has its found words alone.
fn partings(now: bool) -> Vec<(String, Option<i32>)> {
    let first = |p: &FirstScore| {
        let score = p.moved.as_ref().filter(|_| now).unwrap_or(&p.found);
        score.first.iter().map(|f| f.1.0).min()
    };
    let mut found = std::collections::HashMap::new();
    for b in folded().into_iter().chain(BATTERIES.iter().copied()) {
        for (k, p) in b.scores.iter().enumerate() {
            if let Some(p) = p {
                found.insert(format!("run{}", b.run_of(k)), first(p));
            }
        }
    }
    for (o, p) in ORDERS.iter().zip(&SCORES_ORDERS) {
        if let Some(p) = p {
            found.insert(format!("run{}", o.sums), first(p));
        }
    }
    // A sweep's words: `whole`, or `units 137, builds 135, …`.
    let words = |w: &str| {
        let at = |line: &str| line.rsplit(' ').next().unwrap().parse::<i32>().unwrap();
        (w != "whole").then(|| w.split(", ").map(at).min().unwrap())
    };
    for (k, w) in SWEEP_FOUND.iter().enumerate() {
        if let Some(w) = w {
            found.insert(format!("run{}", sweep_run(k)), words(w));
        }
    }
    for (k, w) in VALUE_FOUND.iter().enumerate() {
        if let Some(w) = w.filter(|w| !w.contains("refused")) {
            found.insert(format!("run{}", value_run(k)), words(w));
        }
    }
    for (run, at) in RULE_RUNS.iter().zip(RULE_FOUND) {
        found.insert(format!("run{run}"), (!now).then_some(at));
    }
    let takes = scored_takes().into_iter();
    takes
        .filter_map(|t| found.get(&t.name).map(|f| (t.name.clone(), *f)))
        .collect()
}

/// **The kinds of order a scored game enters before its first parting, as
/// found** (item 5580, `docs/RECGAME.md` §229): the handler, the takes whose
/// original enters it on a state our walk still agreed on, the takes that
/// enter it at all, and the first take of the former. The takes are
/// [`partings`]'; the entry is the original's coverage and never our
/// stream's. A found column is never re-pinned, so a row moves with a new take
/// alone.
///
/// **60 of the 61 as found; 61 today.** `set_transport`, on two files that
/// parted on 6,861, is entered on 6,910. `camera` and `player_speed`, the
/// other two of the 63, stand on the sample alone, which has no found column.
/// The state a package lands on is the last that can say nothing of it: on
/// seven takes a kind's first package lands on the state just ahead of the
/// parting, and for `cheat_zero_buckets` (run2977) no other take is a witness.
pub(super) const BEFORE: &[(&str, usize, usize, &str)] = &[
    ("process_accept", 50, 65, "run2890"),
    ("process_alarm", 47, 66, "run2890"),
    ("process_all", 595, 606, "run1700"),
    ("process_attack", 311, 333, "run1901"),
    ("process_attack_ground", 50, 63, "run2890"),
    ("process_build", 349, 356, "run1788"),
    ("process_buildmask", 161, 243, "run1901"),
    ("process_buy", 245, 306, "run1901"),
    ("process_chat", 283, 327, "run1901"),
    ("process_chat_set", 59, 64, "run2890"),
    ("process_cheat_ai_toggle", 142, 226, "run1901"),
    ("process_cheat_increase_buckets", 8, 9, "run2976"),
    ("process_cheat_view_all", 2, 2, "run2978"),
    ("process_cheat_zero_buckets", 1, 2, "run2977"),
    ("process_city_gather", 229, 295, "run1901"),
    ("process_clear_all", 58, 60, "run2890"),
    ("process_clear_tributes", 58, 60, "run2890"),
    ("process_come_out", 11, 11, "run3059"),
    ("process_declare", 51, 59, "run2890"),
    ("process_demand_tribute", 58, 60, "run2890"),
    ("process_disband", 138, 221, "run1901"),
    ("process_eject_all", 31, 62, "run2890"),
    ("process_flight", 40, 60, "run2890"),
    ("process_follow", 307, 332, "run1901"),
    ("process_form", 46, 65, "run2890"),
    ("process_garrison", 169, 251, "run1901"),
    ("process_gather", 327, 338, "run1901"),
    ("process_gather_point", 293, 331, "run1901"),
    ("process_group", 349, 357, "run1788"),
    ("process_guard", 2, 7, "run2978"),
    ("process_halt", 46, 65, "run2890"),
    ("process_hotkey", 174, 255, "run1901"),
    ("process_launch_patrol", 40, 60, "run2890"),
    ("process_leader_options", 595, 606, "run1700"),
    ("process_move_to", 349, 356, "run1788"),
    ("process_patrol", 48, 65, "run2890"),
    ("process_pause", 261, 322, "run1901"),
    ("process_ping", 54, 62, "run2890"),
    ("process_propose_attack", 45, 64, "run2890"),
    ("process_queue_up", 349, 356, "run1788"),
    ("process_recall", 47, 66, "run2890"),
    ("process_reject", 46, 65, "run2890"),
    ("process_rename_city", 186, 262, "run1901"),
    ("process_resign", 1, 1, "run2865"),
    ("process_scramble", 37, 58, "run2890"),
    ("process_sell", 245, 306, "run1901"),
    ("process_set_transport", 0, 2, "-"),
    ("process_siege_attack", 34, 55, "run2890"),
    ("process_speed_down", 2, 2, "run2978"),
    ("process_speed_set", 2, 2, "run2978"),
    ("process_speed_up", 2, 2, "run2978"),
    ("process_spell", 59, 64, "run2890"),
    ("process_spline", 2, 2, "run2978"),
    ("process_stance", 147, 233, "run1901"),
    ("process_stop_spell", 59, 64, "run2890"),
    ("process_swarm_around", 27, 27, "run2974"),
    ("process_trade", 42, 61, "run2891"),
    ("process_treaty", 62, 66, "run2890"),
    ("process_tribute", 50, 65, "run2890"),
    ("process_unitmask", 127, 213, "run1901"),
    ("process_unqueue", 210, 284, "run1901"),
];

/// `(handler, before, at all, first take before)` a handler, off the takes'
/// bounds and the digest.
fn before(
    bounds: &[(String, Option<i32>)],
    lands: &std::collections::HashMap<String, Vec<(String, i32)>>,
) -> Vec<(String, usize, usize, String)> {
    let mut out = std::collections::BTreeMap::new();
    for (run, parting) in bounds {
        for (h, at) in &lands[run] {
            let e = out.entry(h.clone()).or_insert((0, 0, String::from("-")));
            e.1 += 1;
            if parting.is_none_or(|p| *at < p) {
                e.0 += 1;
                if e.0 == 1 {
                    e.2.clone_from(run);
                }
            }
        }
    }
    out.into_iter().map(|(h, e)| (h, e.0, e.1, e.2)).collect()
}

/// **[`BEFORE`] is the takes' own.** `RON_KINDS_BEFORE=<file>` writes the
/// table a take a line: the take, its found parting (`-` where whole), the
/// handlers entered before it and those entered only from it on, each with the
/// state its first package lands on.
#[test]
fn the_kinds_entered_before_a_first_parting_are_the_pinned_ones() {
    let Some(text) = digest_text() else {
        return;
    };
    let lands = lands(&text);
    let bounds = partings(false);
    if let Some(out) = std::env::var_os("RON_KINDS_BEFORE") {
        let line = |(run, parting): &(String, Option<i32>)| {
            let side = |before: bool| {
                let on = |l: &&(String, i32)| parting.is_none_or(|p| l.1 < p) == before;
                let all = lands[run].iter().filter(on);
                let all: Vec<String> = all.map(|(h, at)| format!("{h}@{at}")).collect();
                all.join(",")
            };
            let at = parting.map_or("-".into(), |p| p.to_string());
            format!("{run}\t{at}\t{}\t{}\n", side(true), side(false))
        };
        std::fs::write(out, bounds.iter().map(line).collect::<String>()).unwrap();
    }
    let got = before(&bounds, &lands);
    for (h, n, of, first) in &got {
        println!("    ({h:?}, {n}, {of}, {first:?}),");
    }
    let parted = bounds.iter().filter(|b| b.1.is_some()).count();
    let kinds = |got: &[(String, usize, usize, String)]| got.iter().filter(|g| g.1 > 0).count();
    let now = kinds(&before(&partings(true), &lands));
    println!(
        "{} kinds as found and {now} now, of {}; {parted} of {} takes parted as found",
        kinds(&got),
        got.len(),
        bounds.len()
    );
    let pinned = BEFORE.iter().map(|b| (b.0.into(), b.1, b.2, b.3.into()));
    assert_eq!(got, pinned.collect::<Vec<_>>(), "re-pin BEFORE");
    assert_eq!((kinds(&got), now, got.len()), (60, 61, 61));
}

/// **What is wrong with a battery's count of handlers, off the original's
/// coverage of its own takes** (item 5580): each of `kinds` is entered on
/// `least` of them or more, and they enter `count` handlers between them. A
/// handler counts for a take where its first package lands ahead of the state
/// the take parts on today. The arms tests used to add their kinds to
/// [`ENTERED`], which holds them, and compare the length with itself.
///
/// Nothing is asked of a battery with no take yet, or with no digest on disk.
pub(super) fn own_takes_enter(
    b: &Battery,
    kinds: &[&str],
    least: usize,
    count: usize,
) -> Vec<String> {
    let own: Vec<String> = (0..b.table.len())
        .filter(|&k| b.scores[k].is_some())
        .map(|k| format!("run{}", b.run_of(k)))
        .collect();
    if own.is_empty() {
        return Vec::new();
    }
    let mut bounds = partings(true);
    bounds.retain(|t| own.contains(&t.0));
    assert_eq!(bounds.len(), own.len(), "{}: a take has no pin", b.label);
    takes_enter(&bounds, kinds, least, count)
}

/// [`own_takes_enter`] on takes whose first partings are given, a walk's row's
/// (`walk::reader`): `bounds` is each take and the state it parts on, `None` whole.
/// **A take the digest has no line of is wrong**, not passed over.
pub(super) fn takes_enter(
    bounds: &[(String, Option<i32>)],
    kinds: &[&str],
    least: usize,
    count: usize,
) -> Vec<String> {
    let Some(text) = digest_text() else {
        return Vec::new();
    };
    let lands = lands(&text);
    let gone = bounds.iter().filter(|b| !lands.contains_key(&b.0));
    let gone: Vec<String> = gone
        .map(|b| format!("order-handlers.tsv has no line of {}", b.0))
        .collect();
    match gone.is_empty() {
        true => short(&before(bounds, &lands), kinds, least, count),
        false => gone,
    }
}

/// [`own_takes_enter`]'s verdict on the takes' rows, [`before`]'s.
fn short(
    got: &[(String, usize, usize, String)],
    kinds: &[&str],
    least: usize,
    count: usize,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for kind in kinds {
        let name = format!("process_{}", kind.split(' ').next().expect("a name"));
        let n = got.iter().find(|g| g.0 == name).map_or(0, |g| g.1);
        if n < least {
            wrong.push(format!("the original enters {name} on {n} of the takes"));
        }
    }
    let entered = got.iter().filter(|g| g.1 > 0).count();
    println!("HANDLERS {entered}");
    if entered != count {
        wrong.push(format!("the takes enter {entered} handlers, not {count}"));
    }
    wrong
}

/// A kind entered on one take of two, one entered past its take's parting and
/// one entered nowhere are each short, and so is a count that moved.
#[test]
fn a_kind_its_takes_do_not_enter_is_short() {
    let text = "s\trun1\t9\t-\tprocess_halt@4,process_form@4\ns\trun2\t9\t-\tprocess_halt@9\n";
    let rows = |parting| {
        before(
            &[("run1".into(), None), ("run2".into(), parting)],
            &lands(text),
        )
    };
    let whole = rows(None);
    assert!(short(&whole, &["halt", "halt at the head"], 2, 2).is_empty());
    assert_eq!(short(&whole, &["form"], 2, 2).len(), 1);
    assert_eq!(short(&whole, &["speed_up"], 1, 2).len(), 1);
    assert_eq!(short(&whole, &["halt"], 2, 3).len(), 1);
    assert_eq!(short(&rows(Some(10)), &["halt"], 2, 2).len(), 1);
    assert!(short(&rows(Some(11)), &["halt"], 2, 2).is_empty());
}
