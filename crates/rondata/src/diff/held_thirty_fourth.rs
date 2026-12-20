//! **Parity held out, thirty-fourth** (item 5383; DECISIONS 198 §4;
//! `docs/RECGAME.md` §196): a sweep of the setting values no declared game
//! holds, then the lister's eight.
//!
//! The thirty-third's start sweep took every rule lobby no battery had
//! declared at the Huge size to state 254, and found the one start that
//! placed nothing (row 22, map 19) in 40 s a take. Its lobbies were whole
//! lobbies, so a value they never hold was never asked. The thirty-fourth
//! opens on **every value the page offers that no declared game holds**,
//! one lobby a value: the start sweep's row 9 (whole there) on the Huge map
//! with eight seats and that one value set, taken to state 254 with no order
//! but the leader's. Its line is the lobbies whole there, and each parting
//! is an item.
//!
//! The values are those of the lister's dimensions (item 5317's: the map,
//! both ages, the difficulty, each rule key the page offers, the human's
//! nation and a computer's), each over the entries the install's
//! `rules.xml` offers ([`Roster::entries`](crate::lobby::Roster::entries))
//! or its nations. A computer's nation takes the first added seat. A
//! human's nation takes seat 0 of the same base page, by the client's
//! `--nation 0=TRIBE` (item 5406; item 5383 left the 22 out, the client
//! then having no flag that set the human's tribe).

/// **The sweep's values**, in the lister's order (its dimensions as
/// [`super::held_thirty_second`]'s `settings` names them, each value
/// ascending): every value the page offers that none of the 264 games the
/// 33 batteries declare holds, less [`VALUE_LEFT_OUT`]. The setting's
/// `--set` name, or `human`/`computer` for a nation. The 22 human nations
/// from [`VALUE_HUMAN0`] are item 5406's.
pub(crate) const VALUE_SWEEP: [(&str, u8); 170] = [
    ("MAP_STYLE", 0),
    ("MAP_STYLE", 1),
    ("MAP_STYLE", 2),
    ("MAP_STYLE", 3),
    ("MAP_STYLE", 4),
    ("MAP_STYLE", 5),
    ("MAP_STYLE", 19),
    ("STARTING_TECHNOLOGY", 9),
    ("ENDING_TECHNOLOGY", 8),
    ("GAME_SPEED", 0),
    ("GAME_SPEED", 1),
    ("GAME_SPEED", 3),
    ("GAME_SPEED", 4),
    ("GAME_RULES", 2),
    ("GAME_RULES", 3),
    ("GAME_RULES", 4),
    ("GAME_RULES", 5),
    ("GAME_RULES", 6),
    ("GAME_RULES", 7),
    ("GAME_RULES", 8),
    ("GAME_RULES", 9),
    ("GAME_RULES", 11),
    ("STARTING_TOWN", 0),
    ("STARTING_TOWN", 1),
    ("STARTING_TOWN", 3),
    ("STARTING_RESOURCES", 0),
    ("STARTING_RESOURCES", 2),
    ("STARTING_RESOURCES", 3),
    ("STARTING_RESOURCES", 4),
    ("STARTING_RESOURCES", 5),
    ("STARTING_RESOURCES", 6),
    ("STARTING_RESOURCES", 8),
    ("STARTING_RESOURCES", 9),
    ("STARTING_RESOURCES", 10),
    ("STARTING_RESOURCES", 11),
    ("STARTING_RESOURCES", 12),
    ("STARTING_RESOURCES2", 0),
    ("STARTING_RESOURCES2", 2),
    ("STARTING_RESOURCES2", 3),
    ("STARTING_RESOURCES2", 4),
    ("TECH_COST", 0),
    ("TECH_COST", 1),
    ("TECH_COST", 2),
    ("TECH_COST", 4),
    ("TECH_COST", 5),
    ("TECH_COST", 6),
    ("TECH_COST", 7),
    ("TECH_COST", 8),
    ("REVEAL_MAP", 0),
    ("REVEAL_MAP", 2),
    ("POP_LIMIT", 0),
    ("POP_LIMIT", 1),
    ("POP_LIMIT", 2),
    ("POP_LIMIT", 3),
    ("POP_LIMIT", 4),
    ("RUSH_RULES", 1),
    ("RUSH_RULES", 2),
    ("RUSH_RULES", 3),
    ("RUSH_RULES", 4),
    ("RUSH_RULES", 5),
    ("RUSH_RULES", 6),
    ("RUSH_RULES", 7),
    ("RUSH_RULES", 8),
    ("RUSH_RULES", 9),
    ("RUSH_RULES", 11),
    ("RUSH_RULES", 12),
    ("RUSH_RULES", 13),
    ("RUSH_RULES", 14),
    ("CANNON_TIMES", 1),
    ("CANNON_TIMES", 2),
    ("CANNON_TIMES", 3),
    ("CANNON_TIMES", 4),
    ("STARTING_TECHNOLOGY2", 0),
    ("STARTING_TECHNOLOGY2", 2),
    ("STARTING_TECHNOLOGY2", 3),
    ("STARTING_TECHNOLOGY2", 4),
    ("ELIMINATION", 0),
    ("ELIMINATION", 2),
    ("ELIMINATION", 3),
    ("VICTORY", 1),
    ("VICTORY", 2),
    ("VICTORY", 3),
    ("VICTORY", 4),
    ("VICTORY", 5),
    ("VICTORY", 6),
    ("VICTORY", 7),
    ("VICTORY", 8),
    ("VICTORY", 9),
    ("VICTORY", 10),
    ("WONDERWIN", 0),
    ("WONDERWIN", 1),
    ("WONDERWIN", 2),
    ("WONDERWIN", 3),
    ("WONDERWIN", 4),
    ("WONDERWIN", 6),
    ("WONDERWIN", 7),
    ("WONDERWIN", 8),
    ("WONDERWIN", 9),
    ("WONDERWIN", 10),
    ("WONDERWIN", 11),
    ("WONDERWIN", 12),
    ("SCORE_GOAL", 0),
    ("SCORE_GOAL", 1),
    ("SCORE_GOAL", 2),
    ("SCORE_GOAL", 3),
    ("SCORE_GOAL", 5),
    ("SCORE_GOAL", 6),
    ("SCORE_GOAL", 7),
    ("SCORE_GOAL", 8),
    ("SCORE_GOAL", 9),
    ("SCORE_GOAL", 10),
    ("SCORE_GOAL", 11),
    ("POPWIN", 0),
    ("POPWIN", 1),
    ("POPWIN", 2),
    ("POPWIN", 3),
    ("POPWIN", 4),
    ("POPWIN", 5),
    ("POPWIN", 6),
    ("POPWIN", 7),
    ("POPWIN", 9),
    ("POPWIN", 10),
    ("POPWIN", 11),
    ("POPWIN", 12),
    ("TIME_LIMIT", 0),
    ("TIME_LIMIT", 2),
    ("TIME_LIMIT", 3),
    ("TIME_LIMIT", 4),
    ("TIME_LIMIT", 5),
    ("TIME_LIMIT", 6),
    ("TIME_LIMIT", 7),
    ("TIME_LIMIT", 8),
    ("CHAIRS", 0),
    ("CHAIRS", 1),
    ("CHAIRS", 2),
    ("CHAIRS", 4),
    ("CHAIRS", 5),
    ("CHAIRS", 6),
    ("CHAIRS", 7),
    ("ECONWIN", 0),
    ("ECONWIN", 1),
    ("ECONWIN", 3),
    ("ECONWIN", 4),
    ("ECONWIN", 5),
    ("ECONWIN", 6),
    ("ECONWIN", 7),
    ("ECONWIN", 8),
    ("computer", 4),
    ("human", 0),
    ("human", 1),
    ("human", 2),
    ("human", 3),
    ("human", 5),
    ("human", 6),
    ("human", 7),
    ("human", 8),
    ("human", 9),
    ("human", 10),
    ("human", 12),
    ("human", 13),
    ("human", 14),
    ("human", 15),
    ("human", 16),
    ("human", 17),
    ("human", 18),
    ("human", 19),
    ("human", 20),
    ("human", 21),
    ("human", 22),
    ("human", 23),
];

