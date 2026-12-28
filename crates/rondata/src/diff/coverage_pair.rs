//! **The coverage pair** (DECISIONS 61 §6, item 1466): the lobby chosen for
//! the rows no trace has entered, not for adjacency. East Indies
//! (`MAP_STYLE 18`, the sea map), human Nubians (4) against **Persians
//! (23)** at Toughest, seed 12345, with the two settings that open every
//! age's content at frame 0: `STARTING_TECHNOLOGY 8` ("All Technologies")
//! and `STARTING_RESOURCES 7` ("Deathmatch") — the lobby `Leader::
//! research_techs`' own hard-coded branch tests for. `docs/AI.md` §127 has
//! the choice, the rows it should enter, and what the closing state of the
//! game says it did.
//!
//! The captures are run651 (a `DUMP_ALL` start, the lobby's own sibling) and
//! run652 (the draw stream to the game's end at 4730, `cover=0`); run650 is
//! the short capture that showed the click-free lane carries a numbered late
//! age (`STARTING_TECHNOLOGY 5`). The pair's first parting is
//! [`COVERAGE`]'s `count`/`sequence`, pinned here and not in `FLOORS`: the
//! handoff's scoreboard is the commander's to extend.

use super::testkit::*;
use super::*;
use crate::testenv::dump;

/// The coverage pair's lobby and captures.
pub(crate) struct Pair {
    pub name: &'static str,
    pub map_style: i32,
    pub ai_tribe: i32,
    pub difficulty: i32,
    /// `STARTING_TECHNOLOGY`: 8 is "All Technologies".
    pub starting_technology: i32,
    /// `ENDING_TECHNOLOGY`: the last age the game allows, 0 Ancient … 7
    /// Information; 7 is every age (item 3506, the late-age pairs, hold
    /// an age by setting it to the start's). Its floor is 1: `SetupWin::
    /// setup_game` stores the combo's index plus one, so a profile's 0
    /// reads back as 1 and no lobby holds Ancient (item 3559, run1199).
    pub ending_technology: i32,
    /// `STARTING_RESOURCES`: 7 is the "Deathmatch" row.
    pub starting_resources: i32,
    pub start: &'static str,
    pub long: (&'static str, &'static str),
    /// The trace's last frame: the frame the game ended on.
    pub length: i64,
    /// The first parting, first try: the frame the draw count parts on and
    /// the frame the draw sequence parts on. **Item 1496 moved it from frame
    /// 0 (195 draws ours against 198, index 26) to frame 8 (21 against 24,
    /// index 2: ours `Leader::make_stuff+0x63d`, theirs `Leader::
    /// produce_building+0x1805`)** — the original's Oil Well on the AI's
    /// make list, which this crate never placed (`docs/AI.md` §129).
    /// **Item 1505 moved it from frame 8 to frame 177 (9 draws ours
    /// against 8, index 2: ours `Leader::make_stuff+0x221`, theirs `Guy::
    /// set_anim+0x97a < Guy::inc_time+0x271`)**: the leader's oil patches
    /// are carried now (`docs/AI.md` §133), and 177's `make_me` fills
    /// three Village slots in ours against two in theirs.
    /// **Item 1511 moved it from frame 177 to 185 (the sequence; the count
    /// parts on 377)**: the All Technologies start owns Electronics, and
    /// `WorldData::was_seen`'s leader arm answers every cell seen for it,
    /// so leader 1's site list agrees from block 1 (`docs/AI.md` §141). At
    /// 185, 22 draws a side, index 8: ours `Leader::produce_building+0x1805`,
    /// theirs `Leader::make_stuff+0x63d`.
    /// **Item 1530 moved it from 185 to 583 (count and sequence)**:
    /// `find_friends`' trainer arm reads the derived flag, so the second
    /// Missile Silo `1/2021` stands where the original puts it on frame
    /// 182 (`docs/AI.md` §143). At 583, ours 198 game draws against 5,
    /// index 0: ours `PathFinder::calc_road_cost+0x46`, theirs `Farms::
    /// inc_time+0x1ae`.
    /// **Item 1532 moved it from 583 to 667 (count and sequence)**: a
    /// builder already holding a `BUILD_AT` is sent the new site through
    /// `action_swarm_around`'s `QUEUE_LAST` arm, an `EXPLORE_TO` and then
    /// the build, so `1/9` starts the Barracks `1/2022` on 274 as the
    /// original does, the Barracks finishes on 567, and its re-flag of the
    /// city's roads no longer replans the University `1/2009` on 583
    /// (`docs/AI.md` §144). At 667, ours 152 game draws against 155,
    /// index 143: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`, theirs
    /// `Guy::init_real+0x52 < Unit::init` — a three-figure unit, `1/15`,
    /// born in theirs.
    /// **Item 1539 moved it from 667 to 727 (count and sequence)**: the
    /// Persians' Market trains a caravan on its own fifteen-frame slot
    /// (`Build::process@0061edf0:362–381`), so the Market `1/2018`,
    /// finished on 661, trains `1/15` on 667 as the original does
    /// (`docs/AI.md` §146). At 727, ours 8 game draws against 7, index 0:
    /// ours `Guy::set_anim+0x97a < Unit::move_step+0x823`, theirs `Guy::
    /// set_anim+0x97a < Guy::inc_time+0x271`.
    /// **Item 1544 moved it from 727 to 982 (count and sequence)**:
    /// `game->total_units` counts owners below nine, so `find_build_spot`'s
    /// builder tally walks the lists while the players' and the animals'
    /// units are under `circle_radius[6]`, and `1/8` goes to the Bunker
    /// `1/2020` on 690 as the original sends it (`docs/AI.md` §148). At
    /// 982, ours 562 game draws against 696, index 13: ours `Leader::
    /// produce_building+0xc99`, theirs `Leader::produce_building+0x1805`.
    /// **Item 1546 moved it from 982 to 1183 (count and sequence)**: a
    /// Persian's second city is a second capital (`Build::activate
    /// @00623e20`'s tribe-bonus-`0x17` arm, `city_flags |= 0x10`), so
    /// `1/2006`'s gather base is halved and its Mine offer no longer wraps
    /// negative: leader 1 lists the Mine (419, 6,300,000) on 981 as the
    /// original does (`docs/AI.md` §149). At 1183, ours 29 game draws
    /// against 28, index 21: ours `Guy::set_anim+0x97a < Guy::move+0x19f`,
    /// theirs `Guy::set_anim+0x97a < Guy::inc_time+0x271`.
    /// **Item 1552 moved it from 1183 to 1277 (count and sequence)**: a
    /// citizen swarming a water building is searched as the leader's
    /// barge once the leader transports civilians (`Group::
    /// action_swarm_around@0070fbe0`, `00710238`–`007102cb`), so `1/26`,
    /// sent to the Oil Platform `1/2031` at sea on 1182, takes the ring's
    /// first water point (42936, 34104) as the original does
    /// (`docs/AI.md` §151). At 1277, ours 10 game draws against 15,
    /// index 2: ours `Guy::set_anim+0x97a < Guy::move+0x19f`, theirs
    /// `Unit::explore_goody+0x27c`.
    /// **Item 1558 moved it from 1277 to 1408 (count and sequence)**: a goody
    /// item's `is_seen` falls through to `WorldData::is_seen`, whose
    /// territory arm sees a leader's own ground once it holds Computerization
    /// (`leader_flags & 0x2000`), so the scout `1/0` re-aims for the box at
    /// (38, 34) on frame 1200 as the original does (`docs/AI.md` §153). At
    /// 1408, ours 39 game draws against 40, index 25: ours
    /// `Objects::process_all+0x2df`, theirs `Guy::set_anim+0x97a <
    /// Unit::do_cast+0xc89`, then `Guy::init_real < Unit::init <
    /// Objects::init_unit`.
    /// **Item 1563 moved it from 1408 to 1532 (count and sequence)**:
    /// `find_build_spot`'s builder tally on the circle walk tests each
    /// unit's own tile region against the searcher's (`Objects::find_units
    /// @0065a620`), so the barge-borne builder `1/24`, on a coastal cell's
    /// water, is not counted on the Mine `1/2028`, and `1/8` goes there on
    /// 1340 as the original sends it (`docs/AI.md` §155). At 1532, ours 13
    /// game draws against 11, index 8: ours `Unit::do_move+0xe84`, theirs
    /// `Farms::inc_time+0x1ae` — theirs four `Unit::do_move+0xe84 <
    /// Unit::do_attack_to` draws, ours six.
    /// **Item 1586 moved it from 1532 to 1610 (count and sequence)**:
    /// `Army::normalize` runs `Group::normalize` on the army's group, whose
    /// tail puts the cap back to its leader's own speed, so army `1/0`'s
    /// periodic normalize on 1434 lifts the slow squad's 25 to `1/28`'s 47
    /// as the original does (`docs/AI.md` §161). At 1610, ours 589 game
    /// draws against 598, index 0: ours `Guy::set_anim+0x97a <
    /// Guy::move+0x19f`, theirs `Guy::set_anim+0x97a < Unit::move_step+0x823`
    /// — before 586 `PathFinder::calc_road_cost` draws in the original.
    /// **Item 1588 moved it from 1610 to 1696 (count and sequence)**:
    /// `Wall::process`'s oil-platform arm disbands a computer leader's
    /// unfinished Oil Platform that no unit of its owner holds as its
    /// action, every 128 frames by `o`, so `1/2037` goes on 1419 as the
    /// original removes it and the citizen `1/10` no longer walks to it
    /// (`docs/AI.md` §162). At 1696, ours 41 game draws against 40, index
    /// 29: ours `Unit::do_move+0xe84` (`1/52`), theirs
    /// `Objects::process_all+0x2df`.
    /// **Item 1589 moved it from 1696 to 1719 (count and sequence)**:
    /// `PathFinder::find_tpath`'s pull-back walk runs only for a unit that
    /// is not an aircraft and cannot transport, as `find_upath`'s does, so
    /// the Freighter `1/52` keeps its tile goal across the regions on 1685
    /// and searches to it as the original does, where ours walked the goal
    /// home, refused the plan and spent a second grid draw on 1696
    /// (`docs/AI.md` §163). At 1719, ours 15 game draws against 16, index
    /// 11: ours `Farms::inc_time+0x1ae`, theirs `Object::take_damage+0xe1`.
    /// **Item 1591 moved it from 1719 to 1960 (the sequence; the count
    /// parts on 1982)**: `Object::do_launch`'s silo arm strikes for a
    /// computer, so the ICBM `1/42` in the silo `1/2015` takes
    /// `AIR_ATTACK_GROUND` at Napata's point on 1569 as the original does,
    /// leaves on 1600 and lands on 1719; the blast's ring passes over the
    /// animals (`find_units(…, 1)`), and a pasture's close takes its
    /// chickens with it (`docs/AI.md` §164). At 1960, 36 game draws a side,
    /// index 0: ours `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
    /// Unit::move_step+0x389`, theirs `Guy::set_anim+0x97a < Guy::move+0x19f`.
    /// **Item 1594 moved it from 1960 to 2166**: the draws on 1960 were the
    /// same four in another order, the turning two-figure unit numbered 42
    /// in ours and 62 in the original. Two allocator inputs parted in the
    /// undumped 1784..1953: the Freighter `1/37` that reached its Oil
    /// Platform `1/2031` on 1787 dies there and hands its citizen in
    /// (`Unit::do_gather`'s `can_carry(GROUND)` arm), and `Object::die`
    /// holds the ICBM's number 30 frames past its round (`nuke_effect
    /// +0x108`) — so the gap's births take the original's numbers
    /// (`docs/AI.md` §165). At 2166, ours 602 game draws against 604, index
    /// 6: ours `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
    /// Guy::turn_towards+0x69`, theirs `Guy::set_anim+0x97a <
    /// Unit::set_anim+0x56 < Unit::move_step+0x823`. **Item 1598 moved it
    /// from 2166 to 2288**: the extra draw was `1/68`'s blocked stand, after
    /// a half step on 2164 that `1/52`'s half step on 2045 and `1/40`'s
    /// landing on 1703 led to — `1/40` put ashore one cell south of the
    /// original's because ours kept occupancy cell (890, 771) set. A
    /// passenger put ashore paints its boarding point and moves away from
    /// it (`Unit::come_out`'s `remove_from_inside`, then `move_unit`), and
    /// `1/12`'s landing on tick 1113 clears the cell (run712, run713;
    /// `docs/AI.md` §166, `docs/COLLISION.md` §25). At 2288, ours 38 game
    /// draws against 39, index 34: ours `Guy::set_anim+0x97a <
    /// Guy::inc_time+0x271`, theirs `Guy::set_anim+0x97a <
    /// Unit::set_anim+0x56 < Unit::move_step+0x823`. **Item 1602 moved it
    /// from 2288 to 2296**: the stand was the citizen `1/83`'s, sent on 2183
    /// to the Oil Platform site `1/2048` at (28032, 31104) where the
    /// original's stands at (44928, 24192). `Build::close` flags the cell
    /// under a building it closes, and the disbanded site of 2048 left
    /// (36, 40) flagged, so the original's oil arm passed it over on 2182
    /// (`docs/AI.md` §168). At 2296, ours 51 game draws against 52, index
    /// 3: ours `Animal::think_bird+0x82`, theirs `Army::find_target+0x7df`.
    /// **Item 1605 moved it from 2296 to 2868**: the fourth score was the
    /// human's Napata, which leader 1's navy (army slot 2) passes over in
    /// ours at the coast test — the city's `ocean` count, 0 here against 25
    /// there, because this crate never swept a human leader. The original's
    /// `Leaders::strategy_all` sweeps every leader in play, and only step
    /// 16's army is gated off a human (`plan_strategy:1642`); with the
    /// sweep, the human's census and city rows agree on every capture
    /// (`docs/AI.md` §169). At 2868, ours 17 game draws against 18, index
    /// 7: ours `Guy::set_anim+0x97a < Unit::do_idle+0x7d`, theirs
    /// `Guy::set_anim+0x97a < Unit::move_step+0x823`. **Item 1608 moved it
    /// from 2868 to 2969**: the stand was the AA missile `1/94`'s, whose
    /// step on 2868 met the Advanced Machine Gun `1/74` — in the original
    /// unpacking, so the push refused it, and here still packed and
    /// pushable, because this crate's guard never unpacked a packer on its
    /// post (`do_guard:298`–`:316`). With the unpack, `get_job_time`'s type
    /// arms (an MLRS's 80 is 20, the machine gun's 50 is 25) and the
    /// unpack's re-seat of its trackless crew, `1/74`, `1/94` and the MLRS
    /// `1/65` agree over run715 (`docs/AI.md` §170). At 2969, ours 18 game
    /// draws against 19, index 0: ours `Guy::set_anim+0x97a <
    /// Unit::do_guard+0x7f4`, theirs `Guy::set_anim+0x97a <
    /// Unit::move_step+0x823`. **Item 1614 moved it from 2969 to 3142**:
    /// the stand was the TOW `1/16`'s, whose step on 2969 was the Forced
    /// March's 64 in the original — the General `1/150`'s march reaching
    /// it at 18 tiles, `get_general_upgrade` 3 in a lobby that starts with
    /// every technology, where this crate held the level at 0 (9 tiles).
    /// The same count gives the General 599 hits, sight 14 and speed 73;
    /// a marching General keeps the TOW `1/66` from packing on 2974; and
    /// `do_move`'s unreachable-goal arm kills one order, not two, so the
    /// Freighter `1/152` keeps its guard and lands `1/41` on 2995
    /// (`docs/AI.md` §172). At 3142, ours 21 game draws against 20, index
    /// 3: ours `Guy::set_anim+0xf2f < Unit::set_anim+0x56`, theirs
    /// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. **Item 1625 moved it
    /// from 3142 to 3395**: the roll was the Advanced Battleship `1/59`'s
    /// attack on Napata, whose approach ours ended on 3141 because the city
    /// stood short of its ceiling (1479 of 1560, the original's 1560) — the
    /// Advanced Battleship `1/49`'s six cruise missiles flew 19 frames in a
    /// straight line here and 13 along the original's spline (run717,
    /// `docs/AI.md` §174). At 3395, ours 1310 game draws against 636, index
    /// 628: ours `PathFinder::calc_road_cost+0x46`, theirs
    /// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Item 1634 moves it to
    /// **3397**, 312 versus 300 draws, index 8: ours road cost, theirs
    /// `Guy::init_real+0x52` (a caravan absent here). Item 1647 counts
    /// Merchant Fleet live updates: **3439**, 23 versus 25 draws, index
    /// 14: ours guy animation, theirs `Ammo::init+0xcd9`. Item 1648 lets a
    /// salvo fire on a city at its ceiling (the release event asks only that
    /// the order name an object): **3585**, 24 versus 27 draws, index 6:
    /// ours `Leader::make_stuff+0x63d`, theirs
    /// `Leader::produce_building+0x1805`. Item 1666 counts a packed
    /// fisherman as idle in the census: **3587**, 15 versus 16 draws,
    /// index 1: ours guy animation, theirs `Unit::do_move+0xe84`. Item 1667
    /// gives `find_path` its own-tile relocation: the sequence parts at
    /// **3614** (30 versus 30 draws, index 6: ours `Guy::move+0x19f`,
    /// theirs `Unit::do_guard+0x7f4`) and the count at **3615**. Item
    /// 1668 gives a helicopter its own step arm (`move_step`'s `0x20` test,
    /// the step aimed along a second, faster turn): both part at **3843**,
    /// 23 versus 28 draws, index 5: ours guy animation
    /// (`Guy::inc_time+0x271`), theirs `Guy::init_real+0x52` (a birth). Item
    /// 1669 gives the Terra Cotta Army its soldier (`Build::process`'s
    /// `0x211` arm; `Build::activate` starts its clock at
    /// `TERRA_COTTA_FREE * 15`): **3963**, 18 versus 32 draws, index 3:
    /// ours `Guy::set_anim+0x97a < Unit::do_move+0x11cf`, theirs
    /// `Guy::init_real+0x52` (a birth). Item 1673 doubles a General's
    /// craft recovery under `SPIES_GENERALS_RECOVER_CRAFT`, so `1/150`
    /// casts Create Decoys on 3864 as the original does: **3982**, 23
    /// versus 25 draws, index 2: ours `Leader::make_stuff+0x221`, theirs
    /// `Leader::produce_building+0x1805`. Item 1700 reads `city_flags &
    /// 0x1000` (a border-marked cell within four cells of the city) in the
    /// temple and tower arms, so the Persian temple is listed at ten times
    /// the value: **4425**, 23 versus 22 draws, index 9: ours
    /// `Guy::init_real+0x52` (a birth), theirs `Guy::set_anim+0x97a <
    /// Guy::inc_time+0x271`. Item 1714 holds an Airbase's trained jet at
    /// `num_aircraft_here(0) >= 10` (`Build::finished`'s -1), so `1/2010`
    /// keeps it queued as the original does: **4582**, 549 versus 551 draws,
    /// index 542: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`, theirs
    /// `Guy::init_real+0x52` (a birth). Item 1719 trains the Kremlin's spy
    /// (`Build::process`'s `0x21a` arm, `Build::activate`'s start): **4730**,
    /// the trace's end — the coverage pair runs in lockstep, count and
    /// sequence, for its whole length, and closes.
    pub count: i64,
    pub sequence: i64,
}

