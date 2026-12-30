//! **The end of a game the original closes** (item 5035, DECISIONS 173 §7;
//! `docs/LEADERS.md` §10.7).
//!
//! A held-out row carries `last: Some(l)` when the original ended the game
//! before the file's closing package. The take's receipt says so
//! (`ended_early`, `last_frame` = `l`), and the checksum hook prints no set
//! after the tick that ends the game: the last set is state `l`, and frame
//! `l` is the tick that ran and was never dumped. On run1702 (row 40) that
//! frame's coverage enters `City::capture`, `Leader::lost_a_city`,
//! `Leader::lost_capital`, `Leader::defeat_by`, `Leader::defeat`,
//! `Game::check_victory`, `Leader::victory` and `Game::process_end_game`
//! for the first time in the game: a conquest, decided on the tick the
//! original stops on.
//!
//! So the score asks of every such row whether our walk is over on the
//! state that tick makes, `l + 1`, and on none before: [`GAME_END`], the
//! rows whose `game_over` ours holds there, of the rows the original
//! closes. run1691's demand game was the same measure on one game
//! (`start_walk::the_demand_s_game_ends_on_the_tick_the_original_stops_on`).
//! [`ENDS`] pins how ours ends each: who won, who lost, and by what.

/// **The game's end, compared** (item 5035): the closed rows our walk is
/// over on the state the original's last tick makes and on none before, of
/// the rows the original closes (`FirstScore::last`, every battery).
/// Item 5093: (51, 51) -> (58, 58), the sixteenth's seven closed rows once
/// it is a battery, each on its tick. On its own base it read (56, 58):
/// rows 67 and 107 ended early in ours, over on 5961 against the original's
/// 6070 (run2084) and on 6249 against 7160 (run2085); items 5091 and 5092,
/// merged before its gate, end both on the tick. Item 5094: (58, 58) ->
/// (63, 64), the seventeenth's six closed rows: rows 9, 29, 49, 89 and 149
/// each on its tick (run2190 on 7226, run2191 on 9610, run2192 on 6275,
/// run2194 on 6344, run2197 on 12800); row 109 (run2195, parted on 2551)
/// is not over in ours by the original's close on 9657. Item 5106: (63,
/// 64) -> (64, 64): row 109's wonder site counts its rival on the live
/// clock, and run2195 is over on 9658, team 1 (`won` 0x0a) by
/// `victory_type` 1 over who 0 and 2 (`defeated` 0x05, `defeat_type` 5).
/// Item 5103: (64, 64) -> (65, 70), the eighteenth's six closed rows: row
/// 152 on its tick (run2212 on 7517); rows 32 and 52 end late in ours,
/// over on 4695 against the original's close on 4679 (run2206) and on 4732
/// against 4684 (run2207); rows 72 and 112 end early, on 6061 against 6153
/// (run2208) and on 12544 against 13013 (run2210); row 132 (run2211) is
/// not over in ours by the original's close on 11845. Item 5112: (65, 70)
/// stands; row 112 still ends early in ours, now on 12864 (run2210). Item
/// 5109: (65, 70) -> (66, 70): `check_hit` finds the shooter like any unit,
/// and row 32 (run2206) is over on 4680, its tick; row 72 (run2208) ends
/// early still, on 6138 against 6153 (6061 before). `ENDS` unchanged. Item
/// 5116: (66, 70) stands; row 112 is not over in ours by the original's
/// close on 13013 (run2210, parted on 8772). Item 5119: (66, 70) -> (67,
/// 70): the Russian Cossack arm is read live, and row 52 (run2207) is over
/// on 4685, its tick (4732 before). `ENDS` unchanged. Item 5121: (67, 70)
/// -> (68, 70): the muster's enemy search keeps the last of a tie, and row
/// 72 (run2208) is over on 6154, its tick (6138 before). `ENDS` unchanged.
/// Item 5127: (68, 70) -> (69, 70): a bribed decoy's closed slot is no
/// decoy, and row 112 (run2210) is over on 13014, its tick (not over by
/// the original's close before). `ENDS`: run2210 (0, 0, -1, -1) -> (0, 1,
/// -1, 0), seat 1 defeated on the tick as in the original's receipt.
/// Item 5126, the nineteenth's four closed rows: (69, 70) -> (71, 74).
/// Rows 80 and 100 are over on their ticks (7261 and 5281; run2262,
/// run2263); row 60 one state early, on 6062 against 6063 (run2261, parted
/// on 5815); row 40 early, on 9671 against 15334 (run2260, parted on 4134).
/// Item 5135: (71, 74) -> (72, 74): the caravan's partner walk goes leader
/// by leader, and row 60 (run2261) is over on 6063, its tick (6062 before).
/// `ENDS` unchanged. Item 5132: (72, 74) stands; row 132 (run2211) is
/// over in ours on 11773, early against 11845 (not over before): `come_out`'s
/// Oil Platform arm moved its first parting 3465 -> 3831. Item 5146:
/// (72, 74) -> (73, 74): row 132 (run2211) is over on 11846, its tick
/// (11773 before); `set_type` seats a re-typed patriot's guy 0 on its
/// point, the first parting 4328 -> 4873. `ENDS` unchanged. Item 5169:
/// (73, 74) -> (74, 74): row 40 (run2260) is over on 15334, its tick
/// (11198 before); a building made mid-walk is reached only ahead of the
/// cursor (`docs/RECGAME.md` §56). Every game the original closes ends on
/// its tick in ours. Item 5145, the twentieth's five closed rows: (74, 74)
/// -> (77, 79). Rows 10, 50 and 70 are over on their ticks (10027, 5416
/// and 8565; run2347, run2349, run2350), row 10 won by team 3 (`won`
/// 0xa0, seats 5 and 7; victory type 1); row 30 is not over in ours by the
/// original's close on 13714 (run2348, parted on 4958); row 130 early, on
/// 5188 against 5788 (run2353, parted on 524). Item 5184 (`docs/RECGAME.md`
/// §66): (77, 79) -> (78, 79). Row 30 is over on its tick, 13715 (run2348,
/// now parted on 6286), won by team 3 as row 10 is (`won` 0xa0, `defeated`
/// 0x5f, victory type 1, defeat type 5). Item 5188 (§70): (78, 79) ->
/// (77, 79), **a named regression**: row 30 parts on 7138 now (6286
/// before), and ours is not over by the original's close on 13714 (`ENDS`:
/// run2348 (160, 95, 1, 5) -> (0, 0, -1, -1)). Its end on 13715 came on a
/// game parted from 6286; the row's walk from 7138 is the next word's.
/// Item 5191 (§72): (77, 79) -> (78, 79). Row 130 is scored against
/// run2377, a third take on run2353's line that sides with run2359; the
/// original closes it on 5847 (5787 in run2353, the odd take), and ours is
/// over on 5848, its tick (`ENDS`: run2353 -> run2377, (0, 1, -1, 0)).
/// Item 5190 (§74): (78, 79) -> (79, 79), item 5188's regression
/// mended. Row 30 parts on 9769 now and is over on its tick again,
/// 13715, won by team 3 as theirs (`ENDS`: run2348 (0, 0, -1, -1) ->
/// (160, 95, 1, 5)).
/// Item 5178, the twenty-first's five closed rows: (79, 79) -> (81, 84).
/// Rows 5 and 145 are over on their ticks (8503 and 6877; run2366,
/// run2373), the human defeated; row 65 is not over in ours by the
/// original's close on 14510 (run2369, parted on 6583); row 85 early, on
/// 9909 against 13333 (run2370, parted on 2560); row 105 early, on 16015
/// against 17338, won by team 3 (`won` 0xa0, seats 5 and 7; victory type
/// 1; run2371, parted on 6485).
/// Item 5195 (`docs/RECGAME.md` §78): (81, 84) -> (82, 84). Row 85 parts
/// on 9328 now (2560 before) and is over on its tick, 13333, won by team 3
/// (`ENDS`: run2370 (0, 1, -1, 0) -> (160, 95, 1, 5)).
/// Item 5196 (§79): the count unmoved. Row 105 parts on 7749 now and is
/// not over in ours by the original's close on 17337, as row 65
/// (`ENDS`: run2371 (160, 95, 1, 5) -> (0, 0, -1, -1)).
/// Item 5207 (§86): (82, 84) -> (83, 84). Row 65 is whole and over on its
/// tick, 14511 after the original's close on 14510, slot 0 defeated (type
/// 0) as theirs; 14236 before (`ENDS`: run2369 unmoved, (0, 1, -1, 0)).
/// Item 5205 (§79): (83, 84) -> (84, 84). Row 105 is whole and over on
/// its tick, 17338, won by team 3 (`won` 0xa0, seats 5 and 7; victory type
/// 1; `ENDS`: run2371 (0, 0, -1, -1) -> (160, 95, 1, 5)).
/// Item 5198, the twenty-second's three closed rows: (84, 84) -> (87, 87).
/// Rows 55, 75 and 95 are over on their ticks (5189, 4220 and 4337;
/// run2396 to run2398), the human defeated (`defeated` 0x01, defeat type
/// 0), row 95 though it parted on 3421.
/// Item 5212, the twenty-third's five closed rows: (87, 87) -> (89, 92).
/// Rows 83 and 143 are over on their ticks (4536 and 13509; run2409 and
/// run2412), the human defeated (`defeated` 0x01, defeat type 0). Rows 43
/// and 63 are not over in ours by the original's close on 5104 and 9829
/// (run2407, run2408; parted on 3393 and 7275). Row 103 is over in ours on
/// 16367 against the original's 21684 (run2410; parted on 4415), won by
/// team 3 (`won` 0xa0, victory type 1, defeat type 5).
/// Item 5214, the twenty-third's row 43 whole (RECGAME §94): (89, 92) ->
/// (90, 92). Row 43 is over on its tick, 5105 (run2407), the human defeated
/// (`defeated` 0x01, defeat type 0; `ENDS`: run2407 (0, 0, -1, -1) ->
/// (0, 1, -1, 0)).
/// Item 5220, row 63's three lines left: (90, 92) -> (91, 92). Row 63 is
/// over on its tick (9830 against the original's close on 9829; run2408),
/// the human defeated (`defeated` 0x01, defeat type 0), though units,
/// groups and guys part on 9455, 8691 and 9485 (`ENDS`: run2408 (0, 0, -1,
/// -1) -> (0, 1, -1, 0)).
/// Item 5226 (`docs/RECGAME.md` §105): (91, 92) -> (92, 92). Row 103 parts
/// on 12136 now (6583 before) and is over on its tick, 21684 after the
/// original's close on 21683, where ours was over on 16367; won by seats 4
/// and 6 (`won` 0x50; victory type 1; `defeated` 0xaf, defeat type
/// 5; `ENDS`: run2410 (160, 95, 1, 5) -> (80, 175, 1, 5)). The winner is
/// ours' alone: the leaders line parts on 12136, so no dump confirms it.
/// Item 5218, the twenty-fourth's five closed rows: (92, 92) -> (95, 97).
/// Rows 33, 73 and 113 are over on their ticks (5853, 5031 and 5629;
/// run2425, run2427 and run2429), the human defeated (`defeated` 0x01,
/// defeat type 0). Row 93 is not over in ours by the original's close on
/// 7474 (run2428), though all twelve lines agree to it. Row 133 is over in
/// ours on 14484 against the original's close on 20235 (run2430; parted on
/// 7725), the human defeated (`defeated` 0x01, defeat type 0).
/// Item 5228 (`docs/RECGAME.md` §108): (95, 97) -> (96, 97). Row 133 parts
/// on 9803 now (7725 before) and is over on its tick, 20236 after the
/// original's close on 20235, where ours was over on 14484; won by seats 1
/// and 3 (`won` 0x0a, victory type 1; `defeated` 0xf5, defeat type 5;
/// `ENDS`: run2430 (0, 1, -1, 0) -> (10, 245, 1, 5)). The winner is ours'
/// alone: the leaders line parts on 16772, so no dump confirms it.
/// Item 5230, the twenty-fifth's two closed rows: (96, 97) -> (97, 99).
/// Row 148 is over on its tick (6481 after the original's close on 6480;
/// run2442), the human defeated (`defeated` 0x01, defeat type 0). Row 88
/// is over in ours on 6159 against the original's close on 6157 (run2439),
/// a frame past the tick, though all twelve lines agree to it; the human
/// defeated (`defeated` 0x01, defeat type 0).
/// Item 5241, the twenty-sixth's six closed rows: (97, 99) -> (102, 105).
/// Rows 38, 58, 78, 138 and 158 are over on their ticks (9173, 13503,
/// 6830, 7957 and 20103; run2448, run2449, run2450, run2453 and run2454),
/// the human defeated (`defeated` 0x01, defeat type 0) on each. Row 98
/// (run2451) is not over in ours by the original's close on 10975: it
/// parts on 9155, and no slot is won or defeated in ours.
/// Item 5247 (`docs/RECGAME.md` §126): (102, 105) -> (103, 105). Row 98 is
/// whole on all twelve lines to the original's close on 10975 and over on
/// its tick, 10976 (run2451), the human defeated (`defeated` 0x01, defeat
/// type 0; `ENDS`: run2451 (0, 0, -1, -1) -> (0, 1, -1, 0)).
/// Item 5249 (`docs/RECGAME.md` §128): (103, 105) -> (105, 105). Row 93
/// (run2428) is over on its tick, 7475, by the world's end: Armageddon's
/// count 60 of 60 on state 7474, `Game::defeat_all` at `process_victory`'s
/// head, every seat defeated by type 8 and none won (`ENDS`: run2428 (0,
/// 0, -1, -1) -> (0, 255, -1, 8)). Row 88 (run2439) is over on its tick,
/// 6158 (6159 before): the human's capital `0/2000` falls on 6157 to the
/// dead captor `1/106`, whose round theirs' `check_capture` takes with no
/// liveness asked (`ENDS` unchanged, (0, 1, -1, 0)). Every game the
/// original closes ends on its tick in ours.
/// Item 5245, the twenty-seventh's five closed rows: (105, 105) -> (108,
/// 110). Rows 66, 126 and 146 are over on their ticks (6917, 11934 and
/// 10959; run2460, run2463 and run2464), the human defeated (`defeated`
/// 0x01, defeat type 0) on each. Row 46 (run2459) is not over in ours by
/// the original's close on 7434: it parts on 5607, and no slot is won or
/// defeated in ours. Row 86 is over in ours on 9741 against the
/// original's close on 11481 (run2461; parted on 4585), the human
/// defeated (`defeated` 0x01, defeat type 0).
/// Item 5258, row 46's two armies on one index: (108, 110) -> (109, 110).
/// Row 46 is over on its tick (7435; run2459), the human defeated
/// (`defeated` 0x01, defeat type 0), where it was not over by 7434.
/// Item 5260 (`docs/RECGAME.md` §139): (109, 110) -> (110, 110). Row 86
/// (run2461) is over on its tick, 11482 (9741 before): who=7's army 3,
/// listing nobody on group 455's index, walks and normalizes the record,
/// and ten lines agree to the close; the human defeated (`ENDS`
/// unchanged, (0, 1, -1, 0)).
/// Item 5256, the twenty-eighth (`docs/RECGAME.md` §135): (110, 110) ->
/// (114, 115). Rows 56, 76, 96 and 156 (run2474 to run2476, run2479) are
/// over on their ticks, 9219, 5540, 3923 and 8788, the human defeated
/// (0, 1, -1, 0). Row 36 (run2473) is pinned to 22,819, where the original
/// refused the replay (`CommandPackage::process_group --- broken replay`),
/// not where its game ended; ours is not over there (0, 0, -1, -1).
/// Item 5273 (`docs/RECGAME.md` §152): (114, 115) -> (114, 114). Row 36 is
/// run2481, taken with the report ignored to 24,000, so it is no row the
/// original closes; run2473 leaves `ENDS`.
/// Item 5272, the twenty-ninth (`docs/RECGAME.md` §151): (114, 114) ->
/// (116, 117). Rows 81 and 121 (run2486, run2488) are over on their ticks,
/// 5396 and 12167, the human defeated (0, 1, -1, 0). Row 61 (run2485) is
/// over in ours on 9905 against the original's close on 10189 (parted on
/// 7377), the human defeated (0, 1, -1, 0).
/// Item 5295 (`docs/RECGAME.md` §158): (116, 117) -> (117, 117). Row 61
/// (run2485) is over in ours on its tick, 10190, as the original closes it
/// on 10189.
/// Item 5288, the thirtieth (`docs/RECGAME.md` §157): (117, 117) ->
/// (120, 122). Rows 71 and 91 (run2496, run2497) are over on their ticks,
/// 9068 and 9223, the human defeated (0, 1, -1, 0); row 31 (run2494) on
/// its tick, 12136, parted on 5785, a team's victory: won `0xa0`, defeated
/// `0x5f` (1, 5). Row 111 (run2498) is over in ours on 17183 against the
/// original's close on 17787 (parted on 3415): won `0x50`, defeated `0xaf`
/// (1, 5). Row 131 (run2499) is not over in ours against the original's
/// close on 9535 (parted on 3766): no slot won or defeated (0, 0, -1, -1).
/// Item 5302 (`docs/RECGAME.md` §161): (120, 122) -> (121, 122). Row 131
/// (run2499) is over in ours on its tick, 9536, as the original closes it
/// on 9535, the human defeated: `ENDS` (0, 0, -1, -1) -> (0, 1, -1, 0).
/// Item 5303 (`docs/RECGAME.md` §164): (121, 122) unmoved. Row 111
/// (run2498), parted on 4554 now, is over in ours on 11514, still short of
/// the original's close on 17787, and with the human defeated: `ENDS`
/// (0x50, 0xaf, 1, 5) -> (0, 1, -1, 0).
/// Item 5300, the thirty-first (`docs/RECGAME.md` §165): (121, 122) ->
/// (124, 126). Rows 77 and 137 (run2512, run2515) are over on their ticks,
/// 8381 and 19062, the human defeated (0, 1, -1, 0); row 97 (run2513) on
/// its tick, 6929, every slot defeated: defeated `0xff`, defeat type 8
/// (0, 0xff, -1, 8). Row 37 (run2510) is not over in ours against the
/// original's close on 18538 (parted on 11513): no slot won or defeated
/// (0, 0, -1, -1).
/// Item 5315 (`docs/RECGAME.md` §168): (124, 126) -> (125, 126). Row 37
/// (run2510) is whole and over on its tick, 18538, the human defeated
/// (0, 1, -1, 0).
/// Item 5311 (`docs/RECGAME.md` §169): (125, 126) -> (126, 126). Row 111
/// (run2498), parted on 16311 now, is over in ours on its tick, 17788, as
/// the original closes it on 17787, a team's victory: `ENDS` (0, 1, -1, 0)
/// -> (0x50, 0xaf, 1, 5).
/// Item 5355, the thirty-second (`docs/RECGAME.md` §185): (126, 126) ->
/// (127, 128). Row 27 (run2530) is over in ours on its tick, 8730, as the
/// original closes it on 8729, the human defeated (0, 1, -1, 0). Row 19
/// (run2528), parted on state 0, is over in ours on 19832 against the
/// original's close on 23759, the human defeated (0, 1, -1, 0).
/// Item 5360: (127, 128) stands. Row 19 (run2528) seats its empires by the
/// active rank, its first parting 0 -> 1, and is not over in ours by the
/// original's close on 23759 (19832 before): `ENDS` (0, 1, -1, 0) -> (0, 0,
/// -1, -1), re-pinned by the driver on the merged tree (DECISIONS 161 §2).
/// Item 5371 (`docs/RECGAME.md` §190): (127, 128) -> (128, 128). Row 19
/// (run2528), whole now, is over in ours on its tick, 23760, as the
/// original closes it on 23759, the human defeated: `ENDS` (0, 0, -1, -1)
/// -> (0, 1, -1, 0).
/// The pass of 2026-12-18, second, the thirty-third as found (runs 2582 to
/// 2589; DECISIONS 198 §4): (128, 128) -> (130, 132). The original closes
/// four of the eight. Rows 9 (run2582, 17052) and 89 (run2586, 10070),
/// whole, are over in ours on their ticks, the human defeated. Row 29
/// (run2583), parted on 14237, is not over in ours by the original's close
/// on 14871. Row 129 (run2588), parted on 3744, is over in ours on 6010
/// against the original's 7331.
/// Item 5381 (`docs/RECGAME.md` §193): (130, 132) -> (131, 132). Row 129
/// (run2588), whole now, is over in ours on its tick, 7332, as the
/// original closes it on 7331, the human defeated: `ENDS` unchanged.
/// Item 5393 (`docs/RECGAME.md` §195): (131, 132) unchanged. Row 29
/// (run2583), parted on 14317 now, is over in ours on 14902, the human
/// defeated, where the original closes it on 14871 and ours was not over
/// by then before: `ENDS` (0, 0, -1, -1) -> (0, 1, -1, 0).
/// Item 5402, the thirty-fourth as found (runs 2592 to 2599; DECISIONS 198
/// §4, `docs/RECGAME.md` §196.2): (131, 132) -> (134, 136). The original
/// closes four of the eight. Rows 64 (run2594, 5466), 79 (run2595, 14401)
/// and 102 (run2597, 9393) are over in ours on their ticks, the human
/// defeated; row 79 parts on 11925 in `units` alone. Row 42 (run2593),
/// parted on 5349, is not over in ours by the original's close on 9177.
/// Item 5452 (`docs/RECGAME.md` §199): (134, 136) -> (135, 136). Row 29
/// (run2583), whole now, is over in ours on its tick, 14872, as the
/// original closes it on 14871, the human defeated (14902 before).
/// Item 5453, row 42 whole (`Army::process`'s merge walks the record at
/// the army's index, `docs/RECGAME.md` §198): (135, 136) -> (136, 136).
/// Run2593 is over in ours on 9178, the human defeated: `ENDS` (0, 0, -1,
/// -1) -> (0, 1, -1, 0).
/// Item 5425, the thirty-fifth (runs 2825 to 2832, `docs/RECGAME.md` §200):
/// (136, 136) -> (143, 143). The original closes seven of the eight, each
/// on the human's defeat, and ours is over on each tick, the human defeated:
/// rows 1021, 1100, 1111 and 1112 (runs 2825, 2829, 2830, 2831) on 17052,
/// 1035 (run2826) on 10322, 1087 (run2828) on 14512, and 1169 (run2832,
/// parted on 18410) on 18594. None ends on its value's victory.
/// The pass of 2026-12-21, second, the thirty-sixth (runs 2841 to 2848,
/// `docs/DECISIONS.md` entry 206 §4): (143, 143) -> (145, 151). The
/// original closes all eight, each a game set to end on one arm of
/// `GameDaemon::process_victory`, and every one agrees on the twelve lines
/// to its close. Ours is over on the tick of two: row 2005 (run2846) on
/// 20454, the wonder arm, slots 5 and 7 the winners; row 2006 (run2847) on
/// 17053, the human defeated, its territory arm never firing (a twin of
/// row 9). **Ours is not over on six**: row 2000 (run2841, the score goal,
/// closed on 5316), rows 2001 and 2002 (run2842, run2843, the time limit,
/// 13500), rows 2003 and 2004 (run2844, run2845, the chairs' first round,
/// 1800) and row 2007 (run2848, the income, 8481): ours has none of those
/// four arms, and the checksum score ends where the original does.
/// Item 5484: (145, 151) -> (147, 151), the score goal's arm and the
/// income's (`docs/RECGAME.md` §209). Row 2000 (run2841) is over on 5317,
/// slots 4 and 6 the winners by type 4, their mean 991 then 1000 of 1000 on
/// that tick; row 2007 (run2848) on 8482, slots 5 and 7 by type 5, their
/// mean 99 then 100 of 100. Slot 6's own 1029 and slot 5's own 106 stood
/// past the goal before it. Four are left, the time limit's two and the
/// chairs' two.
/// Item 5485 (`docs/RECGAME.md` §210), the time limit's arm:
/// (147, 151) -> (149, 151). Rows 2001 and 2002 (run2842, run2843) are over
/// on 13501, the tick after the original's close on 13500, by type 6 and
/// the cascade: row 2001 won by slots 1 and 3, team 1's mean score the best
/// (3755 to 3729), row 2002 by slots 0 and 2, the defenders. The chairs'
/// two are left.
/// Item 5486 (`docs/RECGAME.md` §211), the chairs' arm: (149, 151) ->
/// (151, 151). Rows 2003 and 2004 (run2844, run2845) are over on 1801, the
/// tick after the original's close on 1800, on the human's defeat by type 4,
/// and nobody wins. Row 2003 goes the team way and loses the lowest of each
/// team, slots 0, 5, 3 and 4 (276, 351, 403, 404); row 2004 the seat way,
/// slot 0 alone (274 to the next 333). The takes tell the two apart:
/// `Army::stop` is entered on 1800 in run2844 and never in run2845, and
/// every computer holds two armies there and the human none.
/// The pass of 2026-12-22, the thirty-seventh (runs 2850 to 2857) and the
/// thirty-eighth (runs 2858 to 2865): (151, 151) -> (164, 166). The original
/// closes fifteen of the sixteen, thirteen on the frame `PREDICTED` and
/// `THIRTY_EIGHTH_PREDICTED` name. **Two parted games end otherwise in
/// ours**: row 2017 (run2859, the Tech Race) closes on 11587, a `Leader::victory`, and
/// ours is not over there (predicted 12362); row 2019 (run2861,
/// `ELIMINATION` 2) closes on 21309 and ours is over on 20807. Each parts its
/// lines long before its end (2733, 14587), so neither says an end arm is
/// wrong. Row 2020 (run2862, `ELIMINATION` 3) is not over at 24000 on either
/// side since item 5536 (ours was over on 14597), so it is no closed row.
/// Item 5534 made row 2017 whole: (164, 166) -> (165, 166). Ours is over on
/// 11588 with the original, a Tech Race (`victory_type` 3) won by the team of
/// slots 4 and 6. Item 5535 closed the last: (165, 166) -> (166, 166), row
/// 2019 over with the original on 21309 (20807 before), slots 0 and 4 down.
/// The pass of 2026-12-23, the thirty-ninth as found (runs 2890 to 2897;
/// `docs/RECGAME.md` §223): (166, 166) -> (168, 168). The original closes
/// two of the eight, each on the frame `THIRTY_NINTH_PREDICTED` names, and
/// ours is over on each tick by the wonder (type 1): row 2025 (run2891) on
/// 10894, slots 4 and 6 the winners, and row 2026 (run2892) on 10381, slots
/// 4 to 7. Both parted long before (7828, 3765), so who won is ours' alone.
/// The pass of 2026-12-24, the fortieth as found (runs 2929 to 2936;
/// `docs/RECGAME.md` §239): (168, 168) -> (171, 171). The original closes
/// three of the eight, each on the frame `FORTIETH_PREDICTED` names, and
/// ours is over on each tick by the wonder (type 1): row 2034 (run2931) on
/// 11189, slots 3 to 5 the winners; row 2038 (run2935) on 13336 and row 2039
/// (run2936) on 11040, slots 6 and 7. Row 2038 is whole to its close.
/// The pass of 2026-12-24, evening, the forty-first as found (runs 2954 to
/// 2961; `docs/RECGAME.md` §248.6): (171, 171) -> (172, 175). The original
/// closes four of the eight, and ours ends one with it: row 2047 (run2961)
/// on 6891, whole to its close. **Three are off their tick**, each parted
/// long before: row 2040 (run2954) is over on 12336 where the original's
/// close asks 12335, row 2041 (run2955) on no state to 16125 for 16061, and
/// row 2043 (run2957) on 12142 for 15067 (12588 since item 5630 built its
/// start as the original does, and still off).
/// Item 5623: (172, 175) -> (174, 175). An ally's sight under `ALLY_LOS`
/// (`docs/LEADERS.md` §10.2) ends rows 2040 and 2041 on their ticks, 12335 and
/// 16061; row 2040 is whole to its close, and row 2041 (slots 1, 3 and 7 by the
/// wonder) since item 5642.
/// Item 5631: row 2043's end goes 12588 to 15374 (`FORTY_FIRST_PREDICTED`), past
/// the 64 states this walk goes beyond the original's, so it is over on none.
/// Item 5641: (174, 175) -> (175, 175). Row 2043 is whole, and over on its
/// tick, 15067, slots 6 and 7 the winners by the wonder. Every game the
/// original closed before the forty-second ends on its tick in ours.
/// The forty-second as found, 2026-12-25 (runs 2972 to 2979; `docs/RECGAME.md`
/// §263.6), merged over it: (175, 175) -> (176, 177). The original closes two of
/// the eight: row 2050 (run2974) on 14311 with ours, as predicted, slots 5 and 7
/// by the wonder; **row 2048 (run2972) on 10658, where ours, parted from 865, is
/// over on no state**.
/// Item 5665: (176, 177) -> (177, 177). Row 2048, parted on 4736 alone in
/// `units`, is over on its tick, slots 6 and 7 the winners by the wonder.
/// The forty-third as found, 2026-12-27 (runs 2995 to 3002; `docs/RECGAME.md`
/// §269.6): (177, 177) -> (177, 179). The original closes two of the eight and
/// ours ends neither with it: row 2059 (run2998) on 14400, ours, parted from
/// 3218, over on 8826; row 2061 (run3000) on 10416, ours over on no state.
/// Item 5687: (177, 179) -> (178, 179). Row 2061 is whole, and over on its tick,
/// slot 0 the loser (`docs/RECGAME.md` §274).
/// Item 5688: (178, 179) -> (179, 179). Row 2059 is whole, and over on its
/// tick, slot 0 defeated by slot 4.
#[cfg(test)]
pub(crate) const GAME_END: (usize, usize) = (179, 179);

