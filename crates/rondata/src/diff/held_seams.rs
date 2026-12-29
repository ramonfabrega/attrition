//! **The seams the held-out games enter** (item 4580, DECISIONS 153 §10):
//! each battery's walks played again with the sim's `seam!` hooks counting
//! (`sim::core::seam`), and for each game every hook entered with its first state,
//! beside the game's first parting. A hook entered on or before the first
//! parting is a candidate cause; one entered after it can move only later
//! columns (item 4574's 3,673 fallback rounds, every one after its row's
//! first parting).
//!
//! Compiled only under `rondata`'s `seam-count` feature:
//!
//! ```text
//! zsh tools/check.sh test --release -p rondata --features seam-count -- held_seams
//! ```
//!
//! Each battery writes its table to `$RON_SEAMS_DIR/seams-<battery>.txt`
//! (outside git) and prints it; with the variable unset the directory is
//! item 4580's, `~/ron-data/lab-experiments/2026-11-23-item-4580`. **A pass
//! sets it to its own directory** (`docs/LOOP.md`, the pass's tenth act):
//! the pass of 2026-11-23 ran this unset and wrote the tip's tables over the
//! item's.
//!
//! **The orders rule's two files are walked too** (`count_orders`; the pass
//! of 2026-12-24): run2866's and run2877's, in no battery, so the table read
//! nothing of what a person's orders alone enter.
//!
//! **No gate builds the feature, so nothing here is held between passes.**
//! Eighteen landings after it landed the fallback's pin read 21 where the
//! tip fired 16, and the same run named row 133's first parting:
//! `sim::orders::jobs::computer_repair_explore` entered once, on state 1906,
//! where the units line parts on `order.type` 3 against 1.

use crate::diff::held_eighteenth::EIGHTEENTH;
use crate::diff::held_fortieth::FORTIETH;
use crate::diff::held_forty_fifth::FORTY_FIFTH;
use crate::diff::held_forty_first::FORTY_FIRST;
use crate::diff::held_forty_fourth::FORTY_FOURTH;
use crate::diff::held_forty_second::FORTY_SECOND;
use crate::diff::held_forty_sixth::FORTY_SIXTH;
use crate::diff::held_forty_third::FORTY_THIRD;
use crate::diff::held_nineteenth::NINETEENTH;
use crate::diff::held_orders::RULE_FILES;
use crate::diff::held_out::tests::paths;
use crate::diff::held_out::{
    Battery, EIGHTH, ELEVENTH, FIFTEENTH, FIFTH, FIRST, FOURTEENTH, FOURTH, NINTH, SECOND, SEVENTH,
    SIXTH, TENTH, THIRD, THIRTEENTH, TWELFTH,
};
use crate::diff::held_seventeenth::SEVENTEENTH;
use crate::diff::held_sixteenth::SIXTEENTH;
use crate::diff::held_thirtieth::THIRTIETH;
use crate::diff::held_thirty_eighth::THIRTY_EIGHTH;
use crate::diff::held_thirty_fifth::THIRTY_FIFTH;
use crate::diff::held_thirty_first::THIRTY_FIRST;
use crate::diff::held_thirty_fourth::THIRTY_FOURTH;
use crate::diff::held_thirty_ninth::THIRTY_NINTH;
use crate::diff::held_thirty_second::THIRTY_SECOND;
use crate::diff::held_thirty_seventh::THIRTY_SEVENTH;
use crate::diff::held_thirty_sixth::THIRTY_SIXTH;
use crate::diff::held_thirty_third::THIRTY_THIRD;
use crate::diff::held_twentieth::TWENTIETH;
use crate::diff::held_twenty_eighth::TWENTY_EIGHTH;
use crate::diff::held_twenty_fifth::TWENTY_FIFTH;
use crate::diff::held_twenty_first::TWENTY_FIRST;
use crate::diff::held_twenty_fourth::TWENTY_FOURTH;
use crate::diff::held_twenty_ninth::TWENTY_NINTH;
use crate::diff::held_twenty_second::TWENTY_SECOND;
use crate::diff::held_twenty_seventh::TWENTY_SEVENTH;
use crate::diff::held_twenty_sixth::TWENTY_SIXTH;
use crate::diff::held_twenty_third::TWENTY_THIRD;

/// `launch_point`'s fallback, the one seam counted at run time before this
/// item (items 4559, 4574): every key the held-out walks fired from the
/// figure's square has its row, so no walk enters it.
const LAUNCH_FALLBACK: &str = "sim::data::launch::fallback";

