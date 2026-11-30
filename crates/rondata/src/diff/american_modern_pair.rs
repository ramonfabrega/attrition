//! **The Americans at a held Modern age, Great Sahara** (DECISIONS 90,
//! item 3509): the land map's held-age pair. The Aztec pair's lobby
//! (Great Sahara, `MAP_STYLE 7`, human Nubians (4), Difficulty 3, seed
//! 12345, `STARTING_RESOURCES 7`) with the nation varied to the
//! **Americans (20)** and the age held at Modern: `STARTING_TECHNOLOGY 6`,
//! `ENDING_TECHNOLOGY 6`. Captures: run1150 (a `DUMP_ALL` start) and
//! run1151 (the draw stream to the game's end, `cover=0`,
//! `end:UNITS=3,GUYS=2` on a stride of 100, walked from the start's
//! initial state). The first try is in `docs/AI.md` §302.

use super::coverage_pair::Pair;
use super::testkit::*;
use super::*;
use crate::testenv::{dump, install};

pub(crate) const AMERICAN_MODERN: Pair = Pair {
    name: "GreatSaharaAmericanModern",
    map_style: 7,
    ai_tribe: 20,
    difficulty: 3,
    starting_technology: 6,
    ending_technology: 6,
    starting_resources: 7,
    start: "gamelog-run1150-greatsahara-american-modern-start.txt",
    long: (
        "gamelog-run1151-greatsahara-american-modern-trace.txt",
        "rontrace-run1151.log",
    ),
    // The game ended itself on 4548 (closing block 4549).
    length: 4548,
    // Item 3509, first try: frame 1995 by the count and the sequence, ours
    // 6 draws against 7, index 1 — ours `Guy::set_anim+0x97a <
    // Unit::do_idle+0x7d`, theirs `Guy::init_real+0x52`: theirs makes a
    // birth's draw ours does not (`docs/AI.md` section 302): the Airbase
    // `1/2022`'s free Bomber `1/45`, which ours' `MODERN_AGE` gate refused.
    // Item 3509: 1995 -> 4488, the gate asks the tree's Modern Age rather
    // than the original's `0x225` (the Information Age in the tree's ids):
    // ours 44 draws against 43, index 29 — ours `Guy::set_anim+0x97a <
    // Unit::move_step+0x823`, theirs `Guy::set_anim+0x97a <
    // Unit::do_idle+0x7d`.
    // Item 3517: 4488 -> whole. The state parted on block 4479 (run1163):
    // army 1/0's charge re-issued its guard on `1/99` from the list as it
    // stood before the move's `Group::sort`, so every escort's
    // `GUARDORDER` `dx`/`dy` took a stale slot (`1/19` ours (0, 1020),
    // theirs (-2160, 720)); `finish_insert` now reads the sorted list.
    count: 4548,
    sequence: 4548,
};

/// The pair's word as the handoff's line carries it: the lower of the two
/// partings.
pub(crate) const AMERICAN_MODERN_PAIR_WORD: i64 =
    if AMERICAN_MODERN.count < AMERICAN_MODERN.sequence {
        AMERICAN_MODERN.count
    } else {
        AMERICAN_MODERN.sequence
    };

/// **The pair's first parting**, walked from its own start.
#[test]
fn american_modern_pair_first_parting() {
    let _pins = Pins::hold();
    let p = &AMERICAN_MODERN;
    let Some(w) = third::walk_from(p.start, p.long) else {
        return;
    };
    eprintln!(
        "AMERICAN_MODERN {}: count {} sequence {} of {}; {}",
        p.name, w.count, w.sequence, w.last, w.row
    );
    pin_eq!(w.difficulty, p.difficulty, "the lobby read back");
    pin_eq!(w.last, p.length, "the game's last frame");
    pin_eq!(w.count, p.count, "the draw count's first parting");
    pin_eq!(w.sequence, p.sequence, "the draw sequence's first parting");
}