/// **The closed games ours does not end on the original's tick, by run**: none today.
/// [`GAME_END`]'s first number is the closed rows less these. A battery the original
/// closes a parted game of lands with that game's run here (the forty-third's 2998 and
/// 3000, as found), and the landing that brings it to its tick takes it out: a run named
/// here that ends on its tick is red, as one off it and not named is.
#[cfg(test)]
pub(crate) const OFF_TICK: &[usize] = &[];

/// How ours ends each closed row, run for run: `(run, won, defeated,
/// victory_type, defeat_type)`, the two slot masks and the types of the
/// lowest slot of each on the state ours is first over (−1 where none).
/// Who won is ours' word: the original's coverage takes say only that a
/// victory ran (run1702, run2037) or never did (run1952), and its sets stop
/// one state short of the decision.
#[cfg(test)]
pub(crate) const ENDS: &[(usize, u8, u8, i32, i32)] = &[
    (1702, 2, 1, 0, 0),
    (1703, 2, 1, 0, 0),
    (1704, 2, 1, 0, 0),
    (1705, 2, 1, 0, 0),
    (1731, 2, 1, 0, 0),
    (1732, 2, 1, 0, 0),
    (1733, 2, 1, 0, 0),
    (1736, 2, 1, 0, 0),
    (1746, 2, 1, 0, 0),
    (1747, 2, 1, 0, 0),
    (1748, 2, 1, 0, 0),
    (1763, 2, 1, 0, 0),
    (1776, 6, 1, 0, 0),
    (1778, 6, 1, 0, 0),
    (1789, 6, 1, 0, 0),
    (1791, 6, 1, 0, 0),
    (1793, 6, 1, 0, 0),
    (1794, 0, 1, -1, 0),
    (1805, 6, 1, 0, 0),
    (1807, 6, 1, 0, 0),
    (1902, 6, 1, 0, 0),
    (1904, 6, 1, 0, 0),
    (1908, 6, 1, 0, 0),
    (1937, 6, 1, 0, 0),
    (1939, 6, 1, 0, 0),
    (1940, 2, 5, 1, 5),
    (1941, 6, 1, 0, 0),
    (1943, 6, 1, 0, 0),
    (1951, 6, 1, 2, 5),
    (1952, 0, 1, -1, 0),
    (1953, 6, 1, 0, 0),
    (1957, 6, 1, 0, 0),
    (1977, 6, 1, 0, 0),
    (1995, 6, 1, 0, 0),
    (1996, 0, 1, -1, 0),
    (1997, 6, 1, 0, 0),
    (1998, 0, 1, -1, 0),
    (1999, 6, 1, 0, 0),
    (2000, 2, 5, 1, 5),
    (2001, 6, 1, 0, 0),
    (2012, 6, 1, 0, 0),
    (2014, 6, 1, 0, 0),
    (2034, 6, 1, 0, 0),
    (2036, 6, 1, 0, 0),
    (2037, 5, 2, 1, 5),
    (2040, 6, 1, 0, 0),
    (2070, 0, 1, -1, 0),
    (2071, 6, 1, 0, 0),
    (2072, 0, 1, -1, 0),
    (2073, 6, 1, 0, 0),
    (2074, 0, 1, -1, 0),
    (2079, 0, 1, -1, 0),
    (2082, 0, 1, -1, 0),
    (2083, 0, 1, -1, 0),
    (2084, 0, 1, -1, 0),
    (2085, 0, 1, -1, 0),
    (2089, 0, 1, -1, 0),
    (2090, 0, 1, -1, 0),
    (2190, 0, 1, -1, 0),
    (2191, 0, 1, -1, 0),
    (2192, 0, 1, -1, 0),
    (2194, 0, 1, -1, 0),
    (2195, 10, 5, 1, 5),
    (2197, 0, 1, -1, 0),
    (2206, 0, 1, -1, 0),
    (2207, 0, 1, -1, 0),
    (2208, 0, 1, -1, 0),
    (2210, 0, 1, -1, 0),
    // Item 5132: row 132 is first over on 11773 in ours (no end before),
    // 72 states short of the original's 11845; its first parting is 3831.
    (2211, 10, 245, 1, 5),
    (2212, 0, 1, -1, 0),
    (2260, 0, 1, -1, 0),
    (2261, 0, 1, -1, 0),
    (2262, 0, 1, -1, 0),
    (2263, 0, 1, -1, 0),
    (2347, 160, 95, 1, 5),
    (2348, 160, 95, 1, 5),
    (2349, 0, 1, -1, 0),
    (2350, 0, 1, -1, 0),
    (2366, 0, 1, -1, 0),
    // Item 5203: row 65 parts on 13677 now, and ours is over on 14236 with
    // slot 0 defeated (type 0), where it held no end before. Item 5207:
    // whole, and over on its tick, 14511, with the same defeat.
    (2369, 0, 1, -1, 0),
    (2370, 160, 95, 1, 5),
    (2371, 160, 95, 1, 5),
    (2373, 0, 1, -1, 0),
    (2377, 0, 1, -1, 0),
    (2396, 0, 1, -1, 0),
    (2397, 0, 1, -1, 0),
    (2398, 0, 1, -1, 0),
    (2407, 0, 1, -1, 0),
    (2408, 0, 1, -1, 0),
    (2409, 0, 1, -1, 0),
    (2410, 80, 175, 1, 5),
    (2412, 0, 1, -1, 0),
    (2425, 0, 1, -1, 0),
    (2427, 0, 1, -1, 0),
    // Item 5249: the world's end, every seat defeated by type 8.
    (2428, 0, 255, -1, 8),
    (2429, 0, 1, -1, 0),
    (2430, 10, 245, 1, 5),
    (2439, 0, 1, -1, 0),
    (2442, 0, 1, -1, 0),
    (2448, 0, 1, -1, 0),
    (2449, 0, 1, -1, 0),
    (2450, 0, 1, -1, 0),
    (2451, 0, 1, -1, 0),
    (2453, 0, 1, -1, 0),
    (2454, 0, 1, -1, 0),
    (2459, 0, 1, -1, 0),
    (2460, 0, 1, -1, 0),
    (2461, 0, 1, -1, 0),
    (2463, 0, 1, -1, 0),
    (2464, 0, 1, -1, 0),
    (2474, 0, 1, -1, 0),
    (2475, 0, 1, -1, 0),
    (2476, 0, 1, -1, 0),
    (2479, 0, 1, -1, 0),
    (2485, 0, 1, -1, 0),
    (2486, 0, 1, -1, 0),
    (2488, 0, 1, -1, 0),
    (2494, 0xa0, 0x5f, 1, 5),
    (2496, 0, 1, -1, 0),
    (2497, 0, 1, -1, 0),
    (2498, 0x50, 0xaf, 1, 5),
    (2499, 0, 1, -1, 0),
    (2510, 0, 1, -1, 0),
    (2512, 0, 1, -1, 0),
    (2513, 0, 0xff, -1, 8),
    (2515, 0, 1, -1, 0),
    (2528, 0, 1, -1, 0),
    (2530, 0, 1, -1, 0),
    (2582, 0, 1, -1, 0),
    (2583, 0, 1, -1, 0),
    (2586, 0, 1, -1, 0),
    (2588, 0, 1, -1, 0),
    (2593, 0, 1, -1, 0),
    (2594, 0, 1, -1, 0),
    (2595, 0, 1, -1, 0),
    (2597, 0, 1, -1, 0),
    (2825, 0, 1, -1, 0),
    (2826, 0, 1, -1, 0),
    (2828, 0, 1, -1, 0),
    (2829, 0, 1, -1, 0),
    (2830, 0, 1, -1, 0),
    (2831, 0, 1, -1, 0),
    (2832, 0, 1, -1, 0),
    (2841, 0x50, 0xaf, 4, 5),
    // Item 5485: the time limit, team 1's best score; then team 0 under
    // `GAME_RULES` 8.
    (2842, 10, 245, 6, 5),
    (2843, 5, 250, 6, 5),
    // Item 5486: the chairs' first round, one seat of each team; then the
    // human's alone.
    (2844, 0, 57, -1, 4),
    (2845, 0, 1, -1, 4),
    (2846, 160, 95, 1, 5),
    (2847, 0, 1, -1, 0),
    (2848, 0xa0, 0x5f, 5, 5),
    // The pass of 2026-12-22: the thirty-seventh, then the thirty-eighth.
    // Row 2020 (run2862) is not closed by the original, so it has no line.
    (2850, 0x0a, 0xf5, 1, 5),
    (2851, 0xf0, 0x0f, 2, 5),
    (2852, 0xaa, 0x55, 2, 5),
    (2853, 64, 191, 4, 5),
    (2854, 128, 127, 6, 5),
    (2855, 0, 1, -1, 0),
    (2856, 0, 1, -1, 4),
    // Item 5532: the losers 117 -> 115, with row 2015 whole.
    (2857, 0, 115, -1, 4),
    (2858, 128, 127, 5, 5),
    (2859, 80, 175, 3, 5),
    (2860, 253, 2, 0, 0),
    // Over in ours 502 frames before the original's.
    (2861, 0, 17, -1, 2),
    (2863, 0, 1, -1, 0),
    (2864, 253, 2, 0, 0),
    (2865, 0, 1, -1, 6),
    // The pass of 2026-12-23: the thirty-ninth as found.
    (2891, 80, 175, 1, 5),
    (2892, 240, 15, 1, 5),
    // The pass of 2026-12-24: the fortieth as found.
    (2931, 56, 199, 1, 5),
    (2935, 192, 63, 1, 5),
    (2936, 192, 63, 1, 5),
    // The pass of 2026-12-24, evening: the forty-first as found. All but
    // the last are off the original's tick.
    (2954, 192, 63, 1, 5),
    (2955, 138, 117, 1, 5),
    (2957, 192, 63, 1, 5),
    (2961, 31, 224, 1, 5),
    // 2026-12-25: the forty-second as found. The first is off the original's
    // tick.
    (2972, 192, 63, 1, 5),
    (2974, 160, 95, 1, 5),
    // 2026-12-27: the forty-third, each on the original's tick since items 5687
    // and 5688.
    (2998, 0, 1, -1, 0),
    (3000, 0, 1, -1, 0),
];