/// `pivot::offset_at` on a piece with no node: the turret bears from the
/// unit's point.
const NODELESS: &str = "sim::data::pivot::offset_at_unpinned";

/// One game's walk: its first parting (the earliest state any line parts
/// on, with the lines parting there) and every hook it entered.
struct Walk {
    row: usize,
    run: usize,
    states: u32,
    first: Option<(i32, Vec<&'static str>)>,
    entered: Vec<(&'static str, sim::core::seam::Entered)>,
}

fn walk_battery(b: &Battery) -> Option<Vec<Walk>> {
    let inst = crate::testenv::install()?;
    let mut out = Vec::new();
    for (k, held) in b.table.iter().enumerate() {
        let (Some(rcx), Some(take)) = paths(b, k) else {
            eprintln!(
                "skipping: row {} has no file or no run{} take",
                held.row,
                b.run_of(k)
            );
            continue;
        };
        let until = b.scores[k].as_ref().and_then(|p| p.last);
        out.push(walk_game(
            inst.root(),
            held.row,
            b.run_of(k),
            &rcx,
            &take,
            until,
        ));
    }
    Some(out)
}

/// One game played to `until` with the hooks counting.
fn walk_game(
    root: &std::path::Path,
    row: usize,
    run: usize,
    rcx: &std::path::Path,
    take: &std::path::Path,
    until: Option<i32>,
) -> Walk {
    sim::core::seam::start();
    let score = crate::checksum::playback::compare_until(root, rcx, take, until);
    let entered = sim::core::seam::take();
    let score = score.unwrap_or_else(|e| panic!("row {row} run{run}: {e}"));
    let earliest = score.first.iter().flatten().map(|f| f.0).min();
    let first = earliest.map(|s| {
        let lines = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter(|(_, f)| f.is_some_and(|f| f.0 == s))
            .map(|(l, _)| l.0)
            .collect();
        (s, lines)
    });
    Walk {
        row,
        run,
        states: score.states,
        first,
        entered,
    }
}

/// The table: per game, its first parting, then each hook by first state,
/// marked `<` when entered before the first parting, `=` on it, `>` after.
fn table(label: &str, walks: &[Walk]) -> String {
    let mut s = format!("# {label}: the seams each held-out walk entered (item 4580)\n");
    for w in walks {
        let parting = match &w.first {
            Some((st, lines)) => format!("first parting state {st} ({})", lines.join(", ")),
            None => "whole: no parting".to_string(),
        };
        let before = w
            .entered
            .iter()
            .filter(|(_, e)| w.first.as_ref().is_none_or(|(st, _)| e.first <= *st))
            .count();
        s += &format!(
            "\nrow {} run{}: {} states, {parting}; {} hooks entered, {before} on or before it\n",
            w.row,
            w.run,
            w.states,
            w.entered.len()
        );
        for (name, e) in &w.entered {
            let mark = match &w.first {
                Some((st, _)) if e.first < *st => '<',
                Some((st, _)) if e.first == *st => '=',
                Some(_) => '>',
                None => '<',
            };
            s += &format!("  {mark} {:>6} {:>10}  {name}\n", e.first, e.count);
        }
    }
    s
}

fn count_battery(b: &Battery, file: &str) -> Option<Vec<Walk>> {
    let walks = walk_battery(b)?;
    write_table(b.label, file, &walks);
    Some(walks)
}

/// The files of the human who gives every order (`held_orders`), which are
/// in no battery: each walked to its end as a row is, its run number
/// standing for the row it has not. A file or a take missing writes no
/// table, so `tools/seam_table.py` names `orders` as not walked.
fn count_orders(files: &[(usize, &str)], file: &str) -> Option<Vec<Walk>> {
    let inst = crate::testenv::install()?;
    let golden =
        std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("ron-golden");
    let mut walks = Vec::new();
    for &(run, name) in files {
        let rcx = crate::testenv::experiment(&golden.join("recordings"), name);
        let take = crate::testenv::experiment(&golden, &format!("run{run}/map-7/rontrace.log"));
        let (Some(rcx), Some(take)) = (rcx, take) else {
            eprintln!("skipping the orders files: no {name} or no run{run} take");
            return None;
        };
        walks.push(walk_game(inst.root(), run, run, &rcx, &take, None));
    }
    write_table("The orders files", file, &walks);
    Some(walks)
}

/// Prints a table and writes it to `$RON_SEAMS_DIR/seams-<file>.txt`.
fn write_table(label: &str, file: &str, walks: &[Walk]) {
    let text = table(label, walks);
    eprintln!("{text}");
    let dir = std::env::var_os("RON_SEAMS_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("ron-data/lab-experiments/2026-11-23-item-4580")
        });
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(dir.join(format!("seams-{file}.txt")), &text);
    }
}