impl Pair {
    /// **The lobby read back** from a capture's own `GAME INFO` and
    /// `PLAYER` blocks: map, difficulty, the start and the end of the age
    /// range, the resources row, the rules, and the two nations. A lane
    /// that stopped carrying a `--profile` setting reads back its default
    /// here (item 3506).
    pub(crate) fn assert_lobby(&self, init: &crate::gamelog::Initial<'_>, name: &str) {
        let info = |key: &str| {
            init.game_info
                .iter()
                .find(|(k, _)| *k == key)
                .and_then(|(_, v)| v.parse::<i32>().ok())
        };
        assert_eq!(info("MAP_STYLE"), Some(self.map_style), "{name}");
        assert_eq!(info("DIFFICULTY"), Some(self.difficulty), "{name}");
        assert_eq!(
            info("STARTING_TECHNOLOGY"),
            Some(self.starting_technology),
            "{name}"
        );
        assert_eq!(
            info("ENDING_TECHNOLOGY"),
            Some(self.ending_technology),
            "{name}"
        );
        assert_eq!(
            info("STARTING_RESOURCES"),
            Some(self.starting_resources),
            "{name}"
        );
        assert_eq!(info("GAME_RULES"), Some(1), "{name}");
        let tribes: Vec<_> = init
            .leaders
            .iter()
            .filter(|l| l.who < 2)
            .map(|l| (l.who, l.tribe))
            .collect();
        assert_eq!(tribes, [(0, 4), (1, i64::from(self.ai_tribe))], "{name}");
    }
}

pub(crate) const COVERAGE: Pair = Pair {
    name: "EastIndiesPersianAllTech",
    map_style: 18,
    ai_tribe: 23,
    difficulty: 5,
    starting_technology: 8,
    ending_technology: 7,
    starting_resources: 7,
    start: "gamelog-run651-eastindies-persian-alltech-start.txt",
    long: (
        "gamelog-run652-eastindies-persian-alltech-24k-trace.txt",
        "rontrace-run652.log",
    ),
    length: 4730,
    count: 4730,
    sequence: 4730,
};

/// The pair's word as the handoff's `Coverage pair:` line and `AI_WORDS`
/// carry it: the lower of the two partings.
pub(crate) const COVERAGE_PAIR_WORD: i64 = if COVERAGE.count < COVERAGE.sequence {
    COVERAGE.count
} else {
    COVERAGE.sequence
};

/// **The pair's first parting**, walked from its own start: the frame the
/// draw count first parts on, the frame the draw sequence first parts on,
/// and the lobby read back from the dump.
#[test]
fn coverage_pair_first_parting() {
    let _pins = Pins::hold();
    let Some(w) = third::walk_from(COVERAGE.start, COVERAGE.long) else {
        return;
    };
    eprintln!(
        "COVERAGE {}: count {} sequence {} of {}; {}",
        COVERAGE.name, w.count, w.sequence, w.last, w.row
    );
    pin_eq!(w.difficulty, COVERAGE.difficulty, "the lobby read back");
    pin_eq!(w.last, COVERAGE.length, "the game's last frame");
    pin_eq!(w.count, COVERAGE.count, "the draw count's first parting");
    pin_eq!(
        w.sequence,
        COVERAGE.sequence,
        "the draw sequence's first parting"
    );
}

/// **The coverage pair's closing whole-map state** (item 1719): the word
/// reached the trace's end, 4730, once the Kremlin's spy was trained
/// (`docs/AI.md` §188), and a draw stream that agrees to a game's end says
/// nothing of the end itself (item 1099). run652's closing dump walked to and
/// compared whole.
#[test]
fn run652_coverage_pair_closing_state() {
    let _pins = Pins::hold();
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let (Some(path), Some(start), Some(tr)) = (
        dump(COVERAGE.long.0),
        dump(COVERAGE.start),
        trace(COVERAGE.long.1),
    ) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let text = crate::capture::read(path);
    let start_text = crate::capture::read(start);
    let log = Log::parse(&text);
    let start_log = Log::parse(&start_text);
    let mut init = log.initial().unwrap();
    let sibling = start_log.initial().unwrap();
    borrow_from_siblings(&mut init, &[&sibling]);
    borrow_pasture(&mut init, &tr);
    let mut built = build_sim(&loaded, &init, Tuning::RON);
    let fin = log
        .final_state()
        .or_else(|| log.frame_states().pop())
        .expect("closing whole-map state");
    let e = endpoint::walk_to_close_traced(&mut built, &fin, 8, COVERAGE.long.1);
    eprintln!(
        "Coverage pair closing: frame {} units {} counts {:?} torn {:?} off {:?} unlinked {:?}",
        e.frame,
        e.compared,
        e.counts(),
        e.torn,
        e.off,
        e.unlinked
    );
    eprintln!(
        "Closing fields: {}",
        harness::compare(&built, &fin, 8).closing_fields()
    );
    pin_eq!(e.frame, 4731, "the closing block");
    // Item 1719: 261 units compared; one unit off (`1/84`, ours (-96, -720)
    // from the dump's), one building and one city the dump holds that ours
    // does not link. A residue of the closing, not a parity claim — the
    // closing state's own item reads them. Item 3336: with
    // `Wall::set_type` no longer re-rating hits on the spot, the building
    // and the city link — [1, 0, 0, 1, 0, 1, 0] → [1, 0, 0, 0, 0, 0, 0];
    // `1/84` is still off.
    pin_eq!(e.compared, 261, "units compared");
    pin_eq!(e.counts(), [0, 0, 0, 0, 0, 0, 0], "the closing counts");
}

/// Both captures say their lobby from their own `GAME INFO` and `PLAYER`
/// blocks — map, difficulty, the two settings the pair exists for, nations
/// and seed — and the long is scoreable. A lane that stopped carrying
/// `STARTING_TECHNOLOGY` would read back 0 here.
#[test]
fn coverage_pair_captures_say_their_lobby() {
    for name in [COVERAGE.long.0, COVERAGE.start] {
        let Some(path) = dump(name) else {
            continue;
        };
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let init = log.initial().expect("an initial state");
        COVERAGE.assert_lobby(&init, name);
    }
    let Some(path) = dump(COVERAGE.long.0) else {
        return;
    };
    let text = crate::capture::read(&path);
    assert_eq!(
        third_pair::incomplete_long(&Log::parse(&text)),
        Vec::<&str>::new(),
        "the coverage long is not scoreable"
    );
}

/// The pair is a scored lobby (the battery's identity test refuses it) and
/// none of the battery's: the pair exists for what no other lobby enters.
#[test]
fn coverage_pair_is_no_other_lobby() {
    let triple = (COVERAGE.map_style, COVERAGE.ai_tribe, COVERAGE.difficulty);
    // `SCORED_LOBBIES` carries the pair's own triple, so a battery lobby can
    // never be moved onto it, and the battery holds none of it.
    assert!(battery::SCORED_LOBBIES.contains(&triple));
    assert!(
        !battery::BATTERY
            .iter()
            .any(|l| (l.map_style, l.ai_tribe, l.difficulty) == triple)
    );
}

/// **The lobby's age reaches the tech tree.** Until item 1466 no lobby on
/// file started anywhere but Ancient, and `Sim::setup` was never fed from
/// the dump's `GAME INFO`; run651 is the first. A leader built from its
/// start owns every age (`Setup::starting_age` 8 is "All Technologies",
/// `LeaderData::starting_age` clamps it to 7) and a tech a plain age start
/// would not (`docs/TECH.md`, "The starting position"). Without the three
/// lines in `Sim::sync_setup_from_lobby` it owns none.
#[test]
fn coverage_pair_start_owns_every_age() {
    let (Some(inst), Some(path)) = (crate::testenv::install(), dump(COVERAGE.start)) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let text = crate::capture::read(&path);
    let log = Log::parse(&text);
    let init = log.initial().expect("a start dump");
    let built = build_sim(&loaded, &init, Tuning::RON);
    assert_eq!(built.sim.ai.lobby.starting_technology, 8);
    assert_eq!(built.sim.tables.setup.starting_age, 8);
    for who in 0..2 {
        let t = &built.sim.tech[who];
        assert_eq!(t.ages, 7, "who {who} owns every age at frame 0");
        assert!(
            t.discovered > 0,
            "who {who}: all_techs grants the plain techs"
        );
    }
}

/// **The lobby's three settings reach the start** (item 1496, `docs/AI.md`
/// §129), each read off run651's own block 1 and none of them a Standard
/// start's: the `startingresources` row (`Deathmatch`, `100`/`100`) that
/// prices both leaders' stockpiles, the hit points a citizen is born with
/// under an all-technology start (85, the Militia line's, against the
/// type's 40), and `Setup::build_units`' steps 3 and 4 for the citizens
/// past the farm list — `starting_resources == 7` adds eight, and of the
/// thirteen two stand at the woodcutter, three at the farms, **four more at
/// the woodcutter until it holds its six**, and four are placed idle.
#[test]
fn coverage_pair_start_pays_its_lobby() {
    let (Some(inst), Some(path)) = (crate::testenv::install(), dump(COVERAGE.start)) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    assert_eq!(loaded.starting_resources.get(1), Some(&(1, 1)), "Standard");
    assert_eq!(
        loaded.starting_resources.get(7),
        Some(&(100, 100)),
        "Deathmatch"
    );
    let text = crate::capture::read(&path);
    let log = Log::parse(&text);
    let init = log.initial().expect("a start dump");
    let built = build_sim(&loaded, &init, Tuning::RON);
    assert_eq!(built.sim.ai.lobby.starting_resources_row, (100, 100));
    // Nubians' food is the table's own; the Persians' is half as much again
    // (`PERSIANS_BONUS_FOOD`, `Leader::init`).
    assert_eq!(
        built.sim.economy.ledgers[0].bucket,
        [20000, 20000, 20000, 10000, 20000, 20000]
    );
    assert_eq!(
        built.sim.economy.ledgers[1].bucket,
        [30000, 20000, 20000, 10000, 20000, 20000]
    );
    for who in 0..2u8 {
        for o in 1..=13i16 {
            let u = built.sim.unit_by_o(who, o).expect("a starting citizen");
            let un = &built.sim.units[u];
            assert_eq!(
                un.max_health, 85,
                "who {who} citizen {o}: the Militia line's hits"
            );
            // Citizens 1..=9 are ordered (two, three, four at the woodcutter
            // and farms); the last four are `place_unit`'s idle ones.
            assert_eq!(
                !un.orders.is_empty(),
                o <= 9,
                "who {who} citizen {o}: a gather order only while the woodcutter has room"
            );
        }
    }
}

/// run651's own blocks, 0 and 1: the start dump's whole records, which is
/// where frame 0's word lives (`docs/AI.md` §127).
pub(crate) const WIDENING_COVERAGE_START: (i64, i64) = (0, 1);

/// The pair's first word's widening: every dumped record on block 1 (the
/// state frame 0 writes), the start dump itself as the capture.
pub(crate) fn coverage_start_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run651",
        &[(COVERAGE.start, 0)],
        WIDENING_COVERAGE_START,
        1,
        &[1],
        true,
    )
}