/// **The first human nation's index** in [`VALUE_SWEEP`] (item 5406).
pub(crate) const VALUE_HUMAN0: usize = 148;

/// **The values the sweep leaves out, each with its reason**: `GAME_RULES`
/// 10 (Scenario) stalls the original before frame 0 (the night survey's
/// s029 and s114, `tools/survey.py`'s `STALLS`). The 22 human nations
/// item 5383 left out here are swept since item 5406.
pub(crate) const VALUE_LEFT_OUT: [(&str, u8, &str); 1] =
    [("GAME_RULES", 10, "stalls the original before frame 0")];

/// **The base page**: the start sweep's row 9 (`gamelog-run1012`, Great
/// Lakes, Dutch, `DIFFICULTY` 4), whole through state 254 (run2542).
pub(crate) const VALUE_BASE_ROW: usize = 9;

/// **The sweep's files close on state 254**, as the start sweep's.
#[cfg(test)]
pub(crate) const VALUE_LAST: i32 = 254;

/// **The sweep's first run**: value `k` is taken as run
/// `value_run(k)` (runs 2603 on are item 5383's, granted by the driver).
#[cfg(test)]
pub(crate) const VALUE_RUN0: usize = 2603;

/// **The human nations' first run** (item 5406): value
/// [`VALUE_HUMAN0`]` + i` is taken as run `VALUE_HUMAN_RUN0 + i`, runs 2795
/// to 2816, granted by the driver.
#[cfg(test)]
pub(crate) const VALUE_HUMAN_RUN0: usize = 2795;

/// **A value retaken under another run** (`(k, run)`).
#[cfg(test)]
pub(crate) const VALUE_RETAKEN: [(usize, usize); 0] = [];