/// Both captures say their lobby from their own `GAME INFO` and `PLAYER`
/// blocks — `ENDING_TECHNOLOGY` beside `STARTING_TECHNOLOGY` — and the long
/// is scoreable.
#[test]
fn american_modern_pair_captures_say_their_lobby() {
    let p = &AMERICAN_MODERN;
    for name in [p.long.0, p.start] {
        let Some(path) = dump(name) else {
            continue;
        };
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let init = log.initial().expect("an initial state");
        p.assert_lobby(&init, name);
    }
    let Some(path) = dump(p.long.0) else {
        return;
    };
    let text = crate::capture::read(&path);
    assert_eq!(
        third_pair::incomplete_long(&Log::parse(&text)),
        Vec::<&str>::new(),
        "the American pair's long is not scoreable"
    );
}

/// The pair is a scored lobby (the battery's identity test refuses it) and
/// none of the battery's.
#[test]
fn american_modern_pair_is_no_other_lobby() {
    let p = &AMERICAN_MODERN;
    let triple = (p.map_style, p.ai_tribe, p.difficulty);
    assert!(battery::SCORED_LOBBIES.contains(&triple));
    assert!(
        !battery::BATTERY
            .iter()
            .any(|l| (l.map_style, l.ai_tribe, l.difficulty) == triple)
    );
}

/// **The pair's closing state**: run1151's closing dump, block 4549,
/// walked to and compared whole — a draw stream that agrees to a game's end
/// says nothing of the end itself (item 1099; item 3517).
#[test]
fn run1151_american_modern_pair_closing_state() {
    let _pins = Pins::hold();
    let p = &AMERICAN_MODERN;
    let Some(inst) = install() else {
        return;
    };
    let (Some(path), Some(start), Some(tr)) = (dump(p.long.0), dump(p.start), trace(p.long.1))
    else {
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
    let e = endpoint::walk_to_close_traced(&mut built, &fin, 8, p.long.1);
    eprintln!(
        "American pair closing: frame {} units {} counts {:?} torn {:?} off {:?} unlinked {:?} extra {:?}",
        e.frame,
        e.compared,
        e.counts(),
        e.torn,
        e.off,
        e.unlinked,
        e.extra
    );
    eprintln!(
        "Closing fields: {}",
        harness::compare(&built, &fin, 8).closing_fields()
    );
    pin_eq!(e.frame, 4549, "the closing block");
    // Item 3517, the draw stream whole: 175 units compared, one off — the
    // human's Citizen `0/5` (TypeIndex 50, land) by (19, 16). On block 4532
    // theirs carries a 36-point blow on it (`hits_left` 49 against 85,
    // `damage_frame` 4531) from the Armored Car `1/80` (TypeIndex 218) and
    // the `FLEEORDER` that follows; ours lands
    // neither, and no draw parts. No building or city field-row.
    // Item 3518: one off -> none. `1/80`'s round on 4526 left from the car's
    // own square, 2549 from its landing, and flew 7 frames; run1164's packet
    // holds theirs at t 2/6 from (9412, 31822), the turret's release node
    // (piece 168's rows in `sim::data::pivot`). It lands on 4531 now.
    pin_eq!(e.compared, 175, "units compared");
    pin_eq!(e.counts(), [0, 0, 0, 0, 0, 0, 0], "the closing counts");
}

/// **The American Airbase pays a Bomber in the Modern age** (item 3509):
/// `Build::activate`'s `AIRBASE` arm, `AMERICANS_FREE_BOMBER` behind
/// `has_tech(MODERN_AGE)`, on run1150's own lobby — the AI American, the
/// age held at Modern. The original pays it on 1995 (run1151b's `1/45`,
/// a `BOMBER` inside the Airbase `1/2022`). The tree lays the techs out at
/// `543 + i` where the original's `TypeIndex` is `0x220 + i`, and asking
/// for the original's `0x225` asked for the Information Age, so no Bomber
/// came and the pair parted on 1995.
///
/// Made to fail on purpose first: with `0x225` back as the gate, no unit is
/// trained here.
#[test]
fn american_modern_pair_an_american_airbase_pays_a_bomber_in_the_modern_age() {
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let Some(path) = dump(AMERICAN_MODERN.start) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let text = crate::capture::read(&path);
    let log = Log::parse(&text);
    let init = replay_initial(&log).unwrap();
    let mut built = build_sim(&loaded, &init, sim::Tuning::RON);
    let sim = &mut built.sim;
    let modern = sim.tables.tech_tree.ages[5].expect("a sixth age");
    assert_eq!(sim.tables.tech_tree.types[modern].name, "Modern Age");
    assert_eq!(
        loaded.type_index(modern),
        0x225,
        "MODERN_AGE in the original"
    );
    let airbase = loaded.build_named("Airbase").expect("an Airbase type");
    let bomber = loaded.unit_named("Bomber").expect("a Bomber type");
    let bombers = |s: &sim::Sim, who: sim::Player| {
        s.units
            .iter()
            .filter(|u| u.alive() && u.owner == who && u.ty == Some(bomber))
            .count()
    };
    let before = bombers(sim, 1);
    let b = sim
        .setup()
        .init_build(1, airbase, sim::Pos::new(35040, 15456), false);
    sim.setup().activate(b, false, true);
    assert_eq!(
        bombers(sim, 1),
        before + 1,
        "the American Airbase pays one Bomber"
    );
    // The human is Nubian: the arm is the Americans' alone.
    let h = bombers(sim, 0);
    let b0 = sim
        .setup()
        .init_build(0, airbase, sim::Pos::new(8000, 8000), false);
    sim.setup().activate(b0, false, true);
    assert_eq!(bombers(sim, 0), h, "the human is not American");
}

/// run1151b: the word 1995's window, blocks 1990..2246 at the long's
/// detail — six blocks before the word's block 1996 and 250 after (item
/// 3509).
pub(crate) const RUN1151B: &str =
    "gamelog-run1151b-greatsahara-american-modern-window-1990-2246.txt";

/// The window: block 1990 through 2246; the word 1995's own block is 1996.
pub(crate) const WIDENING_AMERICAN_MODERN_FRAME_1995: (i64, i64) = (1990, 2246);

/// **The word 1995's window**: run1151b walked from run1150's start with
/// the recorder on (item 3509).
pub(crate) fn american_modern_frame_1995_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[AMERICAN_MODERN.start],
        true,
        AMERICAN_MODERN.long,
        "run1151b",
        &[(RUN1151B, WIDENING_AMERICAN_MODERN_FRAME_1995.0)],
        WIDENING_AMERICAN_MODERN_FRAME_1995,
        1,
        &[1996],
        true,
    )
}