#[test]
fn run651_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_start_window() else {
        return;
    };
    pin_eq!(
        w.blocks,
        1,
        "every captured block: the start dump's block 1"
    );
    pin!(w.missing.is_empty(), "every key is read: {:?}", w.missing);
    // Item 1511 (`WorldData::was_seen`'s leader arm, `docs/AI.md` §141):
    // **66**, the SITE list's 21 gone — the control's 48 and 18 more.
    // Item 1496 (the lobby's stockpile row, the all-technology start's
    // hit points and §9.3's woodcutter fill): **87**, of which 48 are the
    // control's. Item 1466, on the tree at base 4b29c0d7 plus the lobby's age: **226**
    // keys part on block 1, against **48** for the scored French start's
    // own block 1 (run595, the control: its `form`, the leaders' `SITE`
    // `reg`s and city terrain, which every lobby parts on). The 178 the
    // lobby adds: both leaders' six stockpile buckets (ours 200 / 200 /
    // 100 / 100 / 100 / 100, theirs 20000 / 20000 / 20000 / 10000 / 20000
    // / 20000 — `STARTING_RESOURCES 7`), 26 who=1 units' `myhits`,
    // `hits_left` and `hits:myhits` (ours 40, theirs 85), their gather
    // order's `been_there`/`wait` and `idle`, and a move order and its
    // path. The word's own draw delta is §127's.
    // Item 2384: 40 -> 42, `leader:aggression[i]` ours 0 theirs 1
    // (compared since 2384; theirs' writer on an at-war slot is parked 2385).
    pin_eq!(w.firsts.len(), 42, "initial run651 baseline");
}

/// run656, item 1496: the lobby's first 33 blocks at the long's detail
/// (`LEADERS=9`, `BUILDS=7`, `UNITS=3`), so frame 8's word has records.
pub(crate) const RUN656: &str = "gamelog-run656-eastindies-persian-alltech-window-1-33.txt";

/// The window: block 1 through 33; the word's own block is 9.
pub(crate) const WIDENING_COVERAGE_FRAME_8: (i64, i64) = (1, 33);

pub(crate) fn coverage_frame_8_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run656",
        &[(RUN656, 1)],
        WIDENING_COVERAGE_FRAME_8,
        1,
        &[9],
        true,
    )
}

#[test]
fn run656_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_8_window() else {
        return;
    };
    pin_eq!(w.blocks, 33, "every captured block");
    // The capture's `GUYS=2` prints two gaia animation keys nothing reads
    // (item 1496): both are the animals' clocks, which agree on every draw
    // the walk compares.
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // 364 before item 1505 (the oil patches): block 9's 275 keys are gone and the
    // 89 left are block 1's (the control's 48 and the SITE list's). 68 since
    // item 1511: the SITE list agrees (`docs/AI.md` §141).
    // Item 2384: 42 -> 44, `leader:aggression[i]` ours 0 theirs 1
    // (compared since 2384; theirs' writer on an at-war slot is parked 2385).
    pin_eq!(w.firsts.len(), 44, "initial run656 baseline");
}

/// run660, item 1505: the lobby's blocks 171..184 at the long's detail, so
/// frame 177's word has records (the make list, the buildings, the leader).
pub(crate) const RUN660: &str = "gamelog-run660-eastindies-persian-alltech-window-171-184.txt";

/// The window: block 171 through 184; the word's own block is 178.
pub(crate) const WIDENING_COVERAGE_FRAME_177: (i64, i64) = (171, 184);

pub(crate) fn coverage_frame_177_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run660",
        &[(RUN660, 171)],
        WIDENING_COVERAGE_FRAME_177,
        1,
        &[178],
        true,
    )
}

#[test]
fn run660_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_177_window() else {
        return;
    };
    pin_eq!(w.blocks, 14, "every captured block");
    // Block 171's standing rows (90: the control's and the SITE list's, parted since
    // block 1), the SITE ranks from 176 and the make list from 183: 132 before
    // item 1511. **97** since: the SITE list agrees on every block and frame
    // 177's three Village slots are two; what stands is the control's.
    // **74** since item 1530: the Silo `1/2021` placed on frame 182 stands
    // where the original puts it, and block 183's make list with it.
    // **71** since item 1532: `1/10`'s order stack agrees on 183.
    // Item 2384: 46 -> 48, `leader:aggression[i]` ours 0 theirs 1
    // (compared since 2384; theirs' writer on an at-war slot is parked 2385).
    pin_eq!(w.firsts.len(), 48, "initial run660 baseline");
}

/// run669, item 1511: the lobby's blocks 180..436 at the long's detail —
/// the word 185's block 186 with six before it and 250 after.
pub(crate) const RUN669: &str = "gamelog-run669-eastindies-persian-alltech-window-180-436.txt";

/// The window: block 180 through 436; the word's own block is 186.
pub(crate) const WIDENING_COVERAGE_FRAME_185: (i64, i64) = (180, 436);

/// run669 walked from run651's start with the recorder on: the newest
/// pair's word's window from item 1511 to item 1532, which moved the word
/// to run672's ([`coverage_frame_583_window`]).
pub(crate) fn coverage_frame_185_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run669",
        &[(RUN669, 180)],
        WIDENING_COVERAGE_FRAME_185,
        1,
        &[186],
        true,
    )
}

#[test]
fn run669_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_185_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // 192 before item 1530; 100 since: `find_friends`' trainer arm
    // reads the derived flag, and the second Missile Silo agrees.
    // **73** since item 1532 — the control's standing set on block 180,
    // leader 0's `production_step` on 201 and a blank `SITE` slot's `reg`
    // on 376, nothing else: a busy builder's next build takes its own
    // approach.
    pin_eq!(w.firsts.len(), 49, "initial run669 baseline");
    // **The move's value diff, block 183** (item 1530, `docs/AI.md` §143):
    // the Silo `1/2021` stood at (36480, 41088) in ours against (41088,
    // 37248) and agrees in every field now; the three buildings placed on
    // 185 stand where the original's do (`1/2022`'s `job_counter` parts on
    // 275, downstream).
    assert!(
        w.firsts.keys().all(|(who, b, _)| (*who, *b) != (1, 2021)),
        "1/2021 agrees in every compared field"
    );
    for o in [2022, 2023, 2024] {
        assert!(
            w.firsts
                .keys()
                .all(|(who, b, f)| (*who, *b) != (1, o) || !f.ends_with("_internal")),
            "1/{o} stands where the original's does"
        );
    }
    assert!(
        w.firsts
            .keys()
            .all(|(who, _, field)| *who != 1 || !field.starts_with("leader:MAKE")),
        "leader 1's make list agrees on every block"
    );
    // **The move's value diff, item 1532** (`docs/AI.md` §144): `1/10`'s
    // order stack, four orders in ours against six on block 183, and
    // `1/2`, `1/4`, `1/9`'s on 186 (3/4, 3/4, 2/3), agree on every block;
    // `1/9` walks to the Barracks `1/2022`'s ring and starts it on block
    // 275 (`job_counter` 0 against 100 before).
    for o in [2, 4, 9, 10] {
        assert!(
            w.firsts
                .keys()
                .all(|(who, u, f)| (*who, *u) != (1, o) || !f.starts_with("order")),
            "1/{o}'s order stack agrees on every block"
        );
    }
    assert!(
        w.firsts.keys().all(|(who, b, _)| (*who, *b) != (1, 2022)),
        "1/2022 agrees in every compared field"
    );
}

/// run672, item 1532: the lobby's blocks 577..833 at the long's detail —
/// the word 583's block 584 with six before it and 250 after.
pub(crate) const RUN672: &str = "gamelog-run672-eastindies-persian-alltech-window-577-833.txt";

/// The window: block 577 through 833; the word 583's own block is 584.
pub(crate) const WIDENING_COVERAGE_FRAME_583: (i64, i64) = (577, 833);

/// run672 walked from run651's start with the recorder on: the word 583
/// (item 1532), block 584, the word 667 (item 1532), block 668, and the
/// word 727 (item 1539), block 728. It was the `AI_WORDS` window until
/// item 1544 moved the word past it, to run678's.
pub(crate) fn coverage_frame_583_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run672",
        &[(RUN672, 577)],
        WIDENING_COVERAGE_FRAME_583,
        1,
        &[584, 668, 728],
        true,
    )
}

#[test]
fn run672_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_583_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // **107** on the tree item 1546 landed (109 on item 1544's, 247 on
    // item 1539's, 355 on item 1532's): `1/2006`'s capital bit, standing
    // from its founding on 612, agrees since item 1546. Block
    // 577's stand from the window's first block (the control's set, as on
    // run669's 180: the blank `SITE` slots' `reg`, `form`, the pools,
    // `scouts`). Item 1634 removes the false regeneration flags on
    // 1/2007 and 1/2016 at 658: 57 -> 55.
    // Item 3336: −1, `Wall::set_type` leaving the hits to the next `calc_wall_stats` (`docs/AI.md` §272).
    pin_eq!(w.firsts.len(), 53, "initial run672 baseline");
    // **The move's value diff, item 1546** (`docs/AI.md` §149): the
    // Persians' second city `1/2006` carries `city_flags & 0x10` from its
    // founding on block 612 in both.
    pin_eq!(
        w.firsts
            .get(&(1, 2006, "city:city_flags[0x10]".to_string()))
            .map(|(f, _)| *f),
        None,
        "1/2006 is a capital in both"
    );
    // **The move's value diff** (`docs/AI.md` §144): the University
    // `1/2009` replanned its road on 583 in ours, flagged by the Barracks
    // `1/2022`'s activation on 568 where the original's came on 567, a
    // frame before the University's slot; it agrees now in every field
    // through the window's last block (its flag parted again on 779 until
    // item 1544 sent `1/8` to the Bunker).
    let university = w
        .firsts
        .iter()
        .filter(|((who, b, _), _)| (*who, *b) == (1, 2009))
        .map(|(_, (f, _))| *f)
        .min();
    pin_eq!(
        university,
        None,
        "1/2009 agrees in every compared field through the window"
    );
    // **What parts first past the standing block**: leader 1's make list
    // on block 581 (`MAKE[2].num`, `MAKE[3].num` 5 against 10), then the
    // queue prices and buckets on 583; and on **the word's block, 668**,
    // the original holds `1/15`, the three-figure unit `Guy::init_real`
    // made on 667, and ours does not.
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 577)
        .min();
    pin_eq!(
        first,
        Some(741), // Item 3336: 658 → 741, the level-up's hits row closes (`docs/AI.md` §272).
        "the first parting past the standing block"
    );
    pin_eq!(
        w.firsts
            .get(&(1, -1, "leader:MAKE[2].num".to_string()))
            .map(|(f, _)| *f),
        None,
        "leader 1's make list parts on block 581"
    );
    // **The move's value diff** (item 1539, `docs/AI.md` §146): on 668
    // the original held the caravan `1/15` alone and leader 1's
    // `num_units[9]`, `caras`, `active` and `control` one above ours. The
    // Persians' Market `1/2018` trains it on 667 in ours too, and it agrees
    // in every compared field through the window's last block.
    pin_eq!(
        w.firsts
            .keys()
            .filter(|(who, o, _)| (*who, *o) == (1, 15))
            .count(),
        0,
        "1/15 agrees in every compared field"
    );
    for key in [
        "leader:caras",
        "leader:num_units[9]",
        "leader:active",
        "leader:control",
    ] {
        let at = w.firsts.get(&(1, -1, key.to_string())).map(|(f, _)| *f);
        pin!(
            at.is_none_or(|f| f > 728),
            "leader 1's {key} agrees through the word 727's block"
        );
    }
    // **The move's value diff** (item 1544, `docs/AI.md` §148): the word
    // 727's block, 728, had ours' citizen `1/8` (`PEASANTS`) blocked by
    // `1/6`, its approach (42072, 41928) against the original's (41160,
    // 40584) from block 691 — `find_build_spot` on 690 sent it to the
    // Lumber Mill `1/2012` in ours and the Bunker `1/2020` in the original.
    // Ours' builder tally walked the cell circle on 153 live units where
    // `total_units`, owners below nine, is 134 and walks the lists. It
    // agrees in every compared field through the window's last block.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| (*who, *o) == (1, 8) && *f > 577)
            .count(),
        0,
        "1/8 agrees in every compared field past its standing `form`"
    );
}

/// run678, item 1544: the lobby's blocks 977..1233 at the long's detail —
/// the word 982's block 983 with six before it and 250 after.
pub(crate) const RUN678: &str = "gamelog-run678-eastindies-persian-alltech-window-977-1233.txt";

/// The window: block 977 through 1233; the word 982's own block is 983.
pub(crate) const WIDENING_COVERAGE_FRAME_982: (i64, i64) = (977, 1233);

/// run678 walked from run651's start with the recorder on: the word 982
/// (item 1544), block 983, and the word 1183 (item 1546), block 1184. It
/// was the `AI_WORDS` window until item 1552 moved the word past it, to
/// run679's.
pub(crate) fn coverage_frame_982_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run678",
        &[(RUN678, 977)],
        WIDENING_COVERAGE_FRAME_982,
        1,
        &[983, 1184],
        true,
    )
}

#[test]
fn run678_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_982_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    // **139** on the tree item 1558 landed (160 on item 1552's, 307 on item
    // 1546's, 1,378 on item 1544's); 98 stand from the window's first block
    // — `1/2006`'s capital bit no longer among them.
    // Item 4159's residue: 67 -> 66, `score` agrees (the units and combat parts, docs/LEADERS.md §18.5).
    // Item 4435: 66 -> 61, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 61, "initial run678 baseline");
    // Item 3333: who=1's `bucket` timber 17978/17958 and metal 14157/14137 on
    // 1183 close with an Oil Platform priced by the Oil Wells (`docs/AI.md`
    // §270).
    // **The move's value diff, item 1546** (`docs/AI.md` §149): leader 1's
    // make list on 982 holds the Mine (419, 6,300,000) in `MAKE[3]`/`[4]`
    // in both — ours held the Farm (417, 2,520,000) — and the site
    // `1/2025` stands where the original's does; the list parts again on
    // 1186. `1/2006`'s capital bit (standing from 977) agrees.
    pin_eq!(
        w.firsts
            .get(&(1, 2006, "city:city_flags[0x10]".to_string()))
            .map(|(f, _)| *f),
        None,
        "1/2006 is a capital in both"
    );
    // **What parts first past the standing block**: the citizen `1/24`'s
    // `form` on 979, then the queue prices on 983 a unit under (`1/2022`,
    // `1/2024`: the bucket residue standing from 977).
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 977)
        .min();
    pin_eq!(
        first,
        // Item 4435: Some(979) -> Some(1022), a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        Some(1022),
        "the first parting past the standing block"
    );
    pin_eq!(
        w.firsts
            .get(&(1, -1, "leader:MAKE[3].t".to_string()))
            .map(|(f, _)| *f),
        None,
        "leader 1's make list agrees through the window (1186 before item 1552)"
    );
    pin_eq!(
        w.firsts
            .get(&(1, 2025, "build:x_internal".to_string()))
            .map(|(f, _)| *f),
        None,
        "the site 1/2025 stands where the original's does"
    );
    // **The move's value diff, item 1552** (`docs/AI.md` §151): the word
    // 1183's citizen `1/26` (`TypeIndex` 50, `PEASANTS`) held one order on
    // block 1183, the bare `Build` of the Oil Platform `1/2031` (kind 6, at
    // its own point (36478, 34118)), against the original's two — the
    // `ExploreTo` to (42936, 34104) with a path of 8, then the build — and
    // on 1184 stood at x 36478 against 36502. The swarm ring is searched
    // as the leader's barge, takes the water, and `1/26` agrees in every
    // compared field through the window's last block.
    pin_eq!(
        w.firsts
            .keys()
            .filter(|(who, o, _)| (*who, *o) == (1, 26))
            .count(),
        0,
        "1/26 agrees in every compared field"
    );
    // **The move's value diff, item 1558** (`docs/AI.md` §153): the scout
    // `1/0` (`TypeIndex` 77, `ELITESPECIALFORCES`) walked to (24312, 26616)
    // on both sides through block 1200, and on 1201 the original's was
    // bound for the goody cell (38, 34)'s centre, (29592, 26520), with a
    // path of 3, where ours kept (24312, 26616) and its path of 12. The box
    // is on leader 1's ground and its item's `is_seen` falls through to
    // `WorldData::is_seen`'s territory arm (Computerization held), so ours
    // re-aims on 1200 too, and `1/0` agrees through the window's last block.
    pin_eq!(
        w.firsts
            .keys()
            .filter(|(who, o, _)| (*who, *o) == (1, 0))
            .count(),
        0,
        "the scout 1/0 turns for the goody on block 1201 in both"
    );
}