/// Value `k`'s run.
#[cfg(test)]
pub(crate) fn value_run(k: usize) -> usize {
    VALUE_RETAKEN.iter().find(|(v, _)| *v == k).map_or(
        if k >= VALUE_HUMAN0 {
            VALUE_HUMAN_RUN0 + k - VALUE_HUMAN0
        } else {
            VALUE_RUN0 + k
        },
        |(_, run)| *run,
    )
}

/// **Each value's score as found**, row for row with [`VALUE_SWEEP`]: the
/// lines that part, each with its first parting state, `whole` through
/// state 254, `draft refused: <words>` where our client refused the
/// lobby, or `refused by the original: <words>` where its take never
/// reached frame 0; `None` where the value has no take.
#[cfg(test)]
pub(crate) const VALUE_FOUND: [Option<&str>; 170] = [
    Some("whole"), // 000: MAP_STYLE 0, run2603
    Some("whole"), // 001: MAP_STYLE 1, run2604
    Some("whole"), // 002: MAP_STYLE 2, run2605
    Some("whole"), // 003: MAP_STYLE 3, run2606
    Some("whole"), // 004: MAP_STYLE 4, run2607
    Some("whole"), // 005: MAP_STYLE 5, run2608
    Some("whole"), // 006: MAP_STYLE 19, run2609
    Some("whole"), // 007: STARTING_TECHNOLOGY 9, run2610
    // 008: ENDING_TECHNOLOGY 8, Early Info Age
    Some(
        "draft refused: ENDING_TECHNOLOGY's Early Info Age is flags bit 31, which the page does not hold",
    ),
    Some("whole"), // 009: GAME_SPEED 0, run2612
    Some("whole"), // 010: GAME_SPEED 1, run2613
    Some("whole"), // 011: GAME_SPEED 3, run2614
    Some("whole"), // 012: GAME_SPEED 4, run2615
    Some("whole"), // 013: GAME_RULES 2, run2616
    Some("whole"), // 014: GAME_RULES 3, run2617
    Some("whole"), // 015: GAME_RULES 4, run2618
    Some("whole"), // 016: GAME_RULES 5, run2619
    Some("whole"), // 017: GAME_RULES 6, run2620
    Some("whole"), // 018: GAME_RULES 7, run2621
    Some("units 0, builds 0, groups 1, guys 1, leaders 0, cities 2, goods 188, world 0"), // 019: GAME_RULES 8, run2622
    Some("whole"),                // 020: GAME_RULES 9, run2623
    Some("whole"),                // 021: GAME_RULES 11, run2624
    Some("units 102, groups 52"), // 022: STARTING_TOWN 0, run2625
    Some("whole"),                // 023: STARTING_TOWN 1, run2626
    Some("whole"),                // 024: STARTING_TOWN 3, run2627
    Some("whole"),                // 025: STARTING_RESOURCES 0, run2628
    Some("whole"),                // 026: STARTING_RESOURCES 2, run2629
    Some("whole"),                // 027: STARTING_RESOURCES 3, run2630
    Some("whole"),                // 028: STARTING_RESOURCES 4, run2631
    Some("whole"),                // 029: STARTING_RESOURCES 5, run2632
    Some("whole"),                // 030: STARTING_RESOURCES 6, run2633
    Some("whole"),                // 031: STARTING_RESOURCES 8, run2634
    Some("whole"),                // 032: STARTING_RESOURCES 9, run2635
    Some("whole"),                // 033: STARTING_RESOURCES 10, run2636
    Some("whole"),                // 034: STARTING_RESOURCES 11, run2637
    Some("whole"),                // 035: STARTING_RESOURCES 12, run2638
    Some("whole"),                // 036: STARTING_RESOURCES2 0, run2639
    Some("whole"),                // 037: STARTING_RESOURCES2 2, run2640
    Some("whole"),                // 038: STARTING_RESOURCES2 3, run2641
    Some("whole"),                // 039: STARTING_RESOURCES2 4, run2642
    Some("units 137, builds 135, groups 156, guys 157, leaders 136, world 142"), // 040: TECH_COST 0, run2643
    Some("whole"), // 041: TECH_COST 1, run2644
    Some("units 137, builds 135, groups 156, guys 157, leaders 136, world 142"), // 042: TECH_COST 2, run2645
    Some("units 203, builds 202, guys 225, leaders 202, world 203"), // 043: TECH_COST 4, run2646
    Some("whole"),                                                   // 044: TECH_COST 5, run2647
    Some("units 203, builds 202, groups 225, guys 210, leaders 202, items 218, world 203"), // 045: TECH_COST 6, run2648
    Some("whole"), // 046: TECH_COST 7, run2649
    Some("units 203, builds 202, guys 253, leaders 202, world 203"), // 047: TECH_COST 8, run2650
    Some("whole"), // 048: REVEAL_MAP 0, run2651
    Some("whole"), // 049: REVEAL_MAP 2, run2652
    Some("whole"), // 050: POP_LIMIT 0, run2653
    Some("whole"), // 051: POP_LIMIT 1, run2654
    Some("whole"), // 052: POP_LIMIT 2, run2655
    Some("whole"), // 053: POP_LIMIT 3, run2656
    Some("whole"), // 054: POP_LIMIT 4, run2657
    Some("whole"), // 055: RUSH_RULES 1, run2658
    Some("whole"), // 056: RUSH_RULES 2, run2659
    Some("whole"), // 057: RUSH_RULES 3, run2660
    Some("whole"), // 058: RUSH_RULES 4, run2661
    Some("whole"), // 059: RUSH_RULES 5, run2662
    Some("whole"), // 060: RUSH_RULES 6, run2663
    Some("whole"), // 061: RUSH_RULES 7, run2664
    Some("whole"), // 062: RUSH_RULES 8, run2665
    Some("whole"), // 063: RUSH_RULES 9, run2666
    Some("whole"), // 064: RUSH_RULES 11, run2667
    Some("whole"), // 065: RUSH_RULES 12, run2668
    Some("whole"), // 066: RUSH_RULES 13, run2669
    Some("whole"), // 067: RUSH_RULES 14, run2670
    Some("whole"), // 068: CANNON_TIMES 1, run2671
    Some("whole"), // 069: CANNON_TIMES 2, run2672
    Some("whole"), // 070: CANNON_TIMES 3, run2673
    Some("whole"), // 071: CANNON_TIMES 4, run2674
    Some("whole"), // 072: STARTING_TECHNOLOGY2 0, run2675
    Some("whole"), // 073: STARTING_TECHNOLOGY2 2, run2676
    Some("whole"), // 074: STARTING_TECHNOLOGY2 3, run2677
    Some("whole"), // 075: STARTING_TECHNOLOGY2 4, run2678
    Some("whole"), // 076: ELIMINATION 0, run2679
    Some("whole"), // 077: ELIMINATION 2, run2680
    Some("whole"), // 078: ELIMINATION 3, run2681
    Some("whole"), // 079: VICTORY 1, run2682
    Some("whole"), // 080: VICTORY 2, run2683
    Some("whole"), // 081: VICTORY 3, run2684
    Some("whole"), // 082: VICTORY 4, run2685
    Some("whole"), // 083: VICTORY 5, run2686
    Some("whole"), // 084: VICTORY 6, run2687
    Some("whole"), // 085: VICTORY 7, run2688
    Some("whole"), // 086: VICTORY 8, run2689
    Some("whole"), // 087: VICTORY 9, run2690
    // 088: VICTORY 10, run2691
    Some("refused by the original: stalled before frame 0 twice, 300 s each (Scenario Victory)"),
    Some("whole"), // 089: WONDERWIN 0, run2692
    Some("whole"), // 090: WONDERWIN 1, run2693
    Some("whole"), // 091: WONDERWIN 2, run2694
    Some("whole"), // 092: WONDERWIN 3, run2695
    Some("whole"), // 093: WONDERWIN 4, run2696
    Some("whole"), // 094: WONDERWIN 6, run2697
    Some("whole"), // 095: WONDERWIN 7, run2698
    Some("whole"), // 096: WONDERWIN 8, run2699
    Some("whole"), // 097: WONDERWIN 9, run2700
    Some("whole"), // 098: WONDERWIN 10, run2701
    Some("whole"), // 099: WONDERWIN 11, run2702
    Some("whole"), // 100: WONDERWIN 12, run2703
    Some("whole"), // 101: SCORE_GOAL 0, run2704
    Some("whole"), // 102: SCORE_GOAL 1, run2705
    Some("whole"), // 103: SCORE_GOAL 2, run2706
    Some("whole"), // 104: SCORE_GOAL 3, run2707
    Some("whole"), // 105: SCORE_GOAL 5, run2708
    Some("whole"), // 106: SCORE_GOAL 6, run2709
    Some("whole"), // 107: SCORE_GOAL 7, run2710
    Some("whole"), // 108: SCORE_GOAL 8, run2711
    Some("whole"), // 109: SCORE_GOAL 9, run2712
    Some("whole"), // 110: SCORE_GOAL 10, run2713
    Some("whole"), // 111: SCORE_GOAL 11, run2714
    Some("whole"), // 112: POPWIN 0, run2715
    Some("whole"), // 113: POPWIN 1, run2716
    Some("whole"), // 114: POPWIN 2, run2717
    Some("whole"), // 115: POPWIN 3, run2718
    Some("whole"), // 116: POPWIN 4, run2719
    Some("whole"), // 117: POPWIN 5, run2720
    Some("whole"), // 118: POPWIN 6, run2721
    Some("whole"), // 119: POPWIN 7, run2722
    Some("whole"), // 120: POPWIN 9, run2723
    Some("whole"), // 121: POPWIN 10, run2724
    Some("whole"), // 122: POPWIN 11, run2725
    Some("whole"), // 123: POPWIN 12, run2726
    Some("whole"), // 124: TIME_LIMIT 0, run2727
    Some("whole"), // 125: TIME_LIMIT 2, run2728
    Some("whole"), // 126: TIME_LIMIT 3, run2729
    Some("whole"), // 127: TIME_LIMIT 4, run2730
    Some("whole"), // 128: TIME_LIMIT 5, run2731
    Some("whole"), // 129: TIME_LIMIT 6, run2732
    Some("whole"), // 130: TIME_LIMIT 7, run2733
    Some("whole"), // 131: TIME_LIMIT 8, run2734
    Some("whole"), // 132: CHAIRS 0, run2735
    Some("whole"), // 133: CHAIRS 1, run2736
    Some("whole"), // 134: CHAIRS 2, run2737
    Some("whole"), // 135: CHAIRS 4, run2738
    Some("whole"), // 136: CHAIRS 5, run2739
    Some("whole"), // 137: CHAIRS 6, run2740
    Some("whole"), // 138: CHAIRS 7, run2741
    Some("whole"), // 139: ECONWIN 0, run2742
    Some("whole"), // 140: ECONWIN 1, run2743
    Some("whole"), // 141: ECONWIN 3, run2744
    Some("whole"), // 142: ECONWIN 4, run2745
    Some("whole"), // 143: ECONWIN 5, run2746
    Some("whole"), // 144: ECONWIN 6, run2747
    Some("whole"), // 145: ECONWIN 7, run2748
    Some("whole"), // 146: ECONWIN 8, run2749
    Some("whole"), // 147: computer 4, run2750
    None,          // 148: human 0, run2795
    None,          // 149: human 1, run2796
    None,          // 150: human 2, run2797
    None,          // 151: human 3, run2798
    None,          // 152: human 5, run2799
    None,          // 153: human 6, run2800
    None,          // 154: human 7, run2801
    None,          // 155: human 8, run2802
    None,          // 156: human 9, run2803
    None,          // 157: human 10, run2804
    None,          // 158: human 12, run2805
    None,          // 159: human 13, run2806
    None,          // 160: human 14, run2807
    None,          // 161: human 15, run2808
    None,          // 162: human 16, run2809
    None,          // 163: human 17, run2810
    None,          // 164: human 18, run2811
    None,          // 165: human 19, run2812
    None,          // 166: human 20, run2813
    None,          // 167: human 21, run2814
    None,          // 168: human 22, run2815
    None,          // 169: human 23, run2816
];