/// How often a battery's walks entered `hook`, per row that entered it.
fn hook_rows(walks: &[Walk], hook: &str) -> Vec<(usize, u64)> {
    walks
        .iter()
        .filter_map(|w| {
            w.entered
                .iter()
                .find(|(n, _)| *n == hook)
                .map(|(_, e)| (w.row, e.count))
        })
        .collect()
}

/// **The comparison that can fail**: `launch_point`'s fallback rounds per
/// row, pinned. Item 4574 gave the sixth's 102 keys their rows and item
/// 4559 the first five's 53. The pass's probe on the same arm
/// (`~/ron-data/lab-experiments/2026-11-22-pass-third/fallback-by-row.txt`)
/// listed 3,673 rounds on the sixth before 4574: rows 33 (27), 73 (296),
/// 93 (3,165), 113 (53) and 133 (132). On the tree with 4574's rows
/// (`data/launch.rs` and `data/pivot.rs` as `93932dfd0` held them, the
/// hook laid on that `launch_point`) this counter reads the same five.
/// After them, one row still enters it: row 133, 21 rounds from state
/// 4370, past its first parting (956): keys no walk fired before 4574's
/// rows moved its later states (parked 4580a). **16 on `de60a62ee`** (the
/// pass of 2026-11-23): items 4585 and 4594 moved row 133's game past its
/// first parting, and the keys it fires there with it. **471 on
/// `2aa0b6b6d`** (item 4602): the SAM's wind and turret moved row 133's
/// game to a first parting on 2198, and its fallback rounds, all from
/// 3759, with it. **455 on `274d282e8`** (the pass of 2026-11-23, second):
/// items 4604 and 4607 moved the row to 2351. **The seventh, counted for
/// the first time on the same tip** (item 4600's six takes): rows 28 (41
/// rounds from state 4039), 48 (20 from 8334) and 88 (2,092 from 2793),
/// each past its row's first parting; item 4618 names their keys. **642
/// and (48, 20), (88, 991), (148, 143) on `86a8d3da3`** (the pass of
/// 2026-11-23, third): row 28 is whole (items 4626, 4630), row 88 keeps
/// 991 from state 2925 after item 4625's Carrack, row 148 is taken (item
/// 4611) and fires 143 from 10888, nine states past its first parting.
/// **(83, 50), 563 and (48, 21), (88, 1392), (148, 143) on `05ba34976`**
/// (the settlement of 2026-11-24, Astra's items 4641 to 4648): no first
/// parting moved but row 43's, and every count is past its row's: the
/// fifth's row 83 fires for the first time, 50 rounds from state 5714.
/// **None on item 4618's tree**: its 56 `BAYS` rows, the Albatross's two
/// `GUNS` and the Armed Caravan's pivot rows give every one of the 2,169
/// rounds a row; row 48's `pivot::offset_at_unpinned` (850 from 6555)
/// goes with the caravan's `NODES` row, and row 133 keeps 664 of its 673.
/// **(88, 9) on `f49417655`** (the pass of 2026-11-25, second): six
/// landings walked the seventh's row 88 from 3033 to 3717, and its walk
/// now fires nine rounds with no row from state 7769, 4,052 states past
/// its first parting. The same walk enters `pivot::offset_at_unpinned`
/// four times from 7754.
/// **(93, 1), (133, 2) and none on the seventh on `a4327900f`** (the
/// settlement of 2026-11-26, Astra's items 4649 to 4715 and 4573): no
/// first parting moved on the sixth or the seventh, and the walks past
/// them did. The sixth's row 93 fires one round with no row from state
/// 9644 and its row 133 two from 5030, 6,120 and 1,410 states past their
/// first partings; the seventh's row 88 fires none and no longer enters
/// the pivot's hook. Row 133 enters `pivot::offset_at_unpinned` 235
/// times from 3685, where it entered 385.
/// **(133, 1) and (88, 2) on `b34caacad`** (the pass of 2026-11-26):
/// fourteen landings walked rows 93, 133 and 83. Row 93 fires none, row
/// 133 one round from state 5548, 1,809 past its first parting, and the
/// seventh's row 88 two from 10553, 6,836 past its own. No open row
/// enters `pivot::offset_at_unpinned` (item 4656).
/// **None on any battery on `aad846fa0`** (the pass of 2026-11-27):
/// thirteen landings walked rows 53, 88, 133 and 83, and the walks past
/// their first partings no longer fire a piece with no row. The hooks an
/// open row enters and no whole row does are two, `merchant_fire_proj` on
/// the seventh's row 48 from 8322 and `attack_action_no_target` on its row
/// 88 from 10737, 2,715 and 6,169 states past their first partings
/// (`tools/seam_table.py`).
/// **(93, 1) on `3dd59d140`** (the pass of 2026-11-27, second): twelve
/// landings walked rows 83, 93 and 133. The sixth's row 93 fires one round
/// with no row from state 8746, 3,934 past its first parting on 4812; the
/// two hooks stand, row 88's now from 6266, 1,698 past its own.
/// **None on the sixth and (48, 4) on `2cc16a155`** (the pass of
/// 2026-11-28): twenty landings walked eight rows. Row 93 fires no such
/// round, and the seventh's row 48 fires four from state 9633, 992 past
/// its first parting on 8641. `merchant_fire_proj` on row 48 is entered
/// seven times from 8434, 207 states before that parting, by no whole
/// row (item 4794); row 88's hook stands from 10703, 5,818 past its own.
/// **(48, 9) on `6d5bab4b3`** (the pass of 2026-11-28, second): fifteen
/// landings walked five rows. Row 48 fires nine such rounds, the first on
/// state 11517, which is its first parting (ammo: `launch_x`, `launch_y`
/// and `sz` apart), so the row's leaf is a piece with no launch row (item
/// 4820). Row 88 enters `dead_zone_projection` once, on 11660, 6,770 past
/// its own parting on 4890.
/// **None on any battery** (item 4820): piece 6348's three launch rows,
/// the Armed Merchant's packed figure, take row 48's nine rounds, and its
/// first parting moves 11517 -> 11624 (units and builds, who=0's Citizen
/// and its building's `gather_from`). Row 48 enters seven hooks, all
/// before 11624, none on it.
/// **(88, 2) on `968484fde`** (the pass of 2026-11-29): seventeen row
/// landings walked five games and row 48 came whole. The seventh's row 88
/// fires two such rounds from state 10667, 5,714 past its first parting
/// on 4953, where its walk is no longer the original's. It is the one
/// hook an open row enters and no whole row does (`tools/seam_table.py`).
/// **None on `2bb2b54a2`** (the pass of 2026-11-29, second): twenty row
/// landings moved row 88's first parting to 6125 and its walk past it no
/// longer fires the two rounds. The fallback fires in no walk of the 56,
/// and the table lists no hook an open row enters alone.
/// **The eighth joined at the pass of 2026-12-01** (DECISIONS 168 §11),
/// as found on `b0958b853`'s rules: rows 58, 78 and 98 fire 128, 21 and
/// 1,656 such rounds, row 98's first on 3052, the state its ammo line
/// first parts on, and row 78's on 3892, the state after its first
/// parting. The keys are item 4925's (`docs/RECGAME.md` §17.4).
/// **None after item 4925**: piece 241's two guns, piece 214's five bays
/// and node −1 as `init_position`'s zero entry, 1,805 rounds → 0.
/// **The ninth as the pass of 2026-12-01, second, first ran it**
/// (DECISIONS 169 §3), on `1cdd5df4e`'s rules: item 4932 added its walk
/// with an empty row, and no gate builds this file's feature. Rows 26, 66
/// and 86 fire 20, 35 and 681 such rounds, row 26's first on 1684, the
/// state its ammo line first parts on, row 66's from 4385 and row 86's
/// from 4124. The keys are item 4946's (`docs/RECGAME.md` §18.1).
/// **(86, 1) after item 4946**: the Jet Fighter's two guns, the Leopard's
/// three bays, the Submarine's two tubes, and the India Carabineer read as
/// the Dragoon, 736 rounds → 1. Row 86 fires one round from state 9756,
/// 7,953 past its first parting on 1803; its key is not read (parked
/// 4946a). Row 66 no longer enters `pivot::offset_at_unpinned`.
/// **The ninth empty and the tenth's row 56 at the pass of 2026-12-02**
/// (DECISIONS 171 §2), on `f76758d86`'s rules: row 86's one round went
/// with item 4985's ammo step, and the tenth, walked whole for the first
/// time, fires 42 such rounds on row 56 from 4368, the state its ammo line
/// first parts on: piece 281 at start 4, (anim 12, node 1) 24 times, (anim
/// 11, node 0) 14 and (anim 10, node 1) 4. Item 4995 measured them, the
/// Brig's (`TypeIndex` 331, sea): 42 rounds → 0, and the fallback fires on
/// none of the ten batteries' walks.
///
/// **The thirteenth's row 57 at the pass of 2026-12-05** (DECISIONS 175
/// §4): six rounds, the first on 7536, the state its ammo line first parts
/// on (record 3's launch, ours (31509, 38291) against (31498, 38159)). The
/// battery was declared with an empty pin that no gate builds the feature
/// to hold; item 5056 measures the six.
///
/// **The nineteenth's row 80 at the pass of 2026-12-08** (DECISIONS 180
/// §9): two rounds, both on 3563, the state its ammo line first parts on
/// (record 6's launch, ours (32851, 62721, 36) against (32709, 62719,
/// 245), on run2276). Item 5126 declared the battery with an empty pin it
/// could not walk inside the runner's clock (parked 5126a); item 5134
/// measures the two.
///
/// **Item 5056: six rounds → 0.** All six are the Armed Caravan `2/32`'s
/// (`TypeIndex` 60, land) on piece 2122's `CHAR_ATTACKWALK` at start 12,
/// node 0, the key parked 5007b; run2031's packet answers it, and its
/// `pivot::RELEASES` row agrees with the original on every cell.
///
/// **Item 5134: two rounds → 0.** The first is who=7's Royal Mameluke
/// `7/28` (`TypeIndex` 198, land) on piece 148's `CHAR_ATTACKWALK` at start
/// 7, node 0, one of the two keys parked 4559a; run2283's packet (row 80
/// at logger frame 3562) stores both, and their `pivot::RELEASES` rows
/// agree with the original on every cell.
///
/// **The pass of 2026-12-23, the thirty-ninth as found: six rows fire it**,
/// 389 rounds. On rows 2026 to 2029 the first is 8 to 72 states past the
/// first parting; on each of those and on 2024 `pivot::offset_at_unpinned`
/// is first entered on the parting itself (`docs/RECGAME.md` §223.5).
///
/// **Item 5570: 389 rounds → 0.** Every one is the Armed Caravan's age-2
/// piece (4234, `TypeIndex` 60, land) on one of its eight
/// `CHAR_ATTACKWALK` keys, node 0, the last of its family parked 5007b;
/// run2906's packet stores all eight, and their `pivot::RELEASES` rows
/// agree with the original on every cell.
const FALLBACK: [(&str, &[(usize, u64)]); 47] = [
    ("first", &[]),
    ("second", &[]),
    ("third", &[]),
    ("fourth", &[]),
    ("fifth", &[]),
    ("sixth", &[]),
    ("seventh", &[]),
    ("eighth", &[]),
    ("ninth", &[]),
    ("tenth", &[]),
    ("eleventh", &[]),
    ("twelfth", &[]),
    ("thirteenth", &[]),
    ("fourteenth", &[]),
    ("fifteenth", &[]),
    ("sixteenth", &[]),
    ("seventeenth", &[]),
    ("eighteenth", &[]),
    ("nineteenth", &[]),
    ("twentieth", &[]),
    ("twenty-first", &[]),
    ("twenty-second", &[]),
    ("twenty-third", &[]),
    ("twenty-fourth", &[]),
    ("twenty-fifth", &[]),
    ("twenty-sixth", &[]),
    ("twenty-seventh", &[]),
    ("twenty-eighth", &[]),
    ("twenty-ninth", &[]),
    ("thirtieth", &[]),
    ("thirty-first", &[]),
    ("thirty-second", &[]),
    ("thirty-third", &[]),
    ("thirty-fourth", &[]),
    ("thirty-fifth", &[]),
    ("thirty-sixth", &[]),
    ("thirty-seventh", &[]),
    ("thirty-eighth", &[]),
    ("thirty-ninth", &[]),
    ("fortieth", &[]),
    ("forty-first", &[]),
    ("forty-second", &[]),
    ("forty-third", &[]),
    ("forty-fourth", &[]),
    ("forty-fifth", &[]),
    ("forty-sixth", &[]),
    ("orders", &[]),
];