#[cfg(test)]
pub(crate) mod tests {
    use super::{ENDS, GAME_END, OFF_TICK};
    use crate::diff::held_out::tests::paths;
    use crate::diff::held_out::{BATTERIES, Battery};

    /// One closed row, as both sides end it.
    #[derive(Clone, Debug)]
    pub(crate) struct End {
        row: usize,
        run: usize,
        /// The pin's `last`: theirs' last state, and its last frame entered.
        last: i32,
        /// The receipt's `(ended_early, last_frame)`, when one stands.
        receipt: Option<(bool, i32)>,
        /// The first state our walk holds `game_over` on, walked to `last + 1`
        /// and at most [`SLACK`] past it.
        pub(crate) over: Option<i32>,
        pub(crate) won: u8,
        pub(crate) defeated: u8,
        pub(crate) victory_type: i32,
        pub(crate) defeat_type: i32,
        /// Each defeated slot of ours, its `defeat_type` and `defeated_by`.
        pub(crate) fell: Vec<(usize, i32, i32)>,
        /// Whether a defeated seat of ours holds an army.
        armed: bool,
    }

    /// The queue's `Game end:` line, off [`GAME_END`].
    fn game_end_line() -> String {
        let (whole, closed) = GAME_END;
        format!("Game end: {whole} of {closed} closed games end on the original's tick")
    }