/// run679, item 1552: the lobby's blocks 1272..1528 at the long's detail —
/// the word 1277's block 1278 with six before it and 250 after.
pub(crate) const RUN679: &str = "gamelog-run679-eastindies-persian-alltech-window-1272-1528.txt";

/// The window: block 1272 through 1528; the word 1277's own block is 1278.
pub(crate) const WIDENING_COVERAGE_FRAME_1277: (i64, i64) = (1272, 1528);

/// run679 walked from run651's start with the recorder on. It holds the
/// word 1277 (item 1552), block 1278, and the word 1408 (item 1558), block
/// 1409; it was the `AI_WORDS` window until item 1563 moved the word past
/// it, to run710's.
pub(crate) fn coverage_frame_1277_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run679",
        &[(RUN679, 1272)],
        WIDENING_COVERAGE_FRAME_1277,
        1,
        &[1278, 1409],
        true,
    )
}

#[test]
fn run679_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_1277_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // **144** on the tree item 1588 landed (146 on item 1586's, 203 on
    // item 1563's, 457 on item 1558's, 608 on item 1552's); 127 stand from
    // the window's first block. Item 1588's two: the Oil Platform site
    // `1/2037`, held by ours alone from 1420 — the original disbands it on
    // frame 1419, its 128-frame phase (1419 + 2037 = 27 × 128), with no
    // unit of leader 1's holding it as its action (`docs/AI.md` §162) —
    // and leader 1's `gather_stamp`, 1391 in ours against 1423 on 1424.
    // Item 4435: 74 -> 67, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 67, "initial run679 baseline");
    // **The word 1277's value diff, item 1558** (`docs/AI.md` §153): the
    // scout `1/0` (`TypeIndex` 77) stood apart from the window's first
    // block — (29065, 27134) in ours against (29060, 27038), its move bound
    // for (24312, 26616) in ours and the goody cell's centre (29592, 26520)
    // in the original — and on 1277 the original's stepped into cell
    // (38, 34) and spent five `Unit::explore_goody+0x27c` draws. Ours
    // re-aims on frame 1200 now, and `1/0` agrees in every compared field
    // through the window since item 1563: on item 1558's tree its one row
    // was the barge it boards on 1424, `1/47` in ours against `1/48`, a
    // number the word's own barge `1/46` shifted.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| (*who, *o) == (1, 0))
            .map(|((_, _, k), (f, _))| (k.clone(), *f))
            .collect::<Vec<_>>(),
        Vec::<(String, i64)>::new(),
        "the word's scout 1/0 agrees in every compared field"
    );
    // **The word 1408's value diff, item 1563** (`docs/AI.md` §155): the
    // citizen `1/8` (`TypeIndex` 50, `PEASANTS`) parted first on block
    // 1340, its `ExploreTo` (36168, 35976) and `off` (72, 648) in ours —
    // the Bunker `1/2030`'s ring — against the Mine `1/2028`'s (37416,
    // 33864) and (552, 72) in the original. Its `find_build_spot` on 1339
    // counted two builders on each site; the original's circle walk drops
    // `1/24`, on the water of a coastal cell, from 2028's. Ours sends it to
    // 2028 now, it casts its transport on 1408 and is inside the barge
    // `1/46` on 1409 in both, and no key of `1/8` parts past its standing
    // `form` on 1272.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| (*who, *o) == (1, 8) && *f > 1272)
            .count(),
        0,
        "the word's citizen 1/8 agrees in every compared field"
    );
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 1272)
        .min();
    // **The word 1532's value diff, item 1586** (`docs/AI.md` §161): army
    // `1/0`'s `1/38`, `1/43` and `1/45` parted first on block 1435 — ours
    // (42511, 37009), (42587, 38956), (42572, 38466) against (42517,
    // 37030), (42588, 38964), (42574, 38482) — stepping at the group's cap
    // of 25 (`1/45` 31, the Modern Infantry's `× 5 / 4`) where the original
    // steps at the leader `1/28`'s 47: frame 1434 is the army's normalize
    // (`1434 − 30 + 4 ≡ 0 mod 128`), and `Group::normalize`'s tail lifts
    // the cap. No key of army 1's members parts in the window past `1/28`'s
    // `order:group.id` stamp on 1277 (1276002 against 1282502) now.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| {
                *who == 1 && [28, 38, 43, 44, 45].contains(o) && *f > 1277
            })
            .count(),
        0,
        "the word's army 1/0 agrees in every compared field"
    );
    // The Oil Platform site `1/2037` (`orig_type` 422) is gone on block
    // 1420 in both (item 1588).
    pin_eq!(
        w.firsts
            .keys()
            .filter(|(who, o, _)| (*who, *o) == (1, 2037))
            .count(),
        0,
        "the Oil Platform site 1/2037 is disbanded on 1419 in both"
    );
    pin_eq!(
        first,
        Some(1292),
        "the first parting past the standing block"
    );
}

/// run710, item 1563: the lobby's blocks 1527..1783 at the long's detail —
/// the word 1532's block 1533 with six before it and 250 after.
pub(crate) const RUN710: &str = "gamelog-run710-eastindies-persian-alltech-window-1527-1783.txt";

/// The window: block 1527 through 1783; the word 1532's own block is 1533.
pub(crate) const WIDENING_COVERAGE_FRAME_1532: (i64, i64) = (1527, 1783);

/// run710 walked from run651's start with the recorder on. It holds the
/// word 1532 (item 1563), block 1533, the word 1610 (item 1586), block
/// 1611, the word 1696 (item 1588), block 1697, and the word 1719 (item
/// 1589), block 1720; it was the `AI_WORDS` window until item 1591 moved
/// the word past it, to run711's.
pub(crate) fn coverage_frame_1532_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run710",
        &[(RUN710, 1527)],
        WIDENING_COVERAGE_FRAME_1532,
        1,
        &[1533, 1611, 1697, 1720],
        true,
    )
}

#[test]
fn run710_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_1532_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // **163** on the tree item 1598 landed, merged with the race's 1565 chain
    // (210 on 1598's own base, 224 on item 1591's, 360 on item 1589's, 478 on
    // item 1588's, 764 on item 1586's, 1034 on item 1563's); 151 stand
    // from the window's first block (167 on 1563's), and army 1's
    // `1/28`, `1/38`, `1/43`, `1/44` and `1/45` are no longer among them:
    // the army's normalize on 1434 puts its group's cap back to the
    // leader's 47 (`docs/AI.md` §161).
    // Item 2761: 106 → 100 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 3279: −14, `death:extra` on a capture that logs no `DEATHS` (`docs/AI.md` §259).
    // Item 3708: 79 → 78, a fort placed but not built no longer
    // counts in the site sweep (`fort_at` asks `active`, `docs/AI.md` §358.3).
    // Item 4159's residue: 79 -> 78, `score` agrees (the units and combat parts, docs/LEADERS.md §18.5).
    // Item 4435: 78 -> 69, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 66, "initial run710 baseline");
    // **The word 2288's value diff, item 1598** (`docs/AI.md` §166): the
    // ARMOREDCAVALRY `1/40` (`TypeIndex` 220), put ashore by Freighter
    // `1/52` on 1703, parted first there — `pos` ours (42648, 37176)
    // against (42648, 37128) — because ours' sweep refused the original's
    // spot on occupancy cell (890, 771), which `1/12`'s landing on tick
    // 1113 clears in the original (run712's packet, run713's watch). No
    // key of `1/40` parts in the window now.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| *who == 1 && *o == 40)
            .count(),
        0,
        "the word's landing 1/40 agrees in every compared field"
    );
    // **The word 1719's value diff, item 1591** (`docs/AI.md` §164): the
    // ICBM `1/42` (`TypeIndex` 316, `ICBM`, inside the silo `1/2015`)
    // parted first on block 1570 — `order:length` 0 against 1,
    // `orders.len` 0 against 1: on frame 1569 (`(1569 + 2015) % 128 ==
    // 0`) the original's silo arm gave it `AIR_ATTACK_GROUND` (type 24) at
    // Napata's point (6240, 7008), and ours had no silo arm. It leaves on
    // 1600 (the silo's `visible` −1 on 1601) and its round lands on 1719,
    // `0/2000`'s `damage` 1560 on 1720 in both. No key of `1/42` parts in
    // the window now.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| *who == 1 && *o == 42)
            .count(),
        0,
        "the word's ICBM 1/42 agrees in every compared field"
    );
    // **The word 1696's value diff, item 1589** (`docs/AI.md` §163): the
    // Freighter `1/52` (`TypeIndex` 322, `TRANSPORTFREIGHTER`, carrying
    // `1/40`) parted first on block 1686 — `path:length` 9 against 17,
    // `path_recursion` 10 against 1, `order:move.last_x/y` (42816, 37233)
    // against −1 — where on 1685 the original's tile search ran 63
    // `calc_cost`s from tile (221, 191) to its waypoint (42168, 37704)
    // and ours, walking the goal back from region 12 toward its own tile's
    // 0, refused the plan, popped the waypoint and spent a second grid draw
    // on 1696. No key of `1/52` parts past its standing `form` on its
    // birth block, 1529.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| *who == 1 && *o == 52 && *f > 1529)
            .count(),
        0,
        "the word's Freighter 1/52 agrees in every compared field"
    );
    // **The word 1610's value diff, item 1588** (`docs/AI.md` §162): the
    // citizen `1/10` (`TypeIndex` 50, `PEASANTS`) parted first on block
    // 1584 — ours' stack 4 with an `ExploreTo` (28488, 31272) for the
    // Oil Platform site ours alone held at (28032, 31104), against the
    // original's 2, `[Build 2038, ExploreTo (34632, 33528)]` — and on 1610
    // its caravan path (586 `calc_road_cost` draws against 578). The
    // original disbanded that site on frame 1419 (`Wall::process`'s
    // oil-platform arm), so the next site placed took its number: on 1583
    // `1/2037` is at (32640, 34176), city 2, in both, where ours' was
    // (28032, 31104), city −1, and `1/2043` the Wonder at (34560, 37632).
    // `1/10` holds two orders on 1584 in both and no key of it parts in
    // the window past its standing `form` on 1527; nor does a key of the
    // four sites.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| {
                *who == 1 && [10, 2037, 2043, 2044].contains(o) && *f > 1527
            })
            .count(),
        0,
        "the word's citizen 1/10 and the sites agree in every compared field"
    );
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 1527)
        .min();
    // `1/52`'s `form`, −1 in ours against 0, on the block it is born
    // (`1/28`'s `half_step` and move on 1528 until item 1586).
    pin_eq!(
        first,
        // Item 4435: Some(1529) -> Some(1574), a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        Some(1574),
        "the first parting past the standing block"
    );
}

/// run711, item 1591: the lobby's blocks 1954..2210 at the long's detail —
/// the word 1960's block 1961 with six before it and 250 after.
pub(crate) const RUN711: &str = "gamelog-run711-eastindies-persian-alltech-window-1954-2210.txt";

/// The window: block 1954 through 2210; the word 1960's own block is 1961.
pub(crate) const WIDENING_COVERAGE_FRAME_1960: (i64, i64) = (1954, 2210);

/// run711 walked from run651's start with the recorder on. It holds the
/// word 1960 (item 1591), block 1961, and the word 2166 (item 1594), block
/// 2167; it was the `AI_WORDS` window until item 1598 moved the word past
/// it, to run714's.
pub(crate) fn coverage_frame_1960_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run711",
        &[(RUN711, 1954)],
        WIDENING_COVERAGE_FRAME_1960,
        1,
        &[1961, 2167],
        true,
    )
}

#[test]
fn run711_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_1960_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // **151** on item 1602's tree (204 on the tree item 1598 landed,
    // merged with the race's 1565 chain; 286 on 1598's own base, 482 on
    // item 1594's, 2077 on item 1591's); 150
    // stand from the window's first block (310 on 1591's). On 1591's tree
    // ours' `1/42` was a two-figure unit at (35886, 39011), `myhits` 90,
    // where the original's is a citizen (`TypeIndex` 50) at (30456, 37080)
    // and its two-figure unit is `1/62`: the gap's births had taken other
    // numbers.
    // Item 2761: 106 → 102 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 3279: −14, `death:extra` on a capture that logs no `DEATHS` (`docs/AI.md` §259).
    // Item 4159's residue: 68 -> 67, `score` agrees (the units and combat parts, docs/LEADERS.md §18.5).
    // Item 4435: 67 -> 60, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 56, "initial run711 baseline");
    // **The word 1960's value diff, item 1594** (`docs/AI.md` §165): on
    // 1954 every number player 1's births took in the gap is the
    // original's. The Freighter `1/37` (`TypeIndex` 322) reached the Oil
    // Platform `1/2031` on 1787 carrying the citizen `1/26`; it dies there
    // and `1/26` stands `inside 2031` in both, where ours kept the boat in
    // the platform with `1/26` aboard (`inside` 37 against 2031), and ours'
    // 1835 birth took 62 for the original's 37. The ICBM's number 42 is
    // held to 1871 (30 frames past its round), so the 1852 birth takes 62
    // and the 1908 citizen 42: `1/37` at (38010, 41471), `1/42` at (30456,
    // 37080), `1/62` at (35886, 39011) and `1/67`..`1/70` agree in every
    // compared field to 2163, and `1/71`/`1/72` keep only `form` (−1
    // against 0) on 1954. The first of them to part is `1/68`, on 2164 —
    // two frames before the word 2166, and the item after's to read.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| {
                *who == 1 && *f < 2164 && [26, 37, 42, 62, 67, 68, 69, 70, 2031].contains(o)
            })
            .count(),
        0,
        "the gap's births and the platform's citizen agree in every compared field"
    );
    // **The word 2288's value diff, item 1598** (`docs/AI.md` §166): the
    // chain behind 2166's extra `move_step+0x823` stand — `1/40` landed on
    // 1703 (run710), `1/52`'s half step on 2045 off its waypoint probe,
    // `1/68`'s on 2164, its stand against `1/73` on 2166 — agrees in every
    // compared field over the whole window.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| *who == 1 && [40, 52, 68, 73].contains(o))
            .count(),
        0,
        "the word 2166's chain agrees in every compared field"
    );
    // **The word 2296's value diff, item 1602** (`docs/AI.md` §168): on
    // 2183 leader 1's Oil Platform `1/2048` stood at (28032, 31104) in ours
    // and (44928, 24192) in the original, `1/2049` on 2186 at the other
    // site, and the citizen `1/83` walked to the first. The original's
    // disband of the earlier `1/2048` on 2048 flagged (36, 40), and its oil
    // arm passed it over on 2182. The three agree in every compared field.
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| *who == 1 && [83, 2048, 2049].contains(o))
            .count(),
        0,
        "the two platforms and their builder agree in every compared field"
    );
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 1954)
        .min();
    // `1/19`'s order list on 1966 (`1/40`'s `order:move.dest` on 1956 until
    // item 1598).
    pin_eq!(
        first,
        Some(1972),
        "the first parting past the standing block"
    );
}

/// run714, item 1598: the lobby's blocks 2283..2539 at the long's detail —
/// the word 2288's block 2289 with six before it and 250 after.
pub(crate) const RUN714: &str = "gamelog-run714-eastindies-persian-alltech-window-2283-2539.txt";