/// The batteries whose walks bear a turret from a piece with no node, each
/// `(row, entries)`; a battery not listed enters the hook on no row. **None
/// on `2f37a6eb2`** (the pass of 2026-12-23, second): the pass before
/// counted 2,987 on six rows of the thirty-ninth, pieces 575 and 4234, and
/// item 5568 gave both their nodes.
const NODELESS_ROWS: &[(&str, &[(usize, u64)])] = &[];

/// Both hooks' rows, as [`FALLBACK`] and [`NODELESS_ROWS`] pin them. A
/// count that moved is re-pinned from the rows the failure prints.
fn seams_as_pinned(file: &str, walks: &[Walk]) {
    let of = |pins: &[(&str, &'static [(usize, u64)])]| {
        pins.iter().find(|(f, _)| *f == file).map(|(_, w)| *w)
    };
    let got = [LAUNCH_FALLBACK, NODELESS].map(|hook| (hook, hook_rows(walks, hook)));
    let want = [
        (LAUNCH_FALLBACK, of(&FALLBACK).expect("a pinned battery")),
        (NODELESS, of(NODELESS_ROWS).unwrap_or_default()),
    ]
    .map(|(hook, rows)| (hook, rows.to_vec()));
    assert_eq!(
        got, want,
        "{file}: the rows that enter each hook (row, entries)"
    );
}

#[test]
fn the_first_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FIRST, "first") {
        seams_as_pinned("first", &w);
    }
}

