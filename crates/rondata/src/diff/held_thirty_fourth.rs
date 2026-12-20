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

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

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

/// **The base page's own seats**, so the first seat the page adds is
/// slot 2: the one a computer value's nation is written on
/// ([`seat_args`]' `first`). The lister holds it against
/// `own_seats(VALUE_BASE_ROW)` (item 5432, the pass of 2026-12-20's F2).
#[cfg(test)]
pub(crate) const VALUE_BASE_OWN: usize = 2;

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
    Some("whole"), // 148: human 0, run2795
    Some("whole"), // 149: human 1, run2796
    Some("whole"), // 150: human 2, run2797
    Some("whole"), // 151: human 3, run2798
    Some("whole"), // 152: human 5, run2799
    Some("whole"), // 153: human 6, run2800
    Some("whole"), // 154: human 7, run2801
    Some("whole"), // 155: human 8, run2802
    Some("whole"), // 156: human 9, run2803
    Some("whole"), // 157: human 10, run2804
    Some("whole"), // 158: human 12, run2805
    Some("whole"), // 159: human 13, run2806
    Some("whole"), // 160: human 14, run2807
    Some("whole"), // 161: human 15, run2808
    Some("whole"), // 162: human 16, run2809
    Some("whole"), // 163: human 17, run2810
    Some("whole"), // 164: human 18, run2811
    Some("whole"), // 165: human 19, run2812
    Some("whole"), // 166: human 20, run2813
    Some("whole"), // 167: human 21, run2814
    Some("whole"), // 168: human 22, run2815
    Some("whole"), // 169: human 23, run2816
];

/// **The found column, held as found**: `(rows, digest)`, the FNV-1a of the
/// first `rows` rows of [`VALUE_FOUND`], one entry a landing that took
/// values (item 5383's 148, item 5406's 22). The score test reads
/// [`value_now`], which falls back to the found column, so a found row
/// edited to what the tree now scores passed every test but the queue
/// line's, and that line's red is the driver's to write through (the pass
/// of 2026-12-20, reader B's F4). A sweep that takes more values adds an
/// entry and changes none.
#[cfg(test)]
pub(crate) const VALUE_FOUND_DIGESTS: [(usize, u64); 2] =
    [(148, 7193634498098315306), (170, 11771674990815502286)];

/// **A value's score now**, where a landing has moved it: `(k, score)` in
/// [`VALUE_FOUND`]'s words. The found column is never re-pinned (DECISIONS
/// 144 §2, 200 §2): a worker adds its row here, the score test reads this
/// column first, and the driver writes the queue's `Value sweep:` line.
#[cfg(test)]
pub(crate) const VALUE_MOVED: [(usize, &str); 7] = [
    // Item 5405: `GAME_RULES` 8 reaches the tree (`Setup::rules`), each
    // seat's `get_team@006ec040` reaches `PlayerTech::team`,
    // `update_seen_ally@006537a0`'s defender arm and the economy score's
    // unscaled start (`docs/RECGAME.md` §196). Value 19 on state 1: who 0
    // and 2's Citizens `myhits` 40 → 50 and `mylos` 2 → 4, Scouts `mylos`
    // 4 → 6; who 0's city `ever_seen` 5 → 255 and its cells' `+0x14` 0x05
    // → 0xff; every seat's `treaties` to the defenders 0 → 1; the
    // defenders' `score_economy` 6 → 41 (0x06 → 0x29), as the original's.
    (19, "whole"),
    // Item 5449: `ScenarioFuncSet::citizen_repair_order@009f85b0` pushes
    // each Citizen and swarms the pool record at `QUEUE_FIRST` (item 5443's
    // packet, `docs/RECGAME.md` §196). Value 22's who 6 records 384, 386 and
    // 385 on 52: `form` 9 → −1, `stamp` 0 → 51, `ox`/`oy`/`o_angle` to 0,
    // 385's `role` 262912 → 0 and speeds 25 → 0, `last_group[6]` 386 → 385,
    // each as the original's; `units 102` closed with them.
    (22, "whole"),
    // Item 5403: `train_time@006508c0`'s Tech Cost term (×2/3 at 0 and 2,
    // ×3/2 at 4, 6 and 8, `docs/RECGAME.md` §196.3). Value 40's capital
    // (`builds` 2005) closed its head at 20,000 against the original's
    // 13,333 on 135; value 43's at 20,000 where the original's ran past
    // 20,100 on 202.
    (40, "whole"),
    (42, "whole"),
    (43, "whole"),
    (45, "whole"),
    (47, "whole"),
];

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

/// **The thirty-fourth's eight, in the order the lister chooses** (item
/// 5402; DECISIONS 198 §4): item 5317's rule (`docs/RECGAME.md` §170) over
/// the 264 games the 33 batteries before it declare, among the rule lobbies
/// none of them holds at the Huge size, less those the recipe refuses there
/// ([`SWEEP_REFUSED`](super::held_thirty_third::tests::SWEEP_REFUSED)).
/// Each round takes the candidate whose settings' Huge counts, sorted
/// ascending, are least, then its counts over every game, then the row; the
/// chosen row's settings then count as a Huge game's.
pub(crate) const THIRTY_FOURTH_CHOSEN: [usize; 8] = [22, 84, 102, 134, 42, 139, 79, 64];

/// **The thirty-fourth's rows**: [`THIRTY_FOURTH_CHOSEN`] in row order.
pub(crate) const THIRTY_FOURTH_ROWS: [usize; 8] = [22, 42, 64, 79, 84, 102, 134, 139];