/// The window: block 2283 through 2539; the word 2288's own block is 2289.
pub(crate) const WIDENING_COVERAGE_FRAME_2288: (i64, i64) = (2283, 2539);

/// run714 walked from run651's start with the recorder on. It holds the
/// word 2288 (item 1598), block 2289, and the word 2296 (item 1602), block
/// 2297; it was the `AI_WORDS` window until item 1605 moved the word past
/// it, to run715's.
pub(crate) fn coverage_frame_2288_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run714",
        &[(RUN714, 2283)],
        WIDENING_COVERAGE_FRAME_2288,
        1,
        &[2289, 2297],
        true,
    )
}

#[test]
fn run714_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_2288_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // **163** on item 1605's tree (1986 on item 1602's, 2949 on the tree
    // item 1598 landed, merged with the race's 1565 chain; 3015 on 1598's
    // own base); 116 stand from the window's first block (135 on 1602's,
    // 181 on 1598's merged tree), the human leader's `control`,
    // `num_units`, `treaties[1]` and `SITE` `reg` (65 against 0, item
    // 1591's), Napata's `raid_stamp` (agreeing since item 2235) and its units' `death:extra` among
    // them. Until item 1602 the word 2288's own block parted on `1/83`,
    // `collide` 0 against 1: the original's `1/83` stood blocked by `1/91`
    // on its way to the other Oil Platform site (`docs/AI.md` §168).
    // Neither `1/83` nor `1/2048` parts in the window now. The first
    // parting past the standing block is leader 1's pool row 70 on 2293
    // (`[95]` against none, the kind run711 parts on 1972..2188).
    // **The word 2296's value diff, item 1605** (`docs/AI.md` §169): on
    // block 2297 the original's human leader has `attacked_by` 1 and
    // `frame_attacked` 2296 and ours had −1 and 0 — leader 1's navy, army
    // slot 2, scored Napata in the original alone, where ours' coast test
    // read Napata's `ocean` as 0 against 25 because no sweep ran for a
    // human. With the human's sweep the twelve census rows of `0/2000`
    // agree from the window's first block and nothing of the human parts
    // past it; leader 1's army marches on Napata in both, and `1/51`'s
    // `path[2].to` on 2297 — (1848, 8616) against (2616, 8616) — is the
    // first of it to part, the item after's hypothesis.
    // Item 2761: 109 → 105 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 3279: −14, `death:extra` on a capture that logs no `DEATHS` (`docs/AI.md` §259).
    // Item 4435: 75 -> 64, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 59, "initial run714 baseline"); // Item 2677: −1, a key the crash strike or the capture fraction closed (parked 2680).
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), _)| *who == 1 && [83, 2048].contains(o))
            .count(),
        0,
        "the builder and the first platform agree over the window"
    );
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, _, _), (f, _))| *who == 0 && (2284..=2297).contains(f))
            .count(),
        0,
        "nothing of the human parts past the standing block to the word's"
    );
    pin_eq!(
        w.firsts
            .keys()
            .filter(|(who, o, what)| *who == 0 && *o == 2000 && what.starts_with("city:"))
            .map(|(_, _, what)| what.as_str())
            .collect::<Vec<_>>(),
        Vec::<&str>::new(),
        "Napata's census rows agree, its raid stamp with them (item 2235)"
    );
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 2283)
        .min();
    pin_eq!(
        first,
        Some(2293),
        "the first parting past the standing block"
    );
}

/// run715, item 1605: the lobby's blocks 2863..3119 at the long's detail —
/// the word 2868's block 2869 with six before it and 250 after.
pub(crate) const RUN715: &str = "gamelog-run715-eastindies-persian-alltech-window-2863-3119.txt";

/// The window: block 2863 through 3119; the word 2868's own block is 2869.
pub(crate) const WIDENING_COVERAGE_FRAME_2868: (i64, i64) = (2863, 3119);

/// run715 walked from run651's start with the recorder on — the newest
/// pair's word's window until item 1614. It holds the word 2868 (item
/// 1605), block 2869, and the word 2969 (item 1608), block 2970.
pub(crate) fn coverage_frame_2868_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run715",
        &[(RUN715, 2863)],
        WIDENING_COVERAGE_FRAME_2868,
        1,
        &[2869, 2970],
        true,
    )
}

/// Original live-count transitions, plus the whole-window differential.
/// Item 1647 keeps the census/fleet asymmetry observable on both writers.
fn pin_caravan_counts(w: &harness::tests::Widened, name: &str, samples: &[(i64, i64)]) {
    let path = dump(name).expect("the widening just read this capture");
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    for &(block, count) in samples {
        let at = ix.frames().iter().position(|f| f.number == block).unwrap();
        let text = ix.read_frame(at).unwrap();
        let log = crate::gamelog::Log::parse_eager(&text);
        let leader = log.leader_block(block, 1).expect("original leader record");
        pin_eq!(
            leader.int("caras"),
            Some(count),
            "original caras on {block}"
        );
    }
    pin_eq!(
        w.firsts.get(&(1, -1, "leader:caras".to_string())),
        None,
        "caras agrees over every compared block of {name}"
    );
}

#[test]
fn run715_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_2868_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_caravan_counts(
        &w,
        RUN715,
        &[
            (2949, 6),
            (2950, 7),
            (2975, 7),
            (2976, 6),
            (2989, 6),
            (2990, 7),
        ],
    );
    // **154** on item 1614's tree (5842 on item 1608's merged with item
    // 1600's, 6299 on that base, 6302 on item 1605's); 119 stand from the
    // window's first block — 122 before item 1614
    // — the human leader's `control`, `num_units`, `treaties[1]` and
    // `SITE` `reg`, its units' `death:extra`, Napata's `ever_seen`.
    // **The word 2868's value diff, item 1608** (`docs/AI.md` §170): on
    // block 2869 the original's Advanced Machine Gun `1/74`, guarding
    // `1/72`, carries a `CASTORDER` 654 (`UNPACK2`) over its `GUARDORDER`
    // at `idle` 30, and the AA missile `1/94` stands at (35112, 36840)
    // with `collide_o` 74 and a pushed detour; ours had the guard alone and
    // `1/94` at (35091, 36863), its step having pushed past a packed `1/74`.
    // With the guard's unpack the two agree there, `1/74` unpacks on 2893
    // (25 frames, block 2894) and the MLRS `1/65` on 2899 (20 frames,
    // block 2900) in both, and none of the three parts in the window. The
    // first parting past the standing block is `1/152`'s `form` on 2872
    // (−1 against 0), which the base's 2869 hid. The word 2969's block
    // 2970: the original's `1/16` blocked by `1/9` (`collide_o` 9, `coll`
    // (35374, 37865)), ours walked on to (35375, 37892) under a half step
    // — the item after's hypothesis, not a cause. **The word 2969's value
    // diff, item 1614** (`docs/AI.md` §172): the original's step was the
    // Forced March's 64, not ours' 37 — the General `1/150`, 599 hits,
    // sight 14 and speed 73 on block 2909 in both now, reaches `1/16` at
    // 18 tiles — and on block 2970 `1/16` stands blocked by `1/9` at
    // (35400, 37944) on both sides. Block 2975's `1/66` at (34744, 39242)
    // and block 2995's `1/152` with its guard alone agree too, and `1/41`
    // is ashore on 2996: **no position parts in the window**. What stands
    // past 2863 is births' `form`, two pools' `held`, Napata's flags,
    // three `mirror` bits, `caras`, a `SITE` region and one group's `id`
    // on 3069. The word 3142 lies past the window (run716's). Item 1620:
    // 154 → 150 on its merged tree, `treaties` compared as the word
    // (`docs/AI.md` §173). Item 1625: Napata's `damage` and `city_flags`
    // `[0x2]`, `[0x4]` on 2940 agree — the Jet Fighter `1/115`'s AA rockets
    // of 2933 and 2938 are missiles, and land on 2945 and 2950 along their
    // spline where the straight line put them on 2939 and 2942
    // (`docs/AI.md` §174). **147** on item 1625's tree merged with 1620's.
    // Item 2761: 114 → 110 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 4435: 88 -> 73, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 65, "initial run715 baseline");
    pin_eq!(
        w.firsts
            .iter()
            .filter(|((who, o, _), (f, _))| *who == 1 && [65, 74, 94].contains(o) && *f <= 2970)
            .count(),
        0,
        "the two packers and the missile they met agree to the word's block"
    );
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 2863)
        .min();
    pin_eq!(
        first,
        // Item 4435: Some(2872) -> Some(2910), a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        Some(2910),
        "the first parting past the standing block"
    );
}

/// run716, item 1614: the lobby's blocks 3137..3393 at the long's detail —
/// the word 3142's block 3143 with six before it and 250 after.
pub(crate) const RUN716: &str = "gamelog-run716-eastindies-persian-alltech-window-3137-3393.txt";

/// The window: block 3137 through 3393; the word 3142's own block is 3143.
pub(crate) const WIDENING_COVERAGE_FRAME_3142: (i64, i64) = (3137, 3393);

/// run716 walked from run651's start with the recorder on. It held the
/// word 3142 (item 1614), block 3143, until item 1625 moved it to 3395.
pub(crate) fn coverage_frame_3142_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run716",
        &[(RUN716, 3137)],
        WIDENING_COVERAGE_FRAME_3142,
        1,
        &[3143],
        true,
    )
}

#[test]
fn run716_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_3142_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_caravan_counts(
        &w,
        RUN716,
        &[(3376, 8), (3385, 8), (3386, 7), (3388, 7), (3389, 6)],
    );
    // **2160** on item 1614's tree; 131 stand from the window's first
    // block, the human leader's and its units' among them. The first
    // parting past it is Napata's `reduce_stamp` on 3138 (ours 2383, the
    // original's 3137), then the planes `1/139`, `1/155` and `1/158`'s
    // order (`kind` 16 against 17, two orders against one) on 3139–3140.
    // **The word 3142's own block, 3143**: the Advanced Battleship `1/59`
    // (`TypeIndex` 350, leader 1's navy, army slot 2) carries an
    // `ATTACKORDER` (kind 10) on Napata in ours — its figure's `ox` 2000,
    // `whom` 0, `recharging` 40 — where the original's has a move (kind
    // 1, three orders against two) and stands at (3342, 12584) on 3142
    // against ours' (3320, 12634): the attack roll ours spends at index
    // 3. The item after's hypothesis, not a cause.
    // Item 1620: 2160 → 2156 (`docs/AI.md` §173). **Item 1625, the word
    // 3142's value diff** (`docs/AI.md` §174): Napata's `damage` 1524 13/16
    // on block 3137 and 1560 on 3138 on both sides now, `1/49`'s first
    // cruise missile landing on 3136 and its second on 3137 (13 frames
    // along the spline, run717); so on 3141 the city is at its ceiling,
    // `do_move`'s building arm finds it out of range here (`active`) as
    // the original's `valid_target` refuses it there, and `1/59` keeps its
    // move: on block 3142 it stands at (3342, 12584) under `MOVE` to
    // (3528, 12168) over `ATTACK` (`new_ord` 1) over `ATTACK_TO`, three
    // orders, and on 3143 `ox` −1, `recharging` 0, in both. Napata's
    // `reduce_stamp` and the bombers' and jets' strafes (`kind` 16 against
    // 17 on 3139–3140) agree too. The first parting past the standing
    // block is Napata's `damage_frac` at its ceiling on 3138 (ours 0, the
    // original's 10); what stands past it is births' `form`, group `id`s
    // and, from 3383, a city's queue cost, a `MAKE` value and `1/203`'s
    // position on 3387. The word 3395 lies past the window (run721's).
    // **190** on item 1625's tree merged with 1620's (194 before it).
    // Item 2761: 153 → 149 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 4435: 124 -> 77, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 65, "initial run716 baseline"); // Item 2677: −1, a key the crash strike or the capture fraction closed (parked 2680). // Item 3172: −3, the Sulphur siege arm (`get_cost`, a Siege Factory unit)
    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 3137)
        .min();
    pin_eq!(
        first,
        // Item 4435: Some(3139), // Item 2677: 3138 -> 3139 (parked 2680). -> Some(3200), // Item 2677: 3138 -> 3139 (parked 2680)., a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        Some(3200), // Item 2677: 3138 -> 3139 (parked 2680).
        "the first parting past the standing block"
    );
}

/// run721, item 1625: the lobby's blocks 3389..3645 at the long's detail —
/// the word 3395's block 3396 with seven before it and 249 after.
pub(crate) const RUN721: &str = "gamelog-run721-eastindies-persian-alltech-window-3389-3645.txt";

/// The window: block 3389 through 3645; the word 3395's own block is 3396.
pub(crate) const WIDENING_COVERAGE_FRAME_3395: (i64, i64) = (3389, 3645);

/// run721's window as it stood while the word was inside it (items 1625
/// to 1667); the word left it for run754's on item 1668.
pub(crate) fn coverage_frame_3395_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run721",
        &[(RUN721, 3389)],
        WIDENING_COVERAGE_FRAME_3395,
        1,
        &[3395, 3396, 3398, 3440],
        true,
    )
}

/// run754, item 1668: the lobby's blocks 3838..4094 at the long's detail —
/// the word 3843's block 3844 with six before it and 250 after.
pub(crate) const RUN754: &str = "gamelog-run754-eastindies-persian-alltech-window-3838-4095.txt";

/// The window: block 3838 through 4094 (and a closing 4104).
pub(crate) const WIDENING_COVERAGE_FRAME_3843: (i64, i64) = (3838, 4095);

/// run754's window as it stood while the word was inside it (items 1668
/// to 1673); the word left it for run762's on item 1700.
pub(crate) fn coverage_frame_3963_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run754",
        &[(RUN754, 3838)],
        WIDENING_COVERAGE_FRAME_3843,
        1,
        &[3843, 3844, 3963, 3964, 3982, 3983],
        true,
    )
}

/// run762, item 1700: the lobby's blocks 4420..4676 at the long's detail —
/// the word 4425's block 4426 with six before it and 250 after.
pub(crate) const RUN762: &str = "gamelog-run762-eastindies-persian-alltech-window-4420-4677.txt";

/// The window: block 4420 through 4676 (and a closing 4686).
pub(crate) const WIDENING_COVERAGE_FRAME_4425: (i64, i64) = (4420, 4677);

/// **The coverage pair's word 4582's window** — it was the `AI_WORDS` window
/// until item 1719 moved the word to the trace's end, 4730: run762 walked
/// from run651's start with the recorder on. It holds the word 4425 (item
/// 1700), block 4426, and 4582 (item 1714), block 4583; the compared pin
/// and the coverage driver keep walking it.
pub(crate) fn coverage_frame_4582_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run762",
        &[(RUN762, 4420)],
        WIDENING_COVERAGE_FRAME_4425,
        1,
        &[4582, 4583],
        true,
    )
}

/// run763's blocks: the last running blocks 4677..4730 and the closing state
/// (4731).
pub(crate) const RUN763: &str =
    "gamelog-run763-eastindies-persian-alltech-closing-window-4677-4731.txt";

/// The window: block 4677 through the closing block 4731.
pub(crate) const WIDENING_COVERAGE_CLOSING: (i64, i64) = (4677, 4732);

/// **The closed word's window** (item 1719): the coverage pair's last
/// running blocks and its closing state, walked from run651's start with the
/// recorder on.
pub(crate) fn coverage_closing_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[COVERAGE.start],
        true,
        COVERAGE.long,
        "run763",
        &[(RUN763, 4677)],
        WIDENING_COVERAGE_CLOSING,
        1,
        &[4731],
        true,
    )
}