#[test]
fn the_second_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&SECOND, "second") {
        seams_as_pinned("second", &w);
    }
}

#[test]
fn the_third_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRD, "third") {
        seams_as_pinned("third", &w);
    }
}

#[test]
fn the_fourth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FOURTH, "fourth") {
        seams_as_pinned("fourth", &w);
    }
}

#[test]
fn the_fifth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FIFTH, "fifth") {
        seams_as_pinned("fifth", &w);
    }
}

#[test]
fn the_sixth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&SIXTH, "sixth") {
        seams_as_pinned("sixth", &w);
    }
}

/// The seventh joined at the pass of 2026-11-23, second (DECISIONS 155):
/// item 4600 pinned it as found and no walk of it had been counted.
#[test]
fn the_seventh_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&SEVENTH, "seventh") {
        seams_as_pinned("seventh", &w);
    }
}

/// The eighth joined at the pass of 2026-12-01 (DECISIONS 168 §11): item
/// 4886 pinned it as found, a tranche worked its rows, and the pass's seam
/// table read "56 walks, 0 open" with three of its rows open. It is the
/// second battery a declaration left out of this file, so a guard that no
/// feature gates now reads the file
/// (`held_out::tests::every_battery_has_its_seam_walk`).
#[test]
fn the_eighth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&EIGHTH, "eighth") {
        seams_as_pinned("eighth", &w);
    }
}