/// **A value's score now**, where a landing has moved it: `(k, score)` in
/// [`VALUE_FOUND`]'s words. The found column is never re-pinned (DECISIONS
/// 144 §2, 200 §2): a worker adds its row here, the score test reads this
/// column first, and the driver writes the queue's `Value sweep:` line.
#[cfg(test)]
pub(crate) const VALUE_MOVED: [(usize, &str); 0] = [];

/// Value `k`'s pinned score: [`VALUE_MOVED`]'s where it holds one, else
/// [`VALUE_FOUND`]'s.
#[cfg(test)]
pub(crate) fn value_now(k: usize) -> Option<&'static str> {
    VALUE_MOVED
        .iter()
        .find(|(v, _)| *v == k)
        .map_or(VALUE_FOUND[k], |(_, s)| Some(*s))
}

/// **The queue's `Value sweep:` line, from the pins alone** (DECISIONS 200
/// §2): the lobbies whole through state 254 of those taken, as found and
/// now; a refused value is no take.
#[cfg(test)]
pub(crate) fn value_sweep_line(now: &[Option<&str>]) -> String {
    let count = |col: &[Option<&str>], f: &dyn Fn(&str) -> bool| {
        col.iter().flatten().filter(|s| f(s)).count()
    };
    let refused = count(&VALUE_FOUND, &|s| s.contains("refused"));
    let taken = count(&VALUE_FOUND, &|s| !s.contains("refused"));
    format!(
        "Value sweep: {} of {taken} lobbies whole to state {VALUE_LAST} as found, {} now \u{b7} \
         {taken} of {} taken, {refused} refused, {} left out",
        count(&VALUE_FOUND, &|s| s == "whole"),
        count(now, &|s| s == "whole"),
        VALUE_SWEEP.len(),
        VALUE_LEFT_OUT.len()
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_thirty_second::THIRTY_SECOND_EIGHTS;
    use crate::diff::held_thirty_second::tests::{RULES, Setting, counts, read_declared, settings};
    use std::collections::BTreeSet;

    /// The lister's dimensions with a `--set` name: its own four, then
    /// [`RULES`].
    fn dims() -> Vec<(&'static str, &'static str)> {
        let mut out = vec![
            ("map", "MAP_STYLE"),
            ("start age", "STARTING_TECHNOLOGY"),
            ("end age", "ENDING_TECHNOLOGY"),
            ("difficulty", "DIFFICULTY"),
        ];
        out.extend(RULES.iter().map(|k| (*k, *k)));
        out
    }

    /// A row's seats as its lobby stands, before the Huge additions.
    fn own_seats(d: &Desk, row: usize) -> usize {
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[row].block).expect("the row's block");
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster).expect("the row's events");
        }
        c.seats.len()
    }

    /// The added seats' `--seat` arguments on row `row`'s page, the
    /// thirty-third's sweep's: the thirty-second's six, less one a seat of
    /// the row's own past two; `first` replaces the first added nation.
    fn seat_args(d: &Desk, row: usize, first: Option<u8>) -> Vec<String> {
        let own = own_seats(d, row);
        THIRTY_SECOND_EIGHTS
            .tribes
            .iter()
            .skip(own.saturating_sub(2))
            .enumerate()
            .map(|(i, t)| match (i, first) {
                (0, Some(f)) => format!("--seat {f}"),
                _ => format!("--seat {t}"),
            })
            .collect()
    }

    /// **The lister** (item 5383's first act; DECISIONS 198 §4): every value
    /// the page offers on each of the lister's dimensions, counted over the
    /// 264 games the 33 batteries declare; those no game holds are the
    /// sweep. Each value's line is its page and its client arguments
    /// (`VALUE <k> <capture> <args>`), the print `drafts.sh` reads.
    #[test]
    fn the_thirty_fourth_s_sweep_is_every_value_no_game_holds() {
        let mut games: Vec<BTreeSet<Setting>> = Vec::new();
        for b in BATTERIES {
            for h in b.table {
                games.push(settings(&read_declared(h.info, h.players)));
            }
        }
        assert_eq!(BATTERIES.len(), 33, "the thirty-three declared batteries");
        assert_eq!(games.len(), 264, "eight a battery");
        let all = counts(games.iter());
        let Some(d) = desk() else { return };
        let base = &d.lobbies[VALUE_BASE_ROW].captures[0];

        let mut values: Vec<(String, u8)> = Vec::new();
        let mut left: Vec<(String, u8, String)> = Vec::new();
        let mut lines = vec![format!(
            "The value lister: {} games declared over {} batteries; the base page row {} ({base})",
            games.len(),
            BATTERIES.len(),
            VALUE_BASE_ROW
        )];
        let mut drafts = Vec::new();
        // A block's byte is the entry's index on every row but the end
        // age's, whose byte is the index plus one (`Choices::entry`): its
        // bytes are 1 to the entries' count, and its `--set` the byte less one.
        let unheld = |dim: &str, n: usize| -> Vec<u8> {
            let lo = usize::from(dim == "end age");
            (lo..n + lo)
                .filter(|v| {
                    all.get(&(dim.to_string(), v.to_string()))
                        .copied()
                        .unwrap_or(0)
                        == 0
                })
                .map(|v| u8::try_from(v).expect("an entry"))
                .collect()
        };
        for (dim, key) in dims() {
            let Some(setting) = crate::lobby::SETTINGS.iter().position(|k| *k == key) else {
                continue;
            };
            let n = d.roster.entries(setting);
            if n == 0 {
                lines.push(format!("{dim}: the page offers no entry"));
                continue;
            }
            let none = unheld(dim, n);
            lines.push(format!(
                "{dim} ({key}, {n} entries): no game holds {none:?}"
            ));
            for v in none {
                if key == "GAME_RULES" && v == 10 {
                    left.push((key.into(), v, "stalls the original before frame 0".into()));
                    continue;
                }
                // The value first: a `GAME_RULES` preset rewrites the
                // page's later rows, and the Huge size must stand after it.
                let entry = if key == "ENDING_TECHNOLOGY" { v - 1 } else { v };
                let mut args = vec![
                    format!("--set {key}={entry}"),
                    "--set MAP_SIZE=5".to_string(),
                ];
                args.extend(seat_args(&d, VALUE_BASE_ROW, None));
                drafts.push(format!(
                    "VALUE {:03} {base} {}",
                    values.len(),
                    args.join(" ")
                ));
                values.push((key.into(), v));
            }
        }
        let nations = d.roster.nations.len();
        for v in unheld("computer", nations) {
            let mut args = vec!["--set MAP_SIZE=5".to_string()];
            args.extend(seat_args(&d, VALUE_BASE_ROW, Some(v)));
            drafts.push(format!(
                "VALUE {:03} {base} {}",
                values.len(),
                args.join(" ")
            ));
            values.push(("computer".into(), v));
        }
        lines.push(format!(
            "computer ({nations} nations): no game holds {:?}",
            unheld("computer", nations)
        ));
        let humans = unheld("human", nations);
        lines.push(format!(
            "human ({nations} nations): no game holds {humans:?}"
        ));
        // The human's nation on the base page's seat 0 (item 5406): no
        // rule lobby on disk seats one of these as the human.
        for v in humans {
            let mut args = vec!["--set MAP_SIZE=5".to_string()];
            args.extend(seat_args(&d, VALUE_BASE_ROW, None));
            args.push(format!("--nation 0={v}"));
            drafts.push(format!(
                "VALUE {:03} {base} {}",
                values.len(),
                args.join(" ")
            ));
            values.push(("human".into(), v));
        }
        lines.push(format!(
            "{} values swept, {} left out",
            values.len(),
            left.len()
        ));
        lines.extend(drafts);
        let print = lines.join("\n");
        println!("{print}");
        let want: Vec<(String, u8)> = VALUE_SWEEP
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        let want_left: Vec<(String, u8, String)> = VALUE_LEFT_OUT
            .iter()
            .map(|(k, v, w)| (k.to_string(), *v, w.to_string()))
            .collect();
        if std::env::var_os("RON_VALUE_PRINT").is_some() {
            println!("VALUES {values:?}\nLEFT {left:?}");
        }
        assert_eq!(values, want, "the sweep's values\n{print}");
        assert_eq!(left, want_left, "the values left out\n{print}");
    }

    /// Value `k`'s sweep file's name under `~/ron-golden/recordings`.
    fn file_name(k: usize) -> String {
        format!("item5383-v{k:03}-start{VALUE_LAST}.rcx")
    }

    /// **The sweep's files are minted** from the client's idle drafts
    /// (opt-in by `RON_SWEEP_DRAFTS=<dir>` and `RON_SWEEP_OUT=<dir>`; a
    /// draft is `v<NNN>.rcx`, the lister's line): each keeps the draft's
    /// start and its frame-0 leader package, and closes on [`VALUE_LAST`]
    /// with no order between.
    #[test]
    fn the_value_sweep_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SWEEP_DRAFTS"),
            std::env::var_os("RON_SWEEP_OUT"),
        ) else {
            eprintln!("skipping: RON_SWEEP_DRAFTS and RON_SWEEP_OUT name nothing");
            return;
        };
        for k in 0..VALUE_SWEEP.len() {
            let draft = std::path::Path::new(&drafts).join(format!("v{k:03}.rcx"));
            if !draft.is_file() {
                eprintln!("value {k}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &[], VALUE_LAST).expect("the mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **Each value's file carries its value**: the Huge size and eight
    /// seats, the swept row at its value (a computer's nation on an active
    /// seat), and every other row of the page at the base file's value
    /// (value 0's), but under a `GAME_RULES` preset, which rewrites the
    /// rows after it. A page that dropped a `--set` would sweep the base
    /// again under the value's name.
    #[test]
    fn the_value_sweep_s_files_carry_their_value() {
        let at = |name: &str| {
            crate::lobby::SETTINGS
                .iter()
                .position(|s| *s == name)
                .unwrap()
        };
        let read = |k: usize| {
            let (rcx, _) = value_paths(k);
            rcx.map(|p| crate::recgame::read(&p.to_string_lossy()).expect("the file"))
        };
        let Some(base) = read(0) else {
            eprintln!("skipping: no {}", file_name(0));
            return;
        };
        let (style, size) = (at("MAP_STYLE"), at("MAP_SIZE"));
        let mut wrong = Vec::new();
        for (k, (key, v)) in VALUE_SWEEP.iter().enumerate() {
            let Some(rec) = read(k) else {
                eprintln!("skipping: no {}", file_name(k));
                continue;
            };
            if (
                rec.options[size],
                rec.options[crate::recgame::PLAYERS_OPTION],
            ) != (5, 7)
            {
                wrong.push(format!("value {k}: not the Huge map with eight seats"));
            }
            let swept = match *key {
                // The human is seat 0, the base's own seat: its kind as the
                // base's, and its nation the value (item 5406). A computer
                // of the same nation elsewhere would hide a dropped flag
                // from the check below.
                "human" => {
                    let (s0, b0) = (&rec.slots[0], &base.slots[0]);
                    if (s0.flags, s0.tribe) != (b0.flags, *v) {
                        wrong.push(format!(
                            "value {k}: seat 0 reads flags {} nation {}, not flags {} nation {v}",
                            s0.flags, s0.tribe, b0.flags
                        ));
                    }
                    None
                }
                "computer" => {
                    if !rec
                        .slots
                        .iter()
                        .any(|s| s.active() && i32::from(s.tribe) == i32::from(*v))
                    {
                        wrong.push(format!("value {k}: no seat of nation {v}"));
                    }
                    None
                }
                _ => {
                    let s = at(key);
                    if i32::from(rec.options[s]) != i32::from(*v) {
                        wrong.push(format!(
                            "value {k}: {key} reads {}, not {v}",
                            rec.options[s]
                        ));
                    }
                    Some(s)
                }
            };
            if *key == "GAME_RULES" {
                continue;
            }
            for s in 0..crate::lobby::SETTINGS.len().min(rec.options.len()) {
                // Value 0 is map 0: the base's map is not the base page's,
                // and each map value is held by its own check above.
                let want = base.options[s];
                if Some(s) != swept && s != style && rec.options[s] != want {
                    wrong.push(format!(
                        "value {k} ({key} {v}): {} reads {}, the base {want}",
                        crate::lobby::SETTINGS[s],
                        rec.options[s]
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Where value `k`'s file and take sit.
    fn value_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        // A value our page refused to draft has no file and no take, and
        // asks the fixture audit for neither: the drain of 2026-12-19 read
        // `2 missing fixtures` on value 8's two paths, which no take can
        // ever fill (DECISIONS 200 §2; entry 198 §3's `owed`, for a draft).
        if VALUE_FOUND[k].is_some_and(|f| f.starts_with("draft refused")) {
            return (None, None);
        }
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let rcx = crate::testenv::experiment(&home.join("ron-golden/recordings"), &file_name(k));
        let run = home.join(format!("ron-golden/run{}", value_run(k)));
        let map = std::fs::read_dir(&run)
            .ok()
            .and_then(|d| {
                d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
                })
            })
            .unwrap_or_else(|| run.join("map-0"));
        (rcx, crate::testenv::experiment(&map, "rontrace.log"))
    }

    /// A score as [`VALUE_FOUND`] writes it.
    fn found(score: &crate::checksum::playback::Score) -> String {
        let parts: Vec<String> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|(state, _, _)| format!("{} {state}", l.0)))
            .collect();
        if parts.is_empty() {
            "whole".to_string()
        } else {
            parts.join(", ")
        }
    }

    /// **The value sweep scores as found**: each taken value's file against
    /// its run's take, every state to [`VALUE_LAST`], by
    /// `checksum::playback`'s twelve lines. A take with no pin is red and
    /// prints the pin; a value with no take or file skips and says so; a
    /// value pinned `draft refused` is never scored. `RON_SWEEP_VALUES=<k,k>`
    /// scores those alone.
    #[test]
    fn the_value_sweep_scores_as_found() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let only: Option<Vec<usize>> = std::env::var("RON_SWEEP_VALUES")
            .ok()
            .map(|v| v.split(',').filter_map(|r| r.trim().parse().ok()).collect());
        let mut wrong = Vec::new();
        for (k, (key, v)) in VALUE_SWEEP.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&k)) {
                continue;
            }
            if VALUE_FOUND[k].is_some_and(|f| f.contains("refused")) {
                continue;
            }
            let (Some(rcx), Some(take)) = value_paths(k) else {
                eprintln!(
                    "skipping: value {k} ({key} {v}) has no file or no run{} take",
                    value_run(k)
                );
                continue;
            };
            let score = match crate::checksum::playback::compare_until(
                inst.root(),
                &rcx,
                &take,
                Some(VALUE_LAST),
            ) {
                Ok(s) => s,
                Err(e) => {
                    wrong.push(format!("value {k} run{}: not scored: {e}", value_run(k)));
                    continue;
                }
            };
            let got = found(&score);
            eprintln!(
                "VALUE {k} {key} {v} run{}: states {} {got}",
                value_run(k),
                score.states
            );
            if score.states != (VALUE_LAST + 1) as u32 {
                wrong.push(format!("value {k}: {} states, not 255", score.states));
            }
            if value_now(k) != Some(got.as_str()) {
                wrong.push(format!(
                    "value {k} ({key} {v}): scores {got:?}, pinned {:?} (found {:?}); a move is a \
                     row of VALUE_MOVED, never a new VALUE_FOUND",
                    value_now(k),
                    VALUE_FOUND[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The handoff's `Value sweep:` line is the pins'** (DECISIONS 200
    /// §2): `docs/QUEUE.md` carries [`value_sweep_line`] to the byte, once.
    /// Five items count against it, so it is parsed like every line an
    /// item books on. Seen red on the queue with no such line, and on a
    /// line one lobby off.
    #[test]
    fn the_handoff_s_value_sweep_line_is_the_pins() {
        let now: Vec<Option<&str>> = (0..VALUE_SWEEP.len()).map(value_now).collect();
        let want = value_sweep_line(&now);
        eprintln!("{want}");
        assert_eq!(VALUE_FOUND.len(), VALUE_SWEEP.len());
        for (k, score) in VALUE_MOVED {
            assert!(
                VALUE_FOUND[k].is_some_and(|f| f != score && !f.contains("refused")),
                "VALUE_MOVED names value {k}, which holds no found score to move from, or moves \
                 it to itself"
            );
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let lines: Vec<&str> = q
            .lines()
            .filter(|l| l.starts_with("Value sweep:"))
            .collect();
        assert_eq!(
            lines,
            [want.as_str()],
            "docs/QUEUE.md's `Value sweep:` line is not the pins'; write the line printed above"
        );
    }

    /// The line counts a move: one parted value read whole raises `now`
    /// and leaves the found count where it was.
    #[test]
    fn a_moved_value_raises_the_line_s_now_and_not_its_found() {
        let found: Vec<Option<&str>> = VALUE_FOUND.to_vec();
        let k = found
            .iter()
            .position(|f| f.is_some_and(|f| f != "whole" && !f.contains("refused")))
            .expect("a parted value");
        let mut now = found.clone();
        now[k] = Some("whole");
        let (a, b) = (value_sweep_line(&found), value_sweep_line(&now));
        let nows = |l: &str| -> usize {
            let at = l.find(" now").unwrap();
            l[..at].rsplit(' ').next().unwrap().parse().unwrap()
        };
        assert_eq!(nows(&b), nows(&a) + 1, "{a}\n{b}");
        assert_eq!(a.split(" as found").next(), b.split(" as found").next());
    }
}