#[test]
fn american_modern_pair_run1151b_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = american_modern_frame_1995_window() else {
        return;
    };
    pin_eq!(w.blocks, 256, "every captured block");
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // Item 3509, the first walk: 713 keys, the first not standing on the
    // word's block 1996 — who=1's `num_units[254]` ours 0, theirs 1, and
    // `1/45` (uid 77, a `BOMBER`, inside the Airbase `1/2022`) theirs'
    // alone: the Airbase completes on both sides and theirs pays the
    // American free Bomber. 713 -> 72 with the gate reading the tree's
    // Modern Age: block 1990's standing rows (both leaders' `SITE[i].reg`
    // and `aggression`, every unit's `form`, groups 64 and 66's `held` and
    // pool, `1/14`'s `g.angle[0]`), three `dest_angle` rows (`1/31` on
    // 2092, `1/20` on 2118, `1/40` on 2196), groups 65 and 67 ours alone
    // (2112, 2204), and the make list's `MAKE[2].val` on 2184 (ours 653062,
    // theirs 710507) before the Airbases `1/2022` and `1/2025` queue at
    // ours' dearer price on 2186 (`queue[0].cost[0]` ours 89, theirs 71;
    // `docs/AI.md` section 302).
    // Item 3755: 72 → 57, `get_cost`'s American aircraft arm built —
    // the Airbase's fighters and the buckets with them agree; the Bomber
    // (304) still reads 67 against 57 on 2186 (parked 3755a).
    // Item 4448: 56 -> 53, a bumped guard's `update_action` (`detect_unit_collision`'s `0xc` arm).
    // Item 4902: 53 -> 49, an American Bomber line's ramp count takes one off per Airbase (parked 3755a answered).
    pin_eq!(w.firsts.len(), 49, "run1151b baseline");
}