/// The thirty-fourth battery's label, which the listers' [`tests::before`]
/// stops at.
pub(crate) const THIRTY_FOURTH_LABEL: &str = "Parity held out, thirty-fourth";

/// **The thirty-fourth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const THIRTY_FOURTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`THIRTY_FOURTH_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats.
const THIRTY_FOURTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`THIRTY_FOURTH_ROWS`]: the Huge `mapsizes` row, 90 by 90, and a New
/// World (`MAP_STYLE` 16) at eleven tenths of it (`docs/START.md` §2, step
/// 1).
const THIRTY_FOURTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirty-fourth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const THIRTY_FOURTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-fourth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_FOURTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirty-fourth's rows, as declared** (item 5402, before any file):
/// each row of [`THIRTY_FOURTH_ROWS`] with [`THIRTY_FOURTH_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=34`. Each is played to
/// [`THIRTY_FOURTH_FRAMES`] by its fighting human as `run2592` plus its
/// place.
pub(crate) const HELD_OUT_THIRTY_FOURTH: [HeldOut; 8] = [
    HeldOut {
        row: 22,
        capture: "gamelog-run1125-eastmeetswest-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xc08dcb67dd0c97f7,
    },
    HeldOut {
        row: 42,
        capture: "gamelog-run1207-greatsahara-japanese-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xa7b74e483c94d7a2,
    },
    HeldOut {
        row: 64,
        capture: "gamelog-run1307-greatsahara-aztec-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x23f75ed186981135,
    },
    HeldOut {
        row: 79,
        capture: "gamelog-run1347-greatlakes-greek-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2096721440e37b14,
    },
    HeldOut {
        row: 84,
        capture: "gamelog-run1369-eastindies-persian-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 23; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Cyrus the Great",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xdb2919302216f5aa,
    },
    HeldOut {
        row: 102,
        capture: "gamelog-run1428-greatlakes-aztec-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x8b8dfdb25bd300f7,
    },
    HeldOut {
        row: 134,
        capture: "gamelog-run887-greatlakes-chinese-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 14; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Wu Di",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xbd4f5fe002399e51,
    },
    HeldOut {
        row: 139,
        capture: "gamelog-run899-eastindies-roman-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 6; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Marcus Aurelius",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xbc724e400243615f,
    },
];