/// The ninth joined at its declaration (item 4923), before any take, so
/// the guard that reads this file holds on its first commit.
#[test]
fn the_ninth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&NINTH, "ninth") {
        seams_as_pinned("ninth", &w);
    }
}

/// The tenth joined at its declaration (item 4951), before any take, as
/// the ninth did.
#[test]
fn the_tenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TENTH, "tenth") {
        seams_as_pinned("tenth", &w);
    }
}

/// The eleventh joined at its declaration (item 4998), before any take, as
/// the tenth did.
#[test]
fn the_eleventh_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&ELEVENTH, "eleventh") {
        seams_as_pinned("eleventh", &w);
    }
}

/// The twelfth joined at its declaration (item 5019), before any take, as
/// the eleventh did.
#[test]
fn the_twelfth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWELFTH, "twelfth") {
        seams_as_pinned("twelfth", &w);
    }
}

/// The thirteenth joined at its declaration (item 5031), before any take,
/// as the twelfth did.
#[test]
fn the_thirteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTEENTH, "thirteenth") {
        seams_as_pinned("thirteenth", &w);
    }
}

/// The fourteenth joined at its declaration (item 5047), before any take,
/// as the thirteenth did.
#[test]
fn the_fourteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FOURTEENTH, "fourteenth") {
        seams_as_pinned("fourteenth", &w);
    }
}

/// The fifteenth joined at its declaration (item 5061), before any take,
/// as the fourteenth did.
#[test]
fn the_fifteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FIFTEENTH, "fifteenth") {
        seams_as_pinned("fifteenth", &w);
    }
}