#[test]
fn run763_s_closing_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_closing_window() else {
        return;
    };
    pin_eq!(w.blocks, 54, "every captured running block, 4677..4730");
    // Item 1719: 230 keys, the standing families of run762's tail (`form`
    // -1 against 0, `mirror`, `attrition` 6 against 24 and its one-point
    // `hits` rows) and, on 4677 and 4702, two Move orders ours reads as one
    // (`1/240`, `1/259`: `order:kind` 17 against 16). No draw parts.
    // Item 1870 (the nuke embargo, the Fort's count): 230 -> 228.
    // Item 2193 (a landing leader's turn toggles its group's `facing`):
    // 192 -> 191; no draw parts, and the key that left was not named.
    // Item 2384: 190 -> 191, `leader:aggression[i]` ours 0 theirs 1
    // (compared since 2384; theirs' writer on an at-war slot is parked 2385).
    // Item 2761: 190 → 186 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 4159's third residue: 161 -> 128, the bleed reads the record's `anti_att` and the Foraging arm (`docs/ATTRITION.md` §3).
    // Item 4435: 128 -> 76, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 65, "run763 keys that part (item 1719)"); // Item 2677: −1, a key the crash strike or the capture fraction closed (parked 2680). // Item 3172: −1, the Sulphur siege arm (`get_cost`, a Siege Factory unit) // Item 4522: −2, the Helicopter separation's `dest_angle` and `last_angle` (`docs/PRODUCTION.md`, "The push's angle").
}

#[test]
fn run762_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_4582_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // The word 4425 (block 4426): the original's `1/2010` queues a second
    // `1/245` where ours has already produced it (`num_queued[245]` 1
    // against 0, `num_units[245]` 13 against 14); 2322 keys (2320 before item
    // 1497's two) over the
    // window, most of them the first block's standing rows.
    // Item 1714: the Airbase `1/2010`'s jet stays queued (`Build::finished`
    // -1 at ten homed aircraft), 4426 agrees; the word is **4582** (block
    // 4583): the original births `1/169` (`num_units[8]` 5 against 4,
    // `active` 179 against 178). 2322 -> 1167 keys.
    // Item 1719: the Kremlin's `Build::process` arm trains the SPY `1/169`
    // on 4582 (`1/2033` finished on 4573, `recharging` 1, and `(2033 + 4582)
    // % 15 == 0`), so 4583 agrees on `num_units[8]`, `active` and the unit
    // itself, and the draw stream agrees to the trace's end, 4730: 1167 ->
    // 250 keys.
    // Item 2193 (a landing leader's turn toggles its group's `facing`):
    // 199 -> 197; the keys that left were not named.
    // Item 2384: 196 -> 197, `leader:aggression[i]` ours 0 theirs 1
    // (compared since 2384; theirs' writer on an at-war slot is parked 2385).
    // Item 2761: 196 → 192 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 4159's residue: 168 -> 167, `score` agrees (the units and combat parts, docs/LEADERS.md §18.5).
    // Item 4159's third residue: 167 -> 137, the bleed reads the record's `anti_att` and the Foraging arm (`docs/ATTRITION.md` §3).
    // Item 4435: 137 -> 80, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    pin_eq!(w.firsts.len(), 69, "run762 keys that part (item 1719)"); // Item 2677: −1, a key the crash strike or the capture fraction closed (parked 2680). // Item 3172: −1, the Sulphur siege arm (`get_cost`, a Siege Factory unit) // Item 4522: −2, the Helicopter separation's `dest_angle` and `last_angle` (`docs/PRODUCTION.md`, "The push's angle").
}

#[test]
fn run754_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_3963_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    // The word 3843's block 3844 (item 1668): the original's Terra Cotta
    // Army `1/2042` births a squad of the Mech Infantry (`1/235`..`1/237`)
    // and the leader's `num_units[54]` reads 5 against ours' 4. Item 1669
    // builds the arm and that block agrees but for the group lists the dump
    // does not print and `1/233`'s `form`, on 3843. The word is **3963**
    // (block 3964): the dump alone holds `1/246`..`1/252`, and `1/165`
    // reads two orders against one. 2460 -> 1583 keys over the tail.
    // Item 1673: the General `1/150`'s `mana_burn` ran down at one a frame
    // (480 on 3864 against the original's 0), short of the 1000 the cast
    // needs; its order kind 12 against 14 and `spell_time` on 3865 part no
    // more, `1/246`..`1/252` are linked. 1583 -> 409 keys; the new word is
    // 3982 (block 3983): the leader's MAKE rows.
    // Item 1700: the temple arm's `city_flags & 0x1000` ×10 puts the
    // Temple at the head of the Persian make list on 3982 as the
    // original's; the MAKE rows agree, 409 -> 204 keys, and the word is
    // **4425**, past this window's last block (4094).
    // Item 1497: `myhits` and `construct_hits` compared on buildings, +2
    // on the tree before item 1700 (411); measured on the merged tree: 204.
    // Item 2761: 176 → 172 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 3961: +1, `healing` on `1/116` (4025, ours 45 theirs 0): our civilian heal on a
    // citizen whose hits already part from 3923 (its attrition, 3917); theirs is whole.
    // Item 4159's residue: 143 -> 142, `score` agrees (the units and combat parts, docs/LEADERS.md §18.5).
    // Item 4159's third residue: 142 -> 138, the bleed reads the record's `anti_att` and the Foraging arm (`docs/ATTRITION.md` §3).
    // Item 4435: 138 -> 78, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    // Item 4508: 71 -> 68, a computer's bomber searches round itself (`find_new_bomber_target`).
    pin_eq!(w.firsts.len(), 68, "run754 keys that part (item 1669)"); // Item 2677: −1, a key the crash strike or the capture fraction closed (parked 2680). // Item 3172: −9, the Sulphur siege arm (`get_cost`, a Siege Factory unit)
}

#[test]
fn run721_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = coverage_frame_3395_window() else {
        return;
    };
    pin_eq!(w.blocks, 257, "every captured block");
    pin_caravan_counts(
        &w,
        RUN721,
        &[
            (3389, 6),
            (3397, 6),
            (3398, 7),
            (3412, 7),
            (3413, 8),
            (3425, 9),
        ],
    );
    // **2326** on item 1625's tree; 147 stand on this branch at the first
    // block — the human leader's and its units' rows, the pools, Napata,
    // `1/84` and `1/203` (whose position parts on 3387, run716). The first
    // parting past it is `1/203`'s figure angle on 3390, then births'
    // `form`. **The word 3395's own block, 3396**, and the block before:
    // on 3395 four of the computer's buildings (`1/2028`, `1/2035`,
    // `1/2042`, `1/2045`) carry `regen_roads` 1 in ours against 0 — beside
    // ours' `PathFinder::calc_road_cost` draws on 3395. Item 1634 resolves
    // those four flags by ordering regeneration before the city upgrade.
    // 2330 before item 1620, 2326 after it; now 2359 over the diverged
    // tail, with a longer agreeing draw prefix through 3396. The new word
    // is 3397, block 3398: the original's new caravan is absent.
    // Item 1647 repairs live fleet counts: 2359 -> 951; caras agrees
    // throughout and the caravan agrees through the new word 3439.
    // Item 2761: 179 → 175 with `Unit::close`'s count (`docs/AI.md` §232).
    // Item 4508: 67 -> 63, a computer's bomber searches round itself (`find_new_bomber_target`).
    pin_eq!(
        w.firsts.len(),
        // Item 4435: re-pinned, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        62, // Item 2677: −1 (parked 2680). // Item 3172: −16, the Sulphur siege arm (`get_cost`, a Siege Factory unit) // Item 3336: −1, `Wall::set_type`'s hits (`docs/AI.md` §272) // Item 3335: −1, the group change (every attacking type in its trainer's group) // Item 4522: −1, the Helicopter separation's `dest_angle` and `last_angle` (`docs/PRODUCTION.md`, "The push's angle").
        "run721 after find_path relocates a unit off a refusing tile (item 1667: 394 -> 326)"
    );
    let path = dump(RUN721).expect("the replay just read run721");
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let at = ix.frames().iter().position(|f| f.number == 3398).unwrap();
    let frame = ix.frame_state(at).unwrap();
    let born = frame
        .units
        .iter()
        .find(|u| (u.who, u.o) == (1, 207))
        .unwrap();
    pin_eq!(born.uid, Some(325), "the newly born caravan's identity");
    pin_eq!((born.pos.x, born.pos.y), (37560, 40008));
    pin_eq!(born.guys.first().and_then(|g| g.kind), Some(59));
    pin!(
        w.firsts
            .iter()
            .all(|((who, o, _), (block, _))| (*who, *o) != (1, 207) || *block > 3440),
        "the new caravan's entire compared record agrees through the new word"
    );
    for block in [3394, 3395, 3396] {
        let at = ix.frames().iter().position(|f| f.number == block).unwrap();
        let frame = ix.frame_state(at).unwrap();
        for (o, next) in [(2028, 2035), (2035, 2042), (2042, 2045), (2045, -1)] {
            let b = frame
                .builds
                .iter()
                .find(|b| (b.who, b.o) == (1, o))
                .unwrap();
            pin_eq!(b.city, Some(if block == 3394 { -1 } else { 1 }));
            pin_eq!(b.city_down, Some(if block == 3394 { -1 } else { next }));
            pin_eq!(
                b.build_masks.unwrap() & 0x100,
                0,
                "new member {o}, block {block}"
            );
        }
        if block == 3395 {
            let old = frame
                .builds
                .iter()
                .find(|b| (b.who, b.o) == (1, 2025))
                .unwrap();
            pin_eq!(
                old.build_masks.unwrap() & 0x100,
                0x100,
                "old member was flagged"
            );
        }
    }
    // Complete records are compared above; hold the specific value repair
    // at the original divergence, independently of the moving tail count.
    for block in [3395, 3396] {
        let rows = w
            .standing
            .get(&block)
            .expect("the move's block was compared");
        for o in [2028, 2035, 2042, 2045] {
            for field in ["build:city", "build:city_down", "build:regen_roads"] {
                pin!(
                    !rows.contains_key(&(1, o, field.to_string())),
                    "block {block}, 1/{o}, {field}: {:?}",
                    rows.get(&(1, o, field.to_string()))
                );
            }
        }
    }

    let first = w
        .firsts
        .values()
        .map(|(f, _)| *f)
        .filter(|f| *f > 3389)
        .min();
    // Item 4508: Some(3411) -> Some(3468), a computer's bomber searches round itself (`find_new_bomber_target`).
    pin_eq!(
        first,
        // Item 4435: Some(3391) -> Some(3411), a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
        Some(3468),
        "the first parting past the standing block"
    );
}

/// run717, item 1625: blocks 3104..3141 with `GUYS=4` and `AMMO=5` — the
/// Advanced Battleship `1/49`'s cruise missiles at Napata.
pub(crate) const RUN717: &str = "gamelog-run717-eastindies-persian-alltech-ammo-3104-3141.txt";

/// **A missile flies its spline's point count** (item 1625, `docs/AI.md`
/// §174): run717's six rounds from `1/49` at Napata (`0/2000`) leave on
/// 3124, 3125, 3126, 3127 and 3128 twice — this crate's release frames —
/// and every one prints `traj` 2 and `total_time` 13, which
/// `sim::combat::missile_flight_time` gives each from its own launch,
/// landing and angle at `1/49`'s speed, 300; the straight line gives 19.
#[test]
fn run717_s_missiles_fly_their_spline_s_count() {
    let Some(path) = dump(RUN717) else {
        eprintln!("skipping: no run717 (set RON_GAMELOG_DIR)");
        return;
    };
    let _pins = Pins::hold();
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let mut launched = Vec::new();
    for f in 3104..=3141 {
        let Some(at) = ix.frames().iter().position(|x| x.number == f) else {
            continue;
        };
        let body = ix.read_frame(at).unwrap();
        for (a, _) in crate::diff::ammo::blocks(&body) {
            if (a.who, a.o) != (1, 49) {
                continue;
            }
            pin_eq!((a.whom, a.ox), (0, 2000), "a round on Napata");
            pin_eq!((a.traj, a.total_time), (2, 13), "a spline of thirteen");
            if a.cur_time == 1 {
                launched.push(f - 1);
                let at = |x: i64, y: i64| sim::world::Pos::new(x as i32, y as i32);
                let lead = Some(sim::combat::Lead {
                    angle: sim::movement::Angle(a.angle as i32),
                    pitch: sim::num::single::Single::ZERO,
                    r: 1500,
                });
                pin_eq!(
                    sim::combat::missile_flight_time(
                        at(a.sx, a.sy),
                        a.sz as i32,
                        at(a.ex, a.ey),
                        a.ez as i32,
                        lead,
                        300
                    ),
                    13,
                    "this crate's count"
                );
            }
        }
    }
    pin_eq!(
        launched,
        [3124, 3125, 3126, 3127, 3128, 3128],
        "the six release frames, this crate's too"
    );
}

/// run1066, item 3446: the coverage pair's lobby with an Aircraft Carrier
/// staged by console and `@` lines from 600 (`docs/GOLDEN.md` §147). No
/// walk holds it — the staging adds units no harness replays.
pub(crate) const RUN1066: &str =
    "gamelog-run1066-eastindies-persian-alltech-carrier-window-594-1300-cover1.txt";

/// **A unit's own queue, ours against theirs** (item 3960, `docs/AI.md`
/// §404; item 3981, §413): run1066 walked from the coverage pair's start
/// with its staging ([`carrier_script`]), and on every dumped block of
/// 600..830 each unit's `num_queued` and `queue_time` read on both sides.
/// The dump's carrier `0/14` holds a queue on 203 blocks — 1/100 on 614,
/// 2 on 616..621, the cancel's 1/900 on 622 and 1/20300 on 816 — and the
/// plane is out of the clock on 817.
///
/// Item 3960 pinned **203** parted records against this crate's 0, the
/// crate holding no unit queue. Item 3981 ported the three writers
/// (`sim::air::carrier_queue`) and taught the harness `@unqueueunit`: **203 →
/// 0**, every record agreeing (on 614 both 1/100, on 816 both 1/20300, on
/// 817 both 0/0 with the plane `0/15` aboard).
#[test]
fn run1066_s_carrier_queue_parts_against_the_crate_s_zero() {
    let _pins = Pins::hold();
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let (Some(start), Some(path)) = (dump(COVERAGE.start), dump(RUN1066)) else {
        return;
    };
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = crate::diff::testkit::with_named_sibling_initials(&[COVERAGE.start], |refs| {
        let mut source = crate::capture::indexed::IndexedCapture::open(&start).unwrap();
        let text = source.read_replay_setup().unwrap();
        let log = Log::parse(&text);
        let mut init = log.replay_initial().unwrap();
        borrow_from_siblings(&mut init, refs);
        if let Some(t) = trace(COVERAGE.long.1) {
            borrow_pasture(&mut init, &t);
        }
        crate::diff::setup::with_staged_script(carrier_script(), || {
            build_sim(&loaded, &init, Tuning::RON)
        })
    });
    // (block, who, o, theirs, ours) of every unit whose queue the dump
    // prints non-zero or this crate holds non-zero, and of every one that
    // parts.
    let (mut held, mut parted) = (Vec::new(), Vec::new());
    while built.sim.frame < 830 {
        built.tick();
        let n = built.sim.frame;
        if n < 600 {
            continue;
        }
        let Some(at) = ix.frames().iter().position(|f| f.number == n) else {
            continue;
        };
        let frame = ix.frame_state(at).unwrap();
        for u in &frame.units {
            let theirs = (u.num_queued.unwrap(), u.queue_time.unwrap());
            let ours = built
                .sim
                .unit_by_o(u.who as sim::Player, u.o as i16)
                .map_or((0, 0), |i| {
                    let x = &built.sim.units[i];
                    (i64::from(x.num_queued), i64::from(x.queue_time))
                });
            if theirs != (0, 0) {
                held.push((n, u.who, u.o, theirs));
            }
            if theirs != ours {
                parted.push((n, u.who, u.o, theirs, ours));
            }
        }
    }
    assert_eq!(
        held.first(),
        Some(&(614, 0, 14, (1, 100))),
        "theirs: the queue opens on 614"
    );
    assert_eq!(held.len(), 203, "theirs: 614..816, one record a block");
    assert!(
        held.iter().all(|r| (r.1, r.2) == (0, 14)),
        "theirs: only the carrier"
    );
    assert_eq!(
        held.iter().find(|r| r.0 == 622),
        Some(&(622, 0, 14, (1, 900)))
    );
    assert_eq!(held.last(), Some(&(816, 0, 14, (1, 20300))));
    eprintln!("run1066 queue parted: {:?}", parted.first());
    // 203 before item 3981, the crate's side 0 on every record.
    pin_eq!(parted.len(), 0, "the queue's parted records");
}