/// run1151c: the word 4488's window, blocks 4482..4549 — six blocks before
/// the word's block 4489 and on to the game's closing block (item 3509).
pub(crate) const RUN1151C: &str =
    "gamelog-run1151c-greatsahara-american-modern-window-4482-4549.txt";

/// The window: block 4482 through the closing block 4549; the word 4488's
/// own block is 4489.
pub(crate) const WIDENING_AMERICAN_MODERN_FRAME_4488: (i64, i64) = (4482, 4549);

/// **The word 4488's window**: run1151c walked from run1150's start with
/// the recorder on (item 3509).
pub(crate) fn american_modern_frame_4488_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[AMERICAN_MODERN.start],
        true,
        AMERICAN_MODERN.long,
        "run1151c",
        &[(RUN1151C, WIDENING_AMERICAN_MODERN_FRAME_4488.0)],
        WIDENING_AMERICAN_MODERN_FRAME_4488,
        1,
        &[4489],
        true,
    )
}

#[test]
fn american_modern_pair_run1151c_s_word_frame_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = american_modern_frame_4488_window() else {
        return;
    };
    pin_eq!(w.blocks, 67, "every captured block");
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // Item 3509, the first walk: 2419 keys. Block 4482 carries 188
    // standing rows — the window opens 2236 blocks past run1151b with only
    // the long's stride between — among them the Bazooka squad `1/21`,
    // `1/41`, `1/65` (TypeIndex 139, land) on guard orders that already
    // differ (`1/21`'s `guard_x`/`guard_y` ours (9192, 30936), theirs (8808,
    // 33096)). The first row after them is `1/41`'s path on 4487 (length
    // ours 17, theirs 18, `path[12].to` ours (9720, 31848), theirs (9576,
    // 31752)), then `1/21`'s `collide_o` on the word's block 4489 (ours
    // 65, theirs -1; `docs/AI.md` section 302).
    // Item 3517: 2419 -> 97, the escort laid out over the sorted list. 74
    // keys stand on 4482 (the families run1151b's block 1990 already
    // carries), group 66 ours alone on 4508, and `0/5`'s blow on 4532 (ours
    // `hits_left` 85, theirs 49), which the draw stream does not see.
    // Item 3518: 97 -> 76, the car's round leaving from its turret. The 74
    // standing on 4482 and group 66's two keys on 4508 are what is left;
    // `0/5` parts nothing.
    // Item 3755: 76 → 59, `get_cost`'s American aircraft arm built —
    // the Airbase's fighters agree; the Bomber (304) at `1/2022` still
    // reads 115 against 100 on 4482, the buckets with it (parked 3755a).
    // Item 4177: 59 -> 63, +4 firsts, the combat rates' own: who=0 `average_damage_rate` 4482 ours 56 theirs 69; who=0 `damage_fifteen_seconds` 4482 ours 25 theirs 26; who=1 `average_hit_rate` 4482 ours 81 theirs 94; who=1 `hits_fifteen_seconds` 4482 ours 26 theirs 27 (docs/LEADERS.md §3.5).
    // Item 4159's residue: 63 -> 59, item 4177's four combat-rate firsts on 4482 agree: the nuke strikes the city building at its ceiling (4177a, `Nuke::do_damage (0092bc80)`).
    // Item 4902: 49 -> 41, an American Bomber line's ramp count takes one off per Airbase (parked 3755a answered).
    pin_eq!(w.firsts.len(), 41, "run1151c baseline");
}