/// The sixteenth joined when item 5093 made it a battery (DECISIONS 177
/// §2): it stood beside `BATTERIES` from its declaration (item 5080), and
/// the pass of 2026-12-06, second, walked no seam of its rows for that.
#[test]
fn the_sixteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&SIXTEENTH, "sixteenth") {
        seams_as_pinned("sixteenth", &w);
    }
}

/// The seventeenth, a battery from its declaration (item 5094; DECISIONS
/// 177 §7).
#[test]
fn the_seventeenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&SEVENTEENTH, "seventeenth") {
        seams_as_pinned("seventeenth", &w);
    }
}

/// The eighteenth, a battery from its declaration (item 5103; DECISIONS
/// 178 §5).
#[test]
fn the_eighteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&EIGHTEENTH, "eighteenth") {
        seams_as_pinned("eighteenth", &w);
    }
}

/// The nineteenth, a battery from its declaration (item 5126; DECISIONS
/// 179 §4).
#[test]
fn the_nineteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&NINETEENTH, "nineteenth") {
        seams_as_pinned("nineteenth", &w);
    }
}

/// The twentieth, a battery from its declaration (item 5145; DECISIONS
/// 179 §4).
#[test]
fn the_twentieth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTIETH, "twentieth") {
        seams_as_pinned("twentieth", &w);
    }
}

/// The twenty-first, a battery from its declaration (item 5178; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_first_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_FIRST, "twenty-first") {
        seams_as_pinned("twenty-first", &w);
    }
}

/// The twenty-second, a battery from its declaration (item 5198; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_second_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_SECOND, "twenty-second") {
        seams_as_pinned("twenty-second", &w);
    }
}

/// The twenty-third, a battery from its declaration (item 5212; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_third_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_THIRD, "twenty-third") {
        seams_as_pinned("twenty-third", &w);
    }
}

/// The twenty-fourth, a battery from its declaration (item 5218; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_fourth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_FOURTH, "twenty-fourth") {
        seams_as_pinned("twenty-fourth", &w);
    }
}

/// The twenty-fifth, a battery from its declaration (item 5230; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_fifth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_FIFTH, "twenty-fifth") {
        seams_as_pinned("twenty-fifth", &w);
    }
}

/// The twenty-sixth, a battery from its declaration (item 5241; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_sixth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_SIXTH, "twenty-sixth") {
        seams_as_pinned("twenty-sixth", &w);
    }
}

/// The twenty-seventh, a battery from its declaration (item 5245; DECISIONS
/// 179 §4).
#[test]
fn the_twenty_seventh_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_SEVENTH, "twenty-seventh") {
        seams_as_pinned("twenty-seventh", &w);
    }
}

/// The twenty-eighth, a battery from its declaration (item 5256; DECISIONS
/// 179 §4), its human fighting.
#[test]
fn the_twenty_eighth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_EIGHTH, "twenty-eighth") {
        seams_as_pinned("twenty-eighth", &w);
    }
}

/// The twenty-ninth, a battery from its declaration (item 5272; DECISIONS
/// 179 §4, 188 §3), its human fighting from round 1.
#[test]
fn the_twenty_ninth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&TWENTY_NINTH, "twenty-ninth") {
        seams_as_pinned("twenty-ninth", &w);
    }
}

/// The thirtieth, a battery from its declaration (item 5288; DECISIONS
/// 179 §4, 188 §3, 189 §1), on the twenty-ninth's recipe.
#[test]
fn the_thirtieth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTIETH, "thirtieth") {
        seams_as_pinned("thirtieth", &w);
    }
}

/// The thirty-first, a battery from its declaration (item 5300; DECISIONS
/// 179 §4, 188 §3, 189 §1), on the twenty-ninth's recipe.
#[test]
fn the_thirty_first_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_FIRST, "thirty-first") {
        seams_as_pinned("thirty-first", &w);
    }
}

/// The thirty-second, a battery from its declaration (item 5350; DECISIONS
/// 196 §4), the lister's eight on the thirty-first's recipe.
#[test]
fn the_thirty_second_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_SECOND, "thirty-second") {
        seams_as_pinned("thirty-second", &w);
    }
}

/// The thirty-third, a battery from its declaration (item 5377; DECISIONS
/// 197 §3, §4), residue 9 on the thirty-first's recipe.
#[test]
fn the_thirty_third_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_THIRD, "thirty-third") {
        seams_as_pinned("thirty-third", &w);
    }
}