/// run1066's staging, `tools/gamelog/coverage/carrier3446.cmd`, read from
/// the tree (item 3981).
pub(crate) fn carrier_script() -> crate::golden::Script {
    let path = format!(
        "{}/../../tools/gamelog/coverage/carrier3446.cmd",
        env!("CARGO_MANIFEST_DIR")
    );
    crate::golden::Script::read(std::path::Path::new(&path))
        .unwrap_or_else(|e| panic!("tools/gamelog/coverage/carrier3446.cmd: {e}"))
}

/// **run1066's staging, walked** (item 3981): the coverage pair's start
/// stood up with the carrier's script staged by the harness's own tick, to
/// `RON_CARRIER_STAGE` (default 830). Prints what each line did and the
/// carrier's queue on each frame it moves.
#[test]
fn carrier_staging_walk() {
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let Some(path) = dump(COVERAGE.start) else {
        return;
    };
    let to: i64 = std::env::var("RON_CARRIER_STAGE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(830);
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = crate::diff::testkit::with_named_sibling_initials(&[COVERAGE.start], |refs| {
        let mut source = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
        let text = source.read_replay_setup().unwrap();
        let log = Log::parse(&text);
        let mut init = log.replay_initial().unwrap();
        borrow_from_siblings(&mut init, refs);
        if let Some(t) = trace(COVERAGE.long.1) {
            borrow_pasture(&mut init, &t);
        }
        crate::diff::setup::with_staged_script(carrier_script(), || {
            build_sim(&loaded, &init, Tuning::RON)
        })
    });
    while built.sim.frame < to {
        built.tick();
    }
    let st = built.staged.as_ref().expect("the script is staged");
    eprintln!(
        "carrier staged to {to}: {} ran, {} unit(s), {} building(s); {} not acted on",
        st.applied.ran,
        st.applied.units,
        st.applied.buildings,
        st.applied.skipped_total()
    );
    for ((word, why), k) in &st.applied.skipped {
        eprintln!("  {k:5} {word}: {why}");
    }
    for line in st.applied.landed.iter().chain(&st.applied.reached) {
        eprintln!("  {line}");
    }
    // Every line runs: the `add`s land (the carrier `0/14` where the
    // dump's stands, (1272, 7224)), and `@unqueueunit` is a staging verb.
    assert_eq!(st.applied.skipped_total(), 0, "the staging refuses nothing");
    // Fourteen of the fifteen by 830: the `@strike` written on 830 acts at
    // the pump of 831 (`Script::apply`'s one frame late).
    assert_eq!(st.applied.ran, 14, "the script's lines through 830");
}

/// **A patrol homed on a Carrier holds its points relative to it** (item 5515,
/// `docs/CLIENT_INPUT.md` §110.6): run1066 walked to 1060, and on every dumped
/// block from 1021 on which both sides hold a patrol on the plane `0/15`, its
/// one point and its home. Past the window's end the random stream has parted
/// (`0/5` from 850, the Dock Carrier's seven planes from 828), so the frame the
/// patrol is laid on is not compared, only what it holds.
#[test]
fn run1066_s_plane_patrols_a_point_relative_to_its_carrier() {
    let _pins = Pins::hold();
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let (Some(start), Some(path)) = (dump(COVERAGE.start), dump(RUN1066)) else {
        return;
    };
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = crate::diff::testkit::with_named_sibling_initials(&[COVERAGE.start], |refs| {
        let mut source = crate::capture::indexed::IndexedCapture::open(&start).unwrap();
        let text = source.read_replay_setup().unwrap();
        let log = Log::parse(&text);
        let mut init = log.replay_initial().unwrap();
        borrow_from_siblings(&mut init, refs);
        if let Some(t) = trace(COVERAGE.long.1) {
            borrow_pasture(&mut init, &t);
        }
        crate::diff::setup::with_staged_script(carrier_script(), || {
            build_sim(&loaded, &init, Tuning::RON)
        })
    });
    let mut both = 0;
    while built.sim.frame < 1060 {
        built.tick();
        let n = built.sim.frame;
        let Some(at) = ix.frames().iter().position(|f| f.number == n) else {
            continue;
        };
        if n < 1021 {
            continue;
        }
        let frame = ix.frame_state(at).unwrap();
        let plane = frame.units.iter().find(|u| (u.who, u.o) == (0, 15));
        let theirs = plane
            .expect("the dump's 0/15")
            .orders
            .iter()
            .find(|o| o.index == i64::from(sim::orders::index::AIR_PATROL));
        let u = built.sim.unit_by_o(0, 15).expect("ours");
        let ours = built.sim.units[u]
            .orders
            .iter()
            .find_map(|o| match o.body.clone() {
                sim::orders::Body::AirPatrol(p) => Some(p),
                _ => None,
            });
        if let (Some(t), Some(p)) = (theirs, ours) {
            both += 1;
            let home = p.home.map(|h| built.sim.object_ids(h));
            assert_eq!(home, t.air_whose.zip(t.air_oxx), "the home on {n}");
            let live: Vec<(i64, i64)> = p
                .live()
                .iter()
                .map(|q| (i64::from(q.x), i64::from(q.y)))
                .collect();
            assert_eq!(t.patrol_x.len(), t.patrol_y.len());
            let dumped: Vec<(i64, i64)> = t
                .patrol_x
                .iter()
                .copied()
                .zip(t.patrol_y.iter().copied())
                .collect();
            assert_eq!(live, dumped, "the points on {n}");
            assert_eq!(live, [(2568, 1224)], "(3840, 8448) less (1272, 7224)");
        }
    }
    eprintln!("run1066: a patrol on both sides on {both} blocks");
    pin_eq!(both, 24, "the blocks that hold a patrol on both sides");
}

/// run1066's window, 594..885 (830 to item 5515): the six blocks before the staging's first
/// line (600) and the plane's launch order on 830 (item 3981).
pub(crate) const WIDENING_CARRIER_1066: (i64, i64) = (594, 885);

/// run1066 walked from run651's start with `carrier3446.cmd` staged by the
/// harness's own tick (item 3981): the carrier's two presses, the cancel
/// and the plane's clock, every dumped record compared both directions.
pub(crate) fn carrier_1066_window() -> Option<harness::tests::Widened> {
    crate::diff::setup::with_staged_script(carrier_script(), || {
        harness::tests::widen_on_siblings(
            &[COVERAGE.start],
            true,
            COVERAGE.long,
            "run1066",
            &[(RUN1066, WIDENING_CARRIER_1066.0)],
            WIDENING_CARRIER_1066,
            1,
            &[614, 622, 817],
            true,
        )
    })
}

/// run1066's rows whose first block is past 820, by key and block (item 5528).
/// 828 is the Dock Carrier `0/16`'s seven planes, on one side alone,
/// with their leader's three counts; 829 its `launch_frames`; 850 the unit
/// `0/5`'s walk; 831 the score behind them; 882 the plane `0/15`'s one row.
const LATE_1066: [&str; 33] = [
    "0/-1 leader:active 828",
    "0/-1 leader:control 828",
    "0/-1 leader:num_units[259] 828",
    "0/-1 leader:score 831",
    "0/15 order:air.cruising_alt 882",
    "0/16 launch_frames 829",
    "0/17 unlinked 828",
    "0/18 unlinked 828",
    "0/19 unlinked 828",
    "0/20 unlinked 828",
    "0/21 unlinked 828",
    "0/22 unlinked 828",
    "0/23 unlinked 828",
    "0/5 dest_angle 850",
    "0/5 g.angle[0] 851",
    "0/5 g.x[0] 851",
    "0/5 g.y[0] 851",
    "0/5 heading 851",
    "0/5 mirror 851",
    "0/5 order:flags 852",
    "0/5 order:kind 851",
    "0/5 order:length 851",
    "0/5 order:move.angle 850",
    "0/5 order:move.dest 852",
    "0/5 order:move.off_x 850",
    "0/5 order:move.off_y 850",
    "0/5 order:move.x 850",
    "0/5 order:move.y 850",
    "0/5 orders.len 851",
    "0/5 orders_x 850",
    "0/5 orders_y 850",
    "0/5 path:length 851",
    "0/5 pos 851",
];

/// **run1066's window, widened whole with its staging** (item 3981): the
/// carrier `0/14`'s queue against the port (`sim::air::carrier_queue`).
/// 101 → 72 by item 3995 (`docs/GOLDEN.md` §188, parked 3981b): the barges'
/// `think_carry` arms — `1/19`'s no-army walk to (34968, 36504) on 771
/// (fifteen rows, a bird `8/1`'s position on 811 among them) and `1/20`'s
/// idle walk to (43416, 40584) on 794 (fourteen).
#[test]
fn run1066_s_carrier_window_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = carrier_1066_window() else {
        return;
    };
    let queue: Vec<_> = w
        .firsts
        .iter()
        .filter(|((_, _, f), _)| f == "num_queued" || f == "queue_time")
        .map(|(k, v)| format!("{k:?} {v:?}"))
        .collect();
    eprintln!("run1066 queue rows: {queue:#?}");
    pin_eq!(w.blocks, 292, "every captured block");
    pin_eq!(queue.len(), 0, "the carrier's queue parts nowhere");
    // Item 4435: 72 -> 70, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    // Item 4907: 70 -> 69, the `resource` cheat raises no economy flag: who 0's
    // `gather_stamp` on 601 ours 600 -> 496, theirs 496.
    // Item 5515, the first act: 69 -> 111 with the end carried from 830 to 885. Block 832, `0/15`'s
    // orders: ours none, theirs `STRAFE` on `1/2025` homed on `0/14`.
    // Steps 1 and 2: 111 -> 110, the strafe laid on 832 with its home, `0/14`.
    // Step 3: 110 -> 92, the deck's launch. `0/15` out on 861 at (1528, 7382), `z` 135, its strike on
    // 883 (`1/2025` at 327), and `0/14`'s `launching`, `launch_frames` and `trench_angle` on every block.
    pin_eq!(w.firsts.len(), 92, "initial run1066 baseline");
    // Item 5528: the count alone lets one row part while another is mended, so the rows past 820 stand
    // by key, and the carrier and its plane by what they may not part on.
    let on = |who: i64, o: i64| -> Vec<&str> {
        w.firsts
            .keys()
            .filter(|(a, b, _)| (*a, *b) == (who, o))
            .map(|(_, _, f)| f.as_str())
            .collect()
    };
    assert_eq!(on(0, 14), [""; 0], "the carrier parts on nothing");
    assert_eq!(
        on(0, 15),
        ["order:air.cruising_alt"],
        "its plane on one field"
    );
    let mut late: Vec<String> = w
        .firsts
        .iter()
        .filter(|(_, v)| v.0 > 820)
        .map(|((a, b, f), v)| format!("{a}/{b} {f} {}", v.0))
        .collect();
    late.sort();
    assert_eq!(
        late, LATE_1066,
        "the rows from 821 on, by key and first block"
    );
}

/// run1075, item 3455: the coverage pair's lobby with eleven human
/// Battleships staged by console on the navy's path from 2050, at
/// `cover=1`, blocks 2034..2820 (RUNS run1075). The one dump on disk whose
/// garrison counts are not all 0: who=1's `peasants_garr` is 1 from 2095,
/// when the citizen `1/73` goes into `1/2020` on the `GARRISONORDER` it
/// took on 2073 (parked 3964a; item 3984, `docs/AI.md` §416).
pub(crate) const RUN1075: &str =
    "gamelog-run1075-eastindies-persian-alltech-navy-battleships-window-2034-2820-cover1.txt";

/// run1075's staging, `tools/gamelog/coverage/disband3455-navy.cmd`, read
/// from the tree (item 3984).
pub(crate) fn navy_script() -> crate::golden::Script {
    let path = format!(
        "{}/../../tools/gamelog/coverage/disband3455-navy.cmd",
        env!("CARGO_MANIFEST_DIR")
    );
    crate::golden::Script::read(std::path::Path::new(&path))
        .unwrap_or_else(|e| panic!("tools/gamelog/coverage/disband3455-navy.cmd: {e}"))
}

/// The four garrison counts (`LeaderData +0xa28..+0xa34`, item 3964).
const GARRISON_KEYS: [&str; 4] = [
    "peasants_garr",
    "stable_garr",
    "scout_garr",
    "barracks_garr",
];

/// **The four garrison counts, ours against theirs, on every block**
/// (item 3984, `docs/AI.md` §416): run1075 walked from the coverage pair's
/// start with its staging ([`navy_script`]), and on every dumped block
/// of 2034..2820 each leader's four counts read on both sides. A record
/// is one leader's one count on one block; `held` the dump's non-zero
/// ones, `parted` those that differ.
#[test]
fn run1075_s_garrison_counts_part_by_the_record() {
    let _pins = Pins::hold();
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let (Some(start), Some(path)) = (dump(COVERAGE.start), dump(RUN1075)) else {
        return;
    };
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = crate::diff::testkit::with_named_sibling_initials(&[COVERAGE.start], |refs| {
        let mut source = crate::capture::indexed::IndexedCapture::open(&start).unwrap();
        let text = source.read_replay_setup().unwrap();
        let log = Log::parse(&text);
        let mut init = log.replay_initial().unwrap();
        borrow_from_siblings(&mut init, refs);
        if let Some(t) = trace(COVERAGE.long.1) {
            borrow_pasture(&mut init, &t);
        }
        crate::diff::setup::with_staged_script(navy_script(), || {
            build_sim(&loaded, &init, Tuning::RON)
        })
    });
    // (block, who, key, theirs, ours).
    let (mut held, mut parted) = (Vec::new(), Vec::new());
    while built.sim.frame < 2820 {
        built.tick();
        let n = built.sim.frame;
        if n < 2034 {
            continue;
        }
        let Some(at) = ix.frames().iter().position(|f| f.number == n) else {
            continue;
        };
        let raw = ix.read_frame(at).unwrap();
        let log = Log::parse(&raw);
        for who in 0..2usize {
            let Some(block) = log.leader_block(n, who as i64) else {
                continue;
            };
            let theirs = crate::diff::leader::theirs(&block);
            let c = &built.sim.ai.ai[who].census;
            let ours = [
                c.peasants_garr,
                c.stable_garr,
                c.scout_garr,
                c.barracks_garr,
            ];
            for (key, mine) in GARRISON_KEYS.iter().zip(ours) {
                let Some(&t) = theirs.get(*key) else {
                    continue;
                };
                if t != 0 {
                    held.push((n, who, *key, t, i64::from(mine)));
                }
                if t != i64::from(mine) {
                    parted.push((n, who, *key, t, i64::from(mine)));
                }
            }
        }
    }
    assert_eq!(
        held.first().map(|r| (r.0, r.1, r.2, r.3)),
        Some((2095, 1, "peasants_garr", 1)),
        "theirs: the first citizen goes in on 2095"
    );
    assert!(
        held.iter().all(|r| (r.1, r.2) == (1, "peasants_garr")),
        "theirs: only who=1's citizens"
    );
    assert_eq!(held.last().map(|r| (r.0, r.3)), Some((2820, 5)));
    eprintln!(
        "run1075 garrison: held {}, parted {}, first {:?}, last {:?}",
        held.len(),
        parted.len(),
        parted.first(),
        parted.last()
    );
    pin_eq!(
        held.len(),
        726,
        "theirs: the non-zero records, one a block 2095..2820"
    );
    // 726 on the first walk, ours 0 on every record: this crate's
    // `take_damage` rang no bell for a Citizen struck. With the peasant arm
    // (`Sim::peasant_alarm`, item 3984) the counts agree 2095..2187 — 1/73
    // into `1/2020` on 2095, 1/37 and 1/3 into `1/2000` — and part on 2188,
    // where theirs' 1/5 goes in behind 1/3 and ours' is still walking:
    // its collision stagger drew 5 on 2089 against theirs' 2, a stream
    // already apart (parked 3984a). By 2820 theirs holds 5, ours 13.
    // Item 4159's third residue: 432 -> 0, the staged Battleships' turrets born at rest; the window's first gameplay parting 2060 -> 2123 (parked 4159r3a).
    pin_eq!(parted.len(), 0, "the garrison counts' parted records");
}