    /// **The handoff's game-end line is the pin** (item 5484). The
    /// thirty-sixth folded 8 of 8 whole on `Parity:` while six of its eight
    /// games never ended in ours: every line agrees to the close, and no
    /// line of the handoff said the endings did not. A worker re-pins
    /// [`GAME_END`]; the driver writes this line at the booking.
    #[test]
    fn the_handoff_s_game_end_line_is_the_pin() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let want = game_end_line();
        let line = q.lines().find(|l| l.starts_with("Game end:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (`diff::game_end::GAME_END`), \
             below the `Parity held out` lines"
        );
    }

    /// How far past theirs' close our walk is stepped looking for its own.
    const SLACK: i32 = 64;

    /// The receipt's word for the close: `(ended_early, last_frame)`.
    fn receipt(run: usize) -> Option<(bool, i32)> {
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let text =
            std::fs::read_to_string(home.join(format!("ron-golden/run{run}/receipt.json"))).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        let r = v.as_array()?.last()?;
        Some((
            r.get("ended_early")?.as_bool()?,
            i32::try_from(r.get("last_frame")?.as_i64()?).ok()?,
        ))
    }

    /// Battery `b`'s row `k`, its file played back in ours to its end or to
    /// [`SLACK`] past `last`; `None` with no file.
    pub(crate) fn walk(
        loaded: &crate::load::Loaded,
        b: &Battery,
        k: usize,
        last: i32,
    ) -> Option<End> {
        let (Some(rcx), _) = paths(b, k) else {
            return None;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).ok()?;
        let mut built = crate::checksum::playback::recording_start(loaded, &rec);
        built.sim.trace.trace_phases = false;
        let mut stream = crate::input::Stream::pump(&rec);
        let mut over = None;
        let mut frame = 0;
        loop {
            if built.sim.game_over() {
                over = Some(frame);
                break;
            }
            if frame > last + SLACK {
                break;
            }
            stream.apply(frame, &mut built);
            built.sim.command().tick();
            frame += 1;
        }
        let l = &built.sim.leaders;
        let mask = |f: &dyn Fn(usize) -> bool| {
            (0..l.endgame.len().min(8))
                .filter(|&j| f(j))
                .fold(0u8, |m, j| m | (1 << j))
        };
        let won = mask(&|j| l.endgame[j].won);
        let defeated = mask(&|j| l.defeated.get(j).copied().unwrap_or(false));
        let lowest = |m: u8| (m != 0).then(|| m.trailing_zeros() as usize);
        Some(End {
            row: b.table[k].row,
            run: b.run_of(k),
            last,
            receipt: receipt(b.run_of(k)),
            over,
            won,
            defeated,
            victory_type: lowest(won).map_or(-1, |j| l.endgame[j].victory_type),
            defeat_type: lowest(defeated).map_or(-1, |j| l.endgame[j].defeat_type),
            fell: (0..8)
                .filter(|j| defeated & (1 << j) != 0)
                .map(|j| (j, l.endgame[j].defeat_type, l.endgame[j].defeated_by))
                .collect(),
            armed: (0..8)
                .filter(|j| defeated & (1 << j) != 0)
                .any(|j| built.sim.ai.armies[j].list.iter().any(|a| a.valid)),
        })
    }