/// **The thirty-fourth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_FOURTH`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`THIRTY_FOURTH_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`THIRTY_FOURTH_WARS`].
pub(crate) const THIRTY_FOURTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 41784, y: 24216 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 43104, y: 23520 },
                },
                square: [
                    sim::Pos { x: 41784, y: 26616 },
                    sim::Pos { x: 44184, y: 26616 },
                    sim::Pos { x: 44184, y: 24216 },
                    sim::Pos { x: 41784, y: 24216 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 39840, y: 19104 })),
            Some((417, sim::Pos { x: 44256, y: 21984 })),
            Some((418, sim::Pos { x: 45216, y: 22368 })),
            Some((419, sim::Pos { x: 43680, y: 19872 })),
            Some((420, sim::Pos { x: 42144, y: 23712 })),
            Some((423, sim::Pos { x: 44256, y: 21024 })),
            Some((424, sim::Pos { x: 43104, y: 24480 })),
            Some((425, sim::Pos { x: 40992, y: 22560 })),
            Some((425, sim::Pos { x: 42720, y: 20256 })),
            Some((437, sim::Pos { x: 44064, y: 24288 })),
            Some((437, sim::Pos { x: 41184, y: 23520 })),
            Some((437, sim::Pos { x: 45216, y: 21408 })),
            Some((437, sim::Pos { x: 42144, y: 24672 })),
            Some((438, sim::Pos { x: 45216, y: 23904 })),
            Some((522, sim::Pos { x: 42912, y: 21600 })),
            Some((526, sim::Pos { x: 44640, y: 20064 })),
            Some((527, sim::Pos { x: 41184, y: 24480 })),
            Some((528, sim::Pos { x: 40032, y: 22368 })),
            Some((529, sim::Pos { x: 43104, y: 25440 })),
            Some((531, sim::Pos { x: 46368, y: 25632 })),
            Some((531, sim::Pos { x: 46560, y: 19296 })),
            Some((532, sim::Pos { x: 40992, y: 20256 })),
            Some((533, sim::Pos { x: 40224, y: 21408 })),
            Some((531, sim::Pos { x: 40608, y: 26400 })),
            Some((531, sim::Pos { x: 41760, y: 26976 })),
            Some((532, sim::Pos { x: 44064, y: 25248 })),
            Some((533, sim::Pos { x: 42720, y: 19296 })),
            Some((531, sim::Pos { x: 44448, y: 26976 })),
            Some((532, sim::Pos { x: 40224, y: 23520 })),
            Some((531, sim::Pos { x: 45408, y: 26592 })),
            Some((531, sim::Pos { x: 47520, y: 20448 })),
            Some((531, sim::Pos { x: 47328, y: 24864 })),
            Some((534, sim::Pos { x: 45600, y: 20448 })),
            Some((534, sim::Pos { x: 45024, y: 24864 })),
            Some((534, sim::Pos { x: 42144, y: 25632 })),
            Some((414, sim::Pos { x: 40032, y: 18144 })),
            Some((414, sim::Pos { x: 47520, y: 19488 })),
            Some((414, sim::Pos { x: 46368, y: 26592 })),
            Some((414, sim::Pos { x: 47328, y: 25824 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 43320, y: 9624 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 9888 },
                },
                square: [
                    sim::Pos { x: 43320, y: 12024 },
                    sim::Pos { x: 45720, y: 12024 },
                    sim::Pos { x: 45720, y: 9624 },
                    sim::Pos { x: 43320, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 47328, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 8544 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 47520, y: 11232 })),
            Some((424, sim::Pos { x: 48288, y: 9120 })),
            Some((425, sim::Pos { x: 48480, y: 11040 })),
            Some((437, sim::Pos { x: 45792, y: 11424 })),
            Some((437, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 47520, y: 12192 })),
            Some((438, sim::Pos { x: 48096, y: 8160 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48480, y: 12000 })),
            Some((527, sim::Pos { x: 44832, y: 11040 })),
            Some((528, sim::Pos { x: 46560, y: 12768 })),
            Some((529, sim::Pos { x: 45408, y: 12384 })),
            Some((530, sim::Pos { x: 49440, y: 11424 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((530, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 46560, y: 7200 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((534, sim::Pos { x: 47520, y: 13152 })),
            Some((414, sim::Pos { x: 51552, y: 11424 })),
            Some((415, sim::Pos { x: 45600, y: 14688 })),
            Some((417, sim::Pos { x: 44448, y: 12000 })),
            Some((418, sim::Pos { x: 44064, y: 8160 })),
            Some((419, sim::Pos { x: 45600, y: 6816 })),
            Some((420, sim::Pos { x: 48480, y: 7200 })),
            Some((427, sim::Pos { x: 48480, y: 12960 })),
            Some((427, sim::Pos { x: 49440, y: 12384 })),
            Some((427, sim::Pos { x: 45600, y: 13344 })),
            Some((427, sim::Pos { x: 50400, y: 11040 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 43320, y: 9624 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 9888 },
                },
                square: [
                    sim::Pos { x: 43320, y: 12024 },
                    sim::Pos { x: 45720, y: 12024 },
                    sim::Pos { x: 45720, y: 9624 },
                    sim::Pos { x: 43320, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 47328, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 8544 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 47520, y: 11232 })),
            Some((424, sim::Pos { x: 48288, y: 9120 })),
            Some((425, sim::Pos { x: 48480, y: 11040 })),
            Some((437, sim::Pos { x: 45792, y: 11424 })),
            Some((437, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 47520, y: 12192 })),
            Some((438, sim::Pos { x: 48096, y: 8160 })),
            Some((521, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48480, y: 12000 })),
            Some((527, sim::Pos { x: 44832, y: 11040 })),
            Some((528, sim::Pos { x: 46560, y: 12768 })),
            Some((529, sim::Pos { x: 45408, y: 12384 })),
            Some((530, sim::Pos { x: 49440, y: 11424 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((414, sim::Pos { x: 48288, y: 5472 })),
            Some((530, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((414, sim::Pos { x: 45600, y: 14688 })),
            Some((415, sim::Pos { x: 48288, y: 14688 })),
            Some((417, sim::Pos { x: 49248, y: 8928 })),
            Some((418, sim::Pos { x: 46176, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 49056, y: 7968 })),
            Some((423, sim::Pos { x: 47520, y: 13152 })),
            Some((424, sim::Pos { x: 44448, y: 12000 })),
            Some((425, sim::Pos { x: 46560, y: 6624 })),
            Some((427, sim::Pos { x: 48480, y: 12960 })),
            Some((428, sim::Pos { x: 49440, y: 12384 })),
            Some((430, sim::Pos { x: 48480, y: 7008 })),
            Some((440, sim::Pos { x: 45600, y: 13344 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 2712 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 5112 },
                    sim::Pos { x: 51096, y: 5112 },
                    sim::Pos { x: 51096, y: 2712 },
                    sim::Pos { x: 48696, y: 2712 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 49056, y: 2592 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50592, y: 2784 })),
            Some((423, sim::Pos { x: 51552, y: 672 })),
            Some((424, sim::Pos { x: 51552, y: 2592 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 48864, y: 480 })),
            Some((437, sim::Pos { x: 49248, y: 3552 })),
            Some((437, sim::Pos { x: 48096, y: 2784 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((438, sim::Pos { x: 51168, y: 3744 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((526, sim::Pos { x: 48288, y: 3744 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((532, sim::Pos { x: 47136, y: 2784 })),
            Some((534, sim::Pos { x: 47328, y: 3744 })),
            Some((534, sim::Pos { x: 51744, y: 4704 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50784, y: 4704 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 52704, y: 4512 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((419, sim::Pos { x: 53664, y: 4128 })),
            Some((427, sim::Pos { x: 45984, y: 672 })),
            Some((427, sim::Pos { x: 46176, y: 3552 })),
            Some((427, sim::Pos { x: 54432, y: 1248 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21600, y: 60768 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 19680, y: 62304 })),
            Some((425, sim::Pos { x: 23520, y: 62688 })),
            Some((433, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((438, sim::Pos { x: 23520, y: 60768 })),
            Some((522, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 24096, y: 61728 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 19680, y: 64224 })),
            Some((529, sim::Pos { x: 18912, y: 61344 })),
            Some((530, sim::Pos { x: 18720, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((532, sim::Pos { x: 24480, y: 62688 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25440, y: 62304 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((534, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 18912, y: 60384 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((419, sim::Pos { x: 18528, y: 59424 })),
            Some((427, sim::Pos { x: 23328, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((427, sim::Pos { x: 22560, y: 58464 })),
            Some((427, sim::Pos { x: 23712, y: 58848 })),
            Some((427, sim::Pos { x: 17952, y: 60384 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 47160, y: 3480 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 50016, y: 2784 },
                },
                square: [
                    sim::Pos { x: 47160, y: 5880 },
                    sim::Pos { x: 49560, y: 5880 },
                    sim::Pos { x: 49560, y: 3480 },
                    sim::Pos { x: 47160, y: 3480 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((416, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 51168, y: 1440 })),
            Some((418, sim::Pos { x: 49632, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 49056, y: 2976 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 50976, y: 2976 })),
            Some((423, sim::Pos { x: 51360, y: 480 })),
            Some((424, sim::Pos { x: 51936, y: 2592 })),
            Some((425, sim::Pos { x: 50208, y: 3936 })),
            Some((426, sim::Pos { x: 48096, y: 2976 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((437, sim::Pos { x: 48864, y: 3936 })),
            Some((438, sim::Pos { x: 51168, y: 3936 })),
            Some((524, sim::Pos { x: 48480, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((520, sim::Pos { x: 53280, y: 1248 })),
            Some((524, sim::Pos { x: 52128, y: 1632 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 49824, y: 5856 })),
            Some((418, sim::Pos { x: 50784, y: 5856 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 46392, y: 2712 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 46392, y: 5112 },
                    sim::Pos { x: 48792, y: 5112 },
                    sim::Pos { x: 48792, y: 2712 },
                    sim::Pos { x: 46392, y: 2712 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 50016, y: 2784 })),
            Some((418, sim::Pos { x: 49248, y: 1632 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 48864, y: 672 })),
            Some((423, sim::Pos { x: 50976, y: 2784 })),
            Some((424, sim::Pos { x: 49056, y: 2976 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((425, sim::Pos { x: 47904, y: 2016 })),
            Some((437, sim::Pos { x: 51552, y: 480 })),
            Some((437, sim::Pos { x: 48096, y: 2976 })),
            Some((437, sim::Pos { x: 51936, y: 2976 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((438, sim::Pos { x: 48864, y: 3936 })),
            Some((522, sim::Pos { x: 51168, y: 3936 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 47904, y: 3936 })),
            Some((534, sim::Pos { x: 52128, y: 3936 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 51744, y: 4896 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46944, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45984, y: 480 })),
            Some((418, sim::Pos { x: 49824, y: 5856 })),
            Some((418, sim::Pos { x: 50784, y: 5856 })),
            Some((418, sim::Pos { x: 52896, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 21984, y: 61344 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61536 })),
            Some((419, sim::Pos { x: 21024, y: 60576 })),
            Some((420, sim::Pos { x: 20256, y: 63072 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 21984, y: 60384 })),
            Some((425, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 21984, y: 63456 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 19680, y: 61152 })),
            Some((437, sim::Pos { x: 22944, y: 60384 })),
            Some((438, sim::Pos { x: 19296, y: 63072 })),
            Some((522, sim::Pos { x: 21984, y: 64416 })),
            Some((526, sim::Pos { x: 23904, y: 61344 })),
            Some((527, sim::Pos { x: 19488, y: 64032 })),
            Some((528, sim::Pos { x: 18720, y: 62112 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 17568, y: 58848 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((532, sim::Pos { x: 24288, y: 63264 })),
            Some((533, sim::Pos { x: 18720, y: 61152 })),
            Some((534, sim::Pos { x: 18336, y: 63072 })),
            Some((531, sim::Pos { x: 18528, y: 64224 })),
            Some((534, sim::Pos { x: 24864, y: 61344 })),
            Some((534, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60384 })),
            Some((414, sim::Pos { x: 17760, y: 62112 })),
            Some((417, sim::Pos { x: 21024, y: 65184 })),
            Some((417, sim::Pos { x: 23904, y: 60384 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22176, y: 65376 })),
            Some((417, sim::Pos { x: 19680, y: 64992 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 18912, y: 60192 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
];

/// **The war each row's file carries** (item 5402), row for row with
/// [`THIRTY_FOURTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_THIRTY_FOURTH_OUT`, item 5402's drafts of 2026-12-19)
/// and held against each file. Every row carries one.
pub(crate) const THIRTY_FOURTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((137, 0xb2915de71c7d2f4c)), // row 22
    Some((119, 0xcea55b3a8b53364e)), // row 42
    Some((36, 0x0982a247330151a3)),  // row 64
    Some((61, 0xa53795b275f138d2)),  // row 79
    Some((151, 0x93b2da7f5642e908)), // row 84
    Some((58, 0xa107a5ae83c89829)),  // row 102
    Some((130, 0x568820e402a80917)), // row 134
    Some((137, 0xd48454a2d0de3751)), // row 139
];

/// **The thirty-fourth's pins**, row for row with [`THIRTY_FOURTH_ROWS`]:
/// `None` while a row is untaken (item 5402's declaration).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): rows 64, 84 and 134 are also earlier
/// batteries' rows at another size.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const THIRTY_FOURTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2592: row 22
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2593: row 42
    Some(super::held_out::FirstScore {
        last: Some(9177),
        found: super::held_out::Score {
            states: 9178,
            agreed: [
                5349, 5358, 9178, 5350, 5355, 5349, 5349, 5351, 5358, 5488, 5771, 5349,
            ],
            first: &[
                ("units", (5349, Some(2281192047), 217199649)),
                ("builds", (5358, Some(2416237839), 2237351834)),
                ("ammo", (5350, Some(794454645), 3696716821)),
                ("deaths", (5355, Some(2949983037), 2748464562)),
                ("groups", (5349, Some(2380937895), 1132213755)),
                ("guys", (5349, Some(383815207), 3476587703)),
                ("leaders", (5351, Some(2067104128), 1189577741)),
                ("cities", (5358, Some(1654342266), 2301837949)),
                ("items", (5443, Some(112408938), 3945019722)),
                ("goods", (5771, Some(919970940), 862299252)),
                ("world", (5349, Some(1736333718), 3563936069)),
            ],
            over: None,
        },
        // Item 5453: `Army::process`'s merge walks the record at the army's
        // index (run2824's packet at 5347). Who 7's army 0 shares 448 with
        // army 3 and hands its five to army 1, whose full 451 lists none.
        // The first parting 5349 (groups, guys, units, world) -> none:
        // every line whole to 9178.
        moved: Some(super::held_out::Score {
            states: 9178,
            agreed: [9178; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2594: row 64
    Some(super::held_out::FirstScore {
        last: Some(5466),
        found: super::held_out::Score {
            states: 5467,
            agreed: [
                5467, 5467, 5467, 5467, 5467, 5467, 5467, 5467, 5467, 5467, 5467, 5467,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2595: row 79
    Some(super::held_out::FirstScore {
        last: Some(14401),
        found: super::held_out::Score {
            states: 14402,
            agreed: [
                14274, 14402, 14402, 14402, 14402, 14402, 14402, 14402, 14402, 14402, 14402, 14402,
            ],
            first: &[("units", (11925, Some(2641426447), 1977415679))],
            over: None,
        },
        // Item 5432 (`docs/RECGAME.md` §197): a Bribe on a target killed
        // earlier in its frame writes the pair before `do_cast`'s liveness
        // kill. On 11,925 who 1's Spy (units record 261, TI 58) read
        // `cavarch_o`/`cavarch_uid` 51/592 in ours and 57/570 in the
        // original; ours now writes 57/570. Units agreeing 14,274 ->
        // 14,402, first 11,925 -> none: the row whole to its close on
        // 14,401.
        moved: Some(super::held_out::Score {
            states: 14402,
            agreed: [14402; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2596: row 84
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2597: row 102
    Some(super::held_out::FirstScore {
        last: Some(9393),
        found: super::held_out::Score {
            states: 9394,
            agreed: [
                9394, 9394, 9394, 9394, 9394, 9394, 9394, 9394, 9394, 9394, 9394, 9394,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2598: row 134
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2599: row 139
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The thirty-fourth's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_FOURTH_SCORES`] alone. Item 5402's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const THIRTY_FOURTH_LINE: (usize, usize) =
    super::held_out::line_of(&THIRTY_FOURTH_SCORES);

/// **The thirty-fourth battery** (item 5402; DECISIONS 179 §4, 188 §3), a
/// `Battery` from its declaration, so the fold, the seam walk, the game-end
/// walk, the as-found strata, the open line and `tools/repin_held.py`
/// (the lister's eight by run) read it as they read the thirty-three. Item
/// 5402 mints every file; row `k` is `run2592 + k`.
pub(crate) const THIRTY_FOURTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_FOURTH_LABEL,
    item: 5402,
    run: 2592,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_FOURTH,
    scores: &THIRTY_FOURTH_SCORES,
    scores_name: "THIRTY_FOURTH_SCORES",
    line: THIRTY_FOURTH_LINE,
    frames: THIRTY_FOURTH_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_second::THIRTY_SECOND_EIGHTS;
    use crate::diff::held_thirty_second::tests::{
        RULES, Setting, counts, read_declared, read_on_disk, settings,
    };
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
        for b in before() {
            for h in b.table {
                games.push(settings(&read_declared(h.info, h.players)));
            }
        }
        assert_eq!(before().len(), 33, "the thirty-three declared batteries");
        assert_eq!(games.len(), 264, "eight a battery");
        let all = counts(games.iter());
        let Some(d) = desk() else { return };
        let base = &d.lobbies[VALUE_BASE_ROW].captures[0];
        assert_eq!(
            own_seats(&d, VALUE_BASE_ROW),
            VALUE_BASE_OWN,
            "the base page's own seats, the carry check's computer seat"
        );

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
                // The seats beside it are the base's, every one (item
                // 5432, the pass's F7): a `--nation` that moved another
                // seat as well would otherwise pass.
                "human" => {
                    let (s0, b0) = (&rec.slots[0], &base.slots[0]);
                    if (s0.flags, s0.tribe) != (b0.flags, *v) {
                        wrong.push(format!(
                            "value {k}: seat 0 reads flags {} nation {}, not flags {} nation {v}",
                            s0.flags, s0.tribe, b0.flags
                        ));
                    }
                    wrong.extend(other_seats(k, &rec.slots, &base.slots, 0));
                    None
                }
                // The computer is the first seat the page adds, by index
                // and kind, and every other seat is the base's (item 5432,
                // the pass's F2): the human of seat 0 is nation 4 too, so
                // asking whether any seat holds the value passed on any file.
                "computer" => {
                    let (s, b) = (&rec.slots[VALUE_BASE_OWN], &base.slots[VALUE_BASE_OWN]);
                    if (s.flags, s.tribe) != (b.flags, *v) {
                        wrong.push(format!(
                            "value {k}: seat {VALUE_BASE_OWN} reads flags {} nation {}, \
                             not flags {} nation {v}",
                            s.flags, s.tribe, b.flags
                        ));
                    }
                    wrong.extend(other_seats(k, &rec.slots, &base.slots, VALUE_BASE_OWN));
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

    /// Value `k`'s seats other than `swept` that differ from the base's.
    fn other_seats(
        k: usize,
        rec: &[crate::recgame::Slot],
        base: &[crate::recgame::Slot],
        swept: usize,
    ) -> Vec<String> {
        (0..rec.len().max(base.len()))
            .filter(|&i| i != swept && rec.get(i) != base.get(i))
            .map(|i| format!("value {k}: seat {i} is not the base's"))
            .collect()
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

    /// The found column's digest over its first `rows` rows: FNV-1a over
    /// each row's words, `-` for a value with no take, a newline between.
    fn found_digest(col: &[Option<&str>], rows: usize) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for row in &col[..rows] {
            for b in row.unwrap_or("-").bytes().chain(std::iter::once(b'\n')) {
                h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        h
    }

    /// **The found column is never re-pinned** (DECISIONS 144 §2, 200 §2),
    /// and this is the test that says so in a lane: a row of
    /// [`VALUE_FOUND`] edited after its take moves a digest here. It can
    /// fail: one parted row read `whole` moves both digests at and past it.
    #[test]
    fn the_value_sweep_s_found_column_stands_as_found() {
        let got: Vec<(usize, u64)> = VALUE_FOUND_DIGESTS
            .iter()
            .map(|(rows, _)| (*rows, found_digest(&VALUE_FOUND, *rows)))
            .collect();
        assert_eq!(
            got, VALUE_FOUND_DIGESTS,
            "VALUE_FOUND is not as its takes found it: a landing that moves a value adds a \
             row to VALUE_MOVED and leaves the found column alone"
        );
        assert_eq!(
            VALUE_FOUND_DIGESTS.last().map(|(rows, _)| *rows),
            Some(VALUE_FOUND.len()),
            "the last digest covers the whole column"
        );
        let mut edited: Vec<Option<&str>> = VALUE_FOUND.to_vec();
        let k = edited
            .iter()
            .position(|s| s.is_some_and(|s| s != "whole" && !s.contains("refused")))
            .expect("a parted value");
        edited[k] = Some("whole");
        for (rows, digest) in VALUE_FOUND_DIGESTS {
            assert_eq!(
                found_digest(&edited, rows) != digest,
                k < rows,
                "value {k} read whole moves the digest of the first {rows} rows, and no other"
            );
        }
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

    /// **The batteries the thirty-fourth's listers count: the 33 before
    /// it** (item 5402's declaration), as each lister before counts those
    /// before its own battery: counted with its own eight, the value lister
    /// would read their values as held and the eight's lister their rows as
    /// played.
    pub(crate) fn before() -> &'static [&'static crate::diff::held_out::Battery] {
        let k = BATTERIES
            .iter()
            .position(|b| b.label == THIRTY_FOURTH_LABEL)
            .unwrap_or(BATTERIES.len());
        &BATTERIES[..k]
    }

    /// **The lister's eight** (item 5402's first act; DECISIONS 198 §4,
    /// 200 §2): item 5317's rule (`docs/RECGAME.md` §170) over the 264 games
    /// the 33 batteries declare. The candidates are the rule lobbies none of
    /// them holds at the Huge size: the thirty-third's start sweep's 41
    /// ([`SWEEP_ROWS`](crate::diff::held_thirty_third::SWEEP_ROWS)) less
    /// residue 9's eight, which the thirty-third declared there, less those
    /// the recipe refuses at the Huge size (the sweep's lister asked each,
    /// [`SWEEP_REFUSED`](crate::diff::held_thirty_third::tests::SWEEP_REFUSED)).
    /// Its print is each pick with the settings no Huge game held when it
    /// was taken.
    #[test]
    fn the_thirty_fourth_s_eight_are_the_least_covered_lobbies() {
        use crate::diff::held_thirty_second::tests::at_huge;
        use crate::diff::held_thirty_third::tests::SWEEP_REFUSED;
        use crate::diff::held_thirty_third::{SWEEP_ROWS, THIRTY_THIRD_ROWS};
        use std::collections::BTreeMap;
        assert_eq!(
            before().len(),
            33,
            "the thirty-three before the thirty-fourth"
        );
        let mut huge: BTreeMap<Setting, usize> = BTreeMap::new();
        let mut all: BTreeMap<Setting, usize> = BTreeMap::new();
        let mut played_huge = BTreeSet::new();
        let mut played = BTreeSet::new();
        for b in before() {
            for h in b.table {
                let r = read_declared(h.info, h.players);
                let at = r.info.get("MAP_SIZE").is_some_and(|s| s == "5");
                played.insert(h.row);
                if at {
                    played_huge.insert(h.row);
                }
                for s in settings(&r) {
                    *all.entry(s.clone()).or_insert(0) += 1;
                    if at {
                        *huge.entry(s).or_insert(0) += 1;
                    }
                }
            }
        }
        let rows: Vec<usize> = SWEEP_ROWS
            .iter()
            .copied()
            .filter(|r| !THIRTY_THIRD_ROWS.contains(r))
            .filter(|r| SWEEP_REFUSED.iter().all(|(refused, _)| refused != r))
            .collect();
        let Some(d) = desk() else { return };
        let not_huge: Vec<usize> = (0..d.lobbies.len())
            .filter(|r| !played_huge.contains(r))
            .collect();
        let unrefused: Vec<usize> = not_huge
            .iter()
            .copied()
            .filter(|r| SWEEP_REFUSED.iter().all(|(refused, _)| refused != r))
            .collect();
        assert_eq!(
            unrefused, rows,
            "the lobbies no game holds at the Huge size, less the refused"
        );
        let key = |row: usize,
                   s: &BTreeSet<Setting>,
                   huge: &BTreeMap<Setting, usize>,
                   all: &BTreeMap<Setting, usize>| {
            let mut h: Vec<usize> = s
                .iter()
                .map(|x| huge.get(x).copied().unwrap_or(0))
                .collect();
            let mut a: Vec<usize> = s.iter().map(|x| all.get(x).copied().unwrap_or(0)).collect();
            h.sort_unstable();
            a.sort_unstable();
            (h, a, row)
        };
        let mut left: Vec<(usize, BTreeSet<Setting>)> = rows
            .iter()
            .map(|&r| (r, at_huge(&read_on_disk(&d.lobbies[r].lines))))
            .collect();
        let mut lines = vec![format!(
            "The eight's lister: {} games over {} batteries, {} rows at the Huge size, {} candidates \
             ({} rule lobbies not at the Huge size, {} refused there)",
            8 * before().len(),
            before().len(),
            played_huge.len(),
            left.len(),
            not_huge.len(),
            not_huge.len() - left.len(),
        )];
        let mut chosen = Vec::new();
        for n in 0..8 {
            let (i, _) = left
                .iter()
                .enumerate()
                .min_by_key(|(_, (row, s))| key(*row, s, &huge, &all))
                .expect("a candidate");
            let (row, s) = left.remove(i);
            let new: Vec<String> = s
                .iter()
                .filter(|x| huge.get(*x).copied().unwrap_or(0) == 0)
                .map(|x| format!("{} {} ({})", x.0, x.1, all.get(x).copied().unwrap_or(0)))
                .collect();
            let (h, a, _) = key(row, &s, &huge, &all);
            lines.push(format!(
                "{}. row {row:>3} ({}, {}): {} | rarest Huge {:?}, every game {:?}",
                n + 1,
                d.lobbies[row].captures[0],
                if played.contains(&row) {
                    "declared at another size"
                } else {
                    "never declared"
                },
                if new.is_empty() {
                    "-".to_string()
                } else {
                    new.join(", ")
                },
                &h[..h.len().min(4)],
                &a[..a.len().min(4)],
            ));
            for x in &s {
                *huge.entry(x.clone()).or_insert(0) += 1;
                *all.entry(x.clone()).or_insert(0) += 1;
            }
            chosen.push(row);
        }
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(
            chosen,
            THIRTY_FOURTH_CHOSEN.to_vec(),
            "the eight the lister chooses\n{print}"
        );
        let mut sorted = chosen;
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            THIRTY_FOURTH_ROWS.to_vec(),
            "the rows, in row order"
        );
    }

    /// **The thirty-fourth's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-fourth's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_FOURTH`].
    fn battery_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_FOURTH, k)
    }

    /// Row `k`'s recording's name.
    fn battery_file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_FOURTH_FRAMES}.rcx",
            THIRTY_FOURTH.item_of(k),
            THIRTY_FOURTH_ROWS[k]
        )
    }

    /// **The thirty-fourth declaration** (item 5402's first act, before any
    /// file): each row of [`THIRTY_FOURTH_ROWS`] with [`THIRTY_FOURTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`THIRTY_FOURTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`THIRTY_FOURTH_HUMANS`]. `RON_HELD_OUT_PRINT=34`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_fourth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "34");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in THIRTY_FOURTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &THIRTY_FOURTH_EIGHTS,
                THIRTY_FOURTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                THIRTY_FOURTH_EIGHTS.teams.to_vec(),
                "row {row}: four teams of two"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 5; "),
                "row {row}: the Huge map: {info}"
            );
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_FOURTH_EXTENTS[k], THIRTY_FOURTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_FOURTH_ROUND_LAST);
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    d.lobbies[row].captures[0],
                    players
                        .iter()
                        .map(|p| format!("            {p:?},\n"))
                        .collect::<String>()
                ));
                humans.push(match &got {
                    Ok(h) => format!(
                        "    {},",
                        super::super::held_out::as_rust(&format!("{h:?}"))
                    ),
                    Err(why) => format!("    // row {row} refused: {why}"),
                });
                continue;
            }
            let want = &HELD_OUT_THIRTY_FOURTH[k];
            assert_eq!(
                (
                    row,
                    d.lobbies[row].captures[0].as_str(),
                    info.as_str(),
                    players,
                    digest
                ),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby the rule named, seated"
            );
            assert_eq!(
                got,
                Ok(THIRTY_FOURTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_FOURTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_FOURTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_FOURTH_HUMANS[k],
            THIRTY_FOURTH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-fourth's files are minted** (item 5402): opt-in by
    /// `RON_THIRTY_FOURTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_THIRTY_FOURTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's with [`TOGGLE`]'s pair, and [`WAR`], from
    /// round 1), closing on
    /// [`THIRTY_FOURTH_FRAMES`], never over a file. Each row's war prints
    /// as its [`THIRTY_FOURTH_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_thirty_fourth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_FOURTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_FOURTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_FOURTH_DRAFTS and RON_THIRTY_FOURTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_FOURTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_FOURTH_ROUND_LAST),
                Ok(THIRTY_FOURTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_FOURTH_HUMANS[k],
                THIRTY_FOURTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: THIRTY_FOURTH_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_FOURTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirty-fourth's war, measured on the drafts** (DECISIONS 188 §3,
    /// item 5402's declaration): opt-in by `RON_WAR_MEASURE=<dir>`, the
    /// mint's drafts. Each row's file is walked once, [`WAR`] with
    /// [`TOGGLE`], and printed as the twenty-eighth's
    /// `a_war_s_shape_is_measured_on_the_drafts` prints a shape: the war's
    /// packages by kind, its marches and their soldiers, how many are sent
    /// while the computers' AI is on (read off the file's own toggles), and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_FOURTH_WARS`] is the pin.
    #[test]
    fn the_thirty_fourth_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_FOURTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_FOURTH_HUMANS[k],
                THIRTY_FOURTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let toggles: Vec<i32> = w
                .orders
                .iter()
                .filter(|(_, _, c)| c.as_slice() == [Command::CheatAiToggle])
                .map(|o| o.0)
                .collect();
            let ai_on = |f: i32| toggles.iter().filter(|&&t| t <= f).count() % 2 == 0;
            let added = war_of(k, &w.orders);
            let (mut research, mut placed, mut levies) = (0, 0, 0);
            let mut marches: Vec<(i32, usize)> = Vec::new();
            for (f, _, cmds) in &added {
                match cmds.as_slice() {
                    [Command::Group { objects, .. }, Command::MoveTo { .. }] => {
                        marches.push((*f, objects.len()))
                    }
                    [_, Command::QueueUp { unit, .. }] if *unit == crate::script::ART_OF_WAR => {
                        research += 1
                    }
                    [_, Command::QueueUp { .. }] => levies += 1,
                    [_, Command::Build { .. }] => placed += 1,
                    other => panic!("row {row}: a war package of no kind: {other:?}"),
                }
            }
            let live = marches.iter().filter(|&&(f, _)| ai_on(f)).count();
            eprintln!(
                "WAR row {row} from {} levy {} toggles {toggles:?}: packages {} · research {research} · placed {placed} · levies {levies} · marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} · idle {} · over {:?}",
                WAR.from,
                WAR.levy,
                added.len(),
                marches.len(),
                live,
                marches.iter().map(|m| m.1).sum::<usize>(),
                marches.iter().map(|m| m.1).max().unwrap_or(0),
                marches.first().map(|m| m.0),
                marches.last().map(|m| m.0),
                w.idle.len(),
                w.over,
            );
        }
    }

    /// **The thirty-fourth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders with [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTY_FOURTH_WARS`] pins it), and the closing package on
    /// [`THIRTY_FOURTH_FRAMES`].
    #[test]
    fn the_thirty_fourth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_THIRTY_FOURTH.iter().enumerate() {
            let (Some(rcx), _) = battery_paths(k) else {
                eprintln!("skipping: no {}", battery_file_name(k));
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            assert_eq!(
                (
                    rec.options[size],
                    rec.options[crate::recgame::PLAYERS_OPTION]
                ),
                (5, 7),
                "row {}: the Huge map, eight seats",
                held.row
            );
            let active: Vec<_> = rec.slots.iter().filter(|s| s.active()).collect();
            assert_eq!(active.len(), held.players.len(), "row {}: seats", held.row);
            for (slot, row) in active.iter().zip(held.players) {
                let got = [
                    i64::from(slot.flags),
                    i64::from(slot.tribe),
                    i64::from(slot.who),
                    i64::from(slot.team),
                    i64::from(slot.handicap),
                    i64::from(slot.play),
                ];
                let want = ["flags", "tribe", "who", "team", "handicap", "play"]
                    .map(|key| field(row, key));
                assert_eq!(got, want, "row {}: {row}", held.row);
            }
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let war = war_of(k, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders_with(
                    &THIRTY_FOURTH_HUMANS[k],
                    THIRTY_FOURTH_ROUND_LAST,
                    TOGGLE
                ),
                "row {}: the building human's orders",
                held.row
            );
            let from = super::super::held_out::ROUND_EVERY * WAR.from;
            assert!(
                war.iter().all(|(f, p, _)| *f >= from && *p == 0),
                "row {}: the war is slot 0's, from round {}",
                held.row,
                WAR.from
            );
            assert_eq!(
                Some((war.len(), super::super::held_fought::war_digest(&war))),
                THIRTY_FOURTH_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_FOURTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirty-fourth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// One row a test since the pass of 2026-12-17, as the sixteenth to the
    /// twenty-eighth stand (`neon/gate-performance`): the gate schedules a
    /// game a slot, and a row's lane names its own row's test.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_22() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[0]);
    }

    /// Row 42 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_42() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[1]);
    }

    /// Row 64 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_64() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[2]);
    }

    /// Row 79 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_79() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[3]);
    }

    /// Row 84 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_84() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[4]);
    }

    /// Row 102 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_102() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[5]);
    }

    /// Row 134 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_134() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[6]);
    }

    /// Row 139 of [`the_thirty_fourth_held_out_games_score_as_pinned_row_22`]'s eight.
    #[test]
    fn the_thirty_fourth_held_out_games_score_as_pinned_row_139() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FOURTH, &[7]);
    }

    /// **The thirty-fourth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_fourth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_FOURTH);
    }
}