/// run1075's window, 2034..2820: the capture whole — the citizens' orders
/// part on 2073, before the first goes in (2095), and the staging's first
/// line is 2050 (item 3984).
pub(crate) const WIDENING_GARRISON_1075: (i64, i64) = (2034, 2820);

/// run1075 walked from run651's start with `disband3455-navy.cmd` staged
/// by the harness's own tick (item 3984): the Battleships, the navy's
/// growth and who=1's citizens garrisoned, every dumped record compared
/// both directions.
pub(crate) fn garrison_1075_window() -> Option<harness::tests::Widened> {
    crate::diff::setup::with_staged_script(navy_script(), || {
        harness::tests::widen_on_siblings(
            &[COVERAGE.start],
            true,
            COVERAGE.long,
            "run1075",
            &[(RUN1075, WIDENING_GARRISON_1075.0)],
            WIDENING_GARRISON_1075,
            1,
            &[2073, 2095, 2820],
            true,
        )
    })
}

/// **run1075's window, widened whole with its staging** (item 3984): the
/// four garrison counts against `Sim::track_garrison`.
#[test]
fn run1075_s_garrison_window_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = garrison_1075_window() else {
        return;
    };
    let garr: Vec<_> = w
        .firsts
        .iter()
        .filter(|((_, _, f), _)| GARRISON_KEYS.iter().any(|k| f.ends_with(k)))
        .map(|(k, v)| format!("{k:?} {v:?}"))
        .collect();
    eprintln!("run1075 garrison rows: {garr:#?}");
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    pin_eq!(w.blocks, 787, "every captured block");
    // who=1's `peasants_garr`, first on 2188: ours 3 theirs 4 (above).
    // Item 4159's third residue: 1 -> 0, the staged Battleships' turrets born at rest; the window's first gameplay parting 2060 -> 2123 (parked 4159r3a).
    pin_eq!(garr.len(), 0, "the garrison counts' rows");
    // **9062** first partings (9217 before the peasant arm: the four
    // repairers of `1/2033` on 2073, spilled on by the Battleship `0/23`'s
    // hit, where theirs' first rang the bell and the other three left on
    // their `GARRISONORDER`s). The standing families from 2034 (groups,
    // pools, corpses); the staged Battleships strike who=1's ships in ours
    // alone from 2060 (`1/59`, 10 against 0), the window's first gameplay
    // parting; and the collision staggers from 2076 (`1/62`'s `pause` 9
    // against 2), a draw stream already apart. Parked 3984a.
    // **9071** on the tree merged with item 3987's garrison heal: nine
    // `healing` rows arrive — the garrisoned Citizen `1/37` inside
    // `1/2000` on 2169, ours 0 against theirs' 5, and eight units 1
    // against 0 from 2389 (parked 3984b).
    // **9070** with item 3993: `1/37`'s `healing` row leaves (the
    // garrison heal now reads `has_damage` and gives one point down the
    // chain, as theirs), and the reload compared on or off the map moves
    // `1/108`'s `recharging` first from 2408 (ours 0, theirs 13) to 2389
    // (ours 0, theirs 32). Every other first is the base's, row for row.
    // Item 4167: 9070 -> 9073, +3 firsts, who=1: `air_queued` 2583 ours 10 theirs 13 and `factory_queued` 2583 ours 1 theirs 8, beside `num_queued[261]` 0/3 and `[223]` 0/7; `supply_mark` 2805 ours 4 theirs 3, beside `num_units[13]` 4/3 (the bins and the mark follow the arrays' own partings).
    // Item 4176: 9073 -> 9081, +8 firsts: the victim stamp rows on 2060, 2063, 2079 and 2552 (who=1's `attack_stamp[0]` ours 2059 theirs 0 beside `1/59`'s damage 10 against 0), and `units_killed`/`units_lost` on 2247 (ours 15 theirs 16) and 2386 (ours 2 theirs 1), beside the units' own hits.
    // Item 4177: 9081 -> 9105, +24 firsts, the combat rates' own: who=0 `hits_current_frame` 2060 ours 1 theirs 0; who=1 `damage_current_frame` 2060 ours 1 theirs 0; who=0 `damage_current_frame` 2079 ours 1 theirs 0; who=1 `hits_current_frame` 2079 ours 1 theirs 0 (docs/LEADERS.md §3.5).
    // Item 4159's third residue: 9109 -> 7746, the staged Battleships' turrets born at rest; the window's first gameplay parting 2060 -> 2123 (parked 4159r3a).
    // Item 4159's fourth residue: 7746 -> 7792, the launch rows of pieces 1814, 1837, 1851 and 81; the block-2124 row leaves (`0/17` `damage` ours 6 frac 4 against 7 frac 9, who 0 `damage_current_frame` 16 against 17), the first blow apart is 2354 (`0/18` `hits_left` ours 174 theirs 173) and the first gameplay parting 2346 (`1/70`'s `dest_angle`); the later fight parts more keys.
    // Item 4159's sixth residue: 7792 -> 3947, the muster chase land-only (`Army::find_muster_spot`'s two `find_unit`s carry `FILTER_DOMAIN, 0`). On the 2300 tick army 0 found who=0's staged ship `0/20` beside a damaged building of who=1's capital in ours alone and took `hurry` 1, muster (51, 59) against theirs' 0 and (45, 47) (the `ARMY` record on 2552); the hurry gate then kept `1/70` from looking on 2345. Now `1/70` takes `0/18` on 2346 as theirs (`dest_angle` 1522728960, `orders_x/y` (41931, 38098), the `ATTACKORDER` `defensive 1` with `def` (41928, 38088)); the first gameplay parting is 2554 (`1/84`'s and `1/111`'s orders), the combat leaves' first 2588 (who 0 `hits_current_frame` ours 36 theirs 35).
    // Item 4159's eighth residue: 3947 -> 227, `do_move` re-pushes the goal after a failed planner unless it is on top (run1608's packet, `1/84` on 2553); the 2554 parting leaves whole (`1/84` and `1/111` hold their `ATTACK_TO`s, `1/84` at (43176, 44328), path empty, as theirs), and no leader row parts in the window; the next gameplay rows 2554 `1/2033` `construct_hits` (ours 10323 theirs 10359) and 2594 `1/135` `hits_left` (130 / 127).
    // Item 4422: 227 -> 226, `group:64.form` on 2040 (ours 0, theirs −1) agrees: `action_swarm_around`'s `form = −1`.
    // Item 4435: 220 -> 201, a transport's birth `form` 0, `Unit::init`'s (`transport_boat`).
    // Item 4440: 220 -> 198 on its own base, the bell's one-building group
    // pushed on who=1's pool on 2073 (`take_damage`'s `push_group(who, ·,
    // 1)`): `1/83` is seated in group 75 on 2091 (ours 71 -> 75, theirs
    // 75), and groups 71 and 75 no longer trade records on 2296 (`stamp`
    // ours 2090 -> 2294 on 71, theirs 2294); 23 rows leave, one arrives
    // (2552 `group:71.form` ours 0 theirs 9). Merged with 4435: 179.
    // Item 4478: 171 -> 163, the nuke's ring strikes its units in
    // `Objects::find_units`' order (`Sim::nuke_find_units`); eight firsts leave.
    // Item 4556: 163 -> 162, `Wall::inc_time`'s site refresh runs in the
    // leader walk, ahead of the ammo list (`docs/CITIES.md` §3.4): the row
    // 2554 `1/2033` `construct_hits` (ours 10323, theirs 10359) leaves.
    // Item 4633: 162 -> 160, `Unit::same_damage` walks the receiving squad
    // from its tail (`docs/TRANSPORT.md` §6.4): on 2594 who=1's `1/135`
    // `hits_left` (ours 130, theirs 127) and `damage` (ours 0, theirs 3)
    // leave, both agreeing.
    pin_eq!(w.firsts.len(), 160, "initial run1075 baseline");
}

/// `Ammo::init+0xcd9` (`0x67c8c9`): the first of a round's two landing
/// scatter draws, one a launched round (`docs/COMBAT.md` §50).
const AMMO_SCATTER_X: u32 = 0x0067_c8c9;

/// A guy at rest: `(type, turret_angles, des_turret_angles)`.
type Rest = (i32, [i32; 4], [i32; 4]);

/// One guy of a packet's guys line at rest: `(type, turret_angles,
/// des_turret_angles)` for every `GuyData::walk_data` range whose
/// `des_node_flags` is 0 (no `set_all_pivots` has aimed it). `None` on a
/// machine without the packet (item 4188's streams, outside git).
fn packet_rests(run: &str) -> Option<Vec<Rest>> {
    let dir = std::env::var("RON_PACKETS_DIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{home}/ron-data/lab-experiments/2026-11-12-item-4188")
    });
    let text = std::fs::read_to_string(format!("{dir}/{run}/stream.tsv")).ok()?;
    let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        // The range opens at `+0x8` (`type`) and runs 155 bytes.
        if f.len() < 8 || f[0] != "guys" || f[2] != "GuyData::walk_data" || f[6] != "155" {
            continue;
        }
        let b: Vec<u8> = (0..f[7].len() / 2)
            .map(|i| u8::from_str_radix(&f[7][2 * i..2 * i + 2], 16).unwrap())
            .collect();
        let dnf = i16::from_le_bytes([b[0x98 - 8], b[0x99 - 8]]);
        if dnf != 0 {
            continue;
        }
        let four = |at: usize| std::array::from_fn(|k| word(&b, at + 4 * k));
        out.push((word(&b, 0), four(0x20 - 8), four(0x30 - 8)));
    }
    Some(out)
}

/// **run1075's staged Battleships release on the original's frames**
/// (item 4159's third residue, parked 4159r2a): the rounds launched on
/// each frame of 2042..2066, ours (the projectile pool's new entries)
/// against the original's `Ammo::init+0xcd9` draws in
/// `rontrace-run1075.log`. The eleven Battleships staged on 2050..2053
/// loose 1, 1, 0, 3 rounds on 2058..2061 and 3, 2, 3, 3 on 2063..2066:
/// the bow turret (node 6, the wrapped `50..-50`) is born at its rest,
/// half a turn round, and turns 15° a frame to the bearing, so the
/// frame-7 release finds it aimed on fewer ships than a turret born at
/// zero (`Guy::init_real@005db6b0:148`, `reset_pivots(this, 1)`). This
/// crate's turret was born at zero and loosed 3, 2, 3, 3 and 3, 2, 3, 3.
///
/// The rest itself is the original's: run1165's packet reads its
/// Battleship (type 349) at `[0, 0, 0x8000_0000, 0]` both ways before
/// a shot, and the staged ships are born with the same four words.
#[test]
fn run1075_s_staged_battleships_release_on_the_original_s_frames() {
    let _pins = Pins::hold();
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let (Some(start), Some(tr)) = (dump(COVERAGE.start), trace("rontrace-run1075.log")) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = crate::diff::testkit::with_named_sibling_initials(&[COVERAGE.start], |refs| {
        let mut source = crate::capture::indexed::IndexedCapture::open(&start).unwrap();
        let text = source.read_replay_setup().unwrap();
        let log = Log::parse(&text);
        let mut init = log.replay_initial().unwrap();
        borrow_from_siblings(&mut init, refs);
        if let Some(t) = trace(COVERAGE.long.1) {
            borrow_pasture(&mut init, &t);
        }
        crate::diff::setup::with_staged_script(navy_script(), || {
            build_sim(&loaded, &init, Tuning::RON)
        })
    });
    let (lo, hi) = (2042i64, 2066i64);
    let mut ours: std::collections::BTreeMap<i64, usize> = (lo..=hi).map(|f| (f, 0)).collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut born: Vec<[i32; 4]> = Vec::new();
    let mut staged = std::collections::BTreeSet::new();
    while built.sim.frame <= hi {
        built.tick();
        let n = built.sim.frame;
        for (u, unit) in built.sim.units.iter().enumerate() {
            let battleship = unit
                .ty
                .is_some_and(|t| built.sim.tables.unit_types[t].type_index == 349);
            if (2050..=2054).contains(&n) && unit.owner == 0 && battleship && staged.insert(u) {
                born.push(unit.guys[0].turret.angles);
            }
        }
        for p in &built.sim.combat.projectiles {
            // A round reads `cur_time` 1 at the end of the frame after the
            // one that launched it, so its launch is `n − cur_time`.
            let launched = n - i64::from(p.cur_time);
            if seen.insert((p.slot, launched))
                && let Some(c) = ours.get_mut(&launched)
            {
                *c += 1;
            }
        }
    }
    let theirs: std::collections::BTreeMap<i64, usize> = (lo..=hi)
        .map(|f| {
            let n = tr
                .frame_draws(f)
                .iter()
                .filter(|d| d.sync() && d.site == AMMO_SCATTER_X)
                .count();
            (f, n)
        })
        .collect();
    let launches = |m: &std::collections::BTreeMap<i64, usize>| -> Vec<usize> {
        (2058..=2066).map(|f| m[&f]).collect()
    };
    assert_eq!(
        launches(&theirs),
        [1, 1, 0, 3, 0, 3, 2, 3, 3],
        "the original's launches"
    );
    assert_eq!(staged.len(), 11, "the eleven staged Battleships");
    assert_eq!(ours, theirs, "rounds launched a frame, 2042..2066");
    let rest = [0, 0, i32::MIN, 0];
    assert!(born.iter().all(|t| *t == rest), "born at rest: {born:?}");
    if let Some(guys) = packet_rests("run1165") {
        let ships: Vec<_> = guys.iter().filter(|g| g.0 == 349).collect();
        assert!(!ships.is_empty(), "run1165's Battleship");
        assert!(
            ships.iter().all(|g| g.1 == rest && g.2 == rest),
            "run1165's Battleship at rest: {ships:?}"
        );
    }
}