    /// Every closed row walked, four at a time; `None` without an install.
    fn ends() -> Option<(usize, Vec<End>)> {
        let inst = crate::testenv::install()?;
        let loaded = crate::load::load(&inst).ok()?;
        let mut rows: Vec<(&Battery, usize, i32)> = Vec::new();
        for b in BATTERIES {
            for k in 0..8 {
                if let Some(last) = b.scores[k].as_ref().and_then(|p| p.last) {
                    rows.push((b, k, last));
                }
            }
        }
        rows.sort_by_key(|a| std::cmp::Reverse(a.2));
        let workers = std::env::var("RON_TEST_CPU")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(4)
            .clamp(1, rows.len().max(1));
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(b, k, last)) = rows.get(i) else {
                            break;
                        };
                        match walk(&loaded, b, k, last) {
                            Some(e) => out
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .push(e),
                            None => eprintln!(
                                "skipping: row {} run{} has no file",
                                b.table[k].row,
                                b.run_of(k)
                            ),
                        }
                    }
                });
            }
        });
        let mut v = out
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        v.sort_by_key(|e| e.run);
        Some((rows.len(), v))
    }

    /// **Every game the original closes ends on the same tick in ours**
    /// (item 5035): for each row with `last: Some(l)`, the receipt says the
    /// original ended the game (`ended_early`) on frame `l`, and our walk on
    /// the row's file is first over on state `l + 1`. [`GAME_END`] counts
    /// them; [`ENDS`] pins who won and who lost in ours. A mutation that
    /// leaves `Sim::check_victory`'s game unended turns it red.
    #[test]
    fn every_game_the_original_closes_ends_on_its_tick_in_ours() {
        let Some((closed, ends)) = ends() else {
            eprintln!("skipping: no install");
            return;
        };
        let mut wrong = Vec::new();
        for e in &ends {
            eprintln!(
                "GAME END row {} run{} last {} receipt {:?} over {:?} won {:#04x} defeated {:#04x} \
                 victory_type {} defeat_type {}",
                e.row,
                e.run,
                e.last,
                e.receipt,
                e.over,
                e.won,
                e.defeated,
                e.victory_type,
                e.defeat_type
            );
            if let Some(r) = e.receipt
                && r != (true, e.last)
            {
                wrong.push(format!(
                    "row {} run{}: the receipt reads {r:?}, the pin's last {}",
                    e.row, e.run, e.last
                ));
            }
        }
        let got: Vec<(usize, u8, u8, i32, i32)> = ends
            .iter()
            .map(|e| (e.run, e.won, e.defeated, e.victory_type, e.defeat_type))
            .collect();
        eprintln!("ENDS paste: {got:?}");
        let whole = ends.iter().filter(|e| e.over == Some(e.last + 1)).count();
        if ends.len() != closed {
            eprintln!(
                "GAME END: {} of {closed} closed rows have a file here, {whole} end on the tick",
                ends.len()
            );
        }
        let walked: Vec<Walked> = ends
            .iter()
            .map(|e| {
                (
                    e.run,
                    e.over == Some(e.last + 1),
                    (e.won, e.defeated, e.victory_type, e.defeat_type),
                )
            })
            .collect();
        wrong.extend(end_faults(closed, &walked, GAME_END, ENDS));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// A walked row: its run, whether ours is over on the tick, and how
    /// ours ends it.
    type Walked = (usize, bool, (u8, u8, i32, i32));

    /// **What the walked rows say against the pins, however many were
    /// walked** (the pass of 2026-12-21, third; `docs/DECISIONS.md` entry
    /// 208). Both assertions stood under `ends.len() == closed`, so one
    /// recording that did not read turned the whole comparison into a line
    /// on stderr: with every end arm broken the test passed. Each walked
    /// row is held to its own [`ENDS`] entry, and the rows off their tick
    /// to what [`GAME_END`] leaves room for; the count itself is asserted
    /// when every row was walked.
    fn end_faults(
        closed: usize,
        walked: &[Walked],
        game_end: (usize, usize),
        pins: &[(usize, u8, u8, i32, i32)],
    ) -> Vec<String> {
        let mut faults = Vec::new();
        for &(run, _, how) in walked {
            match pins.iter().find(|p| p.0 == run) {
                Some(&(_, w, d, v, t)) if (w, d, v, t) == how => {}
                Some(p) => faults.push(format!(
                    "ENDS: run{run} ends {how:?} in ours, the pin {p:?}"
                )),
                None => faults.push(format!("ENDS: run{run} is walked and has no pin")),
            }
        }
        let whole = walked.iter().filter(|w| w.1).count();
        let off = walked.len() - whole;
        if game_end.1 != closed {
            faults.push(format!(
                "GAME_END: {closed} rows are closed, the pin says {}",
                game_end.1
            ));
        } else if off > closed - game_end.0 {
            let runs: Vec<usize> = walked.iter().filter(|w| !w.1).map(|w| w.0).collect();
            faults.push(format!(
                "GAME_END: {off} walked rows are off their tick ({runs:?}), and {game_end:?} leaves room for {}",
                closed - game_end.0
            ));
        }
        if walked.len() == closed {
            if (whole, closed) != game_end {
                faults.push(format!(
                    "GAME_END: {:?} walked, the pin {game_end:?}",
                    (whole, closed)
                ));
            }
            if walked.len() != pins.len() {
                faults.push(format!(
                    "ENDS: {} rows walked, {} pinned",
                    walked.len(),
                    pins.len()
                ));
            }
        }
        faults
    }

    /// The runs of every row the original closed.
    fn closed_runs() -> Vec<usize> {
        let of = |b: &&Battery| {
            let closed = |k: &usize| b.scores[*k].as_ref().is_some_and(|p| p.last.is_some());
            let runs = (0..8).filter(closed).map(|k| b.run_of(k));
            runs.collect::<Vec<_>>()
        };
        BATTERIES.iter().flat_map(of).collect()
    }

    /// What the three pins say against the closed rows' runs: `whole` is those that
    /// `off` ([`OFF_TICK`]) does not name.
    fn pin_faults(
        game_end: (usize, usize),
        off: &[usize],
        ends: &[usize],
        closed: &[usize],
    ) -> Vec<String> {
        let mut faults = Vec::new();
        let n = closed.len();
        if game_end != (n.saturating_sub(off.len()), n) {
            faults.push(format!(
                "GAME_END: {n} rows are closed, {} off their tick, the pin {game_end:?}",
                off.len()
            ));
        }
        let count = |of: &[usize], run: usize| of.iter().filter(|r| **r == run).count();
        for &run in off {
            let (named, rows) = (count(off, run), count(closed, run));
            if (named, rows) != (1, 1) {
                faults.push(format!(
                    "OFF_TICK: run{run} is named {named} times and has {rows} closed rows"
                ));
            }
        }
        let mut runs: Vec<usize> = ends.iter().chain(closed).copied().collect();
        runs.sort_unstable();
        runs.dedup();
        for run in runs {
            let (pinned, rows) = (count(ends, run), count(closed, run));
            if (pinned, rows) != (1, 1) {
                faults.push(format!(
                    "ENDS: run{run} has {pinned} lines and {rows} closed rows"
                ));
            }
        }
        faults
    }

    /// **[`GAME_END`] counts the closed rows and [`ENDS`] holds a line of each and of
    /// no other**, with no walk (item 5776). The rows' readers pass their own count
    /// for the pin, a battery at a time, and leave out a line of another battery's
    /// run: a wrong count beside a queue's line written from it was green in all of
    /// them. **A game off its tick is pinned by its run** ([`OFF_TICK`], item 5774): the
    /// count alone was red with no pin that cleared it.
    #[test]
    fn the_ends_pins_are_the_closed_rows() {
        let closed = closed_runs();
        let ends: Vec<usize> = ENDS.iter().map(|e| e.0).collect();
        let faults = pin_faults(GAME_END, OFF_TICK, &ends, &closed);
        assert!(faults.is_empty(), "{}", faults.join("\n"));
        let n = closed.len();
        for other in [(n + 1, n + 1), (n - 1, n), (n, n + 1)] {
            assert_eq!(pin_faults(other, &[], &ends, &closed).len(), 1, "{other:?}");
        }
        // The forty-third as found: two games off their tick, both named, or it is red.
        let as_found = (n - 2, n);
        let says = |off: &[usize]| pin_faults(as_found, off, &ends, &closed);
        assert_eq!(says(&[2998, 3000]), Vec::<String>::new());
        for off in [&[][..], &[2998], &[2998, 9999], &[2998, 2998]] {
            assert!(!says(off).is_empty(), "{off:?}");
        }
        // A run of no closed row, one twice, and one left out.
        let stray: Vec<usize> = ends.iter().copied().chain([9999]).collect();
        let twice: Vec<usize> = ends.iter().copied().chain([ends[0]]).collect();
        for other in [&stray[..], &twice, &ends[1..]] {
            assert_eq!(pin_faults((n, n), &[], other, &closed).len(), 1);
        }
    }

    /// **What one game's row says of its end** (`rondata::walk`, item 5767), beside
    /// the pin's last state. A game the original closed gives the [`Walked`] that
    /// [`end_faults`] holds, bound on the state ours is over on; one it left open is
    /// wrong where ours is over inside the recording's `frames`.
    fn row_end(
        run: usize,
        last: Option<i32>,
        frames: i32,
        row: &crate::walk::reader::Row,
    ) -> Result<Option<Walked>, String> {
        let e = row.ended();
        let to = e.over.unwrap_or(frames + SLACK + 1);
        if let Some(why) = row.bounded("end", to) {
            return Err(format!("run{run}: {why}"));
        }
        let how = (e.won, e.defeated, e.victory_type, e.defeat_type);
        match (last, e.over) {
            (Some(last), over) => Ok(Some((run, over == Some(last + 1), how))),
            (None, Some(o)) if o <= frames => Err(format!(
                "run{run}: over in ours on {o}, and the original never closed it"
            )),
            (None, _) => Ok(None),
        }
    }

    /// Battery `b`'s ends off its rows: the closed games against their [`ENDS`]
    /// lines and the receipts, the open ones open.
    pub(crate) fn rows_end(b: &Battery, asks: Vec<(usize, crate::walk::Ask)>) -> Vec<String> {
        let (places, asks): (Vec<usize>, Vec<_>) = asks.into_iter().unzip();
        let rows = places.into_iter().zip(crate::walk::reader::rows(&asks));
        judge_ends(b, &rows.collect::<Vec<_>>())
    }

    /// What `rows`, each beside its place in battery `b`, say of its ends.
    pub(crate) fn judge_ends(
        b: &Battery,
        rows: &[(usize, Result<crate::walk::reader::Row, String>)],
    ) -> Vec<String> {
        judge_ends_but(b, rows, OFF_TICK)
    }

    /// [`judge_ends`] with the runs `off` names off their tick, and no other.
    fn judge_ends_but(
        b: &Battery,
        rows: &[(usize, Result<crate::walk::reader::Row, String>)],
        off: &[usize],
    ) -> Vec<String> {
        let (mut faults, mut walked) = (Vec::new(), Vec::new());
        for (k, row) in rows {
            let run = b.run_of(*k);
            let last = b.scores[*k].as_ref().and_then(|p| p.last);
            let end = match row {
                Ok(r) => row_end(run, last, b.frames, r),
                Err(why) => Err(format!("run{run}: {why}")),
            };
            match end {
                Ok(end) => walked.extend(end),
                Err(why) => faults.push(why),
            }
            if let (Some(last), Some(r)) = (last, receipt(run))
                && r != (true, last)
            {
                faults.push(format!("run{run}: the receipt reads {r:?}, the pin {last}"));
            }
        }
        let lasts = b.scores.iter().flatten();
        let closed = lasts.filter(|p| p.last.is_some()).count();
        let own = ENDS.iter().copied();
        let own: Vec<_> = own.filter(|e| (0..8).any(|k| b.run_of(k) == e.0)).collect();
        let named = |run: usize| off.contains(&run);
        let late = (0..8).filter(|&k| named(b.run_of(k))).count();
        let whole = closed.saturating_sub(late);
        faults.extend(end_faults(closed, &walked, (whole, closed), &own));
        // Which they are, that the count does not say.
        for &(run, on, _) in &walked {
            match (on, named(run)) {
                (true, true) => {
                    faults.push(format!("OFF_TICK: run{run} is named, and ends on its tick"))
                }
                (false, false) => faults.push(format!(
                    "OFF_TICK: run{run} is off its tick, and is not named"
                )),
                _ => {}
            }
        }
        faults
    }

    /// **A closed game off its tick is one [`OFF_TICK`] names, and one it names is off
    /// it**, on rows written here for the thirty-sixth, all eight closed by the
    /// original. No walk.
    #[test]
    fn a_closed_game_off_its_tick_is_named() {
        let b = BATTERIES[35];
        let row = |k: usize, late: &[usize]| {
            let run = b.run_of(k);
            let last = b.scores[k].as_ref().and_then(|p| p.last).expect("closed");
            let &(_, won, lost, v, t) = ENDS.iter().find(|e| e.0 == run).expect("a line");
            let over = last + 1 + i32::from(late.contains(&run));
            let of = |mask: u8| (0..8).filter(move |s| mask >> s & 1 == 1);
            let mut end: Vec<String> = of(won).map(|s| format!("won | {s} | {v}")).collect();
            end.extend(of(lost).map(|s| format!("fell | {s} | {t} | 0 | an army")));
            let end = end.join("\n");
            let text = format!(
                "walker 1\ntake none\n[end]\nover | {over}\n{end}\nbound | {over} | 0\n[arms]\n[gates]\n[orders]\nwhole\n"
            );
            crate::walk::reader::Row::parse(&text, "walker 1\ntake none\n")
        };
        let says = |late: &[usize], off: &[usize]| {
            let rows: Vec<_> = (0..8).map(|k| (k, row(k, late))).collect();
            judge_ends_but(b, &rows, off)
        };
        let (one, other) = (b.run_of(0), b.run_of(1));
        assert_eq!(says(&[], &[]), Vec::<String>::new());
        assert_eq!(says(&[one], &[one]), Vec::<String>::new());
        // Another battery's is nothing to this one's.
        assert_eq!(says(&[], &[9999]), Vec::<String>::new());
        let red = [
            (&[one][..], &[][..]),
            (&[], &[one]),
            (&[one], &[other]),
            (&[one, other], &[one]),
        ];
        for (late, off) in red {
            assert!(!says(late, off).is_empty(), "{late:?} late, {off:?} named");
        }
    }

    /// [`every_game_the_original_closes_ends_on_its_tick_in_ours`], off the walk's
    /// rows, on the forty-fifth: the original closed none of its eight.
    #[test]
    fn the_forty_fifth_s_rows_end_as_the_original_s_games_do() {
        if crate::testenv::install().is_none() {
            return;
        }
        use crate::diff::held_forty_fifth::{FORTY_FIFTH, tests::asks};
        let faults = rows_end(&FORTY_FIFTH, asks());
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }

    /// [`the_chairs_rows_lose_who_the_original_s_coverage_says`], off the walk's
    /// rows of the thirty-sixth.
    #[test]
    fn the_chairs_rows_of_the_walk_lose_who_the_original_s_coverage_says() {
        if crate::testenv::install().is_none() {
            return;
        }
        let b = BATTERIES[35];
        let closed = closed_runs();
        let declared = (0..8).filter(|&k| [2003, 2004].contains(&b.table[k].row));
        let declared = declared.filter(|&k| closed.contains(&b.run_of(k)));
        assert_eq!(declared.count(), 2, "both rows, and both closed");
        let mut asks = crate::diff::held_all::asks(36);
        asks.retain(|(k, a)| [2003, 2004].contains(&b.table[*k].row) && a.take.is_some());
        let (places, asks): (Vec<usize>, Vec<_>) = asks.into_iter().unzip();
        for (k, r) in places.iter().zip(crate::walk::reader::rows(&asks)) {
            let (row, e) = (b.table[*k].row, r.expect("a row").ended());
            let (_, trace) = paths(b, *k);
            let log = crate::trace::Log::read(&trace.expect("a take")).expect("a trace");
            let entered = crate::blind::entered(&log).expect("a trace");
            let theirs = [0x006e_cb00, 0x006f_9180, 0x006e_c9b0].map(|f| entered.contains(&f));
            let ours = [e.defeated != 0, e.armed, e.won != 0];
            assert_eq!(
                ours, theirs,
                "row {row}: a defeat, an armed loser, a winner"
            );
            assert_eq!(e.armed, row == 2003, "row {row}");
        }
    }

    /// A closed game's row and an open one's, each right and then wrong by one
    /// field: the forty-fifth holds no closed game to show it on.
    #[test]
    fn a_row_s_end_is_held_to_the_original_s_tick() {
        let row = |over: &str, bound: i32, won: &str| {
            let end = format!("[end]\nover | {over}\n{won}fell | 0 | 5 | 1 | an army\n");
            let text = format!(
                "walker 1\ntake none\n{end}bound | {bound} | 0\n[arms]\n[gates]\n[orders]\nwhole\n"
            );
            crate::walk::reader::Row::parse(&text, "walker 1\ntake none\n").expect("a row")
        };
        let of = |last, row| row_end(7, last, 400, &row);
        let won = "won | 1 | 1\nwon | 2 | 1\n";
        let how = (0b110, 1, 1, 5);
        assert_eq!(
            of(Some(100), row("101", 101, won)),
            Ok(Some((7, true, how)))
        );
        assert_eq!(
            of(Some(100), row("102", 102, won)),
            Ok(Some((7, false, how)))
        );
        let lost = Ok(Some((7, true, (0, 1, -1, 5))));
        assert_eq!(of(Some(100), row("101", 101, "")), lost);
        assert!(of(Some(100), row("101", 100, won)).is_err(), "its bound");
        assert_eq!(of(None, row("never", 465, "")), Ok(None));
        assert_eq!(of(None, row("401", 401, "")), Ok(None));
        assert!(
            of(None, row("400", 400, "")).is_err(),
            "over, and theirs is not"
        );
        assert!(row("101", 101, won).ended().armed);
    }

    /// The comparison with rows missing: seen red on the shape it replaces,
    /// where a row short of `closed` asserted nothing.
    #[test]
    fn a_missing_recording_does_not_switch_the_game_end_off() {
        let pins = &[(10, 2, 1, 0, 0), (11, 4, 3, 6, 6), (12, 0, 1, 0, 0)];
        let right: Vec<Walked> = vec![(10, true, (2, 1, 0, 0)), (12, true, (0, 1, 0, 0))];
        assert!(
            end_faults(3, &right, (3, 3), pins).is_empty(),
            "two of three walked, both right"
        );
        // One file absent and an end arm broken: run 12 never over.
        let unended = vec![(10, true, (2, 1, 0, 0)), (12, false, (0, 0, 0, 0))];
        let said = end_faults(3, &unended, (3, 3), pins);
        assert!(
            said.iter().any(|f| f.starts_with("ENDS: run12")),
            "{said:?}"
        );
        assert!(
            said.iter()
                .any(|f| f.starts_with("GAME_END: 1 walked rows are off")),
            "{said:?}"
        );
        // A pin that admits one row off its tick admits one, not two.
        assert!(end_faults(3, &unended[1..], (2, 3), &pins[2..]).len() == 1);
        // Whole, and the counts are asserted.
        let all = vec![
            (10, true, (2, 1, 0, 0)),
            (11, true, (4, 3, 6, 6)),
            (12, true, (0, 1, 0, 0)),
        ];
        assert!(end_faults(3, &all, (3, 3), pins).is_empty());
        assert!(
            !end_faults(3, &all, (2, 3), pins).is_empty(),
            "a count the walk does not give"
        );
        assert!(
            !end_faults(3, &all, (3, 3), &pins[..2]).is_empty(),
            "a walked row with no pin"
        );
    }

    /// **Which way each chairs row takes, by the original's own coverage**
    /// (item 5486, `docs/RECGAME.md` §211). A function's first entry is
    /// recorded for the whole run. `Army::stop@006f9180` has one caller,
    /// `Armies::leader_defeated@006f2f90`, which asks it of each army the
    /// loser holds; and in ours every computer holds two on 1800 and the
    /// human none. So row 2003's take entering it says a computer fell with
    /// the human, the team way; and row 2004's never entering it, that the
    /// human fell alone. `Leader::victory@006ec9b0` is entered in neither,
    /// and nobody wins in ours. Seen red with the team way closed (row 2003
    /// unarmed) and with every live seat defeated in the seat way (row 2004
    /// armed).
    #[test]
    fn the_chairs_rows_lose_who_the_original_s_coverage_says() {
        const ARMY_STOP: u32 = 0x006f_9180;
        const LEADER_DEFEAT: u32 = 0x006e_cb00;
        const LEADER_VICTORY: u32 = 0x006e_c9b0;
        let Some(loaded) = crate::testenv::install().and_then(|i| crate::load::load(&i).ok())
        else {
            eprintln!("skipping: no install");
            return;
        };
        for row in [2003, 2004] {
            let (b, k) = BATTERIES
                .iter()
                .find_map(|b| Some((b, (0..8).find(|&k| b.table[k].row == row)?)))
                .expect("a declared row");
            let last = b.scores[k].as_ref().and_then(|p| p.last).expect("closed");
            let (_, Some(trace)) = paths(b, k) else {
                eprintln!("skipping: row {row} has no take");
                continue;
            };
            let log = crate::trace::Log::read(&trace).expect("a trace");
            let entered = crate::blind::entered(&log).expect("a trace");
            let Some(end) = walk(&loaded, b, k, last) else {
                eprintln!("skipping: row {row} has no file");
                continue;
            };
            assert_eq!(
                (end.defeated != 0, end.armed, end.won != 0),
                (
                    entered.contains(&LEADER_DEFEAT),
                    entered.contains(&ARMY_STOP),
                    entered.contains(&LEADER_VICTORY)
                ),
                "row {row}: a defeat, an armed loser and a winner, ours then theirs"
            );
            assert_eq!(end.armed, row == 2003, "row {row}");
        }
    }
}