/// **The heal's clock agrees on every block of run1151c** (item 3961,
/// `docs/AI.md` §405): 161 `UNITDATA` records print a non-zero `healing`
/// — the Citizens `0/5` and `0/8` at 45 counting down from their civilian
/// heal, who=1's planes in their Airbase at 1 one block in 11 — and the
/// window's widening holds no `healing` row (its 59 `firsts` stand). No
/// building prints anything but 0. Killed by the compare's own side at 0
/// (`tools/mutate.py`, the journal), which parts all 161.
#[test]
fn american_modern_pair_run1151c_s_heal_clock_agrees() {
    let Some(path) = dump(RUN1151C) else {
        return;
    };
    let mut ix = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let mut units = Vec::new();
    let mut builds = 0usize;
    for i in 0..ix.frames().len() {
        let frame = ix.frame_state(i).unwrap();
        for u in &frame.units {
            if let Some(h) = u.healing.filter(|&h| h != 0) {
                units.push((frame.n, u.who, u.o, h));
            }
        }
        builds += frame
            .builds
            .iter()
            .filter(|b| b.healing.is_some_and(|h| h != 0))
            .count();
    }
    assert_eq!(units.len(), 161, "the records that print a clock");
    assert!(units.contains(&(4493, 0, 8, 45)), "the citizen's heal");
    assert!(units.contains(&(4488, 1, 45, 1)), "a plane's heal inside");
    assert_eq!(builds, 0, "no building prints a clock");
    let Some(w) = american_modern_frame_4488_window() else {
        return;
    };
    assert!(
        !w.firsts.keys().any(|(_, _, what)| what.contains("healing")),
        "no healing row on the window"
    );
}

/// **The long's stride, walked back from the word 4488** (item 3517): run1151
/// dumps `UNITS=3,GUYS=2` every hundredth block, and run1151c's window opens
/// on 188 standing rows, so the state parted somewhere in 2247..4481 and only
/// the stride's blocks are on disk there.
pub(crate) const WIDENING_AMERICAN_MODERN_STRIDE: (i64, i64) = (2201, 4481);

pub(crate) fn american_modern_stride_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[AMERICAN_MODERN.start],
        true,
        AMERICAN_MODERN.long,
        "run1151 stride",
        &[(AMERICAN_MODERN.long.0, WIDENING_AMERICAN_MODERN_STRIDE.0)],
        WIDENING_AMERICAN_MODERN_STRIDE,
        1,
        &[],
        true,
    )
}

#[test]
fn american_modern_pair_the_long_s_stride_walks_back_from_4488() {
    let _pins = Pins::hold();
    let Some(w) = american_modern_stride_window() else {
        return;
    };
    pin_eq!(w.blocks, 23, "every stride block in the window");
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // Item 3517: 116 keys, and none on the Bazooka squad `1/21`, `1/41`,
    // `1/65`: its guard orders agree on 4401 (`1/21` guarding `1/99` from
    // (9672, 31992) on both sides). 74 stand on 2201 (every unit's `form`,
    // groups 64 and 66 ours alone, the `build:extra` rows a `UNITS=3`
    // stride prints no building for, `1/14`'s `g.angle[0]`); the rest are
    // the aircraft's `mirror` (`1/45` on 3101 on), `1/45`'s and `1/105`'s
    // `order:air.mandatory` on 3501, ours' later groups and `1/140`'s
    // `g.z[0]` on 4401 (a Mustang in the Airbase `1/105`, ours 0 against
    // 398).
    // Item 4253, a scholar's seating sets its figure's angle (`go_inside`'s `set_angle(0, _, 1)`): 116 -> 115.
    // Item 4508: 104 -> 102, a computer's bomber searches round itself (`find_new_bomber_target`).
    pin_eq!(w.firsts.len(), 102, "the stride's baseline");
}

/// run1163: the walk back from the word 4488, blocks 4396..4482 at
/// run1151c's detail (item 3517) — the long's stride has the Bazooka squad
/// agreeing on 4401 and run1151c opens with its guard orders apart.
pub(crate) const RUN1163: &str = "gamelog-run1163-greatsahara-american-modern-window-4396-4482.txt";