/// The thirty-fourth, a battery from its declaration (item 5402; DECISIONS
/// 198 §4, 200 §2), the lister's eight on the thirty-first's recipe.
#[test]
fn the_thirty_fourth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_FOURTH, "thirty-fourth") {
        seams_as_pinned("thirty-fourth", &w);
    }
}

/// The thirty-fifth, a battery from its declaration (item 5425; DECISIONS
/// 201 §4), eight of the value sweep's values on the thirty-first's recipe.
#[test]
fn the_thirty_fifth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_FIFTH, "thirty-fifth") {
        seams_as_pinned("thirty-fifth", &w);
    }
}

/// The thirty-sixth, a battery from its declaration (item 5476; DECISIONS
/// 205 §2), each end arm under its own `VICTORY` on the thirty-fifth's
/// recipe.
#[test]
fn the_thirty_sixth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_SIXTH, "thirty-sixth") {
        seams_as_pinned("thirty-sixth", &w);
    }
}

/// The thirty-seventh, a battery from its declaration (item 5504), the ways of
/// the end arms no game had fired, on the thirty-sixth's recipe.
#[test]
fn the_thirty_seventh_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_SEVENTH, "thirty-seventh") {
        seams_as_pinned("thirty-seventh", &w);
    }
}

/// The thirty-eighth, a battery from its declaration (item 5521): the ends no
/// closed game had fired, two of its humans new.
#[test]
fn the_thirty_eighth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_EIGHTH, "thirty-eighth") {
        seams_as_pinned("thirty-eighth", &w);
    }
}

/// The thirty-ninth, a battery from its declaration (item 5531): the human who
/// gives every order, on eight lobbies.
#[test]
fn the_thirty_ninth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&THIRTY_NINTH, "thirty-ninth") {
        seams_as_pinned("thirty-ninth", &w);
    }
}

/// The fortieth, a battery from its declaration (item 5594): the human who
/// gives every order and breaks with their ally, two lobbies of the
/// assassin's rule among the eight.
#[test]
fn the_fortieth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTIETH, "fortieth") {
        seams_as_pinned("fortieth", &w);
    }
}

/// The forty-first, a battery from its declaration (item 5622): the fortieth's
/// human on lobbies of `REVEAL_MAP` 0, `TEAM_STYLE` 7, `DIFFICULTY` 3 to 5 and a
/// World Government held.
#[test]
fn the_forty_first_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_FIRST, "forty-first") {
        seams_as_pinned("forty-first", &w);
    }
}

/// The forty-second, a battery from its declaration (item 5649): that human
/// with orders at the head and the end of a queue, the purse's cheats and the
/// window's five.
#[test]
fn the_forty_second_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_SECOND, "forty-second") {
        seams_as_pinned("forty-second", &w);
    }
}

/// The forty-third, a battery from its declaration (item 5671): that human
/// with captains in an ally's capital, a city razed over a site, the score's
/// lead and an Entrench abroad.
#[test]
fn the_forty_third_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_THIRD, "forty-third") {
        seams_as_pinned("forty-third", &w);
    }
}

/// The forty-fourth, a battery from its declaration (item 5691): that human
/// with a city closed over a site, the score's lead at peace, Science typed down
/// and a captor an age ahead.
#[test]
fn the_forty_fourth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_FOURTH, "forty-fourth") {
        seams_as_pinned("forty-fourth", &w);
    }
}

/// The forty-fifth, a battery from its declaration (item 5709): that human
/// with a patrol of nine points, an `attack` that spares a Spy, a level typed to
/// its floor and a Disband of a Library and of a Farm just taken.
#[test]
fn the_forty_fifth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_FIFTH, "forty-fifth") {
        seams_as_pinned("forty-fifth", &w);
    }
}

/// The forty-sixth, a battery from its declaration (item 5726): that human
/// with a Recall at a number taken again, a move's `disembark` byte, a `come_out`
/// ashore and a Spanish computer's level typed down.
#[test]
fn the_forty_sixth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FORTY_SIXTH, "forty-sixth") {
        seams_as_pinned("forty-sixth", &w);
    }
}

/// The orders rule's two files, `held_orders::RULE_FILES` (the pass of
/// 2026-12-24).
#[test]
fn the_orders_files_walks_list_the_seams_they_enter() {
    if let Some(w) = count_orders(&RULE_FILES, "orders") {
        seams_as_pinned("orders", &w);
    }
}