/// The window: block 4396 through 4482.
pub(crate) const WIDENING_AMERICAN_MODERN_GAP_1163: (i64, i64) = (4396, 4482);

pub(crate) fn american_modern_gap_1163_window() -> Option<harness::tests::Widened> {
    harness::tests::widen_on_siblings(
        &[AMERICAN_MODERN.start],
        true,
        AMERICAN_MODERN.long,
        "run1163",
        &[(RUN1163, WIDENING_AMERICAN_MODERN_GAP_1163.0)],
        WIDENING_AMERICAN_MODERN_GAP_1163,
        1,
        &[],
        true,
    )
}

#[test]
fn american_modern_pair_run1163_s_walk_back_is_widened_whole() {
    let _pins = Pins::hold();
    let Some(w) = american_modern_gap_1163_window() else {
        return;
    };
    pin_eq!(w.blocks, 86, "every captured block");
    if std::env::var("RON_FIRSTS").is_ok() {
        let mut rows: Vec<_> = w.firsts.iter().collect();
        rows.sort_by_key(|(k, (f, _))| (*f, (*k).clone()));
        for ((who, o, what), (f, r)) in rows {
            eprintln!("  first {f} {who}/{o} {what}: {r}");
        }
    }
    pin_eq!(
        w.missing.iter().cloned().collect::<Vec<_>>(),
        ["gaia:cur_anim", "gaia:cur_time"],
        "the keys the capture prints and nothing reads"
    );
    // Item 3517, the first walk: 194 keys. 75 stand on 4396, the families
    // the stride carries; then `1/144`'s `dest_angle` on 4397 and ours'
    // groups 69 and 67 (4426, 4446). **The state parts on block 4479**:
    // every escort of army 1/0's guard on `1/99` re-issued with another
    // `GUARDORDER` `dx`/`dy` (96 keys: `1/19` ours (0, 1020), theirs (-2160,
    // 720); `1/65` ours (0, 720), theirs (2160, 1020)), and `1/21`'s
    // `guard_x`/`guard_y` on 4480 (ours (9192, 30936), theirs (8808,
    // 33096)). Theirs laid the escort out over the list `Group::sort` had
    // just left, the squads `1/19` and `1/22` re-added at its end; ours
    // over the list before it. 194 -> 80 with `finish_insert` reading the
    // sorted list: 4479 and 4480 part nothing (`docs/AI.md` section 302).
    // Item 3539: 80 -> 79, `check_hit`'s building at the landing found by
    // its two flag reads and not by health: block 4396's `0/2000
    // build:damage_frac` (ours 4 against theirs 14), a round coming down
    // on the city at its ceiling, agrees (`docs/AI.md` section 303).
    // Item 3755: 79 → 62, `get_cost`'s American aircraft arm built —
    // the Airbase's fighters agree; the Bomber (304) at `1/2022` still
    // reads 115 against 100 on 4396, the buckets with it (parked 3755a).
    // Item 4177: 62 -> 66, +4 firsts, the combat rates' own: who=0 `average_damage_rate` 4396 ours 74 theirs 91; who=0 `damage_fifteen_seconds` 4396 ours 25 theirs 26; who=1 `average_hit_rate` 4396 ours 107 theirs 124; who=1 `hits_fifteen_seconds` 4396 ours 26 theirs 27 (docs/LEADERS.md §3.5).
    // Item 4159's residue: 66 -> 62, item 4177's four combat-rate firsts on 4396 agree: the nuke strikes the city building at its ceiling (4177a).
    // Item 4253, a scholar's seating sets its figure's angle (`go_inside`'s `set_angle(0, _, 1)`): 62 -> 61.
    // Item 4448: 60 -> 59, a bumped guard's `update_action` (`detect_unit_collision`'s `0xc` arm).
    // Item 4902: 51 -> 43, an American Bomber line's ramp count takes one off per Airbase (parked 3755a answered).
    pin_eq!(w.firsts.len(), 43, "run1163 baseline");
}
