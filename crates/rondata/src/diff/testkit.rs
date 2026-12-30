//! The fixtures every record's tests are built from.

pub(crate) mod whole_capture;
use super::*;
use crate::gamelog::{CityDump, Guy, LeaderDump, UnitDump};

use crate::testenv::dump;

/// Setup-only reader: all replay inputs are retained; per-frame position
/// bodies belong to explicit audits, which must continue to call Log::initial.
pub(crate) fn replay_initial<'a>(log: &'a Log<'a>) -> Option<Initial<'a>> {
    if std::env::var_os("RON_DISABLE_REPLAY_SETUP").is_some() {
        return log.initial();
    }
    let actual = log.replay_initial();
    if std::env::var_os("RON_VERIFY_REPLAY_SETUP").is_some() {
        let mut expected = log.initial();
        if let Some(init) = expected.as_mut() {
            init.frame_bodies.clear();
        }
        assert_eq!(
            actual, expected,
            "replay setup changed a retained Initial field"
        );
    }
    actual
}

pub(crate) fn initial() -> Initial<'static> {
    Initial {
        world: vec![("xs", "60"), ("ys", "60"), ("seed", "7236")],
        cities: vec![CityDump {
            x: 3168,
            y: 30816,
            pop: 1,
            who: 0,
            ..CityDump::default()
        }],
        units: vec![
            UnitDump {
                flags: 65,
                o: 0,
                who: 0,
                pos: LogPos {
                    x: 4248,
                    y: 32664,
                    z: 528,
                },
                angle: None,
                guys: vec![
                    Guy {
                        kind: Some(0x32 + 19),
                        ..Guy::default()
                    },
                    Guy {
                        kind: Some(0x32 + 19),
                        ..Guy::default()
                    },
                ],
                ..UnitDump::default()
            },
            UnitDump {
                flags: 1,
                o: 1,
                who: 0,
                pos: LogPos {
                    x: 4248,
                    y: 28680,
                    z: 496,
                },
                angle: None,
                guys: vec![Guy {
                    kind: Some(0x32),
                    ..Guy::default()
                }],
                ..UnitDump::default()
            },
            // An animal, which the harness ignores.
            UnitDump {
                flags: 1,
                o: 3,
                who: 255,
                pos: LogPos::default(),
                angle: None,
                guys: vec![],
                ..UnitDump::default()
            },
        ],
        leaders: vec![
            LeaderDump {
                who: 0,
                tribe: 11,
                ..LeaderDump::default()
            },
            LeaderDump {
                who: 8,
                ..LeaderDump::default()
            },
        ],
        ..Initial::default()
    }
}

/// A trace beside the dumps — `RON_GAMELOG_DIR`, where `archive.sh`
/// puts both. `None` skips the half of a check that needs it, the same
/// way [`dump`] does.
pub(crate) fn trace(name: &str) -> Option<crate::trace::Trace> {
    // The same default as [`dump`]: a machine with the captures but no
    // `RON_GAMELOG_DIR` used to skip every trace-backed half silently.
    let path = dump(name)?;
    Some(
        crate::trace::Trace::read(std::path::Path::new(&path))
            .expect("invalid finalized trace")
            .expect("missing RONT header"),
    )
}

/// The two sequences a whole frame folds to, in one place — ours from
/// [`mark_sites`], the original's from
/// [`Trace::labels`](crate::trace::Trace::labels) — and the index they
/// first part at, with a window either side.
///
/// A `Vec<String>` comparison of 175 entries prints as a wall; the
/// first difference and its neighbourhood is the whole of what a
/// reader needs, so the failure message is built rather than left to
/// `assert_eq!`.
pub(crate) fn first_parting(ours: &[String], theirs: &[String]) -> Option<(usize, String)> {
    let at = (0..ours.len().max(theirs.len())).find(|&i| ours.get(i) != theirs.get(i))?;
    let lo = at.saturating_sub(3);
    let hi = (at + 4).min(ours.len().max(theirs.len()));
    let mut s = format!("the sequences part at draw {at}:\n");
    for i in lo..hi {
        let mine = ours.get(i).map_or("—", |x| x.as_str());
        let yours = theirs.get(i).map_or("—", |x| x.as_str());
        let flag = if mine == yours { "  " } else { "≠ " };
        s.push_str(&format!("  {flag}{i:>4}  ours {mine:<52} theirs {yours}\n"));
    }
    Some((at, s))
}

/// The sibling dumps of the run9/run10/run11 map that carry what the
/// others lack (`run_traced`): run11 (the setup path's checksum trace),
/// run3 (`DUMP_ALL` — the terrain heights, the regions' coordinate
/// lists) and run12 (`DUMP_ALL` with the per-frame sync words and the
/// herds, `docs/SYNC.md`). Whichever the machine has.
pub(crate) const SIBLING_DUMPS: &[&str] = &[
    "gamelog-run11-checksum.txt",
    "gamelog-run3-fulldump-types.txt",
    "gamelog-run12-dumpall-seeds.txt",
    "gamelog-run13-window-95-105.txt",
];

pub(crate) fn sibling_texts() -> Vec<crate::capture::Text> {
    SIBLING_DUMPS
        .iter()
        .filter_map(|n| dump(n))
        .map(crate::capture::read)
        .collect()
}

/// Retain bounded setup text plus owned observations, not whole sibling files.
/// Each scoped initial lives until the innermost callback returns.
pub(crate) fn with_sibling_initials<R>(use_initials: impl FnOnce(&[&Initial<'_>]) -> R) -> R {
    with_named_sibling_initials(SIBLING_DUMPS, use_initials)
}

/// Retain bounded setup text plus owned observations from named sibling
/// captures. Each scoped initial lives until the innermost callback returns.
pub(crate) fn with_named_sibling_initials<R>(
    names: &[&str],
    use_initials: impl FnOnce(&[&Initial<'_>]) -> R,
) -> R {
    fn visit<R>(
        paths: &[String],
        inits: &[&Initial<'_>],
        use_initials: impl FnOnce(&[&Initial<'_>]) -> R,
    ) -> R {
        let Some((path, rest)) = paths.split_first() else {
            return use_initials(inits);
        };
        crate::capture::indexed::IndexedCapture::open(path)
            .unwrap()
            .with_replay_initial(|init| {
                if std::env::var_os("RON_VERIFY_WHOLE_CAPTURE").is_some() {
                    let text = crate::capture::read(path);
                    let log = Log::parse(&text);
                    let mut expected = log.initial().unwrap();
                    expected.frame_bodies.clear();
                    assert_eq!(init, expected, "whole sibling Initial: {path}");
                }
                let mut refs = inits.to_vec();
                refs.push(&init);
                visit(rest, &refs, use_initials)
            })
            .unwrap()
    }
    let paths: Vec<String> = names.iter().filter_map(|n| dump(n)).collect();
    visit(&paths, &[], use_initials)
}

#[test]
fn indexed_market_road_frame_preserves_world_fields_and_heights() {
    let Some(path) = dump("gamelog-run72-greatlakes-marketroad.txt") else {
        return;
    };
    let text = crate::capture::read(&path);
    let whole = Log::parse(&text);
    let mut source = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
    let index = source
        .frames()
        .iter()
        .position(|f| f.number == 4_803)
        .unwrap();
    let slice = source.read_frame_and_siblings(index).unwrap();
    let bounded = Log::parse(&slice);
    let world_fields = |log: &Log<'_>| {
        let (_, frame) = log.frames().into_iter().find(|(n, _)| *n == 4_803).unwrap();
        frame
            .kid("FULL DUMP")
            .unwrap_or(frame)
            .kid("WORLD")
            .unwrap()
            .fields()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect::<Vec<_>>()
    };
    let expected = world_fields(&whole);
    assert!(!expected.is_empty());
    assert_eq!(world_fields(&bounded), expected);
    let heights = whole.frame_heights(4_803);
    assert!(heights.len() > 1_000);
    assert_eq!(bounded.frame_heights(4_803), heights);
}

#[test]
fn indexed_road_setups_preserve_every_initial_field_except_audit_bodies() {
    for name in [
        "gamelog-run10-world6-long.txt",
        "gamelog-run71-greatlakes-5k.txt",
    ] {
        let Some(path) = dump(name) else { continue };
        let text = crate::capture::read(&path);
        let log = crate::gamelog::Log::parse(&text);
        let mut expected = log.initial().unwrap();
        expected.frame_bodies.clear();
        let mut source = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
        for _ in 0..2 {
            source
                .with_replay_initial(|actual| assert_eq!(actual, expected, "primary {name}"))
                .unwrap();
        }
    }
}

#[test]
fn indexed_siblings_preserve_every_initial_field_except_audit_bodies() {
    // Exercise reuse before comparing every retained field to whole-text parsing.
    with_sibling_initials(|_| ());
    with_sibling_initials(|inits| {
        let paths: Vec<String> = SIBLING_DUMPS.iter().filter_map(|n| dump(n)).collect();
        assert_eq!(inits.len(), paths.len());
        for (path, actual) in paths.iter().zip(inits) {
            let text = crate::capture::read(path);
            let log = crate::gamelog::Log::parse(&text);
            let mut expected = log.initial().unwrap();
            expected.frame_bodies.clear();
            assert_eq!(**actual, expected, "sibling {path}");
        }
    });
}

/// East Indies' word on run54, the headline.
///
/// **6739 since 2026-09-03, and 6715 was one line of
/// `Unit::unpack_merchant@006038e0`'s tail.** After the `MOVE_TO` goes
/// on the list comes `clear_partial_path`, then **`head = head->next`**
/// — the same rotation `add_cast_order`'s `QUEUE_FIRST` arm runs
/// (`docs/ORDERS.md` §1.5) — and only then `update_action`. So the walk
/// to the deploy spot sits in **front** of the unpack cast: the
/// merchant walks, and casts on arrival. This crate appended it
/// instead, so the cast stayed current, `update_action` stopped on it
/// (a cast is neither a plain move nor a `CHANGE_FORM`), and `1/19`'s
/// `orders_x/y` held the merchant's own position where the original's
/// names the spot. The spot itself was never wrong — run68's block
/// 6714 is the first capture ever to reach `find_merchant_spot`'s ring
/// (`docs/MERCHANT.md` §3, §6) and both sides pick tile `(168, 192)`,
/// the fourth entry of `MOVE_49`. It is also the first field of the
/// whole record to part, a frame ahead of the draw stream, which is
/// the argument for diffing fields and not only draws.
///
/// It was **6570** for one item, and the frame is a **collision the
/// original does not have**: `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`, the blocked stand (`docs/COLLISION.md` §5),
/// twice — once per figure — on the AI Merchant two hundred frames
/// into its walk. The unit in its way is the AI's own citizen `1/2`,
/// standing still on a gather order 180 units off, and this crate's
/// exemption ladder does not let the two past. `PathFinder::find_wpath`
/// is first entered on the original's frame 6602, so the original's
/// merchant meets something of its own thirty frames later; whether it
/// is this citizen is not settled.
///
/// It was **6356** for one item, and the frame was the **Merchant's
/// first step**: `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
/// Unit::move_step` at the head of the original's frame, three frames
/// after the unit was born. `Unit::think_merchant@005f4740` is what
/// sends it — it scores the leader's `new_rares` list, moves the
/// winner to the back of that list and issues a `MOVE_TO` at the good
/// — and nothing here reached it (`docs/MERCHANT.md`). Landing it
/// alone was not enough: the merchant then turned **twice** a frame
/// where the original turns once, because `Unit::init@00612100:549`'s
/// `set_new_location(·, ·, 1, 1)` seats a **tracked** crew figure on
/// its offset at birth and this crate seated only the figures a dump
/// or a disembark handed it. A trackless crew figure is one
/// `Guy::do_turn@005d97a0` recurses into, and a merchant's figures all
/// carry `guy_flags & 8` because the type packs — so it asked for a
/// turn its art has not got and paid the idle roll beside its driver
/// (`docs/MERCHANT.md` §5). `Sim::init_guys` now ends where
/// `Unit::init` does.
///
/// It was **6353** for one item, and the frame was a **unit the
/// original trains and this crate did not**: two `Guy::init_real+0x52`
/// under `Objects::init_unit`, a two-figure unit, and run65's window
/// names it — the AI Market `1/2013` is one `MERCHANT` deep on all
/// eighteen of its blocks, with a `job_counter` climbing a hundred a
/// frame from the caravan's hand-over on 6164 to 18,720 (`JOB_TIME`
/// 156 at `UNIT_RATE_BASE` 120) on 6353. The cause was one host
/// function: `economic.bhs` trains merchants only up to
/// `num_rare_resources_seen(who)`, and this crate's script host
/// answered a flat zero because rares were not in the simulation when
/// it was written. `Leader::new_rare@006d9e70` is the list's writer,
/// `World::reveal_fog` its caller, and `FISH`/`WHALES` are excluded
/// because they pay a fishing boat rather than a merchant
/// (`docs/ECONOMY.md`, "The rares a leader has seen"). East Indies'
/// AI has seen `CITRUS` and `HORSES` by frame 5000; the queue and its
/// clock are now an assertion
/// (`run65_s_window_is_the_original_s_unit_for_unit`).
///
/// It was **6207** for one item, and that item was neither the caravan
/// nor its turn. run65 is the capture — an eighteen-frame `DUMP_ALL`
/// window over the leg — and what it shows is both sides pushing the
/// same detour node `(38508, 40620)` on the same frame, turning
/// through the same eight bearings at the same rate, and computing the
/// same full step on sim-frame 6206 to the same point,
/// `(38750, 40508)`. The original does not take it:
/// `move_step@005faf30` at `005fb7c1` compares the step's tile against
/// the one the unit stands on and, where they differ, asks
/// `UnitData::invalid_loc` with all five flags clear — and that point
/// is a tile inside the caravan's own city's footprint. The step is
/// dropped whole, with no `set_anim` and no `set_new_location`, the
/// waypoint is kept, and the unit walks a frame later through a tile
/// it may have. It is the last of the four things `docs/MOVEMENT.md`'s
/// `move_step` section listed as read and not modelled, and the whole
/// window is now an assertion
/// (`run65_s_window_is_the_original_s_unit_for_unit`, 5,186 fields).
///
/// It was **6198** for one item, and that item was `Unit::do_trade`'s
/// **first instruction**: `set_anim(CHAR_DEFAULT, 0, 1)` at `+0x40`,
/// ahead of the caravan-slot test and every one of the function's
/// returns. It draws nothing while the unit is walking — a walk-
/// category figure whose body has not arrived leaves `Guy::set_anim`
/// without a roll — so the site is silent for the thirty frames the
/// caravan spends reaching its city and then spends three draws, one
/// through `Unit::set_anim+0x56` and two through `+0xb6`, on the frame
/// it stands still. The order queues its next leg with `QUEUE_FIRST`,
/// so `do_trade` never runs while the walk does: **its later frames
/// are its arrivals**, and 6511, 6766 and 7021 are the next three.
///
/// The nine frames after it are the legs (`docs/CARAVAN.md` §7), and
/// what carried them was not the reading: `Caravan::build_road`'s road
/// is a stack of **world** positions with a tolerance and a flag byte,
/// and this crate had been keeping tile coordinates — so `set_road_at`
/// was handed numbers thirty thousand tiles off the map and no trade
/// road in the port had ever been laid. The `CARAVAN` record prints
/// the whole stack and nothing had compared it (item 87's ledger);
/// twenty-six nodes, right on the first run.
///
/// **6189 was the danger map**, and the whole of item 177's first half
/// with it. `WorldData::danger[who]` is a half-resolution `int` grid
/// `GameDaemon::calc_danger` rebuilds every two hundredth frame, and
/// `calc_cost`'s world arm prices a step by `danger / 8`. Around a
/// leader's own city the map is 65 to 135 **negative** — its own
/// buildings subtract — so eight of the caravan's own steps were 8 to
/// 16 too dear here, the search took a seventh expansion the original
/// does not, and a route came back where the original's stops at the
/// goal's own neighbour and pushes nothing. That is why `do_trade`'s
/// move went in with a waypoint at `(37752, 41592)` and the caravan
/// set off south-west where the original heads straight at
/// `(39288, 40056)` (`crates/sim/src/world/danger.rs`, `docs/DANGER.md`).
/// The map itself is now diffed whole against run64's own
/// `danger[who][scan]`, 7,200 values
/// (`run64_s_danger_map_is_the_original_s`), and so are the
/// forty-seven prices of the search it broke
/// (`run64_s_frame_6167_prices_are_the_originals`).
///
/// It was **6189** for one item, and 6169 was **an empty animation packet**. Sixty of the shipped `<UNIT>` entries in
/// `unit_graphics.xml` have no `<ANIM>` child at all and every one of
/// them is a `-CREW{k}`: the piece loads a model, so
/// `get_unit_gpiece` hands it out, and its packet names nothing — so
/// every slot is `AnimationPacket::get_game_frames`' three frames and
/// `Guy::inc_time`'s `packet->ids[slot] >= 0 && loopings[id]` is false
/// for all of them. A caravan's two crew figures therefore walk three
/// frames, fall to `CHAR_DEFAULT`, roll, and are put back on the walk
/// by `Guy::move` the next frame: **two draws every third frame, for
/// the rest of the game** — 11,872 of them over run54's remaining
/// 17,800 frames, which is why one item moved the word by only
/// twenty-nine and would have blocked every later one. This reader
/// dropped the animation-less entry outright, so the walk fell to
/// `first_unit_piece` and the crew played the citizen's looping art
/// (`docs/ANIM.md` §3.6).
///
/// It was **5592** for one item, and it was **5466** until a building
/// started flattening
/// the ground under it before it planned its road. 5466 was the AI
/// Market's own placement frame, one road search of 184 nodes against
/// the original's 205, and the cause was two mechanics at once:
/// `calc_road_cost` calls `was_seen` and not `was_really_seen`, and
/// `Wall::start` runs `TerrainOut::terraform_for_building` **before**
/// `mask_me`. run62 is the capture that could say so — the road
/// search's gate and its price proxied together, so the original's own
/// 2,913 node prices are on the record (`docs/ROADS.md` §7.2–§7.4).
///
/// It was **5437** before that, and **5376** before *that*, when
/// `find_friends` started asking whose *footprint* covers a cell's
/// centre tile rather than whose centre is in the cell (`docs/AI.md`
/// §26).
///
/// **6166** since 2026-09-02, and 6164 was **a Caravan's figures**.
/// `Unit::init@00612100:471`–`508` sizes the guy stack to `crew_size +
/// squad_size`, and `squad_size` is the literal 1 `UnitType::init@
/// 0061ab50:723` writes into every type — so a unit has
/// `unitrules.xml`'s `CREW_SIZE` figures plus one, and the Caravan's
/// column is 2. `Sim::init_guys` made one figure for every unit it
/// built, so 6164 spent one `Guy::init_real+0x52` against three and
/// 6165 was missing the two `Guy::set_anim+0x97a < Unit::do_idle+0x7d`
/// the absent figures owe. A unit stood up *from* a dump never had it —
/// `build_sim` gives it the file's own `GUY` blocks — which is why
/// twenty scout dogs walked correctly throughout
/// (`docs/ANIM.md` §3.5,
/// `every_dumped_unit_has_crew_size_plus_one_figures`). The frame it
/// leaves is a road: 3,207 `PathFinder::calc_road_cost+0x46` draws on
/// 6166 that this crate does not spend.
///
/// It was **6164** for one item, and 5819 was the water a transport
/// barge is born on. `UnitType::find_nearby_spot`'s `(-1, -1)` form — the one
/// `Unit::do_cast` and `SpellType::cast_transport` ask for that water —
/// does **not** take the pairwise collision pair: `0061deb0` sets the
/// flag that selects it only when `not_o` and `not_who` are both
/// non-negative, so the sweep falls to `find_unit_with_radius`, whose
/// predicate is `vector_dist <= other.big_radius + r_coll` and whose
/// ordered sibling is skipped outright. The Chebyshev pair refused the
/// bearing the original takes — the caster itself, three cells and four
/// cells away, is inside `3 + 1` cells but 228 units from a reach of
/// 192 — so `1/18` was born two tiles closer to its destination and ran
/// ahead of the original for the rest of its life
/// (`docs/ORDERS.md` §10, `docs/TRANSPORT.md` §6.1).
///
/// It was **6571** for one item, and the frame was one crew figure's.
/// The AI Merchant `1/19` collides on 6571, and `Unit::set_anim`'s
/// blocked stand (`move_step+0x823`) asks both its figures to idle:
/// the original spends one draw and this crate spent two. The figure
/// was standing exactly on its destination on both sides, so the
/// walking-guy early return had no reason to fire — until run67's
/// `GUYS=4` window printed `des_x`/`des_y` and the answer turned out
/// to be a writer nobody had modelled. `move_step` opens with
/// `Unit::set_angle(heading)`, whose `Guy::set_angle` tail rewrites
/// every crew figure's `des` from guy 0's point and *that* angle —
/// the bearing, not the facing — so one frame's worth of turn,
/// 720,896, moves a `(-48, -192)` track one unit on each axis and the
/// figure is off its destination again before the stand asks.
/// Two siblings came with it: the cell-centre snap **teleports** the
/// crew (`Unit::set_new_location`'s `param_3` reaches
/// `set_new_location(crew, des, 1)`), and the walk slot is resolved
/// from the **asked guy's own** average speed, so a figure paid
/// `(speed * 11) / 8` to keep station jogs where its leader walks
/// (`docs/MOVEMENT.md`, "Who writes it, and when";
/// `run67_s_window_is_every_figure_s_whole_record`, 13,545 fields).
///
/// **6715 since 2026-09-02, and 6574 was the second Merchant's
/// destination.** `ObjectsData::find_unit_ordered@0065bc40` — the
/// second of `think_merchant`'s three object searches, "is one of my
/// own kind already on its way here" — measures the candidate's
/// `orders_x`/`orders_y` (`UnitData +0x70/+0x74`, the listing at
/// `0065be35`), where its twin `find_unit@0065ca80` measures the
/// object's own position (`0065cd0f`). The decompiler prints both as
/// `vector_dist(unaff_EDI, unaff_ESI)`. This crate asked the body, so
/// `1/19`'s rare read as free once `1/19` had walked 2,800 units
/// clear of its cell centre, and `1/20` was born on 6571 and sent at
/// a good already taken. It showed as a *frame* rather than a
/// destination because the original's path to the far rare is 22
/// entries and `do_move`'s `if (path.length > 10) return 1` holds its
/// first step back a frame, where a seven-entry path steps at once
/// (`docs/MERCHANT.md` §2.2.1). Item 187 — five
/// `Guy::set_anim+0x104b` coins read as gaia's birds — was the same
/// merchant's crew and closed with it.
///
/// It was **5819** before that, and 5669 was a **whale**. The AI's
/// second Fisherman settles on one on frame 5551; `Leader::calc_gather`
/// step 6 walks the idle fishermen, lights the rare's bit in
/// `rare_owned`, and `Leader::calc_unit_stats` hands every naval type
/// `WHALES_SHIPS_MOVE` — `myspeed` 38 → 45 on the same frame, in the
/// dump and now here. The third Fisherman, still walking to its own
/// deposit, then arrived twenty-three frames late and did not spend
/// `think_fish`'s 175 draws on 5669 (`crates/sim/src/economy/rares.rs`,
/// `docs/ECONOMY.md` step 6; run63 is the capture, and run59's census
/// had the same finding as an income of 160 food and 160 wealth the AI
/// was not earning).
///
/// It was **5669** for one item, and 5592 was one AI citizen's first idle
/// frame: `think_peasant`'s tail sends a worker off to explore the
/// moment it stands in a region none of its leader's ten sites claims,
/// and waits six idle frames when one does (`docs/SCOUT.md` §11.1).
/// The original's site list gains the citizen's own cell on 5577 and
/// this crate's could not, because `blocked_location` refused every
/// city site in a region the leader had none in: `COLONIZE_BONUS` is a
/// **technology's** prerequisite — the fourth of `rules.xml`'s
/// `TECHBONUSES`, Coinage — and was carried here as a nation flag
/// nothing set. run63 is the capture that says so
/// (`run63_s_window_is_where_the_ai_s_colony_site_appears`).
/// **6739 until 2026-09-04, and its frame was a crew figure's turn.**
/// A tracked crew guy runs its own `Guy::process -> Guy::move`, and
/// standing on its offset owed a turn it reaches the standing arm's
/// `turn_towards -> do_turn(..., 1)` exactly as guy 0 does — the
/// override `guy_flags & 8` answers, which every guy of a **packing**
/// type carries. This crate turned that figure and never asked for the
/// animation, so a merchant's driver caught up with its leader for
/// free where the original pays the idle roll
/// (`docs/ANIM.md` §4.8, item 212). Great Lakes' 6463 is the frame
/// that named it; East Indies came with it.
///
/// **7448 until 2026-09-06, and the frame was a blocked stand this
/// crate reached 792 units short of** — `1/20`, the AI's Merchant,
/// walking into gaia's animal 34 frames late (run85). The 792 was made
/// on the **transport ride** between run82's 6929 and run85's 7400, and
/// run86 — the whole of that gap, 486 blocks — names it in one field:
/// the Transport Barge `1/22` prints `myspeed` **30** on a `MOVES` of
/// 25 and steps (−27, −13) a frame where this crate stepped (−23, −11).
/// [`sim::Sim::cast_transport`] set the boat's speed from the type's raw
/// `MOVES` instead of `Unit::update_speed`'s cached value, so the boat
/// alone missed the **Whales** rare's `+WHALES_SHIPS_MOVE%` — a bonus
/// this crate has had since run63 and applied everywhere a unit is born
/// except the one place a boat is. 190 frames at 25 against 30 is 933
/// units of lag, the passenger comes ashore that much later, and the
/// stand at 7448 is met on time with the fix
/// (`docs/TRANSPORT.md` §6.2, `run86_s_window_is_the_transport_ride`).
///
/// **7529 for a day, and the frame was an age.** The AI citizen `1/13`
/// carried a `GATHERORDER` `wait` of `theirs + 1` on all 55 blocks of the
/// cycle that ends there, so the original's countdown ran out on 7529
/// where this crate still held 1. The countdown's arithmetic was never
/// wrong: it is seeded by the **arrival** frame, and this crate arrived a
/// frame late. run86 has the whole of it — the *only* angle divergence in
/// its 487 blocks is `1/13`'s facing on block **6937**, which is the
/// block every one of player 1's buildings flips `max_age` 0 → 1 on.
/// `Leader::gain_tech`'s `is_age_type` arm re-places every unit of the
/// leader with `Unit::set_new_location(u, u.x, u.y, 1, 1)`, and those two
/// snap flags write the figure's facing and body outright — a free turn
/// for the one unit that was mid-turn, and nothing at all for the other
/// 21 (`docs/TECH.md`, "An age snaps every figure";
/// [`sim::Sim::gain_tech`]). It cost `1/13` one frame at the tile, 545
/// frames of `+1`, and 277 frames of this counter.
///
/// **7806 for a day, and the frame was a waypoint this crate walked to.**
/// run90 dumps the whole shuffle — 111 blocks over `[7790, 7900)` — and
/// `1/6`'s position parted on block **7805**, two blocks *below* the draw
/// stream's word, which is the standing rule in one row: a stream agrees
/// on a wrong destination for a while and only a value diff dates it. Both
/// sides push the same §6 step 4 sidestep, `(39720, 38808)` `flags 2`; the
/// original's path drops 5 → 4 on the very next block with the unit at
/// (39729, 38802), which is not that point. It takes one step along the
/// bearing and **abandons** the waypoint.
///
/// The rule is one store that is not made.
/// `resolve_unit_collision@005f9d30`'s `LAB_005fa37a` pushes the entry and
/// writes the order's `+0x2c`/`+0x30`, and touches `UnitData::tolerance`
/// **not at all**; the entry's own `tolerance 0` reaches the unit only
/// through `do_move`'s `dest == 0` take, which this waypoint never goes
/// through because `dest` is already 1 by the time `move_step` runs. So
/// the sidestep is walked under the *current leg's* tolerance — 384 for a
/// citizen on a world-grid plan — and `move_step`'s post-step Manhattan
/// test (`005fb45f`: `tolerance < |dx| + |dy|`) retires it on the first
/// successful step, from fifteen units away. This crate zeroed the
/// tolerance with the push and had to walk the remainder as a second step:
/// a five-block cycle against the original's four, one frame per
/// collision (`docs/COLLISION.md` §8.7, item 289).
/// **7812 until the suspend wired, 2026-09-17.** `find_upath`'s pre-walk
/// gate, its `500 / max(1, repaths²)` limit and `do_move`'s suspended-search
/// block (`docs/ORDERS.md` §4.4 step 2) were read, implemented and banked
/// *unwired* by item 301, because wiring them cost Great Lakes' long word
/// 7679 → 6862. Item 304 named that cost and it was not the suspend's:
/// `Unit::kill_current_path@005e31d0` frees the stash with its pop, inside
/// its own `0 < length` guard, and this crate had the pop alone — so on
/// run76's 6860, the frame the original's own squad degrades out of
/// formation, every follower kept a suspended search no order was left to
/// serve and stood in `do_move`'s block for the rest of the capture. With
/// that one call under the pop the wiring is free on Great Lakes and this
/// word runs to **8193** (`docs/PATHFINDER.md` §18.5).
///
/// **8466 → 8495 on item 338**, and this map's word was the *same event*
/// as Great Lakes' 8272: run54's 8466 is East Indies' own first scholar
/// seating, one of the fourteen `Unit::go_inside+0x280` draws in its
/// 24,000 frames. Neither map's item named the other, and one change
/// moved both — see [`LONG_WORD_GREAT_LAKES`] and `docs/CITIES.md`
/// §6.5.2.
///
/// **8495 → 8555 on item 346, and it was the same event again** — the
/// seated scholar's *first wrap*. `1/22` sits down on 8466 on slot 25,
/// `Scholar Teach1`, thirty frames long, and 8466 + 30 − 1 is 8495. The
/// original re-rolls that wrap instead of restarting the slot; this crate
/// restarted it, so the frame was one `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` short. `sim::units::anim::Sim::seated_scholar` and
/// `docs/ANIM.md` §5.1. One change moved both maps for the second item
/// running, and again neither map's brief named the other.
///
/// **9711 → 9983 on item 573, and the frame was a purchase 135 frames
/// under it.** 9711's two extra draws are the sixth seated Scholar's
/// birth; its purchase is sim-frame 9576, where the economic script buys a
/// Scholar at 130 wealth, and this crate's player 1 held 114. It had been
/// twenty short since the caravan's first homecoming around 6512:
/// `City::new_caravan@00739750` pays `(epoch[2] + 1) · 10` — `+0xf0` of
/// `LeaderDataEncrypt`, **Commerce** — and this crate read Civic. run82's
/// `LEADERS=9` window read `bucket[2]` 226 against 246 on 6860 and reads
/// 246 on both sides now (`run82_s_leader_record_is_the_original_s_wealth`,
/// `docs/CARAVAN.md` §9). The widening's block for the move is 9712
/// ([`EAST_INDIES_SCHOLAR_BLOCK`]); 9983 is a `make_stuff` that buys a
/// building here and units in the original, 212 draws against 15.
///
/// **9983 → 10232 on item 576, and the frame was the make list two frames
/// under it.** run139 (`LEADERS=9` over [9960, 9999]) printed both lists:
/// empty on 9979, agreeing through `upgrade_units`, and parting on block
/// 9982, `create_units`' frame, where the original offers three ships —
/// types 340, 334 and 323 at `val 9999999` — and this crate none. The
/// sea branch's dock is `find_building(city, SEARCH_FRIENDLY, who,
/// 0x1800, …, FILTER_BASE_TYPE, DOCK)`, a search around the city; this
/// crate looked only in the city's own chain, and East Indies' Dock
/// `1/2010` belongs to no city (`city -1`). With the search, both lists
/// agree slot for slot on every block of run139 (`MAKE[*].city` is §52.2's
/// index shift), and block 9984's 27 rows are gone
/// (`run99_s_word_frame_is_widened_whole`, the move's value diff on
/// [`EAST_INDIES_MAKE_BLOCK`]). 10232 spends 33 draws here against 34,
/// parting at index 30: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`,
/// theirs `Unit::do_move+0xe84`. `docs/AI.md` §57.
///
/// **10232 → 10398 on item 579, and the frame was a birth 45 frames
/// under it.** Trireme `1/32` is trained at Dock `1/2010` on 10186 on both
/// sides and came out on `come_out`'s ring due south here, due east there.
/// A dock marks every ocean tile within three of its footprint `BAD_PATH`
/// (`BuildType::mask_me`'s `is(DOCK)` arm), and a sea type with an attack
/// may neither be placed on (`find_nearby_spot`) nor path through
/// (`invalid_loc`, 3) a `0x2400` tile; with both, `1/32` is born on the
/// original's (45192, 41880). The word's own draw was the navy's:
/// `create_units`' sea branch seeds one (`Armies::init_navy`, run139's
/// 9981), `1/32` joins it on 10187, and the navy's first tick on 10232
/// orders it to the muster through the margin — the straight line is
/// refused, and the original pays `Unit::do_move+0xe84` and gives up.
/// run99's widening pins the move's value diff on the old word's block,
/// 10233 (empty), and the new word's on 10399, run99's last: the Bark
/// `1/34` has walked to the navy a step behind the original's since its
/// first step on 10325 and arrives on 10398, still moving here and idle
/// there; ours 4 draws against 5, parting at index 0, theirs
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d`. `docs/ORDERS.md` §25.
///
/// **10398 → 10582 on item 588, and the frame was the Bark's first step,
/// 74 frames under it.** `1/34` stepped 20 on sim-frame 10324 where the
/// original stepped 41, and stayed 21 units behind to the navy's muster.
/// The one-shot half step came from `do_move`'s waypoint probe, which
/// found Trireme `1/32` soft beside the muster; the original's
/// `detect_unit_collision` has a second arm for a ship that never scans
/// on a probe that does not ask for `boats`, and on `move_step`'s probe,
/// which does, pushes its way through with `detect_boat_collision` — a
/// group-mate is skipped, so the navy never blocks itself. With the sea
/// half of the arm, run99's and run143's widenings pin the move's value
/// diff on the old word's blocks, 10397..10399 (empty), and run143's the
/// new word's on 10581..10583: player 1's `make_stuff` on 10582 buys
/// differently, the make list parting on 10581 (a Citizen, type 50, at
/// `val 1714` in the original's slot 3 and 5, where this crate offers a
/// Scholar), under a peasant census that parts on 10576
/// (`free_peasants` 2 against 1). `docs/COLLISION.md` §13.
///
/// **10582 → 10782 on item 604, and the frame was the Mine's spiral on
/// 10582 itself.** Items 592 and 597 each fixed a value under it without
/// moving it; the spiral still scored eleven friendless candidates
/// against the original's seven, four of them (43, 44), (42, 44), (40, 46)
/// and (40, 47) reaching a solid mountain cell no range lists. The solid
/// lists are the templates': `MountainRange::init` builds them from the
/// alpha of each `<MOUNTAIN>`'s `TEMPLATE_TEX`, and the generator's
/// placements are printed by run38's `DUMP_ALL` head. With them laid down
/// the four are refused at 1536, as run144's packet measures, the spiral
/// spends seven draws against seven, and the Mine's shuffle reads the
/// original's stream. The move's value diff is run143's block 10583:
/// 80 rows (the Mine's gather list, 40 `tx` and 40 `ty`) → **0**, and the
/// widening's floor 393 → 313 (`run143_s_word_frame_is_widened_whole`,
/// which pins it). 10782 is past run143's last block: ours 10 draws
/// against 11, parting at index 5, ours `Animal::do_idle+0x83`, theirs
/// `Leader::make_stuff+0x63d`. `docs/AI.md` §60.
///
/// **10782 → 10982 on item 608, and the frame was a census six frames
/// under it.** run149 (`LEADERS=9` over [10730, 10879]) showed one stream
/// shifted: the original's `make_stuff` bought four Citizens where this
/// crate bought one, and expired two slots for them. `create_units` on
/// 10780 had offered the Citizen at `num 4` there and 1 here. The count is
/// the city's gatherer deficit bounded by its open slots, and on 10776 the
/// census had counted the Mine `1/2018`'s three in the original and not
/// here: `reg_gather_slots` of the home region 17 against 20. The Mine was
/// placed on 10583, and the 10775 sweep is the first after it.
/// `City::count_gather_slots` walks the city's chain and sums every gather
/// building's `gather_max`, finished or not. run150's packet at 10765
/// reads the unstarted Mine holding `gather_max 3` in the chain, and this
/// crate skipped a building that was not `active`. The move's value diff
/// is run149's widening, the word's blocks 10781..10783: 20 rows → 1, the
/// `city` shift. `reg_gather_slots` is gone from 10776, and the floor went
/// 280/283/506 → 280/282/291 (`run149_s_word_frame_is_widened_whole`). On
/// run149's last block, 10879, the standing rows went 427 → 280, and the
/// other 279 are the same rows value for value. 10982 is past run149's
/// last block: ours 14 draws against 695, parting at index 2. The original
/// places a gather building and shuffles its 170-tile list
/// (`Build::find_gather_tiles+0x10a` × 680), and it scores the spiral
/// `produce_building` 4 `+0xc99` and 4 `+0x1805` against this crate's 7
/// and 1. `docs/AI.md` §61.
///
/// **10982 → 11069 on item 613, and the frame was two mechanics under
/// it.** run152 (`LEADERS=9` over [10870, 11039]) showed the make list
/// parting on 10981: `create_units` offered the Light Horse at 9999999
/// here against 6945568, because `check_income` answered 0x40 against
/// 0x100 — this crate priced it at 60/40 against 53 food, where
/// `TypeData::get_cost` takes `HORSES_STABLE_COST`, 15%, off a Stable unit
/// when the player holds Horses (51/34, two affordable). With the price
/// in, the frame's spiral still scored seven friendless sites against
/// four: `calc_gather`'s survey refuses a range another Mine already
/// gathers from, and range 2 is `1/2018`'s. The move's value diff is
/// run152's widening: 13 make-list rows → 2 from 10981, 21 unit rows → 0
/// on 10983 (the Mine `1/2019` on the original's site with its 170
/// tiles), and the floor 278/409/616 → 278/409/412
/// (`run152_s_word_frame_is_widened_whole`). 11069 is past run152's last
/// block: ours 5 draws against 6, parting at index 0, ours
/// `Guy::set_anim+0x97a`, theirs `Unit::do_move+0xe84`. `docs/AI.md` §62.
///
/// **11069 → 11590 on item 620, and the frame was a tile pick 110 frames
/// under it.** run155 (`LEADERS=9` over [11030, 11279]) showed the
/// original's head draw on 11069, `Unit::do_move+0xe84 <
/// Unit::do_explore_to`, to be the citizen `1/11`'s grid roll. Its walk
/// was (15, −29) off the original's on every block of the window, so it
/// popped its waypoint a frame late and this crate spent the same roll on
/// 11070. The walk went back to 10959. There `1/11` joined the Mine
/// `1/2018` and took (173, 183), a tile `1/6` already held, where the
/// original took (170, 182). `Unit::do_non_flat_gather` caps a Mine's
/// `dist_mod` of 10 at 3 when its list is under `MTN_TINY_SIZE`, and this
/// list is 46 tiles (`docs/ORDERS.md` §6.4). The move's value diff:
/// run152's 72 list rows and 28 walk rows go from 10959, floor
/// 278/409/412 → 278/309/312 (`run152_s_word_frame_is_widened_whole`).
/// On run155 the word's three rows on 11069..11070 go, and `1/11` agrees
/// on every block, 369/371/897 → 289/291/307
/// (`run155_s_word_frame_is_widened_whole`). No row comes in on either.
/// 11590 is past run155's last block: ours 6 draws against 5, parting at
/// index 0, ours `Guy::set_anim+0x97a < Animal::do_idle+0x19`, theirs
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`.
///
/// **11590 → 11747 on item 629, and the frame was a Merchant's seat 3,900
/// frames under it.** run159 (`LEADERS=9` over [11270, 11899]) showed the
/// extra idle to be gaia's sheep `8/1` arriving from its 11576 wander:
/// straight here in 13 frames, round a waypoint at (28884, 23724) there
/// in 21. The tile search refused its diagonal through (149, 124), one of
/// the four tiles the AI Merchant `1/20` blocked when its unpack ended on
/// 7662. `SpellType::cast_unpack`'s merchant arm snaps the trader onto
/// its tile corner and blocks the two-by-two under it, and this crate
/// had it as a seam, so `1/20` stood (24, 24) off at the unit-cell
/// centre with nothing blocked (`docs/MERCHANT.md` §3.2). The move's
/// value diff (the word's delta, here; its block is the widening's):
/// run159's sheep rows on 11578..11591 go, and so do both Merchants'
/// seats (`1/19` and `1/20`, 22 rows), city `1/2007`'s `filled` and
/// `space[2]`, the leader's `reg_land[11]` and `leftover` food and
/// metal on 11270, and 613's food and metal a unit off from 11272 and
/// 11275; the floor goes 297/391/920 → 270/361/806, and every row that
/// comes in is past 11748 (`run159_s_word_frame_is_widened_whole`).
/// 11747 is inside run159's window: ours 10 draws against 7, parting at
/// index 3, ours `Guy::set_anim+0x97a < do_cast`, theirs
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`.
///
/// **11747 → 13640 on item 642, and the frame was the scout's island,
/// chosen 198 frames under it.** The extra `do_cast` was the AI scout
/// `1/0` boarding: a boat `1/44` was born with it inside, and the
/// original's scout was still walking. Its target parted on 11549. Out of
/// land, it asks `think_civilian_transport` for an unscouted island, and
/// both sides spend the same `think_scout+0x941`. The original sends it to
/// cell (19, 13), on the human's home island, because `Region::go_here`
/// answers bit 2 where an enemy holds a city. This crate read the human's
/// `reg_cities` from a census it never runs (`docs/AI.md` §23.1), saw 0,
/// and sent it to (25, 43). `go_here` now reads other leaders through
/// `Sim::leader_reg_cities`'s recount (`docs/TRANSPORT.md` §9.4). **The
/// move's value diff (the word's delta, here; its block is the
/// widening's):** run159's scout rows go, 47 on 11550 and 20 on
/// 11578..11579. So do the 16 rows new on 11747..11748 and the three
/// one-sided animations there. Both sides board `1/44` for block 11793.
/// The floor goes 267/358/803 → 267/291/296
/// (`run159_s_word_frame_is_widened_whole`). 13640 is past run159's last
/// block and past every East Indies dump on disk. There, ours spends 34
/// draws against 33, parting at index 33: ours has one more
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` after the frame's
/// thirty `Animal::think_bird` draws, and theirs has none.
///
/// **13640 → 15782 on item 643, and the frame was an animation's name,
/// cased differently in two files.** run166 over [13580, 13700) said whose
/// wrap it was: the Galley `1/32`, a Trireme upgraded inside the window,
/// entered `CHAR_DEFAULT` on 13637 with `end_time` 3 here and 20 there,
/// and wrapped again on 13640. `unit_graphics.xml` cites "Galley Default"
/// and `anim_graphics.xml` defines "Galley default". The original resolves
/// the name with `GraphicPieces::decipher_animation@008face0`, a first-match
/// `_wcsicmp`, and this crate's case-sensitive map read a missing slot —
/// 46 of the names the install cites resolve only case-folded
/// (`docs/ANIM.md` §12). **The move's value diff (the word's delta, here;
/// its block is the widening's):** run166's four `1/32` rows and the sheep
/// `8/1`'s go, and the 187 rows the extra draw parted past the word; the
/// floor goes 295/308/495 → 295/307/307
/// (`run166_s_word_frame_is_widened_whole`), nothing parting from the
/// word to the window's end. On the way the sequence parted on 15378, a
/// bare `6c7812` against ours' unnamed draw: the Senate arm's survivor
/// roll in `research_techs`, the same draw, which this crate now names
/// (`sim::ai::ai_research::SITE_GOV_ROLL`). **15782** is past run166 and
/// inside run78's [15700, 15900] (`LEADERS=1`): the original spends three
/// `Guy::init_real+0x52` and a wrap before the bird, the birth of the
/// three-figure unit `1/60` run78 counted, and ours births nothing.
///
/// ~~**15782 is `1/60`'s birth.**~~ **15782 → 15985 on item 706, and the
/// birth was a government patriot.** run78 prints who=1's `gov` −1 → 624,
/// Republic, on block 15783: its Senate finished the research on tick
/// 15782, and `Build::finished` trains the government's patriot there
/// (`docs/TECH.md` §"The government patriot") — The Senator, `1/60`. This
/// crate gained the tech and trained nothing. The item was booked on
/// Great Lakes, whose Despot is the same arm; this map moved with it and
/// was not widened by it. **The new word's delta: ours 5 draws and the
/// original 6, parting at index 4**: ours spends `Unit::think_scout
/// +0x941` where the original spends `Leader::make_stuff+0x63d`. **Past
/// run78** (block 15986 against its last, 15900) and past every East
/// Indies dump on disk: no widening names its block yet.
///
/// ~~**15985 is past every capture.**~~ **15985 → 16683 on item 708, and
/// the frame was the commerce cap's republic term.** run221 over [15894,
/// 16237) said whose draw it was: the original's `make_stuff+0x63d` is its
/// slot loop buying a citizen (`t 50`, cat 5) that `create_units` offered
/// on 15983 and ours never offered. Its first parting is 15977's `rate`,
/// 93 on three goods here against 118, 110 and 100 — `min(cap, income) /
/// 16` — and the cap was who=1's `resource_cap`, 2992 here against 3792 on
/// every capped good: `calc_resource_caps@006ce900` adds
/// `REPUBLIC_COMMERCE_BONUS` (50) for the highest `REPUBLIC_n` held, and
/// who=1 took Republic on 15782 (`docs/AI.md` §72). **The move's value
/// diff (the word's delta, here; its block is the widening's):** the
/// fifteen leader rows under the word and the five caps go, and the 551
/// rows past it (`run221_s_word_frame_is_widened_whole`, floor
/// 285/288/851 → 280/280/290). **The new word's delta: ours 6 draws and
/// the original 7, parting at index 5**: ours spends `Farms::inc_time
/// +0x1ae` where the original spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`: six `Guy::inc_time` wraps there before the farm's
/// draw against ours' five (`1/18` twice, `1/19`, `1/20`, `1/54`), so one
/// figure's wrap is missing here, whose is the capture's to say. ~~**Past
/// run221** (block 16684 against its last, 16236): no widening names its
/// block yet.~~
///
/// **16683 → 16982 on item 752, and the frame was the census's per-city
/// gatherer count.** run227 over [16230, 16935) said whose wrap it was:
/// who=1's citizen `1/46`, idle since 16529 on a 123-frame `CHAR_IDLE`,
/// rolls on the original's 16683. Ours' had left on 16594, when
/// `find_gather_spot` sent it across to the woodcutter `1/2009` of who=1's
/// second city: the crossing rule reads each city's `free + gatherers`,
/// London 14 against 10 here and 12 against 12 there. `plan_strategy`
/// counts a gatherer in its **building's** city — the listing overwrites
/// the found city with the target's `+0x72` at `6babfb` — and this crate
/// counted it in the nearest, so two woodcutters standing nearer London
/// were London's (`docs/AI.md` §73). **The move's value diff (the word's
/// delta, here; its block is the widening's):** the two cities' counts on
/// the window's first block, `1/46`'s 24 rows, `1/2009`'s chain head and
/// `1/54`'s two on the word's block go, and the 554 rows past the word
/// (`run227_s_word_frame_is_widened_whole`, floor 286/333/866 →
/// 284/306/312). **The new word's delta: ours 10 draws and the original
/// 15, parting at index 4**: the original spends `Leader::make_stuff
/// +0x63d`, a bought slot's expiry roll, where ours spends `Animal::do_idle
/// +0x83`. Under it on 16779 who=1's make-list slot 1 reads `val` 22784
/// here against 91136. ~~**Past run227** (block 16983 against its last,
/// 16934): no widening names its block yet.~~
///
/// **16982 → 17189 on item 767, and the frame was the British price of
/// Taxation.** The ×4 on 16779 was one multiplier, `check_income`'s escrow
/// arm: `0x40` when the tech cannot be paid for, `0x100` when it can, on
/// the same 67,200,000 before it. who=1 held 106 food and 76 timber, and
/// this crate priced Taxation at 88 of each. `get_cost` takes
/// `BRITISH_TAXATION_DISCOUNT` (50) off `TAXATION` and the three after it
/// for the British (`docs/AI.md` §74), so the original's price was 44.
/// **The move's value diff (the word's delta, here; its block is the
/// widening's):** `MAKE[1].val` on 16779 goes, and nothing else on run227
/// moves (`run227_s_word_frame_is_widened_whole`, floor 284/306/312 →
/// 284/306/311). **The new word's delta: ours 2 draws and the original 1,
/// parting at index 0**: ours spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`, a blocked stand, where the original spends `<
/// Guy::inc_time+0x271`; the original spends its own stand on 17190. A
/// scratch print named ours' as who=1's `1/55`, blocked by `1/60`.
/// ~~**Past run227** (block 17190 against its last, 16934): no widening
/// names its block yet.~~ run233 over [16929, 17440] widens it
/// (`run233_s_word_frame_is_widened_whole`).
///
/// **17189 → 17403 on item 773, and the frame was `no_danger`'s order
/// arm.** run233 said whose stand it was: `1/55`, half a step ahead from
/// 17182, because the column's `1/58` was not beside it. Tick 17146 gave
/// the column an `ATTACK_TO`, and ours' `1/58` planned its world path
/// north out of the column while the original's went round the west in
/// it. run248 printed the world on 17146, and it agreed; its proxies put
/// the first priced step to part as `1/48`'s, 60 here and 116 there, which
/// is who=1's danger / 8. `astar_path` sets `no_danger` for an
/// `ATTACK_TO` or `GROUP_ATTACK_TO` current order and for gaia, as well
/// as for an attack action, and this crate carried only the last
/// (`docs/PATHFINDER.md` §28). **The move's value diff (the word's delta,
/// here; its block is the widening's):** all 28,828 priced steps of tick
/// 17146 agree (`run248_s_world_at_17146_is_the_original_s`), and every
/// row of `1/55`, `1/57` and `1/58` goes: 22, 13 and 25, with `1/55`'s
/// stand on 17190 on both sides (`run233_s_word_frame_is_widened_whole`,
/// floor 293/363/1,139 → 293/312/1,036). **The new word's delta: ours 7
/// draws and the original 6, parting at index 0**: ours spends
/// `Unit::do_move+0xe84` where the original spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. Under it on 17403, `1/60` walks under an
/// `ATTACK_TO` there and a `GROUP_ATTACK_TO` here, to another spot, and
/// `1/67`..`1/69` part on `group` from 17363. It is inside run233, and
/// the widening pins its block, 17404.
///
/// **17403 → 17501 on item 800, and the frame was the anchor's sort.**
/// On tick 17402 army 1's siege arm built its sub-group of the anchor
/// `1/60` alone, and ours sorted the **army's** list `[60, 69]` — the
/// squad's tail without its captain — re-seated the squad and laid the
/// whole army out as the sub-group, so `1/60` stood under a
/// `GROUP_ATTACK_TO` of four. `Group::sort` runs on the stack group
/// (`docs/GROUPS.md` §27). **The move's value diff (the word's delta,
/// here; its block, 17404, is run233's widening's):** on block 17403
/// `1/60` holds `ATTACK_TO` (2) to (38136, 42024) on both sides, against
/// ours' 21 to (37992, 41784) before; army 1's list is `[60, 69]` on both
/// sides, against `[60, 67, 68, 69]` here before; the window's floor goes
/// 293/312/324/1,036 → 293/312/324/446. **The new word's delta: ours 13
/// draws and the original 11, parting at index 3**: ours spends
/// `Guy::set_anim+0x97a < Guy::move+0x19f` — `1/57`'s walk step, by a
/// scratch print — where the original spends `< Unit::do_idle+0x7d`.
/// Past run233's last block (17440); run251 widens its block, 17502.
///
/// **17501 → 18182 on item 811, and the frame was army 0's retarget
/// tick, 17404.** `do_marching`'s retarget arm forms the army itself and
/// the dispatch forms it again (`docs/ARMY.md` §21), so the original moved
/// the group twice and the second move's `get_loc` planned the leader
/// `1/48` from (29833, 37525), cell (38, 48). **The move's value diff (the
/// word's delta, here; its block, 17405, is run233's widening's):** on
/// block 17405 `1/48`'s chain is 9 legs on both sides, its first leg
/// (29688, 38232) against ours' 39000 before, and `1/49`, `1/53`, `1/55`,
/// `1/57` and `1/58` agree on their slot waypoints and headings; the
/// order's `group.id` reads 17404001 against 17410801 — `order_num` now
/// agrees, the pool id is 689's. run251's eleven rows under 17501 are gone.
/// **The new word's delta: ours 9 draws and the original 11, parting at
/// index 0**: ours spends `Leader::make_stuff+0x221` where the original
/// spends `Leader::use_market+0x1ed`. Past run251's last block (17752);
/// run253 widens its block, 18183.
///
/// **18182 → 18938 on item 822, and the frame was the Civic epoch's
/// border fix on tick 18032.** A fix zeroes every leader's
/// `reg_known_rares` at the next `check_borders`, so the original's
/// recompute on 18071 summed 0 and its Merchant arm was shut on tick
/// 18180 (`docs/AI.md` §76). **The move's value diff (the word's delta,
/// here; its block, 18183, is run253's widening's):** who=1's
/// `known_rares` on block 18177 read 3 here against 0 there and now 0 on
/// both; on 18181 `MAKE[0]` read (61, cat 4, val 952,380) here against
/// (590, cat 8, val 22,784) there and `MAKE[4]` the Merchant against the
/// fresh slot, and both now agree in every field but `city`; run253's
/// floor goes 310/18/327/977 → 309/4/313/319. **The new word's delta:
/// ours 7 draws and the original 4, parting at index 1**: ours spends
/// `Unit::do_guard+0x8fb` where the original spends
/// `Guy::set_anim+0x104b`. Past run253's last block (18433); run257
/// widens its block, 18939.
///
/// **18938 → 18999 on item 829, and the frame was army 1's close on tick
/// 18682**, in the gap no dump compares. `Army::close@006f8ea0` sets the
/// group's `army` to −1 and keeps its record, index and list in the pool
/// (`docs/ARMY.md` §22). This crate dropped the group, so on 18692 the
/// wagon's new army took its slot and cleared the escort's pointers.
/// **The move's value diff (the word's delta, here; its block, 18939, and
/// run257's first block are `run257_s_word_frame_is_widened_whole`'s):**
/// on block 18933 `1/67`..`1/72`'s `group` read −1 here against 71 there
/// and now 72 against 71, the old group holding `[69, 72]` on both sides
/// (the pool id is 689's); on 18939 `1/67`, `1/68`, `1/70` and `1/71` held
/// `order:kind` 12 (`GUARD`, one order, stopped) here against 2 (the
/// guard's `ATTACK_TO` leg) there, and now agree in every field: the leg
/// no longer ends on a hard collision with `1/69`, a group-mate. **The new
/// word's delta: ours 7 draws and the original 6, parting at index 4**:
/// ours spends a fifth `Guy::set_anim+0x97a < Guy::inc_time+0x271` (`1/69`'s)
/// where the original spends `Guy::set_anim+0x104b`. Inside run257; its
/// block 19000 is widened there.
///
/// **18999 → 19182 on item 837, and the frame was the word's own.** Of
/// the five figures that wrap their idle on 18999 — `1/19`, `1/20`,
/// `1/29`, `1/67`, `1/69`, all five on both sides — `1/67` holds a
/// suspended search, and `Guy::set_anim`'s roll is `openlist == 0 ? rand
/// % 100 : CHAR_DEFAULT` (`5dac5f`): the original's wrap takes `DEFAULT`
/// with no draw (`docs/ANIM.md` §14). This crate kept the stash since
/// 2026-09-17 and its idle roll never read it. **The move's value diff
/// (the word's delta, here; its block, 19000, is
/// `run257_s_word_frame_is_widened_whole`'s):** on 18999 the draws went
/// 7 against 6 → 6 against 6, and on block 19000 `1/67` reads `start_dist`
/// 480, `collide` 31 and `collide_frame` 18969 on both sides, the one
/// suspended unit of the five, with guy 0 at `cur_anim` 0, `cur_time` 0,
/// `end_time` 31, `last_time` −1 on both; on 19002 `1/9`'s `cur_anim`
/// 36 → 8 was the original's alone and is now both sides'. **The new
/// word's delta: ours 14 draws and the original 5, parting at index 0**:
/// ours spends `Leader::use_market+0x1ed` (two), `produce_building+0x1805`
/// (three) and `make_stuff+0x221` (three) where the original spends its
/// first `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Inside run257; its
/// block 19183 is widened there, six blocks from the capture's end.
///
/// **19182 → 19413 on item 839, and the frame was 19176's purchase.**
/// who=1, British, took Taxation on tick 17183, and `Leader::calc_gather`
/// scales `TERRITORY_TAXES[level]` by `(BRITISH_TAXATION + 100) / 100`
/// for the British: the original's wealth rate rose 992 → 1380 there,
/// ours 992 → 1234, one tax of 146 sixteenths short (305 of 1669 tiles
/// at 50%; `docs/ECONOMY.md` §16). The purse that followed bought the
/// original a hundred food in the gap 18685..18932 and bought ours a
/// hundred timber on tick 19176, for 135 of a purse of 150, where the
/// original's held 67. **The move's value diff (the word's delta, here;
/// its blocks are `run257_s_word_frame_is_widened_whole`'s):** on block
/// 19177 who=1's `bucket[1:timber]` went 149 against 49 → 49 on both and
/// `bucket[2:wealth]` 15 against 67 → 67 on both; on 19182 `MAKE[0].val`
/// 1531 against 0 → 0 on both and `MAKE[1].t` 427 against 528 → 528 on
/// both; the draws on 19182 went 14 against 5 → 5 against 5. **The new
/// word's delta: ours 5 draws and the original 6, parting at index 3**:
/// the original spends `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
/// Guy::turn_towards+0x69` where ours spends its next `Guy::set_anim+0x97a
/// < Guy::inc_time+0x271`. Past run257's end; run269 was taken for it and
/// its block 19414 is widened there.
///
/// **19413 → 19509 on item 850, and the frame was 19413's cast.** `1/77`,
/// a Merchant walking to the shore, casts its barge `1/78` in its own
/// work on tick 19413 and is cargo by the work's end. `Unit::process@
/// 00610bc0` runs `Guy::process` on every figure after the work under the
/// entry's `inside_up < 0` test alone, so the original's figures take
/// their frame once more: the second, standing on its `des`, writes
/// `last_speed` 0 and turns to `des_angle` (`Guy::turn_towards`, the
/// draw). Ours gave that frame to an aircraft alone (`docs/ANIM.md` §15).
/// **The move's value diff (the word's delta, here; its block is
/// `run269_s_word_frame_is_widened_whole`'s):** on block 19414 `1/77`'s
/// `g.angle[1]` went −541917184 against −901447680 → −901447680 on both,
/// `g.avg_speed[0]` 15 against 11 → 11, `g.avg_speed[1]` 16 against 12 →
/// 12 and `g.last_speed[1]` 1 against 0 → 0; the draws on 19413 went 5
/// against 6 → 6 against 6. **The new word's delta: ours 10 draws and the
/// original 9, parting at index 3**: ours spends `1/71`'s
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` where the original spends
/// its next `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Inside run269;
/// its block 19510 is widened there.
///
/// **19509 → 20007 on item 857, and the frame was 19498's blocker probe.**
/// `1/71`, its search suspended behind `1/75`, probes `coll` on the fifth
/// frame after the collision. `Unit::do_move@005f7b30` calls
/// `detect_unit_collision(coll, quick 1, boats 1, 0, nocoll 0, top_only 1)`
/// at `005f7dab`: the quick form, so `1/75`'s north-east corner on the
/// cell counts and nothing is written. Ours asked the full form, whose
/// corner rule let the two pass and cleared `collide_o` (`docs/COLLISION.md`
/// §18). **The move's value diff (the word's delta, here; its blocks are
/// `run269_s_word_frame_is_widened_whole`'s):** on block 19499 `1/71`'s
/// `collide` went 0 against 11 → 11 on both, `collide_o` −1 against 75 →
/// 75 and `collide_who` −1 against 1 → 1; on 19500 its `pos` (36866,
/// 41713) against (36888, 41736) → (36888, 41736) on both; the draws on
/// 19509 went 10 against 9 → 9 against 9. **Then 19606, one draw against
/// the same draw:** the trace printed `Unit::do_guard+0x8fb`, `1/64`'s
/// `retry` roll, bare as `5e656b`; its guard's `retry` reads 8 on block
/// 19607 on both sides, and `trace::SITES` names it now. **The new word's
/// delta: ours 8 draws and the original 7, parting at index 0**: ours
/// spends `1/67`'s `Guy::set_anim+0x97a < Unit::move_step+0x823`, a blocked
/// step's idle, where the original spends its first `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. Past run269's end (19664); run277 was taken for
/// it.
///
/// **20007 → 20782 on item 880, and the frame was tick 20000's push.**
/// `Group::kill` clears a pool record its last member leaves, and an
/// army's group is its slot's record (`Army::add_unit`'s `push_group`),
/// so the slot records' history is the original's and 865's kept fields
/// (`copy_group` leaves `facing` and `order_num`) land (`docs/GROUPS.md`
/// §30). **The move's value diff (the word's delta, here; its blocks are
/// `run277_s_word_frame_is_widened_whole`'s):** on block 20002 slot 69
/// reads `order_num` 6 and `facing` 1 on both sides (ours was 1 and 0),
/// and `1/64`..`1/66`'s orders' `facing` 0 on both (ours was 1); the draws
/// on 20007 went 8 against 7 → 7 against 7. **The new word's delta: ours
/// 8 draws and the original 1, parting at index 0**: ours spends
/// `Leader::use_market+0x1ed` where the original spends
/// `Farms::inc_time+0x1ae`. Past run277's end (20258); run289 was taken for
/// it, and `run289_s_word_frame_is_widened_whole` widens its block 20783.
///
/// **20782 → 23182 on item 890, and the frame was 20781's wonder price.**
/// `get_cost`'s wonder arm counts every wonder the leader holds or has a
/// site of, not the type's own (`docs/COSTS.md`, "A wonder is ramped by
/// every wonder"; `docs/AI.md` §77), so who=1's Pyramids site `1/2029`
/// prices the Mausoleum and the Colossus at 260 wealth against a purse of
/// 208 and `check_income` answers 0. **The move's value diff (the word's
/// delta, here; its block is `run289_s_word_frame_is_widened_whole`'s):**
/// on block 20782 who=1's `MAKE[0]`, `[1]` and `[8]` `val` went 486, 398
/// and 486 against 0 → 0 on both sides, the Mausoleum's price `[0, 200,
/// 200]` → `[0, 260, 260]` and the Colossus's `[200, 0, 200]` → `[260, 0,
/// 260]` (the original prints no price; its `check_income` of 0 says it is
/// over 208); the draws on 20782 went 8 against 1 → 1 against 1. **The new
/// word's delta: ours 49 draws and the original 48, parting at index 46**:
/// ours spends `Leader::produce_building+0x1805`, a placement's jitter,
/// where the original spends `Leader::make_stuff+0x63d`. Past run289's end
/// (21045) and below run96's start (23960); run299 was taken for it.
///
/// **23182 → 23420 on item 904, and the frame was a rock cell.** Slot 4's
/// Farm jitter at corner (184, 196) tried (35904, 38208), whose tile
/// (188, 200) is on cell (47, 50), flags `ROCK | OIL`; `blocked_tcoord`
/// refuses a non-oil type a rock cell (`006370b2`) and this crate did not
/// (`docs/AI.md` §78). **The move's value diff (the word's delta, here;
/// its block is `run299_s_word_frame_is_widened_whole`'s):** on block 23183
/// who=1's `MAKE[4].t` went 417 against −1 → −1 on both sides, `1/79`'s
/// `g.cur_anim[0]` 3 against 1 and `g.end_time[0]` 42 against 58 → 1 and
/// 58 on both; the draws on 23182 went 49 against 48 → 48 against 48.
/// **The new word's delta: ours 7 draws and the original 31, parting at
/// index 0**: ours spends `Unit::do_guard+0x8fb` where the original spends
/// `Farms::add_animals+0x92`, a pasture's five animals. Inside run299's
/// window (block 23421), so the same test widens it.
///
/// ~~**23420 is a pasture's five animals.**~~ **Item 919 moved it 23420 →
/// 24000, the capture's own end, and the frame was 23182's farm type.**
/// `get_nearest_farm_type` reaches `find_any_building`, which keeps a
/// building only when `WallData::is_started` answers (`flags & 2`), so
/// `1/2032`, placed on 23182 beside the bare site `1/2031`, finds no
/// neighbour and is Norwich's `others == crops == 3` pasture; this crate
/// found `1/2031` and copied its crop (`docs/AI.md` §79). **The move's
/// value diff (the word's delta, here; its block is
/// `run299_s_word_frame_is_widened_whole`'s):** on block 23421 `1/78`'s
/// `guard.retry` went 8 against 6 → 6 on both, `1/80`'s `g.cur_anim[0]` 1
/// against 0 and `g.end_time[0]` 58 against 31 → 0 and 31 on both; the
/// draws on 23420 went 7 against 31 → 31 against 31, and the five coins
/// read 63335, 19739, 17423, 20547 and 9655 on both sides, five pigs.
/// **The new word's delta: none** — ours and the original spend the same
/// draws on every frame of run54's trace, 0..23999, and the word is the
/// trace's last frame. At the end block, 24001, every one of the 89 units
/// the endpoint compares stands where the original's does (`ENDPOINTS`:
/// 36 off → 0). `run96_s_word_frame_is_widened_whole` widens run96, the
/// last blocks any dump holds (the widening test), and
/// `run299_s_word_frame_is_widened_whole` keeps the move's value diff.
pub(crate) const LONG_WORD_EAST_INDIES: i64 = 24_000;

/// **The third map's long word** (DECISIONS 54 §3, item 1066): run383,
/// Great Sahara's draw stream to 24,000 at `cover=0`, walked from its own
/// start with run381's `DUMP_ALL` head (`diff::third`).
///
/// **8 → 12783 on item 1133, and the mechanism was the setup's birth**
/// (`docs/COLLISION.md` §20, `docs/AI.md` §88): a starting citizen is born
/// at its building's point and `Unit::come_out` clears the birth disc behind
/// it, so the AI camp `1/2001`'s second citizen `1/2` left a hole in `1/1`'s
/// block. **The word's delta**: on frame 8 ours 6 draws against 7, at index
/// 0 theirs `Guy::set_anim+0x97a < Unit::move_step+0x823` and ours
/// `Farms::inc_time+0x1ae` → 7 against 7. The value diff is run382's block
/// 6 (`run382_s_word_frame_is_widened_whole`): `1/2`'s `collide` 1 against
/// 0, `dest` (38232, 16056) against (38328, 15768) and `path.length` 1
/// against 2 → the original's on both. run382 now walks all 1,850 frames
/// (6/5 → 1850/1850). **The new word's delta**: frame 12783, ours 12 draws
/// against 11, at index 9 ours `Leader::make_stuff+0x63d` and theirs
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`.
///
/// **12783 → 13182 on item 1147, and the mechanism was the AI's Peacocks**
/// (`docs/AI.md` §91, `docs/ECONOMY.md` "What an owned rare does"): the
/// rare mask's change recomputes the pop cap, and the cap takes a tenth for
/// Peacocks, which the AI's merchant `1/18` holds. **The word's delta**: on
/// frame 12783 ours 12 draws against 11, eight `Leader::make_stuff+0x63d`
/// against seven → 11 against 11. The value diff is run416's block 12780
/// (`run416_s_word_frame_is_widened_whole`): who=1's `pop_cap` 50 against
/// 55, so the Mercenaries offer's `cap × 5 / 6 < effective_pop` read 41 <
/// 44 and took `×20`, and `MAKE[1].val` 9999999 against 1632000 → the
/// original's on both. **The new word's delta**: frame 13182, ours 9 draws
/// against 8, at index 3 ours `Leader::make_stuff+0x63d` and theirs
/// `GameAccess::rnd+0x20 < Unit::do_job+0x67`, widened on run417.
///
/// **13182 → 14587 on item 1163, and the mechanism was Wine's research
/// discount** (`docs/AI.md` §94, `docs/COSTS.md` "Researching an upgrade"):
/// `get_cost`'s research arm takes `WINE_UNIT_UPGRADES` off, and the AI
/// holds Wine. **The word's delta**: on frame 13182 ours 9 draws against
/// 8, one `Leader::make_stuff+0x63d` more → 8 against 8. The value diff is
/// run416's block 12784 (`run416_s_word_frame_is_widened_whole`): `1/2014`'s
/// Militia research `queue[0].cost[0]`/`[1]` 80/80 against 64/64 → 64/64,
/// and the food bucket 16 short with it, which had priced the Slingers out
/// of 13180's make list. **The new word's delta**: frame 14587, ours 9 draws
/// against 10, at index 3 ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`
/// and theirs `Guy::set_anim+0x97a < Unit::move_step+0x823`, widened on
/// run418.
///
/// **14587 → 15586 on item 1171, and the mechanism was `Group::kill`'s
/// array shift** (`docs/AI.md` §97, `docs/GROUPS.md` §30.3): `push_group`'s
/// walk took the leaving squads out of an army group's list and left its
/// `off`/`curr`/`angles` behind, so a member that stayed read another's
/// slot. **The word's delta**: on frame 14587 ours 9 draws against 10, one
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` fewer (`1/52`'s stop on
/// `1/30`) → 10 against 10. The value diff is run418's block 14587
/// (`run418_s_word_frame_is_widened_whole`): group 64's `curr[4]`
/// (−173, −16) against (68, 126) → (68, 126), and `1/52`'s `pos`
/// (28637, 20233) against (28623, 20241) → the original's. **The new
/// word's delta**: frame 15586, ours 7 draws against 6, at index 3 ours
/// `Guy::set_anim+0xf2f < Guy::move+0x166` and theirs `Guy::set_anim+0x97a
/// < Guy::inc_time+0x271`, widened on run426.
///
/// **15586 → 15982 on item 1177, and the mechanism was the building arm's
/// `find_collision`** (`docs/COMBAT.md` §65.8): `do_move` ends a ranged
/// chase on a building only when no other unit stands in the chaser's
/// block, and ours never asked. **The word's delta**: on frame 15586 ours
/// 7 draws against 6, one `Guy::set_anim+0xf2f < Guy::move+0x166` more
/// (`1/29`'s arrival a frame early) → 6 against 6. The value diff is
/// run426's block 15585 (`run426_s_word_frame_is_widened_whole`): `1/29`'s
/// `order:kind` 10 against 1 → 1, and its `pos` (7292,27822) against
/// (7269,27840) → the original's. **The new word's delta**: frame 15982,
/// ours 17 draws against 16, at index 0 ours `Leader::use_market+0x1ed`
/// and theirs `Leader::produce_building+0x1805`, widened on run428.
///
/// **15982 → 16681 on item 1189, and the mechanism was the Spice route**
/// (`docs/CARAVAN.md` §4): `Caravan::trade_value` scales a route by
/// `SPICE_CARAVAN_INCOME` when the computing city's owner holds Spice, and
/// ours never read the rare. who=1's route read 22 against 26 from frame
/// 14660, its wealth fell behind, and on 15982 `use_market`'s need for two
/// Senates found 96 wealth against 104 and sold. **The word's delta**: on
/// frame 15982 ours 17 draws against 16, one `Leader::use_market+0x1ed`
/// more → 16 against 16. The value diff is run418's block 14661
/// (`run418_s_word_frame_is_widened_whole`): `1/2000` and `1/2007`'s
/// `trade_val` 176 against 208 → 208; and on run428's block 15977 who=1's
/// `bucket[2:wealth]` 96 against 103 → 103. **The new word's delta**:
/// frame 16681, ours 11 draws against 8, at index 4 ours `Guy::set_anim+
/// 0xf2f < Guy::inc_time+0x271` and theirs `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`, widened on run442.
///
/// **16681 → 17623 on item 1194, and the mechanism was the Javelineers'
/// release node** (`docs/COMBAT.md` §70.2): `launch::BAYS` had no row for
/// piece 33, so every javelin left the unit's own square and flew one
/// frame long, and on 16680 the human's Farm `0/2004` outlived the round
/// that killed it in the original. **The word's delta**: on frame 16681
/// ours 11 draws against 8, `1/30`'s `Guy::set_anim+0xf2f` and its round's
/// `Ammo::init+0xcd9`/`+0xd0b` more → 8 against 8. The value diff is
/// run442's block 16681 (`run442_s_word_frame_is_widened_whole`): the
/// Farm's `build:extra` "this crate holds it alone" → gone on both sides,
/// and on 16682 `1/28`'s `order:kind` 10 against 19 → 19; and run428's
/// block 15978, the Farm's `damage` 130 against 134 → 134. **The new
/// word's delta**: frame 17623, ours 7 draws against 8, at index 2 ours
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` and theirs
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d`, widened on run449.
///
/// **17623 → 24000 on item 1206, the trace's own end, and the mechanism
/// was `refresh_group_order`'s tail** (`docs/GROUPS.md` §6.8): the member
/// that takes a formation over re-turns the slot table through
/// `update_positions` whole (`713b94`), waypoint arm included, and ours
/// turned it by the member's heading. On 17493 `1/51` left army group 64
/// and `1/62` took it over standing, 2.5° between its heading and its
/// waypoint's bearing, and who=1's soldiers walked to slots that far off
/// for 130 frames. **The word's delta**: on frame 17623 ours 7 draws
/// against 8, one `Guy::set_anim+0x97a < Unit::do_idle+0x7d` fewer → 8
/// against 8. The value diff is run457's block 17493
/// (`run457_s_gap_is_widened_whole`): group 64's `curr[8]` (627, −793)
/// against (661, −765) → the original's, and all fifteen slots with it;
/// and run449's block 17618, `1/52`'s `pos` (28322, 20471) against
/// (28344, 20484) → the original's, 1,352 keys → 157, every one on the
/// first block. **The new word's delta: none** — ours and the original
/// spend the same draws on every frame of run383's trace, 0..23999, and
/// the word is the trace's last frame. At the end block, 24001, every one
/// of the 88 units the endpoint compares stands where the original's does
/// (`ENDPOINTS`' Great Sahara row: 0 off, 0 unlinked, 0 extra).
/// `run458_s_word_frame_is_widened_whole` widens run458, the game's last
/// blocks.
pub(crate) const LONG_WORD_GREAT_SAHARA: i64 = 24_000;

/// **The second pair's East Indies word** (DECISIONS 53 §2, item 971):
/// run346, run54's game with the lobby at Toughest, walked from its own
/// start dump by `diff::second`.
///
/// **0 on the capture**: the original spent 182 draws on frame 0 against
/// this crate's 175, parting at index 24 — `Unit::think_spellcaster+0x413
/// < Unit::think_scout+0x7c`, the special arm's coin, which a computer's
/// caster scout throws from difficulty 2 up and no Easiest capture ever
/// reached (`docs/AI.md` §80.5).
///
/// **0 → 10 on item 971**, the coin built (`sim::units::think::spellcaster`). **The
/// move's value diff (the word's delta, here; its block is
/// `run349_s_word_frame_is_widened_whole`'s):** on block 1 the AI scout
/// `1/0`'s `orders_x`/`orders_y` went 41976/36600 against 35832/42744 →
/// 35832/42744 on both, its path 9 slots against 3 → 3, and all 28 of its
/// rows on blocks 1..3 closed (the next parts on block 97); frame 0's draws
/// went 175 against 182 → 182 against 182. **The new word's delta: ours
/// 197 draws and the original 188 on frame 10, parting at index 183**:
/// ours spends `PathFinder::calc_road_cost+0x46` where the original spends
/// `Farms::inc_time+0x1ae`. Inside run349's window (block 11), where no
/// row first parts on blocks 4..25.
///
/// **10 → 1576 on item 979**, a harness fix (`diff::setup::same_lobby`,
/// `docs/AI.md` §81): the walk had installed run38's frame words — an
/// Easiest game's — over this Toughest one. **The move's value diff (the
/// word's delta, here; its block is `run349_s_word_frame_is_widened_whole`'s):**
/// on run349 the keys parted went 576 → 72; block 1's 46 gaia `cur_anim`
/// rows and `1/1`'s `g.end_time[0]` 232 against 33 closed (they were
/// run38's clocks), and the AI scout `1/0`'s `orders_x` 38136 against
/// 41976 on block 97 closed with no scout row parting on blocks 1..250.
/// **The new word's delta: ours 272 draws and the original 216 on frame
/// 1576, parting at index 192**: ours spends
/// `Build::find_gather_tiles+0x10a` where the original spends
/// `Animal::think_bird+0x82`. **The lower word of the pair again.**
///
/// **1576 → 5606 on item 989** (`docs/AI.md` §82, `docs/ECONOMY.md` §17):
/// `Build::close` gives a closed camp's ground back. **The move's value
/// diff (the word's delta, here; its block is
/// `run352_s_word_frame_is_widened_whole`'s):** `place_woodcutter` places
/// a camp at (38016, 36480) on frame 976 and destroys it the same frame;
/// its 48 tiles stayed marked here, so on 1576 the re-placed camp `1/2009`
/// went to (31680, 34752) with 62 tiles — 248 `find_gather_tiles+0x10a`
/// draws against 192 — and now lands on (38016, 36480) with the original's
/// 48; frame 1576's draws went 272 against 216 → 216 against 216. On
/// run352 the keys parted went 573 → 90: block 1577's 115 (the camp's
/// tiles, damage 1 against 0 and city −1 against 1, which were this
/// crate's dead frame-976 site linked by number, and citizen `1/2`'s
/// `orders_x` 31944 against 37752) all closed, and block 1571's capital
/// `2000` `ter[1]` 0 against 2 with them. **The new word's delta: ours 4
/// draws and the original 5 on frame 5606, parting at index 0**: ours
/// spends `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the original
/// spends `Unit::do_move+0xe84`. **Now the higher word of the pair**
/// (Great Lakes' is 4555); widened on run357
/// (`run357_s_word_frame_is_widened_whole`).
///
/// **5606 → 5773 on item 1106** (`docs/AI.md` §84): a border fix reaches
/// the map at the daemon's 256 cells a frame (`sim::territory::border_pass`), and a
/// city counts in its region's `reg_cities` on the frame `City::init` makes
/// it. **The move's value diff (the word's delta, here; its block is
/// `run357_s_word_frame_is_widened_whole`'s):** the AI citizen `1/14`
/// finishes the city `1/2017` on tick 5517 on both sides; ours had seated
/// it in pool group 67 on 5518 with its colonist move to (29568, 23424),
/// where the original's group is stamped 5521 with (30336, 24960) — run407's
/// packet reads its cell (48, 29) unowned and every region's index 0 on
/// logger frame 5518, and the pass reaches the cell on 5521. On run357's
/// block 5601 the keys went 172 → 139 and none arrived: `1/14`'s 27 rows
/// (`pos` (36525, 23051) against (36908, 23630), `order:move.y` 23304
/// against 23352), group 67's four (`ox` 29568 against 30336, `stamp` 5518
/// against 5521), who=0's `gather_stamp` 5520 against 5528 (a region's
/// completion raises the economy flag) and `1/2017`'s `city:peasant_dist`
/// 2 against 1. Blocks 5605 and 5607 part on nothing: `1/14`'s
/// `order:move.dest` and `path[2].to` rows are gone. Frame 5606's draws went 4 against 5 →
/// agreeing. **The new word's delta: ours 4 draws and the original 3,209
/// on frame 5773, parting at index 0**: ours spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` where the original spends
/// `PathFinder::calc_road_cost+0x46`. Inside run357's window (block 5774,
/// 173 blocks after its first and 83 before its last), where the Caravan
/// `1/33`, trained on 5772, holds a route of two orders there and none
/// here.
///
/// **5773 → 5975 on item 1115** (`docs/AI.md` §85, `docs/CARAVAN.md` §11):
/// `do_trade`'s region tests forgive a difference when the caravan
/// `can_transport` (5773 → 5776), and `calc_road_cost` charges the sea only
/// on the step off land (5776 → 5975). **The move's value diff (the word's
/// delta, here; its block is `run357_s_word_frame_is_widened_whole`'s):**
/// on run357's block 5774 `1/33`'s `orders.len` 0 against 2 closed with its
/// route, `1/2017`'s and `1/2000`'s `city:vans.length`; its `order:flags` 4
/// against 0 (5773) and `order:move.angle`/`dest_angle` 1073741824 against
/// 546111488 (5774) closed with the trade order's bit and the bearing; the
/// window's keys went 472 → 167. run413's packet at logger 5776 holds the
/// original's parked search equal to ours, 1,437 nodes against 1,437. Frame
/// 5773's draws went 4 against 3,209 → agreeing, and the search's sixteen
/// frames to 5788 agree. **The new word's delta: ours 63 draws and the
/// original 61 on frame 5975, parting at index 49**: ours spends
/// `Unit::think_scout+0xaba` where the original spends
/// `Guy::init_real+0x52`. The AI sea scout `1/35`'s region scan accepts 46
/// cells here against 45 there; past run357's window, widened on run414
/// (`run414_s_word_frame_is_widened_whole`, block 5976).
///
/// **5975 → 6151 on item 1120** (`docs/VISION.md` §11, `docs/AI.md` §86):
/// `cast_transport`'s `set_new_location(boat, x, y, 1, 1)` crosses a
/// half-cell onto the water and throws the barge's whole disc at the spot.
/// **The move's value diff (the word's delta, here; its block is
/// `run414_s_word_frame_is_widened_whole`'s):** no dump prints fog, so the
/// value is run415's packet at logger 5975 — `seen2` on half-cells (90, 80)
/// and (91, 81) ours 0 against 2 and (45, 73) ours 0 against 2 → all
/// 14,400 half-cells agreeing after tick 5974, and run413's at 5776
/// agreeing (`run413_s_and_run415_s_fog_grids_are_ours`). The sea scout
/// `1/35`'s scan accepts 45 cells to 45, and block 5976's newborn `1/40`'s
/// three `g.cur_time` rows (ours 1 against 0) closed; run414's keys went
/// 675 → 327. Frame 5975's draws went 63 against 61 → agreeing. **The new
/// word's delta: ours 9 draws and the original 8 on frame 6151, parting at
/// index 0**: ours spends `Guy::set_anim+0x97a < Unit::move_step+0x823`
/// where the original spends `Guy::set_anim+0x97a <
/// Unit::do_non_flat_gather+0x10f`. Inside run414 (block 6152, 182 blocks
/// after its first and 74 before its last), where the Caravan `1/15`
/// stands against `1/33` here and walks on there.
///
/// **6151 → 6321 on item 1127** (`docs/COLLISION.md` §19, `docs/AI.md`
/// §87): `detect_unit_collision`'s first soft row — both actions
/// `TRADE_ROUTE`, both fronts a move — lets one caravan step through
/// another. **The move's value diff (the word's delta, here; its block is
/// `run414_s_word_frame_is_widened_whole`'s):** on block 6152 the Caravan
/// `1/15`'s `pos` ours (35597,37251) against (35617,37267), `collide_o` 33
/// against -1, `half_step` 0 against 1 and its three figures' `stopped` 1
/// against 0 → all 35 of its rows agreeing; run414's keys went 327 → 176,
/// and none parts earlier than before. Frame 6151's draws went 9 against 8
/// → agreeing. **The new word's delta: ours 9 draws and the original 8 on
/// frame 6321, parting at index 2**: ours spends `Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d` where the original spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. Past run414's window, widened on run419
/// (`run419_s_word_frame_is_widened_whole`, block 6322).
///
/// **6321 → 6609 on item 1143** (`docs/ORDERS.md` §4.4, `docs/AI.md` §90):
/// the waypoint take's region check — a final waypoint in another tile
/// region than the unit's is re-pushed with `flags | 4` — lets the barge
/// `1/42` keep its goal ashore rather than `find_path` pulling it back to
/// the water. **The move's value diff (the word's delta, here; its block is
/// `run419_s_word_frame_is_widened_whole`'s):** on run419's first block
/// 6316 the barge's `pos` ours (38028,11677) against (38016,11689) →
/// agreeing, its leg (38028,11542) `flags 1` against (38016,11136) `flags 5`
/// → agreeing; on 6321 its `orders.len` 0 against 1 → agreeing; on 6322
/// `1/32`'s `inside` 42 against -1 and `pos` (37976,15372) against
/// (38040,11400) → agreeing, and the barge closed on both sides. run419's
/// first block went 169 → 160 keys, the window's 992 → 317. Frame 6321's
/// draws went 9 against 8 → agreeing. **The new word's delta: ours 9 draws
/// and the original 7 on frame 6609, parting at index 2**: ours spends
/// `Animal::do_idle+0x83` where the original spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`. Past run419's window, widened on run420
/// (`run420_s_word_frame_is_widened_whole`, block 6610).
///
/// **6609 → 6743 on item 1156** (`docs/SCOUT.md` §8.1, `docs/AI.md` §93):
/// `find_unit_ordered` measures a sibling's `orders_x`/`orders_y`, not its
/// body (`0065be35`), so the citizen `1/28`'s region scan on 6576 counts
/// `1/22` by its walk's end (27384,25080), rejects cell (37,32) and takes
/// (34,29). **The
/// move's value diff (the word's delta, here; its block is
/// `run420_s_word_frame_is_widened_whole`'s):** on run420's first block
/// 6604 `1/28`'s `pos` ours (29017,24361) against (28893,24233) → agreeing,
/// its move's `angle` -969342976 against -1046609920 → agreeing, and group
/// 65's `o_angle` with it; on 6610 its `collide_o` -1 against 3 → agreeing,
/// and on 6611 the animal `8/3`'s `pos` (28661,24120) against (28680,24120)
/// → agreeing. run420's first block went 263 → 249 keys, the window's
/// 1444 → 963. Frame 6609's draws went 9 against 7 → agreeing. **The new
/// word's delta: ours 4 draws and the original 8 on frame 6743, parting at
/// index 2**: ours spends `Guy::set_anim+0x104b` where the original spends
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Inside run420's window
/// (block 6744, 140 blocks after its first and 116 before its last).
///
/// **6743 → 7382 on item 1164** (`docs/TRANSPORT.md` §6.4, `docs/AI.md`
/// §95): a passenger comes ashore at the `avg_speed` it boarded with —
/// `Guy +0x84` has no writer in either `set_new_location` — and a computer
/// player's takes `come_out`'s tail `update_action` from the spot
/// (`618813`..`618836`). **The move's value diff (the word's delta, here;
/// its block is `run420_s_word_frame_is_widened_whole`'s):** on run420's
/// block 6735 the AI merchant `1/33`'s `g.avg_speed[0..2]` ours 0 against
/// 12 → agreeing, and its `orders_x/y` (37439,33407) against (38952,24840)
/// → agreeing; on 6736 its guys' `angle` -120852736 against 93895616 →
/// agreeing; on 6743 its `pos` (38944,24864) against (38952,24840) →
/// agreeing, the original still turning to face its path. The window's
/// keys went 963 → 303. Frame 6743's draws went 4 against 8 → agreeing.
/// **The new word's delta: ours 15 draws and the original 9 on frame 7382,
/// parting at index 0**: ours spends `Leader::use_market+0x1ed` where the
/// original spends `Leader::make_stuff+0x221`. Past run420's window (its
/// last block 6860), widened on run425 (block 7383).
///
/// **7382 → 7512 on item 1174** (`docs/AI.md` §98): `gain_tech`'s
/// buildings cascade runs `check_upgrade` on every city when the gain is a
/// prerequisite of the Large City (`0x6dec2f`), and `do_gather` feeds the
/// escrow the producers then draw on (`006ce450`'s tail; `Build::queue_up`'s
/// `pay_cost(…, escrow, …)`). **The move's value diff (the word's delta,
/// here; its block is `run425_s_word_frame_is_widened_whole`'s):** on
/// run425's first block 7377 who=1's `pop` ours 3 against 7 → agreeing and
/// its `escrow` 0/0/0/0/0 against 39/44/15/47/36 → agreeing; on 7379 its
/// `MAKE[0].val` ours 1800000 against 4194000 → agreeing (every slot was
/// three sevenths), its buckets agreeing on both sides before and after
/// (93, 183, 58, 306, 208 there); on 7383 its buckets ours 43/39/118/109
/// against 34/124/8/149 → agreeing. run425's keys went 1182 → 614, and each
/// earlier widening of the game lost the five `escrow` rows from its first
/// block. Frame 7382's draws went 15 against 9 → agreeing. **The new word's
/// delta: ours 39 draws and the original 3243 on frame 7512, parting at
/// index 30**: ours spends `Guy::set_anim+0x97a < Guy::inc_time+0x271` where
/// the original spends `PathFinder::calc_road_cost+0x46`, 3206 times under
/// `astar_caravan_road`. Inside run425's window (block 7513).
///
/// **7512 → 8519 on item 1185** (`docs/ROADS.md` §9.5):
/// `World::set_blocked_at@006b4900` takes the road off every tile it
/// blocks, `set_road_at(x, y, 0, 0, 0)` through the mesh's door. The Temple
/// `1/2025`, started on 7479 over the caravan road, kept its road under the
/// blocked tile (200, 202) here, so on 7512 the caravan `1/15` taking that
/// tile's waypoint did not verify its route. **The move's value diff (the
/// word's delta, here; its block is `run425_s_word_frame_is_widened_whole`'s):**
/// on run425's block 7513 `1/15`'s `path[0].flags` ours 33 against 1 →
/// agreeing, and `path[1..22].flags` 32 against 0 → agreeing; the window's
/// keys went 614 → 317. Frame 7512's draws went 39 against 3243 →
/// agreeing. **The new word's delta: ours 2 draws and the original 3 on
/// frame 8519, parting at index 0**: ours spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` where the original spends `Guy::set_anim+0x97a <
/// Guy::move+0x19f`. Past run425's window (its last block 7633), widened on
/// run439 (block 8520).
///
/// **8519 → 8820 on item 1191** (`docs/TRANSPORT.md` §6.4): a boat that steps
/// ashore and dies in its own think still takes its figures' `Guy::move`,
/// because `Unit::process@00610bc0` runs `Guy::process` after the think and
/// `Object::die(0)` leaves the guy array alone. The boat `1/56` (carrying
/// `1/55`) stood on its `des` on the walk with `stopped` set on run439's
/// block 8519 and is gone on 8520; the original's index 0 on 8519 is its
/// arrival stand, which ours gave to `1/21`'s wrap. **The move's value diff
/// (the word's delta, here; its block is
/// `run439_s_word_frame_is_widened_whole`'s):** on run439's block 8520
/// `1/21`'s `g.cur_anim[0]` ours 26 against 25 → agreeing and
/// `g.end_time[0]` 100 against 30 → agreeing; run439's keys went 1243 → 608.
/// Frame 8519's draws went 2 against 3 → agreeing. **The new word's delta:
/// ours 2 draws and the original 3 on frame 8820, parting at index 2**: the
/// original spends a third `Guy::set_anim+0x97a < Guy::inc_time+0x271`
/// where ours has none. Past run439's window (its last block 8770), widened
/// on run445 (block 8821).
///
/// **8820 → 8907 on item 1197** (`docs/COMBAT.md` §59.3): every close
/// holds the dead number thirty frames — `Object::close@00647160`'s
/// `hold_frames = 0x1e` — and this crate held only a combat death's. The
/// transports that died putting their passengers ashore in the gap before
/// run439 (the barge `1/62` on 8195, the Merchant Fleet `1/59` on 8411) had
/// their numbers handed on at once here, so the three King's Longbowmen the
/// original numbers `1/68`–`1/70` stood at `1/59`, `1/68`, `1/69`, and the
/// idle rolls went to other figures. **The move's value diff (the word's
/// delta, here; its block is `run445_s_word_frame_is_widened_whole`'s):** on
/// run445's first block 8815 `1/68`'s `g.cur_time[0]` ours 21 against 25 →
/// agreeing and `1/70`'s `g.cur_anim[0]` ours 35 against 1 → agreeing (both
/// through 8944); the block's standing keys went 504 → 183 and run445's
/// 1176 → 627; run439's went 608 → 198, and 1185's `1/68`/`1/69` `dest`
/// rows on 8516 and 8519 agree. Frame 8820's draws went 2 against 3 →
/// agreeing. **The new word's delta: ours 2 draws and the original 28 on
/// frame 8907, parting at index 1**: the original spends
/// `Unit::think_scout+0x941` and 26 `Unit::think_scout+0xaba` where ours
/// spends one `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Inside run445's
/// window (block 8908).
///
/// **8907 → 10183 on item 1214** (`docs/COMBAT.md` §86):
/// `Object::check_target@00649e00`'s head refuses a candidate in another
/// region that is out of range, and this crate's idle search did not ask
/// it. The computer's Caravel `1/35`, idle on the sea at (7392, 480), took
/// the human's building `0/2004` at (4992, 4992) inland, where the
/// original's think went on to `think_scout`. **The move's value diff (the
/// word's delta, here; its block is `run445_s_word_frame_is_widened_whole`'s):**
/// on run445's block 8908 `1/35`'s `group` ours 65 against 79 → agreeing,
/// `order:kind` 10 against 3 → agreeing, `orders_x`/`orders_y` (7392, 480)
/// against (504, 504) → agreeing; `1/35` parts no key through 9071, and
/// run445's keys went 627 → 195. Frame 8907's draws went 2 against 28 →
/// agreeing. **The new word's delta: ours 24 draws and the original 9 on
/// frame 10183, parting at index 0**: ours spends
/// `Leader::create_units+0x642` where the original spends `Guy::set_anim+0x97a
/// < do_cast`. Past run445's window (its last block 9071), widened on
/// run462 (block 10184).
///
/// **10183 → 10185 on item 1228** (`docs/TRANSPORT.md` §16): a boat is
/// counted in `num_units`, `control` and `active` by `Unit::set_type` when
/// its type has population and taken out by `Unit::close`, and this
/// crate's `cast_transport` and `disembark` did neither. So a Merchant
/// Fleet at sea left who=1's `control` one below the original's, and the
/// second `create_units` pass on frame 10183 passed the population gate
/// here (`effective_pop` 75 against `pop_cap` 75) where the original's did
/// not (76). **The move's value diff (the word's delta, here; its block is
/// `run462_s_word_frame_is_widened_whole`'s):** on run462's first block
/// 10178 who=1's `control` ours 72 against 73 → agreeing, `effective_pop`
/// 74 against 75 → agreeing and `num_units[268]` 0 against 1 → agreeing;
/// on 10184 `MAKE[0].t` ours 228 against 597 → agreeing and `active` 70
/// against 71 → agreeing. Frame 10183's draws went 24 against 9 →
/// agreeing. **The new word's delta: ours 9 draws and the original 10 on
/// frame 10185, parting at index 1**: ours spends `Leader::make_stuff+0x221`
/// where the original spends a second `Leader::use_market+0x1ed` and then
/// buys the Senate (`Leader::produce_building+0x1805` twice). Inside
/// run462's window (block 10186).
///
/// **10185 → 10985 on item 1243** (`docs/TECH.md`, "The queue loop"): a
/// unit research finishes through `Build::do_queue@0061e410`, which calls
/// `Build::finished` (and so `gain_tech`) before `Build::unqueue`, and every
/// queued-count decrement is guarded against zero. This crate unqueued
/// first, so who=1's Pikemen research at `1/2020` on 9143 re-targeted the
/// Hoplites entry behind it by the `jump` chain with nothing for its `−1`
/// to take, and `num_queued[84]` stood one high. The ramp priced the
/// second Pikemen a step dearer, goods stood 8 short, and the Senate was
/// unaffordable on 10184. **The move's value diff (the word's delta, here;
/// its block is `run462_s_word_frame_is_widened_whole`'s):** on run462's
/// first block 10178, who=1's `num_queued[84]` ours 1 against 0 →
/// agreeing, `bucket[0:food]` 125 against 133 and `bucket[4:metal]` 107
/// against 115 → agreeing, `1/2020`'s `queue[0].cost` 86/66 against 78/58
/// → agreeing; on 10185 `MAKE[0].val` 1,200,000 against 4,800,000 →
/// agreeing; on 10186 `bucket[2:wealth]` 57 against 7 → agreeing, and
/// `1/2026` linked. run462's keys went 1398 → 198. Frame 10185's draws
/// went 9 against 10 → agreeing. **The new word's delta: ours 10 draws and
/// the original 11 on frame 10985, parting at index 2**: ours spends
/// `Leader::make_stuff+0x221` where the original spends a third
/// `Leader::use_market+0x1ed`. Past run462's window (its last block
/// 10434), widened on run480 (block 10986).
///
/// **10985 → 11328 on item 1264** (`docs/TECH.md` step 8): a building type
/// gained converts every in-use building whose type's `upgrade` is it
/// (`Leader::gain_tech`'s loop at `6dde64`–`6ddf2b`, `Wall::set_type`), and
/// this crate converted none. who=1's Tower `1/2014` is a Keep in the
/// original's `num_buildings` from the Keep's gain (Tower 1, Keep 0 on
/// run357's 5601; Tower 0, Keep 1 on run425's 7377) and stayed a Tower
/// here, so `create_buildings` read a first Keep to offer and on 10984
/// valued it at 900,000. **The move's value diff (the word's block before,
/// here; its block is `run480_s_word_frame_is_widened_whole`'s):** on 10985
/// who=1's `MAKE[1].t` ours 440 against 134 → agreeing and `MAKE[1].val`
/// 900000 against 611022 → agreeing; `use_market`'s `need` over three slots
/// takes the timber short again. run480's keys went 1490 → 220. Frame
/// 10985's draws went 10 against 11 → agreeing. **The new word's delta:
/// ours 62 draws and the original 60 on frame 11328, parting at index 57**:
/// ours spends `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the
/// original spends `Guy::set_anim+0x104b`. Past run480's window (its last
/// block 11236), widened on run490 (block 11329).
///
/// **11328 → 11549 on item 1281** (`docs/TECH.md`, "The piece moves with
/// the age"): who=1's third age, on frame 11328, re-pieces every figure one
/// bracket up (`Leader::gain_tech:2372`, `Unit::update_gpiece`), and this
/// crate re-pieced none; its snap wrote the order's `dest_angle` as well;
/// and a figure's `guy_flags & 8` stays the piece `init_real` saw, where
/// this crate read the new one. **The move's value diff (the word's block,
/// run490's 11329):** who=1's `1/1` `g.gpiece[0]` ours 6336 against 8448
/// → agreeing, and the 65 such rows with it; `1/0`'s `dest_angle`
/// −1615724544 against −1771962368 → agreeing, and fourteen more; block
/// 11329's rows 115 → 16 (the two merchants' over-time piece stands).
/// Frame 11328's draws went 62 against 60 → agreeing. On the way, 11349:
/// `1/15`'s `g.cur_anim[0]` ours 21 (`CHAR_TURN_LEFT`) against 8 → agreeing.
/// run490's keys went 1311 → 382. **The new word's delta: ours 11 draws
/// and the original 4 on frame 11549, parting at index 0**: ours spends
/// `Unit::think_scout+0x941` (and six `+0xaba`, all `1/35`'s) where the
/// original spends `Guy::set_anim+0x97a < Unit::do_guard+0x7f4`. Inside
/// run490's window, widened there (block 11550).
///
/// **11549 → 11637 on item 1297** (`docs/SCOUT.md` §13 item 1b): `1/35` is
/// a Caravel (`TypeIndex` 325), and on frame 11523 its region scan found no
/// cell (one `+0x941`, no `+0xaba`, both sides). `think_scout`'s tail sends
/// a **sea** unit to `Unit::add_to_army` (`5f6db5`), which this crate held
/// as a seam: the original's `1/35` joined army 3's group 72 (4 → 5
/// members, `stamp` 11523) and walked to its first member on an
/// `ATTACK_TO`, and ours stood idle until its next think on 11549, whose
/// stride found six cells. **The move's value diff (block 11524, the state's
/// first parting, walked back from the word's 11550):** `1/35`'s `group` ours
/// 64 against 72 → agreeing; `orders_x` 24288 against 43128 → agreeing;
/// `path:length` 0 against 24 → agreeing; `dest_angle` 295960576 against
/// 1076035584 → agreeing; and on 11550 `order:kind` ours 3 against 2 →
/// agreeing. run490's keys went 382 → 230. Frame 11549's draws went 11
/// against 4 → agreeing. **The new word's delta: ours 2 draws and the
/// original 38 on frame 11637, parting at index 1**: ours spends
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the original spends
/// `Guy::init_real+0x52 < Unit::init+0xb97 < Objects::init_unit+0xbd`
/// (eighteen of them, and seventeen idle stands). Past run490's window
/// (its last block 11579), widened on run506 (block 11638).
///
/// **11637 → 12582 on item 1302** (`docs/AI.md` §99.14): the eighteen were
/// six **decoy** squads (Peltasts, King's Yeomanry, Pikemen, `unit_masks`
/// 1), made by who=1's General `1/98`, whose Create Decoys this crate never
/// cast: `Army::use_generals` gives an army's General a `think_spellcaster`
/// turn every 128 frames, and its hero arm lays the cast when the General
/// stands. Army 4's turn laid it on 11410 and on 11538; the tick's
/// `ATTACK_TO` replaced the first on 11508, handing the craft back. **The
/// move's value diff (run490's block 11411, the state's first parting,
/// walked back from the word):** `1/98`'s `spell_time` ours 0 against 1 →
/// agreeing, and `mana_burn` 0 against 1000 → agreeing; on 11509 both 0,
/// and on 11638 `mana_burn` 901 on both; on run506's block 11638 group 70
/// lists 37 on both, and `1/104`..`1/120` and `1/93` agree in type and
/// place (the copies stand where the General's collision pair allows).
/// run506's keys went 1375 → 224, run490's 229 → 226. Frame 11637's
/// draws went 2 against 38 → agreeing; on the way, 11764's army-4 tick
/// (`num_decoys` off the standard line) and 11780's `create_units` (a
/// decoy is no unit of the census) agree. **The new word's delta: ours 9
/// draws and the original 10 on frame 12582, parting at index 4**: the
/// original spends `Leader::make_stuff+0x63d` where ours goes on to
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Past run506's window (its
/// last block 11888), widened on run508 (block 12583).
///
/// **12582 → 13385 on item 1326** (`docs/CITIES.md` §13 item 14): the
/// Forbidden City and the Red Fort are hero-masked (`obj_masks`
/// `0x4000000`), and `BuildType::init` skips their `B[from].to = this`,
/// so the Small City's successor is the Large City. The loader linked
/// them anyway, `get_buildings(VILLAGE)` counted no Large City, and
/// who=1 offered no Citizen from the frame its last Small City grew.
/// **The move's value diff (run508's block 12581, `create_units`' frame
/// 12580):** who=1's `MAKE[5]` `t` ours −1 against 50, `val` −1 against
/// 280519, `num` 1 against 4, `cat` 0 against 5, `escrow` 0 against 1 →
/// agreeing; on 12583 `1/2017`'s `queue:queued` 0 against 4 and
/// `num_queued[0]` 0 against 4 → agreeing, and `bucket[0:food]` 356
/// against 122 → agreeing. run508's keys went 1817 → 218 (the make
/// list's `city` compared as the leader's own index takes six more).
/// Frame 12582's draws went 9 against 10 → agreeing. **The new word's
/// delta: ours 4 draws and the original 54 on frame 13385, parting at
/// index 0**: the original's step-11 `make_stuff` spends
/// `Leader::use_market+0x1ed`, then a Farm's `produce_building` (42
/// `+0xc99`, 4 `+0x1805`, `Farms::add`) and two `+0x221`; ours' step 11
/// finds its head empty and spends nothing. Past run508's window (its
/// last block 12833), widened on run523 (block 13386).
///
/// **13385 → 14141 on item 1341** (`docs/AI.md` §56.5): `get_cost`'s
/// bump loop. An owned type is charged, per resource, the base of any
/// upgrade of it that is queued; the Bombard's research at `1/2024`
/// makes the Trebuchet 8m/8t, so `1/2028`'s first costs 80 × 95/100 and
/// the second is past who=1's timber. **The move's value diff (run523's
/// block 13383, step 8's purchase on frame 13382):** who=1's
/// `num_queued[216]` ours 2 against 1 → agreeing, `1/2024`'s `queued` 2
/// against 1 → agreeing, `1/2028`'s `queue[0].cost[0]`/`[1]` 66 against
/// 76 → agreeing, and `bucket[1:timber]` 14 against 89 and
/// `bucket[4:metal]` 59 against 134 → agreeing; on 13385 `MAKE[0]` takes
/// the Farm on both. run523's keys went 1015 → 138 (on the tree merged with 1330's). Frame 13385's draws
/// went 4 against 54 → agreeing. **The new word's delta: ours 5 draws
/// and the original 4 on frame 14141, parting at index 1**: ours spends
/// a second `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the
/// original goes on to `Guy::set_anim+0x104b` (seed `c55509fc`). Past
/// run523's window (its last block 13636), widened on run535 (block
/// 14142).
///
/// **14141 → 15862 on item 1351** (`docs/GOLDEN.md` §48): a decoy closes
/// at `(general_upgrade + 2) × DECOY_TIME / 2`. `Unit::process`'s decoy
/// arm takes its age up a frame and, at 2,500, calls `Unit::close(0, −1,
/// 0.0)` — no death draw — and returns. This crate aged its copies and
/// never closed them, so who=1's `1/110` was still standing to spend 14141's
/// second `Guy::set_anim+0x97a`. **The move's value diff (run535's block
/// 14137, the state's first parting, walked back from the word):**
/// `1/104`..`1/120` ours alone (each `mana_burn` 2499 on 14136 on both
/// sides) → closed on both, and `1/93` ours alone on 14138 → closed on
/// both. run535's keys went 1730 → 163. Frame 14141's draws went 5
/// against 4 → agreeing. **The new word's delta: ours 11 draws and the
/// original 7 on frame 15862, parting at index 0**: ours spends four
/// `Army::find_target+0x7df` before the original's first, `Guy::set_anim+
/// 0x97a < Animal::do_idle+0x19` (seed `5faaa95a`). Past run535's window
/// (its last block 14392), widened on run544 (block 15863).
///
/// **15862 → 15883 on item 1362** (`docs/TRANSPORT.md` §8.3): the escort.
/// A land army whose `find_target` takes an enemy target in another cell
/// region than its own point hands the target to every navy of more than
/// two captains whose sea coasts both (`Armies::send_navy`). Army 0 took
/// who=0's Napata on 15612 from region 12; the original gave it to the
/// navy, army 3 (`1/30`, `1/35` corvettes, `1/61`, `1/67` fireships, `1/57`
/// a frigate), and on army 3's own turn, 15862, `do_marching` kept an
/// enemy's city. This crate had left the call a seam, so army 3 still
/// held who=1's own Newcastle, and an untroubled city of one's own is
/// retargeted: four `find_target` scores. **The move's value diff (run544's
/// block 15863, the word's own):** `1/30`'s `orders.len` ours 0 against
/// 1 → agreeing (its `orders_x/y` (33240, 25800) on both), the same for
/// `1/35`, `1/57`, `1/61` and `1/67`, and group 72's `order_num` 55
/// against 56 and `o` (33590, 25667) against (33225, 25790) → agreeing.
/// run544's block 15863 went 88 → 0 keys. Frame 15862's draws went 11
/// against 7 → agreeing. **The new word's delta: ours 11 draws and the
/// original 8 on frame 15883, parting at index 5**: ours spends three
/// more `Guy::set_anim+0x97a < Guy::inc_time+0x271`, all `1/132`'s, where
/// the original goes on to `Farms::inc_time+0x1ae` (seed `34d7c105`).
/// Inside run544's window (block 15884).
///
/// **15883 → 15985 on item 1370** (`docs/ORDERS.md` §6.9.2): the pack
/// before a march. `Unit::work`'s pack arm — a packing type standing
/// unpacked under a move-family head — puts a `0x28b` cast on top of the
/// move, and the unit stands through its 80 frames before it walks
/// (`cast_pack` sets the bit). Army 0's march reached its Bombard `1/132`
/// (type 267) deployed on 15868; this crate had no pack, so it turned and
/// walked at once. **The move's value diff (run544's block 15869, the
/// state's first parting, walked back from the word):** `1/132`'s
/// `orders.len` ours 1 against 2 (the original's `CASTORDER` `spell 651`
/// over the `GROUPATTACKTOORDER`) → agreeing, its `g.cur_anim` ours 22
/// against 23 (`CHAR_PACK`) → agreeing, and group 71's `speed` ours 23
/// against 25 → agreeing; and on the word's own block 15884, `1/132`'s
/// `pos` ours (42029, 40414) against (42031, 40399), `g.cur_time` 1
/// against 14 and `g.stopped` 0 against 1 → agreeing. `1/132` parts on no
/// scored key to run544's end, the pack's end on 15947 included (block
/// 15948: the bit, `mylos` 4, the packed piece). run544's keys went 1380
/// → 982. Frame 15883's draws went 11 against 8 → agreeing. **The new
/// word's delta: ours 50 draws and the original 49 on frame 15985,
/// parting at index 46**: ours spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823` (`1/88`'s) where the original goes on to
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` (seed `732a71ea`). Inside
/// run544's window (block 15986).
///
/// **15985 → 16009 on item 1377** (`docs/AI.md` §100): the Tower line in
/// the placement. `Leader::produce_building`'s `local_84` is `is(0x1b7,
/// 0)` inside the `e` arm and `find_friends`' tower arm is `is(0x1b7, 0)`
/// — the **line**, so a Keep (440, `FROM` Tower) answers both; this crate
/// asked `ident == Tower`. Who=1's Keep `1/2047` for its city at (49, 30)
/// scored every friendless cell 1255 and took the last tie; the original
/// gives a Keep beside two farms `(4 + 2)² × 1000` and takes (51, 28).
/// **The move's value diff (run544's block 15986, the word's own):**
/// `1/2047`'s `build:x_internal`/`y_internal` ours (35904, 25728) against
/// (39744, 21888) → agreeing; `1/88`'s order kind 3 against 7 and
/// `1/122`'s 7 against 3 (the builder each side called) → agreeing, with
/// both units' figures; who=1's `defense` ours 1 against 2 →
/// agreeing (`Build::init`'s `+1`, item 1377). run544's keys went 982 →
/// 662. Frame 15985's draws went 50 against 49 → agreeing. **The new
/// word's delta: ours 9 draws and the original 6 on frame 16009, parting
/// at index 1**: ours spends `Guy::set_anim+0x97a < Unit::do_move+0x11cf`
/// where the original goes on to `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. Inside run544's window (block 16010), where the
/// Supply Wagon `1/153` (type 63) of army 0's group 71 parts on its
/// figures and its move's `pause`, 14 against 15.
///
/// **16250 → 16482 on item 1418** (`docs/AI.md` §107): `CollCheck::
/// move_unit@00682ad0` takes a **one-block form** when both discs lie in
/// one world cell — the block is found by the *old* tile's region and both
/// passes run on it ungated — where this crate gated the set pass by the
/// new tile's. A Galleon born on the land half of a coastal cell and moved
/// onto its water half in one step (run572's `1/170`, born 16171 at
/// (604, 805) and moved to (603, 810)) leaves its new disc set in the
/// original and nothing in ours. **The move's value diff** (run578's
/// `RON_COLLIDE_PROBE` over tick 16238): `1/109`'s `collide_here` hit
/// cell (606, 809) in the original against (606, 811) in ours — the
/// ghost's bit against `1/119`'s — and `is_here(1/119)` 0 against 1;
/// block 16239's `1/109` `half_step` ours 1 against 0 → agreeing, run572's
/// keys 1691 → 263. **The new word's delta: ours 9 draws against 17 on
/// frame 16482, at index 0**: ours `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` where the original spends `Guy::init_real+0x52`;
/// past run572's window (16155..16411).
///
/// **16221 → 16250 on item 1410** (`docs/AI.md` §106):
/// `resolve_unit_collision`'s step 5 waits on a collider whose current
/// order is a transport cast (spell `0x28a`, `005fa4f4`) as on a move,
/// where this crate repathed. East Indies' `1/110` (block 16192: path
/// length ours 57 against 51, `path[50]` (28488, 37608) flags 2 against
/// (29016, 38376) flags 4, `dest` 0 against 1, position (29256, 38520)
/// against (29239, 38541)) walked into `1/111`, which stands casting. The
/// 16192 block's 9 keys, 16193's 15, 16216's 9, 16217's 15, 16221's 6 and
/// 16222's 4 → 0; run572's keys 2279 → 1694. **The new word's delta:
/// ours 12 draws against 13 on frame 16250, at index 1**: ours
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` where the original
/// spends `Guy::set_anim+0x97a < do_cast`; `1/109` `order:kind` 2 against
/// 14, `orders.len` 1 against 2, `orders_x/y` (7704, 4872) against
/// (29003, 38668).
///
/// **16179 → 16221 on item 1407** (`docs/AI.md` §105): `cast_transport`
/// clears the handed-over path's top embark flag when
/// `get_tregion(top) == get_tregion(spot)`, and `get_tregion` is the
/// coastal refinement ([`World::tregion_alt`]), where this crate had read
/// the plain region. East Indies' Galleon `1/171` (born 16175) took the
/// top (29160, 38040) with flags 4 and tolerance 0 where the original's
/// has flags 0, and the original's first `find_path` of the boat answered
/// that flagged top's relaxed water test differently: `path_recursion` 2
/// and an extra top (29124, 37884) in the original (run572 block 16176:
/// path length ours 49 against 50, `path[48].flags` 4 against 0, move
/// `dest` (29160, 38040) against (29124, 37884), `last_x` −1 against
/// 29352), and the boat was ashore on 16178 here. Block 16176's 18 keys →
/// 2, 16179's 40 → 0, 16180's 17 → 0; run572's keys 3416 → 2279. **The
/// new word's delta** is on `docs/AI.md` §105.
///
/// **16160 → 16179 on item 1401** (`docs/AI.md` §104): `is_castable`'s
/// head answers 0 to a decoy (`unit_masks & 1`) for every craft but pack
/// and unpack, and `do_cast` had asked only `can_transport`. East Indies'
/// `1/128` (Arquebusiers, a decoy of the General's) held a transport cast
/// on 16160 that the original's `SpellType::cast` refuses: it spent its
/// figure's draw and built no boat, where this crate built a second
/// Galleon (`1/168`) and boarded both squads. **The move's value diff**
/// (run572, block 16161): `1/128`'s `inside` ours 167 against −1,
/// `orders.len` 0 against 2, `path:length` 0 against 50; `1/119` and
/// `1/120` `inside` 167 against −1; `1/142`..`1/144` `inside` 168 against
/// 167; `1/168` ours alone → agreeing (the block's 107 keys → 1). Frame
/// 16160's draws went 46 against 44 → agreeing. **The new word's delta:
/// ours 11 draws and the original 11 on frame 16179, parting at index 2**
/// (the sequence; the count parts later, on 16187, 4 against 5 at index
/// 0): ours spends `Guy::set_anim+0x97a < Unit::do_idle+0x7d` where the
/// original spends `Guy::set_anim+0x104b`. Ours' Galleon `1/171` (born on
/// 16175 by `1/87`'s cast, in both) is gone on 16178 and its boarders
/// `1/79`, `1/86`, `1/87` stand ashore.
///
/// **16009 → 16160 on item 1383** (`docs/AI.md` §101): the re-plan's
/// `TAKE` lands past `do_move`'s pause check (`do_move:699` → `:743`; the
/// check at `:729` is the `else` of the `masks & 8 == 0` block), so a unit
/// that re-plans and verifies its line steps with its `pause` untouched
/// and stands no frame. **The move's value diff (run544's block 16010, the
/// word's own):** the Supply Wagon `1/153`'s move `pause` ours 14 against
/// 15 → agreeing, its figures' `g.cur_anim` ours 0 against 7/9/9, `g.stopped`
/// 1 against 0, `angle`, `heading`, `g.angle`, `g.des_angle`, `g.cur_time`,
/// `g.end_time` and `g.last_time` → agreeing (the turn in place the
/// original's step takes). Block 16010 went 23 → 0 keys; run544's keys
/// went 662 → 243. Frame 16009's draws went 9 against 6 → agreeing. **The
/// new word's delta: ours 46 draws and the original 44 on frame 16160,
/// parting at index 4**: ours spends `Guy::init_real+0x52` (after `1/128`'s
/// `do_cast`) where the original spends the second `Guy::set_anim+0x97a <
/// do_cast` (`1/143`'s). Past run544's window; widened on run572 (block
/// 16161).
/// Item 1427: the measured 16760 moves to 16762 (five draws against six,
/// first differing label at index 1); run583 widens both. The coastal
/// candidate-region fix restores 1/189's block-16700 position from
/// (40374,24330) to the original's (40374,24328). COLLISION §13.3.
/// Item 1431: the large-unit recovery stride moves 16762 to 16878;
/// Six draws against twelve, index 0 move_step against Army::find_target.
/// run583 pins the whole new word and restores 1/189's path (9 -> 16
/// entries) and start_dist (1056 -> 0) on block 16761. PATHFINDER §30.
/// Item 1432: numeric region order restores group 75's army 6 -> 7,
/// stance 0 -> 1 on block 16879, and advances 16878 -> 16940. Four draws
/// against five, index 0 inc_time against Unit::do_idle; run583 widens it.
/// Item 1433 measures 17507 (eight draws against seven, index 1 do_idle
/// against inc_time). It kept floor 16940 pending item 1434/run585:
/// run583 ends at 17010. Transport 172's path and
/// passenger 91's disembarkation now agree throughout run583.
/// Item 1434: reading the retained collision-chain slot moves 17507 to
/// 17653 (14 draws against 13, index 5 inc_time against set_anim+0x104b).
/// run585 widens both words; transport 111's recovery and its passengers
/// agree at the old word. COLLISION §22.
/// Item 1435: including the cavalry lineage in target strength moves
/// 17653 to 17698 (8 draws vs 7, index 5 take_damage vs Farms::inc_time).
/// run585 covers both; army 7's target and army 5's orders agree. ARMY §25.
/// Item 1436: measured Yeomanry release nodes move 17698 to 17785
/// (21 draws vs 23, index 8 idle wrap vs Guy::init_real+0x52).
/// run588 widens the successor; run587 pins the booked arrows. COMBAT §87.
/// Item 1437: the President's own decoy radius moves 17785 to 17907
/// (5 draws vs 7, index 0 inc_time wrap vs do_cast). run589 widens the
/// successor; run588 pins restored member 154 and group 66. GOLDEN §60.
/// Item 1438: reused figures clear their retained point at birth; 17944
/// has 100 draws vs 118, index 92 do_guard vs find_attack_pos. run589
/// widens it; run585 pins the corrected landing. COLLISION §23.
/// Item 1439: packed siege takes its army target; 18076 has 20 draws
/// versus 19, index 6 inc_time wrap versus Unit::set_anim. run594 widens
/// the successor through the closing state. COMBAT §88.
/// Item 1440: the strike re-seats its crew before animation; 18089
/// has 21 draws vs 22, index 5 inc_time vs move_step+0x823. run594
/// widens the new word; the crew timer now agrees. COMBAT §89.
/// Item 1441: supply upgrade speed closes the word at 18140. run594
/// pins the old blocked step and the closing record; 191 endpoint units
/// have zero off/unlinked/extra/torn. SUPPLY, "Upgrade speed".
pub(crate) const SECOND_WORD_EAST_INDIES: i64 = 18_140;

/// Third pair baseline, item 1442: East Indies 986, 387 vs 6 draws;
/// index 0 is road-cost versus farm-clock. run602 block 987 widens it.
/// Item 1443: French timber capacity preserves the camp and moves 986 to
/// 7356, 4 vs 2 draws, init_real versus inc_time. run603 block7357 widens it.
/// Item 1445: university admission refuses an eighth scholar; 8182 has
/// 15 vs 47 draws, index 2 produce_building+1805 versus +c99. run610 block8183.
/// Item 1446: a wonder's start lights it for every player, which is first
/// contact (VISION §6.4): 8182 → 8236, 4 vs 5 draws, index 1 Guy::set_anim
/// under Guy::inc_time versus under Unit::move_step. run612 block 8237.
/// Item 1449: each building's queue runs inside its own Build::process, so
/// a citizen trained this frame is there for a wonder's recruiter: 8236 →
/// 8385, 8 vs 4 draws, index 0 Leader::make_stuff+0x221 versus
/// Guy::set_anim under Guy::inc_time. run616 block 8386.
/// Item 1451: `largest_gather` is 1, not 0, in every gather building's
/// value (AI §115): 8385 → 8840, 100 vs 98 draws, index 96 Guy::set_anim
/// under Guy::inc_time versus Guy::set_anim+0x104b. run617 block 8841.
/// Item 1452: a ship pushed within four frames pushes back from where it
/// stands (COLLISION §24): 8840 → 9655, 8 vs 9 draws, index 0 Guy::set_anim
/// under Guy::inc_time versus Unit::do_air_physics+0x639. run622 block 9656.
/// Item 1453: the gull flies toward its dock from a snapped birth
/// (SYNC §3.29): 9655 → 9777, 7 vs 9 draws, index 0 Guy::set_anim under
/// do_trade versus Leader::make_stuff+0x221. run623 block 9778.
/// Item 1454: the Pyramids' city limit and discount, and `already_built`
/// (AI §116, TECH): 9777 → 10131, 4 vs 6 draws, index 0 Guy::set_anim
/// under Guy::inc_time versus under Unit::do_non_flat_gather. run624 block
/// 10132.
/// Item 1455: a Citizen is ramped by the Militia line too (COSTS), and a
/// French unit of the Siege Factory line moves 20% faster (MOVEMENT):
/// 10131 → 10802, 6 vs 5 draws, index 0 Guy::set_anim under
/// Unit::move_step versus under Guy::inc_time. run629 block 10803.
/// Item 1458: a member's slot across a coast is re-placed on slot 0's, and
/// a recycled slot keeps its `path_recursion` (GROUPS §37): 10802 → 11582,
/// 188 vs 189 draws, index 0 Leader::make_stuff+0x221 versus
/// Leader::use_market+0x1ed. run631 block 11583.
/// Item 1460: a French unit of the Siege Factory line costs
/// `FRENCH_SIEGE_COST` less (COSTS): 11582 → 12794, 17 vs 18 draws,
/// index 8 Guy::set_anim under Guy::inc_time versus under Unit::do_guard.
/// run634 block 12795.
/// Item 1461: a tracked crew figure steps on `GuyData::get_speed`, the
/// unit's `get_speed(x, y, 1)` at its own point (MOVEMENT, "The crew's
/// speed"): 12794 → 12952, 39 vs 38 draws, index 34 Guy::set_anim under
/// Guy::inc_time versus Guy::set_anim+0x104b. run635 block 12953.
/// Item 1470: a French General recovers craft at `r = 4`
/// (`Unit::process@00610bc0`, AI §119), so `1/79` affords the Forced March
/// the original casts on 12952: 12952 → 14090, 490 vs 1298 draws, index
/// 483 Guy::set_anim under Guy::inc_time versus
/// PathFinder::calc_road_cost+0x46. run636 block 14091.
/// Item 1476: Construction's `BUILDINGS_FASTER_1` and `BUILDINGS_HP_1`
/// reach the clock and the hit points (`get_building_speed_upgrade`,
/// `get_building_hp_upgrade`, AI §121), so the Smelter `1/2047` completes
/// on 14087 on both sides: 14090 → 14782, 15 vs 16 draws, index 7
/// Guy::set_anim under Unit::do_guard versus Leader::make_stuff+0x63d.
/// run639 block 14783.
/// Item 1479: the French are handed the Carpentry line free
/// (`FRENCH_LUMBERMILL_UPGRADES`, `Leader::gain_tech@006dcb60` at
/// `6df93b`, AI §123): Carpentry with Chemistry on 12958 and Logging
/// Industry with Laws of Nature, so who=1's timber rate is 4480 on 14085 and
/// 5440 on 14777 here as there, its stockpile 1040, and the duplicate
/// Printing Press in slot 8 is bought on 14782: 14782 → 14786, 12 vs 11
/// draws, index 0 Guy::set_anim under Unit::move_step versus Guy::set_anim
/// under Unit::do_guard. run639 block 14787.
/// Item 1481: the wonder arm takes the type's `WONDER_VAL` (vslot
/// `+0x118`, `get_wonder_value`) and the team's held points
/// (`get_team_wonder_value`, AI §124), so who=1 lists Tikal at 1563477 on
/// 14784 here as there (×4: its own 2, and the Pyramids held): 14786 →
/// 15344, 44 vs 38 draws, index 0 Army::find_target+0x7df versus
/// Animal::think_bird+0x82. run642 block 15345.
/// Item 1487: who=1's running territory timer (`popwin_timer`, since 14293;
/// `GameDaemon::process_victory`, AI §126) scores an enemy's city ×100 in
/// `find_target`, and an army past Military 2 with no wagon scores none:
/// army 6 takes Napata on 15088 here as there (20040 against Paris's 345,
/// run649's packet), and the seven `+0x7df` draws of 15344 are gone:
/// 15344 → 16857, 8 vs 8 draws, index 2 Guy::set_anim under Guy::move
/// versus Guy::set_anim under Unit::set_anim+0x56 < Unit::move_step+0x549.
/// run655 block 16858.
/// Item 1500: `Unit::move_step`'s snap asks `CHAR_DEFAULT` when the waypoint
/// offsets are zero and the order list holds one order (`005fb44c`, AI
/// §130): the General `1/79`, turning six frames on its own waypoint
/// (6840, 13704), stands on 16857 here as there (block 16858: guy 0
/// `cur_anim` 0, `cur_time` 1, `last_time` 0 on both sides, against ours' 7,
/// 16, 15): 16857 → 17171, 11 vs 10 draws, index 1 Unit::fight+0x824 versus
/// Guy::set_anim under Guy::inc_time+0x271.
/// Item 1508: a guard's attack-move leg is killed under the attack its look
/// finds (`find_nearby_target@00648da0:551`, `local_2c`), and a `v` type
/// fires on the move (`Unit::cavarch_fight@005ff4b0`, AI §134): the Dragoon
/// `1/80` finds Napata on 17168 and shoots it on 17169 here as there (block
/// 17170: `recharging` 30, `cavarch_o` 2000, `cavarch_who` 0 on both sides,
/// against ours' 0, −2, −1), so it reaches 17171 reloading and does not swing:
/// 17171 → 17244, 9 vs 6 draws, index 0 Guy::set_anim+0x97a under
/// Unit::do_move+0x11cf versus under Unit::do_idle+0x7d. run661 block 17245.
/// Item 1514: `do_attack_to`'s look runs only on the order it was dispatched
/// for (`pUVar1 == param_1`, AI §135): the President `1/67`'s leg timed out
/// on 17243 and the guard laid a new one to the same post, which ours took
/// for the same order and paused (block 17244: `pause` 0 on both sides,
/// against ours' 15; block 17245: `cur_anim` 7 on both, against ours' 0):
/// 17244 → 17318, 21 vs 15 draws, index 5 Unit::find_attack_pos+0xea9 under
/// Unit::fight+0xcb4 versus Guy::set_anim+0x97a under Unit::do_idle+0x7d.
/// run662 block 17319.
/// Item 1519: `find_attack_pos` reads a guard's **activity**, the `GUARD`
/// under its attack, and against a building takes no spot (`6015ea`,
/// `LAB_00601604`); `fight` then drops the attack (AI §138). The Elite
/// Pikeman `1/115` stands on its lone `GUARD` at (6120, 8952) on block 17319
/// on both sides, against ours' `[MoveTo, Attack, Guard]` at (6122, 8925),
/// and the four bird coins go with the two draws: 17318 → 17379, the trace's
/// end. run600's closing state is scored by
/// `run600_french_east_indies_closing_state`.
pub(crate) const THIRD_PAIR_WORD_EAST_INDIES: i64 = 17_379;
/// Great Lakes 2576, 36 vs 42 draws; index 4 bird versus make_stuff.
/// run601 block 2577 widens it. These are frames, not mechanism bookings.
/// Item 1444: the goody-ruins placement gate closes the stream at 5638.
/// run601 holds the corrected sites; run598 scores the closing state.
pub(crate) const THIRD_PAIR_WORD_GREAT_LAKES: i64 = 5638;
pub(crate) const WIDENING_FRENCH_CAPACITY: (i64, i64) = (981, 993);
pub(crate) const WIDENING_FRENCH_SCHOLAR: (i64, i64) = (7351, 7363);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_8182: (i64, i64) = (8177, 8189);
pub(crate) const WIDENING_FRENCH_CONTACT: (i64, i64) = (8030, 8043);
pub(crate) const WIDENING_FRENCH_CONTACT_7946: (i64, i64) = (7940, 7952);
pub(crate) const WIDENING_FRENCH_BUILDER_8156: (i64, i64) = (8140, 8159);
pub(crate) const WIDENING_FRENCH_BUILDER_7963: (i64, i64) = (7958, 7999);
pub(crate) const WIDENING_FRENCH_TRANSPORT_8430: (i64, i64) = (8420, 8439);
pub(crate) const WIDENING_FRENCH_SHIP_6141: (i64, i64) = (6136, 6157);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_8236: (i64, i64) = (8231, 8243);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_8385: (i64, i64) = (8380, 8392);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_8840: (i64, i64) = (8835, 8847);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_9655: (i64, i64) = (9650, 9662);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_9777: (i64, i64) = (9772, 9784);
pub(crate) const WIDENING_FRENCH_FOOD_7782: (i64, i64) = (7776, 7788);
pub(crate) const WIDENING_FRENCH_HOPLITE_9985: (i64, i64) = (9980, 9992);
pub(crate) const WIDENING_FRENCH_MUSTER_10765: (i64, i64) = (10760, 10796);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_10131: (i64, i64) = (10126, 10138);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_10802: (i64, i64) = (10797, 10809);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_11582: (i64, i64) = (11577, 11589);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_12794: (i64, i64) = (12789, 12801);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_12952: (i64, i64) = (12947, 12959);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_14090: (i64, i64) = (14085, 14097);
pub(crate) const WIDENING_FRENCH_EAST_INDIES_14786: (i64, i64) = (14777, 14789);
/// run649's blocks around `find_target`'s tick 15088 (item 1487): the
/// decision French East Indies' word 15344 turned on, widened whole.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_15088: (i64, i64) = (15086, 15090);
/// run642's blocks, the word 15344's until item 1487 moved it to 16857.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_15344: (i64, i64) = (15339, 15351);
/// run655's blocks, the word 16857's until item 1500 moved it to 17171.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_16857: (i64, i64) = (16851, 16863);
/// run657's blocks, the word 17171's until item 1508 moved it to 17244.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_17171: (i64, i64) = (17165, 17177);
/// run661's blocks, the word 17244's until item 1514 moved it to 17318.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_17244: (i64, i64) = (17238, 17250);
/// run662's blocks around the word 17318, to the game's end (item 1514);
/// the map's closing window since item 1519 closed it at 17379.
pub(crate) const WIDENING_FRENCH_EAST_INDIES_17318: (i64, i64) = (17312, 17377);
/// run667's: French East Indies' last running blocks and its closing state,
/// 17374..17380 (item 1519, which closed the map at its end, 17379).
pub(crate) const WIDENING_FRENCH_EAST_INDIES_CLOSING: (i64, i64) = (17374, 17380);
/// run658: the gap before 17171, blocks 17018..17057 (item 1502).
pub(crate) const WIDENING_FRENCH_EAST_INDIES_GAP: (i64, i64) = (17018, 17057);
pub(crate) const WIDENING_FRENCH_GREAT_LAKES: (i64, i64) = (2571, 2583);
pub(crate) const WIDENING_FRENCH_LAKES_CLOSING: (i64, i64) = (5633, 5639);

/// **The third map's word at Toughest** (item 1221, DECISIONS 56 §1):
/// run470, Great Sahara in the second pair's lobby, walked from run468's
/// `DUMP_ALL` start (`diff::sahara_toughest`).
///
/// **Item 1426 measures 12538; the pin stays 11985** until item 1429
/// captures the new word, beyond run574's window (`docs/AI.md` §109).
/// Democracy's research discount removes 11985's five extra draws and
/// run574's keys fall 979 -> 144. Monotheism's queued food/wealth cost
/// 165 against 132 -> 132 each; Medicine's offer 59400 against 237600
/// -> 237600. New sequence delta: 7 draws each at 12538, index 1,
/// ours `Guy::set_anim+0x97a < Guy::move+0x19f`, theirs
/// `Guy::set_anim+0x97a < Guy::do_turn+0x4a < Guy::turn_towards+0x69`.
/// Count first parts at 12569. No mechanism is booked for the new word.
///
/// **15378 since item 1524** (`docs/AI.md` §140): `UnitData::is_corner`
/// walks the blocker's figures `0 .. guy_mark` and `guy_mark` is 1
/// (`anim::SQUAD_SIZE`); this crate walked every figure, crew included. Great
/// Sahara at Toughest's Bombard decoy `1/106` (a General's, four figures) stood
/// on (197, 566) with its second figure on (194, 564): for `1/153`'s new
/// waypoint (9480, 27240) the hit cell was the asker's NW corner and the
/// second figure's SE, `|1 − 5| = 4`, and ours slipped past where the original
/// refused (`coll_x/coll_y` (9480, 27240) on block 15247, the first parted
/// field). 15275's `move_step` roll is gone. **The new word's delta: ours 14
/// draws and the original 51 on frame 15378, parting at index 2**: ours
/// `Guy::set_anim+0x97a < Unit::do_guard+0x7f4`, theirs
/// `Unit::do_group_move+0xb03` (group 65 takes a group move on frame 15377,
/// beside `0/2000`'s `reduce_stamp` 15377). Its widening is run668's, over
/// 15230..15433.
///
/// **15275 since item 1522** (`docs/AI.md` §139): `Object::do_damage`
/// returns at once for an attacker that is a unit with `unit_masks & 1`, a
/// decoy, and this crate had no such return. Great Sahara at Toughest's
/// Bombards `1/96`, `1/95` and `1/106` are a General's decoys (`mana_burn`
/// counting from 1377, `unit_masks` 0x5100d, 0x5100d, 0x5100f; `1/139` and
/// `1/84` carry 0x5100e) — they fire, and every round lands on nothing. Ours
/// struck `0/2000` with them on 15209 and 15213 and spent the first-wound draw
/// on `0/2005` (the measured word, ours 8 draws and the original 7 on 15213,
/// index 4). run666 (`AMMO=5`) printed the original's rounds: the same
/// flights, landing frames and points as ours. **The new word's delta: ours
/// 12 draws and the original 11 on frame 15275, parting at index 4**: ours
/// `Guy::set_anim+0x97a < Unit::move_step+0x823`, theirs `Guy::set_anim+0x97a
/// < Unit::do_guard+0x7f4`. No capture on disk holds a block there (run664
/// and run666 end at 15230): its widening is owed a capture.
///
/// **15213 since item 1517** (`docs/AI.md` §137): `Unit::do_cast`'s pack and
/// unpack arms call `Unit::set_angle(guy 0's angle)` for **every** unit
/// (`005ecb7e`, `005ecbe0`), where this crate made the call for a rare
/// collector's unpack alone. A Bombard (`1/96`) that had just arrived and
/// was still turning to its march heading unpacked here facing where its
/// body pointed: the unit's angle went back to guy 0's, every crew figure's
/// `des_angle` and `des` followed, and nobody turned (`cur_anim` 24 on
/// all four figures, `end_time` 80, 80, 31, 80; ours turned them,
/// 0, 0, 7, 0). The measured word on the base was 15101 (ours 19 draws,
/// theirs 17, index 7). **The new word's delta: ours 8 draws and the
/// original 7 on frame 15213, parting at index 4**: ours
/// `Object::take_damage+0xe1`, theirs `Farms::inc_time+0x1ae`. Its
/// widening is run664's.
///
/// **15101 since item 1510** (`docs/AI.md` §136): `Guy::process` runs
/// `Guy::move` per figure in slot order, and a tracked crew figure is not
/// always the last. The Bombard `1/141` has guys 0, 1 and 3 untracked and
/// guy 2 tracked (`track_dx` 163); this crate ran the untracked three first
/// and the tracked one after, so frame 14512's four draws went arrival,
/// arrival, arrival, **turn** where the original's go arrival, arrival,
/// **turn**, arrival, and guy 2 took the roll that was guy 3's (indices
/// 38–41 are `v1, v0, v2, v0`: the dump's `end_time` 31, 15, 31, 15). The
/// measured word on the base was 14512 (53 draws each, index 40). **The new
/// word's delta: ours 19 draws and the original 17 on frame 15101, parting
/// at index 7**: ours `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
/// Guy::do_turn+0xe5`, theirs `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
/// Unit::move_step+0x389`. Its widening is run663's.
///
/// **14512 since item 1503** (`docs/AI.md` §132): `BuildData::construct_time`'s
/// clause (c), `has_general(0, THEPRESIDENT) >= 0`, is a per-call clock: one of
/// the owner's Presidents on the map within `get_radius × 0xc0` of the building
/// less its footprint's `(x_size + y_size) × 0x60` takes the clock to
/// `t × 100 / 133`. Great Sahara at Toughest's Smelter `1/2053` finished on
/// frame 14363 at 75187 where its `job_counter` read 75038 + 183; this crate
/// held the clock at 100000 and the site's `construct_hits` at 752 where the
/// dump prints 997. The measured word on the base was 14363 (ours 11 draws,
/// theirs 177). **The new word's delta: 53 draws on each side on frame 14512,
/// parting at index 40**: ours `Guy::set_anim+0x97a < Guy::move+0x19f`, theirs
/// `Guy::set_anim+0x97a < Guy::do_turn+0x4a < Guy::turn_towards+0x69`; the count
/// first parts at 15101. Its widening is run659's.
///
/// **14363 since item 1493** (`docs/AI.md` §128): `Group::action_siege_attack_to`
/// copies the siege sub-group's slot back into the army's table. The sub-group
/// (`1/84`, `1/90`, `1/139`, `1/141`: bombards) lays out on its own record, and
/// the loop after its move writes `off`, `curr` and `angles` at each siege
/// member's **parent** index and re-points the member's group order at it
/// (`Unit::replace_form_id@005fd420`); this crate left the parent's tail zero
/// and the order at the sub-group's index. Army 65's `off[62]` is (23, 0), past
/// its `form_num` 27, and `refresh_group_order` — fired on 12816 when `1/84`
/// finishes and `1/141` takes the block — subtracts it from the first 27
/// (`off[0]` −9 against −32 on block 12817); `update_positions` walks
/// `form_num`, so the tail's `curr` stays as the copy made it. The measured
/// word on the base was 12816 (ours 41 draws, theirs 40, index 33). **The new
/// word's delta: ours 11 draws and the original 177 on frame 14363, parting
/// at index 5**: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`, theirs
/// `PathFinder::calc_road_cost+0x46`. Its widening is run653's.
///
/// **12816 since item 1477** (`docs/AI.md` §122): the census circle walk
/// starts at entry 1. `plan_strategy@006b9620`'s loop (`0x6bb6f7`) reads
/// `circle_x + 1` and `circle_y + 1` from `i = 0`, so the original never
/// visits the city's own `(0, 0)` and does visit the last entry before
/// `circle_radius[k]`; this crate began at entry 0. The measured word on
/// the base was 12744 (49 draws ours against 51, index 35: ours
/// `Guy::inc_time+0x271`, theirs `Guy::init_real+0x52`, a birth), and its
/// first parted field was who=1's `1/2031` (`city:filled` 39 against 38,
/// `space[0..2]` 46/46/33 against 47/47/34), standing since the city's
/// first census on 9775 (31 against 30): its `open` was 33 against 34, the
/// make list's gather value 236160 against 242560, so slot 3 held Medicine
/// (cat 8, 237600) here where the original held a cat-4 building of that
/// city (city 3, 242560, its `t` cleared by `make_me`'s duplicate clear),
/// and `MAKE[3]` parted on block 12582 and the queue of `1/2000` on 12583.
/// The original's own `plan_strategy` entered on run640's packet (frame
/// 12575) leaves the city at 38/47/47/34, and its seventy-two
/// `check_building_wcoord` calls on the city are the entries 1..
/// `circle_radius[5]` — this crate's walk had 0..`circle_radius[5] − 1`.
/// **The new word's delta: ours 41 draws and the original 40 on frame
/// 12816, parting at index 33**: ours `Guy::set_anim+0x97a <
/// Guy::do_turn+0x4a < Guy::turn_towards+0x69` where the original spends
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Beyond run584's window
/// (ends 12788): no dump prints a block at 12816 yet. The widening of the
/// move 12744 → 12816 is run584's.
///
/// **12744 since item 1472** (`docs/AI.md` §120): `Unit::set_type`'s crew
/// loop clears the old block. The measured word on the base was 12575
/// (item 1461's `get_speed` had moved 12569 → 12575; 13 draws ours against
/// 11, index 4: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`, theirs a
/// third `… < Unit::do_guard+0x7f4`), and its first parted field was `1/109`'s
/// `half_step` on block 12542 (`unit_masks` 262155 → 1310731 in the
/// original, collider-less). run637 (`RON_COLLIDE_PROBE`, callwin
/// 12540..12543) printed the sweep of 12541: the original's `collide_here`
/// hit (609, 414), will_be_corner 7, `is_here(1/101) = 1` — a soft
/// group-mate; this crate's hit (611, 414), no unit there. The live block
/// (38, 25) had nine more bits here than there, (611..617, 414), (611, 415)
/// and (617, 415): the rim of a size-3 block that `1/84`, a Trebuchet
/// (`TypeIndex` 266, trackless crew), left behind on 11833 when it became a
/// Bombard (267, size 2). `Unit::set_type`'s second kill loop calls
/// `Objects::kill_guy` on every figure past the old `squad_size`, and
/// `kill_guy` clears `radius[coll_size]` around the figure's cell by the old
/// type. **The move's value diff** (run584, block 12542): `1/109`'s
/// `half_step` ours 0, theirs 1 → agreeing, and its position (block 12543,
/// (29302, 19854) against (29295, 19840)) → agreeing; run584's keys 1,528 →
/// 367 and the word's frame 12575's draws 13 against 11 → agreeing.
/// **The new word's delta: ours 49 draws and the original 51 on frame
/// 12744, parting at index 35**: ours `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` where the original spends `Guy::init_real+0x52`, a
/// unit born — `1/142` is the dump's alone, who=1's `peasants` and
/// `num_units[0]` 50 against 51 on block 12745. Who=1's `MAKE[3]` parts
/// first, on block 12582 (`cat` 8 against 4, `city` −1 against 3, `val`
/// 237600 against 242560), and the queue of `1/2000` against `1/2023` on
/// block 12583. Widened on run584 (block 12745).
///
/// **12569 since item 1429** (`docs/AI.md` §118): a standing turn runs
/// inside guy 0's own `Guy::move`, ahead of the crew's. The measured word
/// 12538 (item 1426, seven draws each, index 1: ours `Guy::move+0x19f`,
/// theirs `Guy::do_turn+0x4a < Guy::turn_towards+0x69`) was **the Bombard
/// `1/139`'s three draws in another order, with no dumped field parted**:
/// guys 1 and 3, the untracked crew, stood `stopped` 1 on `cur_anim` 8 at the
/// head of 12538 and this crate paid each its arrival stand in `guys_follow` ahead
/// of guy 0's `turn_towards`, whose `do_turn` recursion re-slots them — the
/// original draws guy 0's turn and the crew's two `do_turn+0xe5`. The
/// dump's own coordinates are `1/139` guys 0, 1 and 3's `cur_anim` 8 → 0 on
/// block 12539 after `stopped` 1 on guys 1 and 3 on block 12538, all
/// agreeing on both sides before and after. **The new word's delta:
/// ours 13 draws and the original 18 on frame 12569, parting at index 6**:
/// ours `Guy::set_anim+0x97a < Guy::do_turn+0x4a < Guy::turn_towards+0x69`
/// where the original spends `Guy::set_anim+0x97a < Unit::do_idle+0x7d`,
/// and four more `Guy::set_anim+0x104b` at its end. Widened on run584
/// (block 12570); the first state part on 12569 is `1/63` and `1/76`
/// `half_step` (ours 1 and 0 against 0 and 1), `1/130`'s `g.cur_anim[0]`
/// (ours 9 against 8) and `1/90`'s tracked crew figure.
///
/// **11985 since item 1416** (`docs/AI.md` §108): the other arm of
/// `Build::finished`'s Senate tail. Who=1's Senate finishes Democracy on
/// 11882 with The Senator `1/80` standing, and the original `set_type`s it
/// to The President (353 → 355) where this crate left it. **The move's
/// value diff** (run574, block 11883): who=1's `num_units[303]` ours 1
/// against 0 and `[305]` 0 against 1, `1/80`'s `gpiece[0..2]` 303/12975/
/// 25647 against 305/12977/25649, `cur_anim`, `end_time`, `des_x/y`,
/// `track_dx` → agreeing; run574's keys 1,280 → 979. Frame 11882's draws
/// went 7 against 11 parting at index 2 → agreeing. **The new word's
/// delta: ours 15 draws and the original 10 on frame 11985, parting at
/// index 3**: ours spends `Leader::produce_building+0x1805` where the
/// original spends `Guy::set_anim+0x97a < Animal::do_idle+0x19`. The
/// first state part is `1/124` on block 11976 (`g.angle[0]` ours
/// 1431655765 against 0, `orders_x/y` 21984/18912 against 22008/18936);
/// who=1's `MAKE[2]` parts on 11979 (`t` 561 against 604). Widened on
/// run574 (block 11986).
///
/// **11882 since item 1398** (`docs/AI.md` §103): the census's live half.
/// `Leader::track_unit_type@006e0dd0` and `Unit::set_type@00612fa0` move
/// `peasants`, `scholars` and `caras` the frame a unit is born or closed,
/// and this crate recounted them at the sweep alone — who=1's `peasants`
/// 42 against 43 on 11345 and `caras` 3 against 4 on 11372. And the
/// economy's dirty flag (`leader_flags & 0x2000000`) is raised by a
/// Scholar's `go_inside` and an exit from a University or an Oil Platform,
/// never by `Build::queue_up` or an ordinary trained unit's birth: ours
/// reassembled the holdings on 11183, the original not until 11391, and
/// the rare count `calc_gather` sums (`known_rares` 5 against 0) put a
/// Merchant offer (`t` 61, 931,034) above the Bombard on block 11381.
/// **The move's value diff** (run571): `peasants` 42 → 43 on 11345,
/// `caras` 3 → 4 on 11372, `gather_stamp` and `known_rares` on 11184 and
/// `MAKE[2]`/`MAKE[3]` on 11381 → agreeing; 419 keys → 122. **The new
/// word: ours 7 draws against the original's 11 on frame 11882, parting
/// at index 2** (`Guy::set_anim+0x97a < Guy::inc_time+0x271` against
/// `Guy::init_real+0x52`), past run571's window.
///
/// **11382 before it, since item 1388** (`docs/AI.md` §102): `Muster::library_cities`
/// was never written, so the first library's queue advanced one slot where
/// `LeaderData::get_building_cities@006e06f0` lets it advance one per city
/// holding a library — who=1's Trade (`560`) and Conscription (`575`)
/// ran together in the original from before block 10774. **The move's
/// value diff** (run562, block 10774): `1/2005`'s `queue[0].job_counter`
/// ours 13500 against 18700 and `queue[1]` 0 against 13500 → agreeing, and
/// with them who=1's `epoch[2]` and `epochs` on 10903, `queued` on 10903,
/// `resource_cap` on 10904 and `MAKE[3].t` on 10985 (run562's keys 144 →
/// 101); run571's block 11181 — the original's head Scholars and
/// Citizens at 9,999,999 — and the word's block 11183 agree, 1,270 keys →
/// 419 with nothing parting before block 11184. Frame 11182's draws went
/// 11 against 12 parting at index 0 → agreeing. **The new word's delta:
/// ours 17 draws and the original 16 on frame 11382, parting at index 0**,
/// the same pair (`Leader::use_market+0x1ed` where the original spends
/// `Leader::make_stuff+0x221`); who=1's `MAKE[2]` parts on block 11381 —
/// ours `t` 61 at 931034, the original's the Bombard (267) at 604160 — and
/// `caras` ours 3 against 4 on 11372, `peasants` 42 against 43 on 11345;
/// widened on run571 (block 11383).
///
/// **11182 before it (item 1379)** (`docs/AI.md` §28.1): `upgrade_units` asks
/// `researching(t, −1, 0, 0)` (`6c657e`), whose unit arm counts a rung of
/// `t`'s line in research (`6db5d9`..`6db62c`) — who=1's Heavy Horse
/// Archers were, so the original never reaches the Dragoon's roll, where
/// this crate asked the tech equality alone. **The move's value diff**
/// (run562, block 10780): who=1's `MAKE[0].val` ours 1152000 against
/// 672000 (`t` 189 against 229), `MAKE[2].cat` 7 against 8, `0/3`'s
/// `orders_x` 5112 against 5304 → agreeing; nothing parts on 10780 or
/// 10781. run562's keys went 1,803 → 145. Frame 10779's draws went 15
/// against 14 parting at index 4 → agreeing. **The new word's delta: ours
/// 11 draws and the original 12 on frame 11182, parting at index 0**: ours
/// spends two `Leader::use_market+0x1ed` before `make_stuff`'s own,
/// where the original spends `Leader::make_stuff+0x221
/// < Leader::production_ai+0x1fa < Leader::plan_strategy+0x47` (seed
/// `340a6de6`) — two at `+0x221` and four at `+0x63d` against ours' two
/// and one. Past run562's window (its last block 11030); widened on run571
/// (block 11183).
///
/// It was **10779** after item 1371 (`docs/COLLISION.md` §5.1, `docs/CARAVAN.md`
/// §7): `do_move`'s waypoint take kills a move whose **final** node is
/// occupied when the action under it is a `TRADE_ROUTE` — `5f8721`'s `cmpl
/// $0xf`, the first of the four the listing tests — where this crate
/// widened the tolerance instead. **The move's value diff** (run547): on
/// block 10391 the caravan `1/52` (`CARA`), its last node under the
/// Citizen `1/87`, `pos` ours (28260,24052) against (28261,24026),
/// `orders.len` 2 against 1, `collide_o` −1 against 87, `tolerance` 144
/// against 96 → agreeing. run547's keys went 156 → 87, nothing parting from
/// 10383 to its last block 10395. Frame 10391's draws went 6 against 7
/// parting at index 0 → agreeing. **The new word's delta: ours 15 draws
/// and the original 14 on frame 10779, parting at index 4**: ours spends a
/// fifth `Leader::upgrade_units+0x5a4 < Leader::production_ai+0x1ca <
/// Leader::plan_strategy+0x47` where the original goes on to `0/3`'s
/// `GameAccess::rnd+0x20 < Unit::do_job+0x67` (seed `8d12ace5`). Past
/// run547's window (its last block 10395), widened on run562 (block
/// 10780).
///
/// It was **10391** after item 1365 (`docs/PRODUCTION.md`, "The tail's first
/// caller"): `train_time`'s speed-upgrade step, `t = (10 − n) × t / 10`
/// with `n` the troops' ladder for a foot or mounted type — and a Citizen
/// is foot. who=1 takes Herbal Lore (`TROOPS_FASTER_1`) on 9782 and its
/// next Citizen, at `1/2022`, queued at the ramp's ceiling of 18,000.
/// **The move's value diff** (run547): on block 10144 `1/2022`'s
/// `queue[0].job_counter` is 16200 on both sides, the original's target
/// and ours 18000; on the word 10144's block 10145 the Citizen `1/89` the
/// original's alone and `1/2022`'s `queue:queued` ours 1 against 0 →
/// agreeing. run547's keys went 1,850 → 156. Frame 10144's draws went 42
/// against 42 parting at index 33 → agreeing. **The new word's delta: ours
/// 6 draws and the original 7 on frame 10391, parting at index 0**: the
/// original spends `Guy::set_anim+0x97a < Unit::set_anim+0x56 <
/// Unit::do_trade+0x40` (seed `10810bb6`) where ours spends
/// `Unit::do_non_flat_gather+0xcc3`; `1/52`'s `pos` parts on block 10391,
/// ours (28260, 24052) against (28261, 24026), its order a move (kind 1,
/// two long) against kind 15. Inside run547's window (block 10392).
///
/// It was **10144** after item 1354 (`docs/VISION.md` §2): `Unit::update_los`'s
/// troops term — `TROOPS_UPGRADE_LOS` per `TROOPS_LOS_n` held, for a unit
/// the Barracks, the Stable or the Auto Plant trains — and `mylos` kept as
/// the cache the original keeps, refreshed by `calc_unit_stats` on the
/// leader pass after `gain_tech`'s `|= 0xc000000`. who=1 takes Herbal Lore
/// on 9782. **The move's value diff** (run529): on block 9784 the Explorer
/// `1/0`'s `mylos` ours 12 against 14, the Elite Longbowmen `1/28`'s 11
/// against 13, the Elite Javelineers `1/38`'s 8 against 10 — 29 keys →
/// agreeing (the term computed live parted them on 9783 instead); the
/// Explorer's route on 9839 (`path:length` 5 against 6, `path[1].to`
/// (26616, 13560) against (26616, 14328)) and its `pos` from 9840 →
/// agreeing; on the word 9999's block 9999 its `orders.len` 0 against 1
/// and `orders_x/y` (28128, 14304) against (28152, 14328) → agreeing.
/// run529's keys went 262 → 114. Frame 9999's draws went 56 against 8 →
/// agreeing. **The new word's delta: ours 42 draws and the original 42 on
/// frame 10144, parting at index 33** (the count parts on 10162): the
/// original spends `Guy::init_real+0x52 < Unit::init+0xb97 <
/// Objects::init_unit+0xbd` (seed `8530fb47`), a birth, where ours spends
/// `1/44`'s `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Past run529's
/// window (its last block 10015), widened on run547 (block 10145).
///
/// It was **9999** after item 1346 (`docs/AI.md` §99.16, `docs/COSTS.md` "The
/// discounts"): who=1 holds Silver, and `get_cost` takes `SILVER_AGE_COST`
/// off an age, so the Gunpowder Age is 382 food and 382 knowledge rather
/// than 450; and `plan_strategy`'s cheap research tick asks
/// `Leader::can_pay(0)` with the head's own escrow flag, so the escrowed
/// head is priced against the whole bucket. The tick of frame 9955 (phase
/// 180) buys it. **The move's value diff** (run529): on block 9956 who=1's
/// `MAKE[0].val` ours 4590000 against 45900 → agreeing, `bucket[0:food]`
/// 402 against 20 → agreeing, `bucket[3:knowledge]` 698 against 316 →
/// agreeing, `escrow[0:food]` 93 against 0 → agreeing, `1/2005`'s
/// `queue:queued` 1 against 2 → agreeing; on the word's block 9983
/// `escrow[1:timber]` 0 against 57 and `MAKE[5].t` −1 against 50 →
/// agreeing. run529's keys went 557 → 314. Frame 9982's draws went 13
/// against 16 → agreeing. **The new word's delta: ours 56 draws and the
/// original 8 on frame 9999, parting at index 0**: ours opens on two
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d`, a `think_spellcaster+0x413`
/// and 45 `Unit::think_scout`, where the original opens on
/// `Guy::set_anim+0x97a < Unit::set_anim+0x56 < Unit::do_guard+0x7f4`.
/// Inside run529's window (block 10000).
///
/// It was **9982** after item 1338 (`docs/ANIM.md` §11, §4): the Catapult `1/84`
/// is upgraded to a Trebuchet (`TypeIndex` 266) on 9710, and
/// `Unit::set_type` kills its whole crew and seats fresh figures on the new
/// pieces' tracks — none for a Trebuchet's — where this crate kept the
/// Catapult's two tracks, (−120, 0) and (72, 216), and walked them; and a
/// guy still turning on slot `0x15`/`0x16` is not idled, so the Trebuchet's
/// guy 0 rolls on 9755 and 9764 and not between. **The move's value diff**
/// (run529): on block 9759 `1/84`'s `g.track_dx[1]` ours −120 against 0 →
/// agreeing, `g.cur_anim[1]` 8 against 22 → agreeing, `g.cur_time[0]` 1
/// against 4 → agreeing; on the word's block 9765 `g.cur_time[2]` 10
/// against 1 → agreeing (with the crew alone, the word 9756, ours 15
/// against 13: guy 0's roll on its turn). run529's keys went 1,075 → 557.
/// Frame 9764's draws went 10 against 11 → agreeing. **The new word's
/// delta: ours 13 draws and the original 16 on frame 9982, parting at
/// index 0**: the original opens on two `Leader::produce_building+0x1805 <
/// Leader::make_this+0x328 < Leader::make_stuff+0xf6` (seeds `1b6bb976`,
/// `a952625d`) ahead of `make_stuff+0x221`, where ours opens on
/// `make_stuff+0x221`. Inside run529's window (block 9983).
///
/// It was **9764** before that (item 1332, `docs/COLLISION.md` §13.3): the Supply
/// Wagon `1/86` pushes gaia's peacock `8/2` (`HERDPEACOCK`, 413) on tick
/// 9347 in the original, whose stranger refusal (`5fad3c`, `cmpb $8`)
/// spares gaia, and this crate refused gaia and pushed nothing; and the
/// pushed idle unit's guy 0 is turned to the push (`turn_angles(bearing,
/// &out, 1, 1)`, `do_turn`), which this crate left a seam. **The move's
/// value diff** (run511): on block 9348 `8/2`'s `gaia:pos` ours (38712,
/// 20232) against (38711, 20231) → agreeing; on 9349 its `cur_anim` 0
/// against 7 → agreeing; on 9355 `1/86`'s `collide_o` 2 against −1 →
/// agreeing (with the push alone, `8/2`'s `cur_anim` 7 against 0 on 9354,
/// and the word 9354). run511's keys went 1,802 → 159. Frame 9352's draws
/// went 35 against 36 → agreeing. **The new word's delta: ours 10 draws
/// and the original 11 on frame 9764, parting at index 4**: the original
/// spends `Guy::set_anim+0x97a < Unit::set_anim+0xb6 < Unit::do_idle+0x7d`
/// (seed `c84aaf40`), a crew figure's idle roll, where ours goes on to
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Past run511's window (its
/// last block 9574), widened on run529 (block 9765).
///
/// It was **9352** before that (item 1318), ours 35 against 36 at index 0:
/// the original opens on `Guy::set_anim+0x97a < Unit::set_anim+0x56 <
/// Animal::do_idle+0x19` (seed `0e2eda7d`, 55735), an animal's idle roll
/// ours did not spend. Inside run511's window (block 9353): gaia's `8/2`
/// stood a unit apart on 9348, its animation parted on 9349.
///
/// It was **9323** before that (item 1305), ours 7 against 5 at index 1:
/// the AI scout `1/0` collided with the King's Longbowman `1/69` and
/// stood twice (`Unit::move_step+0x823`), because who=1's army near the
/// Senator `1/80` had walked 9112..9262 at its own speed where the
/// original's Forced March lifts every land unit within the hero's radius
/// to `FORCED_MARCH_SPEED`, 42 (`UnitData::speed@0060aae0`), and the
/// group's `+0x4b` lets only those near it report (`docs/AI.md` §99.15).
/// **The move's value diff** (run517, the gap 9032..9323 no dump had
/// printed): see `run517_s_gap_is_widened_whole`; run511 block 9318,
/// `1/69`'s `pos` ours (33412, 19136) against (33056, 18955) → agreeing
/// to 9432; block 9324, `1/0`'s `collide_o` 69 against −1 → agreeing;
/// run511 parts on 1,802 keys where it parted on 2,069, 133 standing on
/// its first block where 571 stood. 9323 was widened on run511 (block
/// 9324), past run500's last block 9037.
///
/// It was **8856** before that (item 1293), ours 34 against 35 at index 0:
/// the original opened on `Unit::think_spellcaster+0x589 <
/// Army::use_generals+0xfc < Army::process+0x8d` — the Senator `1/80`
/// (`TypeIndex` 353, `FROM General`) in who=1's army, moving, throwing the
/// hero arm's coin on the army's 128-frame turn — which this crate held as
/// two seams (`docs/AI.md` §99.13). **The move's value diff**, frame 8856:
/// the coin 16250 (seed `909f318c`) thrown both sides, even, the Senator's
/// own cell, no cast; run500 block 8858, `1/54`'s `g.cur_anim[0]` ours 30
/// against 31 and `g.end_time[0]` 70 against 80 → agreeing; run500 parts
/// on 149 keys where it parted on 737, and on nothing from 8858 to 8962.
/// On the way, 9112: the coin 25911, odd, casts Forced March both sides —
/// a hero's craft plays `CHAR_ATTACK2` with no reroll — and 9240: the
/// march's `leader_flags & 0x8000` holds the next coin back.
///
/// It was **8786** before that (item 1286), ours 10 against 49 at index 1:
/// the squad `1/73`..`1/75`'s follower slot fell in a wood, and the original
/// sent up a flock of three birds — `Unit::do_group_move+0xb03`'s roll,
/// `Objects::add_flock`'s 36 — where ours only ungrouped (`docs/AI.md`
/// §99.12). **The move's value diff**, run500 block 8787: who=1's
/// `flock_stamp` ours 0 against 8786 → both 8786 (compared from this
/// item); the three birds' `set_new_location` in run500's proxy, every
/// frame from 8787 to their landings on 8968, 8977 and 8992 → agreeing;
/// run500 parts on 745 keys where it parted on 1,816, and nothing on
/// 8789.
///
/// It was **8377** before that (item 1275), ours 17 against 19 at index 0:
/// ours' `found_cities` bought who=1's fourth city at once where the
/// original's `make_stuff` went to the market (two `use_market+0x1ed`) and
/// bought nothing. `get_cost` prices a city by every city of the line —
/// Small, Large and Major, built and queued — and this crate counted Small
/// Cities alone: one, against the original's three, so 60 food and timber
/// against 160 (`docs/COSTS.md`, "A city is ramped by every city";
/// `docs/AI.md` §99.11). **The move's value diff**, run491 block 8378:
/// who=1's `MAKE[0].val` ours −1 against 1981477 and `bucket[2:wealth]`
/// 172 against 53 → agreeing; run491 parts on 165 keys where it parted on
/// 530, and on no block past 8277.
///
/// It was **8182** before that (item 1264), ours 8 against 7 at index 2:
/// a `Leader::make_stuff+0x63d` the original did not spend. The Barracks
/// `1/2017` took one King's Longbowman and then the Hoplites where the
/// original took two: the second's 74 wealth was the unit who=1's
/// `leftover` paid in on 8182, parted since 6591, when caravan `1/52`'s new
/// route 2 ↔ 3 had the original's `do_trade` re-sum city 2's delivered
/// route at today's value, 176 → 184 (`docs/AI.md` §99.10). **The move's
/// value diff**: run495 block 6592, who=1's `income[2:wealth]` ours 992
/// against 1000 → both 1000, and the goods agree on every block
/// 6030..7066; run491 block 8183, `num_queued[128]` 2 against 3 and
/// `1/2017`'s `queue[2].type` 132 against 178 → agreeing; run491 parts on
/// 530 keys where it parted on 967.
///
/// **The move 7785 → 8182** (item 1264, `docs/TECH.md` step 8): who=1's Tower is a
/// Keep in the original's `num_buildings` from the Keep's gain (Tower 1,
/// Keep 0 through run476's 6033; Tower 0, Keep 1 from run483's 7065), and
/// this crate kept a Tower, so `create_buildings` saw no Keep and the make
/// list took a Senate ahead of a Mine. **The move's value diff**, run488:
/// on 7785 who=1's `MAKE[2].t` ours 438 against 419 → agreeing; on 7786
/// the Senate `1/2030`'s `x_internal` 38976 against 38784 and `y_internal`
/// 19584 against 17760 → agreeing; run488's keys went 876 → 150. Frame
/// 7785's draws went 23 against 17 → agreeing. **The new word's delta:
/// ours 8 draws and the original 7 on frame 8182, parting at index 2**:
/// ours spends `Leader::make_stuff+0x63d` where the original spends
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Past run488's window (its
/// last block 8036), widened on run491 (block 8183).
///
/// It was **7785** before that (item 1260): run470 parts on frame 7785, **ours 23 draws
/// against the original's 17, at index 4** — both spend two
/// `Leader::use_market+0x1ed` and open a placement
/// (`Leader::produce_building+0x1805 < make_this`), ours three of its draws
/// against two, where the original's next is `Leader::make_stuff+0x221`.
/// Widened on run488 (block 7786).
///
/// It was **7070** before that (item 1251), ours 3213 against 2552 at index
/// 2545: caravan `1/52`'s road from `1/2007` to `1/2022` ran to the budget
/// where the original's arrived, because ours had swept away (148..150, 123)
/// on 6949 — the tile beside the Farm's footprint claimed nothing once its
/// east was zeroed, until `RoadsOut::leech_codes` lent it back (`docs/ROADS.md`
/// §11). **The move's value diff**, run483's trace on 7070: node 1129,
/// tile (150, 123), ours 114 against 37 → both 37, and the search 3204
/// nodes against 2543 → 2543 node for node; run483 parts on 134 keys where
/// it parted on 745.
///
/// It was **5782** before that (item 1241), ours 14 against 13 at index 3:
/// a `Leader::make_stuff+0x63d` the original did not spend, who=1 queuing a
/// Hoplite at `1/2017` its food could not pay for in the original. The food
/// was 36 short from block 4577, where frame 4576's Empire cost 144 here and
/// 108 there: `get_cost`'s library-line tail takes Dye's quarter off a civic
/// epoch (`docs/AI.md` §99.8). **The move's value diff**, run482 block 4577:
/// who=1's `bucket[0:food]` ours 161 against 197 → both 197; run476 block
/// 5783, `1/2017`'s `queued` 2 against 1 → agreeing, `bucket[4:metal]` 7
/// against 43 → agreeing. Widened on run476 (block 5783).
///
/// It was **5376** before that (item 1221), ours 45 against 40 at index 1:
/// four `Leader::produce_building+0x1805` against one, the Granary `1/2023`
/// laid friendless three cells south of the original's, until
/// `find_friends`' enhancer arm counted the farms beside it (block 5377,
/// widened on run471).
pub(crate) const THIRD_WORD_GREAT_SAHARA_TOUGHEST: i64 = 15_432;

/// **The third map at Toughest reaches its trace's end** (item 1528): it was
/// 15378 (item 1524), ours 14 draws against 51 at index 2 — ours
/// `Guy::set_anim+0x97a < Unit::do_guard+0x7f4`, theirs
/// `Unit::do_group_move+0xb03`. The original's two siege shots land on the
/// human's city `0/2000` on frame 15377, taking its damage to the ceiling
/// (1,200 of 1,200), and each is `Object::do_damage`'s tail: the shooter's
/// army is charged onto the city (`Army::charge`, a `QUEUE_FIRST`
/// `ATTACK_TO` with the leader's guard re-issued behind it) and the city's
/// `reduce_stamp` written — `docs/AI.md` §142. Block 15378, widened on
/// run668: 887 keys before, 72 after, all of them the group number's standing
/// 64.
///
/// **The second pair's Great Lakes word** (item 971): run347, run53's game
/// at Toughest (its second take, without `-config`).
///
/// **0 on the capture**: 121 draws against 120 on frame 0, parting at
/// index 24 on the same coin. **0 → 1 on item 971**: frame 0's draws went
/// 120 against 121 → 121 against 121 (no dump of this game held a record
/// of block 1 when it moved). **The new word's delta: ours 54 draws and
/// the original 85 on frame 1, parting at index 44**: ours spends
/// `Unit::do_non_flat_gather+0x54b` where the original spends
/// `Leader::produce_building+0xc99`. **The lower word of the pair**; its
/// block is `run350_s_word_frame_is_widened_whole`'s: who=1's script at
/// step 6 there against 11 here, 92 timber against 28, a tech stamped on
/// frame 1.
///
/// **1 → 3776 on item 979**, a harness fix (`diff::setup::same_lobby`,
/// `docs/AI.md` §81): the walk had installed run12's frame-0 word — the
/// Easiest game's, one draw short of the coin — so frame 1's eight
/// `rand_int(1, 10)` rolls read 9 9 3 4 9 6 3 2 where the trace's own seeds
/// give 9 3 4 9 6 3 2 4, and `defensive`'s `rush_build1` 9 against 3.
/// **The move's value diff (the word's delta, here; its block is
/// `run350_s_word_frame_is_widened_whole`'s):** on block 2 who=1's
/// `script_step` went 11 against 6 → 6 on both, timber 28 against 92 → 92,
/// wealth 50 against 100 → 100, `gatherers` 4 against 3 → 3, citizen
/// `1/2`'s walk and `1/2001`'s 90 gather slots closed, and the site `2007`
/// the rush's second farm now stands on both; frame 1's draws went 54
/// against 85 → 85 against 85, and run350's keys parted 576 → 64. **The
/// new word's delta: ours 223 draws and the original 217 on frame 3776,
/// parting at index 180**: ours spends `Build::find_gather_tiles+0x10a`
/// where the original spends `Animal::think_bird+0x82`. Past run350's
/// window; widened on run355.
///
/// **3776 → 4555 on item 989**, the same close tail as East Indies' 1576
/// (`docs/AI.md` §82). **The move's value diff (the word's delta, here;
/// its block is `run355_s_word_frame_is_widened_whole`'s):** on run355 the
/// word's block 3777 went 127 keys → 0 — the camp `1/2010`'s 79 tile keys
/// and damage 1 against 0, `2007`'s `city_down`, city `2000`'s
/// `gatherers` 7 against 8, citizens `1/6` (`orders_x` 42504 against
/// 41064) and `1/28` — and nothing of who=1 parts before 3805. **The new
/// word's delta: ours 7 draws and the original 3 on frame 4555, parting at
/// index 1**: ours spends `Unit::find_attack_pos+0xea9 < Unit::fight+0xcb4`
/// where the original spends `Farms::inc_time+0x1ae`. **The lower word of
/// the pair**; widened on run356 (`run356_s_word_frame_is_widened_whole`).
///
/// **4555 → 4593 on item 997**: an attack-move's look passes over an
/// unarmed building (`find_melee_target`'s `0x20010`, `docs/COMBAT.md`
/// §64). **The move's value diff (the word's delta, here; its block is
/// `run356_s_word_frame_is_widened_whole`'s):** on frame 4554 `1/21`'s
/// look (`(4554 + 21) % 15 == 0`) had taken the human's Woodcutter's Camp
/// `0/2001` at (4224, 28608) and pushed an `ATTACK` over its `ATTACK_TO`;
/// block 4555's `order:kind` 10 against 2, `orders_x/y` (9005, 29653)
/// against (4824, 34584) and two orders against one → one `ATTACK_TO` to
/// (4824, 34584) on both, and on block 4556 its position (9000, 29640)
/// against (8986, 29671) → (8986, 29671) on both. Frame 4555's draws went
/// 7 against 3 → 3 against 3. **The new word's delta: ours 4 draws and
/// the original 5 on frame 4593, parting at index 2**: ours spends
/// `Farms::inc_time+0x1ae` where the original spends `Guy::set_anim+0xf2f
/// < Guy::move+0x166`. Inside run356's window, whose block 4592 parts on
/// `1/26`'s order (kind 1 here against 10 there).
///
/// **4593 → 4605 on item 1002**: a ranged chase on a building is asked
/// `is_in_range` without the `0x90` margin (`do_move@005f7b30`'s building
/// arm, `5f7f27`–`5f7faa`; `docs/COMBAT.md` §65). **The move's value diff
/// (the word's delta, here; its block is
/// `run356_s_word_frame_is_widened_whole`'s):** `1/26`, a ranged soldier
/// chasing the human's city `0/2000` at `attack_dist` 1128 against a reach
/// of 1158, now stops at (5079, 31628) on block 4592 as the original does,
/// where ours had walked on to (5052, 31644) toward its attack position
/// (4872, 31752); its `order:kind` 1 against 10, `orders_x/y` and three
/// orders against two → one `ATTACK` on both, and on block 4593 its
/// position, `recharging` 33 and `hold_attack` 1 agree. Frame 4593's
/// draws went 4 against 5 → 5 against 5. **The new word's delta: ours 2
/// draws and the original 43 on frame 4605, parting at index 0**: ours
/// spends `Farms::inc_time+0x1ae` where the original spends
/// `Unit::find_attack_pos+0xea9 < Group::action_attack+0x41a` (four, then
/// 37 under `Unit::fight+0xcb4`). Inside run356's window, whose block 4606
/// parts on the army's members' order (kind 21 here against 10 there).
///
/// **4605 → 4618 on item 1012**: an army group's attack-move looks, and
/// hands its find to the group (`do_group_attack_to@005e74e0`,
/// `find_nearby_target`'s add arm, `Group::action_attack`'s `QUEUE_FIRST`);
/// the group retarget searches buildings for a building target (the word
/// 2, `00712490:470`); a ring started on an edge starts mid-face
/// (`601ea0`). `docs/COMBAT.md` §66. **The move's value diff (the word's
/// delta, here; its block is `run356_s_word_frame_is_widened_whole`'s):**
/// `1/15`'s look on 4605 finds the city `0/2000`, and on block 4606 all
/// eighteen members of group 65 hold its `ATTACK` over a re-issued
/// `GROUP_ATTACK_TO` on both sides, where ours had held the bare
/// `GROUP_ATTACK_TO` (kind 21 against 10, one order against two);
/// `1/9`–`1/11`'s target is the city, not the human's scout `0/0`; `1/17`
/// walks to (3912, 30840), not (3864, 31512). Frame 4605's draws went 2
/// against 43 → 43 against 43. **The new word's delta: ours 94 draws and
/// the original 4 on frame 4618, parting at index 0**: ours spends
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d` where the original spends
/// `Unit::do_non_flat_gather+0xcc3`. Inside run356's window, whose block
/// 4619 parts on `1/0`'s group (66 against 67) and `1/7`'s gather `wait`.
///
/// **4618 → 4673 on item 1014**: `think_scout`'s rival multiplier asks
/// `treaties[L] & 3` (`LeaderData +0x94`, the met bit, `005f6688`), not
/// `diplos` as war; `docs/SCOUT.md` §8.3, read on run360's packet at tick
/// 4506. **The move's value diff (the word's delta, here; its block is
/// `run356_s_word_frame_is_widened_whole`'s):** on 4506 the AI scout `1/0`,
/// at (4320, 28896) on both sides, scores the human's cells undoubled —
/// (4, 41) 97, (2, 40) 82, (3, 42) 80 — and block 4507 prints its target
/// (2808, 32760) in run360, where ours took (2040, 31224) at 116 against
/// 125; on run356 its `orders_x` is 2808 on both sides from block 4550,
/// where ours read 2040, and it agrees to block 4737. Frame 4618's draws
/// went 94 against 4 → agreeing. **The new word's delta: ours 4 draws and
/// the original 3 on frame 4673, parting at index 0**: ours spends
/// `Unit::fight+0x9b0` (the chaser `1/24`) where the original spends
/// `Farms::inc_time+0x1ae`. Inside run356's window, whose block 4673 parts
/// on `1/24`'s order (kind 10 against 1, two orders against three) and
/// 4674 on its `stopped`; its chase spot has parted since block 4617.
///
/// **4673 → 4688 on item 1023**: `check_target_path`'s review, on the
/// sixteen-frame phase, re-aims a ranged chase whose unit target is running
/// away and out of reach of the walk spot (`orders_x/orders_y`) —
/// `repath`, `find_attack_pos`, a `QUEUE_FIRST` move (`5e24e2`–`5e2873`);
/// `docs/COMBAT.md` §67. **The move's value diff (the word's delta, here;
/// its block is `run356_s_word_frame_is_widened_whole`'s):** on 4616,
/// `(4616 + 24) % 16 == 0`, `1/24` chasing the citizen `0/3` at (2736,
/// 31924) re-aims, and block 4617 prints its move at (4104, 31512), dest
/// (4872, 30744), on both sides, where ours kept (4200, 31608), dest
/// (4968, 30840); `1/24`'s rows agree from block 4605 to 4688, its order on
/// 4673 (kind 10 against 1) and `stopped` on 4674 included. Frame 4673's
/// draws went 4 against 3 → agreeing. **The new word's delta: ours 35
/// draws and the original 35 on frame 4688, parting at index 31** (the
/// count parts on 4690, 6 against 4): after `1/24`'s `Unit::fight+0x9b0`
/// on both sides, ours spends `Guy::set_anim+0x97a < Guy::move+0x19f`
/// where the original spends `Farms::inc_time+0x1ae`. Inside run356's
/// window, whose block 4689 parts on `1/24`: `recharging` 0 here against
/// 33, `hold_attack` 0 against 1, `orders_x/y` (3763, 31600) against (3768,
/// 31608).
///
/// **4688 → 4690 on item 1028**: `Object::compare_target`'s RAID arm — a
/// computer's raider (stance 3) weighs a peasant `+900,000`, anything
/// neither a peasant, a caravan nor a combat unit a tenth, and an active
/// building `/ 20` with no ×5; `Group::action_attack` adds a `Build` target
/// to every member with no search; a building's `targeted` decays `/4` on
/// its owner's eighth frame; `docs/COMBAT.md` §68, read on run368's packet
/// at logger frame 4688 and run369's at 4605. **The move's value diff (the
/// word's delta, here; its block is `run356_s_word_frame_is_widened_
/// whole`'s):** on 4688 `1/24`'s re-search scores, on both sides, the
/// citizen `0/3` at 9800 (score 1225), the scout `0/0` at 15 (score 5) and
/// the city `0/2000` at 15 with `targeted` 0, where ours scored 1800, 1032
/// and 1866 with the city's `targeted` 31, and took the scout; block 4689's
/// `recharging` (0 against 33) and `hold_attack` no longer part. Frame
/// 4688's draws went 35 against 35 parting at 31 → agreeing. **The new
/// word's delta: ours 5 draws and the original 4 on frame 4690, parting at
/// index 1**: ours spends `Object::take_damage+0xe1` where the original
/// spends `Farms::inc_time+0x1ae`. Inside run356's window, where nothing
/// parts on block 4691 and the citizen `0/3`'s damage first parts on 4723.
///
/// **4690 → 4781 on item 1034**: `Object::take_damage`'s `city_flags |=
/// 0xe` (`00652561`) when another player hits a building of a city, and
/// `Build::process`'s 200-frame decay on the city building, `0x4` first and
/// then `0x2`, the city heal's veto; `docs/COMBAT.md` §69. ~~Nothing parts
/// on block 4691~~: the human's city `0/2000` had parted since block 4661,
/// healed to `damage` 1/0 here against 2/5 after `1/26`'s first strike on
/// 4657, and to 0 by 4665, so the strike on 4690 was a first wound again.
/// **The move's value diff (the word's delta, here; its block is
/// `run356_s_word_frame_is_widened_whole`'s):** block 4658 prints the
/// city's `city_flags` 18463 (`0x481f`) on both sides, where ours held
/// `0x2`, `0x4` and `0x8` clear, and they agree to block 4806, `0x4`'s
/// clear on 4801 included; the city's `damage` holds 2/5 on both sides
/// from 4658 to 4689, where ours healed it 2/5 → 1/0 → 0/0 on 4661 and
/// 4665. Frame 4690's draws went 5 against 4 → agreeing. **The new word's
/// delta: ours 5 draws and the original 4 on frame 4781, parting at index
/// 0**: ours spends `Unit::fight+0x9b0` where the original spends
/// `Farms::inc_time+0x1ae`. Inside run356's window, whose block 4780 has
/// the citizen `0/4` struck there (`damage_frame` 4779, `damage` 3/5) and
/// not here, and whose block 4781 parts on `0/4`'s order (kind 10 against
/// 1).
///
/// **4781 → 4846 on item 1040**: the Slinger's three release bays (piece
/// 32, `launch::BAYS`, from run17's 27 stones), and `Unit::
/// target_opportunity`'s `on_duty` return (`600863`), a busy unit that is
/// not on duty does not answer a hit; `docs/COMBAT.md` §70. **The move's
/// value diff (the word's delta, here; its block is
/// `run356_s_word_frame_is_widened_whole`'s):** `1/24`'s stone launched on
/// 4775 flies 5 frames on both sides, where ours flew 6 from the unit's own
/// square, so the citizen `0/4` is struck on 4779 on both (`damage_frame`
/// 4779, `damage` 3/5 on block 4780, where ours read 0 and 0/0); `0/4`
/// keeps its `GATHER` and walk on both, where ours pushed an `ATTACK` on
/// 4780 (kind 10, three orders, against a move and two), and it does not
/// part again in the window. `1/26`'s strikes on the city land on 4689,
/// 4716, 4722, 4750 and 4782 on both sides (ours a frame late from 4690
/// until 1040). Frame 4781's draws went 5 against 4 → agreeing. **The new
/// word's delta: ours 8 draws and the original 9 on frame 4846, parting at
/// index 2**: the original spends `Guy::set_anim+0xf2f < Unit::set_anim+
/// 0x56 < Unit::fight+0x19f6`, ours `Guy::set_anim+0x104b`. Past run356's
/// window; run373 is its widening.
///
/// **4846 → 4852 → 4877, still item 1040**: `Unit::fight`'s building arm
/// (`5fe8a7`–`5feb4c`), a building struck square to its side, and the
/// one-in-five retarget's frozen mark (`005fdf68`–`005fdfea`);
/// `docs/COMBAT.md` §70.6 and §70.7. **The moves' value diff (their
/// blocks are `run373_s_word_frame_is_widened_whole`'s):** the Hoplite
/// `1/19` strikes the city from (3432, 30120) on 4846 facing `0x80000000`
/// on both sides, where ours turned to `0x8ec5…` (the centre's bearing),
/// held the swing and struck on 4847; its figure first parts on 4861.
/// `1/24`'s attack slot holds at `cur_time` 32 of 33 on block 4853 on both
/// sides (`unit_masks2` 16 there), where ours wrapped to the idle and
/// rolled; its clock no longer parts. Frames 4846 and 4852 went 8 against
/// 9 and 6 against 5 → agreeing. **The new word's delta: ours 7 draws and
/// the original 8 on frame 4877, parting at index 1**: the original spends
/// `Guy::set_anim+0x97a < Unit::move_step+0x823`, ours `Guy::set_anim+
/// 0x104b`. Inside run373's window (block 4878); the earliest block to
/// part past its standing rows is 4861, the army's tick.
///
/// **4877 → 4924 on item 1052**: `Army::march_to_target`'s origin is the
/// army's point a cell **behind** it, `muster_angle − 0x80000000`
/// (`6f4daa`–`6f4e2b`: the `sub` before the fold is a reversal);
/// `docs/ARMY.md` §23. On 4860 army 0 is engaged: its first move now lands
/// at (3352, 32331) rather than on the city, so the second move's
/// `get_loc` starts the leader's plan at (3996, 30614) and the chain has
/// the original's eight legs. **The move's value diff (the word's delta,
/// here; its block is `run373_s_word_frame_is_widened_whole`'s):** on
/// block 4861 `1/13` stands at (3936, 31125) walking toward (4588, 31018)
/// and `1/16` at (3884, 30135) toward (5007, 30915) on both sides, with
/// `dest` 1 and eight legs apiece, where ours held `1/12`–`1/14` a frame
/// and gave `1/16`–`1/18` a ninth leg 768 west; 121 keys that first
/// parted there agree. Frame 4877's draws went 7 against 8 → agreeing.
/// **The new word's delta: ours 8 draws and the original 7 on frame 4924,
/// parting at index 0**: ours spends `Guy::set_anim+0xf2f < Guy::move+
/// 0x166`, the original `Guy::set_anim+0x97a < Unit::move_step+0x823`.
/// Inside run373's window (block 4925); block 4923 parts on `1/11`'s
/// order (kind 10 against 1).
///
/// **4924 → 4978 on item 1061**: `do_move`'s flank clause
/// (`5f7fbe`–`5f7ff6`): a chase is not ended for being in reach while its
/// unit target, moving, runs from the chaser's own heading
/// (`docs/COMBAT.md` §71). On frame 4922 `1/11` chases `0/1` walking east,
/// `e = 0xd3290000`, `flanking` 2: ours ended the chase, the original
/// walked on. **The move's value diff (the word's delta, here; its block
/// is `run373_s_word_frame_is_widened_whole`'s):** on block 4923 `1/11`
/// stands at (5032, 30200) with its chase on top (three orders) on both
/// sides, where ours held (5046, 30225) under its `ATTACK` (two); on 4924
/// it stands there under a fresh `ATTACK` on `0/1` (`in_range 0`,
/// `new_ord 1`) on both, and on 4925 at (5016, 30216) on `0/2` with
/// `in_range 1`, `new_ord 0`, `recharging` 30 and `hold_attack` 1 on
/// both. Frame 4924's draws went 8 against 7 → agreeing; run373's keys
/// parted 1,093 → 1,052. **The new word's delta: ours 9 draws and the
/// original 8 on frame 4978, parting at index 1**: ours spends
/// `Unit::close+0xcb6`, the original `Farms::inc_time+0x1ae`. Inside
/// run373's window (block 4979), where the citizen `0/2` is dead on ours'
/// side alone (`death:extra`, `hold_frames` 1): ours reads 42 damage
/// against 37, and the gap stands from the window's first block. No
/// mechanism is named.
///
/// **4978 → 5042 on item 1072**: the civilian heal, the last on-map arm of
/// `Unit::process_healing@005e0670`: a worker, caravan, merchant or
/// fisherman captain on an ally's ground takes a point of damage and its
/// fraction off every `CIVILIAN_HEAL_RATE` (45) frames, `(o + frame) % 45
/// == 0` (`docs/COMBAT.md` §72). **The move's value diff (the word's
/// delta, here; its block is `run373_s_word_frame_is_widened_whole`'s):**
/// `0/2` reads 5/5 on block 4841, 4/0 on 4859, 3/0 on 4904, 16/0 on 4949
/// and 39/5 on 4994 on both sides, where ours read 6/10 from 4841 and died
/// on 4978 at 42 against 37; both sides now lose it on frame 5000 (the
/// original's `DEATH_OBJS` `first_frame` 5000). On run356 `0/3` heals on
/// 4722 (3/5 → 2/0, block 4723) on both. Frame 4978's draws went 9 against
/// 8 → agreeing; run373's keys parted 1,052 → 471. **The new word's
/// delta: ours 8 draws and the original 6 on frame 5042, parting at index
/// 0**: ours spends `Ammo::do_damage+0xc59`, the original
/// `Farms::inc_time+0x1ae`. Inside run373's window (block 5043, 202 after
/// its first and 54 before its last); the citizen `0/1` takes 3/5 on the
/// original's side alone on 5040 (2/0 → 5/5 on block 5041, `damage_frame`
/// still 5038). No mechanism is named.
///
/// **5042 → 5066 on item 1081**: `Ammo::init@0067bbf0`'s lead asks the
/// target's order, `UnitData::order_type` into `is_move@0046f050` and then
/// `is_air@0046f000` (`67ce62`-`67ce99`), and leads along its `angle`
/// (`UnitData +0x50`, `67ceba`), where this crate asked the body's
/// `movement.dest` and led along the figure's facing (`docs/COMBAT.md`
/// §74). **The move's value diff (the word's delta, here; its block is
/// `run373_s_word_frame_is_widened_whole`'s):** the citizen `0/1` fled
/// between two legs on 5024, a `FLEE_TO` head with no destination, and
/// `1/11`'s round fired then came down on (6225, 28816) unled, missed it on
/// 5040 and punctured the ground on 5042. Led, it lands on (6497, 28561)
/// and strikes `0/1` at (6260, 28466) on 5040: `0/1` reads 5/5 on block
/// 5041, 8/10 on 5045 and 12/4 on 5077 (`damage_frame` 5076) on both
/// sides, where ours read 2/0, 5/5 and 5/5. Frame 5042's draws went 8
/// against 6 → agreeing; run373's keys parted 471 → 455. **The new word's
/// delta: ours 9 draws and the original 10 on frame 5066, parting at index
/// 0**: ours spends `Guy::set_anim+0xf2f < Guy::move+0x166`, the original
/// `Guy::set_anim+0x97a < Guy::move+0x19f`. Inside run373's window (block
/// 5067, 226 after its first and 30 before its last): the original's
/// `1/13` stands under a fresh `ATTACK` there where ours walks on under
/// its move, which has parted since block 5012. No mechanism is named.
///
/// **5066 → 5075 on item 1086**: `Unit::check_target_path@005e22d0` asks a
/// unit target's vslot `+0x8`, `SubObjectData::is_active` (`flags & 1`),
/// at `5e2429`, and a dead one jumps the flank triple (`je 5e24e8`) into
/// the re-aim: `Object::close` leaves the corpse in its slot, so on every
/// review the chase is re-aimed at where it fell (`docs/COMBAT.md` §76).
/// This crate returned for a target that was not active. **The move's
/// value diff (the word's delta, here; its block is
/// `run373_s_word_frame_is_widened_whole`'s):** `1/13` chases the citizen
/// `0/2`, dead since 5000. On block 5012 its move reads (4872, 29928) via
/// (4872, 31464), tolerance 384 and nine legs, on both sides, where ours
/// kept (4824, 29928) via its detour's (4104, 31992), tolerance 0 and
/// nineteen; (4920, 29928) on 5028, (4968, 29976) on 5044 and (4776,
/// 29880) on 5060 on both. On block 5066 both stand at (4764, 31013),
/// 1,133 from that goal, under the `ATTACK` (`do_move`'s dead-target
/// `0x480` arm popped the walk), where ours walked on at (4702, 31263);
/// on 5067 both take `0/4`. Frame 5066's draws went 9 against 10 →
/// agreeing; run373's keys parted 455 → 461. **The new word's delta: ours
/// 11 draws and the original 10 on frame 5075, parting at index 0**: ours
/// spends `Guy::set_anim+0x97a < Unit::move_step+0x823` (`1/20`), the
/// original `Guy::set_anim+0x97a < Guy::inc_time+0x271`, which ours
/// spends second. Inside run373's window (block 5076, 235 after its first
/// and 21 before its last): `1/20` reads `collide 1` on `1/18` there on
/// ours alone, and `1/10` and `1/11` have ended their chase on ours alone.
/// No mechanism is named.
///
/// **5075 → 5105 on item 1074**: `Unit::do_move@005f7b30`'s action block
/// asks of its `ATTACK`'s target only that the slot be live — `o`/`who`
/// non-negative, `flags & 1`, the `uid` (`5f7ece`–`5f7f11`) — and nothing
/// else reaches the dead target's arm at `5f8221` (`docs/COMBAT.md` §77).
/// This crate asked `valid_target`, whose `is_seen` refused the citizen
/// `0/1` once player 1 had lost sight of it on frame 5075. **The move's
/// value diff (the word's delta, here; its block is
/// `run373_s_word_frame_is_widened_whole`'s):** on block 5076 `1/10` stands
/// at (5043, 29856), `1/11` at (4898, 29588) and `1/18` at (6084, 29076),
/// each under `MOVE, ATTACK, ATTACK_TO` on `0/1`, and `1/20` at (5965,
/// 29093) with `collide 0`, on both sides, where ours read (5028, 29880),
/// (4901, 29616) and (6084, 29077) under two orders and `1/20` at (5928,
/// 29112) with `collide 1` on `1/18`. Frame 5075's draws went 11 against
/// 10 → agreeing; run373's keys parted 461 → 203. **The new word's delta:
/// frame 5105, 11 draws on each side, parting at index 3**: ours spends
/// `Farms::inc_time+0x1ae`, the original `Unit::fight+0x9b0`; on 5106 ours
/// spends 10 against 11. Block 5106 is past run373's window, nine after its
/// last: run396 widens it (`WIDENING_SECOND_GREAT_LAKES_5105`). No
/// mechanism is named.
///
/// **5105 → 5161 on item 1089**: `Unit::find_new_target@005ff6a0` calls
/// `find_melee_target(−1, NULL, 0, 1, 0)`, whose head hands a follower its
/// captain's `ATTACK` target with no search (`005ff9c0:32-91`;
/// `docs/COMBAT.md` §79). `fight`'s invalid-target arm searched. On tick
/// 5066 `1/13`'s target `0/2` was dead: the original took its captain
/// `1/12`'s `0/4` (run400's packet, entered on `1/13`), and ours searched
/// and took `0/5`, whose `targeted` read 2 on both sides. `1/13`'s chase
/// goal (3384, 31464) then refused `1/21`'s spot on 5090 through
/// `find_ordered_collision`, and that was 5105. **The move's value diff
/// (the word's delta, here; its block is
/// `run373_s_word_frame_is_widened_whole`'s):** on block 5067 `1/13` holds
/// `ATTACK 0/4` on both sides, where ours held `0/5`; on 5068 it stands at
/// (4751, 31019) aimed at (2136, 31608), tolerance 384, on both, where ours
/// stood at (4749, 31041) aimed at (3384, 31464), tolerance 0; on 5091
/// `1/21`'s goal is (3336, 31368) with `order:flags` 0 on both, where ours
/// read (3528, 31512) and 16, and on 5092 both stand at (3025, 31501).
/// Frame 5105's draws went 11 against 11 at index 3 → agreeing; run373's
/// keys parted 203 → 156. **The new word's delta: ours 12 draws against
/// the original's 13 on frame 5161, parting at index 3**: the original
/// spends a second `Guy::set_anim+0x97a < Guy::inc_time+0x1ed`, ours
/// `Farms::inc_time+0x1ae`. Inside run396's window (block 5162, 62 after
/// its first and 194 before its last): `0/5` died on 5147, and on block
/// 5162 the original's `1/24` strikes the scout `0/0` (`recharging` 33)
/// and its follower `1/26` holds it, where ours' `1/24` has re-searched
/// onto the city `0/2000` and `1/26` has followed. No mechanism is named.
///
/// **5161 → 5930, the game's end, on item 1099** (`docs/COMBAT.md` §80):
/// `Unit::fight@005fd4d0:413`'s one-in-five re-search is
/// `find_new_target(this, &who, 0)`, which kills the attack before it
/// searches, so the search runs under the attack-move's flags word
/// (`0x20010`) and a building scores half; this crate searched under the
/// attack and re-pointed it in place. And `Build::check_capture`'s tally
/// asks `Search::valid_filter(…, 8)` of every object, which passes only
/// what is armed (`0067de47`); this crate counted the human's unarmed
/// buildings at 7 apiece and never took its city. **The word's delta (its
/// block is `run396_s_word_frame_is_widened_whole`'s):** on block 5162
/// `1/24` strikes the scout `0/0` (`in_range` 1, `recharging` 33,
/// `hold_attack` 1) and `1/26` holds `0/0`, on both sides, where ours read
/// the city `0/2000`, `recharging` 0; frame 5161's draws went 12 against
/// 13 → agreeing. **No frame of run347's trace parts**: the draw stream
/// agrees to 5930, its last, the frame the AI takes the human's city
/// `0/2000` as `1/2017` and the human is defeated. The value diff at the
/// end is run347's own closing whole-map state, block 5931: 42 units
/// compared, 0 off, 0 unlinked, 0 extra; every building linked, 0
/// diverged, the seven the capture hands over (`1/2017`..`1/2023`, at
/// ours' `0/2000`..`0/2006` points) among them, where ours held all seven
/// as the human's; three cities unlinked, the closing `CITY` record
/// carrying no `o` (`run347_is_great_lakes_at_toughest_and_its_word_holds`).
/// run403 widens the last blocks before it
/// (`WIDENING_SECOND_GREAT_LAKES_5930`). **The pair's lower map closes.**
pub(crate) const SECOND_WORD_GREAT_LAKES: i64 = 5_930;

/// `run349_s_word_frame_is_widened_whole`'s window (item 971): run349
/// whole, blocks 1..250 over run346's game. The word is frame 0, which
/// writes block 1, and no block stands before the start dump; the window
/// opens at −1 only so the word sits strictly inside it, as
/// `the_widening_behind_each_pinned_word_exists` asks.
pub(crate) const WIDENING_SECOND_EAST_INDIES: (i64, i64) = (-1, 250);

/// `run350_s_word_frame_is_widened_whole`'s window (item 971): run350
/// whole, blocks 1..250 over run347's game; the word is frame 1, which
/// writes block 2.
pub(crate) const WIDENING_SECOND_GREAT_LAKES: (i64, i64) = (0, 250);

/// `run352_s_word_frame_is_widened_whole`'s window (item 979): run352 over
/// run346's game, blocks 1571..1827 — six blocks before the word 1576's
/// block 1577 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_1576: (i64, i64) = (1_571, 1_827);

/// `run355_s_word_frame_is_widened_whole`'s window (item 979): run355 over
/// run347's game, blocks 3771..4027 — six blocks before the word 3776's
/// block 3777 and 250 past it.
pub(crate) const WIDENING_SECOND_GREAT_LAKES_3776: (i64, i64) = (3_771, 4_027);

/// `run357_s_word_frame_is_widened_whole`'s window (item 989): run357 over
/// run346's game, blocks 5601..5857 — six blocks before the word 5606's
/// block 5607 and 250 past it. **Since item 1106 the word is 5773**, block
/// 5774, inside it (173 blocks after its first and 83 before its last).
pub(crate) const WIDENING_SECOND_EAST_INDIES_5606: (i64, i64) = (5_601, 5_857);

/// `run414_s_word_frame_is_widened_whole`'s window (item 1115): run414 over
/// run346's game, blocks 5970..6226 — six blocks before the word 5975's
/// block 5976 and 250 past it. **Since item 1120 the word is 6151**,
/// block 6152, inside it (182 blocks after its first and 74 before its
/// last).
pub(crate) const WIDENING_SECOND_EAST_INDIES_5975: (i64, i64) = (5_970, 6_226);

/// `run419_s_word_frame_is_widened_whole`'s window (item 1127): run419 over
/// run346's game, blocks 6316..6572 — six blocks before the word 6321's
/// block 6322 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_6321: (i64, i64) = (6_316, 6_572);

/// `run420_s_word_frame_is_widened_whole`'s window (item 1143): run420 over
/// run346's game, blocks 6604..6860 — six blocks before the word 6609's
/// block 6610 and 250 past it. **Since item 1156 the word is 6743**, block
/// 6744, inside it (140 blocks after its first and 116 before its last).
pub(crate) const WIDENING_SECOND_EAST_INDIES_6609: (i64, i64) = (6_604, 6_860);

/// `run425_s_word_frame_is_widened_whole`'s window (item 1164): run425 over
/// run346's game, blocks 7377..7633 — six blocks before the word 7382's
/// block 7383 and 250 past it; the word 7512's block 7513 since item 1174.
pub(crate) const WIDENING_SECOND_EAST_INDIES_7382: (i64, i64) = (7_377, 7_633);
/// **run439's window** (item 1185): the second pair's East Indies at
/// run425's detail, blocks 8514..8770 — six blocks before the word 8519's
/// block 8520 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_8519: (i64, i64) = (8_514, 8_770);

/// **run445's window** (item 1191): the second pair's East Indies at
/// run439's detail, blocks 8815..9071 — six blocks before the word 8820's
/// block 8821 and 250 past it; the word 8907's block 8908 since item 1197.
pub(crate) const WIDENING_SECOND_EAST_INDIES_8820: (i64, i64) = (8_815, 9_071);

/// **run462's window** (item 1214): the second pair's East Indies at
/// run445's detail, blocks 10178..10434 — six blocks before the word
/// 10183's block 10184 and 250 past it; the word 10185's block 10186 since
/// item 1228.
pub(crate) const WIDENING_SECOND_EAST_INDIES_10183: (i64, i64) = (10_178, 10_434);

/// **run480's window** (item 1243): the second pair's East Indies at
/// run462's detail, blocks 10980..11236 — six blocks before the word
/// 10985's block 10986 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_10985: (i64, i64) = (10_980, 11_236);

/// **run490's window** (item 1264): the second pair's East Indies at
/// run480's detail, blocks 11323..11579 — six blocks before the word
/// 11328's block 11329 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_11328: (i64, i64) = (11_323, 11_579);

/// **run506's window** (item 1297): the second pair's East Indies at
/// run490's detail, blocks 11632..11888 — six blocks before the word
/// 11637's block 11638 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_11637: (i64, i64) = (11_632, 11_888);

/// **run508's window** (item 1302): the second pair's East Indies at
/// run506's detail, blocks 12577..12833 — six blocks before the word
/// 12582's block 12583 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_12582: (i64, i64) = (12_577, 12_833);

/// **run523's window** (item 1326): the second pair's East Indies at
/// run508's detail, blocks 13380..13636 — six blocks before the word
/// 13385's block 13386 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_13385: (i64, i64) = (13_380, 13_636);

/// **run535's window** (item 1341): the second pair's East Indies at
/// run523's detail, blocks 14136..14392 — six blocks before the word
/// 14141's block 14142 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_14141: (i64, i64) = (14_136, 14_392);

/// **run544's window** (item 1351): the second pair's East Indies at
/// run535's detail, blocks 15857..16113 — six blocks before the word
/// 15862's block 15863 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_15862: (i64, i64) = (15_857, 16_113);

/// **run572's window** (item 1383): the second pair's East Indies at
/// run544's detail, blocks 16155..16411 — six blocks before the word
/// 16160's block 16161 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_16160: (i64, i64) = (16_155, 16_411);

/// **run579's window** (item 1418): the second pair's East Indies at
/// run572's detail, blocks 16476..16733 — six blocks before the word
/// 16482's block 16483 and 250 past it.
pub(crate) const WIDENING_SECOND_EAST_INDIES_16482: (i64, i64) = (16_476, 16_733);

/// run583, item 1427: the 16760 word and its successor 16762, whole records.
pub(crate) const WIDENING_SECOND_EAST_INDIES_16760: (i64, i64) = (16_754, 17_011);

/// run585, item 1434: the 17507 word and its successor, whole records.
pub(crate) const WIDENING_SECOND_EAST_INDIES_17507: (i64, i64) = (17_501, 17_758);

/// run588, item 1436: whole records and projectiles around the new word.
pub(crate) const WIDENING_SECOND_EAST_INDIES_17785: (i64, i64) = (17_754, 17_818);

/// run589, item 1437: whole records and projectiles at the successor.
pub(crate) const WIDENING_SECOND_EAST_INDIES_17907: (i64, i64) = (17_890, 17_954);

/// run594, item 1439: the successor through the natural ending.
pub(crate) const WIDENING_SECOND_EAST_INDIES_18076: (i64, i64) = (18_060, 18_142);

/// `run421_s_gap_is_walked_whole`'s window (item 1156): run421 over
/// run346's game, blocks 6567..6610 — the gap 6573..6603 between run419's
/// last block and run420's first, where the word 6609's `1/28` first parted,
/// with six blocks of run419 before it and run420's first seven after.
pub(crate) const GAP_SECOND_EAST_INDIES_6573: (i64, i64) = (6_567, 6_610);

/// `run356_s_word_frame_is_widened_whole`'s window (item 989): run356 over
/// run347's game, blocks 4550..4806 — six blocks before the word 4555's
/// block 4556 and 250 past it.
pub(crate) const WIDENING_SECOND_GREAT_LAKES_4555: (i64, i64) = (4_550, 4_806);

/// `run373_s_word_frame_is_widened_whole`'s window (item 1040): run373 over
/// run347's game, blocks 4841..5097 — six blocks before the word 4846's
/// block 4847 and 250 past it. The word moved to 4877 (block 4878) inside
/// it, in the same item, to 4924 (block 4925) on item 1052, and to 4978
/// (block 4979) on item 1061, and past it, to 5105, on item 1074.
pub(crate) const WIDENING_SECOND_GREAT_LAKES_4846: (i64, i64) = (4_841, 5_097);

/// `run396_s_word_frame_is_widened_whole`'s window (item 1074): run396 over
/// run347's game, blocks 5100..5356 — six blocks before the word 5105's
/// block 5106 and 250 past it.
pub(crate) const WIDENING_SECOND_GREAT_LAKES_5105: (i64, i64) = (5_100, 5_356);

/// `run403_s_word_frame_is_widened_whole`'s window (item 1099): run403 over
/// run347's game, blocks 5925..5930, the last six before the game's end.
/// The word is 5930, run347's last traced frame, and its own block 5931 is
/// the game's closing whole-map state, which run347 carries and
/// `walk_second` scores; run403's quit block prints no record.
pub(crate) const WIDENING_SECOND_GREAT_LAKES_5930: (i64, i64) = (5_925, 5_931);

/// The frame East Indies' **first scholar** — `1/22` — is seated inside
/// its university, one of the fourteen `Unit::go_inside+0x280` draws in
/// run54's 24,000 frames (item 338) and the one frame in the game where a
/// capture carries the seated scholar's own animation clock: run98's
/// `[7879, 8788]` window spans it, and its `GUY` block reads `cur_anim
/// 25, cur_time 1, end_time 30`.
///
/// That is `Guy::set_anim`'s scholar arm by value rather than by
/// arithmetic — slot 25 is `variant 0 + 0x19`, the first of
/// `SCHOLAR`'s four `Scholar Teach` files — and it is what
/// `run98_s_window_clocks_are_the_original_s` pins (`docs/ANIM.md`
/// §4.11).
pub(crate) const EAST_INDIES_FIRST_SCHOLAR: i64 = 8_466;

/// Great Lakes' word on the **long** capture (run53), the second of
/// `docs/DECISIONS.md` entry 29's counters — and, since run61 put the
/// bird's birth right, no longer the same number as the scored
/// capture's. It was **1802** for as long as the flight was unmodelled;
/// `Gaia::spawn_bird`'s tile snap took it to **2419**, and the scored
/// run33 to the end of its own 1,850 frames.
///
/// It was **2419** for two days, and the frame was a **route**: the AI
/// woodcutter `1/9` turned one 48-grid step early on its walk to a
/// tree, arrived a frame early, and spent its chop clock's own draw a
/// frame early four hundred frames later. run70's `callwin` over
/// `PathFinder::calc_cost` settled it in one window — the original
/// never prices `(40776, 17592)` at all, so the search agreed and the
/// **grid** did not — and `Guy::process@005e0230`'s sixty-fourth-frame
/// repaint of the collision block is what this crate was missing
/// (`docs/COLLISION.md` §2.2, `docs/PATHFINDER.md` §17).
///
/// It was **2808** for a day, and that frame was a **job**: the AI's
/// citizen `1/1` finishes building `2010` on 2803 and the original
/// sends it straight to the next site, `2011`, where this crate sent
/// it to gather at the one it had just put up. `Unit::build_done`'s
/// AI arm is `find_build_spot() or find_repair_spot() or
/// find_gather_spot(range)` and only the last of the three was
/// modelled (`docs/ORDERS.md` §5.5). With the search in, `1/1` takes
/// the original's move order on 2803 and its point on 2804, and the
/// word runs to 2930.
///
/// It was **2930** for a session, and that frame was a **farm
/// animal's**: the pasture `2007`'s slot-0 animal, whose
/// `(o · (slot + 1) + frame) % 128` phase lands on 2930, takes
/// `Animal::think_farm_animal`'s one draw in the original and none
/// here. Neither the phase nor `build_covers_tile` was wrong — the
/// **reference object** was. `think_farm_animal@005d7700` picks it on
/// `BuildData::num_gatherers(this, 1, 0)`, and that first argument is
/// `is_gathering_at`'s `arrived`: a citizen joins the chain the moment
/// `add_gather_order` issues and sets `been_there` only when it gets
/// there (`docs/ORDERS.md` §6.1). This crate read the chain's
/// *length*, so a citizen still walking — five tiles off the pasture —
/// became the measured object, the farm did not cover its tile, and
/// the draw was dropped. With the arrived count in, the word runs to
/// **4241**, and run69's 3,000 frames go from six units ever off the
/// original's point to **none** (`docs/SYNC.md` §3.6).
///
/// The word is now past the whole of run69, so Great Lakes is owed a
/// longer full-detail capture (`docs/DECISIONS.md` 29).
///
/// It was **4241** for a session, and run71 — the capture that owed
/// answer — put the *position* parting 64 frames below it, at 4177,
/// where **two** units left the original's point on one frame. They
/// were one defect: on that frame the AI places its farm `2014` and
/// pulls a citizen off gathering to build it, and the two sides pull a
/// **different citizen**. `produce_building`'s builder loop measures
/// the distance from the **corner tile** to the unit's own tile, each
/// coordinate floored on its own (`006e28b2`–`006e28ec`); this crate
/// took the difference in world units and divided once. `1/11` and
/// `1/19` **tie at 27** under the original's arithmetic and the earlier
/// unit keeps the tie, where difference-then-divide read 28 against 25
/// and sent `1/19`. With the floors in, the word runs to **4803**, the
/// position parting to **4827**, and run71's buildings — the 425 fields
/// of `1/2015`'s `y_internal` from 4577 — come right on their own
/// (`docs/AI.md` §2.20).
///
/// It was **4803** for a day, and that frame was a **road**: player 1's
/// Market `o 2015` finishes there and plans its road to London, and the
/// original priced 277 nodes against this crate's 266. The eleven were
/// one tile. `place_roads` lays the Market's ring — sixteen tiles, the
/// border of `[224, 228] × [79, 83]` — and the original lays a
/// **seventeenth**, `(223, 79)`, which no ring puts there:
/// `Roads::set_diags@0088e9d0`, reached from every
/// `World::set_road_at` through `road_added` → `add_roads`, fills the
/// gap between a brand-new road and one standing diagonally from it
/// when neither tile between them is anything at all. The ring's
/// `(224, 79)` and the standing road at `(223, 80)` are such a pair.
/// The search priced the tile as plain ground at 387 where the original
/// priced it as road at 27 (`docs/ROADS.md` §9, `crate::mesh`).
///
/// With the mesh in, the word runs to **5502** and run71's whole
/// capture — 5,000 frames — has **no unit anywhere off the original's
/// point**, the 4827 parting included. 5502 was a **move**: this crate
/// spent a fifth draw, `Unit::do_move+0xe84`, where the original spent
/// four.
///
/// It was the citizen `1/7`, and it was **`resolve_unit_collision`'s
/// last store**. `005f9d30`'s two closing blocks both clear the order's
/// `+0x10` — `dest = 0` — and the only thing the successful one adds is
/// the pause roll; this crate took the fresh `find_upath` plan's top as
/// the waypoint instead. The top of that plan is the unit's own snapped
/// cell, so `1/7` stood **on** its waypoint with `dest` set: `do_move`'s
/// arrival test, which only runs on the frame a waypoint is taken, never
/// ran, and the frame fell through to the grid roll. Worse, the frame
/// after popped the plan and walked it back into the same collider —
/// a two-frame livelock that ran to the end of the capture. With the
/// store as the original writes it, `1/7` walks its detour and reaches
/// its farm on 5508, and the word runs to **5571**
/// (`docs/COLLISION.md` §6, item 204).
///
/// It was **5571** for a session, and that frame was **two animation
/// wraps**: the caravan `1/23`'s two crew figures, one frame ahead of
/// the original's three-frame metronome. run73 — this map's first
/// `DUMP_ALL` window — put the difference in one field, and it is a
/// call this crate never made: `Unit::move_step` asks every guy for
/// `CHAR_WALK` immediately before `set_new_location`, so a walking
/// unit's walk is requested **twice** a frame, and only the second
/// request — the same slot by then — takes an overrun length off the
/// clock (`docs/ANIM.md` §4.9,
/// `run73_s_window_clocks_are_the_original_s`). With it the word runs
/// to **5573**, and the frame past it is a road: the caravan's own
/// `build_road`, 1,754 `calc_road_cost` draws here against 1,528.
///
/// It was **5573** for a session, and the road was not the mechanic.
/// run73's `callwin` carries all eight frames of `1/23`'s search node
/// for node, and the first to part is 2,170 of **5572** — the diagonal
/// from `(216, 123)` to `(217, 124)`, a footprint tile of player 1's
/// Farm `o 2012` that was **road** here and plain ground there.
/// `valid_roadcoord`'s occupied arm lets a road through a footprint and
/// refuses everything else, so one stray tile of tarmac opened a door
/// the original keeps shut, and every node after it was somebody
/// else's. The tarmac is `BuildType::mask_me@006312a0`'s road arm,
/// which this crate did not have: a footprint tile of a type that does
/// not connect to roads has its road **taken away** when the building
/// starts (`docs/ROADS.md` §9.5). It is also the last of run72's three
/// unexplained mask residues, 770 frames earlier. With it the word runs
/// to **5786**, by draw and by sequence.
///
/// It was **5786** for a session, and the draw was the **only turn
/// either side spends in 5,800 frames**:
/// `Guy::set_anim+0x97a < Guy::do_turn+0x4a < Unit::move_step+0x389`,
/// the far turn-in-place arm, whose idle roll only a guy with
/// `guy_flags & 8` and no `CHAR_TURN_RIGHT` in its packet ever pays.
/// Six units were moving and exactly one **packs** — the AI's Merchant
/// `1/24`, `docs/ANIM.md` §4.8's own row — so the unit was named before
/// run74 was booked.
///
/// The turn was a symptom. run74's window puts the two merchants side
/// by side and they are **walking to different rares**: the original's
/// order is `MOVE_TO (40344, 14232)` on a seven-node path north-east
/// and this crate's `(31800, 21816)` on a sixteen-node path across the
/// map. `think_merchant` scores `LeaderData::new_rares`, and this
/// crate's list held two goods where the original's held three.
///
/// The missing one is the harness's, not the simulation's.
/// `Sim::reveal_fog` is reached from one place — `World::set_seen`
/// answering that `seen2` **changed** — so a good is offered to a
/// leader once for the life of a game; and [`build_sim`] *installs*
/// the dump's `seen2` rather than walking the sweeps that produced it.
/// Every offer the original had already made when the block was
/// written was therefore skipped, unrecoverably: the cells are seen,
/// so `set_seen` can never answer true for them again. The `SILK` at
/// `(40320, 14208)` was seen at game start, so it is first in the
/// original's list and worth the full 200 against the 190 and 180 of
/// the two this crate had. `Sim::seed_new_rares_from_fog` replays
/// those reveals once, after the goods and the leaders' `human` bits
/// are in, and the word runs to **6080**.
///
/// It was **6080** for a session, and that frame was **41 draws the
/// original spends none of**: the AI scout `1/0` arrives at its
/// explore target, goes idle and runs the whole of `docs/SCOUT.md`,
/// where the original's is still walking and the frame is birds and
/// farms alone. The scout was not the mechanic. run75 puts the two
/// walks side by side and they take the **same order to the same
/// cell on the same frame** — 5851, an eight-node path the capture
/// prints node for node identical — and the original's arrives
/// **seventy-one frames later**.
///
/// The seventy-one frames are a speed. `UnitData::get_speed`'s third
/// layer halves a land unit's step while it stands on a tile carrying
/// `0x800` with its own `z_internal` not above zero, and this crate
/// had **none** of that layer: [`sim::Sim::get_speed`] answered the
/// cached aura speed for everything that is not an animal. run75's
/// `z_internal` is 14 on 5948, 0 for all of 5949–6089 and 17 on 6090,
/// and the step is 34 outside that span and 17 inside it — the river
/// bed south of the AI's second city
/// (`run75_s_window_is_the_scout_s_walk_down_the_river`,
/// `docs/MOVEMENT.md`). With it the scout is on the original's point
/// for every frame of the window and the word runs to **6151**, whose
/// own frame is one figure draw: `Guy::move+0x19f` here against
/// `Guy::inc_time+0x271` there.
/// **6463 until 2026-09-04**, and that frame was one draw: the
/// original spends a `Guy::set_anim+0x97a < Guy::do_turn+0x4a <
/// Guy::turn_towards+0x69` this crate spent none of. run18b is run53's
/// own game (`rngcmp`: 6,601 frames, zero differing) and its window
/// covers it, so the spender was named from the disk rather than from
/// a capture: the Merchant `1/26`'s **crew figure**, standing on its
/// offset at (39471, 18769) and turning from -1153564672 to its
/// leader's -1605566464 in that one frame. See
/// [`LONG_WORD_EAST_INDIES`] for the mechanic.
///
/// **6582 for a session**, and that frame was one `make_stuff` draw
/// the original spends and this crate did not: `+0x63d`, the expiry
/// over the slot it just bought. The slot is the citizen at 5 and the
/// buy is gated on its `val`, which the original offers at **714** and
/// this crate at **0** — because `create_units`' `base` is
/// `LeaderData::pop × 1000 / city_num` and **nothing in this crate
/// ever wrote `pop`** (`research_techs`' `× 200` likewise). It is
/// `CityData::get_pop_value@00738450` summed over the leader's live
/// cities, 1/3/5 by level, and with it the whole tail reproduces the
/// original's 714 to the unit (`docs/AI.md` §27,
/// `cities_tests::a_leader_s_pop_is_one_three_five_by_city_level`).
///
/// **6612 for a session**, and that frame was a unit arriving: three
/// `Guy::init_real` and three `Unit::do_idle` idle rolls the original
/// spends and this crate spent none of. It was **no queue** — the AI's
/// Barracks `1/2016` finishes its construction on that exact frame
/// (`job_counter` 39600 of 42000 at run18b's last block, 100 a frame),
/// and `Build::activate`'s high-water block pays a **British** leader
/// its free archer on the first Barracks it ever holds. The trace says
/// so from the other side: the fifteen functions the original enters
/// for the *first time in 24,000 frames* on 6612 are `Army::add_unit`,
/// `Unit::think_attack`, `Unit::find_melee_target` and their
/// neighbours — the AI's first military unit.
///
/// One archer, three objects. `BRITISH_AGE_FOR_1_ARCHER` is 0 so the
/// ladder pays one at Ancient, and `Objects::init_unit` loops
/// `uber_size` times: a Bowmen is `UBER_SIZE 3, CREW_SIZE 0` and
/// `UnitTypeData::squad_size` is written **1** by `UnitType::init` and
/// never again, so the squad is three one-figure units on an
/// `o_up`/`o_down` list (`crate::nations`, `docs/CITIES.md` §4.3).
///
/// **6650 for a session**, and that frame was the squad's **first
/// order**: one `Unit::do_move+0xe84 < Unit::do_group_move+0x148 <
/// do_group_attack_to+0x11` the original spends and this crate spent
/// none of. Two mechanics stood behind it and both landed
/// (`docs/ARMY.md` §4.2, `docs/ORDERS.md` §8.3).
///
/// The first is *who gives the order*. `Unit::think_attack@005f5a80`'s
/// **head** joins an army before its target search runs, and that is
/// how the AI's first soldier gets into one; the squad lands in leader
/// 1's **army 1** — every army being empty, `find_local_army`'s
/// `90,000,000` and its `<=` hand the last valid slot the win — whose
/// tick is `frame ≡ 250 (mod 256)`, which is 6650. There
/// `Army::do_forming` issues `Group::action_siege_attack_to`.
///
/// The second is *what the order is*. A land formation of two or more
/// takes a **`GroupMoveOrder`**, and `Unit::do_group_move@005e79a0`
/// runs `do_move` for the **leader alone**: three archers marching
/// spend one grid draw between them where three independent moves
/// spend three. Two readings inside it moved the number further:
/// `Group::update_positions` rotates the slot table by the bearing to
/// the leader's **waypoint** and not by its heading (`7138e1`), and
/// §4.3's **group** arm of the soft-collision table — two members of
/// one group walking `GROUP_MOVE`/`GROUP_ATTACK_TO` pass through each
/// other — is no longer a seam now that this crate has a group to ask
/// about. Without the last one the squad stood blocked on its own
/// leader at 6716.
///
/// **6736 for a session**, and it was not a unit arriving at all — it
/// was three units **converting**. The stack names it whole:
/// `Guy::init_real+0x52 < Unit::set_type+0x40c < Leader::gain_tech
/// +0x1071`, three of them, and then three extra
/// `Guy::inc_time+0x271` because `init_real` leaves the clock at zero.
///
/// 6736 is the frame the AI reaches the **Classical Age**, and its
/// leader is British: `gain_tech` step 13's `BRITISH_ARCHER_UPGRADES`
/// block hands a British player every Barracks unit of the Bowmen line
/// whose prerequisites the gain completes — **Archers** — and step 7's
/// object half then converts the three standing Bowmen objects in
/// place. Neither half existed here: `free_rules` was **empty**
/// (the shape was implemented and the table was never loaded) and
/// `Gained::UnitUpgrade` had no consumer. `docs/TECH.md` §7, §13.
///
/// **6779 for a session**, and it was the AI's own sweep: two draws
/// inside `strategy_all` the original does not spend, on the machine's
/// **step 5** — `upgrade_units`, one roll per eligible type. The two
/// types were **Slingers** and **Javelineers**, and the reason they
/// were eligible is not in the AI at all.
///
/// `Leader::init` lays the starting position down **after** the
/// leader's nation is set, and its unit arm is `has_preq &&
/// tribe_can_type` (`docs/TECH.md`, "The starting position"), so which
/// unit types a player owns at frame 0 is a *function of the nation*.
/// This harness had the order the other way round: [`build_sim`] calls
/// `Loaded::sim`, which calls `Sim::start_techs` for every player, and
/// only then reads the `LEADER` records and calls `Sim::set_tribe`. So
/// every capture was built with its leaders' opening tech set computed
/// for **`tribe = 0`, the Aztecs**. run53's British AI started owning
/// `Atl-Atls` — the Aztec light-infantry variant, `TRIBE_MASK 0x1` —
/// and *not* `Slingers`, whose mask excludes the Aztecs; Slingers was
/// therefore RESEARCHABLE rather than AVAILABLE, and Javelineers
/// behind it, so `upgrade_units` offered both the moment the AI's
/// Barracks finished. The starting position is now re-laid once the
/// nations are known, and the two draws are gone.
///
/// Three unnamed sites were named in the same pass, because the AI's
/// draws all read as the coarse `strategy_all` mark and any one of
/// them parted the *sequence* a frame after the count: the matchup
/// bias in `create_units` and in `upgrade_units`
/// ([`sim::ai::ai_units::SITE_UNIT_BIAS`], [`sim::ai::ai_units::SITE_UPGRADE_BIAS`])
/// and `create_buildings`' wonder pair
/// ([`sim::ai::ai_build::SITE_WONDER_MOD`], [`sim::ai::ai_build::SITE_WONDER_SCALE`]).
///
/// **6782 until 2026-09-04**, and it was a building this crate bought
/// and the original did not: both sides spent `make_stuff`'s two
/// `+0x221` expiry draws over the head's type, and only this crate went
/// on to `produce_building`'s two `+0x1805` jitter draws and to the two
/// `+0x63d` expiries over the slot it had just bought. The head was the
/// same and the *buy* was not — because the head's own buy never
/// happened here. The head was two **Longbowmen**, and
/// `Leader::produce_unit`'s military-trainer arm searches
/// `mil_trainers` (`LeaderData+0x6e50`), a list **nothing in this crate
/// ever wrote**: it was `Vec::new()` at `Leader::new` and stayed empty
/// for the whole game, so the AI's Barracks was invisible and the two
/// Longbowmen were never queued or paid for. The original paid 62
/// timber and 102 metal for them, which is exactly what puts the
/// University in slot 1 out of reach on the next line of the same
/// function. `Wall::increment_stats@00643270` files an active military
/// trainer and `Wall::decrement_stats@00642da0` takes it out again
/// ([`sim::Sim::mil_trainer_open`], `docs/AI.md` §29).
///
/// It was **6848** for one item, and that item was the **march**: the
/// AI's Archer squad ran ahead of the original's because this crate
/// stepped 26 flat where the captain steps `26, 13, 26, 26, 13`. The
/// halving is `unit_masks & 0x100000`, the one-shot a **soft** collision
/// leaves behind — a squadmate in the way is squeezed past rather than
/// stopped for, and the price is the next step's half
/// (`docs/COLLISION.md` §4.3, §7, `docs/ORDERS.md` §15). The bit was
/// written and nothing read it; `move_step` reads it now.
///
/// It was **6862** for one item, and it was one missing
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` — the blocked walker's
/// stand (`sim::units::anim::SITE_BLOCKED`, `docs/COLLISION.md` §5), where the
/// squad meets the standing citizen `1/13`. The stand was not the
/// mechanic: what the record showed was that on that frame the original
/// **ungroups the squad** and this crate did not. `move_step` answers 0
/// from exactly three places — blocked and still owing a turn, blocked
/// and handed to `resolve_unit_collision`, and a tile the world refused
/// — and `do_group_move` reads that 0 on both sides of the formation,
/// the leader's through `do_move` and the follower's straight off
/// `move_step`. Every one of them degrades the group move into N
/// independent moves (`docs/ORDERS.md` §8.3, `docs/COLLISION.md` §5.3).
/// This crate answered `Did::Something` from the two collision arms, so
/// the Archers stayed in formation for the rest of their march where the
/// original scatters them onto three world-grid paths of their own.
///
/// **6982**, and it is `Leader::produce_building+0x1805` where the
/// original is still in `Leader::make_stuff+0x221`: the AI buys a
/// building here that the original does not — the same shape as the
/// 6782 row above, and an economy question rather than a movement one.
///
/// **6994** was the second squad's own order, and it was neither the
/// marching Archers' path nor `come_out`: `Unit::add_to_army@005f7740`
/// walks a joiner to the army's first member, and this crate never
/// issued that walk (item 250, `docs/ARMY.md` §4.3).
///
/// **7176** for one item, and the unit going idle was a **builder**.
/// The AI's Tower `1/2017` finishes on that frame in the original —
/// `job_counter` 90800 → 0, `construct_hits` 749 → 750, `flags` 3 → 7 —
/// its citizen `1/20` drops the `BUILDORDER` and takes `idle 1`, and
/// `Unit::do_idle+0x7d` rolls the anim this crate did not. The clock is
/// why: `constr_time` reads **90909** there and 100000 here, the Tobacco
/// rare's ten per cent (`TOBACCO_BUILDING_SPEED`). The rare arrives on
/// the original's own frame — 6751 — and the **bake** was missing:
/// `Leader::gather@006ce280` raises `0xc000000` when the mask moves, the
/// unit-stats flag *and* the wall-stats one, and this crate raised only
/// the first (item 261, `docs/CITIES.md` §3.2).
///
/// The widening that found it refuted the briefed candidate first. The
/// field diff parts at **7163**, thirteen frames earlier and on all six
/// of the AI's soldiers: `UnitData::is_captain@0046ceb0` is `o_up < 0`
/// and this crate had it as "on the map and inside nothing", so an army
/// of two three-figure squads counted six captains where the original
/// counts two, `Army::release_mustering`'s `n < 5` let it march, and the
/// group attack-to its 256-frame tick issues on 7162 never went out
/// (`docs/ARMY.md` §3.3, §7;
/// `run79_s_window_is_every_unit_s_whole_record`).
///
/// ~~**7455**~~ — eight draws against seven, this crate spending a
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` the original does not:
/// `1/36` inside `1/17`'s disc, 94 units adrift because the army's
/// 7418 tick put every follower of the formation on the wrong side of
/// its leader (item 267, `docs/GROUPS.md` §6.3's tail negation).
///
/// ~~**7584**~~ — forty-eight draws against forty-nine, the original
/// spending a `Guy::set_anim+0x97a < Guy::move+0x19f` at index 24 that
/// this crate did not: **a gaia bird's arrival stand**, and the whole
/// of it was `Unit::do_air_physics`'s own `set_new_location(x, y, 0,
/// 1)` — `param_3` zero, so the figure is told where to be and not put
/// there and lags its unit by a step. `Guy::move` then reads `des ==
/// pos` as *the bird did not move this frame*, which on a bird pinned
/// against the world's edge by `WorldData::restrict` is true. This
/// crate teleported the figure with the unit and skipped `Guy::move`
/// for a bird entirely (item 284, `docs/SYNC.md` §3.9, "The arrival
/// stand"). 7584 now agrees **49 for 49, entry for entry**, and `1/3`'s
/// spot on block 7585 — the value diff beside the word — closes with
/// it.
///
/// ~~**7585**~~ — the AI rather than the animals: seven draws against
/// nine, parting at index 2 where the original spends a
/// `Leader::make_stuff+0x63d` ([`sim::ai::ai_make::SITE_EXPIRE_SLOT`],
/// `docs/AI.md` §2.6) this crate did not. Item 287 read that as the AI's
/// stockpile and run91 refuted it (§34); item 295 found the head of the
/// make list instead, and under the head **`census_units` reading the
/// wrong role word over the wrong objects** (§35). The sweep tested
/// `role & 0x10000` on [`sim::combat::Profile::roles`], whose `1 << 16`
/// is `CARAVAN`, and counted every figure of a squad as a unit of its
/// own — so leader 1's army read as one caravan, `land_army` came out 1
/// rather than 3, the land branch's `base × 100` arm ran, and the
/// product wrapped into `create_units`' `val < 0` guard. With the census
/// right the frame agrees nine draws for nine, the bird's stand at index
/// 4 included.
///
/// **7679** is where it stands: four draws against three, parting at
/// index 1 where this crate spends a `Guy::set_anim+0x97a <
/// Unit::move_step+0x823` against the original's `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`.
/// **7679 until the `get_loc` seam closed, 2026-09-17** (items 312 and
/// 314). The site above is a **blocked** step and not the walk (ANIM §4's
/// caller table), so the frame was a position question: on run89 the AI
/// squad `1/37`, `1/38`, `1/39` parts on 7675, the block after a
/// `GROUP_ATTACK_TO`, because the leader's chain carries one extra head
/// waypoint from an identical start and goal. run92 — captured for this,
/// `GROUPS` over [7670, 7686) with `DEATHS` off — says the head is the
/// seam and not `find_wpath_from`: on 7674 group 64 carries
/// `(ox, oy) = (36303, 23348)`, 6981 from the leader at (43174, 24583) so
/// `get_loc`'s first arm refuses, while the order's own destination
/// (36600, 23400) is 301 away and inside the `0x180` the second arm
/// allows. The original's group location is therefore (42877, 24531) —
/// cell (55, 31) against the leader's own (56, 32), one diagonal cell,
/// and exactly the cell of the waypoint this crate emitted. Both
/// `vector_dist` operand pairs came off the listing; the decompiler loses
/// them. `MoveOrder +0x4`/`+0x8` is `x`/`y` by the type record and not
/// `orig_x`/`orig_y` — GROUPS §6.3 said "origin" and was wrong.
/// **7930 until `do_marching`'s empty-target arm, 2026-09-17** (item 317).
/// 7930 is the **first** `Army::find_target` draw in the whole 24,000-frame
/// game — dated off run53's own trace with no capture — and every one after
/// it falls on `frame % 256` in {250, 248}, ARMY §5's army slot.
/// `Army::process` re-reads status between its dispatch ifs, so
/// `do_mustering`'s `status = 2` reaches `do_marching` in the **same** tick
/// still holding `target_o = -1`, and the original's
/// `if (iVar4 < 0) goto LAB_006f3fb2` makes an empty target the retarget
/// branch. One clause — `retarget = target.is_none()` — and the frame
/// agrees ten draws for ten, entry for entry. run92's `GROUPS` window,
/// taken for item 314 and never read for this, is what killed the muster
/// hypothesis: group 64 is num 12 on 7673/7674 and 15 on 7676, matching
/// this crate's `num_standard` exactly, so both sides release on the same
/// tick. Two of the ten draws were unnamed on **both** sides until this
/// item — `rondata::trace` carried neither `006f6dc0` nor `006f718f`, so
/// the sequence word had been comparing a symbol against a hex string.
/// **8030 for one item, and the frame was a whole subsystem returning
/// zero** (item 319). The extra `Unit::do_move+0xe84` was not the army's
/// at all but the AI scout `1/0`'s: [`sim::Sim::scout_danger`] answered a
/// flat 0 behind a comment claiming `World::danger_half` was keyed
/// differently, and it is keyed identically — the grid itself has been
/// diff-backed against run64 the whole time. run94's block 8002 is the
/// value diff: the original sends the scout to (4344, 32760), cell
/// (5, 42), where this crate sent it to (2808, 31992), cell (3, 41), with
/// frame 8001 spending the same 38 draws on both sides entry for entry.
/// The word moves **one frame**, which is what a dense region looks like:
/// the successor is already dated and asserted at 8002.
/// **8031 until a building's own memory was parsed** (item 322). The
/// writer nothing had named is `Wall::check_ever_seen@0063ce70` →
/// `Wall::update_local_seen@0063ed50`: a building ors the **current**
/// line-of-sight plane over its footprint into `WallData::ever_seen`
/// every eighth frame (`frame & 7 == who`, `Wall::process`'s first
/// statement), and the first time a non-owner leader appears there it ors
/// `ever_seen | visible | (1 << who)` into `seen2` over that footprint
/// grown one tile each way. Not `visible`, not a disc, not
/// `update_seen(0)` — and the dump had printed it all along: `BUILDDATA`
/// writes `ever_seen`/`ever_seen_completed` under `BUILDS=1` and nothing
/// had ever parsed them. At block 8002 exactly two of player 0's seven
/// buildings read 3 — the capital `0/2000` at half-cell (8,80) and
/// `0/2001` at (11,74) — and those are the centres of the two patches
/// item 320 could not account for. `VISION.md` §6.1.
///
/// **The figure is 8182 and not 8186**, and the difference is this
/// constant's own contract: `run53_…_put_the_ceiling_where_run33_did`
/// asserts it as a floor on the **word and the sequence both**, and 322's
/// landing parts them — the draw *count* first differs at 8186 (ours 6
/// against 54, at index 4 on an unnamed `602129`) while the draw
/// *sequence* first differs at 8182 (`Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d` against `Leader::make_stuff+0x63d`). A floor is
/// the lower of the two or it is not a floor, so the gain over item 319's
/// 8031 is **+151**. The worker reported 8186 in good faith; taking it
/// unread would have pinned a ceiling this tree does not reach, and the
/// test said so on the first run.
///
/// **8182 → 8186 on item 323**, which closes the gap the paragraph above
/// describes: the sequence now parts where the count does.
/// `civilian_value`'s scholar gate is
/// `bucket[knowledge] <= (resource_cap[food] / 16) * 3 / 2`
/// (`create_units@006c40a0:1122-1127`, both operands straight out of
/// `LeaderDataEncrypt` — `+0xc` is `bucket[3]`, `+0x30` is
/// `resource_cap[0]`, settled by the type record), and this crate called
/// `Sim::mod_resource_cap`, which halves on Easiest. 2000 → 1000 turned
/// the threshold 187 into 93 against a stockpile of 159, so the AI's
/// Scholar was never offered at sim-frame 8180, `make_stuff` bought no
/// slot at 8182, and step 6's expiry walk never spent
/// `Leader::make_stuff+0x63d`. `LeaderData::get_mod_resource_cap` is
/// called exactly **twice** in that whole function, :1229 and :1232, and
/// both are the citizen branch's — an exhaustive enumeration inside the
/// function rather than a sample. `docs/AI.md` §38.
/// **8186 → 8187 on item 328**, which implemented `find_attack_pos`
/// (COMBAT §17) against item 324's own oracle. 8186 now agrees **entry
/// for entry** and the value diff is all six of run19's destinations
/// exact — `1/27` (4344, 29736), `1/28` (4440, 29880), `1/29`
/// (4200, 29496), `1/40` (2424, 30888), `1/41` (2280, 30888), `1/42`
/// (2568, 31320) — from a 46-draw chase split 15+12+11+2+2+4. One frame
/// for a whole mechanic, because 8187 was already behind it.
///
/// **Building it is what found the arithmetic.** 324 specified §17 from a
/// single reading and declined to implement; the implementation then
/// found four errors no reader had — the far arm's `(range+2)*0xc0`
/// needing a *unit* target and so unreachable for buildings, a missing
/// `+ big_radius − 0x30` under `range < 10`, `+0x244` being `big_radius`
/// rather than block radius, and `find_building`'s `0x200` being the flag
/// word and not a radius (read as a radius it found no farm at all). The
/// last five draws were `find_ordered_collision`'s pass over the unit's
/// own group members, skipped here under a seam whose premise had
/// expired: "every unit in every capture so far is ungrouped" stayed
/// true-looking for a month after this probe stopped it being a reason
/// (`docs/COLLISION.md` §9).
/// **8187 → 8201 on item 329, and the crossover.** 8201 is past East
/// Indies' 8193, so this stops being the lower map and the queue's
/// "lower map first" order changes hands for the first time.
///
/// Two causes, not one. `Unit::fight@005fd4d0`'s tail re-enters
/// `Unit::work` through vtable `+0x188` (latched on the action order's
/// `0x10`), so a chase **plans and walks on the frame it is ordered** —
/// the dump's `STACK<TYPE>` block has all six of the probe's units
/// holding path stacks at the end of 8186. And `astar_path`'s unit-grid
/// failure roll (`retry`, `MoveOrder +0x1c`) is what spares `find_upath`
/// from killing `1/28`'s chase. The value diff is `1/28`'s retry 8/7/6
/// and safe 30/29/28, frozen at (36456, 23592), with `1/27` and `1/29` on
/// run19's coordinates for all three frames.
///
/// Shared behaviour on both halves: every chase in the game now plans a
/// frame earlier, and every failed 48-grid search under a transit order
/// delays rather than cancels. `docs/ORDERS.md` §7.10 and
/// `docs/PATHFINDER.md` §21.
///
/// **8272 → 8374 on item 338, and the two counters meet.** 8272 is the
/// game's **first scholar**, and both halves of the difference are one
/// mechanic. `Unit::go_inside@0061a2e0`'s tail is gated on
/// `ObjectData::is_scholar` (`UnitTypeData +0x4` in `0x34`/`0x35`) and
/// snaps the unit onto its host, faces it to angle 0 and calls
/// `set_anim(CHAR_DEFAULT, 1, 1)` — a **fourteenth** caller of
/// `Guy::set_anim+0x97a`, which [`crate::trace::SITES`] had never carried.
/// The forced idle spends its roll in the container's own phase *and*
/// leaves the new guy a real `end_time`, so the wrap this crate used to
/// spend in `Objects::inc_time` never fires: one draw replaced one draw,
/// which is why the **count** never parted here and only the sequence did.
/// Then `Build::train`'s own scholar arm — a scholar trained at a
/// university stays in it, `check_gatherers` rather than `come_out`,
/// unless `BuildData::gather_max` (`+0x80`) is exceeded — without which
/// the same unit `1/44` walked back in and seated itself a second time on
/// 8285.
///
/// **The value diff is run80's**, Great Lakes 23960–24001, 15,700 frames
/// past the word: block 24001 has fourteen scholars sitting on their two
/// universities' exact points. `1/44` — this item's own unit — stood
/// `(24, 552)` off it, the exit ring, and now agrees exactly at
/// `(40416, 25248)`, which is building `1/2019`'s own position; `1/45`,
/// `1/48`, `1/49`, `1/50` and `1/56` join it, six of the eleven compared
/// where none agreed before. The four still out are off by exactly
/// `±(768, 9984)`, which *is* `1/2020 − 1/2019`, so the seating arithmetic
/// is right and which university a scholar walks to is the successor.
/// `docs/CITIES.md` §6.5.2.
///
/// **8374 → 8382 on item 340**, and the same scholar paid for it twice.
/// 8374 is the frame `1/44`'s seating animation ends, and the original's
/// is not an idle at all: `Guy::init_real@005db6b0`'s last statement sets
/// `guy_flags & 0x80` for a `TypeIndex` `0x34`/`0x35` guy, and
/// `Guy::set_anim@005da300`'s own arm on that bit turns the idle roll's
/// variant into an **offset** — `variant + 0x19` for the head of the
/// host's inside chain, `variant + 0x1d` for everyone under it. Those are
/// `SCHOLAR`'s four `Scholar Teach` files, and slot 27 is **103** frames
/// against `CHAR_IDLE1`'s 232: exactly 8272 + 103 − 1.
/// The variant was wrong too — `ObjectData::is_peasant@0046d310` is
/// `UnitTypeData +0x4` in `{0x32, 0x33}` and this crate read it as *any*
/// worker, so the scholar took the peasant-on-a-masked-tile collapse to
/// `IDLE1` where the original's `787 % 100 = 87` gives `IDLE2`; slot 26
/// is 100 frames and only slot 27 lands on 8374. `docs/ANIM.md` §4.11.
///
/// **8382 → 8404 on item 344**, and the frame is the game's first
/// **mine**: 46 draws against 865. `BuildTypeData::calc_gather@00639e40`
/// sends `0x1a3` past the circle walk before it starts, so a mine's site
/// is refused on the distance to the nearest **mountain tile** —
/// `MountainsData::find_nearest@0089cd30`, against `gather_radius * 0xc0`
/// — and not on the camp's cell survey, which passed eighteen of
/// `produce_building`'s friendless candidates where the original passed
/// nine. Then `find_gather_tcoords@0063bdc0`'s metal arm takes the
/// range's tiles whole: 244 in the component, 37 of them
/// `SURFACE_FOREST`, **207** left, and `4 × 207` shuffle draws this crate
/// had never spent. The mine lands at `(41088, 25920)`, the original's own
/// position for `1/2021`, and `great_lakes_first_mine_lists_its_mountain_range`
/// pins the list against run80's own record. `docs/ECONOMY.md`, "The
/// mine's range".
///
/// **8404 → 8464 on item 346: the scholar's teach slot does not
/// restart.** 8404 is `1/44`'s first wrap on slot 25 — `Scholar Teach1`,
/// thirty frames, entered at the 8374 wrap — and the original spends a
/// second `Guy::set_anim+0x97a < Guy::inc_time+0x271` on it that this
/// crate did not. run97 is what settled it: Great Lakes' first value
/// window over `[8029, 9348]`, and `1/44`'s slot over its 1,320 blocks
/// goes 27→25→25→28→27→25→25→25→27→25→…→26, which a
/// `set_anim(same, 0, 1)` restart cannot produce.
/// [`sim::units::anim::Sim::seated_scholar`], `docs/ANIM.md` §5.1.
///
/// **8582 was the AI's first market draw** (item 348). `Leader::make_stuff`
/// calls `use_market` first thing, and `use_market@006c91c0+0x1ed` is the
/// one `game_random` step in the whole market — the offset its sell
/// rotation starts from. It fires on 34 frames of run53 and on none below
/// 8582, because the ability is **Coinage** (`BUY_SELL`'s own `PREQ0`,
/// Commerce 2) and not the Market building (Barter, Commerce 1) this crate
/// had been reading it off. A wealth shortfall enters the sell branch
/// without a price, so the draw is exact where it is taken.
/// [`sim::ai::ai_make::SITE_MARKET_SELL`], `docs/AI.md` §40.
///
/// **8628 since item 350**, which is `Unit::do_idle` again and a different
/// unit: 8619's extra idle draw was `1/39`'s, and `1/39` was standing at
/// its destination nine frames early because the AI army it marches with
/// held **fifteen** units where the original's holds nine.
/// `Groups::push_group` kills each member out of the group it was in
/// (`docs/GROUPS.md` §3.2), so §12's probe at 8186 takes its six out of
/// the army for good — and 8442's retarget then turns six units the
/// original leaves walking. `docs/ARMY.md` §3.4.
///
/// **8663 since item 352**, which closed 8442 itself: the army's muster
/// was cell (50, 27) against the original's (58, 29), and two
/// `find_muster_spot` predicates were why. The ring's same-owner spacing
/// test is `vector_dist <= 4` (`6f633a`: `cmp $4` / `jle`), not `< 4`;
/// and `BuildType::mask_me`'s **first** write — `W.flags |= 0x4000` on
/// the building's own cell — was in `docs/CITIES.md` §3.6 from the first
/// reading and in no code, so the ring scored every cell of the AI's own
/// town as open ground. With both, run97's walk-slot band is **empty**
/// and every one of the nine units stands on the original's own
/// coordinates on 8442. `docs/ARMY.md` §13 and §16.9.
///
/// **8985 since item 354**, which put `find_wpath`'s `army` mode on for
/// an AI army: `UnitData::is_attacking` calls the current order's `+0x18`
/// virtual, and that slot is a bare `return 0` in every one of the
/// seventeen order vtables the executable ships, so the clause that
/// turned the mode off cannot fire. `docs/PATHFINDER.md` §22.
///
/// **9182 since item 360**, which gave `Unit::move_step`'s *arrival*
/// arm its own collision block. 9134 was one draw on each side and the
/// original's was a bare `5dac7a` — `Guy::set_anim+0x97a` under
/// `Unit::move_step+0x4e2`, a second `set_anim(CHAR_DEFAULT)` call the
/// trace's table did not name and this crate did not have. The snap
/// arm's block resolves nothing and widens nothing: it consumes the
/// waypoint where the unit stands. `docs/COLLISION.md` §5.2.
///
/// Before that, **9134 since item 358**, which gave the AI the market's trade. The
/// word sat on a `Leader::use_market+0x1ed` this crate spent where the
/// original spent a third `Leader::make_stuff+0x221`, and run97's
/// `BUILDDATA` — widened whole, every building, every frame of the
/// window — said why in one line: the original's University queues two
/// more scholars on 8985 than this crate can pay for. The wealth is a
/// **timber sale** on 8982, which `docs/AI.md` §40 had read as a refusal
/// because it cost only one draw. One draw is also what a sale that
/// covers the need looks like. `docs/ECONOMY.md` §12.
///
/// **9451 since item 389**, which took a unit's shot out of `Unit::fight`.
/// 9415 was five draws against two, and two of ours were
/// `combat::scatter_point` inside `fire_ammo`: this crate's `1/29`
/// launched an arrow at the building `0/2004` on the frame it came into
/// range. The original launches nothing there — its **first**
/// `Objects::add_ammo` in all 24,000 frames is 9425, and the trace's own
/// chain says why: `Ammo::init+0xcd9 < Objects::add_ammo+0x119 <
/// GraphicEvents::execute_game_events+0x40d`. A unit's arrow is added by
/// its attack **animation's** release event, and the frames are in the
/// install — `unit_graphics.xml`'s `<RELEASEEVENT starttime=>`, at
/// `ms × 3 / 200` truncated. `docs/COMBAT.md` §9.0.
///
/// The thirty-six frames it bought are a real fight: 9425 and 9426 are
/// the two archers' first arrows, 9439 and 9444 their second, and every
/// frame between agrees draw for draw. ~~**9451 is the first one landing**
/// — two draws at `Object::take_damage+0xe1` this crate does not spend.~~
///
/// **9451 → 9510 on item 396**, and the two draws were a *launch point*.
/// The original adds the release node's own world position to the guy's
/// before `Objects::add_ammo`, so `1/28`'s `CHAR_ATTACK2` shot flew 27
/// frames here against 26 there and its arrow arrived a frame after the
/// draw it owed. run109 (`AMMO=5` over `[9420, 9480)`) prints the arrow's
/// own `sx, sy`, so the offset is measured rather than derived:
/// `docs/COMBAT.md` §22, and `crates/sim/src/data/launch.rs` is the table.
///
/// The fifty-nine frames it bought are the rest of that fight — **sixteen
/// launches below the word against four**, of which the first nine have
/// their launch point, landing point and flight time checked against
/// run109's own record
/// (`run109_says_great_lakes_s_launches_land_where_the_bow_hand_aims`);
/// the last seven are past run109's window, so the trace's draw sites are
/// all that speaks to them. ~~**9510 parts on `Guy::init_real+0x52`**, a
/// unit coming into existence, which is not this mechanic at all.~~
///
/// **9510 → 10161 on item 442**, and the unit coming into existence was
/// the sixth scholar after all — §47's own reading, closed six items
/// later. The AI's Scholar offer on 9380 is now the original's own
/// number in **both** of its cities, 4,891,136 and 5,755,741 off run114's
/// `RON_LEADER_PROBE` trace (`docs/AI.md` §52.2, §53), and it takes two
/// corrections that had to land together:
///
/// - `City::count_gather_slots` subtracts `BuildData::num_gatherers`,
///   which counts a University's **seated** scholars as well as the
///   `gather_down` chain, so `k` is 6 and 3 rather than 7 and 7 (§51);
/// - and the arm's third multiply is an **independent `if`**, not an
///   `else if` — the listing over `006c528c..006c52f5` — so a city below
///   two thirds takes ×60 ×10 ×5 (§53.1).
///
/// Either alone is worse than neither: the first clamps both cities to
/// §45's 9,999,999 and costs **925 frames** (item 438 measured it and
/// declined to land it), the second leaves the two cities tied on one
/// number and §50's duplicate purchase standing. Six hundred and
/// fifty-one frames, and the first Great Lakes word past ten thousand.
///
/// ~~**10161 parts on `Guy::set_anim+0x97a`**, seven draws against eight —
/// this crate reaches it from `Guy::inc_time+0x271` where the original
/// reaches it from `Unit::move_step+0x4e2`. An animation clocked off the
/// wrong caller, which is not the AI at all.~~ Item 448's widening read
/// the block whole and the animation was **downstream**: the original
/// refused a step this crate took, and §5.4's snap arm rolled the idle.
///
/// **10161 → 10232 on item 456**, and the arm is named by run116, the
/// first `RON_COLLIDE_PROBE` capture (`docs/COLLISION.md` §9). §4.3's
/// group-mate soft arm declines when the *collider* holds a suspended
/// 48-grid search — `UnitData +0x104`, which the PDB calls `openlist` —
/// and `1/31` suspends one on that very frame, which the trace's own
/// `astar_path` proxy prints as a −1 return on `1/31`'s path stack.
/// [`crate::Unit::search`] **is** that field and has been since
/// `docs/PATHFINDER.md` §18; the seam comment that said otherwise
/// outlived it by a fortnight.
///
/// ~~**10232 parts on `Unit::do_move+0xe84`**, 99 draws against 95~~ —
/// item 456's reading of the block, and the squad's walk was the
/// *consequence*. The order list parts a block earlier: on **10232**
/// six of the AI's raiders hold one order where the original holds two
/// (item 463), and the three that then walk are the three whose freed
/// group move had somewhere to go.
///
/// **10232 → 10233 on item 463**, and the arm is
/// `Unit::do_attack@005f1b80`'s own gate. The human's building `0/2004`
/// dies on block 10231 and the original's raiders keep their
/// `ATTACKORDER` on it — `ox 2004 whom 0 uid 4 mandatory 1` — for
/// exactly as long as their reload runs: `1/42` drops it on 10231,
/// `1/28` on 10233, `1/27` on 10239, each on the block its
/// `recharging` reaches nought. Both of `do_attack`'s aliveness tests
/// sit under `ObjectTypeData +0x1e8 attack == 0`, so a unit that can
/// attack never asks; the question is `Unit::fight@005fd4d0:196`'s,
/// and `:102`'s recharging arm returns before it.
/// [`sim::Sim::do_attack`] asked it first, and killed six orders two to
/// eight blocks early.
///
/// ~~**10233 parts on `Unit::fight+0x9b0`**, six draws against four, and
/// the extra pair is the *human* citizen `0/5`~~ — item 464 closed the
/// citizen's pair and the word **held at 10233**, because the frame
/// carries two residues and only one of them was `0/5`'s.
///
/// **Held at 10233 on 2026-09-21, item 464.** `Unit::think`'s step 3 now
/// takes the military bit as well as the attack column, so a citizen —
/// `attack 40`, no `role & 0x10000` — never enters `think_attack`; and
/// `Unit::target_opportunity`'s **flee arm** is modelled, so the hit
/// citizen runs the way the original's does (`docs/COMBAT.md` §34). The
/// frame's draws go **6/4 → 5/4**, and the value diff beside it is block
/// 10234, where `0/5`'s twenty-two rows go to **three**: its `FLEE_TO`
/// lands on the original's own `(792, 31800)`, on the original's own
/// frame, with its heading, its guy clock and its position all agreeing.
///
/// ~~The one draw left is `1/28`'s `Unit::do_move+0xe84`, one frame early
/// — and item 464 named its mechanism … It becomes its group's own leader
/// on the frame it does nothing and plans on the next, which is
/// `do_group_move` running `do_move` for the leader alone.~~ Item 465
/// widened the frame and the mechanism dissolved: `oxx 40 → 28` is the
/// whole of **group 65** on that block — `1/27`, `1/28`, `1/29`, `1/40`,
/// `1/41` and `1/42` every one — so it is not `1/28` promoting itself but
/// `Group::refresh_group_order` re-seating the block, and its early
/// return is what costs the frame (`docs/ORDERS.md` §16).
///
/// **10233 → 10234 on 2026-09-21, item 465.** `Group::action_move_near`
/// carried an invented `g.army.is_some()` line that the original's gate
/// at `705f00`–`705f61` does not have, so the probe's six raiders —
/// pushed out of army 1 on frame 8186, `group 65` in the dump for the
/// next two thousand blocks — held plain `MOVE_TO`s and never entered
/// `do_group_move` at all. With the pushed group given a pool slot and a
/// record, and `unit_masks & 4` carried in its place (which is what the
/// original really exempts a `go_to` group by), `1/28` spends 10233 in
/// the follower arm's re-seat and plans on 10234 like the original's.
///
/// **The value diff**: block 10234's `1/28` rows go **fifteen to none** —
/// `pos ours (4801,30176) theirs (4776,30168)` and `path:length ours 43
/// theirs 1` among them — and the word's own block is now item 464's
/// three `0/5`/`0/2001` rows alone. Across the widening's window the
/// parted keys go **655 → 440**.
///
/// **What 10234 is**: a frame whose whole dumped record agrees and whose
/// draw stream does not — the original spends **204** draws there,
/// `PathFinder::calc_road_cost+0x46` over and over, and this crate spends
/// six. ~~for the same 43-node route~~ — **item 475 struck that clause**:
/// the count is right, the owner is not. ~~`1/28`'s own rows reopen one block
/// later, on 10235, where the route is 240 out in `x` because the
/// formation slot is (`order:move.off_x ours 120 theirs 648`).~~
///
/// **Held at 10234 on 2026-09-21, item 471**, and 10235 is closed:
/// `off_x` is `x mod 0x300`, the destination said twice, so that row was
/// never a slot of its own, and the six slots were the right table turned
/// by the wrong angle. §12's probe queues its walk home at `QUEUE_LAST`,
/// the one queue position `Group::action_move_near` asks
/// `GroupData::get_loc_to` for — where the leader **ends up**, through
/// `UnitData::get_final_loc` — and this crate asked `get_loc`, found the
/// destination under the leader's own feet and took no bearing at all.
/// The bearing is `find_angle` from the **farm** the probe has queued an
/// attack on, `0/2004` at `(2112, 31296)` in run19's own block 8187, and
/// it reproduces the dump's `group_angle 890830848` to the bit
/// (`docs/ORDERS.md` §17).
///
/// **The value diff**: block 10235's `1/28` rows go **sixty to three** —
/// the whole 43-node route is the original's, `path[1..42]` every one,
/// with `path:length` 44 → 43, `order:move.dest_x` 5496 → 6024 and
/// `heading` 1372520448 → 1252851712. What is left is `pos ours
/// (4801,30175) theirs (4800,30175)`, one unit in `x`, said three times.
/// Across the widening's window the parted keys go **440 → 322**.
///
/// **What still holds the word** is the same thing as before this item and
/// it is not the route: 204 draws against six, all of them
/// `calc_road_cost`. ~~The same cost function is what
/// `PROBE_PLAN_PARTED`'s twenty-two entries are — a `y` one or two cells
/// south over three stretches that re-converge, on a route whose start,
/// end and every `x` agree — so one residue now stands in two places and
/// closing it is the next item on this frame.~~
///
/// **Item 475 falsified that, and named the word instead** (`docs/ORDERS.md`
/// §18). `calc_road_cost` has one caller in the executable —
/// `astar_caravan_road`, under `find_road` — so it is the **road**
/// search's, and block 8186, where `PROBE_PLAN_PARTED`'s twenty-two
/// waypoints are planned, prices no road node at all. Two residues. What
/// holds this word is a road search the original runs on 10234 (198
/// nodes) and 10235 (73) and **this crate does not run at all**: the two
/// streams share the frame's first four draws and part on the fifth,
/// which is that search's first. A missing behaviour, not a divergent
/// one, and it is item 478.
///
/// The number is unchanged and the stream was never unaligned —
/// `FLOORS[1].word = 1850` is the *scored* capture's word, where
/// `unwrap_or(last)` means "never parted inside it", and reading that row
/// for this one is the trap `docs/ORDERS.md` §18.2 writes down.
/// [`great_lakes_s_word_draws_are_a_road_search_and_8186_spends_none`]
/// keeps all of it.
///
/// **10234 → 10237 on item 478**, and the search is this crate's now:
/// `BuildType::place_roads` is `find_road`'s third caller and the one
/// that runs, from `Build::process`'s deferred `build_masks & 0x100`
/// arm. The flag is set by `City::regen_roads`, whose **second** writer
/// is `Build::remove_from_city` — the human's farm `0/2004` falls on
/// 10230 and the city's six survivors each replan on the frame
/// `12_240 - o` names. This crate had only `Build::activate`'s call, so
/// nothing was ever flagged; with both writers in, 10234 spends 204
/// draws against 204 and 10235 spends 78 against 78, node for node
/// (`docs/ROADS.md` §1.2, `docs/ORDERS.md` §19).
///
/// ~~**The two numbers this pin is the floor of have separated.** The
/// *count* word is **10244**; the *sequence* word is **10237**~~ — and
/// **they have met again at 10244 on item 483**, which changed no
/// simulation behaviour at all. What parted at 10237 was a *label*: both
/// sides spent seven draws and the sixth and seventh are
/// `Ammo::do_damage@00678060`'s puncture pair, which
/// [`trace::SITES`](crate::trace::SITES) did not carry — so the
/// original's read `678cb9`/`678cde` against this crate's unattributed
/// `projectiles` phase mark. 10242 and 10249 were the same shape, and
/// those three frames are the only ones in 24,000 where either side
/// takes the draw. With `sim::combat::fight::SITE_PUNCTURE_X`/`_Y` named and
/// both addresses in the table, all three agree draw for draw, the
/// sequence word rises to the count's 10244, and the whole
/// 24,000-frame label dump is unchanged on every other frame
/// (`docs/COMBAT.md` §39).
///
/// So this is again **one** number, and ~~the next thing on it is a
/// simulation disagreement: 10244 spends four draws against three and
/// parts at index 1, ours `Guy::set_anim+0x97a < Unit::move_step+0x823`
/// — the blocked stand — against the original's `Guy::inc_time+0x271`
/// wrap.~~
///
/// **Item 487 closed 10244 and the two numbers moved together to
/// 10277** (`docs/ORDERS.md` §20). The blocked stand was `1/27` walking
/// into `1/29`, and `1/29` was standing because this crate held it
/// there: `Unit::ungroup_move_order@005fd140` **re-heads** the plain
/// move it makes (`remove_current` then `LinkListBase::add`, which
/// prepends) where this crate rewrote the order where it stood, and
/// `do_move@005f7b30`'s dead-target re-path is gated on
/// `vector_dist(unit − move.dest) <= 0x480` where this crate re-pathed
/// unconditionally. With both, `1/29` takes the original's own 43-node
/// walk home on 10240 and `1/27` walks past.
///
/// ~~The word's shape is unchanged one raider over: **10277 spends seven
/// draws against six**~~ — **item 489 closed 10277 too, and the whole
/// blocked-stand family with it**. `1/40`'s hard collision with `1/41`
/// and the two `half_step` rows beside it were one arm declining:
/// [`sim::Sim::same_group_soft`] asked `army_of` where
/// `detect_unit_collision@00617060:307` asks `UnitData +0x80`, a
/// `Groups::list` slot, and a **pushed** group's members are in no army
/// at all — every raider of this probe since item 465 put them in the
/// pool (`docs/COLLISION.md` §11).
///
/// ~~**10294 is a different mechanism.**~~ **Item 494 closed it, and the
/// draw the brief named was the last link of a chain sixty blocks long.**
/// `Unit::do_idle` ran there in the original because its citizen `0/5`
/// had arrived with an **empty** order list; this crate's had a second
/// order under the flight, because `think_peasant`'s human gate read
/// `LeaderOptions +0x8` as the number of idle frames to wait when it is
/// the **index of** that number — `2` selects `0xc`, so the wait is 12
/// and this crate used 2 (`docs/ORDERS.md` §21). Nothing in `do_idle`
/// was wrong; the citizen simply should not have been idle-tasked at all.
///
/// ~~**10303 is `1/51`'s animation clock.**~~ **Item 497 closed it, and
/// the clock was never the mechanism.** Ours spent three draws against
/// the original's four, the extra `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`, and block 10304 held two rows of the same unit
/// — `g.cur_time` 30 against 0, `g.last_time` 29 against −1. `1/51` is a
/// **scholar** seated in a university: on 10274, thirty blocks under the
/// word, both sides wrapped a slot together and re-rolled, the original
/// took `0x1d` and this crate `0x20`, and thirty frames later the
/// original's 30-frame teach slot ran out where this crate's 118-frame
/// one had ninety left. `set_anim:332`'s `param_2 == 0x20` walk examines
/// **every** member of the host's chain, the guy asking included
/// (`docs/ANIM.md` §4.12).
///
/// ~~**10582 is a production frame, and the market says so twice.**~~
/// **Item 506 closed it, and the cause spends no draw at all.** The
/// sequence parted at index 0 with the counts equal — ours
/// `[make_stuff+0x221 ×2, make_stuff+0x63d]` against theirs
/// `[use_market+0x1ed, make_stuff+0x221 ×2]` — the count parted one
/// frame later at eight against three on five
/// `Leader::create_units+0x642`, and block 10583 held one row,
/// `1/2018 queue:queued` 1 against 0. All three are **one purchase five
/// frames earlier**: `Leader::market_speculation@006c8110`, the
/// rotation's `Setup` step, buys a hundred food for **128** wealth on
/// sim-frame 10576 (run117, block 10575 `93 86 128 269 100 0` → block
/// 10577 `194 86 0 269 100 0`) and this crate's buy and sell passes were
/// a declared seam. With no wealth the original's `can_pay` refuses the
/// head this crate bought, its `use_market` spends the sell draw, and
/// its step machine disarms where this crate ran a second pass
/// (`docs/ECONOMY.md` §13).
///
/// ~~**10817 is `1/28`'s collision.**~~ **Item 515 closed it, and the
/// collision was a consequence of a position 370 units out.** This
/// crate's `1/28` stood 370 east and 242 north of the original's — about
/// fifteen frames of its own walk — and so collided with a gaia animal
/// that sits in the same place on both sides and never moves. The block
/// could not say so, because `1/28 pos` first parted **583 blocks
/// earlier**, on 10235, which was parked 477. Both sides start that walk
/// from the same point with the same facing and the same `last_speed`;
/// the step parts at once, ours `(25, 7)` against theirs `(24, 7)`, and
/// the original's own sine table gives `(25, 7)` for a distance of 26 and
/// `(24, 7)` for 25 — so the trig agrees to the bit and only the distance
/// does not. `1/28`'s `myspeed` is 26 and it walks at 25, its group's
/// (`docs/GROUPS.md` §18).
///
/// ~~**10834 is the same raider, and the residue is one frame of the
/// cap.**~~ **Item 518 closed it, and the writer was neither a member
/// nor the order stack.** Ours spent three draws against two there, the
/// extra `Guy::set_anim+0x97a < Unit::move_step+0x823`, over a position
/// one world unit out from 10242. 515 booked it on `1/40` holding an
/// `ATTACK` where the original holds its `GROUP_MOVE`; the dump holds the
/// `ATTACK` at the head too — the log writes newest first — and no member
/// of group 65 reports on either side. What drops the cap to 25 on frame
/// **10241** is `Groups::process@006fa210`, one pool slot per player a
/// frame, and 10241 is slot 1's frame: player 1's slot 1 is `group 65`
/// (run120's per-frame coverage; `docs/GROUPS.md` §19).
///
/// **11185 is a market frame, 351 frames on.** Ours spends **nine**
/// draws and the original **eight**, parting at index **2**: ours
/// `Leader::use_market+0x1ed` against the original's
/// `Leader::make_stuff+0x221`. No dump on disk reaches it — run100 ends
/// on block 10899 — so its widening was owed ([`WIDENINGS`]). Item 520
/// paid it with run123, and the word **did not move**: the delta above is
/// still the word's, and the block — 11185, where slot 1 of the make list
/// parts — is `run123_s_word_frame_is_widened_whole`'s.
///
/// **11185 → 11531 on item 327, and the widening named the mechanism.**
/// run123's slot 1 was an emptied Merchant slot in the original and a
/// Cataphract here, because `create_units`' merchant arm read a
/// `known_rares` nothing wrote. `plan_strategy`'s step 9 is the writer,
/// `calc_gather` sums it, and the arm now offers the original's Merchant
/// on every block of nine captures (`docs/AI.md` §55). The new word's
/// delta: ours **four** draws and the original **three**, parting at
/// index **1** — ours `Guy::set_anim+0x97a < Unit::do_idle+0x7d` against
/// the original's `Guy::set_anim+0x97a < Guy::inc_time+0x271`. **Past
/// every dump on disk**: run123 ends on block 11459, so the word's block
/// is owed a capture ([`WIDENINGS`]); 11185's own block stays in
/// `run123_s_word_frame_is_widened_whole` as the value diff of the move.
/// **Item 533 took the capture, run125, and held the word**: its block is
/// in `run125_s_word_frame_is_widened_whole`.
///
/// ~~**11531 is `1/34`'s arrival, two frames early.**~~ **Item 539 moved
/// it 11531 → 11582, and the mechanism was the collision probe, not the
/// march.** The formation hop 533 named was the leader `1/37` reaching its
/// waypoint a frame early, 22 units ahead on half steps it missed; each
/// miss was a soft-collision flag, and the two flags that parted with
/// every unit cell agreeing were `collide_here`'s fast path stepping two
/// cells past an **empty** world cell, where the original does not
/// advance at all (`docs/COLLISION.md` §4.2). The new word's delta: ours
/// **948** draws and the original **9**, parting at index **5** — ours
/// `Leader::produce_building+0xc99` against the original's
/// `Guy::set_anim+0x104b`. **Its block is on disk**, inside run125, and
/// `run125_s_word_frame_is_widened_whole` holds it; this is the delta, the
/// widening is the block.
///
/// ~~**11582 is a Mine the original does not place.**~~ **Item 545 moved
/// it 11582 → 11757, and the mechanism was two arms of `get_cost`, not
/// the make list's order** (`docs/AI.md` §56). `MILITARY_UNIT_DISCOUNT`
/// was never applied, so from 11183 this crate held three metal fewer;
/// on 11579 Militia (80 metal) read unaffordable, its offer took
/// `0x40` for `0x100` and sank below the Mine. With the discount the
/// lists agree, and the frame asked for the Phalanx's **research**, which
/// needed `get_cost`'s research arm and `produce_tech`'s unit route: the
/// original queues it at `1/2016` for 90 food and 54 metal, and so does
/// this crate now. The new word's delta: ours **7** draws and the
/// original **8**, parting at index **0** — ours
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` against the original's
/// `Guy::set_anim+0x97a < Unit::move_step+0x823`. **Past every dump on
/// disk**: run125 ends on block 11599, so the word's block is owed a
/// capture ([`WIDENINGS`]); 11583 stays in
/// `run125_s_word_frame_is_widened_whole` as the move's value diff.
/// **Item 554 took the capture, run130, and held the word**: its block is
/// in `run130_s_word_frame_is_widened_whole`.
///
/// ~~**11757 is army 2's `1/62` stopping a frame late.**~~ **Item 557
/// moved it 11757 → 11806, and the mechanism was the back-pointer**
/// (`docs/GROUPS.md` §23). `UnitData +0x80` is its own state in the
/// original: `Group::add` normalizes a small group at every step, so the
/// squad `1/62`–`1/64` joined army 2 on 11424 as `1/64` alone, and
/// `Group::sort` on 11512 killed that stray follower — clearing its
/// pointer — and re-added the squad without writing one. `1/64` then
/// walked uncapped and `1/62`'s detour of 11688 went around it where the
/// original's does. The new word's delta: ours **7** draws and the
/// original **6**, parting at index **1** — ours
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` against the original's
/// `Unit::resolve_unit_collision+0xb52`. **Past every dump on disk**:
/// run130 ends on block 11799, so the word's block is owed a capture
/// ([`WIDENINGS`]); 11758 stays in `run130_s_word_frame_is_widened_whole`,
/// pinned empty, as the move's value diff, and
/// `run134_s_pool_list_is_the_original_s` holds the pool lists the move
/// rests on.
///
/// ~~**11806 is `1/37` stepping where the original's waits.**~~ **Item
/// 560 moved it 11806 → 11903, and the mechanism was where the soft
/// one-shot is set** (`docs/COLLISION.md` §12). `detect_unit_collision`
/// raises `unit_masks & 0x100000` only when its nine-cell walk ends
/// without a hard hit; this crate raised it on any soft candidate, so
/// `1/37`'s sweep of frame 11804 — a group-mate soft, then `1/64` hard —
/// left a half step the original never has, and `1/37` stepped on 11805
/// where the original's waited to 11809. The new word's delta: ours
/// **5** draws and the original **4**, parting at index **1** — ours
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` (`1/64`'s stop) against
/// the original's `Guy::set_anim+0x97a < Guy::inc_time+0x271`. **Past
/// every dump on disk**: run135 ends on block 11859, so the word's block
/// is owed a capture ([`WIDENINGS`]); 11807 stays in
/// `run135_s_word_frame_is_widened_whole`, pinned empty with every block
/// after it, as the move's value diff.
///
/// ~~**11903 is `1/62`'s detour round `1/27` going south where the
/// original's goes north.**~~ **Item 566 moved it 11903 → 12038, and the
/// mechanism was the pathfinder's validity memo** (`docs/PATHFINDER.md`
/// §24.6). `valid_ucoord` caches its verdicts in `PathFinder +0x50`, and
/// only `kill_lists` empties it. Every finder calls that after its search
/// and on none of its early returns. So `1/27`'s `find_upath` on 11901,
/// whose goal pre-walk probed row 441 and returned early, left its refused
/// verdicts for `1/62`'s search, which never probed S (run138). This crate
/// gave each pre-walk and each search a fresh memo. The new word's delta:
/// ours **4** draws and the original **5**, parting at index **4** — ours
/// nothing against the original's `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`. **Past every dump on disk**: run136 ends on
/// block 11959, so the word's block is owed a capture ([`WIDENINGS`],
/// item 571). The value diff is nearer than the word: run136 agrees on
/// every record from 11902 through 11921 and parts on **11922**, army 1's
/// squad stopping in the original, and `run136_s_word_frame_is_widened_whole`
/// pins both.
///
/// ~~**12038 is `1/62`'s arrival stand against `1/64`.**~~ **Item 571
/// moved it 12038 → 12135, and the mechanism was a converted figure's
/// stand** (`docs/ANIM.md` §11). who=1's barracks research lands on
/// sim-frame 11921 and converts the nine walking type-82 figures, and the
/// original's `Guy::init_real(guy, 1)` stands each kept guy `stopped`
/// with its speeds zeroed. This crate reset the clock alone, so `1/62` did
/// not turn at once on 11922, parted by 11923, and walked past its stand
/// on 12038. The new word's delta: ours **7** draws and the original **6**,
/// parting at index **6**. Ours spends an extra `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271` there, `1/68`'s idle wrap. **Inside run163**
/// (block 12136); `run163_s_word_frame_is_widened_whole` pins the block
/// and its chain back to `1/68`'s birth on 12057.
///
/// ~~**12135 is `1/68`'s idle wrap.**~~ **Item 657 moved it 12135 →
/// 12184, and the mechanism was which level `release_mustering` reads**
/// (`docs/ARMY.md` §20). The original reads `data_encrypted->epoch[0]`,
/// the Military library level, where this crate read `ages`. On sim-frame
/// 12024 who=1 has age 1 and Military 2, so its `rush` rule keeps army 2's
/// six standard mustering (`n >= 16`) where this crate released them to
/// defend. On 12057 `find_local_army` then takes army 2, which is
/// mustering, for the newborn `1/68`. This crate found only the empty army
/// 0. So `1/68` now walks to army 2's first unit and is seated in pool
/// group 66, as the original's is. The new word's delta: ours **47** draws
/// and the original **95**, parting at index **0**. Ours spends six pairs
/// of `Leader::create_buildings+0xffb`/`+0x1017` that the original does
/// not. The original spends a bird's thirty-round `Animal::think_bird+0x2aa`/
/// `+0x2d3` arm that ours does not. **Inside run163** (block 12185,
/// [`GREAT_LAKES_MAKE_BLOCK`]); `run163_s_word_frame_is_widened_whole`
/// pins the block's chain, which opens on who=1's production list on
/// 12181.
///
/// ~~**12184 is who=1's Scholar, bought a pass early.**~~ **Item 661 moved
/// it 12184 → 12429, and the mechanism was a trade route's worth**
/// (`docs/AI.md` §63). On sim-frame 12180 the original's purse held 55
/// wealth against the Scholar's 56 and this crate's 57, so this crate
/// bought it on 12182 and ran a second Units / Buildings / Make pass. The
/// purse was parked 514's 32 income a frame: `trade_val` 160 against 176
/// on both of who=1's cities, because `Leader::gain_tech`'s Civic arm —
/// re-mask every city, then `City::find_buildings` — was missing, and the
/// Barracks `1/2016` and Stable `1/2018` never joined Norwich, where the
/// original seats them on block 8734. The new word's delta: ours **14**
/// draws and the original **12**, parting at index **5**: ours spends
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` where the original
/// spends `Guy::set_anim+0x97a < Guy::inc_time+0x271`. **Past run163**
/// (block 12430 against its last, 12399): no dump on disk prints it, and
/// item 669 owes the capture and its widening. run163's test pins the
/// move's value diff: the rows on 12181–12185 are gone.
///
/// ~~**12429 is `1/67`'s stop against `1/68`.**~~ **Item 669 moved it
/// 12429 → 12536, and the mechanism was which waypoints `do_move`'s tile
/// arm unwinds** (`docs/ORDERS.md` §4.4, `docs/AI.md` §64). Before
/// `find_tpath` the original pops a non-final top whose tolerance is 1 to
/// `0x60`, unsigned (`0x5f8ad2`); this crate popped `tolerance < 0x60`, so
/// on 12322 it dropped `1/68`'s tolerance-0 formation waypoint and planned
/// the tiles to the final goal. From 12422 `1/68` walked a leg the
/// original's never does, and on 12429 `1/67` collided with it and
/// stopped. The new word's delta: ours **93** draws and the original
/// **94**, parting at index **92**. Ours spends `Farms::inc_time+0x1ae`
/// where the original spends `PathFinder::astar_path+0x1697`. **Inside
/// run174** (block 12537); `run174_s_word_frame_is_widened_whole` pins the
/// block's first-parting rows, the squad `1/27`–`1/29`'s orders, and
/// the move's value diff.
///
/// ~~**12536 is the squad `1/27`–`1/29`'s orders.**~~ **Item 673 moved it
/// 12536 → 12897, and the mechanism was the gate on the retry a failed
/// unit-grid search buys** (`docs/PATHFINDER.md` §21.6, `docs/AI.md`
/// §65). `astar_path`'s roll and `find_upath`'s reprieve both test vslot
/// `+0x14`, `is_move`, which every move class answers 1; this crate tested
/// a move *without* the action bit. So on 12536 the captain `1/27`,
/// blocked by `1/64` under a `GROUP_ATTACK_TO`, lost its order where the
/// original rolls `retry` 6, ungroups the squad and re-plans `1/28` and
/// `1/29` on the world grid, which was the missing `astar_path+0x1697`.
/// The new word's delta: ours **8** draws and the original **9**, parting
/// at index **2**. Ours spends `Guy::set_anim+0x97a < Guy::inc_time+0x271`
/// where the original spends `Guy::set_anim+0x97a < Unit::move_step+0x823`.
/// **Inside run174** (block 12898, its last but one);
/// `run174_s_word_frame_is_widened_whole` pins `1/41`'s rows on the
/// block and the move's value diff.
///
/// ~~**12897 is `1/41` against `1/15`.**~~ **Item 678 moved it 12897 →
/// 14382, and the mechanism was the pathfinder's copies of the collision
/// blocks** (`docs/PATHFINDER.md` §26, `docs/AI.md` §66). A `nocoll`
/// probe reads a world cell's copy from `pathfinder +0x4c` when the tree
/// holds one, and copies what it read live when it does not
/// (`CollCheck::fill_slots@006820e0`); only `kill_lists` empties the tree,
/// and a suspend hands it to the unit with the memo. On 12623 `1/41`'s
/// 48-grid search copied five world cells and suspended; on 12624 its
/// resume read `1/66` and the rest where they had stood a frame before,
/// and this crate read the live blocks. So `1/41`'s sidestep on 12626 was
/// 23 entries against 20, it trailed the original's by three frames, the
/// squad ungrouped on 12825 there and not here, and on 12897 the
/// original's `1/41` met `1/15`. The new word's delta: ours **11** draws
/// and the original **13**, parting at index **2**: ours spends
/// `Leader::make_stuff+0x221` where the original spends
/// `Leader::produce_building+0x1805`. **Past run174** (block 14383 against
/// its last, 12899) and past every Great Lakes dump on disk below run80's
/// 23960, so item 678 took **run178** and widened it:
/// `run178_s_word_frame_is_widened_whole` pins the word's block 14383 —
/// who=1 places a building, `1/2025`, at (39552, 17472) here and (42624,
/// 19776) there — and `run174_s_word_frame_is_widened_whole` keeps the
/// move's value diff.
///
/// **The block's own rows are not restated here**, and that is
/// deliberate: block 10818's eight rows of `1/28` are *asserted* in
/// [`crate::diff::harness`]'s
/// `run100_s_word_block_is_every_record_the_dump_carries`, so a copy in
/// this comment would be prose nothing checks and the two would drift
/// the first time the word moved. The draw delta above is the half that
/// lives nowhere else — it is computed by
/// `run53_s_24000_frames_put_the_ceiling_where_run33_did` and printed,
/// never pinned as text. **The rule this comment now follows: the word's
/// *delta* here, the word's *block* in the widening, and each says
/// which.**
///
/// ~~**14382 is who=1's Barracks.**~~ **Item 688 moved it 14382 → 14529,
/// and the mechanism was the site values a founded city wears down**
/// (`City::fix_world_vals`, `docs/AI.md` §67). `City::init` quarters
/// `WData.val` out to ring `(radius + 3) / 4` of the circle round the
/// centre and halves it on three rings beyond; this crate never wrote the
/// value after load. So Norwich's founding left cell (55, 25) at `val` 4
/// here against 2, the spiral round the capital took (51, 22) at 1252
/// over (55, 25) at 1251, and the Barracks `1/2025` went up four cells
/// west. **The new word's delta: ours 7 draws and the original 3,213,
/// parting at index 0**: ours `Guy::set_anim+0x97a < Guy::inc_time+0x271`
/// where the original spends `PathFinder::calc_road_cost+0x46`. **Inside
/// run178** (block 14530 against its last, 14899);
/// `run178_s_word_frame_is_widened_whole` pins the word's block — `1/23`'s
/// path flags and `1/28`'s figure — and the move's value diff on 14383.
///
/// ~~**14529 is the capital's move.**~~ **Item 695 moved it 14529 →
/// 14650, and the mechanism was the caravan's road** (`docs/CARAVAN.md`
/// §10, `docs/ROADS.md` §10). The 3,206 draws were not the Senate's: the
/// capital's move to Norwich is drawless. They are `1/23`'s route verified
/// from `Unit::do_move`, because the tile under its next waypoint is no
/// longer road — the stray-road sweep, `Roads::scan_and_kill_stray_roads`,
/// had eroded 17 tiles of the trade road since 5905, which this crate kept
/// (run189's packet and `WORLD` block). **The new word's delta: ours 2
/// draws and the original 3, parting at index 0**: ours
/// `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the original spends
/// `Unit::do_non_flat_gather+0x54b`. **Inside run178** (block 14651);
/// `run178_s_word_frame_is_widened_whole` pins the word's block — the
/// Woodcutter's Camp `1/2009`'s gather list — and the move's value diff on
/// 14530.
///
/// ~~**14650 is the camp's gather list.**~~ **Item 698 moved it 14650 →
/// 14982, and the mechanism was `do_move`'s `GATHER` park**
/// (`docs/COLLISION.md` §15). The citizen `1/43`, stopped by the standing
/// `1/18` on 14643 with its search suspended, gives its walk up on 14649,
/// six frames on and 259 short of its point, and draws a tile afresh on
/// 14650; this crate kept the walk. **The new word's delta: ours 11 draws
/// and the original 15, parting at index 0**: the original spends three
/// `Guy::init_real+0x52`, a three-figure birth, before the frame's
/// `Guy::inc_time` wraps, and ours spends none. **Past run178** (block
/// 14983 against its last, 14899), so item 698 took **run192**; the
/// widening names the word's block, and
/// `run178_s_word_frame_is_widened_whole` keeps the move's value diff on
/// 14651.
///
/// ~~**14982 is `1/79`'s birth.**~~ **Item 706 moved it 14982 → 15175,
/// and the mechanism was a government patriot, reached through a graft
/// table.** Two builds, one landing. Under the word, on 14946, who=1's
/// free archers were Bowmen here and Longbowmen there: `Tribe::graft` was
/// the identity, so the British `get_graft(Archers)` never answered
/// Longbowmen (`docs/TECH.md` §"The graft table", every nation's table
/// diffed against run3's `DUMP_ALL`). On the word, who=1's Senate finishes
/// Despotism on tick 14982 and `Build::finished` trains The Despot, `1/79`
/// (`docs/TECH.md` §"The government patriot"); this crate gained the tech
/// and trained nothing. **The new word's delta: ours 4 draws and the
/// original 3, parting at index 2**: ours spends `Guy::set_anim+0x97a <
/// Unit::do_guard+0x7f4` where the original spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. **Past run192** (block 15176 against its last,
/// 15039), so item 706 took **run196**; `run196_s_word_frame_is_widened_whole`
/// names the word's block — nothing first-parts on it, and the nearest
/// parting under it is the three free Longbowmen's guard posts on 15095,
/// handed out the other way round — and
/// `run192_s_word_frame_is_widened_whole` keeps the move's value diff on
/// 14946 and 14983.
///
/// ~~**15175 is the free Longbowmen's guard posts.**~~ **Item 711 moved it
/// 15175 → 15383, and the mechanism was a unit's own mirror,
/// `unit_masks & 2`** (`docs/GROUPS.md` §25). On 15095 who=1's army sends
/// The Despot `1/79` on and its three Longbowmen guard it. `Unit::do_guard`
/// negates a guard's `dx` when its target carries the bit (`5e5fed`), and
/// `Unit::set_angle` had set it on the Despot's first turn, 14985. This
/// crate did not carry the bit, so `1/77` and `1/78` traded posts; the
/// extra `Unit::do_guard` stand on 15175 was theirs (run196). **The
/// new word's delta (this constant's comment): ours 4 draws and the
/// original 3, parting at index 1**: ours spends `Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d` where the original spends `Guy::set_anim+0x97a <
/// Guy::inc_time+0x271`. **Past run196** (block 15384 against its last,
/// 15232), so item 711 took **run202**. The new word's block is in
/// `run202_s_word_frame_is_widened_whole` (the widening test), and
/// `run196_s_word_frame_is_widened_whole` keeps the move's value diff:
/// nothing parts on run196's own blocks, 15040..15232.
///
/// ~~**15383 is the citizen `1/70`'s order.**~~ **Item 715 moved it 15383
/// → 15384, and the mechanism was `Wall::process`'s site recruiter**
/// (`docs/AI.md` §69). On 15382 who=1 places the Pyramids `1/2026` and
/// swarms `1/70` onto it; `do_move` refuses the approach and kills the
/// build beneath it, on both sides. The site's own phase is the same
/// frame, and an unfinished wonder calls in the nearest citizen that is
/// not busy with `add_build_order(QUEUE_NEW, 0)`. This crate had no
/// recruiter, so `1/70` stood idle on 15383 — the extra `Unit::do_idle`
/// stand — and went back to its camp. **The new word's delta (this
/// constant's comment): ours 51 draws and the original 46, parting at
/// index 4**: ours spends a third `Leader::create_buildings+0xffb` where
/// the original spends `Animal::think_bird+0x82`. It is inside run202
/// (block 15385 against its last, 15440); the new word's block is in
/// `run202_s_word_frame_is_widened_whole` (the widening test), which also
/// keeps the move's value diff on 15383 and 15384.
///
/// ~~**15384 is who=1's wonder arm.**~~ **Item 722 moved it 15384 →
/// 15608, and the mechanism was `CityData::num_wonders`** (`docs/AI.md`
/// §70): it counts a wonder *site*, and this crate counted finished
/// wonders. On 15384's second `create_buildings` pass who=1's Pyramids
/// site shuts its city out of the Colossus and the Hanging Gardens, so the
/// original values two (city, wonder) pairs and this crate valued four.
/// **The new word's delta (this constant's comment): ours 40 draws and
/// the original 38, parting at index 0**: ours throws
/// `Army::find_target+0x410`, the difficulty gate's coin, where the
/// original's first draw is the score, `+0x7df`. **Past run202** (block
/// 15609 against its last, 15440), so item 722 took **run211**; the new
/// word's block is in `run211_s_word_frame_is_widened_whole` (the
/// widening test), and `run202_s_word_frame_is_widened_whole` keeps the
/// move's value diff: nothing parts on 15385..15440.
///
/// ~~**15608 is who=1's difficulty coin.**~~ **Item 729 moved it 15608 →
/// 15619, and the mechanism was `Object::take_damage`'s stamp**
/// (`docs/AI.md` §71): a combat hit at difficulty below 2 writes the
/// struck object's owner's `frame_attacked`, and this crate wrote the
/// field only from `Army::find_target`. The human's stood at 8186 here and
/// 10233 there, so on 15608 army 2's `find_target` passed the 7,200-frame
/// stamp for L=0 and threw the coin the original never reaches. **The new
/// word's delta (this constant's comment): ours 4 draws and the original
/// 5, parting at index 0**: the original spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823` first. It is inside run211 (block 15620 against
/// its last, 15859); the new word's block is in
/// `run211_s_word_frame_is_widened_whole` (the widening test), which also
/// keeps the move's value diff on 15608 and 15609.
///
/// ~~**15619 is the escort's move step.**~~ **Item 736 moved it 15619 →
/// 16460, and the mechanism was `Group::action_siege_attack_to`'s stack
/// sub-group** (`docs/GROUPS.md` §26): it is `Group::clear(-1)`'s record
/// carrying the parent's `id` and `army`, so the anchor's `ATTACK_TO` is
/// laid out on `facing` 0; this crate read army 3's 1. The Despot's move
/// of 15350 carried it (parked 716), the dying move handed it into
/// `unit_masks & 2`, and `do_guard` mirrored the escort's posts off it on
/// 15606. **The new word's delta (this constant's comment): ours 1 draw
/// and the original 3, parting at index 1**: the original spends
/// `Guy::set_anim+0x97a < Unit::move_step+0x823`, a blocked step, which
/// ours does not. **Past run211** (block 16461 against its last, 15859),
/// so item 736 took **run218**; `run211_s_word_frame_is_widened_whole`
/// keeps the move's value diff: nothing parts on 15441..15859.
///
/// ~~**16460 is `1/23`'s blocked step.**~~ **Item 742 moved it 16460 →
/// 17099, and the mechanism was `Unit::move_step`'s give-up**
/// (`docs/COLLISION.md` §17): a unit blocked 26 frames (`collide >=
/// 0x1a`) widens `tolerance` and jumps to the arrival tail
/// (`005fb7bb jmp 005fb82c`) **without stepping**, so the leg pops where
/// it stands. This crate took the step first, and run218's `1/23`,
/// blocked by The Despot, walked 26 north on 16459. **The new word's
/// delta (this constant's comment): ours 217 draws and the original 225,
/// parting at index 0**: the original spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`, a blocked step, where ours spends
/// `Guy::set_anim+0x97a < Unit::do_move+0x11cf`. **Past run218** (block
/// 17100 against its last, 16711), so item 742 took **run226**;
/// `run218_s_word_frame_is_widened_whole` keeps the move's value diff:
/// nothing parts on 15860..16711.
///
/// ~~**17099 is `1/5`'s blocked stand.**~~ **Item 757 moved it 17099 →
/// 17128, and the mechanism was the Pyramids** (`docs/ECONOMY.md` §15):
/// who=1's `1/2026` activates on sim-frame 17084, and the original's
/// `calc_resource_caps` adds `PYRAMIDS_COMMERCE` to food and wealth from
/// 17085 (300 a good against 250) and `calc_resource_bonuses` pays
/// `PYRAMIDS_FOOD`'s fifth on the 17087 reassembly (1920 against 1600).
/// This crate had no wonder term and never read `has_wonder`. **The new
/// word's delta (this constant's comment): ours 37 draws and the original
/// 34, parting at index 30**: ours spends `Unit::do_move+0xe84` where the
/// original spends `Guy::set_anim+0x97a < Unit::do_move+0x11cf`. **Inside
/// run226** (block 17129 against its last, 17350);
/// `run226_s_word_frame_is_widened_whole` pins the new word's block and
/// keeps the move's value diff.
///
/// ~~**17128 is `1/9`'s re-plan.**~~ **Item 776 moved it 17128 → 17181,
/// and the mechanism was `invalid_loc`'s cell arm**
/// (`docs/PATHFINDER.md` §27): on the land domain, a tile whose cell is
/// flagged mountain, forest or `0x40` (`WData.flags & 0x70`) refuses when
/// the caller passes `param_3` and `param_6`, which is `valid_wcoord`'s
/// probe. This crate read the tile alone, so tick 17087's world searches
/// for `1/9` and `1/72` walked through forest-flagged cells (56, 18) and
/// (55, 19) that the original's refused, and both took other paths to
/// `1/2022`. run240 (a `WORLD` window and a packet at 17087) showed the
/// world agreeing and its trace put all 303 of the tick's priced steps
/// beside ours. **The new word's delta (this constant's comment): ours
/// 11 draws and the original 5, parting at index 0**: ours spends three
/// `Leader::create_buildings+0xffb`/`+0x1017` pairs the original does
/// not. **Inside run226** (block 17182 against its last, 17350);
/// `run226_s_word_frame_is_widened_whole` pins the new word's block (the
/// widening test) and keeps the move's value diff: nothing parts on
/// 17088..17181.
///
/// ~~**17181 is who=1's wonder offers.**~~ **Item 785 moved it 17181 →
/// 20568, and the mechanism was `wonder_mark`** (`docs/AI.md` §75):
/// `Wonders::init_wonder` raises it when a wonder activates, and
/// `create_buildings`' wonder arm refuses for an easy AI outside a wonder
/// victory once it is up. who=1's Pyramids raised it on 17085, and this
/// crate read it as zero, so on 17181 ours spent three (city, wonder)
/// pairs the original did not. **The new word's delta (this constant's
/// comment): ours 37 draws and the original 38, parting at index 31**:
/// ours spends `Guy::set_anim+0x97a < Guy::inc_time+0x271` where the
/// original spends `< Unit::move_step+0x823`, a blocked step. **Past
/// run226** (block 20569 against its last, 17350): run243 is captured
/// over [20500, 20819), sized to the word, and no dump compares a value
/// on 17351..20499. `run226_s_word_frame_is_widened_whole` keeps the
/// move's value diff: nothing parts on run226's own blocks, to 17350.
///
/// ~~**20568 is `1/40`'s blocked step.**~~ **Item 795 moved it 20568 →
/// 20800, and the mechanism was `do_move`'s TAKE** (`docs/GROUPS.md` §32):
/// once `find_path` verifies the line to the new top, the original reads
/// the stack again (`5f8c3d`–`5f8c5d`) and walks at a detour the check
/// pushed. Ours walked at the world entry under it, and `1/40` left the far
/// point on 19875 for (3912, 30984) where the original went for
/// (3732, 31380), three frames behind to the old word (run294, 19840..
/// 19999). **The new word's delta (this constant's comment): ours 36
/// draws and the original 35, parting at index 1**: ours spends
/// `Guy::set_anim+0x97a < Unit::move_step+0x823`, a blocked step, where
/// the original spends `Animal::think_bird+0x82`. **Inside run243**
/// (block 20801 against its last, 20818): ours' `1/60` stands blocked by
/// `1/64`, and its world route parts on run294's first block already.
/// `run243_s_word_frame_is_widened_whole` pins the new word's block (the
/// widening test), and `run294_s_departure_is_widened_whole` keeps the
/// move's value diff.
///
/// ~~**20800 is `1/60`'s blocked step.**~~ **Item 899 moved it 20800 →
/// 24000, the capture's own end, and the mechanism was `find_wpath`'s
/// `is_attacking`** (`docs/PATHFINDER.md` §29): `AttackOrder::is_attack`
/// answers 1, so a group's queued walk home planned while its leader's
/// current order is the `ATTACK` plans as a citizen. On 17656 ours planned
/// `1/60`'s walk home from the far point as an army and took another road
/// (run294's first block, 22 path slots); on 20800 it stood blocked by
/// `1/64` where the original's walked. **The new word's delta (this
/// constant's comment): none** — ours and the original spend the same
/// draws on every frame of run53's trace, 0..23999, and the word is the
/// trace's last frame. **The value diff on the old word's block, 20801**:
/// `1/60` reads `collide 0`, `collide_who −1`, `collide_o −1` on both sides
/// (ours was 1, 1, 64), and none of its keys parts on run294 or run243.
/// At the end block, 24001, every one of the 87 units the endpoint compares
/// stands where the original's does (`ENDPOINTS`: 14 off → 0).
/// `run80_s_word_frame_is_widened_whole` widens run80, the last blocks any
/// dump holds (the widening test), and `run243_s_word_frame_is_widened_
/// whole` and `run294_s_departure_is_widened_whole` keep the move's value
/// diff.
pub(crate) const LONG_WORD_GREAT_LAKES: i64 = 24_000;

/// The floor `run97_s_window_orders_are_the_original_s` holds — item 368's
/// widening of Great Lakes' order stacks, the 36,483 `GATHERORDER` records
/// and their neighbours that had never been compared on this map.
///
/// A floor rather than a zero, because the window opens 412 frames before
/// the word and this crate's army is off its position from 8442 already
/// (`docs/ARMY.md` §3.4's successor): a unit standing somewhere else holds
/// the order that took it there. **Measured, not guessed.**
///
/// **48,698 → 53,622 on item 385**, and the rise is the window's, not the
/// simulation's: the word moved 9182 → 9415, so the comparison now runs to
/// run97's own last complete block (9349) instead of stopping at the word,
/// 1,319 blocks against 1,152. Per block it **fell**, 42.3 → 40.7, and the
/// eight-unit set the assertion is really about did not move. A floor that
/// counts rows over a window the word controls cannot be read as a rate
/// without the block count beside it; both are printed.
/// **53,622 → 81,534 on 2026-09-21, item 465**, and every row of the
/// rise is a field that was **never compared before**. The comparator
/// stops at the order's kind: while this crate held a `MOVE_TO` where the
/// original holds a `GROUP_MOVE`, the six raiders' 6,978 order-slots
/// scored one `Kind` row apiece and nothing underneath. With the kind
/// right, `Kind` goes **6,978 → 0** and the move's own fields come into
/// view for the first time — `group_angle` 6,978, `angle` +6,978, `x`
/// 5,815, `off_x` 5,815, `y` 4,652, `off_y` 4,652 — while every family
/// that was already scoring is unchanged to the row (`Action` 1,319,
/// `PathField` 2,410, `PathLength` 1,165, `PathTo` 40,435). Four times
/// 6,978 is the whole of the +27,912.
///
/// So the number went up and the simulation did not get worse: this is
/// `run100_s_word_block_is_every_record_the_dump_carries`' own lesson one
/// record over — a widening's first run fails, because what it uncovers
/// was never being checked. ~~What it uncovered is the successor: this
/// crate's formation **slot offsets** are not the original's (`off_x`
/// 120 against 648 on `1/28`), so every member's destination is 240
/// out.~~ The offsets were the original's all along — `off_x` is
/// `x mod 0x300`, the destination said twice, so that row was the `x`
/// above it and not a slot of its own (`docs/ORDERS.md` §17.1).
///
/// **81,534 → 28,222 on 2026-09-21, item 471**, and the whole of the fall
/// is the +27,912 above coming back out plus the five members' path rows
/// with it. The six slots were the right table rotated by the wrong
/// angle: §12's probe queues its walk home at `QUEUE_LAST`, which is the
/// one queue position `action_move_near` asks `GroupData::get_loc_to` for
/// (`00704990:361`–`364`), and that answers where the leader **ends up**
/// — the farm at the other end of Great Lakes — where this crate asked
/// where it stands, found the destination under its own feet and took no
/// bearing at all. `find_angle` from the farm is the dump's
/// `group_angle 890830848` to the bit.
///
/// The residue's **set** fell with it, eight units to three: `1/27`,
/// `1/28`, `1/29`, `1/41` and `1/42` leave it entirely. `1/40` stays
/// because the group's one plan is made from *its* slot, and what is left
/// of it is the pathfinder's tie-break — same start, same end, same `x`,
/// a `y` one or two cells south over three stretches that re-converge.
///
/// **28,222 → 28,220 on item 539**: `1/33`'s two rows leave, with `1/33`
/// itself leaving the set. It is a bowman of the squad whose soft flags
/// the collision probe's stride over an empty world cell had parted
/// (`docs/COLLISION.md` §4.2).
///
/// **28,220 → 2,634 on item 899**, and every row of the fall is `1/40`'s,
/// which leaves the set: the pathfinder's tie-break this comment named was
/// the `army` mode, which the original leaves off for a walk home planned
/// while the leader's current order is the `ATTACK` (`docs/PATHFINDER.md`
/// §29). What stands is `1/23`'s `Action` and `move/angle` rows alone.
///
/// **2,634 → 0 on item 1115**: `1/23` is the caravan, and its trade order
/// carries no bit 4 and its leg faces its bearing (`docs/CARAVAN.md`
/// §11.3). run97's order records agree on every block.
pub(crate) const ORDER_RESIDUE_RUN97: usize = 0;

/// The frame Great Lakes' **second** squad joins the army on — 6994, the
/// word's own parting from 2026-09-06 to 2026-09-07 and now a landed
/// mechanic rather than a score. Two tests are written about the event
/// and not about the headline, so they name this rather than
/// [`LONG_WORD_GREAT_LAKES`], which has moved past it:
/// `run84_says_great_lakes_6994_belongs_to_the_second_squad` (the
/// original's record) and
/// `great_lakes_6994_issues_the_second_squad_s_walk_to_the_army` (this
/// crate's answer to it). `docs/ARMY.md` §4.3 and §16.7.
pub(crate) const GREAT_LAKES_SECOND_SQUAD: i64 = 6994;

/// **Great Lakes' sixth scholar** — the frame the AI's University `1/2019`
/// finishes the job it queued on 9382, and the frame that *was* the Great
/// Lakes word from item 396 to item 442.
///
/// It is pinned as an event rather than read off
/// [`LONG_WORD_GREAT_LAKES`] because the word has now moved past it, and
/// the two run100 tests written about it — the job's own counter and the
/// word block's unit set — are about **this birth**, not about wherever
/// the headline stands. `GREAT_LAKES_SECOND_SQUAD` is the same shape one
/// mechanic over, and it is the shape `ORDER_RESIDUE_RUN97`'s own lesson
/// argues for: a test keyed on a moving headline reports the headline's
/// motion as its own failure.
///
/// **This crate births it here too, since item 442** (`docs/AI.md` §53),
/// which is what closes item 408's window: the job is queued on 9382 on
/// both sides now, and `run53`'s seating list has 9510 sixth of ten.
pub(crate) const GREAT_LAKES_SIXTH_SCHOLAR: i64 = 9_510;

/// The frame the AI's library takes its **Coinage** job on, and the
/// frame run58's `QUEUE` record used to part on: twenty-four rows of
/// `1/2005 queued ours 0 theirs 1` running to the end of the file.
/// Item 154's first half, and it was
/// `economy::Holdings::available` — knowledge is not available before
/// the Classical Age, so the original charges Coinage's `14k` as two
/// hundred and ten food and this crate asked for knowledge the AI had
/// no way to hold. Both sides now start the job here, and this
/// constant is what says so: the filter below still splits the file
/// at it, and the tail it leaves is empty but for the truncated last
/// frame.
pub(crate) const RUN58_QUEUE_TAIL: i64 = 5177;

/// **Chapter one's golden word** — the frame the golden record's draw
/// stream parts from the original's, on the basis
/// `crate::diff::golden` states: the setup borrowed from the siblings, the
/// per-frame stream refused, the script staged at `do_frame`'s entry.
///
/// **617 on item 364**, the first pin, and it is two frames past the
/// second spawn — the chapter's whole staged half is in.
///
/// Three numbers on the way there, each a thing the interpreter had to
/// model:
///
/// - **1** with nothing staged at all. The original's silenced Leader AI
///   spends twelve draws on frame 1 and this crate's spends fifty-four —
///   eight `MathUtilFuncSet::rand_int` and thirty-six
///   `Leader::produce_building`. `ai off` is the only line that matters
///   for the first six hundred frames, and the control makes it a
///   measurement rather than an observation: run104 is chapter one with
///   `0 !ai off` deleted, and **its frame 1 is this crate's own, draw for
///   draw, all fifty-four**.
/// - **610** with `ai off` modelled and nothing else — `add hoplite who=0
///   4,40`'s frame, where the original spends three `Guy::init_real+0x52`
///   draws for the squad's three units and this crate spent none.
/// - **617** with `add` modelled: `find_nearby_spot` for the spot and
///   `Objects::init_unit` for the squad, staged at `do_frame`'s entry so
///   the three figure draws are the frame's first.
///
/// - **617** stood through items 379, 384 and 386, each closing something
///   real without moving it: what it was short of was **two** draws, the
///   `Unit::fight+0x9b0` re-search roll and `Guy::set_anim+0xf2f <
///   Guy::move+0x166`, and both were one cause. `Unit::target_opportunity`
///   answers a hit on the victim's **captain**, and this crate answered on
///   the figure that took it — so `0/7` struck a frame early, its hit
///   reached `Armies::emergency`, and the army walked `1/6` off the seat it
///   should have been swinging from (item 391, `docs/COMBAT.md` §18.2).
///
/// - **618** was that second `Unit::fight+0x9b0`, `0/6`'s, and it was not
///   §17's ring at all: a melee asker with a **unit** target never reaches
///   the ring, it takes `Unit::find_melee_pos@006010b0` and returns
///   (item 392, `docs/COMBAT.md` §19). With the chase planned, `0/6`'s
///   current order is the move from 618 and `do_attack` is not reached
///   again until 650.
///
/// - **619** was that `1/7` destination, and the mechanism was **not**
///   `Group::target_opportunity`: that function only ever reaches a
///   group's *captains*, and `1/6` is the only captain in group 64. What
///   hands a squad member its captain's target is `Unit::think@005f6e40`'s
///   **first statement** — a non-captain mirrors the captain's standing
///   ATTACK order and the think ends there, so a member never searches at
///   all (item 395, `docs/COMBAT.md` §21). With it, who=1's `1/7` and
///   `1/8` carry `0/7` from the frame they are born, `1/7` is ordered to
///   the dump's own `(1320, 7800)`, and `0/6`'s ring then answers
///   `(1080, 8280)` in the live harness — the word 619 → **624**.
///
/// What stood at **624** was `Guy::set_anim+0x97a < Unit::move_step+0x823`,
/// a walking figure's step, and the value diff moved with it to 625. Two
/// residues were live on frame 618, both measured against the dump's own
/// coordinates (`docs/COMBAT.md` §21, "What stands at 624").
///
/// - **624 → 621, and this is a word paid for a destination** (item 399,
///   `docs/ARMY.md` §15.8, `docs/COMBAT.md` §22). The first of those two
///   residues is closed: `Armies::emergency` is the **city alarm's**, and
///   `Object::do_damage`'s `local_30` — the flag its call reads — has
///   exactly two writers between its `= 0` at `0064a8dc` and the test at
///   `0064bbf3`, both inside the **building** branch's city-alarm arms,
///   beside `S_CITY_BEING_ATTACKED` and `S_YOUR_CAPITAL_ATTACKED`. A unit
///   taking a hit never reaches it, so who=1's army does not tick at 618
///   and does not march. Measured on the original's own group pool
///   (`docs/RUNS.md` run109): group `64` carries `army 0` and
///   **`order_num 0` on every block 616..629** — the army issues no order
///   in the window at all.
///
///   The **value diff is why this lands with the word down.** Blocks 616,
///   617, 618 and 619 now carry the dump's own coordinates for all six
///   units, where before three of the six were on a 200-tile march from
///   618 and further wrong every frame:
///
///   | block 619 | dump | before 399 | after |
///   | --- | --- | --- | --- |
///   | `1/6` pos | `1368, 7992` | `1379, 7970` | **`1368, 7992`** |
///   | `1/6` `orders_x, orders_y` | `1368, 7992` | `38664, 13320` | **`1368, 7992`** |
///   | `1/7` pos | `1451, 7935` | `1471, 7954` | **`1451, 7935`** |
///   | `1/7` `orders_x, orders_y` | `1320, 7800` | `38760, 13224` | **`1320, 7800`** |
///   | `1/8` pos | `1332, 8121` | `1360, 8126` | **`1332, 8121`** |
///   | `1/8` `orders_x, orders_y` | `1176, 8088` | `38568, 13416` | **`1176, 8088`** |
///
///   The three frames the march was buying were a draw stream agreeing on
///   a destination the original never takes, which is the case
///   `CLAUDE.md`'s "a word that moved lands with the value diff beside it"
///   exists for.
///
/// What stood at **621** was `Guy::set_anim+0xf2f < Guy::move+0x166`, an
/// extra draw this crate spent and the original does not, under the two
/// legs that stop **171** short: `1/8` ending at `(1332, 8121)` on frame
/// 619 and `1/7` at `(1431, 7915)` on 620, where the dump walks both to
/// the end.
///
/// ~~That is the parked-collider tolerance of `docs/COLLISION.md` §5.1
/// (`other.big_radius × 3` = `0xc0`) firing on a waypoint re-taken
/// mid-leg after `resolve_unit_collision` cleared `has_waypoint`.~~
/// **Falsified on the record, item 405.** run110 already printed the
/// fields: `tolerance` is **0** and `collide`, `collide_o`,
/// `collide_who`, `collide_frame` are all clear for `1/7` and `1/8` on
/// every block 616..629 — in the dump *and* in this crate. §5.1's
/// widening never fired on either side, and nothing about the waypoint
/// re-take is implicated.
///
/// - **621 → 626: the ATTACK action under a move is a RANGED
///   attacker's** (item 405, `docs/ORDERS.md` §4.4). What ends both legs
///   short is `do_move`'s action block, which this crate entered for
///   every type. The original gates the whole of it —
///   `do_move@005f7b30:212`, `if (*(int *)(*(int *)&this->field_0x18 +
///   0x1fc) != 0)`; `SubObjectData +0x18 ptype`, `ObjectTypeData +0x1fc
///   max_range` by the type record, and `ObjectType::backup@0065fac0`
///   writes `param_1->max_range = this->field_0x1fc` in the engine's own
///   words. `1/8` stands at `(1332, 8121)` with `attack_dist` **246** to
///   `0/7` — exactly `0xf6`, the HOPLITES reach of `docs/COMBAT.md`
///   §13.2, in range by a single unit — so this crate killed the chase
///   171 short of `(1176, 8088)`; `1/7` did the same a frame later at
///   240. A melee type never abandons a leg because the target came into
///   reach.
///
///   The **value diff**, blocks 620..625, both legs and the dump's own
///   coordinates:
///
///   | block | dump `1/7` | before 405 | dump `1/8` | before 405 |
///   | --- | --- | --- | --- | --- |
///   | 620 | `1431, 7915` | `1431, 7915` | `1304, 8116` | `1332, 8121` |
///   | 621 | `1411, 7895` | `1431, 7915` | `1276, 8111` | `1320, 8136` |
///   | 623 | `1371, 7855` | `1416, 7896` | `1220, 8099` | `1320, 8136` |
///   | 626 | `1320, 7800` | `1416, 7896` | `1176, 8088` | `1320, 8136` |
///
///   After it every one of those cells is the dump's, `orders_x/orders_y`
///   included, and **all six units carry the dump's own coordinates
///   through frame 624** — `0/6` and `0/8` as well, `0/8` walking to
///   `(1044, 8076)` where it had stopped at `(972, 7988)`. That closes
///   the second residue below, which was never `0/8`'s own plan.
///
/// ~~What stands at **626** is the arrival frame itself: the original
/// spends `Guy::set_anim+0xf2f < Guy::move+0x166` there and this crate
/// does not, and the ordering of `Guy::set_anim+0x104b` beside it
/// differs. Both hoplites land exactly on their ordered points on 626 and
/// hold, so the residue is in what an arriving figure rolls, not in where
/// it arrives.~~ **Falsified by the widening, item 445**: the arriving
/// hoplites spend their rolls on 627 on both sides. The extra 626 roll is
/// `0/8`'s attack animation, and `0/8` had already parted on block 625.
/// `0/8` is the other live one: the dump snaps its
/// `orders_x/orders_y` to `(1044, 8076)` at block 625 with `collide_o 8`,
/// where this crate walks on toward `(1224, 8280)`.
///
/// - ~~**`0/8` plans its chase a frame late.**~~ **Closed by 405**: it
///   was the same short leg, and `0/8` now matches the dump frame for
///   frame from 619 to 624.
///
/// - **626 → 774: a bump from another enemy ends the chase when the
///   target is already in reach** (item 445, `docs/COMBAT.md` §48). On
///   tick 624 `0/8`, walking under its attack on `1/6`, hard-collides
///   with `1/8`. Both sides spend the blocked step's idle roll. Then
///   `Unit::resolve_unit_collision@005f9d30`'s **enemy ladder** (§6 step
///   3, arm B, `:176-187`) finds `1/6` in range and kills the move. This
///   crate had no step 3 at all: it sidestepped, counted `collide 1` and
///   walked on, so the original's `0/8` swung on 625 and rolled its attack
///   animation on 626 while this crate's walked south.
///
///   The **value diff**, block 625, `0/8`, the dump's own record:
///
///   | field | dump | before 445 | after |
///   | --- | --- | --- | --- |
///   | pos | `1044, 8076` | `1032, 8088` | **`1044, 8076`** |
///   | `orders_x, orders_y` | `1044, 8076` | `1224, 8280` | **`1044, 8076`** |
///   | orders | `ATTACK` | `MOVE_TO, ATTACK` | **`ATTACK`** |
///   | path | none | four entries | **none** |
///   | `collide`, `collide_o`, `collide_who` | `0, 8, 1` | `1, 8, 1` | **`0, 8, 1`** |
///
///   and on 626–627 its clock, `recharging 32`, `visible 2` and
///   `damage 1/6` follow. All close; the block is in
///   `chapter_one_s_word_frame_is_widened_whole`'s map.
///
/// ~~What stands at **774** is `Guy::set_anim+0x97a`, a blocked step's
/// idle roll~~ — it was not a blocked step (item 530).
///
/// - **774 → 900: the squad in danger marches alone, looks around, and
///   stands to reload** (item 530, `docs/ORDERS.md` §22). The constant's
///   delta is **+126**, and 900 is run105's trace end: no draw parts on
///   any frame of chapter one, and no word does. The block is the whole
///   capture, `chapter_one_s_word_frame_is_widened_whole` over
///   [`WIDENING_CHAPTER_ONE`]. Four links, each read off the frame the
///   last one left:
///
///   1. **617**: `Unit::set_in_danger` marks a hit unit's squad and an
///      attacker's with `unit_masks & 4`, and this crate had neither
///      writer. So on 765 the army's march gave `1/7` and `1/8` a
///      `GROUP_ATTACK_TO` where the in-danger exemption gives the
///      original's a plain `ATTACK_TO` each.
///   2. **617**: `Unit::fight` turns through `Unit::set_angle`, and a
///      group leader turning past 90° toggles the group's `facing`. This
///      crate wrote the heading bare, so the march laid `1/8`'s slot out
///      mirrored.
///   3. **773**: the attack-move looks around one frame in fifteen
///      (`do_attack_to`), and this crate's never did. `1/7` finds `0/8`.
///   4. **774**: recharging, `1/7` does not turn to it. `fight`'s
///      reloading arm asks for the idle, and that roll is the word.
///
///   The **value diff**, block 765, the dump's own record:
///
///   | field | dump | before 530 | after |
///   | --- | --- | --- | --- |
///   | `1/7`, `1/8` order | `ATTACK_TO` | `GROUP_ATTACK_TO` | **`ATTACK_TO`** |
///   | `1/7`, `1/8` `stance` | 1 | 0 | **1** |
///   | `1/8` pos | `1189, 8067` | `1179, 8056` | **`1189, 8067`** |
///   | `1/8` `orders_x, orders_y` | `38568, 13416` | `38760, 13224` | **`38568, 13416`** |
///   | `1/8` path | 54 entries from `(38544, 13407)` | 2, formation | **the dump's 54** |
///
///   And on 774, `1/7`: `ATTACK` on `0/8` above the attack-move, `near_o
///   8`, `orders_x/y` its own cell, heading unchanged. All close.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE: i64 = 900;

/// **The block window chapter one's word is widened over** —
/// `chapter_one_s_word_frame_is_widened_whole`, item 445, `[first, last)`.
///
/// The floor is run105's own first block, 605, which is the only floor
/// that cannot hide a row (chapter two's 470 lesson). The ceiling is
/// run110's last block plus one: run110 (`~/ron-golden/g6`) is the same
/// game at `GUYS=9` over `[610, 630)`, and it is the only chapter-one
/// capture that prints a figure's animation clock. The word is spent in
/// that clock, and run105 at `GUYS=2` stops a `GUY` block after `ox`.
/// It was `[605, 630)` while the word stood at 626: the ceiling was where
/// the clock stops, three blocks past the word's own block of 627.
///
/// **The ceiling followed the word to 779 in the same landing**, when the
/// ladder moved it 626 → 774. It is four frames past the word, as chapter
/// two's has been. The clock rows still cover `[610, 630)` only; above
/// that the `GUY` block is run105's `GUYS=2` fields.
///
/// **And to 901 on item 530, the end of run105**, with the word 774 →
/// 900. A word at the capture's end has nothing above it to straddle, so
/// the window is the whole capture from its first block. run105 carries
/// 605..899 and its `!quit` block at 901, and the test knows block 900 is
/// the one it lacks. The map fell from 88 keys to 46.
pub(crate) const WIDENING_CHAPTER_ONE: (i64, i64) = (605, 901);

/// **Chapter two's golden word** — the ranged line, run112, item 415.
/// `docs/GOLDEN.md` §6.
///
/// Its own constant rather than a composition with chapter one's: the
/// handoff carries one `Golden:` line and how it reads with two chapters
/// pinned is the steering pass's (parked 417).
///
/// **616 → 624 on 2026-09-21, item 447** — `UnitData::is_seen` is the
/// fifth test of `ObjectData::valid_target_const` and this crate had no
/// term for it, so its hoplite captain accepted three bowmen the original
/// refused on its birth frame; and `Object::add_to_world`'s third job,
/// `update_seen(0)`, was missing from [`sim::Sim::add_unit`], so a unit
/// born on the map lit no fog at all. `docs/COMBAT.md` §31. The value diff
/// beside the move is `chapter_two_s_word_frame_is_widened_whole`: the
/// draw stream holds to 624 and the *values* part at **622**, on the
/// slinger squad's chase destination alone.
///
/// **Held at 624 on 2026-09-21, item 457** — `ObjectData::visible` and its
/// 32-frame clear landed (`docs/VISION.md` §9) and the word did not move.
/// What it moved is the sub-score: `chapter_two_s_first_attack_orders_are_
/// the_dump_s` went from six of nine rows to **nine of nine**, the dump's
/// own timeline. 624's extra draw is on the original's side and is
/// `Guy::set_anim+0x97a < Unit::move_step+0x823` — the chase *destination*
/// of §31.6's 622 residue, which is upstream of anything that field
/// reaches.
/// **637 → 645 on 2026-09-21, item 472** — `Unit::work@0060d180:440`'s
/// sixteen-frame review of a walking unit's chase, `(o + frame) % 16`,
/// and `Unit::check_target_path` under it; landed together with
/// `is_in_range`'s `mandatory` margin, which §35.3 had measured and not
/// landed. The two are a pair: the margin stops `do_move` killing the
/// chase early, the review kills it on the original's own frame.
/// `docs/COMBAT.md` §36. The value diff beside the move is
/// `chapter_two_s_word_frame_is_widened_whole`, whose map over
/// `[606, 641)` goes from **thirteen first-partings to nought** — the
/// draw stream and the values both part at `0/9` now, 645 and 646.
///
/// **645 → 680 on 2026-09-21, item 479** — `do_move@005f7b30`'s captain
/// retarget (`005f803f`-`005f8216`) and `Unit::change_target@005e36c0`
/// under it. A ranged captain walking to a target it cannot reach asks
/// every frame whether the incumbent its last search left in
/// `ObjectData::near_o` is one it *can*, on the **plain** reach where the
/// kill above it uses the reach less `0x90`; and `change_target` then
/// writes that answer down the whole `o_down` chain **in place**, which is
/// why run112's three slingers retarget on one block with two of them
/// deciding nothing. `near_o` was a field this crate did not carry at all.
/// `docs/COMBAT.md` §37. The value diff beside the move is
/// `chapter_two_s_word_frame_is_widened_whole`, whose map over the old
/// window `[606, 649)` went from **five first-partings to nought** — every
/// record run112 carries, both directions, on every frame under the new
/// word.
///
/// **680 → 683 on 2026-09-22, item 481** — and the mechanism is the
/// previous item's own nesting. `do_move@005f7b30:207` opens
/// `if (ptype->max_range != 0) { … }` and the brace closes **past** the
/// captain retarget at `005f803f`, so both the in-range kill and the
/// retarget are a ranged attacker's; 479 wrote the gate as a conjunct of
/// the kill alone and a **melee** captain reached the retarget. run112's
/// hoplite captain `1/6` carries `near_o 10` for the whole window, so this
/// crate switched all three hoplites off `0/11` down the `o_down` chain on
/// 671, where the dump has `ox 11 whom 0 uid 18` on every block of the
/// capture and never retargets them at all. `docs/COMBAT.md` §38. The
/// value diff beside the move is the same widening, whose map over
/// `[606, 684)` went from **six first-partings to nought**; the three rows
/// that stand now are past the old window's ceiling and stood with the fix
/// reverted — `extra 1/8` at 684 (the original's hoplite dies on 683 and
/// this crate's does not), and a citizen's `order 1/4`/`pos 1/4` at
/// 685/686.
/// **683 → 695 on 2026-09-22, item 491**, and it took both sides of one
/// parting. The original's draw at 683 was `Unit::close@0060ee50+0xcb6`,
/// the death animation's own roll, which this crate's `close` had never
/// taken; ours were §39's puncture pair, spent by the *second* of the two
/// arrows that land on 683 — and the original does not spend them,
/// because an arrow at a land unit carries `Ammo` flag `4` and **rolls
/// on** when it finds nothing rather than puncturing the ground. One draw
/// gained, two lost, and twelve frames. `docs/COMBAT.md` §42.
///
/// **What stands at 695**, measured rather than named — a successor reads
/// its delta here rather than asking a lane that has been reaped. Ours
/// spends **21 draws against the original's 20**, parting at draw **2**:
/// `Guy::set_anim+0x97a < Guy::inc_time+0x1ed` where the original has
/// `< Guy::inc_time+0x271`. The whole delta is one extra `+0x1ed` in the
/// attack-end column — 3 against 2, with the 12 plain wraps, the one
/// attack roll and the five `Farms::inc_time` identical — and
/// `game_random`'s own word agrees entering 695 and parts entering 696,
/// so the extra draw is spent inside the frame.
///
/// **And every value on 695 agrees except item 495's own three standing
/// rows** — `damage 1/7` 0 against 19, `damage_frac 1/7` 0 against 5,
/// `damage_frame 1/7` 0 against 685, unchanged since 686. Nothing else
/// parts on the frame; `damage 1/6` at 680 is a single block and not a
/// standing row, so (490) is not live here either, and the first *new*
/// value rows are on 696. This is a draw-stream parting rather than a
/// value one, which is a different item shape. No mechanism is named
/// here, by design.
///
/// **Item 496 named it and did not move it**, so the delta above still
/// stands and the cause is now known rather than open. The extra draw is
/// `0/6`'s: this crate's three bowmen end an attack animation together on
/// 695 and the original ends two, because the original's `0/6` **does not
/// step its clock** — `Guy::inc_time`'s zero arm under `unit_masks2 &
/// 0x10`, which `docs/ANIM.md` §5 has stated since the mechanic was
/// written and [`sim::Sim::guy_inc_time`] has never implemented. run118
/// measured the step itself (`last_time 29` against `cur_time 29` where
/// every other block has `last = cur − 1`) and run112's own `OBJECT`
/// block carries `unit_masks2 16` on `0/6` at that block.
///
/// **Item 502 landed the arm whole and the word moved 695 → 725**, thirty
/// frames, on four changes that only score together: [`sim::Sim::forget`]
/// stops clearing a unit's attack target, so the order keeps its dead
/// `1/8` from 684 to 695 as the dump does; `do_attack` gained
/// `Unit::fight`'s **follower inherit**, the block between the cell-centre
/// snap and `:196`'s `valid_target` where a non-captain takes its
/// captain's action target in place, which is how `0/7` and `0/8` strike
/// on the frame `0/6` spends searching; the invalid-target arm sets
/// [`sim::combat::umask2::NOT_FIRING`]; and
/// [`sim::Sim::guy_inc_time`] steps by **zero** while the unit carries it.
/// The first alone leaves the word here, as item 496 measured.
///
/// **What stands at 725.** Ours spends **7** draws against the original's
/// **9**, parting at draw **1**: `0/7` and `0/8` each end an attack
/// animation (`Guy::set_anim+0x97a < Guy::inc_time+0x1ed`) and the
/// original spends a second draw after each of them —
/// `Guy::set_anim+0xf2f < Guy::inc_time+0x271`, [`sim::units::anim::SITE_ATTACK_WRAP`],
/// the **queued attack** `Guy::inc_time`'s attack-end arm plays when
/// `queued_attack` is non-zero. So the delta is two, one per figure, and
/// it is `docs/ANIM.md` §6.2's deferred attack rather than anything in
/// §43: run118's block 696 already prints `hold_attack 1` on both of
/// them. `game_random`'s own word agrees entering 725 and parts entering
/// **726**, so both draws are spent inside the frame.
///
/// **The value diff beside the move**, on the widening's own window: the
/// map falls from thirteen rows to ten. All three `recharging` rows
/// (`0/6` at 697, `0/7` and `0/8` at 696) close; `order 0/6`, `0/7` and
/// `0/8` move **684 → 696**, twelve blocks of real agreement recovered;
/// and `chapter_two_s_hit_points`'s two sides now name the **same**
/// wounded set — this crate reaches `0/10`, which the dump wounds and it
/// did not. What survives at 696 is the parked arrow's: this crate's
/// `1/7` is unwounded (`damage 1/7` ours 0 theirs 19 from 686), so §33's
/// damage weight sends all three bowmen to `1/7` where the dump sends
/// them to `1/6`, and the `angle` rows follow the target.
/// `docs/COMBAT.md` §43.
///
/// **Item 510 measured what the two draws are and did not move the
/// word**, because what they are is the parked arrow (`docs/COMBAT.md`
/// §45). The delta stands at **7 against 9, parting at draw 1**. What
/// changed is that it now has a value diff beside it: the widening had
/// never opened a `GUY` record — `compare` builds none — and run112 is a
/// `GUYS=2` capture that prints no animation clock at all, so the record
/// the word is spent in was invisible twice over for eleven items. With
/// the clock borrowed from run118 the word's own block says it plainly:
/// at 726 the original's `0/7` and `0/8` come out of the attack-end wrap
/// on `cur_anim 11` and `12` with `hold_attack 0`, and this crate's come
/// out on the idle with `hold_attack 1`.
///
/// The mechanism, measured in both directions. `Guy::set_anim@005da300`
/// defers an attack to `hold_attack` while the figure's `des_angle`
/// differs from its `angle` and **only then** queues it to
/// `queued_attack` when an attack is already playing; only the queued one
/// is paid inside `Guy::inc_time`'s loop, and only that payment rolls.
/// The original's bowmen target `1/6`, which has stood at (1608, 8040)
/// since before 690, so their facing on 725 is the one their last swing
/// on 695 set and the attack is queued. This crate's target `1/7`, which
/// **walked** from (1800, 8472) to (1656, 8472) between 690 and 700, so
/// its attack angle on 725 is not the one 695 set and the attack is
/// held. Forcing the facing settled on 725–727 alone moves the word to
/// **743**, where the next parting is a death draw (`Unit::close+0xcb6`)
/// — also the arrow's. `docs/COMBAT.md` §42.5 is what both wait on.
///
/// **Item 495 landed the arrow and the word moved 725 → 762** — the
/// constant's delta, +37 (`docs/COMBAT.md` §46). Four things, each read
/// off the frame the last one left: the rolled shot comes down on the
/// original's step through the arc and `find_data_z` in
/// [`sim::num::single::Single`]; the ammo pool is stepped in slot order, so the
/// right bowman's shot rolls; `get_damage`'s height bonus reads each
/// side's `tile_z`; and `compare_target` ranks at the real bearing, where
/// the decompiler printed `find_angle(0, 0)`. On 686 every record now
/// agrees, and on 696 the bowmen take `1/6`. At 762 the original spends a
/// `Unit::fight+0x9b0` first, 8 draws against 9, and nothing parts on
/// 762 or 763; the widening's block is its window's (see
/// [`WIDENING_CHAPTER_TWO`]).
///
/// **Item 523 moved the word 762 → 900**, the constant's delta **+138**,
/// and 900 is run112's trace end: no draw parts on any frame of chapter
/// two, and no word does (`docs/COMBAT.md` §47). Three links, each read
/// off the frame the last one left. On 743 the original's `1/6` died and
/// `Unit::close` handed its squad to `1/7`, which this crate never
/// promoted, so on 762 `1/7` failed `is_captain` and skipped the
/// one-in-five roll. On 771 `0/9`'s shot struck `1/7` at the target's
/// current bearing where the original strikes at the shot's own `ex − sx,
/// ey − sy`. And the shot's landing led `1/7` by its unit speed where the
/// original leads by its first figure's `avg_speed`. The last two were
/// register pairs the decompiler dropped. The widening's block for this
/// move is the whole capture (see [`WIDENING_CHAPTER_TWO`]).
pub(crate) const GOLDEN_WORD_CHAPTER_TWO: i64 = 900;

/// **Chapter five's golden word** — the water (`docs/GOLDEN.md` §9, item
/// 535, run127). Two triremes and a fishing boat on sea region 70, the
/// first ships in any capture on this disk.
///
/// **The first walk parted at 617**, the frame after who=1's trireme is
/// born: the original spent 8 draws and this crate 6. The original's first
/// was `Guy::set_anim+0xf2f < Guy::move+0x166`, and its trailing
/// `Farms::inc_time+0x1de` was the value shift one draw makes. The widening
/// named the record on block 617. Both sides hold `1/6` attacking `0/6`
/// from the same seat, but the original's hull faces `671481856` and this
/// crate's was still turning to `−402259968`, the true bearing. The
/// original's is that bearing plus a quarter turn: a ship with `g` ("attacks
/// sideways") turns **broadside**, to the nearer side
/// (`Unit::fight@005fd4d0:698–714`, `docs/COMBAT.md` §49), so its figure
/// arrived on 617 and `Guy::move`'s arrival arm spent the draw.
///
/// **Item 535 landed the broadside and the word moved 617 → 621**, +4. On
/// 621 the original spends the landing scatter's two draws, `Ammo::init+
/// 0xcd9` and `+0xd0b`, 8 against 6: who=1's first round is in the air on
/// block 622, from a release point off the hull at (12445, 35807), and in
/// this crate's a frame later from the hull's own square.
///
/// **Item 542 moved it 621 → 664, +43** (`docs/COMBAT.md` §50). The
/// **delta**: the frame and the point were two causes, and the draw
/// named only the first. The event list holds a release at `starttime /
/// 67`, floored at 1 (`GraphicEvents::init_unit_events@008e2520`), not
/// `× 3 / 200`. The two agree on every release measured before run127 and
/// part on the Trireme's `400`: frame 5, one before this crate's 6. The
/// point is node 0 walking the keel, measured from run127 into
/// `sim::data::launch`'s table (piece 290, three rows). The widening then found
/// a third defect the draw never named: a sea figure's `z` is 0, not the
/// lake bed's `find_data_z`, so every trireme round had left at `sz −185`
/// against 88. With all three, the seven rounds launched through 662 agree
/// on every `AMMO` field this crate carries, `v1z` to the last digit.
///
/// **The block**, from [`WIDENING_CHAPTER_FIVE`]'s test on the new word:
/// on 664 the original spends `Guy::set_anim+0x97a < Guy::inc_time+0x271`
/// (28 draws against 27), and the only rows on block 665 are the fisher
/// `0/7`'s. Its orders are gone, `unit_masks`' packed bit is cleared, and
/// `mylos` is 4 → 6: the cast it was given at birth has ended. This crate
/// gave it no orders on 621 (parked 543), and nothing else parts under
/// the word. The window is run127 whole, so the ceiling does not move.
///
/// **Item 543 moved it 664 → 739, +75** (`docs/ORDERS.md` §23). The
/// **delta**: the fisher's cast was its **deploy**, the Fishermen's own
/// unpack `0x292` with `JOB_TIME` 40, and what issues it for a *human's*
/// boat is `Unit::think@005f6e40:163`–`199`, the rare-collector arm
/// between the caravan and the computer block. It is gated on
/// `leader_flags & 4` (human) and the packed bit, and it sits above `ai
/// off`'s exit, where this crate's only deploy, `think_fish`, sits below
/// it. The arm asks `calc_gather` and then `unpack_merchant(this, 4)`:
/// `[MOVE_TO, CAST]` on 621, arrival on 625, `spell_time` 1…39 over
/// 626–664, and on block 665 the orders gone, `packed` cleared and `mylos`
/// 4 → 6. All of it is the dump's own, and the leader's food and wealth
/// rows from 673 with it.
///
/// **The block**, from [`WIDENING_CHAPTER_FIVE`]'s test on the new word:
/// on 739 this crate spends `Guy::set_anim+0x97a < Guy::inc_time+0x1ed`,
/// an attack running out, and the original spends none (7 draws against
/// 6). No dumped record parts on 739 or 740. This crate's `1/6` is in
/// `CHAR_ATTACK3` (`anim 13`) with `end_time 3` on 739, where every swing
/// before it was `CHAR_ATTACK2`'s forty. The first row is `1/6 ammo[0]`,
/// which the dump holds alone on 742 (737 + 5, a full-length swing's first
/// release). That is the next item's hypothesis and no more. The window is run127 whole; the ceiling does not move.
///
/// **Item 549 moved it 739 → 900, +161** (`docs/ANIM.md` §4.13), and 900
/// is run127's trace end: no draw parts on any frame of chapter five. The
/// **delta**: `Guy::set_anim`'s attack arm replaces a rolled slot the
/// packet does not name with `CHAR_ATTACK2` (`get_animobj` null →
/// `cmove` of `0xc` at `0x5db279`). The Trireme's packet names `ATTACK1`
/// and `ATTACK2` only, so the original's `ATTACK3` roll on 737 played the
/// forty-frame swing, where this crate's played the three a missing slot
/// gets and ran out on 739. 543's hypothesis was the right one; the
/// length is art this crate already reads (`Art::piece_lengths`).
///
/// **The block**, from [`WIDENING_CHAPTER_FIVE`]'s test: the word is the
/// capture's end, so there is no block above it, and the window was
/// already run127 whole. The map fell from 224 keys to 30: the 29
/// standing rows, and `1/0`'s explore-order `facing` on 847, the declared
/// non-scoring formation mirror (parked 275). On 742 `1/6 ammo[0]` is in
/// both airs and all 506 of the capture's rounds agree on every field.
pub(crate) const GOLDEN_WORD_CHAPTER_FIVE: i64 = 900;

/// **Chapter six's golden word** — the air and the bird (`docs/GOLDEN.md`
/// §10, run168): **900 of 901, closed**. 900 is run168's trace end, and
/// no draw parts on any frame of the chapter.
///
/// **The delta** (item 652): 700 → 900, +200. `bird` is staged: `run_cmd`
/// case `0x52`'s `init_unit(9, BIRD)` and air patrol, at the channel's
/// cursor, through the sampling's own entry point
/// ([`crate::golden::STAGED_CURSOR`], `sim::Sim::spawn_bird_at`). The
/// cursor is **(0, 6)**, read off run169's packet at logger frame 701. The
/// `ConsoleWin`'s `mouse_coord_x/y` and the fresh `AirPatrolOrder`'s
/// waypoint agree. The bird's birth draw on 700 puts the AI scout's
/// `think_scout` roll back on the original's draw. Its edge coins land on
/// 750, 791 and 894 with the original's. At (0, 0) the walk parts on 894,
/// two frames early: `Unit::init` seats both cursors on (24, 24), and only
/// the patrol point moves.
///
/// Item 650 moved it 616 → 700 (`docs/COMBAT.md` §61). Neither aircraft's
/// idle search takes the other: `Object::poor_target`'s plane arm and
/// `valid_target_const`'s air ladder.
///
/// **The block**, from [`WIDENING_CHAPTER_SIX`]'s test on run168 whole
/// (605 to 899): the 701 rows are gone, the AI scout `1/0`'s move order
/// and path. Past the first block's 26 standing rows only the two
/// aircraft's `form` on their birth blocks part, 611 and 616. Both
/// aircraft hold their seats and no order to 899 on both sides, and no
/// round is in either air.
pub(crate) const GOLDEN_WORD_CHAPTER_SIX: i64 = 900;

/// `chapter_six_s_word_frame_is_widened_whole`'s window: **run168 whole**,
/// its first block, 605, to its last, 899 (item 652). Nothing parts
/// but the standing rows of the first block and the two aircraft's `form`
/// on their birth blocks.
pub(crate) const WIDENING_CHAPTER_SIX: (i64, i64) = (605, 901);

/// **Chapter six-b's golden word** — the air line from a base
/// (`docs/GOLDEN.md` §10, run175): **1250 of 1250, closed**. 1250 is
/// run175's trace end, and nothing parts on any frame of it: sequence
/// 1250, no value part.
///
/// **The delta** (item 680): 632 → 1250, +618. On 632 ours spent 34 draws
/// against 24, parting at draw 18 on ten `Unit::find_attack_pos+0xea9 <
/// Unit::fight+0xcb4` of the Fighter `0/6`'s. run177's packet at logger
/// frame 632 named the arm: `find_attack_pos` there answers 1 with the
/// same ten draws, and it is never called. `fight`'s captain arm runs
/// `find_new_target` drawlessly on every frame of an attack on a
/// **building** (`LAB_005fddf7`, `005fdeb4` → `005fdf50` → `005fdeea`),
/// and the Fighter's search, at its attack point, finds nothing, so
/// the attack dies (`docs/COMBAT.md` §62). With that arm built, the
/// Bomber `1/6`'s alternating `ATTACK` and `MOVE` from 700 to 1249 also
/// agrees: its search re-finds who=0's Airbase every frame.
///
/// **The block**, from [`WIDENING_CHAPTER_SIX_B`]'s test on run175 whole
/// (605 to 1250): the 633 and 634 rows are gone (the Fighter's order
/// stack, `dest_angle` and `idle`). Past the first block's 13 standing
/// rows only each aircraft's `form` and `order:target` on its birth block
/// part, 611 and 616, and the `order:target` rows are the harness's
/// (`Built::build_ids`, parked 681).
pub(crate) const GOLDEN_WORD_CHAPTER_SIX_B: i64 = 1250;

/// `chapter_six_b_s_word_frame_is_widened_whole`'s window: **run175
/// whole**, its first block, 605, to its last, 1250 (item 680). Item 651
/// pinned (605, 635) on the open word 632.
pub(crate) const WIDENING_CHAPTER_SIX_B: (i64, i64) = (605, 1251);

/// **Chapter eleven's golden word** — the guard line, an issuer the AI
/// never uses from a command (`docs/GOLDEN.md` §19, run190): **1250 of
/// 1250, closed**. 1250 is run190's trace end.
///
/// **The delta** (item 696): a new chapter, first walked at **724** with
/// the guard command's entry built (`input::group_guard` →
/// `Sim::group_action_guard`, siege filter off): 14 draws against 11 on
/// the wagon's figures, the value parting on 722 where the original's
/// supply wagon pushes the guard standing on its post. 724 → 726: the
/// land half of `detect_boat_collision` (`docs/COLLISION.md` §13.3,
/// §13.5), which a siege engine, a hero or a supply wagon takes as a ship
/// does. 726 → **734**: §4.3's escort row, a collider whose action is a
/// `GUARD` on me is soft. Both read off run191's brackets on the
/// original's own tick, not off a reading.
///
/// 734 → **1036** (item 703, `docs/COLLISION.md` §16): the collision
/// disc follows guy 0, not the unit. The wagon pushed the guard on tick
/// 732, and the original's guard, whose figures still stood on the old
/// cell, was refused its own step on tick 733 by a bit its old disc still
/// held. This crate had moved the bits with the push and stepped it
/// through. Beside it, a trackless crew guy's destination is guy 0's
/// position, so the blocked stand on tick 734 rolls the crew's idle and
/// not guy 0's: one `move_step+0x823` draw, not none. The chase to the
/// post, the stand on (3480, 12264) and the fight to 1036 then agree on
/// every row.
///
/// 1036 → **1133** (item 707, `docs/COMBAT.md` §63): **a guard's attack
/// is leashed to its post**. When the activity is a `GUARD`,
/// `Unit::fight` asks `check_target` with its guarding argument once
/// `valid_target` passes. That refuses a target past
/// `UNIT_GUARD_RESPOND_RANGE × 2 × 0x60` = 1,536 of the post. The reload
/// gate sits above it, so the guard met it on tick 1036 with `1/6` ≈1,780
/// off: the attack is killed with no draw. Its search, leashed too and
/// centred on the post, found nothing and wrote `near` −1. The same leash
/// keeps the sixteen-frame search from re-engaging (parked 705).
/// `target_opportunity`'s action gate keeps a human's `GUARD` from
/// answering the hit on 1091.
///
/// 1133 → **1139** (item 709, `docs/VISION.md` §10): **the hundredth-frame
/// resync forgets, and relights an attacker for its victims.**
/// `update_all_seen` runs on `frame % 100 == 33` and opens with
/// `World::clear_seen`; this crate skipped the clear. Its whole-disc
/// `update_seen(0)` relights a unit's `visible` cells first; this crate
/// did not. On 1033 the guard's byte still held who=1's bit, so the
/// resync kept its cell lit for who=1 and `1/6` fired on 1058, 1083 and
/// 1108 through the fog. On 1133 the byte was 0 and `1/6`'s own disc,
/// radius 4 from half-cell (8, 36), stops short of the guard's (9, 31):
/// `valid_target`'s fog test fails and the attack is dropped, drawless.
/// The clear alone fell to ~1050; the relight with it closes every 1134
/// row. A building target is seen through its `ever_seen` byte
/// (`BuildData::is_seen`), not the fog plane, which keeps Great Lakes'
/// word from falling to 9401 under the clear.
///
/// 1139 → **1250** (item 713, `docs/ANIM.md` §13): **`guy_flags & 0x20`
/// is guy 0's.** `Unit::set_in_danger` sets it on figures `0 .. guy_mark`
/// alone, and this crate held one flag for the unit. On tick 1100 the
/// guard's crew figure, re-rolling under the mirror, drew p91: `IDLE1`
/// (81 frames) with the flag, `IDLE2` (71) without. 71 runs out on block
/// 1138, tick 1138 is `do_guard`'s search arm, and the stand on 1139 is
/// the original's re-roll, `Guy::set_anim+0x97a < Unit::do_guard+0x7f4`.
///
/// **The delta**, this constant's: +111, 1139 → 1250, closed. Nothing
/// parts on any frame of run190's trace. The value rows the widening
/// dropped are its block's.
pub(crate) const GOLDEN_WORD_CHAPTER_ELEVEN: i64 = 1250;

/// `chapter_eleven_s_word_frame_is_widened_whole`'s window: **run190
/// whole**, 605 through 1250 (item 713, the word closed). The first pin
/// was (605, 726) on the word 724, then (605, 736) on 734, (605, 1038) on
/// 1036, (605, 1135) on 1133 and (605, 1141) on 1139.
pub(crate) const WIDENING_CHAPTER_ELEVEN: (i64, i64) = (605, 1251);

/// **Chapter twelve's golden word** — the follow line, an issuer the AI
/// never uses (`docs/GOLDEN.md` §20, item 714, run204): a Chariot
/// following a Supply Wagon and a Hoplite squad following a Chariot, each
/// leader walking, stopping and turning, through the DLL's `@follow`.
///
/// **The first walk, 717, open.** This crate has no follow: the harness
/// skips both `@follow` lines, so its followers stand and count `idle`
/// where the original's hold one `FOLLOWORDER` each. The sequence parts
/// first on 703, at an equal count: the original's chariot stands under
/// `do_follow` (`set_anim` at `5dac7a`) where this crate's idles
/// (`Unit::do_idle`). The value parts on 711, the chariot's first leg; the
/// count on **717**, ours 6 draws against 8, at draw 0: ours
/// `Farms::inc_time+0x1ae`, theirs two `5dac7a`s first.
///
/// 717 → **1150, closed** (item 714, `docs/ORDERS.md` §28): **the follow,
/// built.** `rondata::input::group_follow` pushes the group and calls
/// `Sim::group_action_follow`, which gives each orderable member one
/// `FOLLOW` on the leader; `Sim::do_follow` stands within `s + 0xc0` and
/// otherwise lays a `MOVE_TO` leg to the standoff point. `s` comes from the
/// follower's `los`, halved for a slower follower and again while the
/// leader walks. Nothing parts on any frame of run204's trace.
///
/// **The delta**, this constant's: +433, 717 → 1150, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWELVE: i64 = 1150;

/// `chapter_twelve_s_word_frame_is_widened_whole`'s window: **run204
/// whole**, 605 through 1150 (item 714, the word closed). The first pin
/// was (605, 719) on the word 717.
pub(crate) const WIDENING_CHAPTER_TWELVE: (i64, i64) = (605, 1151);

/// **Chapter thirteen's golden word** — the garrison line, an issuer the
/// AI never uses from a command (`docs/GOLDEN.md` §21, item 718, run208):
/// a Chariot and a Hoplite squad garrisoning one Barracks through the
/// DLL's `@garrison`, then the building's Eject through `@eject`.
///
/// **The first walk, 640, open.** This crate cannot take either command:
/// the harness skips both `@garrison` lines and the `@eject`, so its
/// chariot stands and counts `idle` where the original's holds a
/// `GARRISONORDER` under a plain leg from 622 and walks from 623. On
/// **640** this crate spends 37 draws against 36, parting at draw 30: an
/// extra `Guy::set_anim+0x97a < Guy::inc_time+0x271`, the standing
/// chariot's idle roll, where the original's walks. The walk's value
/// compare parts on 641; the widening's first rows are on 622.
///
/// 640 → **1000, closed** (item 718, `docs/ORDERS.md` §29): **the
/// garrison command and the Eject, entered.** `rondata::input::
/// group_garrison` pushes the group and calls `Sim::group_action_garrison`,
/// one `GARRISON` a member that `can_garrison` the building;
/// `group_eject_all` defers the building's ejection. Four fixes under
/// them, each from run208's widening: `check_target_path`'s GARRISON arm
/// cuts the walk at the door on the sixteen-frame review (699, 761); the
/// door is `adjacent_to`, not a ring of tiles; `kill_garrison_order`
/// walks the captain's chain; and `come_out` keeps the unit's angles and
/// turns a member to its captain's. Nothing parts on the draw stream or
/// the walk's values to run208's end.
///
/// **The delta**, this constant's: +360, 640 → 1000, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTEEN: i64 = 1000;

/// `chapter_thirteen_s_word_frame_is_widened_whole`'s window: **run208
/// whole**, 605 through 1000 (item 718, the word closed). The first pin
/// was (605, 642) on the word 640.
pub(crate) const WIDENING_CHAPTER_THIRTEEN: (i64, i64) = (605, 1001);

/// **Chapter fourteen's golden word** — the formation line, an issuer the
/// AI never uses (`docs/GOLDEN.md` §22, item 723, run210): a three-squad
/// group told Envelop standing and Line on the move through the DLL's
/// `@form`, with a right-click `@move` between.
///
/// **The first walk, 631, open.** This crate could not take the
/// formation command: the harness skipped both `@form` lines, so its nine
/// stood where the original's each hold a plain move to an Envelop slot
/// round the leader from 622 and walk from 623. On **631** this crate
/// spent 9 draws against 10, parting at draw 3: the original's leader
/// `0/6`, stopped on its slot, rolls an idle (`Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d`).
///
/// 631 → **1150, closed** (item 723, `docs/ORDERS.md` §30): **the
/// formation command, entered**, and two fixes under it.
/// `rondata::input::group_form` pushes the group and calls
/// `Sim::group_action_form` — the byte on every member and a group move
/// laid out in it — which alone moved the word to 740. Then:
/// `Groups::push_group` keeps an **equal group's slot and record** (the
/// player's last pushed slot, `equals_group`), so the right-click on 701
/// lays Envelop out from the standing layout's `(ox, oy)` and slot bytes
/// and **mirrors** it, 740 → 764; and `finish_insert` replays a copied
/// group move to its **`orig`**, the group's own point, not the leader's
/// slot, 764 → 1150. Nothing parts on the draw stream or the walk's
/// values to run210's end.
///
/// **The delta**, this constant's: +519, 631 → 1150, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_FOURTEEN: i64 = 1150;

/// `chapter_fourteen_s_word_frame_is_widened_whole`'s window: **run210
/// whole**, 605 through 1150 (item 723, the word closed). The first pin
/// was (605, 633) on the word 631.
pub(crate) const WIDENING_CHAPTER_FOURTEEN: (i64, i64) = (605, 1151);

/// **Chapter fifteen's golden word** — the group attack, an issuer the
/// AI rarely takes whole (`docs/GOLDEN.md` §23, item 731, run215): two
/// Hoplite squads walked in under a right-click `@move`, told to attack a
/// who=1 Chariot through the DLL's `@attack`, then an attack-move on the
/// ground through `@amove`.
///
/// **The first walk, 753, open.** This crate could not take the attack
/// command: the harness skipped `@attack`, so its six walked on under the
/// right-click's group move where the original's each hold an
/// `ATTACKORDER` on `1/6`, `mandatory 1`, over an approach leg from 736.
/// The charge spends no draw until **753**, where this crate spends 6
/// against 7, parting at draw 0: the original's extra `Guy::set_anim
/// +0x97a < Unit::move_step+0x823`.
///
/// 753 → **1250, closed** (item 731): **the attack command, entered.**
/// `rondata::input::group_attack` pushes the group and calls
/// `Sim::group_action_attack` with `mandatory` 1, one `ATTACK` a member
/// with the action bit, and that alone took the word to run215's trace
/// end: sequence 1250, no value part. The attack-move needed nothing:
/// `input::group_move_to` already took `orders` 2 into
/// `GroupAttackToOrder`s. The pool's widening then found `push_group`'s
/// fresh slot unstamped, which `Groups::copy_group@006fa690` stamps with
/// the frame; it spends no draw.
///
/// **The delta**, this constant's: +497, 753 → 1250, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTEEN: i64 = 1250;

/// `chapter_fifteen_s_word_frame_is_widened_whole`'s window: **run215
/// whole**, 605 through 1250 (item 731, the word closed). The first pin
/// was (605, 755) on the word 753. Its pool half, `widen_pool`, reads
/// who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_FIFTEEN: (i64, i64) = (605, 1251);

/// **Chapter sixteen's golden word** — explore and flee, the move
/// issuer's trailing selector (`docs/GOLDEN.md` §24, item 738, run219): a
/// Chariot and a Hoplite squad told to explore through the DLL's
/// `@explore` and to flee through `@flee`, `issue_move_to` with `orders` 3
/// and 4, each explorer walking past a goody box.
///
/// **The first walk, 838, open.** The crate took both selectors from the
/// start (`input::group_move_to` with `orders` 3 and 4), and every class,
/// box leg and box opening agreed. It parted on the **re-issue behind the
/// box leg**: `Group::finish_insert@0070e620` replays the copied explore
/// to its `orig`, the click, and this crate, which carried no `orig` on a
/// plain move, replayed it to the snapped `dest`. The original's chariot
/// stands on its click on 838 and goes idle — two `Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d` rolls, 7 draws against this crate's 5, parting at
/// draw 0 — while this crate's walks on to (2424, 17304).
///
/// 838 → **1250, closed** (item 738): **a plain move's `orig`, carried.**
/// `MoveOrder::orig` takes the click in `action_move_near`'s plain arm,
/// and `finish_insert` replays a copied move to it. That alone took the
/// word to run219's trace end: sequence 1250, no value part.
///
/// **The delta**, this constant's: +412, 838 → 1250, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTEEN: i64 = 1250;

/// `chapter_sixteen_s_word_frame_is_widened_whole`'s window: **run219
/// whole**, 605 through 1250 (item 738, the word closed). The first pin
/// was (605, 840) on the word 838. Its pool half, `widen_pool`, reads
/// who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_SIXTEEN: (i64, i64) = (605, 1251);

/// **Chapter seventeen's golden word** — the flight line (`docs/GOLDEN.md`
/// §25, item 746, run223): a Fighter and a Bomber pair sent home to a
/// staged Airbase through the DLL's `@flight`, and at who=1's Barracks
/// through `@strike`, both `CommandManager::issue_flight@00941d40`.
///
/// **The first walk, 642, open.** The harness skips both verbs by name,
/// since this crate does not enter the flight command. On 642, the first
/// frame of `0/6`'s `StrafeOrder` home, the original spends the Fighter's
/// `cruising_alt` redraw — `Random::get` at `Unit::do_air_physics+0xba`
/// (`0x5e878a`), which a non-bomber throws when `(o + frame) & 7 == 0` —
/// 7 draws against this crate's 6, parting at draw 0. On 644 this crate
/// spends an idle roll for the Fighter, standing without an order, that
/// the original does not.
///
/// **The command entered, 642 held** (item 746, `docs/ORDERS.md` §32):
/// `input::group_flight` → `Sim::group_action_flight` gives each aircraft
/// its `StrafeOrder` home on its processed block, whole and compared, and
/// the refused strike nothing. The word stays on the draw: the flight
/// itself, `do_air_physics` and the landing, is not built, and a
/// `cruising_alt` draw without the step it belongs to would move the word
/// with the positions already parted.
///
/// **The flight home, flown: 805, open** (item 759, `docs/ORDERS.md`
/// §33). `Unit::do_strafe` takes a flight home into `do_air_physics`:
/// the Fighter's redraw on every eighth frame, `check_fuel`'s approach,
/// the returning bank, `pitch_aircraft`, the step, and `land_plane` into
/// its base. On 642 every aircraft agrees whole — `0/6`'s point (11664,
/// 16262), heading, bank 10, pitch 2 and altitude 2, the pair still on
/// their pads — and so does every redraw to 714, the Fighter's landing on
/// 722 and the pair's flight home on 662–665. The word is the first bomb:
/// on 805 the original spends `Guy::set_anim+0xf2f < Unit::set_anim+0x56
/// < Unit::do_strafe+0x9d0`, 5 draws against 4 at draw 0, the patrol's
/// strafe on `1/2006` going to `CHAR_ATTACK2`.
///
/// **The pair's patrol, flown: 821, open** (item 763, `docs/ORDERS.md`
/// §34). `do_strafe` turns the flying strike on the unseen Barracks into
/// an `AirPatrolOrder` over its point and `work` flies it the same frame
/// (666); the patrol flies through `do_air_physics`' non-returning arms,
/// and a plane's step now lights the fog as it flies (`set_new_location`'s
/// ring pass), so the Barracks is first seen between the pair's searches
/// on 760 and 776. The search pushes the strike `QUEUE_FIRST` on 776 and
/// 777 — with no `update_action`, so `orders_x/y` keep the frame's own —
/// and `0/8` bombs on 805 (`do_strafe+0x9d0`, `recharging 31`), all as
/// the original. The word is the bomb's landing: on 821 the original
/// spends `Object::take_damage+0xe1 < Object::do_damage < Ammo::do_damage`,
/// 5 draws against 4 at draw 0, and the Barracks is at `damage 45` on
/// block 822 where ours is 0. The bomb's round is released by the
/// animation's event (`anim.rs`'s `guy_release_events`, which fires for
/// an `ATTACK`/`ATTACK_GROUND` front order only), fenced this tranche.
///
/// **The strafe's round: 1400, closed** (item 770, `docs/ORDERS.md` §35).
/// A strafe with a target releases: `Guy::execute_events`' `+0xdc` arm
/// takes a `StrafeOrder`'s own `ox/whom/uid` (its `UnitOrder` vtable at
/// `0xb47b08` answers `+0x18` 1, `+0x2c` 0), and the bomb leaves from the
/// plane's figure `z` and one of its two bays, lands one tile ahead along
/// the heading with no draw, and falls in `(int)sqrtf(2(ez − sz) /
/// GRAV_Z)`, 17 frames. On 821 the original's `take_damage+0xe1` is ours
/// too, and the stream agrees to run223's last frame: sequence 1400, no
/// value part. The widening, moved to run223 whole, has the Barracks'
/// `damage` agreeing on every block to its death on 1080; what stands is
/// the tank from 1212 (parked 765), which spends no draw to 1400. run235
/// (`AMMO=5`) diff-backs every bomb's record on 800–1100.
///
/// **The delta**, this constant's: +579, 821 → 1400, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTEEN: i64 = 1400;

/// `chapter_seventeen_s_word_frame_is_widened_whole`'s window: **run223
/// whole**, (605, 1401), since item 770 closed the word at 1400; (605,
/// 823) since item 763, the word 821 and the bomb's damage on 822;
/// (605, 807) since item 759, the word 805 and the bomb on 806; (605,
/// 667) before it, the word 642 and the pair's strafe on 662 and strike
/// on 666 (item 746); the first pin was (605, 645). Its pool half,
/// `widen_pool`, reads who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_SEVENTEEN: (i64, i64) = (605, 1401);

/// **Chapter eighteen's golden word** — the build line, an issuer the AI
/// takes through its own planner (`docs/GOLDEN.md` §26, item 779,
/// run241): **1450 of 1450, closed**. Sequence 1450, no value part.
///
/// **The first pin, 642, open**: the harness skipped both `@build` lines,
/// the command having no entry into this simulation. On 642 this crate
/// spent 7 draws against 6, parting at draw 0 on an idle citizen's roll
/// (`Guy::set_anim+0x97a < Guy::inc_time+0x271`) that the original's,
/// walking to its site, does not spend.
///
/// **The command entered, 1450, closed** (item 779, `docs/ORDERS.md`
/// §36): `input::group_build` → `Sim::group_action_build` places and pays
/// for the site once and swarms the group at `QUEUE_NEW` — a `MOVEORDER`
/// for a human's builder and the `BUILDORDER` behind it — and the
/// one-unit swarm asks whose builder it is, so `find_build_spot`'s help
/// on 1097 is a `MOVEORDER` too. The walk agrees to run241's end: the
/// ring spots, the first frames of construction on 709 and 721,
/// `construct_hits` block for block, the completions on 948 and 1141.
///
/// **The delta**, this constant's: +808, 642 → 1450, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTEEN: i64 = 1450;

/// `chapter_eighteen_s_word_frame_is_widened_whole`'s window: **run241
/// whole**, (605, 1451), since the command entered; (605, 645) at the
/// first pin, the word 642. Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_EIGHTEEN: (i64, i64) = (605, 1451);

/// **Chapter nineteen's golden word** — the cast line, a Spy's Informer
/// on an enemy building (`docs/GOLDEN.md` §27, item 790, run245).
/// ~~669, open~~ with the harness skipping `@spell`: an idle Spy's
/// animation roll where the original's walks to its ring spot. **1100,
/// closed**, the spell command entered (`docs/ORDERS.md` §37).
pub(crate) const GOLDEN_WORD_CHAPTER_NINETEEN: i64 = 1100;

/// `chapter_nineteen_s_word_frame_is_widened_whole`'s window.
pub(crate) const WIDENING_CHAPTER_NINETEEN: (i64, i64) = (605, 1101);

/// **Chapter twenty's golden word** — the board line: the transport
/// toggle and the move it gates (`docs/GOLDEN.md` §28, item 803, run249).
/// **1300, closed on the first walk**: the command's entry,
/// `input::group_set_transport` over `Sim::set_transport`, landed with the
/// chapter before the capture, and the stream agrees to run249's end — the
/// toggle, both plans, the unflagged Chariot stopping at the shore, the two
/// Transport casts and barges, and the disembark on the east bank.
///
/// **The delta**, this constant's: 1300 at its first pin, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY: i64 = 1300;

/// `chapter_twenty_s_word_frame_is_widened_whole`'s window: **run249
/// whole**, (605, 1301). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY: (i64, i64) = (605, 1301);

/// **Chapter twenty-one's golden word** — the repair line: a player's
/// right-click on a damaged building (`docs/GOLDEN.md` §29, item 813,
/// run255). ~~1141, open, on the first walk~~: the command's entry,
/// `input::group_swarm_around` over `Sim::group_swarm_around`, and piece
/// 120's launch bays landed with the chapter before the capture, and the
/// stream agreed through the whole repair line — the arrows, the peace,
/// both swarms, the repair on 930–931 and the three late orders dying on
/// 968, 969 and 1023 — to the idle citizens' own gather walks, where on
/// 1141 the original's `0/7` spent a walk step's animation draw beside
/// `0/8`'s and ours did not. **1300, closed** (item 824): a human's found
/// gather drops its group (`think_peasant@005f5760`'s `+0x80` write at
/// `5f590c`), so `0/7`'s camp approach on 1131 is no longer refused the
/// spot `0/8` was sent to by `find_ordered_collision`'s own-group arm —
/// `MOVEORDER` `x` 4104 here against 4296 there, from `group` 0 here
/// against −1 there on 1130.
///
/// **The delta**, this constant's: +159, 1141 → 1300, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_ONE: i64 = 1300;

/// `chapter_twenty_one_s_word_frame_is_widened_whole`'s window: **run255
/// whole**, (605, 1301). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_ONE: (i64, i64) = (605, 1301);

/// **Chapter twenty-two's golden word** — the launch line: a strike from
/// inside a base (`docs/GOLDEN.md` §31, item 836, run265). ~~778, open, on
/// the first walk~~: the original spent the launched Fighter's
/// `cruising_alt` redraw (`do_air_physics+0xba`), 5 draws against 4, with
/// `0/6`'s stack parted on 768 (a `STRAFEORDER` laid inside there, none
/// here). **923, open** (item 836, the launch line built): the strike
/// laid inside, the tank's gate, `do_launch`, the EXIT at an Airbase and
/// the flight agree through 797; on 798 the climb's `pitch` parts, 40.0
/// here against 38.0 there, and on 923 the original's Fighter plays its
/// attack (`Guy::set_anim+0xf2f < Unit::set_anim+0x56`), 6 draws against
/// 5 at draw 0. **1500, closed** (item 842, `docs/ORDERS.md` §39): the
/// Fighter's type strafes (`w`, `unit_flags & 0x400000`), so on its strike
/// `pitch_aircraft` wants half the `cruising_alt` — 798's `pitch` 38.0 on
/// both sides — and its round takes no scatter, so 923 is `set_anim` and
/// five `Farms::inc_time` on both. The stream agrees to run265's end.
///
/// **The delta**, this constant's: +577, 923 → 1500, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_TWO: i64 = 1500;

/// `chapter_twenty_two_s_word_frame_is_widened_whole`'s window.
pub(crate) const WIDENING_CHAPTER_TWENTY_TWO: (i64, i64) = (605, 1501);

/// **Chapter twenty-three's golden word** — the repeat line: an Airbase's
/// repeat toggled off between two landings (`docs/GOLDEN.md` §32, item
/// 867, run281). **1840, closed, on the first walk**, with the
/// `@buildmask` line skipped: the toggle, the landings off the
/// non-repeating base and `0/6`'s kill at its full tank draw nothing, so
/// the stream agrees to run281's end (it is run265's game on all 1,501
/// frames the two share). What parts is values, by the widening: 1442,
/// `0/2007`'s `build:repeat_air` (ours 1, theirs 0); 1489 and 1513, `0/7`'s
/// and `0/8`'s kept patrol here against none there. **The command entered
/// in the same item** (`Sim::action_buildmask`, the repeat button's toggle)
/// closes all three; the word does not move.
///
/// **The delta**, this constant's: 1840 on the first walk, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_THREE: i64 = 1840;

/// `chapter_twenty_three_s_word_frame_is_widened_whole`'s window:
/// **run281 whole**, (605, 1841). Its pool half, `widen_pool`, reads
/// who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_THREE: (i64, i64) = (605, 1841);

/// **Chapter twenty-four's golden word** — the queue line: a Barracks'
/// infinite queue toggled on between two finishes (`docs/GOLDEN.md` §33,
/// item 877, run285). **855, open, on the first walk**, with both
/// `@queueup` lines skipped and `@buildmask` 0x40 writing nothing: on 855
/// the original's Hoplites finish and train a squad this crate does not
/// make (it queued nothing), and the draws part there. What parts before
/// it is values, by the widening: 622, `0/2007`'s `queued` (ours 0,
/// theirs 1) and who=0's food and timber (254 and 241 here, 203 and 203
/// there); 642, wealth (114 against 61); 856, the three Hoplites the dump
/// holds alone. **1560, closed** (the commands entered in the same item:
/// `input::group_queue_up` → `Sim::action_queue_up`, the 0x40 toggle in
/// `Sim::action_buildmask`, and `do_queue`'s re-queue,
/// `Sim::requeue_infinite`, `docs/PRODUCTION.md` "The infinite queue"):
/// the three finishes, the re-queue and its refusal agree, and the stream
/// agrees to run285's end.
///
/// **The delta**, this constant's: +705, 855 → 1560, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_FOUR: i64 = 1560;

/// `chapter_twenty_four_s_word_frame_is_widened_whole`'s window: ~~run285
/// from its first block to two past the first walk's word, (605, 858)~~
/// **run285 whole**, (605, 1561), once the word closed. Its pool half,
/// `widen_pool`, reads who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_FOUR: (i64, i64) = (605, 1561);

/// **Chapter twenty-five's golden word** — the cancel line: a Barracks'
/// queue cancelled inside a run, across two types, on an infinite queue
/// and from the end (`docs/GOLDEN.md` §34, item 884, run292). **855,
/// open, on the first walk**, with the four `@unqueue` lines skipped: the
/// head Hoplite the original cancelled on 761 finishes here and trains a
/// squad the original never makes, and the draws part there. What parts
/// before it is values, by the widening: 702, `0/2007`'s `queued` (ours
/// 3, theirs 2) and who=0's food and timber (157 and 121 here, 210 and
/// 162 there); 842, `build:infinite_queue` (ours 1, theirs 0). **1466,
/// closed** (the cancel entered in the same item: `input::unqueue` →
/// `Sim::action_unqueue`, `docs/PRODUCTION.md` "The player's cancel"):
/// the four arms, the Bowmen's finish without a re-queue and the last
/// Hoplite's agree, and the stream agrees to run292's end.
///
/// **The delta**, this constant's: +611, 855 → 1466, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_FIVE: i64 = 1466;

/// `chapter_twenty_five_s_word_frame_is_widened_whole`'s window: ~~run292
/// from its first block to two past the first walk's word, (605, 858)~~
/// **run292 whole**, (605, 1467), once the word closed. Its pool half,
/// `widen_pool`, reads who=0's `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_FIVE: (i64, i64) = (605, 1467);

/// **Chapter twenty-six's golden word** — the research line: a
/// technology through the player's command at who=0's Library
/// (`docs/GOLDEN.md` §35, item 883, run296). **1492, closed, on the first
/// walk**, with a technology's `@queueup` skipped: a research spends no
/// draw, and the Hoplites are queued on both sides. What the research
/// moves is values, by the widening: 622, `0/2005`'s `queued` (ours 0,
/// theirs 1) and who=0's food (254 and 134); 652, timber and wealth; 822,
/// `epochs`, `epoch[0]` and `discovered`; 1023, `epoch[3]`; 1024, `0/0`'s
/// `mylos`; 1242, `epoch[2]`; 1243, the commerce cap. **The research
/// entered** in the same item (`input::group_queue_up` →
/// `Sim::action_queue_research`, `docs/PRODUCTION.md` "The player's
/// research"): every one of those rows agrees, and the word stays closed.
///
/// **The delta**, this constant's: none, 1492 closed on the first walk
/// and after the build; the widening's value rows are the move.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_SIX: i64 = 1492;

/// `chapter_twenty_six_s_word_frame_is_widened_whole`'s window: **run296
/// whole**, (605, 1493). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_SIX: (i64, i64) = (605, 1493);

/// **Chapter twenty-seven's golden word** — the upgrade line: a unit
/// upgrade through the player's command at who=0's Barracks, and the
/// finish that converts the line (`docs/GOLDEN.md` §36, item 901, run300).
/// **1102, open, on the first walk**: on 922 `Leader::gain_tech`'s queue
/// loop re-targets the queued Slingers entry to Javelineers in place
/// (`queue[0].type`, ours 82 and theirs 83), which this crate does not do,
/// so the entry trains a Slinger squad here on 1102 and the draws part
/// there, the births' `Guy::init`.
///
/// **1560, closed** (the queue loop built in the same item,
/// `Sim::retarget_queued_to`, `docs/TECH.md` "The queue loop"): the entry
/// is re-targeted on 922, both squads are Javelineers on the original's
/// blocks, and the stream agrees to run300's end.
///
/// **The delta**, this constant's: +458, 1102 → 1560, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_SEVEN: i64 = 1560;

/// `chapter_twenty_seven_s_word_frame_is_widened_whole`'s window: ~~run300
/// from its first block to two past the first walk's word, (605, 1105)~~
/// **run300 whole**, (605, 1561), once the word closed. Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_SEVEN: (i64, i64) = (605, 1561);

/// **Chapter twenty-eight's golden word** — two buildings under one
/// command: `Group::action_queue_up`'s sort and passes across two
/// Barracks, the infinite toggle on two, and the command's building group
/// of two in the pool (`docs/GOLDEN.md` §37, item 888, run304).
///
/// **1580, closed, on the first walk**: a pool slot spends no draw, and
/// the queues and bits agree on every block. The widening parts on 642,
/// who=0's slot 0 `held` — the command's building group of two, which
/// `Sim::push_command_buildings` did not seat — and on 825 and 876 the
/// trained squads' `group`, one slot off.
///
/// **The delta**, this constant's: the first pin, 1580, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_EIGHT: i64 = 1580;

/// `chapter_twenty_eight_s_word_frame_is_widened_whole`'s window: run304
/// whole, (605, 1581). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_EIGHT: (i64, i64) = (605, 1581);

/// **Chapter twenty-nine's golden word** — the repeat launch: chapter
/// twenty-two's game with no toggle, its three kept patrols relaunched
/// under the bit at their full tanks, and a Biplane trained at the
/// Airbase (`docs/GOLDEN.md` §38, item 915, run308).
///
/// **1745, open, on the first walk**: on 1746 the Biplane `0/9` trained
/// at the Airbase is out on the EXIT's point here and idling (ours alone
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d` on 1745's tick), and inside
/// `0/2007` there with no order. The three relaunches (1585, 1789, 1813)
/// agree whole.
///
/// **2070, closed** (item 915, `Build::train@0062f9b0`'s `CARRY_AIR` arm,
/// `docs/PRODUCTION.md` "The trained aircraft"): the Biplane stays in the
/// base, and the stream agrees to run308's end.
///
/// **The delta**, this constant's: +325, 1745 → 2070, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_TWENTY_NINE: i64 = 2070;

/// `chapter_twenty_nine_s_word_frame_is_widened_whole`'s window: run308
/// whole, (605, 2071). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_TWENTY_NINE: (i64, i64) = (605, 2071);

/// **Chapter thirty's golden word** — the gather point (item 928,
/// `docs/GOLDEN.md` §39, run312).
///
/// **822, open, on the first walk** (`@gatherpoint` skipped): theirs 7
/// draws against ours 6, theirs alone `Guy::set_anim+0x97a <
/// Unit::do_idle+0x7d` — the Citizen `0/10` idling at its Woodcutter,
/// which it walked to under the City's gather point from 760, where here
/// it stands south of the City with no order. The first value parting is
/// 618, 2007's list.
///
/// **1450, closed** (item 928, `docs/PRODUCTION.md` "The gather point":
/// `Sim::action_gather_point`, `come_out`'s gather block and routing, and
/// `Build::train`'s "inside" arm): the stream agrees to run312's end.
///
/// **The delta**, this constant's: +628, 822 → 1450, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY: i64 = 1450;

/// `chapter_thirty_s_word_frame_is_widened_whole`'s window: run312 whole,
/// (605, 1451). Its pool half, `widen_pool`, reads who=0's `GROUPDATA` on
/// the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY: (i64, i64) = (605, 1451);

/// **Chapter thirty-one's golden word** — the gather point's other arms
/// (item 955, `docs/GOLDEN.md` §40, run338).
///
/// **740, open, on the first walk**: theirs 12 draws against ours 10, ours
/// alone `Guy::set_anim+0x97a < Unit::do_idle+0x7d` — the Citizen `0/11`
/// idling at its ground point here and still walking to it there, from
/// (3960, 31368), where the lone arm's re-seat left it: `FILTER_ALL`
/// counts the seeker (falsifier 3). The first value parting is 718,
/// `0/11`'s `pos`.
///
/// **1400, closed** (item 955, `docs/PRODUCTION.md` "The gather point"):
/// `FILTER_ALL` counts the seeker (740 → 884); the squad's target sweep
/// is a squad placement with its own default span (884 → 892 → 1400);
/// with the waypoints, the third re-seat, and each re-seat's spot as the
/// leg's origin. The stream agrees to run338's end.
///
/// **The delta**, this constant's: +660, 740 → 1400, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_ONE: i64 = 1400;

/// `chapter_thirty_one_s_word_frame_is_widened_whole`'s window: run338
/// whole, (605, 1401). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY_ONE: (i64, i64) = (605, 1401);

/// **Chapter thirty-two's golden word** — an Airbase's gather point
/// (item 947, `docs/GOLDEN.md` §41, run344).
///
/// **1751, open, on the first walk**: the stream parts where run344's
/// Biplane, launched on 1747 on a patrol over the list, flies and this
/// crate's sits inside with no order. The first value parting is 1602,
/// the three planes' stacks (the hangar loop of `Build::add_gather_point`).
///
/// **2360, closed** (item 947, `docs/PRODUCTION.md` "The gather point"):
/// the hangar loop and `clear_gather`'s half, `Build::train`'s `CARRY_AIR`
/// arm, and a patrol that holds its points and walks them. The stream
/// agrees to run344's end.
///
/// **The delta**, this constant's: +609, 1751 → 2360, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_TWO: i64 = 2360;

/// `chapter_thirty_two_s_word_frame_is_widened_whole`'s window: run344
/// whole, (605, 2361). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY_TWO: (i64, i64) = (605, 2361);

/// **Chapter thirty-three's golden word** — an Airbase's launch issuers
/// (item 976, `docs/GOLDEN.md` §42, run358).
///
/// **2287, open, on the first walk**: theirs 5 draws against ours 4,
/// theirs alone `Unit::do_air_physics+0xba` — the Biplane `0/9`'s
/// altitude redraw on `(9 + 2287) & 7 == 0`, flying the patrol over P1
/// the Airbase's launch patrol gave it on 2282, where here it stands inside
/// with no order. The first value parting is 2262, `0/8`'s stack: the
/// launch strike.
///
/// **2740, closed** (item 976, `docs/PRODUCTION.md` "The launch
/// commands": `Sim::group_action_launch_patrol`,
/// `group_action_launch_flight`, action 3's launch at an Airbase and
/// `do_strafe`'s escort). The stream agrees to run358's end, and so does
/// every word of the value stream.
///
/// **The delta**, this constant's: +453, 2287 → 2740, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_THREE: i64 = 2740;

/// `chapter_thirty_three_s_word_frame_is_widened_whole`'s window: run358
/// whole, (605, 2741). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY_THREE: (i64, i64) = (605, 2741);

/// **Chapter thirty-four's golden word** — the launch commands' other
/// arms (item 1009, `docs/GOLDEN.md` §43, run362).
///
/// **2322, open, on the first walk**: theirs 16 draws against ours 15,
/// theirs alone `Unit::do_air_physics+0xba` — `0/7`'s flight home to
/// `0/2008`, which the right-click on that base gave it on 2307, where here
/// it stands inside with no order. The first value parting is 2307,
/// `0/7`'s stack.
///
/// **2850, closed** (item 1009, `docs/PRODUCTION.md` "The launch
/// commands": `action_launch_flight`'s `MOVE_TO` arm, and the base's
/// height at 0 or above in the approach home). The stream agrees to
/// run362's end, and so does every word of the value stream.
///
/// **The delta**, this constant's: +528, 2322 → 2850, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_FOUR: i64 = 2850;

/// `chapter_thirty_four_s_word_frame_is_widened_whole`'s window: run362
/// whole, (605, 2851). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY_FOUR: (i64, i64) = (605, 2851);

/// **Chapter thirty-five's golden word** — the Helicopter's and missiles'
/// launch arms (item 1019, `docs/GOLDEN.md` §44, run371).
///
/// **2445, open, on the first walk**: theirs 7 draws against ours 4 —
/// `Unit::do_spec_anim`'s two for a Helicopter's exit (`5e59ef`,
/// `5e5a0f`) and `Guy::set_anim+0x97a < Unit::do_idle+0x7d`: the first
/// Helicopter, `0/11`, trained at `0/2008` with no gather point, comes out
/// at once and idles, where here it stays inside. The first value parting
/// is 2227, the silo's queue (one V2 there, two here).
///
/// **2675, open** (item 1019, `docs/PRODUCTION.md` "The Helicopter and
/// the missile under a point": the Helicopter's exit at its birth and its
/// two draws, the first-point block of `Build::train`, the Helicopter's
/// attack-move from `add_air_patrol_order`, and the silo's one missile):
/// theirs 2 draws against ours 1, theirs alone `Guy::set_anim+0x97a <
/// Guy::move+0x19f` — the second Helicopter, `0/12`, out of `0/2008` on
/// 2674 on its attack-move to P_h, whose figure stands a frame before it
/// walks there and walks at once here. The first value parting is 2659,
/// `0/12`'s birth seat (parked 646's family).
///
/// **2701, open** (item 1048, `docs/PRODUCTION.md` "The Helicopter's
/// flight"): the planners' straight path for a type that flies like a
/// helicopter (`find_path`, `find_wpath`, `find_tpath`), `Unit::work`'s
/// separation of two of one type within `0x180`, and the figure's climb
/// in `Guy::set_new_location`. `0/12` flies straight to P_h and `0/11` is
/// pushed off it, both to the unit on every block; `0/12`'s figure, put
/// on its unit by the push, takes the arrival stand on 2675. Theirs 4
/// draws against ours 3 on 2701, theirs first `Ammo::init+0xae8` and
/// `+0xb25`: the V2's round off the silo (parked 1050, 1051). The first
/// value parting is 2702, `0/10`'s round.
///
/// **3260, closed** (item 1050, `docs/PRODUCTION.md` "The missile's
/// launch and round"): the flight command's missile arm and
/// `add_strafe_order`'s head, an `AIRATTACKGROUNDORDER` on `1/2006`'s point;
/// the silo's `recharging` 30 at the launch and `do_missile_launch`'s
/// countdown; the missile out on the silo's own point, its one step, and
/// `Ammo::init`'s missile arm — the launch offset, the doubled scatter
/// (`Ammo::init+0xae8`/`+0xb25` on 2701, `s` 22), the spline's 120 frames
/// — and its end, `Object::die` with no death draw. The stream agrees to
/// run371's end, and so does every word of the value stream. What the
/// widening still holds of the V2 is its blast: on 2821 the dump's
/// Barracks `1/2006` is gone, where here it stood at 400 damage of 1200.
/// **Item 1077 built it, and the word does not move**: the round has no
/// target, and `Ammo::check_hit`'s `find_building_at` on its landing tile
/// makes the Barracks its own, struck whole rather than as a fringe
/// (`docs/COMBAT.md` §73). The widening's V2 row on 2821 is gone (43 → 42,
/// its block in `chapter_thirty_five_s_word_frame_is_widened_whole`).
///
/// **The delta**, this constant's: +559, 2701 → 3260, closed; item 1077,
/// +0.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_FIVE: i64 = 3260;

/// `chapter_thirty_five_s_word_frame_is_widened_whole`'s window: run371
/// whole, (605, 3261). Its pool half, `widen_pool`, reads who=0's
/// `GROUPDATA` on the same blocks.
pub(crate) const WIDENING_CHAPTER_THIRTY_FIVE: (i64, i64) = (605, 3261);

/// **Chapter thirty-six's golden word** — the missile's other arms
/// (`docs/GOLDEN.md` §45, item 1078, run390): chapter thirty-five whole,
/// two more silos with a V2 each, a strike pressed twice on one silo, the
/// redraw on the V2's launch frame, and `MISSILE_DEFENSE_BONUS` at the
/// blast and at the order.
///
/// **3111, open, on the first walk** (with `action_launch_flight`'s
/// missile pass-over already built, item 1078): theirs spends no draw of
/// V2c `0/15`'s, which the shield refused an order on 3081; ours ordered
/// it and fires its two scatter draws on its launch, 3111. The value
/// stream's first parting under the word is 2722, the V2's price.
///
/// **3169, open** (item 1078, `docs/PRODUCTION.md` "The missile's other
/// arms"): a missile that fires leaves `num_units` (`Unit::close`'s
/// `track_unit_type(·, −1)`), so the two new V2s are priced 100 and 120
/// as in run390; and the shield refuses a missile's order on its holder,
/// so V2c `0/15` stays inside with no order on 3082. The word is V2b's
/// round coming down on T_home `1/2007` in who=1's land: run390 closes
/// it under the shield, and this crate wounds the Barracks (its first
/// wound's `% 100`). The widening goes 284 → 266 rows, all past 3169.
///
/// **3420, closed on the draw stream** (item 1078): the shield closes a
/// missile's round in its holder's land (`Sim::land`'s missile arm,
/// `678337`..`67845d`), so V2b's round comes down on T_home on 3169 and
/// strikes nothing, as in run390. The stream agrees to run390's end, and
/// so does every frame's word (`values at None`). The widening goes 266
/// → 59 rows: chapter thirty-five's forty-two, and the new units' `form`
/// and the V2s' seats inside their silos (parked 646's family).
///
/// **The delta**, this constant's: the first walk, 3111; +58, 3169;
/// +251, 3420, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_SIX: i64 = 3420;

/// `chapter_thirty_six_s_word_frame_is_widened_whole`'s window: run390
/// whole, (605, 3421).
pub(crate) const WIDENING_CHAPTER_THIRTY_SIX: (i64, i64) = (605, 3421);

/// **Chapter thirty-seven's golden word** — the nuke (`docs/GOLDEN.md`
/// §46, item 1091, run397): a cast of its own on the golden start, the
/// nuke researched at a silo and trained, its strike with the shield given
/// in the countdown, a round with no scatter, and forty frames of
/// `Nuke::do_damage`.
///
/// **3490, closed, on the first walk with the nuke built** (item 1091):
/// the draw stream agrees to the window's end, and so does every frame's
/// word. Unbuilt, the walk read **3081**, the V2's doubled scatter's two
/// draws on the nuke's launch, which the original never spends (a nuke's
/// scatter is 0, `67c64b`), and the first value parting on 3082, the
/// round's landing off the target's point.
///
/// **The delta**, this constant's: 3081 → 3490.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_SEVEN: i64 = 3490;

/// `chapter_thirty_seven_s_word_frame_is_widened_whole`'s window: run397
/// whole, (605, 3491).
pub(crate) const WIDENING_CHAPTER_THIRTY_SEVEN: (i64, i64) = (605, 3491);

/// **Chapter thirty-eight's golden word** — the air line under fire
/// (`docs/GOLDEN.md` §47, item 1102, run404): two Bombers flown at a who=1
/// Barracks past a Radar Air Defense, an Anti-Aircraft Battery and an
/// Infantry squad, each flak round's roll by the Bomber's altitude, and
/// both Bombers shot down.
///
/// **742, the first walk** (item 1102): the Anti-Aircraft Battery's first
/// attack spends `Unit::fight`'s jam roll, `GameAccess::rnd(100)` against
/// `jam_unit_radar_prob` (`5fee89`), which this crate did not.
///
/// **776, open** (item 1102, the jam roll built in `Sim::swing_anim`):
/// theirs starts a guy's walk (`Guy::set_anim+0xf2f < Guy::move+0x166`)
/// that ours does not — the Infantry squad's, whose `myspeed` has read 32
/// against 34 since its birth on 621, and whose army move has parted in
/// its offsets since 765. The flak roll and the crash are built beside
/// it: the Battery's first two rounds, misses on 753 and 755, agree field
/// for field with their flags.
///
/// **777, open** (item 1109). 776's draw was the **Battery's**, not the
/// Infantry's: `Guy::move+0x166` is the queued attack's
/// `set_anim(CHAR_ATTACK1, 0, 1)`. On 773 the Battery re-attacks Bomber
/// `0/7` while its hull is still turning, and theirs keeps the unit's angle
/// (`Unit::fight`'s `5fe81f`: an `ANTI_AIR` shooter at an air-domain target),
/// where ours' pivot test failed and re-headed it. Built with it: the
/// gunpowder foot line's `×34/32` in `Unit::update_speed` (the Infantry's
/// `myspeed` 34 from 621) and `do_move`'s Modern Infantry `×5/4` (its first
/// step 42 on 765). 777: the Radar Air Defense acquires `0/7` and theirs
/// winds up (`recharging` 1..19, `Wall::inc_time`), drawing nothing, where
/// ours fires at once — ours 10 draws, theirs 6, four `buildings` first.
///
/// **779, open** (item 1112, `docs/COMBAT.md` §84). The Radar Air
/// Defense's round is its animation's: `Build::do_attack` neither counts
/// down nor fires for an `ANTI_AIR` building other than a Lookout or an
/// Observation Post, and `Wall::inc_time` winds `recharging` up to 19 and
/// swings it −1..−10, the `<UNIT>`'s release on frame 2 a round. The value
/// diff: block 778 prints `recharging 1`, `attack_ox 7`, `attack_whom 0`
/// on both sides, and ours spends no draw on 777 (six, the farms', as
/// theirs). 779: the Battery `1/9` releases `CHAR_ATTACK2`'s frame-4 round
/// on node 0 in ours; theirs holds it, its turret short of its aim
/// (`node_flags` 14, bit 0 clear) — ours 9 draws, theirs 6.
///
/// **794, open** (item 1117, `docs/COMBAT.md` §85). The release gate is
/// the event's: `execute_game_events` holds a pivot piece's release on
/// node `n` while `node_flags` lacks bit `n & 3`, whether or not the
/// piece's `get_position` vectors are measured, and the Battery's are
/// not. The value diff on block 780, both sides: `1/9` at `cur_anim 12`,
/// `cur_time 4`, `node_flags 14`, `des_node_flags 1`, and no round of
/// `1/9` in the air (ours had one). 782's node-1 round is released on
/// both sides; it leaves from the figure's square in ours. 794 is `1/7`'s
/// walk, parted since its `ATTACKTO` point on 765 (parked 1113): ours is
/// still walking at (21185, 17322) and spends `Guy::set_anim+0x97a <
/// Unit::move_step+0x823`, where theirs has stood at (20604, 16968) since
/// 777 — ours 12 draws, theirs 8.
///
/// **878, open** (item 1113, `docs/GROUPS.md` §34). 794's walk was two
/// Modern Infantry mechanisms. `Form::compute_dests` scatters a
/// modern-infantry **follower** off its captain by the destination, its
/// object number and its list index (`72d454`): block 765's points, both
/// sides, `1/7` (38568, 13368) and `1/8` (38712, 13176), where ours stood a
/// cell past each (off_y 360 against 312). And `Unit::do_move` **packs** a
/// walking one every 128 frames on its phase `(o · 0x11 + frame) & 0x7f ==
/// 0` (`5f82df`): block 778, both sides, `1/7` at (20604, 16968) with
/// `cur_anim 23`, `retry 22`, `attempts −3` — theirs's stand from 777,
/// which ours walked through into the Battery. run404's twenty packs agree.
/// 878: ours shoots `0/7` down (`Unit::close+0xcb6`,
/// `Ammo::init_crash+0x305`), theirs does not until 1019 — ours 7 draws,
/// theirs 5. Walked back: the Radar Air Defense's target on 837
/// (`attack_ox` 7 against 6, the draw site `+0x432` against `+0x463`),
/// `0/7`'s patrol leg on 820, its hit a frame late on 784 (parked 1125).
///
/// **1762, closed** (item 1131, `docs/COMBAT.md` §8.6, §12.3, §46.2): the
/// draw stream agrees to the window's end, and so does every frame's word.
/// Four listing reads, each walked back from a first parted field:
/// - `compare_target`'s armed-building ×5 is a **computer** attacker's
///   (`64f1a2`): ours gave it to the human `0/7`, whose strafe re-pointed
///   at the Radar on tick 818 (block 820, `path[0].to` (22272, 16512)
///   against (21120, 16512)). The word **fell to 842**.
/// - an object's own `z` is `find_tcoord_z` clamped at 0 (`00606598`):
///   ours doubled every hit on a plane over the river (the Radar's 64
///   against 32 on 802). **906**.
/// - a building's hit records its own `o` as `damage_o` (block 829, 2007).
/// - `Build::do_attack` re-finds an unordered building's target on every
///   call (`622a3f`), and a dead target is not cleared: block 837, both
///   sides, the Radar's `attack_ox 6`; block 1007, both sides,
///   `attack_ox 6` after `0/6`'s crash, and 7 on 1008. **1007, then 1762**.
///
/// **The delta**, this constant's: 878 → 1762.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_EIGHT: i64 = 1762;

/// `chapter_thirty_eight_s_word_frame_is_widened_whole`'s window: run404
/// whole, (605, 1763).
pub(crate) const WIDENING_CHAPTER_THIRTY_EIGHT: (i64, i64) = (605, 1763);

/// **Chapter thirty-nine's word** (item 1111, `docs/GOLDEN.md` §48,
/// run422): the spell issuer's untargeted crafts.
pub(crate) const GOLDEN_WORD_CHAPTER_THIRTY_NINE: i64 = 1100;

/// `chapter_thirty_nine_s_word_frame_is_widened_whole`'s window: run422
/// whole, (605, 1101).
pub(crate) const WIDENING_CHAPTER_THIRTY_NINE: (i64, i64) = (605, 1101);

/// **Chapter forty's word** (item 1167, `docs/GOLDEN.md` §49, run430):
/// the casts' other arms.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY: i64 = 1150;

/// Chapter forty-one's golden word (items 1182 and 1200,
/// `docs/GOLDEN.md` §50, run437): **1770, closed** — 839 → 1770 (item
/// 1200), sequence and values. 839 was ours 4 draws against 3: the
/// Biplane over a wood (`TData` `0x7138`), where `is_in_range@006486b0`'s
/// world-cell test answers no. Past it the strafe's re-point on 852
/// (`find_new_air_target`), the round's own target struck whoever owns it
/// (`1/2003`'s first wound, 858), `guy_radius` in the splash (`0/7` 21
/// sixteenths, not 11), an aircraft's `check_hit` passing its own side
/// (969), the Biplane's nose guns (970's flight, five frames not six),
/// the tail's dry-tank kill (1108), the trireme's turned nodes (1460)
/// and a strafer's round that never rolls (1529).
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_ONE: i64 = 1770;

/// Chapter forty-two's golden word (item 1209, `docs/GOLDEN.md` §51,
/// run460): a ring of who=1's Barracks, `Unit::resolve_block`'s arms —
/// **1160, closed** on the first take, sequence and values. It stood on
/// 819 once, a value word: the peace walk's move `dest_x`/`dest_y`
/// (42234, 20790) against (42720, 20064), tolerance 96 against 0 —
/// `TAKE` wrote the new top before its line was verified (`do_move:694`).
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_TWO: i64 = 1160;

/// `chapter_forty_two_s_word_frame_is_widened_whole`'s window: run460
/// whole, 605 to its end.
pub(crate) const WIDENING_CHAPTER_FORTY_TWO: (i64, i64) = (605, 1161);

/// Chapter forty-three's golden word (item 1223, `docs/GOLDEN.md` §52,
/// run466): the landing's arms no walk held — **2200, closed**, sequence
/// and values.
///
/// **The delta: 1356 → 1552, item 1235** — the squad boards whole
/// (`Unit::go_inside@0061a2e0`'s `o_down` walk, `docs/TRANSPORT.md` §17).
/// The value diff on block 1357: `0/8` and `0/9` `inside` 10 on both
/// sides (ours had −1), and `0/9`'s `orders.len` 0 on both (ours had 1,
/// its `orders_x` 11928 against the original's 7870).
///
/// **1552 → 1901, item 1248: a dead gatherer leaves its chain.** 1552 was
/// ours 31 draws against 30, parting at index 27: ours' who=1 Citizen
/// `1/2` rerolled its chop at `Unit::do_non_flat_gather+0xcc3` where the
/// original set −1 and walked home on 1553. The state first parted on
/// block 1488: `1/2001`'s `gather_down` ours 6 (the Citizen `1/6`, dead
/// on 1487) against 2 — `Unit::close` closes a dead unit's orders, and
/// the gather arm's `remove_gatherer` takes it off the chain — and
/// `Build::all_gathering` prunes before it walks. On 1488 `gather_down`
/// is 2 on both sides, and on 1553 `1/2`'s `order:gather.wait` −1 on
/// both.
///
/// **1901 → 2200, closed, the same item: the DLL's refusal 3.** 1901 was
/// ours 4 draws against 3, parting at index 0 with the barge `0/10`'s
/// `Guy::set_anim+0x97a < Guy::move+0x19f`: ours moved `0/10` ashore
/// on `1900 @move 0 15360 31200 10 11`, and the original's trace refuses
/// the whole line for the `0/11` it never made. The value diff on block
/// 1902: `0/7`..`0/9` `inside` 10 on both sides (ours had −1, put
/// ashore), and `0/10` at (14572, 31200) on both to the capture's end.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_THREE: i64 = 2200;

/// **Chapter forty-four** (item 1254, `docs/GOLDEN.md` §53): run484, the
/// idle search's head on a computer's fleet. The computer's Bomb Vessel
/// `1/6` takes the human's Barracks `0/2007` across the regions and out
/// of its range on 610, its first idle think, and both sides agree on
/// the attack, the 19-frame closing walk and the first strike from 630;
/// the human's Bomb Vessel `0/6` refuses the computer's `1/2007` on both
/// sides to the capture's end.
///
/// ~~**The word was 670**~~ (item 1254): ours 9 draws against 10 at
/// index 3, where the original spends `Object::take_damage+0xe1`, the
/// first round landing on `0/2007`.
///
/// **Item 1257: the chapter closes at 1450**, the capture's end, word,
/// sequence and values. The round flew 40 frames here against 39 because
/// it left from the ship's own square: `1/6`'s release goes through
/// `get_position`'s pivot branch (`docs/COMBAT.md` §55) with the Bomb
/// Vessel's piece 296, which `sim::data::pivot` had no rows for, and at
/// `fast_angle_to_degrees` of its facing, 353, not `angle_to_degrees`'
/// 354. The value diff on block 633, the round's first: `sx, sy, sz`
/// ours `(21288, 14712, 0)` against `(21301, 14867, 134)`, `total_time`
/// 40 against 39, `angle` −2123169792 against −2120286208, `ex` 21154
/// against 21155; all agree now. The turret on block 631, ours 94568448
/// against 96862208, was the same piece's missing pivot node.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_FOUR: i64 = 1450;

/// **Chapter forty-five's golden word** (`docs/GOLDEN.md` §54, item
/// 1268, run492): **closed at 1650**, the capture's end — word, sequence
/// and values — `get_cost`'s library-line tail on the golden start. The
/// value diff: who=0's food 770 → 668 on block 802 (The Art of War, 120
/// less Despotism's 15 %), → 578 on 804 (City State, 120 less Dye's
/// 25 %), and 579 → 519 with timber 753 → 693 on 806 (Barter whole), on
/// both sides. The two Nubian arms the staging met (`Sim::unit_hits`,
/// `economy::calc_rare`'s `nubian`) were built in the same item: the
/// Merchant `0/6`'s `myhits` ours 90 against 135 from 603, and who=0's
/// `resources[3:knowledge]` 160 against 240 from 769, both agree.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_FIVE: i64 = 1650;

/// **Chapter forty-six's golden word** (`docs/GOLDEN.md` §55, items
/// 1278 and 1291, run496): **closed at 2200**, the capture's end — word,
/// sequence and values; it opened at 1902, the squad's landing, where
/// ours drew 3 against 2 (ours `0/8`'s `Guy::set_anim+0x97a <
/// Guy::move+0x19f`, the original's `Farms::inc_time+0x1ae`). The value
/// diff on block 1902, both sides now: `0/7`, `0/8` and `0/9` hold one
/// `GroupMoveOrder` each (group 1901300, `form_id` 0, 1, 2); `0/7` at
/// (14712, 31224), `0/8` at (14712, 31368), `0/9` at (14904, 31224) —
/// ours had (14856, 31224) — and `0/8`'s and `0/9`'s heading 1084948480,
/// `0/7`'s own on 1901, where ours had the boat's 1073741824. Item 1291:
/// a captain's `come_out` takes its squad ashore, each member on the
/// captain's ring, so `eject_contents` gives the squad arm once.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_SIX: i64 = 2200;

/// **Chapter forty-seven's golden word** (`docs/GOLDEN.md` §56, item
/// 1310, run514): **open at 712**, word and sequence; the chapter opens
/// with a parting there, ours 35 draws against 31, at index 25: ours
/// spends four in the buildings phase — the Keep site `0/2008`'s round,
/// fired unfinished and landing on who=1's `1/6` — where the original's
/// next draw is `Farms::inc_time+0x1ae` (seed `0x8fad03fd`). The value
/// diff on block 713: `1/6`'s `hits:damage` ours 8 against 0,
/// `damage_frame` 712 against 0, `hits_left` 112 against 120.
///
/// **712 → 838** (item 1323): a site does not shoot — `Build::process`
/// returns before `do_attack` unless `WallData::is_active` (`flags & 4`),
/// `docs/COMBAT.md` §8.6. Now ours 6 draws against 7 at index 1: the
/// original spends `Guy::set_anim+0x97a < Unit::do_idle+0x7d` where ours'
/// next is `Guy::set_anim+0x97a < Guy::inc_time+0x271` (seed
/// `0x3de49d86`). The value diff, walked back to block 838: the Citizen
/// `0/9`'s `orders.len` ours 1 against 0, `orders_x/orders_y` (3864,
/// 36888) against (3840, 36864).
///
/// **838 → 904** (item 1330): the builders' walk. `Unit::init` bears a
/// Citizen in form 9, so the three walk plain moves to the Mob's rings
/// (`form.rs`'s `MobRing`, from the listing), laid out unmirrored because
/// `do_build`'s turn toggles the leader's group mirror through
/// `Unit::set_angle` (`docs/GROUPS.md` §6.3, §6.4, §24.3). Now ours 35
/// draws against 32 at index 25 (seed `0x041e0e77`): ours spends `1/6`'s
/// `Guy::set_anim+0xf2f < Guy::inc_time+0x271`, where the original's next
/// is the bird's `Guy::set_anim+0x104b`. The value diff on block 905:
/// `1/6`'s `order:kind` ours 10 against 2, `orders.len` 2 against 1,
/// `orders_x/orders_y` (7368, 33816) against (38664, 13320), `near`
/// (2008, 0) against (−1, −1); the site `0/2008` is ours alone from 902
/// (the original's died on 901).
///
/// **904 → 1400, closed** (item 1350): the capture's end — word, sequence
/// and values. The site died late because its blows were light: walked
/// back to block 706, its first blow, `0/2008`'s `damage`/`damage_frac`
/// ours 3/10 against 4/5 and `job_counter` 9900 against 9850. A
/// building's `armor()` is `WallData::armor@0063fa60`, which halves it
/// while the building is not `is_active` (`63fb31`–`63fb41`): the Keep
/// site's 4 is 2, a Hoplite deals 13 where ours dealt 11. And a site loses
/// `lost × 50` of progress, `lost` with the sixteenths' carry
/// (`Object::take_damage@00652020`, `65230b`, `65239b`): on 738 the
/// original took 250 and ours 200. Both built (`Sim::armor_of`,
/// `Sim::damage_building`); the site dies on 901 on both sides.
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_SEVEN: i64 = 1400;

/// **Chapter forty-eight's golden word** (item 1358, `docs/GOLDEN.md`
/// §57, run551): ~~**1450**~~, ours 13 draws against 11, walked back to
/// block 935, the Elite Pikemen's first blow on the Tower site `1/2006`:
/// `damage`/`damage_frac` ours 71/10 against 72/5, 122 sixteenths against
/// 133.
///
/// **Item 1375: 1481.** The site stands on who=0's claim, and
/// `get_damage` step 18 asks `WallData::in_unfriendly_territory@0063eca0`
/// (the target's vslot `+0x184`), which zeroes its armour; this crate
/// never set the flag and dealt at the site's halved armour 2. With it the
/// blow is 133 on both sides, the site finishes on 1447 on both, and the
/// word walks to **1481**, ours 4 draws against 8, parting at index 1:
/// the original spends the Tower's second shot (`64cc85`, `64ccb6`,
/// `Ammo::init+0xcd9`, `+0xd0b`) where ours spends `Guy::set_anim+0x104b`.
/// The value diff, walked back: block 1451, the Tower's first shot on the
/// Scout `0/7`, `ammo[0].total_time` ours 7 against 16 and `v1z` ours
/// 2.849108 against 69.087502, its ends agreeing. No mechanism is named.
///
/// **Item 1380: 1750, closed.** `BuildData::get_shot@0062dd90` is 0 for a
/// Tower in the first three ages (the owner's `ages` ≤ 2), and
/// `Ammo::init@0067bbf0`'s building arm then flies the arrow at
/// `unit_move_speed × 0x5a` — 16 frames over 1,463 units where the type's
/// `PROJ_SPEED` 200 made ours 7. The word walked to 1503 on that alone;
/// the Scout's lead (`0067cf1a`, shared by a unit shooter and a building)
/// was the second, the Tower's second shot landing 374 and 572 units
/// short of the original's on 1482. With both the walk reaches the end of
/// the trace.
///
/// **The delta**, this constant's: +269, 1481 → 1750 (the trace's end).
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_EIGHT: i64 = 1750;

/// Chapter forty-nine's golden word (item 1393, run576, `docs/GOLDEN.md` §58).
///
/// **Closed at the trace's end by item 1403.** The word stood at 934 on a
/// Scout's order stack: `Unit::target_opportunity@005fffc0`'s group arm
/// (`param_3 == 0`, `group >= 0`, type not combat-role, `GroupData::member`)
/// hands a hit on a group member to `Group::target_opportunity` and
/// returns, so a Scout walked by `@move` takes its fourth wound on 912
/// with no `FLEE_TO` where this crate fled it out of the Tower's range.
///
/// **The delta**, this constant's: +566, 934 → 1500 (the trace's end).
pub(crate) const GOLDEN_WORD_CHAPTER_FORTY_NINE: i64 = 1500;

/// `chapter_forty_nine_s_word_frame_is_widened_whole`'s window: run576 whole.
pub(crate) const WIDENING_CHAPTER_FORTY_NINE: (i64, i64) = (605, 1501);

/// **Chapter fifty** (item 1404, `docs/GOLDEN.md` §59, run577): two
/// Stockades at the first age and a Scout led through their range by a
/// group attack-move, a Hoplite squad behind it.
///
/// **Closed at the trace's end by item 1419.** The word stood at 819 (686
/// before item 1415): the Hoplite captain `0/7` took an `ATTACK` on the
/// Stockade `1/2006` on 700 under `Group::target_opportunity`, because
/// `Object::valid_target` asks the target's `is_seen`, and a building's is
/// `visible & (1 << who)` first. `Build::do_attack@006228f0` (`622b5b`..
/// `622bd0`) writes it after each round it fires (`1/2006` prints
/// `visible 1` from 687); this crate never set it, so the Stockade, 26 tiles
/// from the Hoplite and never in the human's sight, was no target.
///
/// **The delta**, this constant's: +281, 819 → 1100 (the trace's end).
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY: i64 = 1100;

/// `chapter_fifty_s_word_frame_is_widened_whole`'s window: run577 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY: (i64, i64) = (605, 1101);

/// **Chapter fifty-one** (item 1423, `docs/GOLDEN.md` §61, run582): chapter
/// fifty's script with the attack-move on 639, so that the Stockade's
/// kill-shot call lands on its phase 1 and the next, on 778, is phase 0 with
/// the latch up and no shot: `Build::do_attack`'s `visible` clear gate.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_ONE: i64 = 1100;

/// `chapter_fifty_one_s_word_frame_is_widened_whole`'s window: run582 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_ONE: (i64, i64) = (605, 1101);

/// **Chapter fifty-three** (item 1707, `docs/GOLDEN.md` §63, run771): the
/// member `find_melee_target` arm of `Group::target_opportunity` and the
/// cavalry archer's M5 and M6. The walk's word was 962 (item 1707): the
/// original's idle Dragoon `0/31` takes an `ATTACK` on the enemy Scout `1/6`,
/// which `poor_target`'s distance floor (a ranged type's own reach, not the
/// tile) let through — item 1711 moved it to 1004, and item 1740 (a
/// fire-on-the-move round released at the cavalry pair, the Dragoon's own
/// bay) to 1022: the original's `Unit::fight+0x9b0` roll, one draw ours lacks.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_THREE: i64 = 1120;

/// `chapter_fifty_three_s_word_frame_is_widened_whole`'s window: run771 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_THREE: (i64, i64) = (605, 1121);

/// **Chapter fifty-five** (item 1798, `docs/GOLDEN.md` §67, run783): a
/// captain Dragoon past a Citizen (parked 1777's M6) and a second Dragoon's
/// stationary rounds at a Stockade (the anim-12 `RELEASES` row).
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_FIVE: i64 = 1010;

/// `chapter_fifty_five_s_word_frame_is_widened_whole`'s window: run783 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_FIVE: (i64, i64) = (605, 1011);

/// **Chapter fifty-six** (item 1829, `docs/GOLDEN.md` §68, run786): chapter
/// fifty-five's staging and a Hoplite squad on 763 — M6's re-search finds a
/// different, in-reach unit.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_SIX: i64 = 1010;

/// `chapter_fifty_six_s_word_frame_is_widened_whole`'s window: run786 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_SIX: (i64, i64) = (605, 1011);

/// **Chapter fifty-seven** (item 1863, `docs/GOLDEN.md` §69, run791):
/// chapter fifty-six's script with `DEATHS=1` at the end detail.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_SEVEN: i64 = 1010;

/// `chapter_fifty_seven_s_word_frame_is_widened_whole`'s window: run791 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_SEVEN: (i64, i64) = (605, 1011);

/// **Chapter fifty-nine** (item 1960, `docs/GOLDEN.md` §71, run801): a Hoplite
/// squad guarding between two Stockades, 605 to 760.
pub(crate) const GOLDEN_WORD_CHAPTER_FIFTY_NINE: i64 = 760;

/// `chapter_fifty_nine_s_word_frame_is_widened_whole`'s window: run801 whole.
pub(crate) const WIDENING_CHAPTER_FIFTY_NINE: (i64, i64) = (605, 761);

/// **Chapter sixty-one** (item 2032, `docs/GOLDEN.md` §74, run814): two
/// guarding Hoplite squads, a follower's refused chase on a Stockade and a
/// follower's refused target, 605 to 1000. Item 2032's word was **780**, 6
/// draws against 5: ours `Guy::set_anim+0x97a < Unit::move_step+0x823` for
/// scene two's captain `0/10`, whose attack on who=1's Citizen `1/6` the
/// original drops on 779 (`near` −1, its Guard alone) and this crate kept.
/// Item 2099 (`docs/GOLDEN.md` §76) built `fight`'s `poor_target` arm, the
/// re-search a latched chase of a futile target still runs: 780 → **1000**,
/// the trace's end, closed.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_ONE: i64 = 1000;

/// `chapter_sixty_one_s_word_frame_is_widened_whole`'s window: run814 whole
/// (item 2099; item 2032's ended at the word, 781).
pub(crate) const WIDENING_CHAPTER_SIXTY_ONE: (i64, i64) = (605, 1001);

/// **Chapter sixty-two** (item 2066, `docs/GOLDEN.md` §75, run818): two
/// guarding Hoplite squads, who=1's squads walked past them and a third added
/// inside the leash, 605 to 1000. **Closed at 1000** (item 2117, 900 →
/// 1000, `docs/GOLDEN.md` §77): on 900 the third squad's men `1/13` and
/// `1/14` spent `Guy::set_anim+0x97a < Unit::do_idle+0x7d` here, 13 draws
/// against 11, where the original's join army 0 through the pool record on
/// its index — who=1's group 64, the Scout's since 847 — and take the walk
/// to the Scout, an `ATTACK_TO` (this crate seated them in a new group 65).
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_TWO: i64 = 1000;

/// `chapter_sixty_two_s_word_frame_is_widened_whole`'s window: run818 whole
/// (item 2117; item 2066's ended at the word, 901).
pub(crate) const WIDENING_CHAPTER_SIXTY_TWO: (i64, i64) = (605, 1001);

/// **Chapter sixty-three** (item 2131, `docs/GOLDEN.md` §78, run827): two
/// Hoplite squads follow a Chariot and are shift-moved, `QUEUE_LAST`, 605
/// to 760 — `GroupData::get_loc_to` reading `get_final_loc`'s `Follow` arm.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_THREE: i64 = 760;

/// `chapter_sixty_three_s_word_frame_is_widened_whole`'s window: run827
/// whole.
pub(crate) const WIDENING_CHAPTER_SIXTY_THREE: (i64, i64) = (605, 761);

/// **Chapter sixty-four** (item 2165, `docs/GOLDEN.md` §79, run835): two
/// human Barks, a computer's, a Trireme and a fishing boat, and a player's
/// stance button twice. **Closed at 820, the trace's end** (item 2205,
/// `docs/GOLDEN.md` §80): 637 → 820, 6 draws against 10 on 637 — the
/// Barks' sea arm of `compare_target` and the chase's retarget predicate.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_FOUR: i64 = 820;

/// `chapter_sixty_four_s_word_frame_is_widened_whole`'s window.
pub(crate) const WIDENING_CHAPTER_SIXTY_FOUR: (i64, i64) = (605, 821);

/// **Chapter sixty-five** (item 2235, `docs/GOLDEN.md` §81, run843): a
/// computer's second city, its Tower struck by Hoplites past the `/10`
/// ceiling and its centre by a Catapult — `Object::do_damage`'s city alarm,
/// the non-capital heavy arm and the siege arm. **Closed at 1100, the
/// trace's end** (item 2265, `docs/GOLDEN.md` §82): 777 → 1100, 8 draws
/// against 6 on 777 — the Catapult `0/9`'s idle search ran at 0xc00 here
/// as there once a packer reads `COMBAT_STAND_GROUND`
/// (`get_combat_stance@00610a30`), and the Small City at 2781 is outside it.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_FIVE: i64 = 1100;

/// `chapter_sixty_five_s_word_frame_is_widened_whole`'s window: run843
/// whole.
pub(crate) const WIDENING_CHAPTER_SIXTY_FIVE: (i64, i64) = (605, 1101);

/// **Chapter sixty-seven** (item 2331, `docs/GOLDEN.md` §84, run845): a
/// Stable and a Barracks for who=0 at the Classical Age, a Light Horse
/// each side of Monarchy and Hoplites behind them — `train_time`'s and
/// `get_cost`'s Monarchy arms on a Stable unit, and the trainer by
/// equality.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_SEVEN: i64 = 1330;

/// `chapter_sixty_seven_s_word_frame_is_widened_whole`'s window: run845
/// whole.
pub(crate) const WIDENING_CHAPTER_SIXTY_SEVEN: (i64, i64) = (600, 1331);

/// **Chapter sixty-eight** (item 2357, `docs/GOLDEN.md` §85, run852): a
/// Stable and a Siege Factory for who=0 standing two Military levels past
/// their units, a Light Horse under Monarchy and a Catapult each side of
/// Socialism — `get_cost`'s military discount, Monarchy and Socialism arms
/// in the listing's order, and `train_time`'s Socialism arm on a Siege
/// Factory.
pub(crate) const GOLDEN_WORD_CHAPTER_SIXTY_EIGHT: i64 = 1360;

/// `chapter_sixty_eight_s_word_frame_is_widened_whole`'s window: run852
/// whole.
pub(crate) const WIDENING_CHAPTER_SIXTY_EIGHT: (i64, i64) = (600, 1361);

/// **Chapter seventy-one** (item 2436, `docs/GOLDEN.md` §88, run858): a
/// Senate for who=0 with the Generals' and Supply upgrades held, and
/// Despotism researched there: The Despot's birth at 659 hits.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_ONE: i64 = 1120;

/// `chapter_seventy_one_s_word_frame_is_widened_whole`'s window: run858
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_ONE: (i64, i64) = (600, 1121);

/// **Chapter seventy-two** (item 2448, `docs/GOLDEN.md` §89, run859): the
/// Senate's second government, Monarchy, converting The Despot.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_TWO: i64 = 1770;

/// `chapter_seventy_two_s_word_frame_is_widened_whole`'s window: run859
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_TWO: (i64, i64) = (600, 1771);

/// **Chapter seventy-three** (item 2474, `docs/GOLDEN.md` §90, run860): a
/// Supercollider finished by `finish` on a human, held by its city.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_THREE: i64 = 760;

/// `chapter_seventy_three_s_word_frame_is_widened_whole`'s window: run860
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_THREE: (i64, i64) = (600, 761);

/// **Chapter seventy-four** (item 2500, `docs/GOLDEN.md` §91, run864): the
/// console's `finish` on a human's Library queue.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_FOUR: i64 = 760;

/// `chapter_seventy_four_s_word_frame_is_widened_whole`'s window: run864
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_FOUR: (i64, i64) = (600, 761);

/// **Chapter seventy-five** (item 2519, `docs/GOLDEN.md` §92, run868): the
/// console's `finish` behind a population-capped unit head — the held-head arm.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_FIVE: i64 = 960;

/// `chapter_seventy_five_s_word_frame_is_widened_whole`'s window: run868
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_FIVE: (i64, i64) = (600, 961);

/// **Chapter seventy-six** (item 2572, `docs/GOLDEN.md` §95, run871): the
/// President's train arm on a human.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_SIX: i64 = 2100;

/// `chapter_seventy_six_s_word_frame_is_widened_whole`'s window: run871
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_SIX: (i64, i64) = (600, 2101);

/// **Chapter seventy-seven** (item 2598, `docs/GOLDEN.md` §96, run872): the
/// Porcelain Tower's ship arm on a human.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_SEVEN: i64 = 1400;

/// `chapter_seventy_seven_s_word_frame_is_widened_whole`'s window: run872
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_SEVEN: (i64, i64) = (600, 1401);

/// **Chapter seventy-eight** (item 2627, `docs/GOLDEN.md` §97, run874): a
/// Helicopter's attack distance on a human.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_EIGHT: i64 = 1100;

/// `chapter_seventy_eight_s_word_frame_is_widened_whole`'s window: run874
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_EIGHT: (i64, i64) = (600, 1101);

/// **Chapter seventy-nine** (item 2649, `docs/GOLDEN.md` §98, run875): a
/// Biplane's attack distance on a human.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTY_NINE: i64 = 1500;

/// `chapter_seventy_nine_s_word_frame_is_widened_whole`'s window: run875
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTY_NINE: (i64, i64) = (600, 1501);

/// **Chapter eighty** (item 2755, `docs/GOLDEN.md` §102, run877): the stealth
/// arm of `UnitData::is_seen` under a computer's `calc_danger`. **A state
/// word, pinned where the state first parts**: `1198 world:danger`, who 1's
/// half-cell (25, 7), ours 60, theirs 120 — the 1000 pass's plane, which no
/// block dumps, so 1198 is the first block that shows it. **Closed by item
/// 2785** (`docs/GOLDEN.md` §103): the cause was `unit_masks & 0x1000`, the
/// blown bit `0/7`'s fight on 612 set; the word is the capture's end, 1204,
/// the draws' own. The dump's last block is 1203.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY: i64 = 1204;

/// `chapter_eighty_s_window_is_widened_whole`'s window: run877 whole, blocks
/// 1198 to 1203 (1204 is the one the dump does not carry), so `w1198 of
/// 1204`. **The window opens at 1197, a frame the dump has no block for**:
/// the word is the first block, and `the_widening_behind_each_pinned_word_
/// exists` wants it strictly inside; the test walks `(1198, 1205)`.
pub(crate) const WIDENING_CHAPTER_EIGHTY: (i64, i64) = (1197, 1205);

/// **Chapter eighty-five** (item 2832, `docs/GOLDEN.md` §108, run880): a
/// cloaked Spy's Bribe, cast on a Hoplite squad in a who=1 Scout's sight,
/// and on a second out of it. The cast completes on 1212 (`CASTORDER` gone,
/// the squad `1/6`..`1/8` closed, `0/8`..`0/10` born with the same `idle`
/// as the original). **The word is the capture's end, 1219**: the first
/// take parted on 1213 (the swapped figures' `dest_angle`, [`crate::bribe`]),
/// and the take was cut at 1219 by the lane's hour (the dump's last block is
/// 1218).
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY_FIVE: i64 = 1219;

/// `chapter_eighty_five_s_window_is_widened_whole`'s window: run880, blocks
/// 1100 to 1218.
pub(crate) const WIDENING_CHAPTER_EIGHTY_FIVE: (i64, i64) = (1099, 1220);

/// **Chapter eighty-six** (item 2876, `docs/GOLDEN.md` §109, run884): the
/// cloaked Spy's Bribe on a Hoplite that stays, no Scout and no blown Spy.
/// The cast completes on 1212 and the swap agrees; **the word is the
/// capture's end, 1300**.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY_SIX: i64 = 1300;

/// `chapter_eighty_six_s_window_is_widened_whole`'s window: run884, blocks
/// 1100 to 1300.
pub(crate) const WIDENING_CHAPTER_EIGHTY_SIX: (i64, i64) = (1099, 1301);

/// **Chapter eighty-seven** (item 2895, `docs/GOLDEN.md` §111, run885): a
/// Bribe cast on a Hoplite 22 tiles off, outside the Spy's owner's sight;
/// the review's `is_seen` gate holds the whole chase. **The word is the
/// capture's end, 1500**.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY_SEVEN: i64 = 1500;

/// `chapter_eighty_seven_s_window_is_widened_whole`'s window: run885, blocks
/// 1100 to 1499.
pub(crate) const WIDENING_CHAPTER_EIGHTY_SEVEN: (i64, i64) = (1099, 1501);

/// **Chapter eighty-eight** (item 2915, `docs/GOLDEN.md` §112, run889): two
/// Spies cast Bribe on one Hoplite; the first converts it and the second's
/// review finds the target invalid. **The word is the capture's end, 1500**.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY_EIGHT: i64 = 1500;

/// `chapter_eighty_eight_s_window_is_widened_whole`'s window: run889, blocks
/// 1100 to 1499.
pub(crate) const WIDENING_CHAPTER_EIGHTY_EIGHT: (i64, i64) = (1099, 1501);

/// **Chapter eighty-nine** (item 2930, `docs/GOLDEN.md` §113, run890): a Bribe
/// whose target is outside the caster's owner's sight on arrival at range.
/// **The word is the capture's end, 1500**.
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHTY_NINE: i64 = 1500;

/// `chapter_eighty_nine_s_window_is_widened_whole`'s window: run890, blocks
/// 1100 to 1499.
pub(crate) const WIDENING_CHAPTER_EIGHTY_NINE: (i64, i64) = (1099, 1501);

/// **Chapter ninety** (item 2949, `docs/GOLDEN.md` §114, run892): an Informer
/// cast killed on a target lost mid-approach, one unseen at range arrival and
/// one stealth-hidden. **The word is the capture's end, 1200**.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY: i64 = 1200;

/// `chapter_ninety_s_window_is_widened_whole`'s window: run892, blocks
/// 605 to 1199.
pub(crate) const WIDENING_CHAPTER_NINETY: (i64, i64) = (604, 1201);

/// **Chapter ninety-one** (item 2971, `docs/GOLDEN.md` §115, run894): the
/// Sniper's and Counterintelligence's target arms. **The word is the
/// capture's end, 1200**.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_ONE: i64 = 1200;

/// `chapter_ninety_one_s_window_is_widened_whole`'s window: run894, blocks
/// 605 to 1199.
pub(crate) const WIDENING_CHAPTER_NINETY_ONE: (i64, i64) = (604, 1201);

/// **Chapter ninety-two** (item 2994, `docs/GOLDEN.md` §116, run911):
/// Sabotage's building arm and its refused unit arm. **The word is the
/// capture's end, 1200**.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_TWO: i64 = 1200;

/// `chapter_ninety_two_s_window_is_widened_whole`'s window: run911, blocks
/// 605 to 1199.
pub(crate) const WIDENING_CHAPTER_NINETY_TWO: (i64, i64) = (604, 1201);

/// **Chapter ninety-three** (item 3018, `docs/GOLDEN.md` §117, run913):
/// Sabotage on a vehicle, the boom. **The word is the capture's end, 1200**.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_THREE: i64 = 1200;

/// `chapter_ninety_three_s_window_is_widened_whole`'s window: run913, blocks
/// 605 to 1199.
pub(crate) const WIDENING_CHAPTER_NINETY_THREE: (i64, i64) = (604, 1201);

/// **Chapter ninety-four** (item 3067, `docs/GOLDEN.md` §118, run914):
/// Sabotage on an armed vehicle. **The word is the capture's end, 1200**
/// (item 3123, from 1117, itself from 1178 under item 3099: the push onto
/// an army's emptied pool slot writes the army's own list, so army 0
/// commands the Scout on 1021 and the 1118 metal bucket agrees; the
/// widening keeps only the eleven standing `form` rows).
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_FOUR: i64 = 1200;

/// `chapter_ninety_four_s_window_is_widened_whole`'s window: run914, blocks
/// 605 to 1199.
pub(crate) const WIDENING_CHAPTER_NINETY_FOUR: (i64, i64) = (604, 1201);

/// **Chapter ninety-five** (item 3126, `docs/GOLDEN.md` §121, run920;
/// **closed at the capture's end, 1174 → 1200, by item 3175**: a combat death of a
/// `blocks_while_dead` type (the Tank `1/7`, died 1144) leaves its occupancy disc
/// standing, so `0/12`'s 48-grid search on 1174 is refused the cell south of it and
/// exhausts, `docs/GOLDEN.md` §125):
/// Sabotage on a firing Tank. **The word is 1174, open** (item 3162 moved it
/// 1118 → 1174: a flank reads the target's heading, and the Tank's pivot node,
/// piece 194, is carried from the `ch95pkt` packet (run 924), so `1/7` releases no round on
/// 1118 as the original; ours spends `0/12`'s `Unit::move_step+0x823` stop
/// draw on 1174 where theirs spends none; the first parted field is now
/// `1/6`'s `death:extra` on 946, then `0/12`'s path on 1175); 1118 under item
/// 3152, 634 under item 3142 (3152 moved it 634 → 1118 with `Unit::target_opportunity`'s
/// attack-action arm, `docs/GOLDEN.md` §123: `1/7` yields its held attack on
/// the Commando `0/7` to the Commando `0/6` that struck its squad-mate; the
/// first parted field is now `1/7`'s `hits:damage` on 766, and the draws
/// part on 1118 at `0/15`'s damage). Earlier: the word was 634 (draws part there;
/// 629 under item 3126): the first parted field was the who=1 Tank `1/7`'s
/// `order:target` on 624 — ours the decoy Hoplite `0/16`, theirs the Commando
/// `0/7` — and item 3142 closed it: `compare_target` weighs a spellcaster by
/// its action (×20, +10,000,000 casting at the searcher). The first parted
/// field is now `1/7`'s `order:target` on 635, ours `0/7`, theirs `0/6`.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_FIVE: i64 = 1200;

/// `chapter_ninety_five_s_window_is_widened_whole`'s window: run920.
pub(crate) const WIDENING_CHAPTER_NINETY_FIVE: (i64, i64) = (604, 1201);

/// **Chapter ninety-six** (item 3191, `docs/GOLDEN.md` §126, run927): chapter
/// ninety-five's staging run to 1500, two hoplites added at 1000. **The word is
/// 1500, the capture's end, on the first run**: no draw parts. The widening's
/// four non-`form` rows are the death object's cull (parked 3189).
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_SIX: i64 = 1500;

/// `chapter_ninety_six_s_window_is_widened_whole`'s window: run927.
pub(crate) const WIDENING_CHAPTER_NINETY_SIX: (i64, i64) = (604, 1501);

/// **Chapter ninety-seven** (item 3209, `docs/GOLDEN.md` §128, run929):
/// chapter sixty-four's sea run to 1500, no stance command. A ship's death
/// object. **The word is 1500, the capture's end, on the first counted run**:
/// no draw parts, and both Barks' death records (800, lasting 69 blocks; 918,
/// 79) end where this crate's cull ends them. The widening keeps the eleven
/// `form` rows alone.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_SEVEN: i64 = 1500;

/// `chapter_ninety_seven_s_window_is_widened_whole`'s window: run929.
pub(crate) const WIDENING_CHAPTER_NINETY_SEVEN: (i64, i64) = (604, 1501);

/// **Chapter ninety-eight** (item 3223, `docs/GOLDEN.md` §129, run931):
/// chapter ninety-six's staging with two squad captains ordered across the
/// first dead Tank's released disc at 1002.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_EIGHT: i64 = 1500;

/// `chapter_ninety_eight_s_window_is_widened_whole`'s window: run931.
pub(crate) const WIDENING_CHAPTER_NINETY_EIGHT: (i64, i64) = (604, 1501);

/// **Chapter ninety-nine** (item 3228, `docs/GOLDEN.md` §130, run933):
/// a Tank blown up by Sabotage (`dtype` 3) with two late captains ordered
/// across its cell.
pub(crate) const GOLDEN_WORD_CHAPTER_NINETY_NINE: i64 = 1500;

/// `chapter_ninety_nine_s_window_is_widened_whole`'s window: run933.
pub(crate) const WIDENING_CHAPTER_NINETY_NINE: (i64, i64) = (604, 1501);

/// **Chapter one hundred** (item 3236, `docs/GOLDEN.md` §132, run936):
/// a Tank bled to death by attrition (`dtype` 0) with two late captains ordered
/// across its cell.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED: i64 = 2600;

/// `chapter_one_hundred_s_window_is_widened_whole`'s window: run936.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED: (i64, i64) = (604, 2601);

/// **Chapter one hundred and one** (item 3253, `docs/GOLDEN.md` §136, run942):
/// two idle hoplite squads beside a Tank wreck (Sabotage's `dtype` 3).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_ONE: i64 = 1500;

/// `chapter_one_hundred_and_one_s_window_is_widened_whole`'s window: run942.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_ONE: (i64, i64) = (604, 1501);

/// **Chapter one hundred and two** (item 3263, `docs/GOLDEN.md` §137, run944):
/// two aggressive hoplite squads beside a Tank wreck.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWO: i64 = 1500;

/// `chapter_one_hundred_and_two_s_window_is_widened_whole`'s window: run944.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWO: (i64, i64) = (604, 1501);

/// **Chapter one hundred and three** (item 3267, `docs/GOLDEN.md` §138, run945):
/// a who=1 bowman strikes a squad beside a Tank wreck.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THREE: i64 = 1500;

/// `chapter_one_hundred_and_three_s_window_is_widened_whole`'s window: run945.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THREE: (i64, i64) = (604, 1501);

/// **Chapter one hundred and four** (item 3285, `docs/GOLDEN.md` §141, run949):
/// a who=1 Tower strikes a squad beside a Tank wreck.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FOUR: i64 = 1500;

/// `chapter_one_hundred_and_four_s_window_is_widened_whole`'s window: run949.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_FOUR: (i64, i64) = (604, 1501);

/// **Chapter one hundred and five** (item 3292, `docs/GOLDEN.md` §142, run950):
/// a who=1 Tower strikes a squad walking toward it.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FIVE: i64 = 1500;

/// `chapter_one_hundred_and_five_s_window_is_widened_whole`'s window: run950.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_FIVE: (i64, i64) = (604, 1501);

/// **Chapter one hundred and six** (item 3294, `docs/GOLDEN.md` §143, run951):
/// a who=1 Fort strikes a stationary squad beside a Tank wreck.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SIX: i64 = 1500;

/// `chapter_one_hundred_and_six_s_window_is_widened_whole`'s window: run951.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_SIX: (i64, i64) = (604, 1501);

/// **Chapter one hundred and seven** (item 3901, `docs/GOLDEN.md` §157,
/// run1504): a who=1 Fort dies inside its owner's territory; the trace's
/// end, closed on the first take.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SEVEN: i64 = 760;

/// `chapter_one_hundred_and_seven_s_window_is_widened_whole`'s window:
/// run1504.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_SEVEN: (i64, i64) = (604, 761);

/// **Chapter seventeen's air group actions** (item 3911, `docs/GOLDEN.md`
/// §158, run1505's `cover=0` twin `ch17air`): `@patrol` on the Fighter in
/// flight (680), a right-click of a Bomber on `1/2006` (792) and
/// `OPTION_RETURN` on the other (852).
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTEEN_AIR: i64 = 1100;

/// `chapter_seventeen_air_s_window_is_widened_whole`'s window: the twin
/// whole.
pub(crate) const WIDENING_CHAPTER_SEVENTEEN_AIR: (i64, i64) = (605, 1101);

/// **Chapter seventeen's air attack-ground** (item 3911, `docs/GOLDEN.md`
/// §158, run1505b's `cover=0` twin `ch17ag`): `@attackground` on the
/// Bomber on its patrol (680), and a right-click with the Airbase selected
/// on `1/2006` (806).
pub(crate) const GOLDEN_WORD_CHAPTER_SEVENTEEN_AIRGROUND: i64 = 1060;

/// `chapter_seventeen_airground_s_window_is_widened_whole`'s window: the
/// twin whole.
pub(crate) const WIDENING_CHAPTER_SEVENTEEN_AIRGROUND: (i64, i64) = (605, 1061);

/// **Chapter one hundred and nine** (item 3912, `docs/GOLDEN.md` §159,
/// run1506): chapter thirty-three's Airbase recalls its planes in flight
/// and scrambles the full ones inside, two bound keys.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINE: i64 = 2600;

/// `chapter_one_hundred_and_nine_s_window_is_widened_whole`'s window:
/// run1506 whole.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_NINE: (i64, i64) = (605, 2601);

/// **Chapter one hundred and ten** (item 3913, `docs/GOLDEN.md` §160,
/// run1507): chapter nineteen's Spy stopped mid-hold by `OPTION_QUEUE`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TEN: i64 = 900;

/// `chapter_one_hundred_and_ten_s_window_is_widened_whole`'s window:
/// run1507.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TEN: (i64, i64) = (604, 901);

/// **Chapter one hundred and eleven** (item 3914, `docs/GOLDEN.md` §161,
/// run1508): chapter nine's Chariot disbanded by `OPTION_DISBAND`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_ELEVEN: i64 = 900;

/// `chapter_one_hundred_and_eleven_s_window_is_widened_whole`'s window:
/// run1508.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_ELEVEN: (i64, i64) = (604, 901);
/// Chapter one hundred and twelve's golden word (item 3915, `docs/GOLDEN.md`
/// §162, run1509): the golden City's gather-all, `OPTION_VILLAGE_GATHER_ALL`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWELVE: i64 = 1300;

/// `chapter_one_hundred_and_twelve_s_window_is_widened_whole`'s window:
/// run1509.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWELVE: (i64, i64) = (604, 1301);

/// **Chapter one hundred and thirteen** (item 3916, `docs/GOLDEN.md` §163,
/// run1510c): `OPTION_PEASANT_ALARM` on three selections of Citizens.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTEEN: i64 = 900;

/// `chapter_one_hundred_and_thirteen_s_window_is_widened_whole`'s window:
/// run1510c.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTEEN: (i64, i64) = (604, 901);

/// **Chapter one hundred and fourteen** (item 3917, `docs/GOLDEN.md` §164,
/// run1511): units the console's `eval create_unit` makes, a Hoplites squad
/// on the lake and two on land.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FOURTEEN: i64 = 900;

/// `chapter_one_hundred_and_fourteen_s_window_is_widened_whole`'s window:
/// run1511.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_FOURTEEN: (i64, i64) = (604, 901);

/// **Chapter one hundred and fifteen** (item 3918, `docs/GOLDEN.md` §165,
/// run1512): `DISBAND` queued at two Barracks, cast by `Build::finished`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FIFTEEN: i64 = 1100;

/// `chapter_one_hundred_and_fifteen_s_window_is_widened_whole`'s window:
/// run1512.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_FIFTEEN: (i64, i64) = (604, 1101);
/// **Chapter one hundred and seventeen** (item 3920, `docs/GOLDEN.md` §167,
/// run1514): a Scout's Counterintelligence on an enemy Spy, the Spy dead
/// with `dtype` 2 on 658.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SEVENTEEN: i64 = 900;

/// `chapter_one_hundred_and_seventeen_s_window_is_widened_whole`'s window:
/// run1514.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_SEVENTEEN: (i64, i64) = (604, 901);

/// **Chapter one hundred and sixteen** (item 3919, `docs/GOLDEN.md` §166,
/// run1513): a General's Entrench beside a Hoplite squad.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SIXTEEN: i64 = 1000;

/// `chapter_one_hundred_and_sixteen_s_window_is_widened_whole`'s window:
/// run1513.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_SIXTEEN: (i64, i64) = (604, 1001);

/// **Chapter one hundred and eighteen** (item 3930, `docs/GOLDEN.md` §168,
/// run1517): chapter one hundred and fifteen's staging and a fourth
/// `DISBAND` press at the Barracks in city 0, after the first entry's close.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_EIGHTEEN: i64 = 1200;

/// `chapter_one_hundred_and_eighteen_s_window_is_widened_whole`'s window:
/// run1517.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_EIGHTEEN: (i64, i64) = (604, 1201);

/// **Chapter one hundred and nineteen** (item 3934, `docs/GOLDEN.md` §169,
/// run1519): chapter one hundred and eighteen's staging with a Temple in
/// city 0 in place of the second Barracks.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINETEEN: i64 = 1200;

/// `chapter_one_hundred_and_nineteen_s_window_is_widened_whole`'s window:
/// run1519.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_NINETEEN: (i64, i64) = (604, 1201);

/// **Chapter one hundred and twenty** (item 3936, `docs/GOLDEN.md` §170,
/// run1520): two Catapults re-formed in Envelop with a shift-attack on an
/// enemy Barracks queued behind the formation's move.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY: i64 = 1000;

/// `chapter_one_hundred_and_twenty_s_window_is_widened_whole`'s window:
/// run1520.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY: (i64, i64) = (604, 1001);

/// **Chapter one hundred and twenty-one** (item 3939, `docs/GOLDEN.md`
/// §171, run1522): chapter one hundred and twenty's Envelop with the
/// shift-attack on a who=1 Citizen walking away, so the leader's review on
/// 714 enters `Group::is_moving_to`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_ONE: i64 = 1000;

/// `chapter_one_hundred_and_twenty_one_s_window_is_widened_whole`'s window:
/// run1522.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_ONE: (i64, i64) = (604, 1001);

/// **Chapter one hundred and twenty-two** (item 3966, `docs/GOLDEN.md`
/// §172, run1537): a queue order on a Barracks and a Stable together —
/// Hoplites on 620, Bowmen on 640 — each laid at the Barracks alone,
/// `BuildData::can_make`'s `queue_here` refusing the Stable.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_TWO: i64 = 1000;

/// `chapter_one_hundred_and_twenty_two_s_window_is_widened_whole`'s window:
/// run1537.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_TWO: (i64, i64) = (604, 1001);

/// **Chapter one hundred and twenty-three** (item 3967, `docs/GOLDEN.md`
/// §173, run1538): a patrol on a Helicopter with a Hoplite squad on 620,
/// and on a Helicopter alone on 700 — each the land arm, the Helicopter
/// counted as no plane by `count(COUNT_DOMAIN, 4)`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_THREE: i64 = 1000;

/// `chapter_one_hundred_and_twenty_three_s_window_is_widened_whole`'s
/// window: run1538.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_THREE: (i64, i64) = (604, 1001);

/// **Chapter one hundred and twenty-four** (item 3968, `docs/GOLDEN.md`
/// §174, run1539): chapter twenty-two's game and an `@strike` on 740 from
/// the Fighter inside its Airbase on who=1's Barracks, unseen by who=0 —
/// `Group::action_flight`'s inside arm gives a plane no `valid_target`.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_FOUR: i64 = 1000;

/// `chapter_one_hundred_and_twenty_four_s_window_is_widened_whole`'s window:
/// run1539.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_FOUR: (i64, i64) = (604, 1001);

/// **Chapter one hundred and twenty-five** (item 3969, `docs/GOLDEN.md`
/// §175, run1540): a Library closed with a technology queued — the first
/// Library's Written Word handed to the next on 640, refunded when the
/// last closes on 680, and queued again at a new Library on 720.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_FIVE: i64 = 760;

/// `chapter_one_hundred_and_twenty_five_s_window_is_widened_whole`'s
/// window: run1540.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_FIVE: (i64, i64) = (609, 761);

/// **Chapter one hundred and twenty-six** (item 3970, `docs/GOLDEN.md`
/// §176, run1541): the armed building family — a Mayan City with a Temple,
/// a Tower on the Militia bit holding a General, a Chariot at each. Closed
/// at 1100, the trace's end (word 746 → 752 → 804 → 1100).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_SIX: i64 = 1100;

/// `chapter_one_hundred_and_twenty_six_s_window_is_widened_whole`'s window:
/// run1541.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_SIX: (i64, i64) = (604, 1101);

/// **Chapter one hundred and twenty-seven** (item 3985, `docs/GOLDEN.md`
/// §178, run1543): a Spy's Bribe and Informer from beyond the row's range
/// with every spy upgrade held, and a Bribe on a Catapult. Closed at 1600,
/// the trace's end (word 1239 → 1294 → 1600): 1239 was the Informer's
/// hold (`SPIES_CRAFT_FASTER`, item 3985); 1294 was the copy `0/10` of a
/// Hoplite still turning, which takes the figure's angle and the unit's
/// apart, finishes its turn on the walk on its birth frame and rolls back
/// to the idle on 1294 (item 3999, run1554, `docs/GOLDEN.md` §189).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_SEVEN: i64 = 1600;

/// `chapter_one_hundred_and_twenty_seven_s_window_is_widened_whole`'s
/// window: run1543.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_SEVEN: (i64, i64) = (1094, 1601);

/// **Chapter one hundred and twenty-eight** (item 3986, `docs/GOLDEN.md`
/// §179, run1544): who=0's Hoplites beside its Comrade, its Heavy Knight
/// beside its Monarch and its Barracks beside its Senator, each struck by
/// who=1's Hoplites. Opened at 765 (1100 → 765, the first pin): on 765
/// who=1's arm-one Hoplites `1/6..1/8` read `group` 64 ours, −1 theirs
/// (parked 3986a). **Whole since item 4000 (765 → 1100, `docs/GOLDEN.md`
/// §190, run1555)**: the squad rejoins army 0 on 642 through the emptied
/// record's own `Group::add`, listed `[8]` and then `[8 6 7]`; the
/// 764 move's `Group::sort` kills it whole, which clears the record's
/// `facing` and drops every back-pointer, so `1/7`'s `off` reads
/// (360, 168) both sides and `group` −1.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_EIGHT: i64 = 1100;

/// `chapter_one_hundred_and_twenty_eight_s_window_is_widened_whole`'s
/// window: run1544.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_EIGHT: (i64, i64) = (604, 1101);

/// `chapter_one_hundred_and_twenty_eight_s_group_pool_is_widened_whole`'s
/// window: run1555, `GROUPS=1` over 630..780 (item 4000).
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_EIGHT_POOL: (i64, i64) = (630, 780);

/// **Chapter one hundred and twenty-nine** (item 3987, `docs/GOLDEN.md`
/// §180, run1545): `Build::process`'s patriot repair — who=0's Barracks
/// struck beside its Senator on its own ground and beside its President on
/// nobody's, each a point on `FRENCH_SUPPLY_HEAL_RATE`'s phase with
/// `healing` 20 — and its Hoplites garrisoned in its capital under Herbal
/// Lore, healing on `UNIT_HEAL_RATE[1]`'s 15. Opened at 827 (1100 → 827,
/// the first pin): ours spends ten draws to theirs' nine, its second a
/// `Guy::set_anim < Unit::move_step+0x823` theirs does not; the state
/// parts first on 810, who=1's `1/14` taking order kind 10 at `0/10` where
/// theirs keeps a move (parked 3987a). 827 → 862 (+35, item 4002, GOLDEN
/// §191): a mandatory attack on a dead figure takes its squad's captain in
/// the same order; the word is now the garrison heal's regrown figure,
/// theirs' first draw `Guy::init_real < Unit::init < Unit::repair_damage+0x33d`
/// (parked 3987b, item 3993's). 862 → 911 (+49, item 3993, GOLDEN §186):
/// `Unit::repair_damage` regrows the figure past the chain's last live one
/// into the dead tail's number; the word is now theirs' Barracks `0/2000`
/// firing on `1/12` (`Object::fire_ammo`, `Ammo::init`), ours 12 draws to
/// theirs' 13. 911 → 997 (+86, item 4004, GOLDEN §192): a building's
/// search must reach what it takes (`find_nearby_target`'s `local_24`), so
/// the capital `0/2000` leaves the departing `1/14` for `1/12` and fires;
/// the word is now theirs' Senator `0/6` going idle, three
/// `Guy::set_anim+0x97a < Unit::do_idle+0x7d`, ours 2 draws to theirs' 5.
/// 997 → 1100 (+103, closed whole, item 4005, GOLDEN §193): a hero or a
/// supply unit flees on the attacker's ring, `0x180` or `0x300`
/// (`Unit::target_opportunity@005fffc0:6006e2`), so the Senator takes
/// theirs' `FLEETOORDER` to `(6792, 28632)` on 947 and goes idle on 997.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_NINE: i64 = 1100;

/// `chapter_one_hundred_and_twenty_nine_s_window_is_widened_whole`'s
/// window: run1545.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_NINE: (i64, i64) = (604, 1101);

/// **Chapter one hundred and thirty** (item 3988, `docs/GOLDEN.md` §181,
/// run1546): group orders over a busy member and a mandatory attack's
/// kill-only tail — who=0's lone Spy `0/6`, mid-Bribe on the who=1 Hoplite
/// `1/6`, patrolled on 1114 (`UnitData::is_busy@0060a370` answers 0 for a
/// cast that is no pack or unpack), and who=0's Hoplites `0/7` on a
/// mandatory attack with a move queued behind it, whose target, the who=1
/// Catapult `1/9`, the Hoplites `0/10` kill (`Unit::fight@005fd4d0:332`–
/// `:335`).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY: i64 = 1500;

/// `chapter_one_hundred_and_thirty_s_window_is_widened_whole`'s window:
/// run1546.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY: (i64, i64) = (1094, 1501);

/// **Chapter one hundred and thirty-one** (item 3989, `docs/GOLDEN.md`
/// §182, run1547): the City `0/2000`'s action-3 gather point on the Citizen
/// `0/4`, put on the ground where it stood when the Citizen dies
/// (`Build::replace_gather@00622d10`), and a Disband queued at the second
/// Library `0/2008` and cancelled there (`Build::action_unqueue@00620280`
/// forwards no slot holding `DISBAND`).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_ONE: i64 = 1000;

/// `chapter_one_hundred_and_thirty_one_s_window_is_widened_whole`'s
/// window: run1547.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_ONE: (i64, i64) = (604, 1001);

/// **Chapter one hundred and thirty-two** (item 3990, `docs/GOLDEN.md`
/// §183, run1548): land-based air. The hoplites' blow on the Airbase
/// `0/2007` scrambles the Fighter `0/6` (`Object::attempt_launch@00643a10`),
/// its home and then its second home razed while it and the two Bombers are
/// out (`Unit::check_fuel@005e9be0`'s re-home and its death), and a
/// Helicopter ordered into its own Airbase (`Unit::do_garrison@005e6b80`'s
/// helicopter arm).
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_TWO: i64 = 1400;

/// `chapter_one_hundred_and_thirty_two_s_window_is_widened_whole`'s
/// window: run1548.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_TWO: (i64, i64) = (604, 1401);
/// **Chapter one hundred and thirty-three** (item 3992, `docs/GOLDEN.md`
/// §185, run1550): who=1's Dock `1/2006` on who=0's water with one unowned
/// shore tile in its ring does not bleed (`check_enemy_adjacent@00638d70`
/// in place of the own cell), its control `1/2007` bleeds 8 every 32
/// frames, and the Fort `1/2008` with Fortification and a General inside
/// takes `0/6` at `attack_dist` 2520 on block 649, inside 14 tiles.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_THREE: i64 = 1000;

/// `chapter_one_hundred_and_thirty_three_s_window_is_widened_whole`'s
/// window: run1550.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_THREE: (i64, i64) = (599, 1001);

/// **Chapter one hundred and thirty-four** (item 3991, `docs/GOLDEN.md`
/// §184, run1549): land-based air, the second three. A mixed strike's
/// ground half takes `action_attack` (`Group::action_flight@006fb260`'s
/// split), the Fighter `0/12` strikes who=1's Bomber
/// (`Unit::pitch_aircraft@005e8de0`'s flier-target arm), and `0/6`'s
/// flight home to `0/2008` is refused by its ten homed planes
/// (`ObjectData::num_aircraft_here@00645330`). 969 → 1400 at item 4007
/// (+431, closed, §194): the air ladder reads the target's own
/// `is_flying_low`, so who=1's Bomber takes the low Fighter that strafes it.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_FOUR: i64 = 1400;

/// `chapter_one_hundred_and_thirty_four_s_window_is_widened_whole`'s
/// window: run1549.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_FOUR: (i64, i64) = (604, 1401);

/// **Chapter one hundred and thirty-five** (item 3994, `docs/GOLDEN.md`
/// §187, run1552): run1498's lines with a Helicopter `0/13` in the
/// selection and the attack on 700 — the General's stand-off takes the
/// Helicopter's range (`GroupData::get_max_range@00711080` skips
/// `is_plane` only) — then Delete on a finished Barracks `0/2007` (a
/// queued `DISBAND`) and on an unfinished one `0/2008`
/// (`Object::disband`), `Group::action_disband@0070e260`'s building arms.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_FIVE: i64 = 1250;

/// `chapter_one_hundred_and_thirty_five_s_window_is_widened_whole`'s
/// window: run1552.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_FIVE: (i64, i64) = (604, 1251);

/// **Chapter one hundred and thirty-six** (item 3995, `docs/GOLDEN.md`
/// §188, run1553): who=1's empty Transport Freighter takes
/// `Unit::think_carry_idle@005f2f30`'s walk to its added coastal city's
/// Dock, and a Hoplites barge whose group has no army takes
/// `Unit::think_carry_military@005f3260`'s no-army arm.
pub(crate) const GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_SIX: i64 = 900;

/// `chapter_one_hundred_and_thirty_six_s_window_is_widened_whole`'s
/// window: run1553.
pub(crate) const WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_SIX: (i64, i64) = (599, 901);

/// `chapter_forty_eight_s_word_frame_is_widened_whole`'s window: run551
/// whole, 605 to its end (block 1749 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_EIGHT: (i64, i64) = (605, 1751);

/// `chapter_forty_seven_s_word_frame_is_widened_whole`'s window: run514
/// whole, 605 to its end (block 1399 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_SEVEN: (i64, i64) = (605, 1401);

/// `chapter_forty_six_s_word_frame_is_widened_whole`'s window: run496
/// whole, 605 to its end (block 2199 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_SIX: (i64, i64) = (605, 2201);

/// `chapter_forty_five_s_word_frame_is_widened_whole`'s window: run492
/// whole, 600 to its end (block 1649 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_FIVE: (i64, i64) = (600, 1651);

/// `chapter_forty_four_s_word_frame_is_widened_whole`'s window: run484
/// whole, 605 to its end (block 1449 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_FOUR: (i64, i64) = (605, 1451);

/// `chapter_forty_three_s_word_frame_is_widened_whole`'s window: run466
/// whole, 605 to its end (block 2199 is the one the dump does not carry).
pub(crate) const WIDENING_CHAPTER_FORTY_THREE: (i64, i64) = (605, 2201);

/// `chapter_forty_one_s_word_frame_is_widened_whole`'s window: run437
/// whole, 605 to its end.
pub(crate) const WIDENING_CHAPTER_FORTY_ONE: (i64, i64) = (605, 1771);

/// `chapter_forty_s_word_frame_is_widened_whole`'s window: run430 whole,
/// (605, 1151).
pub(crate) const WIDENING_CHAPTER_FORTY: (i64, i64) = (605, 1151);

/// `run265_s_rounds_are_the_original_s_record_for_record`'s window
/// (item 853): run265's blocks from the Fighter's first release, 923, to
/// the capture's end.
pub(crate) const RUN265_ROUNDS: (i64, i64) = (920, 1501);

/// `run235_s_bombs_are_the_original_s_record_for_record`'s window
/// (item 770): run235's blocks from the first bomb's release, 805, to its
/// last, 1100 — the four attacks on the Barracks and its death on 1080.
pub(crate) const RUN235_BOMBS: (i64, i64) = (800, 1101);

/// **Chapter ten's golden word** — the patrol line, an issuer the AI
/// never uses (`docs/GOLDEN.md` §18, run184): **1250 of 1250, closed**.
/// 1250 is run184's trace end, and nothing parts on any frame of it:
/// sequence 1250, no value part.
///
/// **The delta** (item 693): 640 → 1250, +610. On 640 this crate spent 37
/// draws against 36, parting at draw 30 on an extra `Guy::set_anim+0x97a
/// < Guy::inc_time+0x271`: the harness skipped both `@patrol` lines, the
/// command having no entry into this simulation, so the Chariot `0/6`
/// idled, animating, where run184's walked its first leg. The same item
/// built the patrol (`docs/ORDERS.md` §27) — `input::group_patrol`,
/// `Sim::group_action_patrol`, `add_patrol_order`, the leader's
/// `do_patrol` legs, `redo_patrol_order` in a group `QUEUE_FIRST` — and
/// the walk agrees to the capture's end: the chariot's four turns and the
/// squad's three, block for block.
///
/// **The block**, from [`WIDENING_CHAPTER_TEN`]'s test on run184 whole:
/// past the first block's 26 standing rows, the births' `form`; the
/// patrol and first-leg ids on 622 and 642, a pushed group's id (parked
/// 689); and the scout `1/0`'s `facing` from 847 (parked 275). Item 693
/// pinned 640 on its first walk, with the missing patrols on 622 and 642.
pub(crate) const GOLDEN_WORD_CHAPTER_TEN: i64 = 1250;

/// `chapter_ten_s_word_frame_is_widened_whole`'s window: **run184
/// whole**, its first block, 605, to its last, 1250 (item 693). The first
/// pin was (605, 642) on the open word 640.
pub(crate) const WIDENING_CHAPTER_TEN: (i64, i64) = (605, 1251);

/// **Chapter nine's golden word** — the move line, the first issuer
/// chapter (`docs/GOLDEN.md` §17, run180): **1100 of 1100, closed**. 1100
/// is run180's trace end, and nothing parts on any frame of it: sequence
/// 1100, no value part.
///
/// **The delta** (item 676): 693 → 1100, +407. On 693 the original spent
/// one `Unit::do_move+0xe84` first in the frame, 7 draws against 6: the
/// Chariot `0/6`, walking a plan laid **straight through the unseen
/// sand** of region 65, re-planned round the lake a cell short of it.
/// Two human-only arms of the pathfinder were missing. `invalid_loc@
/// 00607c30`'s fog arm makes a tile valid when its cell's four fog
/// half-cells are unseen by a human leader; with it alone the plan ran
/// straight and the re-plan came on 694, a frame late. `find_wpath@
/// 00688fc0`'s human variant then pops the plan until an entry is in
/// the start's region and seen — here the order's own goal — where the
/// AI's pull-back walk had dragged the goal onto the shore and returned
/// unchanged. With both, the chariot re-plans on 693, walks the lake's
/// north end and arrives on 1040, and the squad on 938–941.
///
/// **The block**, from [`WIDENING_CHAPTER_NINE`]'s test on run180 whole
/// (605 to 1100): past the first block's 26 standing rows, the staged
/// units' `form` on their birth blocks; the squad's `order:group.id` on
/// 642, 641000 against 647600, a pushed group's id (this crate's `64 +`
/// index against the original's pool slot); and the scout `1/0`'s
/// non-scoring `order:move.facing` from 847 (parked 275). Item 676 pinned
/// 693 on its first walk, with the plan's rows on 622.
pub(crate) const GOLDEN_WORD_CHAPTER_NINE: i64 = 1100;

/// `chapter_nine_s_word_frame_is_widened_whole`'s window: **run180
/// whole**, its first block, 605, to its last, 1100 (item 676). The first
/// pin was (605, 696) on the open word 693.
pub(crate) const WIDENING_CHAPTER_NINE: (i64, i64) = (605, 1101);

/// **Chapter eight's golden word** — the commanders and a declared war
/// (`docs/GOLDEN.md` §12, run171): **900 of 901, closed**. The walk
/// reaches the trace's last frame: `ally 1` on 900 hands both leaders an
/// allied victory and the game closes after block 901, so 901 is the
/// chapter's length.
///
/// **The word's delta** (item 668): **659 → 900**. On 659 the original
/// spent `Unit::fight+0x9b0`, the one-in-five re-search roll, and this
/// crate did not. The value diff was a frame earlier, in run171's own
/// coordinates: who=1's hoplite `1/6`, chasing the General `0/9`, is
/// blocked by who=0's `0/7` on 658 on both sides (`move_step+0x823`).
/// On block 659 the original's stands at (1780, 7844) with a lone
/// `ATTACK` on `0/7`, `collide_o 7`, `collide 0`. This crate's had taken
/// §6 step 6, `collide 1` and the snap to (1800, 7848), and kept its
/// walk and its attack on `0/9`. `resolve_unit_collision`'s enemy
/// ladder, arm C (`005f9d30:189-252`), was unmodelled: a captain bumped
/// by an enemy that is not its target, with its target out of range,
/// calls `find_new_target(this, NULL, 1)` while its leader's
/// `retargets` is under ten, and takes what it can strike from where it
/// stands (`docs/COLLISION.md` §14). With it, block 659 is run171's
/// field for field, the roll and the first blow land on 659, and every
/// draw agrees to 900.
///
/// Before that, item 664 moved it **617 → 659**: `ObjectData::is(SPY,
/// 0)` had been a seam answering false, so the Spy `1/9`'s birth think
/// spent none of the region scan (`docs/SCOUT.md` §15).
pub(crate) const GOLDEN_WORD_CHAPTER_EIGHT: i64 = 900;

/// `chapter_eight_s_word_frame_is_widened_whole`'s window: **run171
/// whole**, its first block, 605, to its last, 900 (item 668; item 664's
/// was 605 to 660, item 660's 605 to 618). What parts past the standing
/// rows and the birth-block `form`s is the first blow's size on `0/7` and
/// the leaders' `treaties[·]`, both on 660.
pub(crate) const WIDENING_CHAPTER_EIGHT: (i64, i64) = (605, 901);

/// The leader keys chapter eight's dump prints and the leader diff reads:
/// 94 until item 706 read `gov` (95), 96 since item 785 compares
/// `wonder_mark` (`docs/AI.md` §75), and 99 since item 883 reads the tech
/// counters `ages_get()`, `epochs_get()` and `discovered_get()`; 101
/// since item 1209 compares `agendas[·]`, one a player; 103 since item
/// 1487 compares `popwin_stamp` and `popwin_timer`; 110 since item 2384
/// compares `aggression[·]`, `strong[·]` and `weak[·]`, one each a player,
/// and `got_diplo_message`; 111 since item 4162 compares `city_name`, the
/// one of its six new keys (`att`, `anti_att`, `multi_diff`, `handicap`,
/// `misery`, `city_name`) this level prints (+1 a leader); 115 since item
/// 4167 compares `fort_mark`, `oil_well_mark`, `supply_mark` and
/// `senates_built`, the four of its eleven this level prints (+4 a leader;
/// `scholar_militia` and the six `*_queued` print at `LEADERS=9` alone);
/// 144 since item 4176 compares the three victim stamp rows (eight cells
/// each), the three attrition stamps, `ctw_hero_stamp` and `repair_stamp`,
/// the twenty-nine of its thirty-five this level prints (+29 a leader; the
/// four counters, `missiles_used` and `nukes_launched` print at
/// `LEADERS=9` alone); 150 since item 4185 compares the end of the game's
/// and the lost capital's nine, the six of them this level prints
/// (`defeated_by`, the lost capital's three and the wonder clock's two;
/// +6 a leader); 151 since item 4187 compares `score`, the one of its new
/// keys this level prints (+1 a leader); 168 since item 4159's step VII-b1
/// compares the declaration's `blacken`, `dow[·]` and `broke_alliance[·]`
/// (+17 a leader); 200 since step VII-b2 compares the taunt's answer's
/// `tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]` and
/// `taunt_frame[·]` (+32 a leader); 208 since step VII-c compares
/// `made_peace[·]` (+8 a leader; this level prints no `DIPLOMACY` block,
/// so `dip.treaty[·]` is not compared here); 216 since step VII-d compares
/// `counteroffer[·]` (+8 a leader; `dip.agree[·]`, like `dip.treaty[·]`,
/// is not printed here); 254 since item 4159's step 4159r19 compares the
/// five printed held rows, `good_deeds[·]`, `hire_stamp[·]`, `hire_who[·]`,
/// `tribute_demanded[·]` and `tributes[·]` (+38 a leader; 4159r18a).
pub(crate) const CHAPTER_EIGHT_LEADER_KEYS: usize = 254;
/// The leader keys `LEADERS=2` prints and the leader diff reads, a
/// player: the goods block's 88, `gov` since item 706, and the three tech
/// counters since item 883 (`docs/GOLDEN.md` §35); 93 since item 4185
/// compares `defeated_by`, the one of its nine this level prints; 94 since
/// item 4187 compares `score`, which this level prints; 100 since item
/// 4159's step 4159r19 compares `tributes[·]`, the one of the five printed
/// held rows this level prints (+6 a leader; 4159r18a).
pub(crate) const LEADERS_TWO_KEYS: usize = 100;
/// The leader keys `LEADERS=9` prints and the leader diff reads, a player
/// (item 3969, chapter one hundred and twenty-five's take, the first golden
/// window at that level); 1211 since item 3982 reads `ages_queued` and
/// `epochs_queued`, which print at that level alone; 1217 since item 4162
/// compares `att`, `anti_att`, `multi_diff`, `handicap`, `misery` and
/// `city_name` (+6 a leader); 1228 since item 4167 compares the three
/// marks, `senates_built`, `scholar_militia` and the six `*_queued` (+11 a
/// leader); 1263 since item 4176 compares the damage path's fourteen
/// printed leaves, the three stamp rows as eight cells each (+35 a leader);
/// 1276 since item 4177 compares the thirteen combat rates (+13 a leader),
/// which print at this level alone: `CHAPTER_EIGHT_LEADER_KEYS` did not
/// move; 1285 since item 4185 compares the end of the game's six and the
/// lost capital's three (+9 a leader); 1610 since item 4187 compares
/// `score`, `territory_high`, `tech`, `num_buildings[·]` and
/// `high_buildings[·]` (129 each) and `reg_terr[·]` (64): +325 a leader;
/// 1627 since item 4159's step VII-b1 compares the declaration's
/// `blacken`, `dow[·]` and `broke_alliance[·]` (+17 a leader; `LEADERS=2`
/// prints none of them); 1659 since step VII-b2 compares the taunt's
/// answer's four rows (+32 a leader; `LEADERS=2` prints none of them);
/// 1675 since step VII-c compares `made_peace[·]` and the deal records'
/// `dip.treaty[·]` (+16 a leader; `LEADERS=2` prints neither); 1691 since
/// step VII-d compares `counteroffer[·]` and the deal records'
/// `dip.agree[·]` (+16 a leader; `LEADERS=2` prints neither); 1692 since
/// item 4159's second residue compares `pop_issues` (+1 a leader; neither
/// `LEADERS=2` nor `LEADERS=8` prints it); 1730 since item 4159's step
/// 4159r19 compares the five printed held rows (+38 a leader; 4159r18a).
pub(crate) const LEADERS_NINE_KEYS: usize = 1730;

/// **Chapter four's golden word** — the border and the bleed
/// (`docs/GOLDEN.md` §8, item 552, run132 and run133): **1277 of 1501**,
/// in run133's window. The two captures are one game, draw for draw on
/// all 1501 frames (`chapter_four_s_two_captures_are_one_game`), so the
/// walk reads either; the border window's own first parting is 301, the
/// budgeted sweep (`chapter_four_s_border_is_widened_cell_for_cell`).
///
/// **What the first walk met, and the four fixes before it was pinned.**
/// The interpreter's building arm ordered an unstarted site rather than
/// placing and activating one; the temple border level was a constant 1;
/// `set_leader_epoch` skipped `gain_tech`'s tail, so `civic` never
/// re-read the border; and on the bleed, `Leader::calc_attrition` was
/// never wired to the tech tree (every period 0) and `curr_uber_size` was
/// a stored 1 (16/16 a tick for 6/16). The first three were in before the
/// first walk; the last two were measured and moved no draw — the walk read
/// 1277 with them out and in. They are the widening's rows, and with
/// them the border agrees cell for cell once each lever's sweep settles
/// and the bleed tick for tick to 1337.
///
/// **Item 567 moved it 1277 → 1416: the escort.** On 1277 the original's
/// hoplite squad `1/6..1/8` took a `GUARDORDER` on its Supply Wagon `1/10`
/// and this crate's kept its `AttackTo`. The frame is the army's own tick
/// (765, 1021, 1277, 256 apart), and the call is `Army::process` →
/// `Group::action_siege_attack_to`, whose wagon anchor this crate reached
/// and whose closing `action_guard` it did not have: GUARD was on
/// `docs/ORDERS.md`'s not-implemented list. It is built now —
/// `Group::action_guard`, `add_guard_order`, `do_guard`, and the review's
/// sixty-four-frame arm (`docs/ORDERS.md` §24). The old delta was +1:
/// `Guy::set_anim+0x97a < Guy::move+0x19f`, 5 draws against the farm's 4.
///
/// **The delta at 1416 is +1 again, 32 draws against 31**, and it is the
/// wagon's: the original spends three `Guy::set_anim+0x97a < Unit::
/// set_anim < Unit::do_move+0x11cf` stands on `1/10` (three guys) and one
/// bird coin from `Guy::inc_time`'s wrap, where this crate spends five
/// bird coins (`Guy::set_anim+0x104b`) on the gaia bird `9/6` and no
/// stand. The block, from [`WIDENING_CHAPTER_FOUR`]'s test: on 1416 the
/// original's wagon holds `pause 15` — a collision wait, with the escort
/// now at its heels — and this crate's holds 0. This crate's wagon has
/// stood apart from the original's since 1102 (its birth path, one leg
/// short on 1101: parked since item 552), and on 1277 it is 700 units
/// away, so the escort's posts differ from the first block. No mechanism
/// is named for 1416; the wagon is the frame's first suspect because the
/// widening says so, not because a reading does.
///
/// **Item 569 moved it 1416 → 1500, +84, and 1500 is run133's trace end:
/// chapter four is closed.** No draw, no site and no dumped value parts on
/// any later frame. Two seams in the original's own wagon code, both
/// named in this crate and both reached for the first time by this
/// chapter's Supply Wagon, which is the one unarmed attack-mover in the
/// corpus:
///
/// - **`find_wpath`'s army mode has an `is_supply` arm**
///   (`docs/PATHFINDER.md` §25). An AI unit with type attack 0 still plans
///   as an army when `unit_flags2 & 0x40` is set, and an army pays
///   `base << 5` for every `0x200` cell. The wagon's first route on 1101
///   went (7, 43) north-east through them. The original's went (7, 45)
///   south-east round them, one leg longer. That was the 1101 parting
///   under the old word, and the 700 units on 1277.
/// - **`do_attack_to`'s unarmed arm is `do_attack_to_pause`**
///   (`docs/ORDERS.md` §24.9). Every fifteen frames, a wagon whose group
///   has an armed captain within `0x600` of it, and no more than half of
///   those fighting, sets its `pause` to 15. `do_move` then stands it out
///   with one `set_anim(CHAR_DEFAULT)` a figure per frame.
///
/// **The delta at 1416**: +1, 32 draws against 31. The original spent
/// three `Guy::set_anim+0x97a < Unit::do_move+0x11cf` stands on `1/10`
/// that this crate did not. Now 31 against 31, site for site, once the
/// stand and `do_guard`'s three stands were named on both sides (the trace
/// printed them as a bare `5dac7a`, and this crate as `unit 1/10` and
/// `unit 1/7`). **The value diff on the frame it moved**: the wagon on
/// block 1416 at (9610, 29508) with `pause` 15, and on 1417 at the same
/// point with `pause` 14, on both sides. Before, this crate's wagon held 0
/// and stepped to (9625, 29489). The widening's block for the move is in
/// [`WIDENING_CHAPTER_FOUR`]'s test.
pub(crate) const GOLDEN_WORD_CHAPTER_FOUR: i64 = 1500;

/// **Chapter seven's golden word** — the civilians (`docs/GOLDEN.md` §11,
/// item 578, run141 and its control run142): **1200 of 1201, the trace's
/// end, on both captures. Chapter seven is closed at its first walk.**
///
/// The chapter was designed to show `ai off` silencing a human's
/// civilians, and it does not: the citizen takes the same `GATHERORDER` on
/// block 763 at `idle 12` with the cheat on and off, from `think_peasant`
/// above the cheat's block, and the other four take no order in either run
/// (`docs/INPUT.md` §11.9). What is pinned is the record, not the premise:
/// a human's five idle civilians, a gather issued, walked and delivered,
/// and four that stand, agree with the original draw for draw and value
/// for value to the end of both traces
/// (`chapter_seven_holds_to_the_golden_word`,
/// `chapter_seven_s_control_holds_to_the_golden_word`). There is no move
/// to report a value diff for; the widening's block for the citizen's
/// gather, 763–764, is printed both sides in
/// `chapter_seven_s_word_frame_is_widened_whole`.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVEN: i64 = 1200;

/// `chapter_seven_s_word_frame_is_widened_whole`'s window: **run141 and
/// run142 whole**, 605..1199 and the `!quit` block at 1201. The word is the
/// captures' end, so the floor is their own first block, for the reason
/// [`WIDENING_CHAPTER_TWO`]'s is.
pub(crate) const WIDENING_CHAPTER_SEVEN: (i64, i64) = (605, 1201);

/// **Chapter seven-b's golden word** — the computer's civilians under the
/// cheat (`docs/GOLDEN.md` §11, item 628, run156 and its control run157).
///
/// **1148 → 1200 on item 629, closed** (the word's delta, here; its block
/// is the widening's). The Merchant `1/8`'s unpack ends on 1070, and
/// `SpellType::cast_unpack`'s merchant arm seats it on its tile corner and
/// blocks the square under it (`docs/MERCHANT.md` §3.2); this crate left
/// it 24 units off at the unit-cell centre, and the fur trapper `1/10`
/// was then handed another `dest_y` on 1091 and turned on 1148. With the
/// arm both agree to the end of the trace.
pub(crate) const GOLDEN_WORD_CHAPTER_SEVEN_B: i64 = 1200;

/// `chapter_seven_b_s_word_frame_is_widened_whole`'s window on run156:
/// **the capture whole**, 605..1199 and the `!quit` block at 1201, since
/// the word is the capture's end (item 629) — chapter seven's shape.
pub(crate) const WIDENING_CHAPTER_SEVEN_B: (i64, i64) = (605, 1201);

/// **Chapter seven-b's control's word** — run157, the same five with the
/// Leader AI on (item 628).
///
/// **Item 632 moved it 1036 → 1176**, and this comment carries the delta
/// (the widening's block for it is in
/// `chapter_seven_b_s_word_frame_is_widened_whole`). On 990 the goody
/// look halts who=1's citizen `1/1` on its way to a site. The original's
/// `Group::finish_insert` re-issues the `BUILDORDER` behind the box's walk
/// (case 6, `action_swarm_around(…, QUEUE_LAST, BUILD_AT, 1)`), and this
/// crate dropped it. So on 1036 ours stood orderless and rolled an idle
/// where the original walked on to its site. The value diff on the moved
/// frame, run157's own coordinates: on 1037 `1/1` stands at (36480, 22656)
/// both sides, holding explore-to (37032, 23160) and the `BUILDORDER` on
/// `1/2007`, `idle 0`. On 990 ours held one order, explore-to
/// (36504, 22680), with `orders_x` 36504 against 37080 and `form_mod` −1
/// against 50 (`docs/GROUPS.md` §24). On its own tree the fix stopped at
/// 1148, run156's word and shape. With item 629's merchant arm that
/// frame agrees as well, so the word is **1176**: who=1's
/// `Leader::produce_building`, 69 draws against 249, parting at draw 34.
/// There the original spends a run of `Build::find_gather_tiles+0x10a`
/// and this crate goes on to `Animal::think_bird`.
///
/// **Item 644 moved it 1176 → 1187**, and this comment carries the delta
/// (the widening's block for it is in
/// `chapter_seven_b_s_word_frame_is_widened_whole`). The 180 draws are a
/// Woodcutter's Camp's shuffle: `place_woodcutter` places one at the
/// unfinished Small City `1/2007` on 1176, finds it under five workers and
/// destroys it in the same frame, so no dump block prints its `1/2009`.
/// This crate could not afford it, at 23 food against a price of 70. The
/// original had 98, because `library who=1 2` at 600 pays the Classical
/// age's starting grant (knowledge and metal, 100 each) through
/// `gain_tech`'s tail, and this crate's handler skipped the tail. On 1018
/// a goody pile of 75 then went to metal here, the good at 0, and to food
/// there (`docs/INPUT.md` §11.11). With the tail, the camp is bought on
/// 1176 and draws its 180. With the uid liveness test, `1/7` keeps its
/// walk and `BUILDORDER` on the dead camp (1176 → 1177 was the grant,
/// 1177 → 1187 the liveness). **The value diff on the moved frames, in
/// run157's own coordinates**: on 1177 `1/7` stands at (40271, 18360)
/// on both sides and holds explore-to (40248, 23160) and the
/// `BUILDORDER` on `1/2009`. who=1's food agrees from 1018 (116 on
/// 1018), knowledge and metal from 605 (100 and 100), and the caps from
/// 605 (2992). The word is now **1187**, the scout `1/0`: ours 10 draws
/// against 9, parting at draw 0 on `Unit::do_move+0xe84`. Its explore
/// path has parted since 1077, value only.
///
/// **Item 647 moved it 1187 → 1200, closed**, and this comment carries the
/// delta (the widening's block for it is in
/// `chapter_seven_b_s_word_frame_is_widened_whole`). The scout's path was
/// built on 1076, and run157's proxied `calc_cost` priced nine of its
/// steps apart, every one into cell (48,31) or (47,31): 304/312 there,
/// 1/9 here. Those are the south half of the Small City `1/2007`'s
/// footprint, which the AI placed on 1069 out of its own line of sight.
/// `Wall::start@0063e810` ors the owner's bit into `seen2` over the
/// footprint, and this crate skipped it, so its scout priced the city as
/// unseen ground and cut across it
/// (`docs/SCOUT.md` §14, `docs/VISION.md` §6.1). With the write the
/// search is 945 of 945 steps, each priced as the original's. **The value
/// diff on the moved frames, in run157's own coordinates**: on 1077 `1/0`
/// holds 48 path nodes on both sides, `path[41]` (35832, 24312) to
/// `path[47]` (40440, 25080); on 1116 it stands at (39984, 25092) with
/// `dest_y` 25080 on both, and on 1138 its `dest_x` is 38136 on both.
/// run157 agrees draw for draw and value for value to the end of its
/// trace: **the last open golden chapter is closed.**
pub(crate) const GOLDEN_WORD_CHAPTER_SEVEN_B_CONTROL: i64 = 1200;

/// The control's widening window: **the capture whole**, 605..1199, since
/// the word is the capture's end (item 647), chapter seven-b's shape.
pub(crate) const WIDENING_CHAPTER_SEVEN_B_CONTROL: (i64, i64) = (605, 1201);

/// **Chapter three's golden word** — the mounted and siege lines, run145
/// (`docs/GOLDEN.md` §7): **900, the capture's end, draw for draw and
/// value for value. Chapter three is closed on run145.**
///
/// **The delta: 706 → 900, item 602** — a pivot piece releases through
/// its turret (`docs/COMBAT.md` §55). `get_position`'s pivot branch
/// carries the Chariot's release node on its pivot node, rotated by the
/// facing and `fast_angle_to_degrees(turret_angles[0])`, and the turret
/// is now carried (`set_all_pivots` writes it, `Guy::process` steps it).
/// The value diff on the frame it moved, 706: `0/6`'s round in pool slot 1
/// reads `sx 856, sy 7754, sz 477`, `angle 1267531776` and `v1z`
/// 7.629168 on both sides (ours had `888, 7800, 281`, `1225588736` and
/// 40.295834), and `0/7`'s landed round reads `flags 14` on both, so the
/// original's scatter pair on 706 is this crate's too. The widening's
/// blocks are 651–652, whole and quiet, and 753–754, `0/8`'s turned
/// launch a unit off (§55.5), in `chapter_three_s_word_frame_is_widened_whole`.
///
/// **The delta: 684 → 706, item 603** — the pivot bears from its node
/// (`docs/COMBAT.md` §54). `Guy::set_all_pivots` measures each node's
/// bearing from the unit's point plus the node's truncated vector, the
/// Chariot's `(−102, −59)` at its 120° facing (run147's own `MISC=10`
/// line, and its packet's `Unit::set_attack(0/8, 7, 1)` answering 1). The
/// value diff on the frame it moved, 685: `0/8`'s `angle`, `heading` and
/// both figures' `g.angle` read `1431655765` on both sides (ours had
/// `834011136`), and `1/4`'s move order, which followed 684's draws,
/// agrees until 804. **Each place says which**: this comment the delta,
/// the widening its block (the word's two blocks, whole, since item 603).
///
/// **The delta: 682 → 684, item 601** — two readings of `get_damage`
/// that the listing overturned (`docs/COMBAT.md` §53). **The flank
/// reduction is keyed on the target's mask**: a chariot flanking hoplites
/// deals the whole 50 % per level, so every candidate on 635 gets the
/// height bonus, and `0/6` takes `1/8` on the chain's order, as the dump's
/// does. **The ranking skips the overkill step**: on 685 `0/7` takes the
/// wounded `1/7`, as the dump's does (with the third, it took `1/6`). The
/// value diff on the frame it moved, 635: `0/6`'s `ATTACKORDER` reads `ox
/// 8 whom 1` on both sides (ours had `ox 7`). On 685, `0/7`'s reads `ox 7
/// whom 1` on both. The rows are pinned in
/// `chapter_three_s_word_frame_is_widened_whole`.
///
/// **The delta before it: 633 → 682, item 595.** On 633 the original's chariot
/// `0/8` swung without turning, and this crate turned and deferred the
/// swing. Item 595 took `Unit::set_attack`'s pivot verdict
/// (`docs/COMBAT.md` §52): a type with a `<RESTRICTION>` pivot that bears
/// within ±45° shoots on its own heading. The swing's two rolls are
/// `Guy::set_anim+0xf2f < Unit::set_anim+0x56` and `+0xb6`, named now.
/// The value diff on the frame it moved: `0/8`'s `angle`, `heading` and
/// both figures' `g.angle` on 634 read `1431655765` on both sides (ours
/// had `991232000`), and its crew figure's `g.ox`/`g.whom` read −1 on both
/// (ours had `8`/`1`). The word's blocks, and 635's row, are pinned in
/// `chapter_three_s_word_frame_is_widened_whole`.
///
/// **The delta before it: 621 → 633, item 590.** 587 pinned 621: this crate put the
/// packed catapult `0/9` into `Unit::fight` on its birth block. Item 590
/// took `Unit::think_attack`'s packed-unit arm (`docs/COMBAT.md` §51): a
/// human's packed siege engine returns before the target search and
/// unpacks at `idle 7`. The catapult now agrees with the dump on every
/// row to the capture's end, its cast on 696 and its unpack on 776
/// included. The word's block is pinned in
/// `chapter_three_s_word_frame_is_widened_whole`.
pub(crate) const GOLDEN_WORD_CHAPTER_THREE: i64 = 900;

/// `chapter_three_s_word_frame_is_widened_whole`'s window: **run145
/// whole**, 605..899 and the `!quit` block at 901. The floor is the
/// capture's own first block, for the reason [`WIDENING_CHAPTER_TWO`]'s
/// is; the ceiling is the end, because the chariots' first rounds (651)
/// are after the word and an `AMMO` reader over a window without a round
/// in it would agree by not looking.
pub(crate) const WIDENING_CHAPTER_THREE: (i64, i64) = (605, 901);

/// **Chapter three's restage** — `chapter3b.cmd`, run146, item 587: the
/// same three unit types in two arenas, staged so that §7's minimum-range
/// and speed falsifiers can fire (neither does). **Closed at 1000, the
/// capture's end**: word, sequence and values (item 627).
///
/// **The delta: 865 → 1000, item 627** — `Object::find_nearby_target`'s
/// `local_24` (the listing `64911b`–`64918d`, `6495c2`–`64963b`): a
/// searcher in STAND_GROUND, entrenched, or an **unpacked packer** must
/// reach what it takes, and this crate read the flag the other way round,
/// as "takes anything". And `Unit::fight:1051`: a packer's chase tail
/// starts with `find_new_target`, which kills the attack and runs that
/// search again (`docs/COMBAT.md` §60). On 865 ours had spent a
/// `Unit::fight+0x9b0` on an attack its idle search took on 864, on a
/// hoplite inside the catapult's minimum, and chased away for its range;
/// the dump's holds nothing. The value diff on the frame it moved: on
/// 865–867 `0/6` holds no order on both sides at `idle` 1, 2, 2; on 868,
/// 870 and 871 it holds one `ATTACKORDER` (`in_range 0`, `new_ord 1`) on
/// `1/9`, `1/11` and `1/10`, the block after each hit, and nothing on 869
/// and 872; it stands on (888, 7992) with `orders_x` 888 throughout
/// (`chapter_three_s_catapult_after_its_reload`, 858–880). The word's
/// blocks are in `chapter_three_s_restage_is_widened_whole`.
///
/// **The delta: 792 → 865, item 617** — `Objects::find_free` skips a
/// dead number whose `hold_frames` is not zero, and `DeathObj::inc_time`
/// holds it for as long as the death object lives (`docs/COMBAT.md`
/// §59). This crate handed arena A's three hoplites the dead 6–8 on 771,
/// so their idle (`(frame + o) & 15`) reached 4 three frames late. And
/// the ground shot's scatter is named at its own two sites,
/// `Ammo::init+0xae8`/`+0xb25` (§59.5), which the sequence word met on
/// 797. The value diff on the frame it moved: on 792 the dump's and
/// ours' `1/9`–`1/11` stand on (2424, 7992), (2568, 7992) and (2472,
/// 8136) at `idle 4` with an `ATTACKORDER` (index 10), and on 790 and
/// 791 they read `idle` 3, 3, 4 and 3, 4, 4 on both sides
/// (`chapter_three_s_arena_a_hoplites_take_the_dump_s_numbers`; the
/// numbers are `chapter_three_s_restage_numbers_its_objects`). The
/// word's block is in `chapter_three_s_restage_is_widened_whole`.
///
/// **The delta: 782 → 792, item 625** — an unpacked packer's moving
/// figure asks for no walk (`Guy::move:176–181`, the listing
/// `5d9565`–`5d9581`; `docs/COMBAT.md` §58). The catapult's crew,
/// pulled round by its turn in place on 781, kept their slot, and
/// `Guy::inc_time`'s mirror copied figure 0's `TURN_LEFT` into them,
/// where this crate put them on `CHAR_WALK` and rolled the idle twice on
/// 782. The value diff on the frame it moved: on 781–785 the crew stand
/// on the dump's points (`(938, 7883)`, `(660, 7965)` on 781) and play
/// figure 0's slot on its clock (`chapter_three_s_crew_mirror_the_turn`;
/// `GUYS=2` prints no clock, so the slot is read off run44's `0/15`,
/// `a_turning_catapult_s_crew_mirror_and_never_walk`). And the round's
/// landing on 798, the point plus two scatter draws, now reads the
/// dump's (2413, 8276) (ours had (2655, 8142)). The word's block is in
/// `chapter_three_s_restage_is_widened_whole`.
///
/// **The delta: 782 → 782, item 621** — the siege arm and
/// `Unit::do_attack_ground` (`docs/COMBAT.md` §57), which the dump
/// showed on 781 as an `ATTACKGROUNDORDER` over the attack, a figure at
/// `ox −1` and a reload of 83. Built; the word did not move.
///
/// **The delta: 780 → 782, item 616** — `SpellType::cast_unpack` lights
/// the whole disc at the new line of sight (`update_seen(0)`,
/// `docs/COMBAT.md` §56). Before it, the catapult kept its packed
/// four-tile disc and its 780 search refused all three of arena A's
/// hoplites, seven tiles off, in `valid_target`'s fog test. The value
/// diff on the frame it moved: on 780 `0/6` holds an `ATTACKORDER`
/// (index 10) on the hoplite at (2472, 8136) on both sides (ours had no
/// order), and on 781 its `angle`, `heading`, the three figures'
/// `g.angle` and the crew's positions read the dump's (`1131216896`,
/// `1372003669`, `(938, 7883)`, `(660, 7965)`; ours had `1431655765`
/// and `(948, 7887)`, `(663, 7945)`). The value test is
/// `chapter_three_s_unpacked_catapult_sees_its_hoplites`; the word's
/// block is in `chapter_three_s_restage_is_widened_whole`.
///
/// **The delta: 664 → 780, item 602** — the crew swings with its leader
/// (`Guy::inc_time`'s foot, `docs/ANIM.md` §5.2), with the release
/// through the turret (`docs/COMBAT.md` §55). The value diff on the frame
/// it moved, 664: `0/7`'s and `0/9`'s rounds read `553, 13160, 378` and
/// `606, 13618, 370` on both sides (ours had `600, 13176, 182` and
/// `648, 13608, 162`); the crew's roll at `Unit::set_anim+0xb6` is gone,
/// its swing copied from figure 0. The widening's blocks, 651–652 quiet
/// and 780–781 the catapult's, are in
/// `chapter_three_s_restage_is_widened_whole`.
///
/// **The delta: 633 → 664, item 595** — the pivot (`docs/COMBAT.md`
/// §52), as on run145. The value diff on 634 is run145's shape: `0/8`
/// keeps `1431655765` on both sides (ours had `998768640`), and its crew
/// figure's aim reads −1 on both (ours had `6`/`1`).
///
/// **The chapter's word is [`GOLDEN_WORD_CHAPTER_THREE`]**, 900 on
/// run145, the capture's end. This one is pinned beside it so the
/// restage cannot fall unseen, and it is the lower of the two.
pub(crate) const GOLDEN_WORD_CHAPTER_THREE_RESTAGE: i64 = 1000;

/// `chapter_three_s_restage_is_widened_whole`'s window: run146 whole,
/// 605..999 and the `!quit` block at 1001.
pub(crate) const WIDENING_CHAPTER_THREE_RESTAGE: (i64, i64) = (605, 1001);

/// **How many height reads each replay may make on a corner this crate
/// cannot pin to the original's single**, by test name — `docs/COMBAT.md`
/// §46.3, and the `Drop` of [`crate::diff::Built`] that holds every replay
/// to it. A test not named here is pinned at **zero**, which is every
/// window the harness replays on the day of the pin: the rolled shots and
/// launch heights of every scored run land on corners above 16, whose
/// six-decimal print names one single, and on no corner a terraform has
/// rewritten. The residue the zero stands over is 2,058 of Great Lakes'
/// 58,081 corners, every one under 16 in magnitude, where two to four
/// singles print alike and [`sim::num::single::Single::from_millionths`] takes
/// the nearest — at most a few ulp, under 2e-6 of a world unit.
///
/// **Chapter seventeen's bombs** (item 770, `docs/ORDERS.md` §35.3). A
/// Bomber's round lands where `find_data_z` answers under open ground at
/// 0 to 10, on the corners the zero stands over, and its height feeds
/// one thing: the fall time, `(int)sqrtf(2(ez − sz) / GRAV_Z)`. Every one
/// of run223's 49 bombs falls from 1601–1632 and takes 17 frames with
/// `ez` one either side as well (measured, item 770's journal); 17 holds
/// for any drop in 1516–1698. So the reads are counted, and pinned.
pub(crate) const GROUND_INEXACT: &[(&str, u32)] = &[
    // Item 5515: `0/15`'s flight round the Barracks, past run1066's window.
    ("run1066_s_plane_patrols_a_point_relative_to_its_carrier", 4),
    // Item 4766: a rival's running wonder clock counts one builder more at a
    // computer's wonder site (`Sim::rival_wonders`); on recon4300-2 at
    // difficulty 4 the walk to the word, 4801 -> 5110, reads 24 inexact
    // corners (0 with the arm off, by `tools/mutate.py`). Item 5007's
    // launch and pivot rows (the bays' census 699 -> 30) move the word
    // 5230 -> 5711, and the longer walk reads 52 (the booking gate of
    // 5010, 5007 and 5011). Item 5059: a guided round chases a live target
    // off the map and its landing searches the target's own domain: the
    // word moves 5711 -> 6568, and the longer walk reads 195 (the lane
    // gate of 5059). Item 5119: a Russian Stable unit's blow on siege or
    // supply takes the Cossack 25 % (`get_damage@00644130:448`): the
    // word moves 6568 -> 7000, the recording's whole length, and the
    // longer walk reads 326 (the lane gate of 5119).
    ("recon4300_2_walks_to_its_word_at_difficulty_4", 326),
    // Item 3984: run1075 walked from the coverage pair's start with its
    // eleven staged Battleships, whose shells land on the corners the zero
    // stands over: 85 to the capture's last block 2820. Item 4159's fourth
    // residue: 85 -> 95, the four pieces' launch rows (1814, 1837, 1851,
    // 81) keep the walk with the original to 2346, and the later fight
    // lands elsewhere.
    ("run1075_s_garrison_counts_part_by_the_record", 95),
    ("run1075_s_garrison_window_is_widened_whole", 95),
    // Item 4159's third residue: the same walk to 2066, its launches'
    // frames.
    (
        "run1075_s_staged_battleships_release_on_the_original_s_frames",
        8,
    ),
    // Item 3970: chapter one hundred and twenty-six, run1541 walked to its
    // end 1100 — one inexact corner under the Chariots' and the arrows'
    // reads (three before the City's arrow struck the Temple, 804).
    (
        "chapter_one_hundred_and_twenty_six_holds_to_the_golden_word",
        1,
    ),
    (
        "chapter_one_hundred_and_twenty_six_s_window_is_widened_whole",
        1,
    ),
    // Item 3868: the fifth melee's first try, run1492 walked from run1482's
    // start with the two Airbases staged — the computers' Strategic Bombers
    // (305) drop from 1101 (chapter seventeen's corners): 6 to the word
    // 1817. Item 3873, the game whole: 48 to its last frame.
    // Item 4428: 48 -> 50, `Unit::come_out`'s `Guy::update_z` on an
    // aircraft's figure (a read the original makes at the same point).
    ("airbase_melee_first_parting", 50),
    // Item 4428: the packets' walk of the same lobby to its packet frame and
    // run1496's window, one each under the same read.
    ("airbase_melee_packets", 1),
    ("airbase_melee_run1496_s_window_is_widened_whole", 1),
    // Its closing state and its leaders' walk, run1492 to the closing block
    // 2601: 49 each; the word's window 1801..2067: 6, and 49 once item
    // 3873 made it the closing window 2501..2601. Item 4428: 49 -> 51 each,
    // and the stride 6 -> 7, under `come_out`'s `Guy::update_z`.
    ("airbase_melee_run1492_s_closing_state", 51),
    ("airbase_melee_s_leaders_are_compared_on_every_seat", 51),
    ("airbase_melee_run1492_s_word_window_is_widened_whole", 51),
    // The stride before the word, 1401..1701: 6.
    (
        "airbase_melee_run1492_s_stride_before_the_word_is_widened_whole",
        7,
    ),
    // Item 3744: the Russian Information pair's first try, run1401 walked
    // from run1400's start past the word 6153 once the siege-city arm lands
    // (`docs/AI.md` §368.1): 8 inexact corners.
    ("russian_information_pair_first_parting", 11),
    // Item 3744: its closing state, run1401 walked to the closing block
    // 6707, and the word's window 6095..6403 on run1401b: 8 each.
    ("russian_information_pair_run1401_s_closing_state", 11),
    (
        "russian_information_pair_run1401b_s_word_frame_is_widened_whole",
        11,
    ),
    // Item 3744: the closing window 6450..6707 on run1423c: 8.
    (
        "russian_information_pair_run1423c_s_closing_frame_is_widened_whole",
        11,
    ),
    // Item 3703: the Greek Medieval pair's first try, run1380 walked from
    // run1379's start to the word 5626: 1 inexact corner.
    ("greek_medieval_pair_first_parting", 1),
    // Item 3703: its closing state, run1380 walked to the closing block
    // 5943 past the word: 1 inexact corner.
    ("greek_medieval_pair_run1380_s_closing_state", 1),
    // Item 3703: its stride walk-back 101..5601 and the word's window
    // 5595..5877 on run1380b: 1 inexact corner each.
    (
        "greek_medieval_pair_the_long_s_stride_walks_back_from_the_word",
        1,
    ),
    (
        "greek_medieval_pair_run1380b_s_word_frame_is_widened_whole",
        1,
    ),
    // Item 3711: the closing window 5686..5943 on run1388.
    (
        "greek_medieval_pair_run1388_s_closing_frame_is_widened_whole",
        1,
    ),
    // Item 3702: the Mongol Medieval pair's closing state, run1378 walked
    // to its closing block 5593 past the word 2595: 2 inexact corners.
    // Item 3714 (the word closed at 5592, piece 150's rows): 7.
    ("mongol_medieval_pair_run1378_s_closing_state", 7),
    // Item 3712: the Mongol Medieval pair's first try, run1378 walked from
    // run1377's start to the word 4220 past piece 1178's bolts: 1 inexact
    // corner. Item 3714: walked to the game's last frame 5592 past piece
    // 150's rounds, 7.
    ("mongol_medieval_pair_first_parting", 7),
    // Item 3714: run1391b, the Mongol Medieval closing window 5336..5593:
    // 7 inexact corners.
    (
        "mongol_medieval_pair_run1391b_s_closing_frame_is_widened_whole",
        7,
    ),
    // Item 3709: run1386, the Mongol Medieval word 3989's window,
    // 3895..4240: 1 inexact corner.
    (
        "mongol_medieval_pair_run1386_s_word_frame_is_widened_whole",
        1,
    ),
    // Item 3698: the Persian Gunpowder pair's closing state, run1370
    // walked to its closing block 5674 past the word 1180: 2 inexact
    // corners. Item 3706 (the word at 3020): 3.
    ("persian_gunpowder_pair_run1370_s_closing_state", 3),
    // Item 3629: run1291b, the Iroquois Enlightenment word 3962's window,
    // 3956..4212: 2 inexact corners.
    // Item 3655: the Iroquois Enlightenment pair walked whole, run1290
    // along run1291 to the game's end 5128; the closing state along the
    // same walk; run1320, the closing window 4873..5129.
    ("iroquois_enlightenment_pair_first_parting", 2),
    ("iroquois_enlightenment_pair_run1291_s_closing_state", 2),
    (
        "iroquois_enlightenment_pair_run1320_s_closing_window_is_widened_whole",
        2,
    ),
    (
        "iroquois_enlightenment_pair_run1291b_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3642: run1301b, the Spanish Gunpowder word 3876's window,
    // 3861..4117: the raiding Frigate `1/29`'s rounds at the human's Farm
    // `0/2004` read 2 inexact corners.
    (
        "spanish_gunpowder_pair_run1301b_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3643: the Spanish Gunpowder pair, walked from run1286 along
    // run1287 to its new word 4859: the Frigate `1/29`'s rounds at the
    // Farm `0/2004` read 2 inexact corners, as run1301b's do. Item 3646:
    // walked to the game's end, 6128, it reads 28.
    ("spanish_gunpowder_pair_first_parting", 28),
    // Item 3646: the closing state, walked along run1287 to its closing
    // block 6129, reads the walk's 28 as `first_parting` does.
    ("spanish_gunpowder_pair_run1287_s_closing_state", 28),
    // Item 3646: run1306, the Spanish Gunpowder closing window, 5873..6129,
    // walked from run1286, reads the walk's 28.
    (
        "spanish_gunpowder_pair_run1306_s_closing_window_is_widened_whole",
        28,
    ),
    // Item 3643: run1304b, the Spanish Gunpowder word 4859's window,
    // 4853..5109, reads 8 inexact corners.
    (
        "spanish_gunpowder_pair_run1304b_s_word_frame_is_widened_whole",
        8,
    ),
    // Item 3633: the Roman Medieval pair, walked from run1274 along
    // run1275 to its new word 5971, reads 27 inexact corners.
    ("roman_medieval_pair_first_parting", 27),
    // Item 3633: run1295, the Roman Medieval word 5971's window,
    // 5833..5979, reads the same 27.
    (
        "roman_medieval_pair_run1295_s_word_frame_is_widened_whole",
        27,
    ),
    // Item 3635: the pair whole, and its closing state, run1275's block
    // 5980, reads the same 27.
    ("roman_medieval_pair_run1275_s_closing_state", 27),
    // Item 3631: run1293b, the Roman Medieval word 5582's window,
    // 5577..5833, reads 17 inexact corners.
    (
        "roman_medieval_pair_run1293b_s_word_frame_is_widened_whole",
        17,
    ),
    // Item 3630: the Mongol Gunpowder pair, walked from run1278 along
    // run1279 to its new word 4499, reads 2 inexact corners.
    ("mongol_gunpowder_pair_first_parting", 2),
    // Item 3630: run1292b's window, walked from run1278 through 4749,
    // reads the same 2 before the word and none after.
    (
        "mongol_gunpowder_pair_run1292b_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3634: run1296b's window, walked from run1278 through 5297,
    // reads the same 2.
    (
        "mongol_gunpowder_pair_run1296b_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3630: run1292c's walk back, through 4495, reads the same 2.
    ("mongol_gunpowder_pair_run1292c_walks_back_from_4499", 2),
    // Item 3636: run1298's closing window, walked from run1278 through
    // 5400, reads the same 2; and the closing state, run1279's block
    // 5400: 2.
    ("mongol_gunpowder_pair_run1279_s_closing_state", 2),
    (
        "mongol_gunpowder_pair_run1298_s_closing_window_is_widened_whole",
        2,
    ),
    // Item 3619: the Dutch Medieval pair's first try, walked from run1272
    // along run1273, reads 9 inexact corners.
    ("dutch_medieval_pair_first_parting", 9),
    // And run1273's stride walked back from it, 101..7001: 9.
    (
        "dutch_medieval_pair_the_long_s_stride_walks_back_from_7063",
        9,
    ),
    // And run1273b, the word 7063's window, 7057..7096: 9.
    (
        "dutch_medieval_pair_run1273b_s_word_frame_is_widened_whole",
        9,
    ),
    // Item 3621: and the closing state, run1273's block 7096: 9.
    ("dutch_medieval_pair_run1273_s_closing_state", 9),
    // Item 3602: the Japanese Ancient pair's first try, walked from
    // run1251 along run1252, reads 7 inexact corners; item 3610's walk,
    // past 4934 with piece 1176's bays, reads 43.
    ("japanese_ancient_pair_first_parting", 43),
    // And run1252's stride walked back from it, 101..4901: 5.
    (
        "japanese_ancient_pair_the_long_s_stride_walks_back_from_4934",
        5,
    ),
    // And run1252b's window over 4928..5184, the word 4934's: 20.
    (
        "japanese_ancient_pair_run1252b_s_word_frame_is_widened_whole",
        20,
    ),
    // Item 3610: run1264's gap window over 4895..4940: 8.
    ("japanese_ancient_pair_run1264_s_gap_is_widened_whole", 8),
    // And the closing state, walked to run1252's block 6127: 43; and
    // run1264c's closing window over 5871..6127: 43.
    ("japanese_ancient_pair_run1252_s_closing_state", 43),
    (
        "japanese_ancient_pair_run1264c_s_closing_frame_is_widened_whole",
        43,
    ),
    // Item 3587: run1234b's window over 4177..4433, the Maya Ancient
    // pair's word 4182, reads 3 inexact corners.
    (
        "maya_ancient_pair_run1234b_s_word_frame_is_widened_whole",
        3,
    ),
    // Item 3599: the Maya Ancient pair's walk to the word 4429 — the
    // Balamob Slingers' stones leave from piece 38's bays — reads 1.
    // Item 3600: 51, the walk whole to 5935 — the Bowmen's arrows leave
    // from piece 824's bays — and its closing state, a block on, 52.
    ("maya_ancient_pair_first_parting", 51),
    ("maya_ancient_pair_run1234_s_closing_state", 52),
    // And run1248's closing window, 5680..5936 (item 3600): 52.
    (
        "maya_ancient_pair_run1248_s_closing_frame_is_widened_whole",
        52,
    ),
    // Item 3585: run1230b's window over 5956..6212, the Egyptian
    // Classical pair's word 5961, reads 3 inexact corners.
    (
        "egyptian_classical_pair_run1230b_s_word_frame_is_widened_whole",
        3,
    ),
    // Item 3591: the Bantu Ancient pair's walk to the word 5322 — the
    // Umpakati's javelins leave from their bays now — reads 3 inexact
    // corners. Item 3592: 13, the walk to 5523 — the Archers' arrows
    // leave from piece 473's bays. Item 3593: 143, the walk whole to
    // 6210 — a rolled round's aim is its target's own clamped `z`.
    ("bantu_ancient_pair_first_parting", 143),
    // And its closing state and run1240's closing window, 5955..6211
    // (item 3593): the same walk to the end, 143.
    ("bantu_ancient_pair_run1206_s_closing_state", 143),
    (
        "bantu_ancient_pair_run1240_s_closing_frame_is_widened_whole",
        143,
    ),
    // And run1238d's window over 5316..5572, the word 5322's (item 3591):
    // 16. Item 3592: 33, the Archers' arrows from piece 473's bays.
    (
        "bantu_ancient_pair_run1238d_s_word_frame_is_widened_whole",
        33,
    ),
    // Item 3589: the Bantu Ancient pair's word 5072, run1236b's window
    // over 5066..5322 walked from run1205, reads 6 inexact corners.
    (
        "bantu_ancient_pair_run1236b_s_word_frame_is_widened_whole",
        6,
    ),
    // Item 3578: the Korean pair walked whole, past 4350 to its last
    // frame 5639, reads 181 inexact corners.
    ("korean_ancient_pair_first_parting", 181),
    ("run1200_korean_ancient_pair_closing_state", 181),
    (
        "korean_ancient_pair_run1200_s_closing_frame_is_widened_whole",
        181,
    ),
    // Item 3559: run1200b's window over 4345..4601, walked from run1199's
    // start past 4350, reads 13 inexact corners (the first parting's walk,
    // to 4350, reads none); item 3578, with the Korean bays, 16.
    (
        "korean_ancient_pair_run1200b_s_word_frame_is_widened_whole",
        16,
    ),
    // Item 3524: the Russian pair walked past 4207 to its word 5651 reads
    // 91 inexact corners; item 3527, whole to its last frame 5841, 131,
    // and its closing walk the same 131.
    ("russian_modern_pair_first_parting", 132),
    ("run1149_russian_modern_pair_closing_state", 132),
    // Item 3527: run1149's own hundredths over the gap 4349..5644 read 81.
    (
        "russian_modern_pair_run1149_s_gap_before_5651_is_widened_whole",
        82,
    ),
    // And run1170's window past the word 5651, to the game's last frame:
    // 131 reads.
    (
        "russian_modern_pair_run1170_s_word_frame_is_widened_whole",
        132,
    ),
    // Item 2627: run874, the Helicopter's flight to a Barracks reads eight
    // inexact corners, in the walk and in the widening alike.
    ("chapter_seventy_eight_holds_to_the_golden_word", 8),
    ("chapter_seventy_eight_s_word_frame_is_widened_whole", 8),
    // Item 2649: run875, the Biplane's strike on a Barracks reads one inexact
    // corner, in the walk and in the widening alike.
    ("chapter_seventy_nine_holds_to_the_golden_word", 1),
    ("chapter_seventy_nine_s_word_frame_is_widened_whole", 1),
    // Item 3967: run1538, two Helicopters born and patrolled read their
    // birth climbs and their flights' corners — fourteen in the walk to
    // 1000, thirteen in the widening to its block 1000.
    (
        "chapter_one_hundred_and_twenty_three_holds_to_the_golden_word",
        14,
    ),
    (
        "chapter_one_hundred_and_twenty_three_s_window_is_widened_whole",
        13,
    ),
    // The coverage pair's run715 (item 1605): four reads in the replay's
    // diverged tail past the word 2969 — `coverage_pair_first_parting`,
    // which walks to the word, reads none.
    ("run715_s_word_frame_is_widened_whole", 11),
    // And run716 (item 1614): fourteen reads in its window, the replay
    // past the word 3142 — `coverage_pair_first_parting` read none until
    // item 1625 walked it through the window to 3395 (below). Item 3804:
    // fifteen — a helicopter born in the window reads the ground for its
    // birth climb (`Unit::init`'s `set_new_location(·, 1, 1)`).
    ("run716_s_word_frame_is_widened_whole", 25),
    // And run721 (item 1625): 149 reads in its window, the replay past
    // the word 3395 (pinned at 148, it fails).
    ("run721_s_word_frame_is_widened_whole", 149),
    // And run754 (item 1668): 111 reads in its window, the replay past the
    // word 3843 (pinned at 110, it fails).
    ("run754_s_word_frame_is_widened_whole", 111),
    // Great Sahara in the coverage lobby (item 1583): the nuke the silo
    // launches on 1983 flies over run702's ground; five reads of a corner
    // that is not known to be the original's single, in the flight to the
    // strike. The strike's fall time reads the height as the bomb's does.
    ("run702_s_word_frame_is_widened_whole", 5),
    // The same lobby's run718 window (item 1611): six reads of the corners
    // the nuke's flight and the strike cross.
    ("run718_s_word_frame_is_widened_whole", 6),
    // And run766's (item 1697): ten reads in the word 2640's window.
    ("run766_s_word_frame_is_widened_whole", 10),
    ("run767_s_word_frame_is_widened_whole", 81),
    ("run790_s_word_frame_is_widened_whole", 756),
    // run817 (item 2055): the word 4266's window to the game's end.
    ("run817_s_word_frame_is_widened_whole", 1013),
    // The successor pair walked to its word 2207 (item 1744): four reads.
    // Item 2077: 113 -> 516, the walk past 3835 to the word 4238.
    // Item 2088: 516 -> 524, past 4238.
    // Item 2175: 656 -> 688, the walk past 4353 to the word 4603.
    // Item 2193: 688 -> 873, the walk past 4603 to the word 4637.
    // Item 2229: 873 -> 877, the walk past 4637 to the word 4671.
    // Item 2259: 877 -> 923, the walk past 4671 to the word 4946.
    ("mongol_pair_first_parting", 923),
    // The Japanese Industrial pair (item 3523): the Dreadnought's rounds
    // leave from its turrets now, and the missed rounds' arc step reads two
    // corners not known to be the original's single on the walk to the
    // word 3816, (4497, 9547) on 3771 and (4533, 9315) on 3772.
    ("japanese_industrial_pair_first_parting", 2),
    // The Lakota Medieval pair (item 3588): the Eagle Feather Horse's
    // rounds leave through its pivot now, the walk runs to the game's end,
    // and a round's arc step reads two corners not known to be the
    // original's single, (4292, 8067) on 4191 and (4230, 8020) on 4192.
    ("lakota_medieval_pair_first_parting", 2),
    (
        "lakota_medieval_pair_run1204b_s_word_frame_is_widened_whole",
        2,
    ),
    ("run1204_lakota_medieval_pair_closing_state", 2),
    (
        "lakota_medieval_pair_run1235c_s_closing_frame_is_widened_whole",
        2,
    ),
    // The first late-age pair (item 3506): the Germans at All
    // Technologies, East Indies, walked from run1144 to the game's end on
    // run1145b; its closing state walks the same.
    ("german_alltech_pair_first_parting", 1598),
    ("run1145b_german_alltech_pair_closing_state", 1598),
    // And run1145c (item 3506): the pair's last blocks, 4169..4176.
    ("run1145c_s_closing_frame_is_widened_whole", 1598),
    // The peace pair walked to its word (item 2423): 858 reads in the walk
    // past 3479 to the word 4544, where it read none before.
    // Item 2460: 858 -> 1080, the walk past 4544 to the word 4859.
    // Item 2491: 1080 -> 1441, the walk past 4859 to the word 5036.
    // Item 2526: 1441 -> 1575, the walk past 5036 to the word 5135.
    // Item 2554: 1575 -> 1653, the walk past 5135 to the word 5225.
    // Item 2609: 1653 -> 1672, the crash rounds' ground reads (their
    // landing's `ez` and each frame's fall) and the walk past 5225 to the
    // word 5315.
    // Item 2638: 1672 -> 1678, the walk past 5315 to the word 5407.
    // Item 2780: 1678 -> 1864, the walk past 5564 to the word 5982.
    // Item 2779: 1864 -> 1870, the walk past 5982 to the word 5985.
    // Item 2808: 1870 -> 2227, the walk past 5985 to the word 6452.
    // Item 2825: 2227 -> 2341, the walk past 6452 to the word 6808.
    ("lakota_pair_first_parting", 2341),
    // And run855 (item 2423): the word 4544's window, 1122 reads.
    ("run855_s_word_frame_is_widened_whole", 1122),
    // And run861 (item 2460): the word 4859's window, 1552 reads; 1553
    // with item 2491's President arm.
    ("run861_s_word_frame_is_widened_whole", 1553),
    // And run866 (item 2554): the word 5135's window, 1673 reads; 1678
    // with item 2609's crash rounds reading the ground.
    ("run866_s_word_frame_is_widened_whole", 1678),
    // And run867 (item 2677): the word 5407's window, 1699 reads.
    ("run867_s_word_frame_is_widened_whole", 1699),
    // And run879 (item 2779): the word 5982's window, 2222 reads.
    ("run879_s_word_frame_is_widened_whole", 2222),
    // And run881 (item 2825): the word 6452's window, 2335 reads.
    ("run881_s_word_frame_is_widened_whole", 2335),
    // And run882 (item 2845): the word 6808's window, 2341 reads.
    ("run882_s_word_frame_is_widened_whole", 2341),
    // And run883 (item 2864): the word 6821's window and the closing
    // block, 2341 reads; its closing state walks the same.
    ("run883_s_closing_frame_is_widened_whole", 2341),
    ("run883_lakota_pair_closing_state", 2341),
    // And its closing state (item 2293): the same walk to the closing block.
    ("run775_mongol_pair_closing_state", 923),
    // run844 (item 2293): the pair's last blocks, 4940..5057.
    ("run844_s_closing_frame_is_widened_whole", 923),
    // Great Sahara in the successor pair's lobby (item 2107): its walk.
    // Item 2107: 193 -> 204, the walk past 2995 to the game's end.
    ("sahara_mongol_first_parting", 204),
    // And run834 (item 2107): the word 2995's window to the closing block.
    ("run834_s_word_frame_is_widened_whole", 204),
    ("run831_sahara_mongol_closing_state", 204),
    ("run780_s_word_frame_is_widened_whole", 8),
    ("run788_s_word_frame_is_widened_whole", 8),
    ("run799_s_word_frame_is_widened_whole", 8),
    // run809 (item 2001): the word 3632's window, 181 reads.
    ("run809_s_word_frame_is_widened_whole", 181),
    // run820 (item 2088): the word 4238's window, 765 reads.
    ("run820_s_word_frame_is_widened_whole", 765),
    // run838 (item 2193): the word 4603's window, 897 reads.
    ("run838_s_word_frame_is_widened_whole", 897),
    // The same lobby walked to the word (items 1584, 1585): the nuke's
    // flight reads the five corners run702's window does.
    // Item 1726: the walk now reaches the word 3182, past the nuke's
    // flight (10 reads) into the tail the replay keeps running.
    // Item 1870: the walk reaches the word 3767 (the nuke embargo and the
    // fort escalation moved it 3182 → 3767): 433 reads, 352 more.
    // Item 1937: the walk reaches the word 3825 (3805 → 3825): 514 reads, 40 more.
    // Item 1999: a bordering city's Fort is scored ten times over, and the
    // walk's count reaches 4267 (sequence 3985): 975 reads, 461 more.
    // Item 2055: `get_final_loc` from the ring's bottom, and the walk reaches
    // the game's last frame, 4340: 1012 reads, 37 more.
    ("sahara_coverage_first_parting", 1012),
    // And its closing state, walked to block 4341 (item 2055).
    ("run676_sahara_coverage_closing_state", 1013),
    // Chapter fifty (item 1404): the Stockades' arrows over run577's ground.
    ("chapter_fifty_holds_to_the_golden_word", 7),
    ("chapter_fifty_s_word_frame_is_widened_whole", 7),
    // East Indies' long walk past the word 16179 (item 1401): 25 reads of
    // a non-exact corner in the diverged tail to the endpoint, which the
    // decoy's refused cast had kept out of the walk until 16160.
    ("run346_is_east_indies_at_toughest_and_its_word_holds", 25),
    ("run413_s_and_run415_s_fog_grids_are_ours", 25),
    // Chapter forty-three (item 1223): the Chariot's three shots at the
    // who=1 Citizen from (15384, 31224), 1419, 1445 and 1469.
    ("chapter_forty_three_holds_to_the_golden_word", 3),
    ("chapter_forty_three_s_word_frame_is_widened_whole", 3),
    // Chapter forty-six (item 1278) is chapter forty-three's cast: the same
    // three shots at the who=1 Citizen X.
    ("chapter_forty_six_holds_to_the_golden_word", 3),
    ("chapter_forty_six_s_word_frame_is_widened_whole", 3),
    // Chapter forty-one (item 1182): the Biplane's two EXITs from its
    // Airbase on the computer's sorties, 808 and 1470, each a read of the
    // ground under the base's point.
    ("chapter_forty_one_holds_to_the_golden_word", 2),
    ("chapter_forty_one_s_word_frame_is_widened_whole", 2),
    ("chapter_seventeen_holds_to_the_golden_word", 34),
    // Item 3911: run1505's twin, chapter seventeen's lobby to 1100.
    ("chapter_seventeen_air_holds_to_the_golden_word", 23),
    ("chapter_seventeen_air_s_window_is_widened_whole", 23),
    // And run1505b's twin, to 1060: the attack-ground Bomber's bombs on
    // the Barracks' point from 863 read four corners more.
    ("chapter_seventeen_airground_holds_to_the_golden_word", 27),
    ("chapter_seventeen_airground_s_window_is_widened_whole", 27),
    // Item 3990: chapter one hundred and thirty-two, run1548 walked to
    // 1400 — chapter seventeen's Bombers on the Barracks before their
    // homes are razed.
    (
        "chapter_one_hundred_and_thirty_two_holds_to_the_golden_word",
        40,
    ),
    (
        "chapter_one_hundred_and_thirty_two_s_window_is_widened_whole",
        40,
    ),
    // Item 3991: chapter one hundred and thirty-four, run1549 walked to
    // 1400 — chapter seventeen's Bombers on the Barracks again.
    (
        "chapter_one_hundred_and_thirty_four_holds_to_the_golden_word",
        33,
    ),
    (
        "chapter_one_hundred_and_thirty_four_s_window_is_widened_whole",
        33,
    ),
    ("chapter_seventeen_s_word_frame_is_widened_whole", 34),
    ("run235_s_bombs_are_the_original_s_record_for_record", 34),
    // Chapter twenty-two is chapter seventeen's game with the Fighter
    // launched: the pair's same 49 bombs, and the launch's one read of
    // the ground under the Airbase's point, (11616, 13920), the EXIT's
    // `find_data_z` (item 836).
    ("chapter_twenty_two_holds_to_the_golden_word", 35),
    ("chapter_twenty_two_s_word_frame_is_widened_whole", 35),
    // Item 3968: run1539, chapter twenty-two's game to 1000 — the same
    // Fighter's and Bombers' launch heights, 27 of twenty-two's 35 by 1000.
    (
        "chapter_one_hundred_and_twenty_four_holds_to_the_golden_word",
        27,
    ),
    (
        "chapter_one_hundred_and_twenty_four_s_window_is_widened_whole",
        27,
    ),
    ("run265_s_launch_is_the_original_s_field_for_field", 35),
    ("run265_s_rounds_are_the_original_s_record_for_record", 35),
    // Chapter twenty-three is chapter twenty-two's game to 1840 (item
    // 867): the same 35, and nothing past 1500 flies.
    ("chapter_twenty_three_holds_to_the_golden_word", 35),
    ("chapter_twenty_three_s_word_frame_is_widened_whole", 35),
    // Chapter twenty-nine is chapter twenty-two's game to 2070 with no
    // toggle (item 915): the same 35, one EXIT read for each of the three
    // relaunches (1585, 1789, 1813). The first walk read 39: the fourth
    // was the Biplane's EXIT on 1746, which the built arm keeps inside.
    ("chapter_twenty_nine_holds_to_the_golden_word", 38),
    ("chapter_twenty_nine_s_word_frame_is_widened_whole", 38),
    // Chapter thirty-two is chapter twenty-nine's game with three gather
    // points on the Airbase (item 947): the first walk read its 38; the
    // built arm launches the Biplane on 1747, one EXIT read more.
    ("chapter_thirty_two_holds_to_the_golden_word", 39),
    ("chapter_thirty_two_s_word_frame_is_widened_whole", 39),
    // Chapter thirty-three is chapter thirty-two's game to 2360 and five
    // presses on the Airbase after it (item 976): the first walk reads 43,
    // and the built arms 43 (pinned at 42, it fails).
    ("chapter_thirty_three_holds_to_the_golden_word", 43),
    ("chapter_thirty_three_s_word_frame_is_widened_whole", 43),
    // Chapter one hundred and nine is chapter thirty-three's game to its
    // 2280 launch patrol, then a recall and a scramble on the Airbase
    // (item 3912): the walk reads 34 (pinned at 33, it fails).
    ("chapter_one_hundred_and_nine_holds_to_the_golden_word", 34),
    ("chapter_one_hundred_and_nine_s_window_is_widened_whole", 34),
    // Chapter thirty-four is chapter thirty-three's game to its Barracks
    // and nine presses after it (item 1009): the first walk reads 43, and
    // the built arms 43 (pinned at 42, it fails).
    ("chapter_thirty_four_holds_to_the_golden_word", 43),
    ("chapter_thirty_four_s_word_frame_is_widened_whole", 43),
    // Chapter thirty-five is chapter thirty-four's game to its second
    // Airbase and a Missile Silo and twelve lines after it (item 1019):
    // the first walk reads 39, and the built arms 39 (pinned at 38, it
    // fails). **40 with the V2's round** (item 1050): `Ammo::init`'s
    // `find_data_z` at its point, one read more (pinned at 39, it fails).
    ("chapter_thirty_five_holds_to_the_golden_word", 40),
    ("chapter_thirty_five_s_word_frame_is_widened_whole", 40),
    // The V2's launch, field for field (item 1050): run371 to 2703, the
    // round's read included.
    (
        "chapter_thirty_five_s_v2_is_counted_out_and_fired_field_for_field",
        40,
    ),
    // The V2's blast, field for field (item 1077): run371 to 2822, the
    // same reads as the walk to there.
    (
        "chapter_thirty_five_s_v2_blast_is_compared_field_for_field",
        40,
    ),
    // Chapter thirty-six is chapter thirty-five's game whole and twelve
    // lines after it (item 1078): the first walk reads 40 (pinned at 39,
    // it fails).
    ("chapter_thirty_six_holds_to_the_golden_word", 40),
    ("chapter_thirty_six_s_word_frame_is_widened_whole", 40),
    // Chapter thirty-seven (item 1091): one read, the nuke's round's `ez`
    // at ground zero (pinned at 0, it fails).
    ("chapter_thirty_seven_holds_to_the_golden_word", 1),
    ("chapter_thirty_seven_s_word_frame_is_widened_whole", 1),
    (
        "chapter_thirty_seven_s_nuke_is_launched_and_fired_field_for_field",
        1,
    ),
    // Chapter thirty-eight (item 1102): the two Bombers' bombs on T and R,
    // chapter seventeen's reads on other ground (pinned at 40, it fails).
    // Item 1131: 44, the Bombers' strikes held on T to their deaths (pinned
    // at 43, it fails). Item 2609: 51, the two crash rounds' landing and
    // each frame of their fall.
    ("chapter_thirty_eight_holds_to_the_golden_word", 51),
    ("chapter_thirty_eight_s_word_frame_is_widened_whole", 51),
    // Item 1117's word block stops at 780, before the bombs: one read, by
    // 780 (pinned at 0, it fails).
    (
        "chapter_thirty_eight_s_battery_is_short_of_its_aim_on_the_word_s_block",
        1,
    ),
    // Item 1113's squad test walks run404 whole to its last block but
    // one, the Bombers' bombs with it: 31 reads (pinned at 0, it fails);
    // 44 with item 1131's strikes held on T (pinned at 43, it fails); 51
    // with item 2609's crash rounds.
    (
        "chapter_thirty_eight_s_squad_stands_on_its_points_and_packs_on_its_phase",
        51,
    ),
    // Chapter forty-eight (item 1358): the Bomber's four passes on T, on
    // run551's ground: 32 reads (pinned at 31, it fails).
    ("chapter_forty_eight_holds_to_the_golden_word", 32),
    ("chapter_forty_eight_s_word_frame_is_widened_whole", 32),
    // The coverage pair's ICBM (item 1591): `1/42`'s round's `ez` at
    // Napata's point (6240, 7008) on 1600, launched by the computer's silo
    // strike, and the walk past the blast to the word 1960 (pinned at one
    // under each, it fails). Item 1625's walk to the word 3395 crosses
    // run716's window and reads its corners too: 17 (pinned at 16, it
    // fails).
    // Item 1634: 17 through frame 3395, then one each on newly reached
    // frames 3396 and 3397; measured before the bound changed.
    // Item 1647 extends the prefix to 3439: 48 reads, measured while
    // the old bound was still 19. Ground-height exactness remains debt.
    // Item 1648 extends the prefix to 3585: 97 reads; item 1666 to 3587: 99; item 1667 to 3614: 110.
    // Item 1700 extends the prefix to 4425: 411 reads.
    ("coverage_pair_first_parting", 512),
    ("run652_coverage_pair_closing_state", 513),
    ("run763_s_closing_frame_is_widened_whole", 514),
    ("run762_s_word_frame_is_widened_whole", 456),
    ("run710_s_word_frame_is_widened_whole", 6),
    ("run711_s_word_frame_is_widened_whole", 8),
    // And run714's, which walks past it to the word 2288 (item 1598).
    ("run714_s_word_frame_is_widened_whole", 9),
    // The coverage driver walks run710's and run711's windows: run710's
    // three reads, and run711's four (item 1591; pinned at 3, run711's
    // walk fails). Item 1583 (the third map's run702, whose nuke reads five
    // corners of its own over 1979..2235): five, and the driver's. Item
    // 1611 put run718's window in the driver: six, as that window's own.
    // Item 1614 put run716's window in the compared pin: fourteen, as
    // that window's own. Item 1625 put run721's: 149, as that window's own.
    // Item 1700 put run762's: 456, as that window's own. Item 1719's run763
    // closing window: 514, as that window's own. Item 2055's run817 window,
    // once the formation's reverse is built: 1013, as run817's own walk.
    // Item 2423's run855 window: 1122, as that window's own. Item 2460's
    // run861 window: 1552, as that window's own; 1553 with item 2491's
    // President arm, as that window's own. Item 2554's run866 window: 1673,
    // as that window's own; 1678 with item 2609's crash round, as run866's
    // own walk. Item 2677's run867 window: 1699, as that window's own.
    // Item 2779's run879 window: 2222, as that window's own. Item 2825's
    // run881 window: 2335, as that window's own. Item 2845's run882
    // window: 2341, as that window's own. Item 3510's run1153c window: 5
    // more, as that window's own.
    (
        "every_parsed_field_is_compared_by_the_instrument_or_pinned",
        2346,
    ),
    // Item 5780: the same windows by their widenings' rows, and walked where
    // there is none.
    (
        "every_parsed_field_is_compared_by_a_widening_or_pinned",
        2346,
    ),
    // Item 3510: the Japanese Industrial pair's run1153c window (3668..3924)
    // reads five inexact corners.
    (
        "japanese_industrial_pair_run1153c_s_word_frame_is_widened_whole",
        5,
    ),
    // Item 3525: the Japanese Industrial pair's run1171 window (4338..4548)
    // reads two inexact corners.
    (
        "japanese_industrial_pair_run1171_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3539: the pair's closing walk, run1153 to block 4548, reads the
    // same two.
    ("run1153_japanese_industrial_pair_closing_state", 2),
    // Item 3740: the Egyptian Information pair's first parting, run1399
    // walked to the word 3519, once piece 54's rounds leave their bays.
    ("egyptian_information_pair_first_parting", 1),
    // Item 3720: the Egyptian Information pair's closing walk, run1399
    // from run1398's start to the closing block 3798, past the word 3244.
    ("egyptian_information_pair_run1399_s_closing_state", 6),
    // Item 3720: the word's window, run1399b walked from run1398's start
    // over 3195..3494, past the word 3244: the same six.
    (
        "egyptian_information_pair_run1399b_s_word_frame_is_widened_whole",
        6,
    ),
    // Item 3743: the word 3519's window, run1421 walked from run1398's
    // start over 3495..3770.
    (
        "egyptian_information_pair_run1421_s_word_frame_is_widened_whole",
        1,
    ),
    // Item 3743: the closing window, run1421b walked from run1398's start
    // over 3765..3798.
    (
        "egyptian_information_pair_run1421b_s_closing_frame_is_widened_whole",
        1,
    ),
    // Loop 3728: the correction audit's replays (`diff::audit`), each pair's
    // long walked from its start to the closing record with the audit on.
    ("bantu_ancient_pair_corrections_change_nothing", 143),
    // Item 3804: +1 — a helicopter born on the walk reads the ground for its birth climb.
    ("coverage_pair_corrections_change_nothing", 239),
    ("dutch_medieval_pair_corrections_change_nothing", 9),
    ("german_alltech_pair_corrections_change_nothing", 1598),
    ("greek_medieval_pair_corrections_change_nothing", 1),
    ("iroquois_enlightenment_pair_corrections_change_nothing", 2),
    ("japanese_ancient_pair_corrections_change_nothing", 43),
    ("japanese_industrial_pair_corrections_change_nothing", 2),
    ("korean_ancient_pair_corrections_change_nothing", 181),
    ("lakota_medieval_pair_corrections_change_nothing", 2),
    // Item 3804: +1 — a helicopter born on the walk reads the ground for its birth climb.
    ("lakota_pair_corrections_change_nothing", 600),
    ("maya_ancient_pair_corrections_change_nothing", 52),
    ("mongol_gunpowder_pair_corrections_change_nothing", 2),
    // Item 3804: +2 — a helicopter born on the walk reads the ground for its birth climb.
    ("mongol_pair_corrections_change_nothing", 219),
    ("roman_medieval_pair_corrections_change_nothing", 27),
    ("russian_modern_pair_corrections_change_nothing", 132),
    ("spanish_gunpowder_pair_corrections_change_nothing", 28),
    // Item 3775: the seventeen whole late-age pairs joined the audit; each
    // count is its own closing walk's.
    ("aztec_modern_pair_corrections_change_nothing", 2),
    ("bantu_modern_pair_corrections_change_nothing", 8),
    ("british_modern_pair_corrections_change_nothing", 11),
    ("egyptian_information_pair_corrections_change_nothing", 1),
    ("mongol_medieval_pair_corrections_change_nothing", 7),
    ("russian_information_pair_corrections_change_nothing", 11),
    // Item 3723: the Bantu Modern pair's closing walk, run1405 from
    // run1404's start to the closing block 4396, past the word 3410.
    ("bantu_modern_pair_run1405_s_closing_state", 8),
    // Item 3746: run1425's window walks to the same closing block, 4295
    // through 4395 — the same eight corners.
    ("bantu_modern_pair_run1425_s_word_frame_is_widened_whole", 8),
    // Item 3748: the pair whole, its first parting walks to the game's
    // end over the same eight corners.
    ("bantu_modern_pair_first_parting", 8),
    // Item 3750: the Aztec Modern pair's first walk, run1429 from run1428's
    // start to the word 3313. Item 3766: the pair whole, its first
    // parting walks to the game's end over the window's two corners.
    ("aztec_modern_pair_first_parting", 2),
    // Item 3750: run1429b's window walks from run1428's start to the
    // closing block 3390, past the word 3313.
    (
        "aztec_modern_pair_run1429b_s_word_frame_is_widened_whole",
        2,
    ),
    // Item 3750: the closing walk, run1429 from run1428's start to the
    // closing block 3390, past the word 3313.
    ("aztec_modern_pair_run1429_s_closing_state", 2),
    // Item 4020: the free runner on the same pair — its own replay and,
    // in the scene test, the harness's beside it — reads the pair's two.
    ("the_free_run_s_scenes_are_the_harness_s", 2),
    (
        "m_is_counted_from_the_free_run_and_agrees_with_the_lobby_s_dumps",
        2,
    ),
    ("clock_the_free_runner", 2),
    ("clock_the_harness", 2),
    // Item 4026: the draw list's walk of the same pair.
    ("the_draw_list_s_frames_are_in_register", 2),
    ("clock_the_draw_list", 2),
    // Item 4035: the draw list's buildings, the same walk.
    ("the_draw_list_s_buildings_are_in_register", 2),
    // Item 3752: the British Modern pair's first walk, run1433 from
    // run1432's start.
    ("british_modern_pair_first_parting", 11),
    // Item 3752: the stride's walk and the closing walk, run1433 from
    // run1432's start to the closing block 3794 — the same corners.
    ("british_modern_pair_the_long_s_stride_is_widened", 11),
    ("british_modern_pair_run1433_s_closing_state", 11),
    // Item 3752: run1433b's window walks from run1432's start to the
    // closing block 3794 — the same corners.
    (
        "british_modern_pair_run1433b_s_closing_frame_is_widened_whole",
        11,
    ),
    // Item 4188: each word's walk to its last packet's frame
    // (`diff::checksum_lines::packets`) — the corners its own word's walk
    // meets on the way, counted to that frame.
    ("aztec_modern_pair_packets", 1),
    ("iroquois_enlightenment_pair_packets", 2),
    ("japanese_ancient_pair_packets", 6),
    ("lakota_pair_packets", 584),
    ("mongol_gunpowder_pair_packets", 2),
    ("mongol_medieval_pair_packets", 1),
    ("mongol_pair_packets", 138),
    // Item 4428: `Unit::come_out`'s `Guy::update_z` on an aircraft's figure
    // reads the ground at the spot, as the original does; these walks touch
    // an inexact corner under it where none was read before. Twenty-six rows
    // above grew under the same read (one to thirteen each); their comments
    // keep the counts they were pinned at.
    ("chinese_modern_pair_corrections_change_nothing", 2),
    ("chinese_modern_pair_first_parting", 2),
    ("chinese_modern_pair_run1431_s_closing_state", 2),
    (
        "chinese_modern_pair_run1431b_s_closing_frame_is_widened_whole",
        2,
    ),
    ("chinese_modern_pair_the_long_s_stride_is_widened", 2),
    ("roman_modern_pair_corrections_change_nothing", 3),
    ("roman_modern_pair_first_parting", 3),
    ("roman_modern_pair_run1444_s_closing_state", 3),
    (
        "roman_modern_pair_run1444b_s_closing_frame_is_widened_whole",
        3,
    ),
    ("roman_modern_pair_the_long_s_stride_is_widened", 3),
    // 2 -> 4 (item 5213, RECGAME §93): a killing blow's Citizen holds its
    // place in its city's bell, so a different set of Citizens garrisons
    // and the walk's word moves 5704 -> 6080; the two new reads are
    // `come_out`'s on 6012, on the newly agreeing stretch, at (24312, 39480)
    // and (24288, 38496). Those of 5548 and 5554 stand. 4 -> 58 (item 5547,
    // LEADERS §8.7): the walk goes 6080 -> 6600, the trace's end, and the 54
    // new reads are all on that stretch, whose every draw agrees.
    ("run1646_walks_to_its_word_at_difficulty_4", 58),
    ("russian_information_pair_run1423_s_gap_is_widened_whole", 3),
    (
        "russian_information_pair_run1423b_s_gap_is_widened_whole",
        3,
    ),
    (
        "russian_information_pair_the_long_s_stride_walks_back_from_the_word",
        3,
    ),
    (
        "russian_modern_pair_run1161b_s_word_frame_is_widened_whole",
        1,
    ),
    ("russian_modern_pair_run1162_s_gap_is_widened_whole", 1),
    (
        "russian_modern_pair_run1166b_s_word_frame_is_widened_whole",
        1,
    ),
    ("russian_modern_pair_run1168_s_gap_is_widened_whole", 1),
    (
        "russian_modern_pair_s_road_search_on_4207_holds_node_for_node",
        1,
    ),
    ("spanish_modern_pair_corrections_change_nothing", 1),
    ("spanish_modern_pair_first_parting", 1),
    ("spanish_modern_pair_run1395_s_closing_state", 1),
    (
        "spanish_modern_pair_run1395b_s_word_frame_is_widened_whole",
        1,
    ),
    ("spanish_modern_pair_run1395c_walks_the_state_back", 1),
    (
        "spanish_modern_pair_run1415_s_word_frame_is_widened_whole",
        1,
    ),
    (
        "spanish_modern_pair_the_long_s_stride_walks_back_from_the_word",
        1,
    ),
    ("turkish_information_pair_corrections_change_nothing", 5),
    ("turkish_information_pair_first_parting", 5),
    ("turkish_information_pair_run1446_s_closing_state", 5),
    (
        "turkish_information_pair_run1446b_s_word_frame_is_widened_whole",
        1,
    ),
    (
        "turkish_information_pair_run1452_s_word_frame_is_widened_whole",
        3,
    ),
    (
        "turkish_information_pair_run1454_s_closing_frame_is_widened_whole",
        5,
    ),
    (
        "turkish_information_pair_the_long_s_stride_walks_back_from_the_word",
        2,
    ),
];

/// **Every pinned word names the test that widened its frame whole, or
/// the open item that will** (`docs/DECISIONS.md` 43). A word is the frame
/// the draw stream parts; its widening is `compare` over every dumped
/// record on that frame and its neighbours, and it is the **first** item
/// on a new word. Item 415 pinned 616 and read a value diff at 622
/// instead; five items then chased a mechanism that the whole-cast
/// widening at 616 (item 441) retired in one probe — while 9510's
/// widening ran first (item 408) and that chain converged on a measured
/// defect. `floors::the_widening_behind_each_pinned_word_exists` reads
/// this table: a named test must be a `fn` under `crates/rondata/src/
/// diff/`, and a `None` must name an item that is open in `docs/QUEUE.md`
/// or parked in `docs/audit/parked-archive.md`. The last column is the item — the one
/// that landed the widening, or the one that owes it.
/// The block window `run100_s_word_block_is_every_record_the_dump_carries`
/// walks — run100's first complete block to thirteen past the word it
/// last widened, 10834. The test reads its bounds from here. **Item 518
/// moved the word to 11185, past run100's last block (10899)**, so the
/// Great Lakes row of [`WIDENINGS`] no longer names this test: a window
/// the word has walked out of would pass by saying nothing (parked 449).
/// The test stays, as the widening of the blocks it does reach, and the
/// row names the item that owes the new word's.
pub(crate) const WIDENING_GREAT_LAKES: (i64, i64) = (9_340, 10_847);
/// `chapter_two_s_word_frame_is_widened_whole`'s window, on the same
/// terms: run112's window opens at 605 and one past the last frame
/// compared. It straddled the word at 624 until item 462 moved the word
/// to 637 and moved the window with it, which is parked 449's lesson
/// applied at the move rather than after it.
///
/// **The floor is run112's own first block since item 470**, and not a
/// few frames under the word. At 633 it was three frames above a live
/// divergence — `order 0/10` and `pos 0/10` part at 630 and had never
/// been reported — so a window sized to the word was reporting agreement
/// it had not measured (`docs/COMBAT.md` §35.2). That row is closed and
/// the ceiling followed the word to 645 on item 472; the floor has not
/// moved and will not, because it is the only one that cannot hide a row.
/// The ceiling followed the word to 680 on item 479, and to **683** on
/// item 481 — whose three surviving rows all sit *above* the old ceiling
/// at 684 and stood with the fix reverted, so the ceiling was hiding them
/// exactly the way the floor once hid `0/10`'s. `extra 1/8` is the first,
/// and it is a **death**: the original's hoplite `1/8` dies on 683 and
/// this crate's does not. Item 484 gave [`crate::diff::compare`] the
/// hit-point row that walk was missing, and the cause is now on the map:
/// `1/8` runs one hit behind the dump from **656**, twenty-seven blocks
/// under the word and well inside this window, which nothing had ever
/// compared (`docs/COMBAT.md` §40).
///
/// **The ceiling followed the word to 729 on item 502** — the word moved
/// 695 → 725 and the window came with it on the same frame, which is the
/// rule rather than a courtesy. Four frames past the word, as every
/// ceiling here has been.
///
/// **And to 766 on item 495**, with the word 725 → 762 — the widening's
/// block for the move. Its map fell from thirty-nine rows to twenty; the
/// first past the word are `0/10`'s clock on 764 and `1/7`'s walk on 765,
/// and run118's clock still covers the whole window.
///
/// **And to 901 on item 523, the end of run112**, with the word 762 → 900.
/// A word at the capture's end has nothing above it to straddle, so the
/// window is the whole capture from its first block: run112 carries
/// 605..899 and its `!quit` block at 901, and the test knows block 900 is
/// the one it lacks. run118's clocks stop at 846 and cover the window up
/// to there. The map fell from twenty rows to eleven, the two residues
/// standing since 606 and 680.
pub(crate) const WIDENING_CHAPTER_TWO: (i64, i64) = (606, 901);

/// `chapter_five_s_word_frame_is_widened_whole`'s window: **run127 whole**,
/// its first block to one past its last. A word this close to the
/// capture's first block leaves nothing worth trimming, and the floor is
/// the capture's own first block for the reason [`WIDENING_CHAPTER_TWO`]'s
/// is: it is the only floor that cannot hide a row. run127 carries
/// 605..899 and its `!quit` block at 901.
pub(crate) const WIDENING_CHAPTER_FIVE: (i64, i64) = (605, 901);

/// `chapter_four_s_border_is_widened_cell_for_cell`'s window: **run132
/// whole**, the border capture of chapter four (item 552). It spans the
/// three border levers — the Temple at 300, Religion at 400 and Civic 3 at
/// 500 — and the budgeted recompute after each, which the original spreads
/// over about five blocks. `docs/GOLDEN.md` §8 designed it as `[295, 345)`,
/// which sees the Temple alone.
pub(crate) const WIDENING_CHAPTER_FOUR_BORDER: (i64, i64) = (295, 545);

/// `chapter_four_s_word_frame_is_widened_whole`'s window: **run133
/// whole**, the bleed capture of chapter four (item 552): 595..1499 and its
/// `!quit` block at 1501. The floor is the capture's own first block for
/// the reason [`WIDENING_CHAPTER_TWO`]'s is.
pub(crate) const WIDENING_CHAPTER_FOUR: (i64, i64) = (595, 1501);

/// `run123_s_word_frame_is_widened_whole`'s window: run123's own first
/// and last blocks (item 520). The capture was sized to the word, 11185,
/// with 425 blocks under it — back past the 10782 and 10982 rotations —
/// and 274 over it, and the floor is the capture's first block for the
/// reason [`WIDENING_CHAPTER_TWO`]'s is: it is the only floor that cannot
/// hide a row.
pub(crate) const WIDENING_GREAT_LAKES_MARKET: (i64, i64) = (10_760, 11_459);
/// The block [`WIDENING_GREAT_LAKES_MARKET`] was taken to widen: the word
/// 11185, where it stood until item 327 moved it past run123's last block.
/// `run123_s_word_frame_is_widened_whole` holds the move's value diff on it
/// and the coverage driver reads run123 around it, so the two stay keyed
/// on a block the capture carries whatever the headline does next.
pub(crate) const GREAT_LAKES_MARKET_BLOCK: i64 = 11_185;
/// `run125_s_word_frame_is_widened_whole`'s window (item 533): run123 from
/// **11250**, the blocks before army 1's squad `1/31..1/39` takes the group
/// order it marches to the word under, and run125 from its own first block
/// 11440 to its last, 11599. The floor is under the march rather than at
/// run125's first block because the squad's partings are positions and
/// soft-collision flags that spend no draw, and a widening that opened on
/// the march would print them as standing residue with no first block.
pub(crate) const WIDENING_GREAT_LAKES_ARMY: (i64, i64) = (11_250, 11_599);
/// The block [`WIDENING_GREAT_LAKES_ARMY`] was taken to widen: the word
/// 11531, where it stood until item 539 moved it to 11582. The coverage
/// driver read run125 around it until item 554 moved the driver to
/// run130's word block ([`GREAT_LAKES_ARMY_TWO_BLOCK`]); the widening pins
/// it empty as the move's value diff.
pub(crate) const GREAT_LAKES_ARMY_BLOCK: i64 = 11_531;
/// `run130_s_word_frame_is_widened_whole`'s window (item 554): run123 from
/// **11400**, under army 2's first parting on 11424, then run125 from its
/// own first block 11440, then run130 from 11560 to its last block, 11799.
/// The floor is under the army because its partings (`group`, `form`, the
/// slotted orders point) spend no draw, and a walk that opened above them
/// would print them as standing residue with no first block.
pub(crate) const WIDENING_GREAT_LAKES_ARMY_TWO: (i64, i64) = (11_400, 11_799);
/// The block [`WIDENING_GREAT_LAKES_ARMY_TWO`] was taken to widen: the word
/// 11757's frame writes block 11758. The coverage driver reads run130
/// around it, keyed here rather than on the headline so the pin stays on a
/// block the capture carries whatever the headline does next.
pub(crate) const GREAT_LAKES_ARMY_TWO_BLOCK: i64 = 11_758;
/// `run135_s_word_frame_is_widened_whole`'s window (item 560): run123
/// from **11400**, under army 2's first pool parting, then run125, run130
/// and run135 from 11800 to its last block, 11859. The same floor as
/// [`WIDENING_GREAT_LAKES_ARMY_TWO`] and for the same reason: the partings
/// under the word's crossing spend no draw, and a walk that opened above
/// them would print them as standing residue with no first block.
pub(crate) const WIDENING_GREAT_LAKES_CROSSING: (i64, i64) = (11_400, 11_859);
/// The block [`WIDENING_GREAT_LAKES_CROSSING`] was taken to widen: the
/// word 11806's frame writes block 11807. The coverage driver reads run135
/// around it, keyed here rather than on the headline.
pub(crate) const GREAT_LAKES_CROSSING_BLOCK: i64 = 11_807;
/// `run136_s_word_frame_is_widened_whole`'s window (item 563): run123
/// from **11400**, then run125, run130, run135 and run136 to its last
/// block, 11959. The floor is [`WIDENING_GREAT_LAKES_CROSSING`]'s, for the
/// same reason: the partings under the word spend no draw, and a walk
/// that opened above them would print them as standing residue with no
/// first block.
pub(crate) const WIDENING_GREAT_LAKES_DETOUR: (i64, i64) = (11_400, 11_959);
/// The block [`WIDENING_GREAT_LAKES_DETOUR`] was taken to widen: the word
/// 11903's frame writes block 11904. The coverage driver reads run136
/// around it, keyed here rather than on the headline.
pub(crate) const GREAT_LAKES_DETOUR_BLOCK: i64 = 11_904;
/// `run163_s_word_frame_is_widened_whole`'s window (item 571): run123
/// from **11400**, then run125, run130, run135, run136 and run163 to its
/// last block, 12399. The floor is [`WIDENING_GREAT_LAKES_DETOUR`]'s, for
/// the same reason: the partings under the word spend no draw, and a walk
/// that opened above them would print them as standing residue with no
/// first block.
pub(crate) const WIDENING_GREAT_LAKES_UPGRADE: (i64, i64) = (11_400, 12_399);
/// The block [`WIDENING_GREAT_LAKES_UPGRADE`] was taken to widen: the word
/// 12038's frame writes block 12039. The coverage driver reads run163
/// around it, keyed here rather than on the headline.
pub(crate) const GREAT_LAKES_UPGRADE_BLOCK: i64 = 12_039;
/// The block of the word item 657 moved to: 12184's frame writes block
/// 12185, inside [`WIDENING_GREAT_LAKES_UPGRADE`]. The coverage driver
/// reads run163 around it too.
pub(crate) const GREAT_LAKES_MAKE_BLOCK: i64 = 12_185;
/// `run174_s_word_frame_is_widened_whole`'s window (item 669): run123
/// from **11400**, then run125, run130, run135, run136, run163 and run174
/// to its last block, 12899. The floor is [`WIDENING_GREAT_LAKES_UPGRADE`]'s,
/// for the same reason.
pub(crate) const WIDENING_GREAT_LAKES_CIVIC: (i64, i64) = (11_400, 12_899);
/// The block [`WIDENING_GREAT_LAKES_CIVIC`] was taken to widen: the word
/// 12429's frame writes block 12430. The coverage driver reads run174
/// around it.
pub(crate) const GREAT_LAKES_CIVIC_BLOCK: i64 = 12_430;
/// The block of the word item 669 moved to: 12536's frame writes block
/// 12537, inside [`WIDENING_GREAT_LAKES_CIVIC`], where the squad
/// `1/27`–`1/29` takes its orders. Item 673 put it in the coverage driver,
/// which 669's landing had left on [`GREAT_LAKES_CIVIC_BLOCK`] alone.
pub(crate) const GREAT_LAKES_SQUAD_BLOCK: i64 = 12_537;
/// The block of the word item 673 moved to: 12897's frame writes block
/// 12898, run174's last but one. The coverage driver reads run174 from
/// two blocks under it to the capture's last, four blocks.
pub(crate) const GREAT_LAKES_RETRY_BLOCK: i64 = 12_898;
/// `run178_s_word_frame_is_widened_whole`'s window (item 678): run123
/// from **11400**, then run125, run130, run135, run136, run163, run174 and
/// run178 to its last block, 14899. The floor is
/// [`WIDENING_GREAT_LAKES_CIVIC`]'s, for the same reason.
pub(crate) const WIDENING_GREAT_LAKES_COPY: (i64, i64) = (11_400, 14_899);
/// The block [`WIDENING_GREAT_LAKES_COPY`] was taken to widen: the word
/// 14382's frame writes block 14383. The coverage driver reads run178
/// around it.
pub(crate) const GREAT_LAKES_COPY_BLOCK: i64 = 14_383;
/// The block of the word item 688 moved to: 14529's frame writes block
/// 14530, inside run178 and so inside [`WIDENING_GREAT_LAKES_COPY`]. The
/// coverage driver reads run178 around it too.
pub(crate) const GREAT_LAKES_VALS_BLOCK: i64 = 14_530;
/// The block of the word item 695 moved to: 14650's frame writes block
/// 14651, inside run178 and so inside [`WIDENING_GREAT_LAKES_COPY`]. The
/// coverage driver reads run178 around it too.
pub(crate) const GREAT_LAKES_ROAD_BLOCK: i64 = 14_651;
/// `run192_s_word_frame_is_widened_whole`'s window (item 698):
/// [`WIDENING_GREAT_LAKES_COPY`]'s chain, then run192 from run178's last
/// block to its own, 15039. The floor is [`WIDENING_GREAT_LAKES_CIVIC`]'s,
/// for the same reason.
pub(crate) const WIDENING_GREAT_LAKES_BIRTH: (i64, i64) = (11_400, 15_039);
/// The block [`WIDENING_GREAT_LAKES_BIRTH`] was taken to widen: the word
/// 14982's frame writes block 14983, past run178. The coverage driver
/// reads run192 around it.
pub(crate) const GREAT_LAKES_BIRTH_BLOCK: i64 = 14_983;
/// `run196_s_word_frame_is_widened_whole`'s window (item 706):
/// [`WIDENING_GREAT_LAKES_BIRTH`]'s chain, then run196 from run192's last
/// block to its own, 15232.
pub(crate) const WIDENING_GREAT_LAKES_PATRIOT: (i64, i64) = (11_400, 15_232);
/// The block [`WIDENING_GREAT_LAKES_PATRIOT`] was taken to widen: the word
/// 15175's frame writes block 15176, past run192. The coverage driver
/// reads run196 around it.
pub(crate) const GREAT_LAKES_PATRIOT_BLOCK: i64 = 15_176;
/// `run202_s_word_frame_is_widened_whole`'s window (item 711):
/// [`WIDENING_GREAT_LAKES_PATRIOT`]'s chain, then run202 from run196's last
/// block to its own, 15440.
pub(crate) const WIDENING_GREAT_LAKES_MIRROR: (i64, i64) = (11_400, 15_440);
/// The block [`WIDENING_GREAT_LAKES_MIRROR`] was taken to widen: the word
/// 15383's frame writes block 15384, past run196. The coverage driver
/// reads run202 around it.
pub(crate) const GREAT_LAKES_MIRROR_BLOCK: i64 = 15_384;
/// The word 15384's frame writes block 15385 (item 715), inside
/// [`WIDENING_GREAT_LAKES_MIRROR`]; the coverage driver reads run202 from
/// two blocks under [`GREAT_LAKES_MIRROR_BLOCK`] to two over this one.
pub(crate) const GREAT_LAKES_RECRUIT_BLOCK: i64 = 15_385;
/// `run211_s_word_frame_is_widened_whole`'s window (item 722):
/// [`WIDENING_GREAT_LAKES_MIRROR`]'s chain, then run211 from run202's last
/// block to its own, 15859 — 250 blocks of runway past the word's block.
pub(crate) const WIDENING_GREAT_LAKES_WONDER: (i64, i64) = (11_400, 15_859);
/// The block [`WIDENING_GREAT_LAKES_WONDER`] was taken to widen: the word
/// 15608's frame writes block 15609, past run202. The coverage driver
/// reads run211 around it.
pub(crate) const GREAT_LAKES_WONDER_BLOCK: i64 = 15_609;
/// The word 15619's frame writes block 15620 (item 729), inside
/// [`WIDENING_GREAT_LAKES_WONDER`]; the coverage driver reads run211 from
/// two blocks under [`GREAT_LAKES_WONDER_BLOCK`] to two over this one.
pub(crate) const GREAT_LAKES_ATTACKED_BLOCK: i64 = 15_620;
/// `run218_s_word_frame_is_widened_whole`'s window (item 736):
/// [`WIDENING_GREAT_LAKES_WONDER`]'s chain, then run218 from run211's last
/// block to its own, 16711 — 250 blocks of runway past the word's block.
pub(crate) const WIDENING_GREAT_LAKES_ESCORT: (i64, i64) = (11_400, 16_711);
/// The block [`WIDENING_GREAT_LAKES_ESCORT`] was taken to widen: the word
/// 16460's frame writes block 16461, past run211. The coverage driver
/// reads run218 around it.
pub(crate) const GREAT_LAKES_ESCORT_BLOCK: i64 = 16_461;
/// `run226_s_word_frame_is_widened_whole`'s window (item 742):
/// [`WIDENING_GREAT_LAKES_ESCORT`]'s chain, then run226 from run218's last
/// block to its own, 17350 — 250 blocks of runway past the word's block.
pub(crate) const WIDENING_GREAT_LAKES_GIVEUP: (i64, i64) = (11_400, 17_350);
/// The block [`WIDENING_GREAT_LAKES_GIVEUP`] was taken to widen: the word
/// 17099's frame writes block 17100, past run218. The coverage driver
/// reads run226 around it.
pub(crate) const GREAT_LAKES_GIVEUP_BLOCK: i64 = 17_100;
/// The block [`WIDENING_GREAT_LAKES_GIVEUP`] widens since item 757: the
/// word 17128's frame writes block 17129, inside run226. The coverage
/// driver reads run226 around it too.
pub(crate) const GREAT_LAKES_PYRAMIDS_BLOCK: i64 = 17_129;
/// The block [`WIDENING_GREAT_LAKES_GIVEUP`] widens since item 776: the
/// word 17181's frame writes block 17182, inside run226. The coverage
/// driver reads run226 around it too.
pub(crate) const GREAT_LAKES_FOREST_CELL_BLOCK: i64 = 17_182;
/// `run243_s_word_frame_is_widened_whole`'s window (item 785): run226's
/// last six blocks (17345..17350), then run243 whole, 20500..20818 — 68
/// blocks into the word 20568, its block, and 250 of runway past it.
/// **Sized to the word, not to the gap**: no dump holds 17351..20499, so
/// the walk reads nothing there, and its first run243 block carries
/// whatever the gap left.
pub(crate) const WIDENING_GREAT_LAKES_STAND: (i64, i64) = (17_345, 20_818);
/// run243's first block.
pub(crate) const GREAT_LAKES_STAND_FIRST: i64 = 20_500;
/// `run294_s_departure_is_widened_whole`'s window (item 795): run226's
/// last six blocks (17345..17350), then run294 whole, 19840..19999 — the
/// four walkers' return leg leaving the far point. **A bisection of the
/// gap, not a word's window**: 17351..19839 is compared by no dump.
pub(crate) const WIDENING_GREAT_LAKES_DEPART: (i64, i64) = (17_345, 19_999);
/// run294's first block.
pub(crate) const GREAT_LAKES_DEPART_FIRST: i64 = 19_840;
/// The word 20568's block on run243: its frame, the original's blocked
/// step (`Unit::move_step+0x823`) where ours spends an idle roll, writes
/// block 20569. The coverage driver reads run243 around it.
pub(crate) const GREAT_LAKES_STAND_BLOCK: i64 = 20_569;
/// The word 20800's block on run243 (item 795): ours' `1/60` stands blocked
/// by `1/64` (`Unit::move_step+0x823`) where the original's walks, and
/// its frame writes block 20801. The coverage driver reads run243 around
/// it, and [`crate::diff::harness`]'s word window walks it.
pub(crate) const GREAT_LAKES_RETURN_BLOCK: i64 = 20_801;
/// `run80_s_word_frame_is_widened_whole`'s window (item 899): run80 whole,
/// 23960..23999 and the end block 24001. Great Lakes' draw stream agrees on
/// every frame of run53's trace since item 899, so the word is the
/// capture's own end, 24000, and the widening is the last blocks any dump
/// holds. No `GROUPDATA` is on run80, so the pool walk reads nothing here.
pub(crate) const WIDENING_GREAT_LAKES_END: (i64, i64) = (23_960, 24_001);
/// `run96_s_word_frame_is_widened_whole`'s window (item 919): run96 whole,
/// 23960..23999 and the end block 24001. East Indies' draw stream agrees on
/// every frame of run54's trace since item 919, so the word is the
/// capture's own end, 24000, and the widening is the last blocks any dump
/// holds. No `GROUPDATA` is on run96.
pub(crate) const WIDENING_EAST_INDIES_END: (i64, i64) = (23_960, 24_001);
/// `run99_s_word_frame_is_widened_whole`'s window (item 573): run98 from
/// its own first block, then run99 from 8789 to its last block, 10399.
/// The floor is the first capture's first block for the reason
/// [`WIDENING_CHAPTER_TWO`]'s is: it is the only floor that cannot hide a
/// row.
pub(crate) const WIDENING_EAST_INDIES: (i64, i64) = (7_880, 10_399);
/// The block [`WIDENING_EAST_INDIES`] was taken to widen: the word 9711's
/// frame writes block 9712, the sixth seated Scholar's birth. Item 573
/// moved the word past it; `run99_s_word_frame_is_widened_whole` holds the
/// move's value diff on it.
pub(crate) const EAST_INDIES_SCHOLAR_BLOCK: i64 = 9_712;
/// The block run139 was taken to widen: the word 9983's frame writes block
/// 9984, the `make_stuff` that bought a Mine here and ships there. Item
/// 576 moved the word past it; `run139_s_word_frame_is_widened_whole`
/// holds the make lists on it and the coverage driver reads run139 around
/// it.
pub(crate) const EAST_INDIES_MAKE_BLOCK: i64 = 9_984;
/// The word 10398's block on run99: its frame writes block 10399, run99's
/// last. Item 588 moved the word past run99; its widening keeps the move's
/// value diff on this block.
pub(crate) const EAST_INDIES_WORD_BLOCK: i64 = 10_399;
/// `run139_s_word_frame_is_widened_whole`'s window (item 576): run139
/// whole, 9960..9999, the one East Indies capture that prints the leader's
/// make list over the word. The floor is the capture's first block for the
/// reason [`WIDENING_CHAPTER_TWO`]'s is, and it is under the production
/// cycle that fills the list the word's `make_stuff` spends (9975..9983).
pub(crate) const WIDENING_EAST_INDIES_MAKE: (i64, i64) = (9_960, 9_999);
/// `run143_s_word_frame_is_widened_whole`'s window (item 588): run143
/// whole, 10380..10739 — run99's line at `LEADERS=9`, overlapping run99's
/// last twenty blocks, then the word and 340 blocks past it. The floor is
/// the capture's first block for the reason [`WIDENING_CHAPTER_TWO`]'s is.
pub(crate) const WIDENING_EAST_INDIES_BARK: (i64, i64) = (10_380, 10_739);
/// The block run143 was taken to widen: the word 10398's frame writes
/// block 10399, where the Bark `1/34` idles in the original and was still
/// moving here. Item 588 moved the word past it; the coverage driver reads
/// run143 around it.
pub(crate) const EAST_INDIES_BARK_BLOCK: i64 = 10_399;
/// The word 10582's block on run143: its frame, the Mine `1/2018`'s
/// placement, writes block 10583. Item 604 moved the word past run143; its
/// widening keeps the move's value diff on this block.
pub(crate) const EAST_INDIES_MINE_BLOCK: i64 = 10_583;
/// `run149_s_word_frame_is_widened_whole`'s window (item 608): run149
/// whole, 10730..10879 — run143's line past its last block, overlapping it
/// on 10730..10739, then the word 10782 and 96 blocks past it. The floor is
/// the capture's first block for the reason [`WIDENING_CHAPTER_TWO`]'s is.
pub(crate) const WIDENING_EAST_INDIES_MERCS: (i64, i64) = (10_730, 10_879);
/// The word 10782's block on run149: its frame, player 1's `make_stuff`,
/// writes block 10783. Item 608 moved the word past run149; its widening
/// keeps the move's value diff on this block, and the coverage driver reads
/// run149 around it.
pub(crate) const EAST_INDIES_MERCS_BLOCK: i64 = 10_783;
/// `run152_s_word_frame_is_widened_whole`'s window (item 613): run152
/// whole, 10870..11039 — run149's line past its last block, overlapping it
/// on 10870..10879, then the word 10982 and 56 blocks past it. The floor is
/// the capture's first block for the reason [`WIDENING_CHAPTER_TWO`]'s is.
pub(crate) const WIDENING_EAST_INDIES_GATHER: (i64, i64) = (10_870, 11_039);
/// The word 10982's block on run152: its frame, player 1's `make_stuff`
/// placing a building, writes block 10983. The coverage driver reads
/// run152 around it.
pub(crate) const EAST_INDIES_GATHER_BLOCK: i64 = 10_983;
/// `run155_s_word_frame_is_widened_whole`'s window (item 620): run155
/// whole, 11030..11279 — run152's line past its last block, overlapping it
/// on 11030..11039, then the word 11069 and 209 blocks past it. The floor
/// is the capture's first block for the reason [`WIDENING_CHAPTER_TWO`]'s
/// is.
pub(crate) const WIDENING_EAST_INDIES_EXPLORE: (i64, i64) = (11_030, 11_279);
/// The word 11069's block on run155: its frame, the explore's grid roll,
/// writes block 11070. The coverage driver reads run155 around it.
pub(crate) const EAST_INDIES_EXPLORE_BLOCK: i64 = 11_070;
/// `run159_s_word_frame_is_widened_whole`'s window (item 629): run159
/// whole, 11270..11899 — run155's line past its last block, overlapping it
/// on 11270..11279, then the word 11590 and 308 blocks past it. The floor
/// is the capture's first block for the reason [`WIDENING_CHAPTER_TWO`]'s
/// is.
pub(crate) const WIDENING_EAST_INDIES_IDLE: (i64, i64) = (11_270, 11_899);
/// The word 11590's block on run159: its frame, the sheep `8/1`'s
/// arrival idle, writes block 11591. The coverage driver reads run159
/// around it.
pub(crate) const EAST_INDIES_IDLE_BLOCK: i64 = 11_591;
/// The word 11747's block on run159 (item 642): its frame, the AI scout
/// `1/0`'s boarding cast, writes block 11748. The coverage driver reads
/// run159 around it.
pub(crate) const EAST_INDIES_CAST_BLOCK: i64 = 11_748;
/// `run166_s_word_frame_is_widened_whole`'s window (item 643): run166
/// whole, 13580..13699 — a narrow window over the word 13640, sized to the
/// word and not to the 1,741-block gap from run159's last block, so it
/// shares no block with any other capture. The floor is the capture's
/// first block, which carries every key that parted anywhere in the gap.
pub(crate) const WIDENING_EAST_INDIES_WRAP: (i64, i64) = (13_580, 13_699);
/// The word 13640's block on run166: its frame, three `Guy::inc_time`
/// wraps in ours against two, writes block 13641. The coverage driver
/// reads run166 around it.
pub(crate) const EAST_INDIES_WRAP_BLOCK: i64 = 13_641;
/// `run221_s_word_frame_is_widened_whole`'s window (item 708): run221
/// whole, 15894..16236 — six blocks shared with run78, the 86 up to the
/// word 15985, its block, and 250 of runway past it. The floor is the
/// capture's first block, which carries every key that parted since
/// run166's last block that run78's `LEADERS=1` does not print.
pub(crate) const WIDENING_EAST_INDIES_SLOT: (i64, i64) = (15_894, 16_236);
/// The word 15985's block on run221: its frame, the original's slot-loop
/// buy and its `make_stuff+0x63d` expiry roll, writes block 15986. The
/// coverage driver reads run221 around it.
pub(crate) const EAST_INDIES_SLOT_BLOCK: i64 = 15_986;
/// `run227_s_word_frame_is_widened_whole`'s window (item 752): run227
/// whole, 16230..16934 — seven blocks shared with run221, the 447 up to
/// the word 16683, its block, and 250 of runway past it. The floor is the
/// capture's first block, which carries every key standing on run221's
/// last.
pub(crate) const WIDENING_EAST_INDIES_WRAPWORD: (i64, i64) = (16_230, 16_934);
/// The word 16683's block on run227: its frame, six `Guy::inc_time`
/// idle wraps there against five here, writes block 16684. The coverage
/// driver reads run227 around it.
pub(crate) const EAST_INDIES_WRAPWORD_BLOCK: i64 = 16_684;
/// `run233_s_word_frame_is_widened_whole`'s window (item 767): run233
/// whole, 16929..17440 — six blocks shared with run227, the 255 up to the
/// word 17189, its block, and 250 of runway past it. The floor is the
/// capture's first block, which carries every key standing on run227's
/// last.
pub(crate) const WIDENING_EAST_INDIES_BLOCKWORD: (i64, i64) = (16_929, 17_440);
/// The word 17189's block on run233: its frame, ours' blocked stand
/// (`Unit::move_step+0x823`) a frame before the original's, writes block
/// 17190. The coverage driver reads run233 around it.
pub(crate) const EAST_INDIES_BLOCKWORD_BLOCK: i64 = 17_190;
/// The word 17403's block on run233 (item 773): its frame, ours'
/// `Unit::do_move+0xe84` where the original spends a `Guy::inc_time`
/// wrap, writes block 17404. Under it, on 17403, the original gives `1/60`
/// an `ATTACK_TO` where ours gives a `GROUP_ATTACK_TO`. The coverage
/// driver reads run233 around it.
pub(crate) const EAST_INDIES_GROUPWORD_BLOCK: i64 = 17_404;
/// `run251_s_word_frame_is_widened_whole`'s window (item 800): run251
/// whole, 17496..17752 — the six blocks before the word 17501's block, its
/// block, and 250 of runway past it. No dump shares a block with it:
/// 17441..17495 is compared by none. The floor is the capture's first
/// block, which carries every key standing when the walk arrives.
pub(crate) const WIDENING_EAST_INDIES_COLUMNWORD: (i64, i64) = (17_496, 17_752);
/// The word 17501's block on run251 (item 800): its frame, where ours
/// spends `1/57`'s walk step (`Guy::move+0x19f`) and the original an idle
/// roll, writes block 17502. The coverage driver reads run251 around it.
pub(crate) const EAST_INDIES_COLUMNWORD_BLOCK: i64 = 17_502;
/// `run253_s_word_frame_is_widened_whole`'s window (item 811): run253
/// whole, 18177..18433 — the six blocks before the word 18182's block, its
/// block, and 250 of runway past it. No dump shares a block with it:
/// 17753..18176 is compared by none.
pub(crate) const WIDENING_EAST_INDIES_MARKETWORD: (i64, i64) = (18_177, 18_433);
/// The word 18182's block on run253 (item 811): its frame, where ours
/// spends `Leader::make_stuff+0x221` and the original
/// `Leader::use_market+0x1ed`, writes block 18183. The coverage driver
/// reads run253 around it.
pub(crate) const EAST_INDIES_MARKETWORD_BLOCK: i64 = 18_183;
/// `run257_s_word_frame_is_widened_whole`'s window (item 822): run257
/// whole, 18933..19189 — the six blocks before the word 18938's block, its
/// block, and 250 of runway past it. No dump shares a block with it:
/// 18434..18932 is compared by none.
pub(crate) const WIDENING_EAST_INDIES_GUARDWORD: (i64, i64) = (18_933, 19_189);
/// The word 18938's block on run257 (item 822): its frame, where ours
/// spends `Unit::do_guard+0x8fb` and the original `Guy::set_anim+0x104b`,
/// writes block 18939. The coverage driver reads run257 around it.
pub(crate) const EAST_INDIES_GUARDWORD_BLOCK: i64 = 18_939;
/// `run261_s_gap_is_widened_whole`'s window (item 829): run261 whole,
/// 18428..18684 — six blocks before the gap 18434..18932 that no dump had
/// compared, and 250 into it, over army 1's close on tick 18682.
pub(crate) const WIDENING_EAST_INDIES_CLOSE: (i64, i64) = (18_428, 18_684);
/// The block after army 1's close on run261 (item 829): tick 18682 writes
/// block 18683, where the original's group 71 first reads `army −1`.
pub(crate) const EAST_INDIES_CLOSE_BLOCK: i64 = 18_683;
/// The word 18999's block on run257 (item 829): its frame, where ours
/// spends a fifth `Guy::inc_time` wrap and the original
/// `Guy::set_anim+0x104b`, writes block 19000. The coverage driver reads
/// run257 around it.
pub(crate) const EAST_INDIES_FIGUREWORD_BLOCK: i64 = 19_000;
/// The word 19182's block on run257 (item 837): its frame, where ours
/// spends `Leader::use_market+0x1ed` and the original a first
/// `Guy::inc_time` wrap, writes block 19183. The coverage driver reads
/// run257 around it.
pub(crate) const EAST_INDIES_LEADERWORD_BLOCK: i64 = 19_183;
/// `run269_s_word_frame_is_widened_whole`'s window (item 839): run269
/// whole, 19408..19664 — six blocks before the word 19413's block and 250
/// past it. run257 ends on 19189, so 19190..19407 is compared by no dump.
pub(crate) const WIDENING_EAST_INDIES_TURNWORD: (i64, i64) = (19_408, 19_664);
/// The word 19413's block on run269 (item 839): its frame, where the
/// original spends a turn's `Guy::set_anim` and ours a wrap, writes block
/// 19414. The coverage driver reads run269 around it.
pub(crate) const EAST_INDIES_TURNWORD_BLOCK: i64 = 19_414;
/// The word 19509's block on run269 (item 850): its frame, where ours
/// spends `1/71`'s walk start (`Unit::move_step+0x823`) and the original a
/// wrap, writes block 19510. The coverage driver reads run269 around it.
pub(crate) const EAST_INDIES_WALKWORD_BLOCK: i64 = 19_510;
/// `run277_s_word_frame_is_widened_whole`'s window (item 857): run277
/// whole, 20002..20258 — six blocks before the word 20007's block and 250
/// past it. run269 ends on 19664, so 19665..20001 is compared by no dump.
pub(crate) const WIDENING_EAST_INDIES_BLOCKEDWALK: (i64, i64) = (20_002, 20_258);
/// The word 20007's block on run277 (item 857): its frame, where ours
/// spends `1/67`'s blocked step (`Unit::move_step+0x823`) and the original
/// a first wrap, writes block 20008. The coverage driver reads run277
/// around it.
pub(crate) const EAST_INDIES_BLOCKEDWALK_BLOCK: i64 = 20_008;
/// `run289_s_word_frame_is_widened_whole`'s window (item 880): run289
/// whole, 20777..21033 — six blocks before the word 20782's block and 250
/// past it. run277 ends on 20258, so 20259..20776 is compared by no dump.
pub(crate) const WIDENING_EAST_INDIES_USEMARKET: (i64, i64) = (20_777, 21_033);
/// The word 20782's block on run289 (item 880): its frame, where ours
/// spends `Leader::use_market+0x1ed` and the original a farm's
/// `Farms::inc_time+0x1ae`, writes block 20783. The coverage driver reads
/// run289 around it.
pub(crate) const EAST_INDIES_USEMARKET_BLOCK: i64 = 20_783;
/// `run299_s_word_frame_is_widened_whole`'s window (item 890): run299
/// whole, 23177..23433 — six blocks before the word 23182's block and 250
/// past it. run289 ends on 21045, so 21046..23176 is compared by no dump.
pub(crate) const WIDENING_EAST_INDIES_WONDERPRICE: (i64, i64) = (23_177, 23_433);
/// The word 23182's block on run299 (item 890): its frame, where ours
/// spends `Leader::produce_building+0x1805` and the original
/// `Leader::make_stuff+0x63d`, writes block 23183. The coverage driver
/// reads run299 around it.
pub(crate) const EAST_INDIES_WONDERPRICE_BLOCK: i64 = 23_183;
/// The word 23420's block on run299 (item 904): its frame, where ours
/// spends `Unit::do_guard+0x8fb` and the original
/// `Farms::add_animals+0x92`, writes block 23421. The coverage driver
/// reads run299 around it.
pub(crate) const EAST_INDIES_ADDANIMALS_BLOCK: i64 = 23_421;
/// One pinned word's row: `(constant, word, widening test, item, window)`.
pub(crate) type Widening = (
    &'static str,
    i64,
    Option<&'static str>,
    u32,
    Option<(i64, i64)>,
);

/// **A named test carries
/// the block window it walks**, and the guard requires the word to sit
/// strictly inside it — `the_widening_behind_each_pinned_word_exists`
/// checked only that the test *existed* until the eighth pass, so a row
/// could go stale by success: run100's word-frame test widened 9382, item
/// 442 moved the word 651 frames past it, and the row kept reading as
/// pinned (parked 449). The window is a shared constant the test itself
/// reads, which is what keeps the declaration from going stale the same way.
pub(crate) const WIDENINGS: &[Widening] = &[
    // Parked 444 since the seventh pass; booked as item 573 by the eleventh,
    // the day the lower-map rule became a guard — East Indies had been the
    // lower word since 2026-09-21 with its widening still owed. Item 573
    // paid it on run99, which had carried the word since 2026-09-18 and
    // which no item had walked: the queue's booking asked for a capture
    // the disk already held.
    //
    // Item 576 widened 9983 on **run139**, the one East Indies capture that
    // prints the leader's record over the word, with a sibling test rather
    // than an extension: `run139_s_word_frame_is_widened_whole` adds the
    // leader half — the stockpile, the step, the muster and the make list,
    // slot for slot. The lists parted on block 9982, `create_units`' ship
    // offers (`docs/AI.md` §57). The fix moved the word to **10232**, past
    // run139's last block and inside run99's, so the row names run99's
    // test again: it now pins the move's value diff on 9984 (empty) and
    // the new word's blocks, 10231..10233.
    //
    // Item 579 moved it to **10398** within run99's test: the birth of
    // Trireme `1/32` on 10187 and the navy's first order on 10232. The
    // test pins the move's value diff on the old word's block, 10233
    // (empty), and the new word's on 10399 — run99's last block, so the
    // window still holds the word, and the next move past it owes a
    // capture.
    //
    // Item 588 took it: **run143** is run99's line at `LEADERS=9` over
    // [10380, 10739], and `run143_s_word_frame_is_widened_whole` is a
    // sibling that straddles the word's block — every record, every unit,
    // both leaders, and the one-sided animation changes, on 360 blocks
    // twenty of which run99 shares. run99's test keeps the moves' value
    // diffs under it. The same item moved the word to **10582**, inside
    // run143's window: the test pins the move's value diff on 10399
    // (empty) and the new word's blocks, 10581..10583.
    //
    // Item 604 moved it to **10782**, past run143's last block (10739):
    // run143's test keeps the move's value diff on 10583 (80 rows → 0).
    //
    // Item 608 paid it: **run149** is run143's line over [10730, 10879],
    // and `run149_s_word_frame_is_widened_whole` is a sibling through the
    // same walk (`widen_east_indies`), with gaia's animals added — every
    // record, every unit, both leaders, and the one-sided animation
    // changes, on 150 blocks ten of which run143 shares. It pins the word's
    // blocks, 10781..10783 (the Citizen's `num`), and the census under
    // them on 10776. The same item moved the word to **10982**, past
    // run149's last block (10879). run149's test keeps the move's value
    // diff on 10776 and 10781..10783.
    //
    // Item 613 paid it: **run152** is run149's line over [10870, 11039],
    // and `run152_s_word_frame_is_widened_whole` is a sibling through the
    // same walk, gaia included, on 170 blocks ten of which run149 shares.
    // The same item moved the word to **11069**, past run152's last block
    // (11039). run152's test keeps the move's value diff on 10981..10983.
    //
    // Item 620 paid it: **run155** is run152's line over [11030, 11279],
    // and `run155_s_word_frame_is_widened_whole` is a sibling through the
    // same walk, gaia included, on 250 blocks ten of which run152 shares,
    // with `compare`'s container row in it (parked 598). It pinned the
    // word's blocks, 11069..11070: the citizen `1/11`'s waypoint popped a
    // frame late, its walk (15, −29) off since 10959. The same item moved
    // the word to **11590**, past run155's last block (11279); run155's
    // and run152's tests keep the move's value diff.
    //
    // Item 629 paid it: **run159** is run155's line over [11270, 11899],
    // and `run159_s_word_frame_is_widened_whole` is a sibling through the
    // same walk, gaia included, on 630 blocks ten of which run155 shares.
    // It pins the word's blocks, 11578..11592: gaia's sheep `8/1` walks a
    // wander straight here and round a waypoint there, eight frames
    // longer, past the Merchant `1/20` standing (24, 24) off its tile
    // corner since 7663.
    //
    // Item 642 widened 11747's blocks on run159 (the scout's boat), and
    // moved the word to **13640**, past run159's last block (11899) and
    // past every East Indies dump on disk; run159's test keeps the move's
    // value diff.
    //
    // Item 643 paid it: **run166** is run159's line with `GROUPS=1` over
    // [13580, 13699], sized to the word rather than to the gap, and
    // `run166_s_word_frame_is_widened_whole` is a sibling through the same
    // walk, gaia and the pool included, on 120 blocks it shares with no
    // other capture. The same item moved the word to **15782**, past
    // run166's last block (13699) and inside run78's [15700, 15900],
    // whose records no test has widened: item 694 owes it, and captures
    // only what run78's `LEADERS=1` cannot answer. run166's test keeps
    // the move's value diff.
    //
    // **Item 706 moved it 15782 → 15985**, past run78's last block
    // (15900): `1/60` was The Senator, a Senate's government patriot
    // (`docs/TECH.md` §"The government patriot"), built for Great Lakes'
    // Despot. `run78_s_old_word_keeps_its_value_diff` keeps the move's
    // value diff on 15783. Item 708 owes the capture over the new word.
    //
    // **Item 708 paid it**: run221 is run166's line without `DEATHS` over
    // [15894, 16236], six blocks shared with run78 and 250 past the word,
    // and `run221_s_word_frame_is_widened_whole` walks it through the same
    // walk, gaia and the pool included, and pins the word's block, 15986.
    // **The same item moved it 15985 → 16683**, past run221's last block
    // (16236): the commerce cap's republic term (`docs/AI.md` §72).
    // run221's test keeps the move's value diff. Item 752 owes the capture
    // over the new word.
    //
    // **Item 752 paid it**: run227 is run221's line over [16230, 16934],
    // seven blocks shared with run221 and 250 past the word, and
    // `run227_s_word_frame_is_widened_whole` walks it through the same
    // walk, gaia and the pool included, and pins the word's block, 16684:
    // the sixth wrap is the idle citizen `1/46`, which ours had sent to a
    // woodcutter on 16594. **The same item moved it 16683 → 16982**, past
    // run227's last block (16934): the census counts a gatherer in its
    // building's city (`docs/AI.md` §73). run227's test keeps the move's
    // value diff. Item 767 owes the capture over the new word.
    //
    // **Item 767 moved it and paid it**: the British price of Taxation
    // (`docs/AI.md` §74) moved the word 16982 → 17189, past run227's last
    // block, and run233 is run227's line over [16929, 17440], six blocks
    // shared with run227 and 250 past the word.
    // `run233_s_word_frame_is_widened_whole` walks it through the same
    // walk, gaia and the pool included, and pins the word's block, 17190:
    // who=1's `1/55` takes its blocked stand by `1/60` a frame early here,
    // a half step ahead from 17182. run227's test keeps the move's value
    // diff.
    //
    // **Item 773 moved it inside the window**: `no_danger`'s order arm
    // (`docs/PATHFINDER.md` §28) moved the word 17189 → 17403, and run233
    // still carries 36 blocks past it. The same test pins the new word's
    // block, 17404, beside the old one's value diff.
    //
    // **Item 800 moved it past run233**: the anchor's sub-group sorts its
    // own list (`docs/GROUPS.md` §27), 17403 → 17501, 61 blocks past
    // run233's last. run233's test keeps the move's value diff; item 800
    // owes run251 over the new word's block, 17502 — and paid it: run251
    // is run233's line over [17496, 17752], six blocks before the word and
    // 250 past it, and `run251_s_word_frame_is_widened_whole` walks it
    // through the same walk, gaia and the pool included, and pins the
    // word's block.
    //
    // **Item 811 moved it past run251**: a retarget forms the army twice
    // (`docs/ARMY.md` §21), 17501 → 18182, 430 blocks past run251's last.
    // run233's test keeps the move's value diff (block 17405) and run251's
    // its rows under the old word; run253 is run251's line over [18177,
    // 18433], six blocks before the word and 250 past it, and
    // `run253_s_word_frame_is_widened_whole` pins the word's block.
    //
    // **Item 822 moved it past run253**: a border fix zeroes the rares
    // until the next census (`docs/AI.md` §76), 18182 → 18938, 505 blocks
    // past run253's last. run253's test keeps the move's value diff (the
    // make list on 18181); run257 is run253's line over [18933, 19189],
    // six blocks before the word and 250 past it, and
    // `run257_s_word_frame_is_widened_whole` pins the word's block.
    //
    // **Item 829 moved it inside run257**: a closed army's group stays in
    // the pool (`docs/ARMY.md` §22), 18938 → 18999. run257's test keeps
    // the move's value diff (18933 and 18939) and pins the new word's
    // block, 19000, in the same walk.
    //
    // **Item 837 moved it inside run257 again**: a unit holding a
    // suspended search idles without a draw (`docs/ANIM.md` §14), 18999
    // → 19182. run257's test keeps the move's value diff (19000, `1/67`)
    // and pins the new word's block, 19183, six blocks from the
    // capture's end.
    //
    // **Item 839 moved it past run257's end**: the British take the
    // territory tax twice (`docs/ECONOMY.md` §16), 19182 → 19413. run257's
    // test keeps the move's value diff (19177 and 19183), and run269 was
    // taken to widen the new word's block, 19414.
    //
    // **Item 850 moved it inside run269**: a unit that goes inside in its
    // own work takes its figures' frame (`docs/ANIM.md` §15), 19413 →
    // 19509. run269's test keeps the move's value diff (19414, `1/77`) and
    // pins the new word's block, 19510, in the same walk.
    //
    // **Item 857 moved it past run269's end**: `do_move`'s blocker probe
    // is the quick form (`docs/COLLISION.md` §18), and the trace names
    // `Unit::do_guard+0x8fb`, 19509 → 20007. run269's test keeps the
    // move's value diff (19499, `1/71`), and run277 was taken to widen the
    // new word's block, 20008.
    //
    // **Item 880 moved it past run277's end**: `Group::kill` clears an
    // emptied pool record and an army's group is its slot's record
    // (`docs/GROUPS.md` §30), 20007 → 20782. run277's test keeps the
    // move's value diff (20002, slot 69 and `1/64`..`1/66`), and run289 was
    // taken to widen the new word's block, 20783.
    //
    // **Item 890 moved it past run289's end**: `get_cost`'s wonder arm
    // counts every wonder held or sited (`docs/COSTS.md`, "A wonder is
    // ramped by every wonder"), 20782 → 23182. run289's test keeps the
    // move's value diff (20782, `MAKE[0]`, `[1]` and `[8]` `val`), and
    // run299 was taken to widen the new word's block, 23183.
    //
    // **Item 904 moved it inside run299's window**: `blocked_tcoord`'s rock
    // arm (`docs/AI.md` §78), 23182 → 23420. The same test keeps the move's
    // value diff (23183, `MAKE[4].t` and `1/79`) and widens the new word's
    // block, 23421, and the runway to it.
    //
    // **Item 919 moved it to 24000, the capture's own end**:
    // `get_nearest_farm_type` does not see an unstarted farm site
    // (`docs/AI.md` §79), 23420 → 24000. run299's test keeps the move's
    // value diff (23421, `1/78` and `1/80`), and run96, the last blocks
    // any dump holds, is widened whole.
    (
        "LONG_WORD_EAST_INDIES",
        LONG_WORD_EAST_INDIES,
        Some("run96_s_word_frame_is_widened_whole"),
        919,
        Some(WIDENING_EAST_INDIES_END),
    ),
    // Item 448 paid the widening 442 owed: `run100_s_word_block_is_every_
    // record_the_dump_carries` compares every field of every record run100
    // carries on the word's own block, both directions and ungated by the
    // position — on **10162** it was fifteen rows, all of them `1/38`
    // (`docs/AI.md` §54). Item 456 closed those fifteen and moved the word
    // to **10232**; the same test's window was widened to straddle the new
    // word rather than left naming a block this word has left, which is
    // parked 449's lesson applied at the move. The row it replaced named
    // `run100_s_word_frame_is_the_original_s`, which widens **9382** and
    // went stale by succeeding when the word moved 651 frames past it;
    // the guard checks that a named test exists, not that it widens the
    // current word, so that stale name passed and read as pinned
    // (parked 449).
    //
    // Item 463 moved it to **10233** and widened the record itself: the
    // `UNITDATA` line the whole item turned on — `recharging`, the reload
    // clock — was not in the comparison at all, so a squad that kept a
    // dead target's order for the length of its reload read as a pathing
    // divergence for two items. It agrees on every AI unit of all 908
    // blocks now, which is what says the kill's *timing* is the
    // original's and not a coincidence.
    //
    // Item 464 held the word and widened it again: `myhits` is the
    // record's **maximum** and `damage` the accumulator beside it, and
    // this comparison read the first as "hits left" — so it agreed only
    // for an untouched unit and printed every wound as a divergence.
    // `hits_left` and `myhits` are both rows now, 54,000 more
    // comparisons, and both agree on all 909 blocks.
    //
    // Item 487 moved the word 10244 → **10277** and moved the window's
    // ceiling with it, 10247 → 10290, in the same landing — parked 449's
    // lesson applied at the move. The widening is what killed item 483's
    // reading before a line of it was implemented: 483 wrote "`1/29`
    // drops its move order on 10241" and the record says the opposite —
    // `order:kind ours 10 theirs 1` is **this crate** still holding an
    // `ATTACK` where the original is already walking, and the dump's own
    // `1/29` never moves in this crate at all. The frame was right and
    // the mechanism was not, which is `docs/DECISIONS.md` 42 for the
    // fourth time in this chain.
    //
    // Item 489 moved it 10277 → **10294** and the ceiling 10290 →
    // 10307. Here the frame was right and the row 487 declined to call a
    // mechanism *was* the mechanism: the soft one-shot on both raiders
    // and `1/40`'s hard `collide_o 41` are the same arm, seen from the
    // two sides. What the widening added this time was the **position
    // gate** — `1/41 pos` parts on 10279, so its `half_step` row on
    // 10278 is read on a unit still standing where the original's does,
    // which is the only reason it could be trusted at all
    // (`docs/COLLISION.md` §8.4, §11.1).
    //
    // Item 494 moved it 10294 → **10303** and the ceiling 10307 →
    // 10316, and this time the widening's value was that it ran
    // **wider than the booking**: 489 booked block 10295's six rows of
    // `0/5`, and the re-run over the same window printed four more on
    // **10294** — the arrival turn's `heading`, `dest_angle` and
    // `g.des_angle` — and, sixty blocks under them, item 464's three on
    // **10234**. Those three are the cause and the other ten the
    // consequence: the human's idle wait is `peasants_wait`'s *switch*
    // and not its value, so a citizen re-tasked at `idle == 2` carried a
    // `GATHERORDER` under its flight and could never arrive holding the
    // single order [`sim::Sim::arrive`] faces the order's angle for
    // (`docs/ORDERS.md` §21). One number closed all thirteen.
    //
    // **Item 518 moved it 10834 → 11185, past every dump on disk**:
    // run100 ends on block 10899, so no test can widen 11185 whole, and
    // the row names the item that owes it — 520, booked for the capture.
    // `run100_s_word_block_is_every_record_the_dump_carries` still walks
    // [`WIDENING_GREAT_LAKES`], and 10242, 10243 and 10835 are pinned
    // empty there — the value diff beside this move.
    //
    // **Item 520 paid it**: run123 is the same game at `LEADERS=9` over
    // [`WIDENING_GREAT_LAKES_MARKET`], and the test compares every unit
    // record and the whole leader record on every block of it. The
    // readings the stanza named died three of four on the word's own
    // block — the purse, the commerce level, the stock — and the one left
    // is slot 1 of the make list: an emptied Merchant slot in the
    // original, a Cataphract here (`docs/ECONOMY.md` §14).
    //
    // **Item 327 moved it 11185 → 11531, past every dump on disk again**:
    // run123 ends on block 11459. The Merchant offer closed 11185's slot 1
    // (`docs/AI.md` §55), and run123's test keeps that block as the value
    // diff of the move, keyed on its own `WORD_BLOCK` rather than on the
    // headline.
    //
    // **Item 533 paid it**: run125 is the same game at run123's detail over
    // [11440, 11599], and `run125_s_word_frame_is_widened_whole` walks it
    // from run123's 11250 — under army 1's squad march — so the window is
    // [`WIDENING_GREAT_LAKES_ARMY`]. The word's two blocks part on one unit,
    // `1/34`, which reaches its `ATTACK_TO` point on block 11531 here and
    // 11533 in the original (`docs/GROUPS.md` §20).
    //
    // **Item 539 moved the word to 11582, still inside run125**, and the
    // same test holds the new word's block: every key first parting on
    // 11580..=11583, both directions, with 11531's pinned empty as the
    // move's value diff (`docs/GROUPS.md` §21).
    //
    // **Item 545 moved it 11582 → 11757, past run125's last block
    // (11599)**, so the widening is owed a capture and this row names the
    // item that owes it and no test. The same test keeps 11583 as the
    // move's value diff (`docs/AI.md` §56), on its own literal rather than
    // on the headline.
    //
    // **Item 554 paid it**: run130 is the same game at run125's detail
    // over [11560, 11799], and `run130_s_word_frame_is_widened_whole`
    // walks it from run123's 11400, under army 2's first pool parting, so
    // the window is [`WIDENING_GREAT_LAKES_ARMY_TWO`]. The word's block
    // parts on `1/62`, which stops against `1/23` a frame late because it
    // walks a detour planned around `1/64`, and `1/64` stands 21/20 behind
    // the original's from army 2's group order of frame 11512
    // (`docs/GROUPS.md` §22).
    //
    // **Item 557 moved it 11757 → 11806, past run130's last block
    // (11799)**, so the widening is owed a capture again and this row names
    // the item that owes it and no test. The same test keeps 11758 pinned
    // empty as the move's value diff (`docs/GROUPS.md` §23), on its own
    // `GREAT_LAKES_ARMY_TWO_BLOCK` rather than on the headline.
    //
    // **Item 560 paid it**: run135 is run134's line over [11760, 11859],
    // and `run135_s_word_frame_is_widened_whole` walks it from run123's
    // 11400 across four captures, with every player-1 pool list on
    // run135's blocks, so the window is [`WIDENING_GREAT_LAKES_CROSSING`].
    // The word's block parts on `1/37` alone: it carries the soft
    // one-shot out of a sweep that also found `1/64` hard, and steps
    // where the original's waits (`docs/COLLISION.md` §12).
    //
    // **And item 560 moved it 11806 → 11903, past run135's last block
    // (11859)**, so the widening is owed a capture again and this row
    // names the item that owes it and no test. The same test keeps 11807
    // pinned empty, with every block after it, as the move's value diff,
    // on its own `GREAT_LAKES_CROSSING_BLOCK`.
    //
    // **Item 563 paid it**: run136 is run135's line over [11840, 11959],
    // and `run136_s_word_frame_is_widened_whole` walks it from run123's
    // 11400 across five captures, so the window is
    // [`WIDENING_GREAT_LAKES_DETOUR`]. The word's blocks part first on
    // `1/62`'s path on 11902: its flag-2 detour round `1/27` goes north in
    // the original and south here, and `1/64` waits on it there and steps
    // and stops here (`docs/PATHFINDER.md` §23).
    //
    // **Item 566 moved it 11903 → 12038, past run136's last block
    // (11959)**, so the widening is owed a capture again and this row
    // names the item that owes it (571) and no test.
    // `run136_s_word_frame_is_widened_whole` keeps 11902..11921 pinned
    // empty as the move's value diff, and pins block 11922's 29 rows —
    // army 1's squad stopping in the original and walking here, which
    // spends no draw — as the nearest parting (`docs/PATHFINDER.md` §24.6).
    //
    // **Item 571 paid it**: run163 is run136's line over [11950, 12399],
    // and `run163_s_word_frame_is_widened_whole` walks it from run123's
    // 11400 across six captures, so the window is
    // [`WIDENING_GREAT_LAKES_UPGRADE`]. The word's block parts on `1/62`,
    // which stands against `1/64` in the original and walks here; the
    // chain runs back to 11922, where who=1's barracks research converts
    // the nine and the original's `Guy::init_real` stands them
    // (`docs/ANIM.md` §11). With the stand, the word moved **12038 →
    // 12135**, inside the same window (block 12136), and the test pins
    // the move's value diff and the new word's block both.
    //
    // **Item 657 moved it 12135 → 12184**, inside the same window again
    // (block 12185): `release_mustering` reads the Military library level,
    // not the age (`docs/ARMY.md` §20). The test pins 12136 empty for
    // `1/68` as the move's value diff, and the new word's chain from 12059
    // to its block.
    //
    // Item 661 moved it **12184 → 12429**, past run163's last block (12399)
    // and past every Great Lakes dump on disk: a Civic level seats who=1's
    // Barracks and Stable in Norwich (`docs/AI.md` §63). run163's test
    // keeps the move's value diff, 12181–12185 empty. Item 669 owes the
    // capture and its widening.
    //
    // **Item 669 paid it**: run174 is run163's line over [12390, 12899],
    // and `run174_s_word_frame_is_widened_whole` walks it from run123's
    // 11400 across seven captures, so the window is
    // [`WIDENING_GREAT_LAKES_CIVIC`]. The word's block parts on `1/67`,
    // which hard-collides with `1/68` here and walks on in the original;
    // `1/68` walks a leg the original does not, because its tile plan on
    // 12322 dropped the group's exact formation point. With the unwind
    // read as the listing has it, the word moved **12429 → 12536**, inside
    // the same window (block 12537), and the test pins the move's value
    // diff and the new word's block both.
    //
    // **Item 673 moved it 12536 → 12897**, inside the same window again
    // (block 12898, run174's last but one): a failed unit-grid search
    // spares an action-bit move too (`docs/PATHFINDER.md` §21.6). The
    // test pins 12537's value diff and `1/41`'s every row on 12898. The
    // next move past 12898 owes a capture.
    //
    // **Item 678 moved it 12897 → 14382**, past run174's last block and
    // past every Great Lakes dump on disk below run80: the pathfinder's
    // block copies (`docs/PATHFINDER.md` §26). run174's test keeps the
    // move's value diff. **Item 678 paid it**: run178 is run174's line
    // over [12894, 14899], and `run178_s_word_frame_is_widened_whole` walks
    // it from run123's 11400 across eight captures, so the window is
    // [`WIDENING_GREAT_LAKES_COPY`] and the test pins the word's block.
    //
    // **Item 688 moved it 14382 → 14529**, inside the same window again
    // (block 14530): a founded city wears the site values down
    // (`docs/AI.md` §67). The test pins the new word's block and keeps the
    // move's value diff on 14383.
    //
    // **Item 695 moved it 14529 → 14650**, inside the same window again
    // (block 14651): the caravan verifies a road the stray-road sweep took
    // (`docs/ROADS.md` §10). The test pins the new word's block and keeps
    // the move's value diff on 14530.
    //
    // **Item 698 moved it 14650 → 14982**, past run178's last block
    // (14899): a gatherer on a suspended search gives its walk up
    // (`docs/COLLISION.md` §15). run178's test keeps the move's value diff
    // on 14651. **Item 698 paid it**: run192 is run178's line over
    // [14894, 15039], and `run192_s_word_frame_is_widened_whole` walks it
    // from run123's 11400 across nine captures, so the window is
    // [`WIDENING_GREAT_LAKES_BIRTH`] and the test pins the word's block.
    //
    // **Item 706 moved it 14982 → 15175**, past run192's last block
    // (15039): the nation graft table and the Senate's government patriot
    // (`docs/TECH.md` §"The graft table", §"The government patriot").
    // run192's test keeps the move's value diff on 14946 and 14983. **Item
    // 706 paid it**: run196 is run192's line over [15034, 15232], and
    // `run196_s_word_frame_is_widened_whole` walks it from run123's 11400
    // across ten captures, so the window is [`WIDENING_GREAT_LAKES_PATRIOT`]
    // and the test pins the word's block.
    //
    // **Item 711 moved it 15175 → 15383**, past run196's last block
    // (15232): a unit's own mirror, `unit_masks & 2`, which `do_guard`
    // reads off its target (`docs/GROUPS.md` §25). run196's test keeps
    // the move's value diff on 15095. **Item 711 paid it**: run202 is
    // run196's line over [15227, 15440], and
    // `run202_s_word_frame_is_widened_whole` walks it from run123's 11400
    // across eleven captures, so the window is
    // [`WIDENING_GREAT_LAKES_MIRROR`] and the test pins the word's block.
    //
    // **Item 715 moved it 15383 → 15384**, inside run202: `Wall::process`'s
    // site recruiter (`docs/AI.md` §69). The same test pins the new word's
    // block, 15385, and keeps the move's value diff on 15383 and 15384.
    //
    // **Item 722 moved it 15384 → 15608**, past run202's last block
    // (15440): `CityData::num_wonders` counts a wonder site (`docs/AI.md`
    // §70). run202's test keeps the move's value diff on 15385..15440.
    // **Item 722 paid it**: run211 is run202's line over [15435, 15859],
    // and `run211_s_word_frame_is_widened_whole` walks it from run123's
    // 11400 across twelve captures, so the window is
    // [`WIDENING_GREAT_LAKES_WONDER`] and the test pins the word's block.
    //
    // **Item 729 moved it 15608 → 15619**, inside run211:
    // `Object::take_damage` stamps the struck owner's `frame_attacked`
    // (`docs/AI.md` §71). The same test pins the new word's block, 15620,
    // and keeps the move's value diff on 15608 and 15609.
    //
    // **Item 736 moved it 15619 → 16460**, past run211's last block
    // (15859): `action_siege_attack_to`'s sub-group lays out on its own
    // cleared record (`docs/GROUPS.md` §26). run211's test keeps the
    // move's value diff (nothing parts on 15441..15859). **Item 736 paid
    // it**: run218 is run211's line over [15854, 16711], and
    // `run218_s_word_frame_is_widened_whole` walks it from run123's 11400
    // across thirteen captures and pins the word's block.
    //
    // **Item 742 moved it 16460 → 17099**, past run218's last block
    // (16711): `move_step`'s give-up takes no step (`docs/COLLISION.md`
    // §17). run218's test keeps the move's value diff (nothing parts on
    // 15860..16711). **Item 742 paid it**: run226 is run218's line over
    // [16706, 17350], and `run226_s_word_frame_is_widened_whole` walks it
    // from run123's 11400 across fourteen captures and pins the word's
    // block.
    //
    // **Item 757 moved it 17099 → 17128**, inside run226: the Pyramids'
    // commerce cap and food terms (`docs/ECONOMY.md` §15). The same test
    // pins the new word's block, 17129, and keeps the move's value diff.
    //
    // **Item 776 moved it 17128 → 17181**, inside run226: `invalid_loc`'s
    // cell arm under `valid_wcoord` (`docs/PATHFINDER.md` §27). The same
    // test pins the new word's block, 17182, and keeps the move's value
    // diff (nothing parts on 17088..17181).
    //
    // **Item 785 moved it 17181 → 20568**, past run226's last block:
    // `wonder_mark`'s writer (`docs/AI.md` §75). run226's test keeps the
    // move's value diff (nothing parts on run226's own blocks). **Item 785
    // paid it**: run243 is run226's line over [20500, 20819), sized to the
    // word with no dump over 17351..20499, and
    // `run243_s_word_frame_is_widened_whole` walks run226's last six
    // blocks and run243 whole and pins the word's block.
    //
    // **Item 795 moved it 20568 → 20800**, inside run243: `do_move`'s TAKE
    // reads the stack again (`docs/GROUPS.md` §32). The same test pins
    // the new word's block, 20801, and `run294_s_departure_is_widened_
    // whole` (run294, 19840..19999, a bisection of the gap) keeps the
    // move's value diff. run243's runway past the new word is 18 blocks.
    //
    // **Item 899 moved it 20800 → 24000**, the trace's own end:
    // `find_wpath`'s `is_attacking` (`docs/PATHFINDER.md` §29). No frame of
    // run53's trace parts. `run80_s_word_frame_is_widened_whole` widens
    // run80, 23960..24001, the last blocks any dump holds, and pins the
    // end; run243's and run294's tests keep the move's value diff.
    (
        "LONG_WORD_GREAT_LAKES",
        LONG_WORD_GREAT_LAKES,
        Some("run80_s_word_frame_is_widened_whole"),
        899,
        Some(WIDENING_GREAT_LAKES_END),
    ),
    // Item 445 paid the widening chapter one had never had: the word
    // stood at 626 from item 405 on, and every test behind it pinned one
    // mechanism (the seating, the reach, the hit, the hand-off), not the
    // cast. `docs/COMBAT.md` §48.
    (
        "GOLDEN_WORD_CHAPTER_ONE",
        GOLDEN_WORD_CHAPTER_ONE,
        Some("chapter_one_s_word_frame_is_widened_whole"),
        445,
        Some(WIDENING_CHAPTER_ONE),
    ),
    // Item 447 moved this word 616 → 624 and wrote its widening in the
    // same landing rather than leaving the row owing one — the lesson
    // parked 449 drew on Great Lakes the same day, applied at the move
    // instead of after it. The name that stood here was item 441's, and it
    // widens **616**, a frame this word has left.
    // Item 479 moved it 645 → **680** and widened the new word in the
    // same landing, the third chapter-two move in a row to do so: the
    // window's ceiling is four frames past 680 and its floor is still
    // run112's own first block, which is the only floor that cannot hide
    // a row. Item 481 moved it 680 → **683** on the same terms, and the
    // ceiling's move is what surfaced `1/8`'s death on 683 — four frames
    // past the word is enough to say where the parting opens and not
    // enough to see what the next one is.
    //
    // **Item 484 widened the record rather than the window**, and the
    // map went from three rows to eight with the earliest at **656** —
    // twenty-seven blocks *under* the word. `compare` carried no
    // hit-point row at all, so `myhits`, `damage` and `damage_frac`
    // went uncompared on every capture ever taken and this window was
    // reporting agreement it had never measured for the third distinct
    // reason: the floor (470), the ceiling (481), and now a field
    // missing from the comparison, which no widening of the window
    // could have found. `docs/COMBAT.md` §40.
    //
    // **Item 485 answered it and the answer was two facts.** `recharging`
    // agrees on every unit-frame of the window, so the swing frames were
    // never the fault; `damage_frame` — the dump's own stamp, also new to
    // `compare` — parted by exactly one on both wounded units; and
    // run112's `AMMO` records, printed since the capture was taken and
    // read by nothing, name the launch point. The original's arrows leave
    // the bow hand eighty-odd units ahead of the shooter and this crate's
    // left the shooter's own square, which lengthened four of the window's
    // nine flights by a frame. §7.3's divide is real and it is 684's fact,
    // not 656's. The map goes from eight rows to **five**.
    // `docs/COMBAT.md` §41.
    //
    // **Item 491 moved it 683 → 695** and moved the ceiling with it, 687
    // → 699, the sixth chapter-two move in a row to widen the new word in
    // the same landing. Both halves of 683's parting were real and both
    // were 485's hypotheses: the death draw `Unit::close` takes was
    // named right, and the puncture's mechanism was named wrong. §9.2's
    // "a target that is no longer active has its `hold_frames` bumped" is
    // the **shooter**'s slot, not the target's (`Object::die@00647080`
    // matches on the ammo's `+0x3c`/`+0x40`, which `Ammo::init` fills
    // from the shooter), and it has nothing to do with the puncture. What
    // does is `Ammo::inc_time`'s flag-4 arm, and run112 had printed it
    // since the day the capture was taken: `flags 6` on every arrow at a
    // land unit, `flags 14` and `whom -1 ox -1` on the one that missed.
    // `docs/DECISIONS.md` 42 for the fifth time in this chain.
    //
    // **Item 496 widened the record rather than the window again**, and
    // the map's first parting went 686 → **684**: the three `order` rows
    // move 696 → 684 because `compare_orders` reported a target only when
    // *both* sides named one, so this crate's attack order carrying
    // nothing against the dump's `ox 8 whom 1` read as agreement for the
    // twelve frames between `1/8`'s death and the bowmen's next reload.
    // The same shape item 462 fixed one level down in `unit_ids`.
    // `docs/COMBAT.md` §43.
    //
    // **Item 510 widened the record a third time, and it was the biggest
    // hole yet**: the walk had never built a `GUY` row at all, and
    // `compare` builds none either, so the *animation clock* — the record
    // chapter two's word has been spent in since 695 — was compared
    // nowhere. Worse, run112 is a `GUYS=2` capture and prints none of it,
    // so a walk that had built the rows would still have compared
    // `Some(ours)` against `None` on every one. The clock now comes from
    // run118, the same game at `GUYS=4`, keyed and asserted block by
    // block. Eleven rows became thirty-nine. `docs/COMBAT.md` §45.
    //
    // **Item 523 widened the record a fourth time** (`o_up`, `o_down`)
    // and the window to the whole of run112, because the word reached the
    // capture's end: 762 → 900. Twenty rows became eleven, the two
    // standing residues. `docs/COMBAT.md` §47.
    (
        "GOLDEN_WORD_CHAPTER_TWO",
        GOLDEN_WORD_CHAPTER_TWO,
        Some("chapter_two_s_word_frame_is_widened_whole"),
        523,
        Some(WIDENING_CHAPTER_TWO),
    ),
    (
        "GOLDEN_WORD_CHAPTER_FIVE",
        GOLDEN_WORD_CHAPTER_FIVE,
        Some("chapter_five_s_word_frame_is_widened_whole"),
        535,
        Some(WIDENING_CHAPTER_FIVE),
    ),
    (
        "GOLDEN_WORD_CHAPTER_FOUR",
        GOLDEN_WORD_CHAPTER_FOUR,
        Some("chapter_four_s_word_frame_is_widened_whole"),
        567,
        Some(WIDENING_CHAPTER_FOUR),
    ),
    // Item 648: run168, chapter six's first walk, on the Bomber's birth.
    // Item 652 closed it at 900 with `bird` staged, and widened run168 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIX",
        GOLDEN_WORD_CHAPTER_SIX,
        Some("chapter_six_s_word_frame_is_widened_whole"),
        652,
        Some(WIDENING_CHAPTER_SIX),
    ),
    // Item 651: run175, chapter six-b's first walk, on the Fighter's
    // arrival at its attack point beside the enemy Airbase. Item 680
    // closed it at 1250 (a building target's re-search) and widened
    // run175 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIX_B",
        GOLDEN_WORD_CHAPTER_SIX_B,
        Some("chapter_six_b_s_word_frame_is_widened_whole"),
        680,
        Some(WIDENING_CHAPTER_SIX_B),
    ),
    // Item 676: run180, chapter nine's first walk, on the Chariot's
    // re-plan at the sand — the first issuer chapter; closed at 1100 by
    // the same item (a human's fog arm and `find_wpath` pop).
    (
        "GOLDEN_WORD_CHAPTER_NINE",
        GOLDEN_WORD_CHAPTER_NINE,
        Some("chapter_nine_s_word_frame_is_widened_whole"),
        676,
        Some(WIDENING_CHAPTER_NINE),
    ),
    // Item 693: run184, chapter ten's first walk, on the chariot's idle
    // animation where the original's walks its patrol's first leg; closed
    // at 1250 by the same item (the ground patrol, built).
    (
        "GOLDEN_WORD_CHAPTER_TEN",
        GOLDEN_WORD_CHAPTER_TEN,
        Some("chapter_ten_s_word_frame_is_widened_whole"),
        693,
        Some(WIDENING_CHAPTER_TEN),
    ),
    // Item 696: run190, chapter eleven's first walk at 724, on the wagon's
    // first steps under a player's move pushing its guard; 734 by the
    // land push and the escort's soft row, the same pair one step on.
    (
        "GOLDEN_WORD_CHAPTER_ELEVEN",
        GOLDEN_WORD_CHAPTER_ELEVEN,
        Some("chapter_eleven_s_word_frame_is_widened_whole"),
        696,
        Some(WIDENING_CHAPTER_ELEVEN),
    ),
    // Item 714: run204, chapter twelve's first walk at 717, on the
    // follow this crate could not take: the chariot's first leg on 711.
    // Closed at 1150 by the same item (the follow, built).
    (
        "GOLDEN_WORD_CHAPTER_TWELVE",
        GOLDEN_WORD_CHAPTER_TWELVE,
        Some("chapter_twelve_s_word_frame_is_widened_whole"),
        714,
        Some(WIDENING_CHAPTER_TWELVE),
    ),
    // Item 718: run208, chapter thirteen's first walk at 640, on the
    // garrison this crate could not take: the chariot's leg on 622.
    (
        "GOLDEN_WORD_CHAPTER_THIRTEEN",
        GOLDEN_WORD_CHAPTER_THIRTEEN,
        Some("chapter_thirteen_s_word_frame_is_widened_whole"),
        718,
        Some(WIDENING_CHAPTER_THIRTEEN),
    ),
    // Item 723: run210, chapter fourteen's first walk at 631, on the
    // formation this crate could not take: the leader's idle roll on its
    // Envelop slot, its plain move laid on 622. Closed at 1150 by the
    // same item (the formation command, an equal group's slot kept, and
    // the replay to `orig`).
    (
        "GOLDEN_WORD_CHAPTER_FOURTEEN",
        GOLDEN_WORD_CHAPTER_FOURTEEN,
        Some("chapter_fourteen_s_word_frame_is_widened_whole"),
        723,
        Some(WIDENING_CHAPTER_FOURTEEN),
    ),
    // Item 731: run215, chapter fifteen's first walk at 753, on the
    // attack this crate could not take: the six's `ATTACKORDER`s laid on
    // 736, the charge's first roll on 753; and the first golden pool,
    // widened on the same blocks. Closed at 1250 by the same item (the
    // attack command entered, a fresh slot's stamp).
    (
        "GOLDEN_WORD_CHAPTER_FIFTEEN",
        GOLDEN_WORD_CHAPTER_FIFTEEN,
        Some("chapter_fifteen_s_word_frame_is_widened_whole"),
        731,
        Some(WIDENING_CHAPTER_FIFTEEN),
    ),
    // Item 738: run219, chapter sixteen's first walk at 838, on the
    // re-issue behind a goody-box leg: `finish_insert` replays a plain
    // move to its `orig`, which this crate did not carry; the chariot's
    // plan goal on 685, its arrival on 838; and the pool on the same
    // blocks. Closed at 1250 by the same item (`orig` carried).
    (
        "GOLDEN_WORD_CHAPTER_SIXTEEN",
        GOLDEN_WORD_CHAPTER_SIXTEEN,
        Some("chapter_sixteen_s_word_frame_is_widened_whole"),
        738,
        Some(WIDENING_CHAPTER_SIXTEEN),
    ),
    // Item 746: run223, chapter seventeen's first walk at 642, on the
    // flight this crate did not take: the Fighter's first `cruising_alt`
    // draw on its strafe home. Item 759 flew the flight home and moved
    // the word to 805, the first bomb, and widened it whole on
    // (605, 807): the first value parting is the pair's patrol on 666.
    // Item 770 released the strafe's round and closed it at 1400, widened
    // on run223 whole: what stands is the tank from 1212 (parked 765).
    (
        "GOLDEN_WORD_CHAPTER_SEVENTEEN",
        GOLDEN_WORD_CHAPTER_SEVENTEEN,
        Some("chapter_seventeen_s_word_frame_is_widened_whole"),
        770,
        Some(WIDENING_CHAPTER_SEVENTEEN),
    ),
    // Item 779: run241, chapter eighteen's first walk at 642, on the
    // build command this crate did not take: an idle citizen's animation
    // roll where the original's walks to its site; the sites, the prices
    // and each builder's two orders on 622 and 642. Closed at 1450 by the
    // same item (the command entered, a human's approach a move).
    (
        "GOLDEN_WORD_CHAPTER_EIGHTEEN",
        GOLDEN_WORD_CHAPTER_EIGHTEEN,
        Some("chapter_eighteen_s_word_frame_is_widened_whole"),
        779,
        Some(WIDENING_CHAPTER_EIGHTEEN),
    ),
    // Item 790: run245, chapter nineteen's first walk at 669, on the spell
    // command this crate did not take: an idle Spy's animation roll where
    // the original's walks to its ring spot; its cast and move on 622.
    // Closed at 1100 with the command entered; the widening is run245
    // whole.
    (
        "GOLDEN_WORD_CHAPTER_NINETEEN",
        GOLDEN_WORD_CHAPTER_NINETEEN,
        Some("chapter_nineteen_s_word_frame_is_widened_whole"),
        790,
        Some(WIDENING_CHAPTER_NINETEEN),
    ),
    // Item 803: run249, chapter twenty's first walk, closed at 1300: the
    // set-transport command entered with the chapter, before the capture;
    // the widening is run249 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY",
        GOLDEN_WORD_CHAPTER_TWENTY,
        Some("chapter_twenty_s_word_frame_is_widened_whole"),
        803,
        Some(WIDENING_CHAPTER_TWENTY),
    ),
    // Item 813: run255, chapter twenty-one's first walk, open at 1141:
    // the swarm command entered with the chapter, before the capture; the
    // word past the repair, in the idle citizens' gather walks. Item 824
    // closed it at 1300: a human's found gather drops its group. The
    // widening is run255 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_ONE",
        GOLDEN_WORD_CHAPTER_TWENTY_ONE,
        Some("chapter_twenty_one_s_word_frame_is_widened_whole"),
        824,
        Some(WIDENING_CHAPTER_TWENTY_ONE),
    ),
    // Item 836: run265, chapter twenty-two's first walk, open at 778:
    // the launched Fighter's first redraw; the launch line built in the
    // same item moved it to 923, the Fighter's first attack. Item 842
    // closed it at 1500: the strafer's half altitude and exact round. The
    // widening is run265 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_TWO",
        GOLDEN_WORD_CHAPTER_TWENTY_TWO,
        Some("chapter_twenty_two_s_word_frame_is_widened_whole"),
        836,
        Some(WIDENING_CHAPTER_TWENTY_TWO),
    ),
    // Item 867: run281, chapter twenty-three's first walk.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_THREE",
        GOLDEN_WORD_CHAPTER_TWENTY_THREE,
        Some("chapter_twenty_three_s_word_frame_is_widened_whole"),
        867,
        Some(WIDENING_CHAPTER_TWENTY_THREE),
    ),
    // Item 877: run285, chapter twenty-four's first walk, open at 855:
    // the Hoplites' training, which this crate did not queue; the
    // commands entered in the same item closed it at 1560. The widening
    // is run285 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_FOUR",
        GOLDEN_WORD_CHAPTER_TWENTY_FOUR,
        Some("chapter_twenty_four_s_word_frame_is_widened_whole"),
        877,
        Some(WIDENING_CHAPTER_TWENTY_FOUR),
    ),
    // Item 884: run292, chapter twenty-five's first walk, open at 855:
    // the head Hoplite the original cancelled; the cancel entered in the
    // same item closed it at 1466. The widening is run292 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_FIVE",
        GOLDEN_WORD_CHAPTER_TWENTY_FIVE,
        Some("chapter_twenty_five_s_word_frame_is_widened_whole"),
        884,
        Some(WIDENING_CHAPTER_TWENTY_FIVE),
    ),
    // Item 883: run296, chapter twenty-six's first walk, closed at 1492
    // with the research skipped: the research spends no draw, and the
    // widening's value rows are its measure. The widening is run296 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_SIX",
        GOLDEN_WORD_CHAPTER_TWENTY_SIX,
        Some("chapter_twenty_six_s_word_frame_is_widened_whole"),
        883,
        Some(WIDENING_CHAPTER_TWENTY_SIX),
    ),
    // Item 901: run300, chapter twenty-seven's first walk, open at 1102:
    // the Slingers entry the original re-targets to Javelineers on 922
    // trained a Slinger squad here; the queue loop built in the same item
    // closed it at 1560. The widening is run300 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_SEVEN",
        GOLDEN_WORD_CHAPTER_TWENTY_SEVEN,
        Some("chapter_twenty_seven_s_word_frame_is_widened_whole"),
        901,
        Some(WIDENING_CHAPTER_TWENTY_SEVEN),
    ),
    // Item 888: run304, chapter twenty-eight, two buildings under one
    // command. The widening is run304 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_EIGHT",
        GOLDEN_WORD_CHAPTER_TWENTY_EIGHT,
        Some("chapter_twenty_eight_s_word_frame_is_widened_whole"),
        888,
        Some(WIDENING_CHAPTER_TWENTY_EIGHT),
    ),
    // Item 915: run308, chapter twenty-nine, the repeat launch. The
    // widening is run308 whole.
    (
        "GOLDEN_WORD_CHAPTER_TWENTY_NINE",
        GOLDEN_WORD_CHAPTER_TWENTY_NINE,
        Some("chapter_twenty_nine_s_word_frame_is_widened_whole"),
        915,
        Some(WIDENING_CHAPTER_TWENTY_NINE),
    ),
    // Item 928: run312, chapter thirty, the gather point. The widening
    // is run312 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY",
        GOLDEN_WORD_CHAPTER_THIRTY,
        Some("chapter_thirty_s_word_frame_is_widened_whole"),
        928,
        Some(WIDENING_CHAPTER_THIRTY),
    ),
    // Item 955: run338, chapter thirty-one, the gather point's other
    // arms. The widening is run338 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_ONE",
        GOLDEN_WORD_CHAPTER_THIRTY_ONE,
        Some("chapter_thirty_one_s_word_frame_is_widened_whole"),
        955,
        Some(WIDENING_CHAPTER_THIRTY_ONE),
    ),
    // Item 947: run344, chapter thirty-two, an Airbase's gather point. The
    // widening is run344 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_TWO",
        GOLDEN_WORD_CHAPTER_THIRTY_TWO,
        Some("chapter_thirty_two_s_word_frame_is_widened_whole"),
        947,
        Some(WIDENING_CHAPTER_THIRTY_TWO),
    ),
    // Item 976: run358, chapter thirty-three, an Airbase's launch issuers.
    // The widening is run358 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_THREE",
        GOLDEN_WORD_CHAPTER_THIRTY_THREE,
        Some("chapter_thirty_three_s_word_frame_is_widened_whole"),
        976,
        Some(WIDENING_CHAPTER_THIRTY_THREE),
    ),
    // Item 1009: run362, chapter thirty-four, the launch commands' other
    // arms. The widening is run362 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_FOUR",
        GOLDEN_WORD_CHAPTER_THIRTY_FOUR,
        Some("chapter_thirty_four_s_word_frame_is_widened_whole"),
        1009,
        Some(WIDENING_CHAPTER_THIRTY_FOUR),
    ),
    // Item 1019: run371, chapter thirty-five, the Helicopter's and
    // missiles' launch arms. The widening is run371 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_FIVE",
        GOLDEN_WORD_CHAPTER_THIRTY_FIVE,
        Some("chapter_thirty_five_s_word_frame_is_widened_whole"),
        1019,
        Some(WIDENING_CHAPTER_THIRTY_FIVE),
    ),
    // Item 1078: run390, chapter thirty-six, the missile's other arms.
    // The widening is run390 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_SIX",
        GOLDEN_WORD_CHAPTER_THIRTY_SIX,
        Some("chapter_thirty_six_s_word_frame_is_widened_whole"),
        1078,
        Some(WIDENING_CHAPTER_THIRTY_SIX),
    ),
    // Item 1091: run397, chapter thirty-seven, the nuke. The widening is
    // run397 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_SEVEN",
        GOLDEN_WORD_CHAPTER_THIRTY_SEVEN,
        Some("chapter_thirty_seven_s_word_frame_is_widened_whole"),
        1091,
        Some(WIDENING_CHAPTER_THIRTY_SEVEN),
    ),
    // Item 1102: run404, chapter thirty-eight, the air line under fire.
    // The widening is run404 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_EIGHT",
        GOLDEN_WORD_CHAPTER_THIRTY_EIGHT,
        Some("chapter_thirty_eight_s_word_frame_is_widened_whole"),
        1102,
        Some(WIDENING_CHAPTER_THIRTY_EIGHT),
    ),
    // Item 1111: run422, chapter thirty-nine, the spell issuer's
    // untargeted crafts. The widening is run422 whole.
    (
        "GOLDEN_WORD_CHAPTER_THIRTY_NINE",
        GOLDEN_WORD_CHAPTER_THIRTY_NINE,
        Some("chapter_thirty_nine_s_word_frame_is_widened_whole"),
        1111,
        Some(WIDENING_CHAPTER_THIRTY_NINE),
    ),
    // Items 1310 and 1350: run514, chapter forty-seven, the Keep on a
    // standing Tower site, a squad ashore facing away from its barge, and
    // an age's snap mid-move; closed at 1400. The widening is run514 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_SEVEN",
        GOLDEN_WORD_CHAPTER_FORTY_SEVEN,
        Some("chapter_forty_seven_s_word_frame_is_widened_whole"),
        1350,
        Some(WIDENING_CHAPTER_FORTY_SEVEN),
    ),
    // Item 1358: run551, chapter forty-eight, a who=1 Tower site on who=0's
    // land, struck and bombed while its builders work. The widening is
    // run551 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_EIGHT",
        GOLDEN_WORD_CHAPTER_FORTY_EIGHT,
        Some("chapter_forty_eight_s_word_frame_is_widened_whole"),
        1358,
        Some(WIDENING_CHAPTER_FORTY_EIGHT),
    ),
    // Item 1404: run577, chapter fifty, two Stockades at the first age and a
    // group attack-move through their range. The widening is run577 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY",
        GOLDEN_WORD_CHAPTER_FIFTY,
        Some("chapter_fifty_s_word_frame_is_widened_whole"),
        1404,
        Some(WIDENING_CHAPTER_FIFTY),
    ),
    // Item 1423: run582, chapter fifty-one, chapter fifty's script a frame
    // earlier. The widening is run582 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_ONE",
        GOLDEN_WORD_CHAPTER_FIFTY_ONE,
        Some("chapter_fifty_one_s_word_frame_is_widened_whole"),
        1423,
        Some(WIDENING_CHAPTER_FIFTY_ONE),
    ),
    // Item 1707: run771, chapter fifty-three. The widening is run771 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_THREE",
        GOLDEN_WORD_CHAPTER_FIFTY_THREE,
        Some("chapter_fifty_three_s_word_frame_is_widened_whole"),
        1707,
        Some(WIDENING_CHAPTER_FIFTY_THREE),
    ),
    // Item 1798: run783, chapter fifty-five. The widening is run783 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_FIVE",
        GOLDEN_WORD_CHAPTER_FIFTY_FIVE,
        Some("chapter_fifty_five_s_word_frame_is_widened_whole"),
        1798,
        Some(WIDENING_CHAPTER_FIFTY_FIVE),
    ),
    // Item 1829: run786, chapter fifty-six. The widening is run786 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_SIX",
        GOLDEN_WORD_CHAPTER_FIFTY_SIX,
        Some("chapter_fifty_six_s_word_frame_is_widened_whole"),
        1829,
        Some(WIDENING_CHAPTER_FIFTY_SIX),
    ),
    // Item 1863: run791, chapter fifty-seven. The widening is run791 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_SEVEN",
        GOLDEN_WORD_CHAPTER_FIFTY_SEVEN,
        Some("chapter_fifty_seven_s_word_frame_is_widened_whole"),
        1863,
        Some(WIDENING_CHAPTER_FIFTY_SEVEN),
    ),
    // Item 1960: run801, chapter fifty-nine. The widening is run801 whole.
    (
        "GOLDEN_WORD_CHAPTER_FIFTY_NINE",
        GOLDEN_WORD_CHAPTER_FIFTY_NINE,
        Some("chapter_fifty_nine_s_word_frame_is_widened_whole"),
        1960,
        Some(WIDENING_CHAPTER_FIFTY_NINE),
    ),
    // Item 2032: run814, chapter sixty-one; closed at 1000 by item 2099. The
    // widening is run814 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_ONE",
        GOLDEN_WORD_CHAPTER_SIXTY_ONE,
        Some("chapter_sixty_one_s_word_frame_is_widened_whole"),
        2032,
        Some(WIDENING_CHAPTER_SIXTY_ONE),
    ),
    // Item 2066: run818, chapter sixty-two; closed at 1000 by item 2117.
    // The widening is run818 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_TWO",
        GOLDEN_WORD_CHAPTER_SIXTY_TWO,
        Some("chapter_sixty_two_s_word_frame_is_widened_whole"),
        2066,
        Some(WIDENING_CHAPTER_SIXTY_TWO),
    ),
    // Item 2131: run827, chapter sixty-three, a shift-queued move laid out
    // from a Follow's leader. The widening is run827 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_THREE",
        GOLDEN_WORD_CHAPTER_SIXTY_THREE,
        Some("chapter_sixty_three_s_word_frame_is_widened_whole"),
        2131,
        Some(WIDENING_CHAPTER_SIXTY_THREE),
    ),
    // Item 2165: run835, chapter sixty-four, the Bark's bit and a player's
    // stance button; open at 637 (6 draws here, 10 there), closed at 820
    // by item 2205 (the trace's end). The widening is run835 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_FOUR",
        GOLDEN_WORD_CHAPTER_SIXTY_FOUR,
        Some("chapter_sixty_four_s_word_frame_is_widened_whole"),
        2165,
        Some(WIDENING_CHAPTER_SIXTY_FOUR),
    ),
    // Item 2235: run843, chapter sixty-five, the city alarm's heavy arms
    // on a computer's second city. The widening is run843 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_FIVE",
        GOLDEN_WORD_CHAPTER_SIXTY_FIVE,
        Some("chapter_sixty_five_s_word_frame_is_widened_whole"),
        2235,
        Some(WIDENING_CHAPTER_SIXTY_FIVE),
    ),
    // Item 2331: run845, chapter sixty-seven, a Stable's unit under
    // Monarchy. The widening is run845 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_SEVEN",
        GOLDEN_WORD_CHAPTER_SIXTY_SEVEN,
        Some("chapter_sixty_seven_s_word_frame_is_widened_whole"),
        2331,
        Some(WIDENING_CHAPTER_SIXTY_SEVEN),
    ),
    // Item 2357: run852, chapter sixty-eight, Socialism's price and a live
    // military discount. The widening is run852 whole.
    (
        "GOLDEN_WORD_CHAPTER_SIXTY_EIGHT",
        GOLDEN_WORD_CHAPTER_SIXTY_EIGHT,
        Some("chapter_sixty_eight_s_word_frame_is_widened_whole"),
        2357,
        Some(WIDENING_CHAPTER_SIXTY_EIGHT),
    ),
    // Item 2436: run858, chapter seventy-one, the Senate's patriot at 659
    // hits. The widening is run858 whole.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_ONE",
        GOLDEN_WORD_CHAPTER_SEVENTY_ONE,
        Some("chapter_seventy_one_s_word_frame_is_widened_whole"),
        2436,
        Some(WIDENING_CHAPTER_SEVENTY_ONE),
    ),
    // Item 2448: run859, chapter seventy-two, the Senate's second
    // government. The widening is run859 whole.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_TWO",
        GOLDEN_WORD_CHAPTER_SEVENTY_TWO,
        Some("chapter_seventy_two_s_word_frame_is_widened_whole"),
        2448,
        Some(WIDENING_CHAPTER_SEVENTY_TWO),
    ),
    // Item 2474: run860, chapter seventy-three, a wonder finished on a
    // human. The widening is run860 whole.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_THREE",
        GOLDEN_WORD_CHAPTER_SEVENTY_THREE,
        Some("chapter_seventy_three_s_word_frame_is_widened_whole"),
        2474,
        Some(WIDENING_CHAPTER_SEVENTY_THREE),
    ),
    // Item 2500: run864, chapter seventy-four, `finish` on a human's
    // Library. The widening is run864 whole.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_FOUR",
        GOLDEN_WORD_CHAPTER_SEVENTY_FOUR,
        Some("chapter_seventy_four_s_word_frame_is_widened_whole"),
        2500,
        Some(WIDENING_CHAPTER_SEVENTY_FOUR),
    ),
    // Item 2519: run868, chapter seventy-five, `finish` behind a capped
    // unit head. The widening is run868 whole.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_FIVE",
        GOLDEN_WORD_CHAPTER_SEVENTY_FIVE,
        Some("chapter_seventy_five_s_word_frame_is_widened_whole"),
        2519,
        Some(WIDENING_CHAPTER_SEVENTY_FIVE),
    ),
    // Item 2572: run871, chapter seventy-six, the President's train arm.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_SIX",
        GOLDEN_WORD_CHAPTER_SEVENTY_SIX,
        Some("chapter_seventy_six_s_word_frame_is_widened_whole"),
        2572,
        Some(WIDENING_CHAPTER_SEVENTY_SIX),
    ),
    // Item 2598: run872, chapter seventy-seven, the Porcelain Tower's ship arm.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_SEVEN",
        GOLDEN_WORD_CHAPTER_SEVENTY_SEVEN,
        Some("chapter_seventy_seven_s_word_frame_is_widened_whole"),
        2598,
        Some(WIDENING_CHAPTER_SEVENTY_SEVEN),
    ),
    // Item 2627: run874, chapter seventy-eight, a Helicopter's attack distance.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_EIGHT",
        GOLDEN_WORD_CHAPTER_SEVENTY_EIGHT,
        Some("chapter_seventy_eight_s_word_frame_is_widened_whole"),
        2627,
        Some(WIDENING_CHAPTER_SEVENTY_EIGHT),
    ),
    // Item 2649: run875, chapter seventy-nine, a Biplane's attack distance.
    (
        "GOLDEN_WORD_CHAPTER_SEVENTY_NINE",
        GOLDEN_WORD_CHAPTER_SEVENTY_NINE,
        Some("chapter_seventy_nine_s_word_frame_is_widened_whole"),
        2649,
        Some(WIDENING_CHAPTER_SEVENTY_NINE),
    ),
    // Item 2755: run877, chapter eighty, the stealth arm under `calc_danger`;
    // open at 1198 (the 1000 pass's danger cell, parked 2757).
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY",
        GOLDEN_WORD_CHAPTER_EIGHTY,
        Some("chapter_eighty_s_window_is_widened_whole"),
        2755,
        Some(WIDENING_CHAPTER_EIGHTY),
    ),
    // Item 2832: run880, chapter eighty-five, the cloaked Spy's Bribe; closed
    // at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY_FIVE",
        GOLDEN_WORD_CHAPTER_EIGHTY_FIVE,
        Some("chapter_eighty_five_s_window_is_widened_whole"),
        2832,
        Some(WIDENING_CHAPTER_EIGHTY_FIVE),
    ),
    // Item 2876: run884, chapter eighty-six, the Bribe's control that
    // reaches range; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY_SIX",
        GOLDEN_WORD_CHAPTER_EIGHTY_SIX,
        Some("chapter_eighty_six_s_window_is_widened_whole"),
        2876,
        Some(WIDENING_CHAPTER_EIGHTY_SIX),
    ),
    // Item 2895: run885, chapter eighty-seven, a Bribe on a target outside
    // the caster's owner's sight; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY_SEVEN",
        GOLDEN_WORD_CHAPTER_EIGHTY_SEVEN,
        Some("chapter_eighty_seven_s_window_is_widened_whole"),
        2895,
        Some(WIDENING_CHAPTER_EIGHTY_SEVEN),
    ),
    // Item 2915: run889, chapter eighty-eight, a cast whose target turns
    // invalid on the approach; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY_EIGHT",
        GOLDEN_WORD_CHAPTER_EIGHTY_EIGHT,
        Some("chapter_eighty_eight_s_window_is_widened_whole"),
        2915,
        Some(WIDENING_CHAPTER_EIGHTY_EIGHT),
    ),
    // Item 2930: run890, chapter eighty-nine, a cast arriving at range on a
    // target outside the caster's owner's sight; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_EIGHTY_NINE",
        GOLDEN_WORD_CHAPTER_EIGHTY_NINE,
        Some("chapter_eighty_nine_s_window_is_widened_whole"),
        2930,
        Some(WIDENING_CHAPTER_EIGHTY_NINE),
    ),
    // Item 2949: run892, chapter ninety, the cast's three kill arms; closed
    // at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_NINETY",
        GOLDEN_WORD_CHAPTER_NINETY,
        Some("chapter_ninety_s_window_is_widened_whole"),
        2949,
        Some(WIDENING_CHAPTER_NINETY),
    ),
    // Item 2971: run894, chapter ninety-one, the Sniper's and
    // Counterintelligence's target arms; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_ONE",
        GOLDEN_WORD_CHAPTER_NINETY_ONE,
        Some("chapter_ninety_one_s_window_is_widened_whole"),
        2971,
        Some(WIDENING_CHAPTER_NINETY_ONE),
    ),
    // Item 2994: run911, chapter ninety-two, Sabotage's building arm and its
    // refused unit arm; closed at the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_TWO",
        GOLDEN_WORD_CHAPTER_NINETY_TWO,
        Some("chapter_ninety_two_s_window_is_widened_whole"),
        2994,
        Some(WIDENING_CHAPTER_NINETY_TWO),
    ),
    // Item 3018: run913, chapter ninety-three, Sabotage on a vehicle; closed at
    // the capture's end.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_THREE",
        GOLDEN_WORD_CHAPTER_NINETY_THREE,
        Some("chapter_ninety_three_s_window_is_widened_whole"),
        3018,
        Some(WIDENING_CHAPTER_NINETY_THREE),
    ),
    // Item 3067: run914, chapter ninety-four, Sabotage on an armed vehicle;
    // closed at the capture's end (item 3123: army 0's list takes the Scout's push).
    (
        "GOLDEN_WORD_CHAPTER_NINETY_FOUR",
        GOLDEN_WORD_CHAPTER_NINETY_FOUR,
        Some("chapter_ninety_four_s_window_is_widened_whole"),
        3067,
        Some(WIDENING_CHAPTER_NINETY_FOUR),
    ),
    // Item 3126: run920, chapter ninety-five, Sabotage on a firing Tank.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_FIVE",
        GOLDEN_WORD_CHAPTER_NINETY_FIVE,
        Some("chapter_ninety_five_s_window_is_widened_whole"),
        3126,
        Some(WIDENING_CHAPTER_NINETY_FIVE),
    ),
    // Item 3191: run927, chapter ninety-six, the death object's cull.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_SIX",
        GOLDEN_WORD_CHAPTER_NINETY_SIX,
        Some("chapter_ninety_six_s_window_is_widened_whole"),
        3191,
        Some(WIDENING_CHAPTER_NINETY_SIX),
    ),
    // Item 3209: run929, chapter ninety-seven, a ship's death object.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_SEVEN",
        GOLDEN_WORD_CHAPTER_NINETY_SEVEN,
        Some("chapter_ninety_seven_s_window_is_widened_whole"),
        3209,
        Some(WIDENING_CHAPTER_NINETY_SEVEN),
    ),
    // Item 3223: run931, chapter ninety-eight, a late unit crosses a released disc.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_EIGHT",
        GOLDEN_WORD_CHAPTER_NINETY_EIGHT,
        Some("chapter_ninety_eight_s_window_is_widened_whole"),
        3223,
        Some(WIDENING_CHAPTER_NINETY_EIGHT),
    ),
    // Item 3228: run933, chapter ninety-nine, Sabotage on a Tank.
    (
        "GOLDEN_WORD_CHAPTER_NINETY_NINE",
        GOLDEN_WORD_CHAPTER_NINETY_NINE,
        Some("chapter_ninety_nine_s_window_is_widened_whole"),
        3228,
        Some(WIDENING_CHAPTER_NINETY_NINE),
    ),
    // Item 1393: run576, chapter forty-nine, a Tower's arrow at its owner's
    // third age and a Catapult trained under a queued Bombard; open at 934.
    // The widening is run576 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_NINE",
        GOLDEN_WORD_CHAPTER_FORTY_NINE,
        Some("chapter_forty_nine_s_word_frame_is_widened_whole"),
        1393,
        Some(WIDENING_CHAPTER_FORTY_NINE),
    ),
    // Items 1278 and 1291: run496, chapter forty-six, the squad's landing
    // and `all_gathering`'s prune, closed at 2200. The widening is run496
    // whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_SIX",
        GOLDEN_WORD_CHAPTER_FORTY_SIX,
        Some("chapter_forty_six_s_word_frame_is_widened_whole"),
        1291,
        Some(WIDENING_CHAPTER_FORTY_SIX),
    ),
    // Item 1268: run492, chapter forty-five, `get_cost`'s library-line
    // tail on the golden start. The widening is run492 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_FIVE",
        GOLDEN_WORD_CHAPTER_FORTY_FIVE,
        Some("chapter_forty_five_s_word_frame_is_widened_whole"),
        1268,
        Some(WIDENING_CHAPTER_FORTY_FIVE),
    ),
    // Item 1254: run484, chapter forty-four, the idle search's head on a
    // computer's fleet. The widening is run484 to the word's block and
    // 250 past it.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_FOUR",
        GOLDEN_WORD_CHAPTER_FORTY_FOUR,
        Some("chapter_forty_four_s_word_frame_is_widened_whole"),
        1254,
        Some(WIDENING_CHAPTER_FORTY_FOUR),
    ),
    // Item 1223: run466, chapter forty-three, the landing's arms; closed at
    // 2200 (item 1248). The widening is run466 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_THREE",
        GOLDEN_WORD_CHAPTER_FORTY_THREE,
        Some("chapter_forty_three_s_word_frame_is_widened_whole"),
        1223,
        Some(WIDENING_CHAPTER_FORTY_THREE),
    ),
    // Item 1209: run460, chapter forty-two, a ring of Barracks and four
    // walkers; closed at 1160. The widening is run460 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_TWO",
        GOLDEN_WORD_CHAPTER_FORTY_TWO,
        Some("chapter_forty_two_s_word_frame_is_widened_whole"),
        1209,
        Some(WIDENING_CHAPTER_FORTY_TWO),
    ),
    // Items 1182 and 1200: run437, chapter forty-one, the computer's
    // sortie, the build-site spill and the Biplane's strafes; closed at
    // 1770. The widening is run437 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY_ONE",
        GOLDEN_WORD_CHAPTER_FORTY_ONE,
        Some("chapter_forty_one_s_word_frame_is_widened_whole"),
        1182,
        Some(WIDENING_CHAPTER_FORTY_ONE),
    ),
    // Item 1167: run430, chapter forty, the casts' other arms. The
    // widening is run430 whole.
    (
        "GOLDEN_WORD_CHAPTER_FORTY",
        GOLDEN_WORD_CHAPTER_FORTY,
        Some("chapter_forty_s_word_frame_is_widened_whole"),
        1167,
        Some(WIDENING_CHAPTER_FORTY),
    ),
    // Item 660: run171, chapter eight's first walk, on the Spy's birth.
    (
        "GOLDEN_WORD_CHAPTER_EIGHT",
        GOLDEN_WORD_CHAPTER_EIGHT,
        Some("chapter_eight_s_word_frame_is_widened_whole"),
        660,
        Some(WIDENING_CHAPTER_EIGHT),
    ),
    // Item 587: run145, the catapult's birth frame.
    (
        "GOLDEN_WORD_CHAPTER_THREE",
        GOLDEN_WORD_CHAPTER_THREE,
        Some("chapter_three_s_word_frame_is_widened_whole"),
        587,
        Some(WIDENING_CHAPTER_THREE),
    ),
    // Item 587: run146, chapter three's restage, the chariots' chase.
    (
        "GOLDEN_WORD_CHAPTER_THREE_RESTAGE",
        GOLDEN_WORD_CHAPTER_THREE_RESTAGE,
        Some("chapter_three_s_restage_is_widened_whole"),
        587,
        Some(WIDENING_CHAPTER_THREE_RESTAGE),
    ),
    // Item 578: closed at its first walk, on both run141 and its control.
    (
        "GOLDEN_WORD_CHAPTER_SEVEN",
        GOLDEN_WORD_CHAPTER_SEVEN,
        Some("chapter_seven_s_word_frame_is_widened_whole"),
        578,
        Some(WIDENING_CHAPTER_SEVEN),
    ),
    // Item 628: chapter seven-b, run156, and its control run157 — two
    // words, one widening over both captures.
    (
        "GOLDEN_WORD_CHAPTER_SEVEN_B",
        GOLDEN_WORD_CHAPTER_SEVEN_B,
        Some("chapter_seven_b_s_word_frame_is_widened_whole"),
        628,
        Some(WIDENING_CHAPTER_SEVEN_B),
    ),
    (
        "GOLDEN_WORD_CHAPTER_SEVEN_B_CONTROL",
        GOLDEN_WORD_CHAPTER_SEVEN_B_CONTROL,
        Some("chapter_seven_b_s_word_frame_is_widened_whole"),
        632,
        Some(WIDENING_CHAPTER_SEVEN_B_CONTROL),
    ),
    // **The second pair** (DECISIONS 53 §2, item 971): the AI track's word
    // on run54's and run53's games at Toughest. East Indies' frame-0
    // parting is widened on run349; Great Lakes' shares its frame and its
    // coin.
    // Item 979's harness fix moved both past their windows: East Indies to
    // 1576, widened on run352, and Great Lakes to 3776, on run355. Item
    // 989's close tail moved both again: East Indies to 5606, widened on
    // run357, and Great Lakes to 4555, on run356. Item 1040 moved Great
    // Lakes past run356's window to 4846, widened on run373, and item 1074
    // past run373's to 5105, widened on run396; item 1089 moved it to 5161,
    // inside run396's window, and item 1099 to 5930, the game's end,
    // widened on run403 (its last six blocks) and scored whole on run347's
    // closing state. Item 1106 moved East Indies to 5773, inside run357's
    // window, and re-pinned the word's block there. Item 1115 moved it to 5975,
    // widened on run414, and item 1120 to 6151, inside run414's window.
    // Item 1127 moved it to 6321, past it, widened on run419; item 1143 to
    // 6609, past that, widened on run420; item 1156 to 6743, inside it;
    // item 1164 to 7382, past it, widened on run425; item 1174 to 7512,
    // inside it; item 1185 to 8519, past it, widened on run439; item 1191
    // to 8820, past it, widened on run445; item 1197 to 8907, inside it;
    // item 1214 to 10183, past it, widened on run462; item 1228 to 10185,
    // inside it; item 1243 to 10985, past it, widened on run480; item 1264
    // to 11328, past it, widened on run490; item 1281 to 11549, inside it;
    // item 1297 to 11637, past it, widened on run506; item 1302 to 12582,
    // past it, widened on run508; item 1326 to 13385, past it, widened on
    // run523; item 1341 to 14141, past it, widened on run535; item 1351
    // to 15862, past it, widened on run544; item 1362 to 15883, inside it;
    // item 1370 to 15985, inside it; item 1377 to 16009, inside it; item
    // 1383 to 16160, past it, widened on run572; item 1401 to 16179,
    // inside it; item 1418 to 16482, past it, widened on run579.
    // Item 1481 moved the word to 15344, past run639's window, and widened
    // it on run642 (15339..15351); item 1487 to 16857, past it, widened on
    // run655 (16851..16863); item 1500 to 17171, past it, widened on run657
    // (17165..17177); item 1508 to 17244, past it, widened on run661
    // (17238..17250); item 1514 to 17318, past it, widened on run662
    // (17312..17377), to the game's end; item 1519 to 17379, the trace's
    // end, inside it, its closing state scored by
    // `run600_french_east_indies_closing_state`.
    (
        "THIRD_PAIR_WORD_EAST_INDIES",
        THIRD_PAIR_WORD_EAST_INDIES,
        Some("run667_s_closing_frame_is_widened_whole"),
        1519,
        Some(WIDENING_FRENCH_EAST_INDIES_CLOSING),
    ),
    (
        "THIRD_PAIR_WORD_GREAT_LAKES",
        THIRD_PAIR_WORD_GREAT_LAKES,
        Some("run609_s_closing_frame_is_widened_whole"),
        1444,
        Some(WIDENING_FRENCH_LAKES_CLOSING),
    ),
    (
        "SECOND_WORD_EAST_INDIES",
        SECOND_WORD_EAST_INDIES,
        Some("run594_s_word_frame_is_widened_whole"),
        1441,
        Some(WIDENING_SECOND_EAST_INDIES_18076),
    ),
    (
        "SECOND_WORD_GREAT_LAKES",
        SECOND_WORD_GREAT_LAKES,
        Some("run403_s_word_frame_is_widened_whole"),
        1099,
        Some(WIDENING_SECOND_GREAT_LAKES_5930),
    ),
    // **The third map, Great Sahara** (DECISIONS 54 §3, item 1066): its
    // word was frame 8 on both run382 and run383, and run382 carries every
    // block from 1 to 259 at run10's detail, so the score capture was its
    // own widening (`diff::third`). Item 1133 moved it to **12783**, past
    // every block run382 holds, and took run416 over 12778..13034; run382's
    // test keeps the move's value diff on block 6. Item 1147 moved it to
    // **13182**, past run416's last block, and took run417 over
    // 13177..13433; run416's test keeps the move's value diff on 12780.
    // Item 1163 moved it to **14587**, past run417's last block, and took
    // run418 over 14582..14838; run416's test keeps the move's value diff
    // on 12784. Item 1171 moved it to **15586**, past run418's last block,
    // and took run426 over 15581..15837; run418's test keeps the move's
    // value diff on 14587. Item 1177 moved it to **15982**, past run426's
    // last block, and took run428 over 15977..16233; run426's test keeps
    // the move's value diff on 15585. Item 1189 moved it to **16681**,
    // past run428's last block, and took run442 over 16676..16932;
    // run418's test keeps the move's value diff on 14661 and run428's on
    // 15983. Item 1194 moved it to **17623**, past run442's last block,
    // and took run449 over 17618..17874; run442's test keeps the move's
    // value diff on 16681 and 16682, and run428's on 15978. Item 1206
    // moved it to **24000**, the trace's own end, on `refresh_group_order`'s
    // tail; run457 (17140..17618, the gap run449's first block stood on)
    // and run449 keep the move's value diff, and run458, the game's last
    // blocks, is widened whole.
    (
        "LONG_WORD_GREAT_SAHARA",
        LONG_WORD_GREAT_SAHARA,
        Some("run458_s_word_frame_is_widened_whole"),
        1206,
        Some(crate::diff::third::WIDENING_GREAT_SAHARA_END),
    ),
    // **The third map at Toughest** (DECISIONS 56 §1): its first word, 5376,
    // past run469's 1,850 blocks, was widened on run471 over 5371..5627
    // (item 1221); the word 5782 on run476 over 5777..6033 (item 1241); the
    // word 7070 on run483 over 7065..7321 (item 1251); the word 7785 on
    // run488 over 7780..8036 (item 1260); the word 8182 on run491 over
    // 8177..8433 (item 1264), and the word 8377 on the same blocks (item
    // 1275); the word 8786 on run500 over 8781..9037 (item 1286), and the
    // word 8856 on the same blocks (item 1293); the word 9323 on run511
    // over 9318..9574 (item 1305), whose run500 test keeps the move's
    // value diff on 8858; the word 9352 on the same blocks (item 1318),
    // whose run517 test keeps the move's value diff over the gap
    // 9032..9323; the word 9764 on run529 over 9759..10015 (item 1332),
    // whose run511 test keeps the move's value diff on 9348..9355; the
    // word 9982 on the same blocks (item 1338), whose run529 test keeps
    // the move's value diff on 9759..9765; the word 10144 on run547 over
    // 10139..10395 (item 1354), whose run529 test keeps the move's value
    // diff on 9784..9999; the word 10391 on the same blocks (item 1365),
    // whose run547 test keeps the move's value diff on 10144..10145; the
    // word 10779 on run562 over 10774..11030 (item 1371), whose run547
    // test keeps the move's value diff on 10391..10395; the word 11182 on
    // run571 over 11177..11433 (item 1379), whose run562 test keeps the
    // move's value diff on 10780..10781.
    // **The coverage pair** (item 1511): its word was frame 0 on run651's
    // start (item 1466), frame 8 on run656 (item 1496), frame 177 on run660
    // (item 1505), and **185** on run669 (180..436), past run660's last
    // block; run660's test keeps the move's value diff on 171..184, run651's
    // on block 1. Item 1530 moved it to **583**, past run669's last block
    // (436); run669's test keeps the move's value diff on block 183. Item
    // 1532 took run672 over 577..833 and moved it to **667**, inside it
    // (block 668); run669's test keeps the move's value diff on 183..275
    // (`1/10`, `1/2`, `1/4`, `1/9`'s order stacks and `1/2022`) and
    // run672's on `1/2009`. Item 1539 moved it to **727**, inside run672
    // (block 728); run672's test keeps the move's value diff on `1/15` and
    // leader 1's counts on 668. Item 1544 moved it to **982**, past
    // run672's last block (833), and took run678 over 977..1233 (block
    // 983); run672's test keeps the move's value diff on `1/8` from 691.
    // Item 1546 moved it to **1183**, inside run678 (block 1184); run678's
    // test keeps the move's value diff on leader 1's make list on 982 and
    // `1/2006`'s capital bit. Item 1552 moved it to **1277**, past
    // run678's last block (1233), and took run679 over 1272..1528 (block
    // 1278); run678's test keeps the move's value diff on `1/26` from 1183.
    // Item 1558 moved it to **1408**, inside run679 (block 1409); run678's
    // and run679's tests keep the move's value diff on the scout `1/0`
    // from 1201. Item 1563 moved it to **1532**, past run679's last block
    // (1528), and took run710 over 1527..1783 (block 1533); run679's test
    // keeps the move's value diff on the citizen `1/8` from 1340. Item
    // 1586 moved it to **1610**, inside run710 (block 1611); run679's test
    // keeps the move's value diff on army `1/0` from 1435. Item 1588 moved
    // it to **1696**, inside run710 (block 1697); run710's test keeps the
    // move's value diff on the citizen `1/10` from 1584. Item 1589 moved
    // it to **1719**, inside run710 (block 1720); run710's test keeps the
    // move's value diff on the Freighter `1/52` from 1686. Item 1591
    // moved it to **1960**, past run710's last block (1783), and took
    // run711 over 1954..2210 (block 1961); run710's test keeps the move's
    // value diff on the ICBM `1/42` from 1570. Item 1594 moved it to
    // **2166**, inside run711 (block 2167); run711's test keeps the move's
    // value diff on the gap's births and the platform's citizen on 1954.
    // Item 1598 moved it to **2288**, past run711's last block (2210), and
    // took run714 over 2283..2539 (block 2289); run710's and run711's tests
    // keep the move's value diff on the landing `1/40` from 1703 and the
    // chain to 2166. Item 1602 moved it to **2296**, inside run714 (block
    // 2297); run711's and run714's tests keep the move's value diff on the
    // Oil Platforms `1/2048`, `1/2049` and their builder `1/83` from 2183.
    // Item 1605 moved it to **2868**, past run714's last block (2539), and
    // took run715 over 2863..3119 (block 2869); run714's test keeps the
    // move's value diff on the human leader and Napata from 2283. Item
    // 1608 moved it to **2969**, inside run715 (block 2970); run715's test
    // keeps the move's value diff on the guard's packer `1/74` and the
    // missile `1/94` it met on 2868. Item 1614 moved it to **3142**, past
    // run715's last block (3119), and took run716 over 3137..3393 (block
    // 3143); run715's test keeps the move's value diff on the TOW `1/16`,
    // the General `1/150` whose march reached it, `1/66` and the Freighter
    // `1/152` from 2909. Item 1625 moved it to **3395**, past run716's
    // last block (3393), and took run721 over 3389..3645 (block 3396);
    // run716's test keeps the move's value diff on Napata's ceiling and the
    // Advanced Battleship `1/59` from 3137. Item 1634 moves the word to
    // 3397 (block 3398), still in run721; its test holds the repaired
    // road flags on four newly attached city members at blocks 3395/3396.
    // Item 1647 moves to 3439 (block 3440); run721 holds the fleet count
    // and the original 3397 birth, whole-record, through that new word.
    // Item 1669 moves to 3963 (block 3964), inside run754 (item 1668's).
    // Item 1673 moves to 3982 (block 3983), still inside run754: the
    // General `1/150`'s craft recovers two a frame, so its Create Decoys
    // cast is laid on 3864.
    // Item 1700 moves to 4425 (block 4426), past run754's last block
    // (4094): run762 over 4420..4676. Item 1714 moves to 4582 (block 4583),
    // inside the same window. Item 1719 moves to 4730, the trace's end, its
    // closing state scored by `run652_coverage_pair_closing_state` and the
    // last blocks widened on run763 (4677..4731).
    (
        "COVERAGE_PAIR_WORD",
        crate::diff::coverage_pair::COVERAGE_PAIR_WORD,
        Some("run763_s_closing_frame_is_widened_whole"),
        1719,
        Some(crate::diff::coverage_pair::WIDENING_COVERAGE_CLOSING),
    ),
    // **The successor pair's first word** (item 1728): frame 11, widened on
    // run776 over 1..33 (block 12).
    (
        "MONGOL_PAIR_WORD",
        crate::diff::mongol_pair::MONGOL_PAIR_WORD,
        // Item 1737 moved the word 11 -> 1354, past run776's window
        // (`run776_s_word_frame_is_widened_whole` keeps 11's value diff);
        // item 1744 widened 1354 on run779 over 1349..1605 (block 1355) and
        // closed it with the Mongol stable arm of `train_time`; the word
        // moved 1354 -> 2207, past run779 (`run779_s_word_frame_is_widened_whole`
        // keeps 1354's value diff); item 1768 widened 2207 on run780 over
        // 2201..2457 (block 2208); item 1845 built `think_carry`'s worker arm
        // and the word moved 2207 -> 2838, past run780 (its test keeps
        // 2207's value diff: 897 -> 136 keys). Item 2293 moved it 4946 ->
        // **5056**, the game's last frame (`train_time`'s Socialism arm):
        // run844 widens the last blocks over 4940..5057 (the word's block
        // 4947, on to the closing block), and the closing state is scored by
        // `run775_mongol_pair_closing_state`.
        Some("run844_s_closing_frame_is_widened_whole"),
        2293,
        Some(crate::diff::mongol_pair::WIDENING_MONGOL_CLOSING),
    ),
    // **The first late-age pair's word** (item 3506): the Germans at All
    // Technologies, East Indies, whole on its first try — 4175, the game's
    // last frame. run1145c widens the last blocks over 4169..4176 (the
    // word's block 4176 is the closing block), and the closing state is
    // scored by `run1145b_german_alltech_pair_closing_state`.
    (
        "GERMAN_ALLTECH_PAIR_WORD",
        crate::diff::german_alltech_pair::GERMAN_ALLTECH_PAIR_WORD,
        Some("run1145c_s_closing_frame_is_widened_whole"),
        3506,
        Some(crate::diff::german_alltech_pair::WIDENING_GERMAN_ALLTECH_CLOSING),
    ),
    // **The held Modern pair's word** (item 3508): the Russians at a held
    // Modern age, East Indies, first try — frame 8, walked from run1148's
    // start; widened on run1149b over 3..259 (block 9). **3682** after item
    // 3515's `TRANSPORT_BONUS` prerequisite, widened on run1161b over
    // 3677..3933 (block 3683). **3778** after item 3516 (the economy, and
    // the Bark arm of the fire on the move's re-search), in the same window
    // (block 3779). **3921** after item 3519 (the Cruiser's turrets), in
    // the same window (block 3922). **4097** after item 3520 (the unit
    // tail of `find_attack_pos`), widened on run1166b over 4092..4348
    // (block 4098). **4207** after item 3522 (the barge's sweep round slot
    // 0, run1168's gap over 3928..4098), in run1166b's window (block 4208).
    // **5651** after item 3524 (the CEO's two tiles of sight in
    // `UnitData::los`), widened on run1170 over 5645..5841 (block 5652).
    // **Whole** after item 3527 (the Kremlin's Spy in `train_time`, 5816;
    // then `do_move`'s captain retarget on its own target), in the same
    // window, its last block 5841; the closing block 5842 is scored by
    // `run1149_russian_modern_pair_closing_state`.
    (
        "RUSSIAN_MODERN_PAIR_WORD",
        crate::diff::russian_modern_pair::RUSSIAN_MODERN_PAIR_WORD,
        Some("russian_modern_pair_run1170_s_word_frame_is_widened_whole"),
        3527,
        Some(crate::diff::russian_modern_pair::WIDENING_RUSSIAN_MODERN_FRAME_5651),
    ),
    // **The land map's held Modern pair** (item 3509): the Americans at a
    // held Modern age, Great Sahara — 1995 first try (the Airbase's free
    // Bomber), 4488 with the gate on the tree's Modern Age; widened on
    // run1151c over 4482..4549 (block 4489). Item 3517: whole at 4548, the
    // game's last frame — the state parted on 4479, walked back on run1163
    // over 4396..4482 — its closing block 4549 the window's last and scored
    // by `run1151_american_modern_pair_closing_state`. Item 3518: the
    // closing whole, 175 units and none off — the Armored Scout Car's round
    // on 4526 leaves from its turret (run1164's packet), read on the same
    // window's block 4532.
    (
        "AMERICAN_MODERN_PAIR_WORD",
        crate::diff::american_modern_pair::AMERICAN_MODERN_PAIR_WORD,
        Some("american_modern_pair_run1151c_s_word_frame_is_widened_whole"),
        3518,
        Some(crate::diff::american_modern_pair::WIDENING_AMERICAN_MODERN_FRAME_4488),
    ),
    // **The held Industrial pair's word** (item 3510): the Japanese at a
    // held Industrial age, East Indies — 1351 first try (three Riflemen out
    // of a Barracks in theirs only), widened on run1153b over 1345..1601
    // (block 1352); **3674** with the Japanese Barracks arms of `get_cost`
    // and `train_time`, widened on run1153c over 3668..3924 (block 3675);
    // **3769** with the Japanese boats' quarter and `think_carry_civilian`'s
    // shore eject (item 3521), the same window (block 3770); **3816** with
    // the Dreadnought's two turrets (item 3523), the same window (block
    // 3817); **4343** with the Destroyer's three turrets and `do_move`'s
    // captain retarget on its own target (item 3525), past run1153c's last
    // block, widened on run1171 over 4338..4548 (block 4344), the window
    // reaching the game's closing block; **4434** with `fight`'s capture
    // approach (item 3528), the same window (block 4435); **4443** with
    // the Light Tank's (piece 189) turret rows (item 3529), the same window
    // (block 4444); **4547**, the game's last frame, with `check_hit`'s
    // building found by its two flag reads (item 3539), the same window
    // (the closing block 4548), and the closing state scored by
    // `run1153_japanese_industrial_pair_closing_state`.
    // **The held Enlightenment pair's word** (item 3512): the British at a
    // held Enlightenment age, East Indies — 4587 first try (the Sloop
    // `1/61`'s round kills the human's Citizen `0/13` a frame before
    // theirs), widened on run1157b over 4581..4837 (block 4588). **Item
    // 3542: whole at 5522**, the game's last frame, with the Sloop's (piece
    // 277) and the Highlanders' (piece 64) launch rows off run1185's packet;
    // run1157b's test keeps 4587's value diff (block 4588 agrees, 2773 →
    // 108 keys). The last blocks are widened on run1185b over 5266..5523
    // (the word's block 5523 is the closing block), and the closing state
    // is scored by `run1157_british_enlightenment_pair_closing_state`.
    (
        "BRITISH_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::british_enlightenment_pair::BRITISH_ENLIGHTENMENT_PAIR_WORD,
        Some("british_enlightenment_pair_run1185b_s_closing_frame_is_widened_whole"),
        3542,
        Some(crate::diff::british_enlightenment_pair::WIDENING_BRITISH_ENLIGHTENMENT_CLOSING),
    ),
    (
        "JAPANESE_INDUSTRIAL_PAIR_WORD",
        crate::diff::japanese_industrial_pair::JAPANESE_INDUSTRIAL_PAIR_WORD,
        Some("japanese_industrial_pair_run1171_s_word_frame_is_widened_whole"),
        3539,
        Some(crate::diff::japanese_industrial_pair::WIDENING_JAPANESE_INDUSTRIAL_FRAME_4343),
    ),
    // **The land map's held Industrial pair** (item 3511): the Chinese at
    // a held Industrial age, Great Sahara — 3007 first try (theirs' two
    // Armored Car rounds against ours' one), widened on run1155b over
    // 3001..3257 (block 3008); **3017** with the Armored Car's (piece 166)
    // turret rows, in the same window (block 3018). **3271** with the fire
    // on the move's bearing off the heading (item 3530), past run1155b's
    // last block: widened on run1175 over 3258..3522 (block 3272), and
    // run1155b's test keeps 3017's value diff (block 3017 agrees). Item
    // 3538: whole at 4467, the game's last frame, with the Anti-tank
    // Rifle's (piece 1143) launch rows — the state had parted on 3243, its
    // round at `0/4` a frame late, which run1155b's test now reads agreeing
    // (89 → 53, the standing rows) as run1175's does (1024 → 43). The
    // closing block 4468 is scored by `run1155_chinese_industrial_pair_
    // closing_state`, 14 off. Item 3540 widens the last blocks on run1184
    // over 4201..4468 (the word's block 4468 is the closing block), and
    // with the emplaced weapon's latch the closing state is none off.
    (
        "CHINESE_INDUSTRIAL_PAIR_WORD",
        crate::diff::chinese_industrial_pair::CHINESE_INDUSTRIAL_PAIR_WORD,
        Some("chinese_industrial_pair_run1184_s_closing_frame_is_widened_whole"),
        3540,
        Some(crate::diff::chinese_industrial_pair::WIDENING_CHINESE_INDUSTRIAL_CLOSING),
    ),
    // **The held Medieval pair's word** (item 3535): the Persians at a
    // held Medieval age, East Indies — 2226 first try (the Explorer `1/0`
    // idles where theirs walks on under an `ATTACKTOORDER` ours never
    // pushed), widened on run1181b over 2220..2476 (block 2227). **4038**
    // with the boat's orders queued behind the passenger's own (item
    // 3550; run1189 puts the push on the landing, 2172): the Mahout
    // `1/27` fires on the Citizen `0/10` in theirs, widened on run1189b
    // over 4033..4289 (block 4039). **4083** with `do_move`'s `k`
    // exemption (item 3554, walked back on the long's stride: `cavarch_o`
    // parted on 4001): `1/46` takes the building `0/2005` here and fires,
    // where theirs holds the Citizen `0/10`; block 4084 is in run1189b's
    // window. **4170** with the Persian Peltasts' and the Mahouts' bays
    // (item 3555): `1/46`'s `pos` parts on 4171; block 4171 is in
    // run1189b's window. **4523** with a melee-and-ranged type walking
    // past `fight`'s reload gate (item 3568): the Knight `1/62` holds its
    // attack where theirs chases, widened on run1211 over 4518..4760
    // (block 4524); the state first parts on run1189b's 4241.
    (
        "PERSIAN_MEDIEVAL_PAIR_WORD",
        crate::diff::persian_medieval_pair::PERSIAN_MEDIEVAL_PAIR_WORD,
        Some("persian_medieval_pair_run1211_s_word_frame_is_widened_whole"),
        3568,
        Some(crate::diff::persian_medieval_pair::WIDENING_PERSIAN_MEDIEVAL_FRAME_4523),
    ),
    // **The first pair below age 2** (item 3557): the Greeks at a held
    // Classical age, East Indies — 8 first try (the AI's make list parts
    // on block 7 behind the Greeks' opening knowledge, ours 0 theirs
    // 10000 from block 2), widened on run1196b over 2..258 (block 9).
    // **Item 3566 moved it 8 -> 2616**: `Leader::init` takes the Greeks'
    // knowledge back only at age 0. run1196b's test keeps the move's value
    // diff (515 keys to 45); run1209 widens the new word over 2611..2867
    // (block 2617). **Item 3569 moved it 2616 -> 4341**: a boat
    // `detect_boat_collision` pushes across a half-cell lights its ring.
    // run1209's test keeps the move's value diff (1604 keys to 96); run1212
    // widens the new word over 4336..4592 (block 4342). **Item 3571 moved
    // it 4341 -> 7865**: a push by a unit processed earlier in the frame
    // takes the pushed body's own turn (`guy_flags & 2`). run1212's test
    // keeps the move's value diff (1496 keys to 114); run1214 widens the
    // new word over 7859..8127, the game's closing block (block 7866).
    // **Item 3574: whole at 8126**, the game's last frame: the Archers'
    // piece 121 looses from the Heavy Archer's bays. run1214's test keeps
    // the move's value diff (4473 keys to 134) and holds the closing block
    // 8127; the closing state is `run1196_greek_classical_pair_closing_state`.
    (
        "GREEK_CLASSICAL_PAIR_WORD",
        crate::diff::greek_classical_pair::GREEK_CLASSICAL_PAIR_WORD,
        Some("greek_classical_pair_run1214_s_word_frame_is_widened_whole"),
        3574,
        Some(crate::diff::greek_classical_pair::WIDENING_GREEK_CLASSICAL_FRAME_7865),
    ),
    // **The first pair from an Ancient start** (item 3559): the Koreans on
    // East Indies, `STARTING_TECHNOLOGY 0` capped at Classical (the lobby's
    // lowest `ENDING_TECHNOLOGY` is 1) — 4350 first try, widened on
    // run1200b over 4345..4601 (block 4351). **Item 3578: whole at 5639**,
    // the game's last frame: the Korean stones leave from piece 1088's
    // bays and the Hwarang's arrows from piece 130's. run1200b's test
    // keeps the move's value diff (2330 keys to 83). The last blocks are
    // widened on run1200 itself over its stride 4401..5601 and the closing
    // block 5640, which its `endgame:` detail prints, and the closing state
    // is scored by `run1200_korean_ancient_pair_closing_state`.
    (
        "KOREAN_ANCIENT_PAIR_WORD",
        crate::diff::korean_ancient_pair::KOREAN_ANCIENT_PAIR_WORD,
        Some("korean_ancient_pair_run1200_s_closing_frame_is_widened_whole"),
        3578,
        Some(crate::diff::korean_ancient_pair::WIDENING_KOREAN_ANCIENT_CLOSING),
    ),
    // **The land map's first pair below age 2** (item 3556): the Romans at a held
    // Classical age, Great Sahara — 4069 first try, widened on run1194b
    // over 4063..4319 (block 4070): the Nubian Citizen `0/13` takes both
    // Light Horse blows of 4068 in theirs and one in ours, and dies on 4069
    // in theirs only. **Item 3567: whole at 7130**, the game's last frame,
    // with the contact mark (`unit_masks & 0x10`); run1194b's test keeps
    // 4069's value diff (2260 → 48 keys). The last blocks are widened on
    // run1210 over 6875..7131 (the word's block 7131 is the closing block),
    // and the closing state is scored by
    // `run1194_roman_classical_pair_closing_state`.
    (
        "ROMAN_CLASSICAL_PAIR_WORD",
        crate::diff::roman_classical_pair::ROMAN_CLASSICAL_PAIR_WORD,
        Some("roman_classical_pair_run1210_s_closing_frame_is_widened_whole"),
        3567,
        Some(crate::diff::roman_classical_pair::WIDENING_ROMAN_CLASSICAL_CLOSING),
    ),
    // **The Mongols at a held Classical age** (item 3558): Great Sahara —
    // 8444 first try, widened on run1198b over 8438..8694 (block 8445):
    // ours' who=1 group 64 leaves its guard round the Catapult `1/67` on
    // 8444 where theirs' holds it; the state first parts on block 8441.
    // **Item 3575: 8444 -> 9744**, the land counted by the original's
    // region number, so who=1's territory timer runs from 8195 and its
    // army 2 takes who=0's city on 8440; run1198b's test keeps the move's
    // value diff (6457 keys to 77), and the new word is widened on run1218
    // over 9738..9885 (block 9745), to the closing block. **Item 3579:
    // 9744 -> 9772**, the Mongol Archers' and Javelineers' rounds leave
    // from their bays (run1222's gap window keeps the value diff, 171 keys
    // to 82); the new word's block 9773 is in run1218's window. **Item
    // 3581: whole at 9884**, the game's last frame: the Nomad (piece 149)
    // releases through its pivot. The last blocks are widened on run1224
    // over 9740..9885 (`AMMO=5`, to the closing block; 6619 keys to 93),
    // and the closing state is scored by
    // `run1198_mongol_classical_pair_closing_state`.
    (
        "MONGOL_CLASSICAL_PAIR_WORD",
        crate::diff::mongol_classical_pair::MONGOL_CLASSICAL_PAIR_WORD,
        Some("mongol_classical_pair_run1224_s_word_frame_is_widened_whole"),
        3581,
        Some(crate::diff::mongol_classical_pair::WIDENING_MONGOL_CLASSICAL_FRAME_9772),
    ),
    // **The Chinese at a held Medieval age** (item 3560): Great Sahara —
    // 2981 first try, widened on run1202b over 2975..3231 (block 2982);
    // 3030 (item 3577: the Fire Lances' bays), block 3031 in the same window.
    // **Item 3580: whole at 4520**, the game's last frame: a burning
    // round's kill spends `Unit::close`'s three draws (`flame="1"`).
    // run1202b's test keeps 3030's value diff (2738 keys to 53); the last
    // blocks are widened on run1223 over 4265..4521 (the word's block 4521
    // is the closing block), and the closing state is scored by
    // `run1202_chinese_medieval_pair_closing_state`.
    (
        "CHINESE_MEDIEVAL_PAIR_WORD",
        crate::diff::chinese_medieval_pair::CHINESE_MEDIEVAL_PAIR_WORD,
        Some("chinese_medieval_pair_run1223_s_closing_frame_is_widened_whole"),
        3580,
        Some(crate::diff::chinese_medieval_pair::WIDENING_CHINESE_MEDIEVAL_CLOSING),
    ),
    // **The Lakota at a held Medieval age** (item 3561): East Indies —
    // 4168 first try, widened on run1204b over 4163..4419 (block 4169).
    // Item 3588: 4973, the game's last frame — the Eagle Feather Horse's
    // rounds leave through its pivot; the rounds are widened on run1235
    // over 4086..4170, the last blocks on run1235c over 4718..4974 (the
    // word's block 4974 is the closing block), and the closing state is
    // scored by `run1204_lakota_medieval_pair_closing_state`.
    (
        "LAKOTA_MEDIEVAL_PAIR_WORD",
        crate::diff::lakota_medieval_pair::LAKOTA_MEDIEVAL_PAIR_WORD,
        Some("lakota_medieval_pair_run1235c_s_closing_frame_is_widened_whole"),
        3588,
        Some(crate::diff::lakota_medieval_pair::WIDENING_LAKOTA_MEDIEVAL_CLOSING),
    ),
    // **The Bantu from an Ancient start** (item 3562): East Indies — 4185
    // first try, widened on run1206b over 4180..4436 (block 4186). **5072**
    // with the lobby's type ages (item 3589), widened on run1236b over
    // 5066..5322 (block 5073). **5322** with the Umpakati's bays (item
    // 3591), widened on run1238d over 5316..5572 (block 5323). **6210**,
    // the game's last frame, with a rolled round's aim at its target's own
    // `z` (item 3593); widened on run1240 over 5955..6211 (the closing
    // block), the closing state scored.
    (
        "BANTU_ANCIENT_PAIR_WORD",
        crate::diff::bantu_ancient_pair::BANTU_ANCIENT_PAIR_WORD,
        Some("bantu_ancient_pair_run1240_s_closing_frame_is_widened_whole"),
        3593,
        Some(crate::diff::bantu_ancient_pair::WINDOW_BANTU_ANCIENT_CLOSING),
    ),
    // **The Japanese at a held Gunpowder age** (item 3563): Great Sahara —
    // 2839 first try, widened on run1208b over 2834..3090 (block 2840).
    // **3673**, the game's last frame, with the Japanese barracks term and
    // the Arquebusiers' bays (item 3590); widened on run1237b over
    // 3418..3674 (the closing block).
    (
        "JAPANESE_GUNPOWDER_PAIR_WORD",
        crate::diff::japanese_gunpowder_pair::JAPANESE_GUNPOWDER_PAIR_WORD,
        Some("japanese_gunpowder_pair_run1237b_s_closing_frame_is_widened_whole"),
        3590,
        Some(crate::diff::japanese_gunpowder_pair::WINDOW_JAPANESE_GUNPOWDER_CLOSING),
    ),
    // **The Egyptians at a held Classical age** (item 3585): East Indies —
    // 5961 first try, widened on run1230b over 5956..6212 (block 5962).
    // Item 3594: 5961 → 6537, widened on run1241b over 6532..6748 (block
    // 6538). Item 3595: 6537 → 6718, the same window (block 6719).
    // **6748**, the game's last frame, with `fight`'s search budget (item
    // 3598); the same window runs to the closing block 6749, the closing
    // state scored.
    (
        "EGYPTIAN_CLASSICAL_PAIR_WORD",
        crate::diff::egyptian_classical_pair::EGYPTIAN_CLASSICAL_PAIR_WORD,
        Some("egyptian_classical_pair_run1241b_s_word_frame_is_widened_whole"),
        3598,
        Some(crate::diff::egyptian_classical_pair::WIDENING_EGYPTIAN_CLASSICAL_FRAME_6537),
    ),
    // **The Maya from an Ancient start** (item 3587): East Indies — 4182
    // first try, widened on run1234b over 4177..4433 (block 4183); item
    // 3597's 4324 sits in the same window (block 4325), its state apart
    // from block 4311; item 3599's 4429 too (block 4430). Item 3600:
    // whole, 5935 of 5935, the closing state compared; widened on run1248
    // over 5680..5936 (the closing block).
    (
        "MAYA_ANCIENT_PAIR_WORD",
        crate::diff::maya_ancient_pair::MAYA_ANCIENT_PAIR_WORD,
        Some("maya_ancient_pair_run1248_s_closing_frame_is_widened_whole"),
        3600,
        Some(crate::diff::maya_ancient_pair::WINDOW_MAYA_ANCIENT_CLOSING),
    ),
    // **The Koreans at a held Classical age** (item 3601): Great Sahara —
    // first try 8379 of 8777; widened on run1250b over 8374..8630 (the
    // word's block 8380), the state apart from block 8375. Item 3609:
    // whole at 8777 (the Elite Hwarang's piece 131 looses from piece 130's
    // bays); the word's widening is run1250's closing walk, 8401..8778.
    (
        "KOREAN_CLASSICAL_PAIR_WORD",
        crate::diff::korean_classical_pair::KOREAN_CLASSICAL_PAIR_WORD,
        Some("korean_classical_pair_run1250_s_closing_frame_is_widened_whole"),
        3609,
        Some(crate::diff::korean_classical_pair::WIDENING_KOREAN_CLASSICAL_CLOSING),
    ),
    // **The Japanese from an Ancient start** (item 3602): East Indies —
    // first try 4934 of 6126; widened on run1252b over 4928..5184 (the
    // word's block 4935). Item 3610: whole at 6126 (the Bowmen loose from
    // piece 1176's bays); the word's widening is run1264c's closing walk,
    // 5871..6127.
    (
        "JAPANESE_ANCIENT_PAIR_WORD",
        crate::diff::japanese_ancient_pair::JAPANESE_ANCIENT_PAIR_WORD,
        Some("japanese_ancient_pair_run1264c_s_closing_frame_is_widened_whole"),
        3610,
        Some(crate::diff::japanese_ancient_pair::WINDOW_JAPANESE_ANCIENT_CLOSING),
    ),
    // **The Egyptians at a held Gunpowder age** (item 3603): Great Sahara
    // — first try 3118 of 4454; piece 48's bays (run1254c's packet) move
    // it to 3238 in the same item; widened on run1254b over 3113..3369
    // (the word's block 3239), the state apart from block 3225. Item
    // 3612: the squad's dead tail moves it to 3281 (block 3282, the same
    // window), the state apart from block 3268. Item 3614: whole at 4454
    // (a dead tail's number is held while its squad lives); widened on
    // run1267 over 4199..4455 (the closing block).
    (
        "EGYPTIAN_GUNPOWDER_PAIR_WORD",
        crate::diff::egyptian_gunpowder_pair::EGYPTIAN_GUNPOWDER_PAIR_WORD,
        Some("egyptian_gunpowder_pair_run1267_s_closing_frame_is_widened_whole"),
        3614,
        Some(crate::diff::egyptian_gunpowder_pair::WINDOW_EGYPTIAN_GUNPOWDER_CLOSING),
    ),
    // **The Aztecs from an Ancient start** (item 3604): East Indies —
    // first try 8716 of 9258; widened on run1256b over 8710..8966 (the
    // word's block 8717). Item 3613: whole at 9258 (the Royal Atl-Atls
    // throw from piece 36's bays); the word's widening is run1266d's
    // closing walk, 9003..9259.
    (
        "AZTEC_ANCIENT_PAIR_WORD",
        crate::diff::aztec_ancient_pair::AZTEC_ANCIENT_PAIR_WORD,
        Some("aztec_ancient_pair_run1266d_s_closing_frame_is_widened_whole"),
        3613,
        Some(crate::diff::aztec_ancient_pair::WINDOW_AZTEC_ANCIENT_CLOSING),
    ),
    // **The Russians at a held Medieval age** (item 3605): Great Sahara —
    // first try 3149 of 4541, 3349 on the tree item 3614 landed, widened
    // on run1258b over 3143..3399; 4442 on item 3615's (the class arm's
    // training building), widened on run1268b over 4286..4542 (the word's
    // block 4443). Item 3618: whole at 4541 (attrition's remainder share
    // is the last figure's); run1268b reaches the closing block 4542 and
    // is the closing walk.
    (
        "RUSSIAN_MEDIEVAL_PAIR_WORD",
        crate::diff::russian_medieval_pair::RUSSIAN_MEDIEVAL_PAIR_WORD,
        Some("russian_medieval_pair_run1268b_s_word_frame_is_widened_whole"),
        3618,
        Some(crate::diff::russian_medieval_pair::WIDENING_RUSSIAN_MEDIEVAL_RUN1268B),
    ),
    // **The Inca at a held Classical age** (item 3606): East Indies —
    // first try 4501 of 6073; widened on run1260b over 4495..4751 (the
    // word's block 4502). Item 3616: 5357 (the Dromon's rounds leave from
    // piece 274's bays); widened on run1269 over 5351..5607 (the word's
    // block 5358). Item 3617: whole at 6073 (the Archers loose from piece
    // 825's bays); the word's widening is run1270b's closing walk,
    // 5817..6074.
    (
        "INCA_CLASSICAL_PAIR_WORD",
        crate::diff::inca_classical_pair::INCA_CLASSICAL_PAIR_WORD,
        Some("inca_classical_pair_run1270b_s_closing_frame_is_widened_whole"),
        3617,
        Some(crate::diff::inca_classical_pair::WINDOW_INCA_CLASSICAL_CLOSING),
    ),
    // **The French at a held Classical age** (item 3607): Great Sahara —
    // whole on its first try, 6106 of 6106, the closing state compared;
    // the word's widening is run1262's whole long, 101..6107 (the
    // closing block).
    (
        "FRENCH_CLASSICAL_PAIR_WORD",
        crate::diff::french_classical_pair::FRENCH_CLASSICAL_PAIR_WORD,
        Some("french_classical_pair_run1262_s_closing_frame_is_widened_whole"),
        3607,
        Some(crate::diff::french_classical_pair::WIDENING_FRENCH_CLASSICAL_CLOSING),
    ),
    // **The Dutch at a held Medieval age** (item 3619): East Indies —
    // first try 7063 of 7095; widened on run1273b over 7057..7096 (the
    // word's block 7064 through the closing block). Whole since item
    // 3621, 7095 of 7095, the closing state compared; the same window,
    // re-walked, reaches the closing block.
    (
        "DUTCH_MEDIEVAL_PAIR_WORD",
        crate::diff::dutch_medieval_pair::DUTCH_MEDIEVAL_PAIR_WORD,
        Some("dutch_medieval_pair_run1273b_s_word_frame_is_widened_whole"),
        3621,
        Some(crate::diff::dutch_medieval_pair::WIDENING_DUTCH_MEDIEVAL_FRAME_7063),
    ),
    // **The Romans at a held Medieval age** (item 3620): East Indies —
    // first try 1875 of 5979 by the count and the sequence, widened on
    // run1275b over 1870..2126 (the word's block 1876). Item 3622: 1875 ->
    // 3607, widened on run1277 over 3602..3858 (the word's block 3608).
    // Item 3631: 3607 -> 5582, widened on run1293b over 5577..5833 (the
    // word's block 5583). Item 3633: 5582 -> 5971, widened on run1295 over
    // 5833..5979 (the word's block 5972). Whole since item 3635, 5979 of
    // 5979, the closing state compared; the same window, re-walked,
    // reaches the closing block.
    (
        "ROMAN_MEDIEVAL_PAIR_WORD",
        crate::diff::roman_medieval_pair::ROMAN_MEDIEVAL_PAIR_WORD,
        Some("roman_medieval_pair_run1295_s_word_frame_is_widened_whole"),
        3635,
        Some(crate::diff::roman_medieval_pair::WIDENING_ROMAN_MEDIEVAL_FRAME_5971),
    ),
    // **The Mongols at a held Gunpowder age** (item 3623): East Indies —
    // first try 1973 of 5399 by the count and the sequence, widened on
    // run1279b over 1968..2224 (the word's block 1974). Item 3630 moved it
    // to 4499 (a supplier's pool takes the supply upgrade's multiple) and
    // widened it on run1292b over 4493..4749 (the word's block 4500); the
    // state first parts on run1292c's block 4475. Item 3632 moved it to
    // 4632 (the Horde looses through its saddle pivot), inside the same
    // window: the state first parts on the word's own block 4633. Item
    // 3634 moved it to 5047 (fight's re-search hands its find to the
    // group) and widened it on run1296b over 5041..5297 (the word's block
    // 5048). Whole since item 3636, 5399 of 5399 (a splash walks one
    // spiral cell past its square), the closing state compared; widened
    // on run1298 over 5297..5400 (the closing block).
    (
        "MONGOL_GUNPOWDER_PAIR_WORD",
        crate::diff::mongol_gunpowder_pair::MONGOL_GUNPOWDER_PAIR_WORD,
        Some("mongol_gunpowder_pair_run1298_s_closing_window_is_widened_whole"),
        3636,
        Some(crate::diff::mongol_gunpowder_pair::WIDENING_MONGOL_GUNPOWDER_FRAME_5399),
    ),
    // **The Bantu at a held Medieval age** (item 3624): Great Sahara —
    // whole on its first try, 4914 of 4914, the closing state compared;
    // widened on run1281b over 4659..4915 (the closing block).
    (
        "BANTU_MEDIEVAL_PAIR_WORD",
        crate::diff::bantu_medieval_pair::BANTU_MEDIEVAL_PAIR_WORD,
        Some("bantu_medieval_pair_run1281b_s_closing_frame_is_widened_whole"),
        3624,
        Some(crate::diff::bantu_medieval_pair::WINDOW_BANTU_MEDIEVAL_CLOSING),
    ),
    // **The Chinese at a held Gunpowder age** (items 3625, 3637, 3639,
    // 3641): East Indies — first try 4884 of a game that ends itself on
    // 5568; 3637's planner roll kept, 5196; 3639's Dragoon round from
    // piece 1195's pivot, 5384, widened on run1299 over 5190..5446. Whole
    // since item 3641, 5568 of 5568 (the wagon radius reads Forage), the
    // closing state compared; widened on run1302 over 5446..5569 (the
    // closing block).
    (
        "CHINESE_GUNPOWDER_PAIR_WORD",
        crate::diff::chinese_gunpowder_pair::CHINESE_GUNPOWDER_PAIR_WORD,
        Some("chinese_gunpowder_pair_run1302_s_closing_window_is_widened_whole"),
        3641,
        Some(crate::diff::chinese_gunpowder_pair::WIDENING_CHINESE_GUNPOWDER_FRAME_5568),
    ),
    // **The Greeks at a held Gunpowder age** (item 3626): Great Sahara —
    // whole on its first try, 4074 of 4074, the closing state compared;
    // widened on run1285b over 3819..4075 (the closing block).
    (
        "GREEK_GUNPOWDER_PAIR_WORD",
        crate::diff::greek_gunpowder_pair::GREEK_GUNPOWDER_PAIR_WORD,
        Some("greek_gunpowder_pair_run1285b_s_closing_frame_is_widened_whole"),
        3626,
        Some(crate::diff::greek_gunpowder_pair::WINDOW_GREEK_GUNPOWDER_CLOSING),
    ),
    // **The Spanish at a held Gunpowder age** (item 3627): East Indies —
    // first try 2168 of 6128 by the count and the sequence, widened on
    // run1287b over 2163..2419 (the word's block 2169). Item 3640 moved it
    // to 3866 (the sequence), widened on run1301b over 3861..4117 (the
    // word's block 3867). Item 3642 moved it to 3876, inside the same
    // window (the word's block 3877). Item 3643 moved it to 4859, widened
    // on run1304b over 4853..5109 (the word's block 4860). Whole since
    // item 3646, 6128 of 6128 (a sea-only attacker takes only a sea
    // unit), the closing state compared; widened on run1306 over
    // 5873..6129 (the closing block), the rounds compared.
    (
        "SPANISH_GUNPOWDER_PAIR_WORD",
        crate::diff::spanish_gunpowder_pair::SPANISH_GUNPOWDER_PAIR_WORD,
        Some("spanish_gunpowder_pair_run1306_s_closing_window_is_widened_whole"),
        3646,
        Some(crate::diff::spanish_gunpowder_pair::WIDENING_SPANISH_GUNPOWDER_FRAME_6128),
    ),
    // **The Lakota at a held Gunpowder age** (item 3628): Great Sahara —
    // first try 4187 of 4750 by the count and the sequence, widened on
    // run1289b over 4182..4438 (the word's block 4188). Item 3645 moved it
    // to 4477, widened on run1305c over 4472..4728 (the word's block 4478).
    // Item 3654 closed it, 4750 of 4750, the closing state compared;
    // widened on run1319 over 4495..4751 (the closing block).
    (
        "LAKOTA_GUNPOWDER_PAIR_WORD",
        crate::diff::lakota_gunpowder_pair::LAKOTA_GUNPOWDER_PAIR_WORD,
        Some("lakota_gunpowder_pair_run1319_s_closing_frame_is_widened_whole"),
        3654,
        Some(crate::diff::lakota_gunpowder_pair::WINDOW_LAKOTA_GUNPOWDER_CLOSING),
    ),
    // **The Iroquois at a held Enlightenment age** (item 3629): East
    // Indies — first try 3962 of 5128 by the count and the sequence,
    // widened on run1291b over 3956..4212 (the word's block 3963), the
    // rounds compared. Whole since item 3655, 5128 of 5128 (the Bomb
    // Ketch fires from its pivots), the closing state compared; widened on
    // run1320 over 4873..5129 (the closing block), the rounds compared.
    (
        "IROQUOIS_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::iroquois_enlightenment_pair::IROQUOIS_ENLIGHTENMENT_PAIR_WORD,
        Some("iroquois_enlightenment_pair_run1320_s_closing_window_is_widened_whole"),
        3655,
        Some(crate::diff::iroquois_enlightenment_pair::WIDENING_IROQUOIS_ENLIGHTENMENT_FRAME_5128),
    ),
    // **The Aztecs at a held Medieval age** (item 3647): Great Sahara —
    // first try 2556 of 4602 by the count and the sequence, widened on
    // run1308b over 2550..2806 (the word's block 2557), the rounds
    // compared. Item 3657 moves it to 2569, inside the same window: the
    // widening holds the new word's frame. Whole since item 3658, 4602 of
    // 4602 (the Horse Archer's piece 842 releases through 138's pivot), the
    // closing state compared; widened on run1322 over 4347..4603 (the
    // closing block), the rounds compared.
    (
        "AZTEC_MEDIEVAL_PAIR_WORD",
        crate::diff::aztec_medieval_pair::AZTEC_MEDIEVAL_PAIR_WORD,
        Some("aztec_medieval_pair_run1322_s_closing_window_is_widened_whole"),
        3658,
        Some(crate::diff::aztec_medieval_pair::WIDENING_AZTEC_MEDIEVAL_FRAME_4602),
    ),
    // **The Inca at a held Enlightenment age** (item 3648): Great Sahara —
    // first try 3095 of 4045 by the count and the sequence, widened on
    // run1310b over 3089..3345 (the word's block 3096), the rounds
    // compared. Whole since item 3659, 4045 of 4045 (the Musketeers' and
    // Fusiliers' bays, pieces 753 and 790), the closing state compared;
    // the gap 3002..3088 widened on run1323 and the closing window on
    // run1323c over 3790..4046 (the closing block), the rounds compared.
    (
        "INCA_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::inca_enlightenment_pair::INCA_ENLIGHTENMENT_PAIR_WORD,
        Some("inca_enlightenment_pair_run1323c_s_closing_window_is_widened_whole"),
        3659,
        Some(crate::diff::inca_enlightenment_pair::WIDENING_INCA_ENLIGHTENMENT_FRAME_4045),
    ),
    // **The Indians at a held Enlightenment age** (item 3649): East Indies
    // — first try 4157 of 5000 by the count and the sequence, widened on
    // run1312b over 4151..4407 (the word's block 4158), the rounds
    // compared; whole at 5000 since item 3660 (pieces 294's and 1809's
    // bays), widened on run1324b over 4905..5001 (the closing block).
    (
        "INDIAN_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::indian_enlightenment_pair::INDIAN_ENLIGHTENMENT_PAIR_WORD,
        Some("indian_enlightenment_pair_run1324b_s_word_frame_is_widened_whole"),
        3660,
        Some(crate::diff::indian_enlightenment_pair::WIDENING_INDIAN_ENLIGHTENMENT_FRAME_4911),
    ),
    // **The Americans at a held Enlightenment age** (item 3650): East
    // Indies — first try 3215 of 6669 by the count and the sequence,
    // widened on run1314b over 3209..3465 (the word's block 3216), the
    // rounds compared. Whole since item 3661, 6669 of 6669 (the marines'
    // trench, their boat's hits and speed, and piece 69's bays), the
    // closing state compared; the old word's clocks widened on run1325,
    // 5583's window on run1325b and the closing window on run1325d over
    // 6414..6670 (the closing block), the rounds compared.
    (
        "AMERICAN_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::american_enlightenment_pair::AMERICAN_ENLIGHTENMENT_PAIR_WORD,
        Some("american_enlightenment_pair_run1325d_s_closing_window_is_widened_whole"),
        3661,
        Some(crate::diff::american_enlightenment_pair::WIDENING_AMERICAN_ENLIGHTENMENT_FRAME_6669),
    ),
    // **The British at a held Classical age, at difficulty 4** (item
    // 3651): East Indies — first try 4567 of 8980 by the count and the
    // sequence, widened on run1316b over 4561..4817 (the word's block
    // 4568), the rounds compared; whole at 8980 since item 3662 (piece
    // 291's bays and `compare_target`'s sea raid arm), widened on run1326b
    // over 8725..8981 (the closing block).
    (
        "BRITISH_CLASSICAL_PAIR_WORD",
        crate::diff::british_classical_pair::BRITISH_CLASSICAL_PAIR_WORD,
        Some("british_classical_pair_run1326b_s_closing_window_is_widened_whole"),
        3662,
        Some(crate::diff::british_classical_pair::WIDENING_BRITISH_CLASSICAL_FRAME_8980),
    ),
    // **The Persians at a held Classical age** (item 3652): Great Lakes —
    // first try 10937 of 11633 by the count and the sequence, widened on
    // run1318b over 10895..11188 (the word's block 10938), the rounds
    // compared; whole at 11633 since item 3663 (pieces 1793's, 1881's,
    // 113's and 1975's bays), widened on run1327b over 11378..11634 (the
    // closing block).
    (
        "PERSIAN_CLASSICAL_PAIR_WORD",
        crate::diff::persian_classical_pair::PERSIAN_CLASSICAL_PAIR_WORD,
        Some("persian_classical_pair_run1327b_s_closing_window_is_widened_whole"),
        3663,
        Some(crate::diff::persian_classical_pair::WIDENING_PERSIAN_CLASSICAL_FRAME_11633),
    ),
    // **The Japanese at a held Medieval age** (item 3664): Great Lakes —
    // whole on its first try, 5140 of 5140, the closing state compared;
    // widened on run1329b over 4884..5141 (the closing block), the rounds
    // compared.
    (
        "JAPANESE_MEDIEVAL_PAIR_WORD",
        crate::diff::japanese_medieval_pair::JAPANESE_MEDIEVAL_PAIR_WORD,
        Some("japanese_medieval_pair_run1329b_s_closing_window_is_widened_whole"),
        3664,
        Some(crate::diff::japanese_medieval_pair::WIDENING_JAPANESE_MEDIEVAL_FRAME_5140),
    ),
    // **The Koreans at a held Medieval age** (item 3665): Great Lakes —
    // first try 3401 of 4559 by the count and the sequence, widened on
    // run1331b over 3295..3652 (the word's block 3402), the rounds
    // compared; **4379** since item 3666 (piece 1090's bays and
    // `Guy::do_turn`'s crew loop), past run1331b's last block, which now
    // reads the standing families alone (4369 → 64): the word's widening
    // is owed (parked 3666). Item 3679 paid it on run1353 (4373..4560) and
    // walked back on run1353b (4195..4373) to 4308, where the decoy's
    // spent arrow held its number; with the spent arrow built the pair
    // closes, **4559**, run1353 the closing window.
    (
        "KOREAN_MEDIEVAL_PAIR_WORD",
        crate::diff::korean_medieval_pair::KOREAN_MEDIEVAL_PAIR_WORD,
        Some("korean_medieval_pair_run1353_s_closing_window_is_widened_whole"),
        3679,
        Some(crate::diff::korean_medieval_pair::WIDENING_KOREAN_MEDIEVAL_FRAME_4559),
    ),
    // **The Germans at a held Industrial age** (item 3667): Great Lakes —
    // first try 4323 of 4772 by the count and the sequence, widened on
    // run1334b over 4295..4574 (the word's block 4324), the rounds
    // compared. Item 3677 moved it to 4348 (the Citizen's attack arm) and
    // walked the same window again: the word's block 4349 parts group
    // 64's orders. Item 3682 closed it, 4772 of 4772 (the merged army's
    // siege anchor stays the Citizen), widened on run1354 over 4516..4773
    // (the closing block), the rounds compared, the closing state whole.
    (
        "GERMAN_INDUSTRIAL_PAIR_WORD",
        crate::diff::german_industrial_pair::GERMAN_INDUSTRIAL_PAIR_WORD,
        Some("german_industrial_pair_run1354_s_closing_window_is_widened_whole"),
        3682,
        Some(crate::diff::german_industrial_pair::WIDENING_GERMAN_INDUSTRIAL_FRAME_4772),
    ),
    // **The Romans at a held Gunpowder age** (item 3671): Great Lakes —
    // first try 2926 of 4062 by the count and the sequence, widened on
    // run1342b over 2895..3177 (the word's block 2927), the rounds
    // compared. Item 3688 closed it, 4062 of 4062 (the Monarch's cavalry
    // arm of `UnitData::attack`), widened on run1357c over 3807..4063 (the
    // closing block), the closing state compared.
    (
        "ROMAN_GUNPOWDER_PAIR_WORD",
        crate::diff::roman_gunpowder_pair::ROMAN_GUNPOWDER_PAIR_WORD,
        Some("roman_gunpowder_pair_run1357c_s_closing_window_is_widened_whole"),
        3688,
        Some(crate::diff::roman_gunpowder_pair::WIDENING_ROMAN_GUNPOWDER_FRAME_4062),
    ),
    // **The French at a held Enlightenment age, at difficulty 4** (item
    // 3672): East Indies — first try 4505 of 4940 by the count and the
    // sequence, widened on run1344b over 4495..4756 (the word's block
    // 4506), the rounds compared. Item 3691 closed it, 4940 of 4940
    // (piece 49's three bays), widened on run1360 over 4685..4941 (the
    // closing block), the rounds compared, the closing state whole.
    (
        "FRENCH_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::french_enlightenment_pair::FRENCH_ENLIGHTENMENT_PAIR_WORD,
        Some("french_enlightenment_pair_run1360_s_closing_window_is_widened_whole"),
        3691,
        Some(crate::diff::french_enlightenment_pair::WIDENING_FRENCH_ENLIGHTENMENT_FRAME_4940),
    ),
    // **The Mongols at a held Enlightenment age** (item 3673): Great Lakes
    // — first try 4854 of 4949 by the count and the sequence, widened on
    // run1346c over 4795..4950 (the word's block 4855, to the closing
    // block), the rounds compared. Item 3692 closed it, 4949 of 4949
    // (piece 154 on piece 153's pivot rows, piece 1105's three bays), on
    // the same window, which reaches the closing block: 89 keys, rounds
    // 294 against 294, the closing state whole.
    (
        "MONGOL_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::mongol_enlightenment_pair::MONGOL_ENLIGHTENMENT_PAIR_WORD,
        Some("mongol_enlightenment_pair_run1346c_s_word_frame_is_widened_whole"),
        3692,
        Some(crate::diff::mongol_enlightenment_pair::WIDENING_MONGOL_ENLIGHTENMENT_FRAME_4854),
    ),
    // **The British at a held Industrial age, at difficulty 4** (item
    // 3668): Great Sahara — first try 2382 of 4767 by the count and the
    // sequence, widened on run1336b over 2295..2633 (the word's block
    // 2383), the rounds compared. Item 3678 moved it to 2939 (the British
    // AA Gun's `BRITISH_AA_COST`), widened on run1352 over 2933..3190 (the
    // word's block 2940), the rounds compared. Item 3683 closed it, 4767 of
    // 4767 (piece 190's turret and piece 65's bays; 2918 between, widened
    // on run1355b over 2903..3168), widened on run1355c over 4512..4768
    // (the closing block), the closing state compared.
    (
        "BRITISH_INDUSTRIAL_PAIR_WORD",
        crate::diff::british_industrial_pair::BRITISH_INDUSTRIAL_PAIR_WORD,
        Some("british_industrial_pair_run1355c_s_closing_window_is_widened_whole"),
        3683,
        Some(crate::diff::british_industrial_pair::WIDENING_BRITISH_INDUSTRIAL_FRAME_4767),
    ),
    // **The Americans at a held Industrial age** (item 3669): Great
    // Sahara — first try 3174 of 5861 by the count and the sequence,
    // widened on run1338b over 3095..3425 (the word's block 3175), the
    // rounds compared. Item 3686 moved it to 5678 (piece 87's bays and the
    // CEO's heal), widened on run1356 over 5595..5861 (the word's block
    // 5679, to the game's end), the rounds compared. Item 3693 closes it,
    // 5861 of 5861: the window runs through the closing block 5862.
    (
        "AMERICAN_INDUSTRIAL_PAIR_WORD",
        crate::diff::american_industrial_pair::AMERICAN_INDUSTRIAL_PAIR_WORD,
        Some("american_industrial_pair_run1356_s_word_frame_is_widened_whole"),
        3686,
        Some(crate::diff::american_industrial_pair::WIDENING_AMERICAN_INDUSTRIAL_FRAME_5678),
    ),
    // **The Russians at a held Gunpowder age** (item 3670): Great Lakes —
    // first try 3711 of 5341 by the sequence (3712 by the count), widened
    // on run1340b over 3695..3961 (the word's block 3712), the rounds
    // compared. Item 3688 closed it, 5341 of 5341 (the Monarch's cavalry
    // arm of `UnitData::attack`), widened on run1357b over 5086..5342 (the
    // closing block), the closing state compared.
    (
        "RUSSIAN_GUNPOWDER_PAIR_WORD",
        crate::diff::russian_gunpowder_pair::RUSSIAN_GUNPOWDER_PAIR_WORD,
        Some("russian_gunpowder_pair_run1357b_s_closing_window_is_widened_whole"),
        3688,
        Some(crate::diff::russian_gunpowder_pair::WIDENING_RUSSIAN_GUNPOWDER_FRAME_5341),
    ),
    // **The Greeks at a held Enlightenment age** (item 3674): Great Lakes —
    // whole on its first try, 4705 of 4705, the closing state compared;
    // widened on run1348b over 4450..4706 (the closing block), the rounds
    // compared.
    (
        "GREEK_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::greek_enlightenment_pair::GREEK_ENLIGHTENMENT_PAIR_WORD,
        Some("greek_enlightenment_pair_run1348b_s_closing_frame_is_widened_whole"),
        3674,
        Some(crate::diff::greek_enlightenment_pair::WIDENING_GREEK_ENLIGHTENMENT_CLOSING),
    ),
    // **The Lakota at a held Enlightenment age** (item 3695): Great Lakes —
    // whole on its first try, 4673 of 4673, the closing state compared;
    // widened on run1364b over 4418..4674 (the closing block), the rounds
    // compared.
    (
        "LAKOTA_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::lakota_enlightenment_pair::LAKOTA_ENLIGHTENMENT_PAIR_WORD,
        Some("lakota_enlightenment_pair_run1364b_s_closing_frame_is_widened_whole"),
        3695,
        Some(crate::diff::lakota_enlightenment_pair::WIDENING_LAKOTA_ENLIGHTENMENT_CLOSING),
    ),
    // **The Chinese at a held Enlightenment age** (item 3675): Great Lakes —
    // its first try parts at 3263 of 3836, the Manchu Musketeer `1/42`'s
    // round landing a frame early in theirs; widened on run1350b over
    // 3195..3514, the rounds compared, and the stride over 101..3201.
    // Item 3704 closed it, 3836 of 3836 (pieces 66 and 1142's bays),
    // widened on run1381b over 3580..3837 (the closing block): 62 keys,
    // rounds 231 against 231, the closing state whole.
    (
        "CHINESE_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::chinese_enlightenment_pair::CHINESE_ENLIGHTENMENT_PAIR_WORD,
        Some("chinese_enlightenment_pair_run1381b_s_closing_frame_is_widened_whole"),
        3704,
        Some(crate::diff::chinese_enlightenment_pair::WIDENING_CHINESE_ENLIGHTENMENT_CLOSING),
    ),
    // **The Spanish at a held Industrial age** (item 3697): Great Lakes at
    // Toughest — its first try parts at 3229 of a game that ends itself on
    // 4200; widened on run1368b over 3195..3480, the rounds compared, and
    // the stride over 101..3201. Item 3705 closed it, 4200 of 4200 (piece
    // 50's bays), widened on run1382b over 3944..4201 (the closing block):
    // 70 keys, rounds 458 against 458.
    (
        "SPANISH_INDUSTRIAL_PAIR_WORD",
        crate::diff::spanish_industrial_pair::SPANISH_INDUSTRIAL_PAIR_WORD,
        Some("spanish_industrial_pair_run1382b_s_closing_frame_is_widened_whole"),
        3705,
        Some(crate::diff::spanish_industrial_pair::WIDENING_SPANISH_INDUSTRIAL_CLOSING),
    ),
    // **The Persians at a held Gunpowder age** (item 3698): East Indies at
    // Hard — its first try parts at 1180 of a game that ends itself on
    // 5673; widened on run1370b over 1095..1431, the rounds compared.
    // Item 3706 moved it 1180 → 3020 (the Elite Pikemen's mask), widened
    // on run1383b over 3014..3270: 672 keys, no rounds. Item 3708 moved
    // it 3020 → 3130 (`find_fort` and an unbuilt fort); the word's block
    // 3131 is inside run1383b's window, 295 keys, no rounds. Item 3709
    // moved it 3130 → 4842 (owner 9 never heads a cell's chain), past
    // every window on disk. Item 3710 widened it on run1387 over
    // 4795..5093 and moved it 4842 → 4948 (a group move takes the
    // builder's mark off), inside the same window: 1933 keys, the rounds
    // compared — the Gun Mahout `1/99`'s round lands a frame later.
    // Item 3713 closed it, 4948 → 5673 of 5673 (piece 213's howdah bays),
    // widened on run1390 over 5416..5674, the closing block: 152 keys,
    // the rounds compared.
    (
        "PERSIAN_GUNPOWDER_PAIR_WORD",
        crate::diff::persian_gunpowder_pair::PERSIAN_GUNPOWDER_PAIR_WORD,
        Some("persian_gunpowder_pair_run1390_s_closing_frame_is_widened_whole"),
        3713,
        Some(crate::diff::persian_gunpowder_pair::WIDENING_PERSIAN_GUNPOWDER_CLOSING),
    ),
    // **The Inca at a held Industrial age** (item 3699): Great Lakes at
    // Toughest — whole on its first try, 4471 of 4471, the closing state
    // compared; widened on run1372b over 4216..4472 (the closing block),
    // the rounds compared.
    (
        "INCA_INDUSTRIAL_PAIR_WORD",
        crate::diff::inca_industrial_pair::INCA_INDUSTRIAL_PAIR_WORD,
        Some("inca_industrial_pair_run1372b_s_closing_frame_is_widened_whole"),
        3699,
        Some(crate::diff::inca_industrial_pair::WIDENING_INCA_INDUSTRIAL_CLOSING),
    ),
    // **The Egyptians at a held Industrial age** (item 3700): East Indies
    // at Hard — its first try parts at 4959 of a game that ends itself on
    // 5689; widened on run1374b over 4895..5210, the rounds compared, and
    // the stride over 101..4901. Item 3707 closed it, 5689 of 5689 (piece
    // 193 on piece 189's turret rows), widened on run1384 over 5433..5690
    // (the closing block): 128 keys, rounds 122 against 122.
    (
        "EGYPTIAN_INDUSTRIAL_PAIR_WORD",
        crate::diff::egyptian_industrial_pair::EGYPTIAN_INDUSTRIAL_PAIR_WORD,
        Some("egyptian_industrial_pair_run1384_s_closing_frame_is_widened_whole"),
        3707,
        Some(crate::diff::egyptian_industrial_pair::WIDENING_EGYPTIAN_INDUSTRIAL_CLOSING),
    ),
    // **The British at a held Medieval age** (item 3701): Great Lakes at
    // Hard — whole on its first try, 5282 of 5282, the closing state
    // compared; widened on run1376b over 5027..5283 (the closing block),
    // the rounds compared.
    (
        "BRITISH_MEDIEVAL_PAIR_WORD",
        crate::diff::british_medieval_pair::BRITISH_MEDIEVAL_PAIR_WORD,
        Some("british_medieval_pair_run1376b_s_closing_frame_is_widened_whole"),
        3701,
        Some(crate::diff::british_medieval_pair::WIDENING_BRITISH_MEDIEVAL_CLOSING),
    ),
    // **The Mongols at a held Medieval age** (item 3702): East Indies at
    // Hard — first try 2595 of 5592, the Fishermen `1/85`'s first
    // `think_fish`; widened on run1378b over 2495..2846, the rounds
    // compared. Item 3709: 2595 → 3989 (owner 9 never heads a cell's
    // chain), a round's landing; widened on run1386 over 3895..4240, the
    // rounds compared. Item 3712: 3989 → 4220 (piece 1178's launch rows),
    // a death; the same window holds it. Item 3714 closed it, 5592 of 5592
    // (piece 150's pivot release rows), widened on run1391b over
    // 5336..5593 (the closing block), the closing state whole.
    (
        "MONGOL_MEDIEVAL_PAIR_WORD",
        crate::diff::mongol_medieval_pair::MONGOL_MEDIEVAL_PAIR_WORD,
        Some("mongol_medieval_pair_run1391b_s_closing_frame_is_widened_whole"),
        3714,
        Some(crate::diff::mongol_medieval_pair::WIDENING_MONGOL_MEDIEVAL_CLOSING),
    ),
    // **The Greeks at a held Medieval age** (item 3703): East Indies at
    // Hard — first try 5626 of 5942, the Heavy Fire Raft `1/70`'s
    // `do_move` draw; widened on run1380b over 5595..5877, the rounds
    // compared. Item 3711 closed it, 5942 of 5942 (the group's slot clamp
    // written back into the table), widened on run1388 over 5686..5943
    // (the closing block), the closing state whole.
    (
        "GREEK_MEDIEVAL_PAIR_WORD",
        crate::diff::greek_medieval_pair::GREEK_MEDIEVAL_PAIR_WORD,
        Some("greek_medieval_pair_run1388_s_closing_frame_is_widened_whole"),
        3711,
        Some(crate::diff::greek_medieval_pair::WIDENING_GREEK_MEDIEVAL_CLOSING),
    ),
    // **The French at a held Medieval age** (item 3717): Great Lakes at
    // Hard — first try 3108 of 4664, the Trebuchet `1/98`'s turn-left
    // animation ending in ours with one `Guy::inc_time` draw; widened on
    // run1393b over 3077..3359, the rounds compared. Item 3735 closed it,
    // 4664 of 4664 (a turn animation loops), widened on run1414 over
    // 4408..4665 (the closing block), the closing state whole.
    (
        "FRENCH_MEDIEVAL_PAIR_WORD",
        crate::diff::french_medieval_pair::FRENCH_MEDIEVAL_PAIR_WORD,
        Some("french_medieval_pair_run1414_s_closing_frame_is_widened_whole"),
        3735,
        Some(crate::diff::french_medieval_pair::WIDENING_FRENCH_MEDIEVAL_CLOSING),
    ),
    // **The Spanish at a held Modern age** (item 3718): East Indies at
    // Hard — first try 3770 of 4081, the Citizen `0/13` going idle in
    // theirs at the end of a flee from a Battleship round ours did not land;
    // widened on run1395b over 3677..4021, the rounds compared. Item 3736
    // moved it 3770 → 4021 on piece 299's turret rows: theirs' `0/13` dies
    // on 4021 under a Tank's round ours flies a frame longer; widened on
    // run1415 over 4015..4082 (the closing block), the rounds compared.
    // Item 3737 closed it whole, 4081 of 4081, on the Tank's pivot rows
    // (piece 200) and the German Bazooka's bays (piece 90); run1415 holds
    // the closing block, so it stays the word's widening.
    (
        "SPANISH_MODERN_PAIR_WORD",
        crate::diff::spanish_modern_pair::SPANISH_MODERN_PAIR_WORD,
        Some("spanish_modern_pair_run1415_s_word_frame_is_widened_whole"),
        3737,
        Some(crate::diff::spanish_modern_pair::WIDENING_SPANISH_MODERN_FRAME_4021),
    ),
    // **The Germans at a held Modern age** (item 3719): Great Lakes at
    // Hard — first try 4077 of 5304, the Citizen `0/12` going idle in
    // theirs at the end of a flee from a Tiger Tank round ours did not land;
    // widened on run1397b over 3995..4328, the rounds compared. Item 3738
    // moved it 4077 → 4299 on pieces 208 and 169's turret rows: theirs'
    // Special Forces `0/0` casts on the Scout Car `1/53` on 4298; the same
    // window holds the word, re-pinned at 282 keys. Item 3739 moved it
    // 4299 → 4586 on `target_opportunity`'s counter-craft arm (an idle
    // Commando-line unit answers a land attacker with Sabotage), past
    // run1397b's last block; widened on run1418 over 4495..4836, the
    // rounds compared. Item 3742 closed it whole, 5304 of 5304, on
    // `update_speed`'s Aluminum arm; widened on run1422 over 5048..5305
    // (the closing block), the rounds compared.
    (
        "GERMAN_MODERN_PAIR_WORD",
        crate::diff::german_modern_pair::GERMAN_MODERN_PAIR_WORD,
        Some("german_modern_pair_run1422_s_closing_frame_is_widened_whole"),
        3742,
        Some(crate::diff::german_modern_pair::WIDENING_GERMAN_MODERN_CLOSING),
    ),
    // **The Egyptians at a held Information age** (item 3720): Great Lakes
    // at difficulty 5 — first try 3244 of 3797, widened on run1399b over
    // 3195..3494. Item 3740 moved the word to 3519 (piece 54's bays), past
    // run1399b's last block, so its row is out until a window capture over
    // the new word pays it (item 3385's shape; `docs/AI.md` §367.1).
    // Item 3743 widened 3519 on run1421 over 3495..3770 — the Main Battle
    // Tank `1/55`'s round of 3514 (piece 203, no row) left the tank's
    // square in ours and struck the Citizen `0/10` a frame late — and
    // closed it on piece 203's bays and piece 207's pivot rows: **whole at
    // 3797**, widened on run1421b over 3765..3798 (the closing block), the
    // rounds compared (`docs/AI.md` §367.2).
    (
        "EGYPTIAN_INFORMATION_PAIR_WORD",
        crate::diff::egyptian_information_pair::EGYPTIAN_INFORMATION_PAIR_WORD,
        Some("egyptian_information_pair_run1421b_s_closing_frame_is_widened_whole"),
        3743,
        Some(crate::diff::egyptian_information_pair::WIDENING_EGYPTIAN_INFORMATION_CLOSING),
    ),
    // **The Maya at a held Information age** (item 3726): Great Lakes at
    // difficulty 5 — whole on its first try, 3330 of 3330, the closing
    // state compared; widened on run1411b over 3075..3331 (the closing
    // block), the rounds compared.
    (
        "MAYA_INFORMATION_PAIR_WORD",
        crate::diff::maya_information_pair::MAYA_INFORMATION_PAIR_WORD,
        Some("maya_information_pair_run1411b_s_closing_frame_is_widened_whole"),
        3726,
        Some(crate::diff::maya_information_pair::WIDENING_MAYA_INFORMATION_CLOSING),
    ),
    // **The first melee** (item 3733): Great Sahara, three seats, a held
    // Gunpowder age — first try 182 of 2600, widened on run1413's stride
    // over 101..432, the rounds compared. Item 3757: 684, over 601..934;
    // item 3759: 759 on piece 126's bays, over 701..1009.
    (
        "GUNPOWDER_MELEE_WORD",
        crate::diff::gunpowder_melee::GUNPOWDER_MELEE_WORD,
        Some("gunpowder_melee_run1413_s_word_window_is_widened_whole"),
        3733,
        Some(crate::diff::gunpowder_melee::WIDENING_GUNPOWDER_MELEE),
    ),
    // **The second melee** (item 3774): Great Sahara, three seats, a held
    // Classical age — first try 718 of 2600, widened on run1450's stride
    // over 601..968, the rounds compared. Item 3785: 784, the same window
    // (block 701 the standing families alone, 801 after the word). Item
    // 3789: 1284, the window moved to 1201..1534.
    (
        "CLASSICAL_MELEE_WORD",
        crate::diff::classical_melee::CLASSICAL_MELEE_WORD,
        Some("classical_melee_run1450_s_word_window_is_widened_whole"),
        3774,
        Some(crate::diff::classical_melee::WIDENING_CLASSICAL_MELEE),
    ),
    // **The third melee** (item 3797): Great Sahara, three seats, a held
    // Information age — first try 623 of 2600, widened on run1468's
    // stride over 601..873, the rounds compared; item 3800 moved it to
    // 628 (the Bomber line refused a helicopter target), 601..878.
    (
        "INFORMATION_MELEE_WORD",
        crate::diff::information_melee::INFORMATION_MELEE_WORD,
        Some("information_melee_run1468_s_word_window_is_widened_whole"),
        3797,
        Some(crate::diff::information_melee::WIDENING_INFORMATION_MELEE),
    ),
    // **The fourth melee** (item 3847): East Indies, three seats, a held
    // Information age, a sea fight across the strait — first try 677 of
    // 2600, widened on run1483's stride over 601..927, the rounds
    // compared. Item 3849 moved it to 1233 (the ships' and the archers'
    // release tables), widened over 1201..1483. Item 3854 moved it to
    // 1613 (the ship heal), widened over 1601..1863. Item 3855 moved it
    // to 1980 (piece 144's release rows), widened over 1901..2230. Item
    // 3857 moved it to 2090 (the scout's sibling on its lineage), widened
    // over 2001..2340; run1487's window 1975..2001 is its value diff.
    // Item 3860 moved it to 2598 (the spiral's centre on a started
    // building), widened over 2501..2600; run1487's 1986, where the French
    // Citizens' order lists no longer part, is its value diff. Item 3862
    // closes the game at 2600 (a sunk transport's rider closes with it),
    // widened over 2501..2601; the closing block 2601, where `1/56` links
    // and `1/0` is gone on both sides, is its value diff.
    (
        "SEA_MELEE_WORD",
        crate::diff::sea_melee::SEA_MELEE_WORD,
        Some("sea_melee_run1483_s_word_window_is_widened_whole"),
        3862,
        Some(crate::diff::sea_melee::WIDENING_SEA_MELEE),
    ),
    // **The fifth melee** (item 3868, `docs/GOLDEN.md` §156): the fourth's
    // lobby with an Airbase a computer. First try 1817 of 2600, widened on
    // run1492's stride over 1801..2067, the rounds compared.
    (
        "AIRBASE_MELEE_WORD",
        crate::diff::airbase_melee::AIRBASE_MELEE_WORD,
        Some("airbase_melee_run1492_s_word_window_is_widened_whole"),
        3868,
        Some(crate::diff::airbase_melee::WIDENING_AIRBASE_MELEE),
    ),
    // **The sixth melee** (item 3971, `docs/GOLDEN.md` §177): the third's
    // lobby with two massed armies, past the death pool's 100. First try
    // 744 of 2600, widened on run1542's stride over 701..995, the rounds
    // compared.
    (
        "CORPSE_MELEE_WORD",
        crate::diff::corpse_melee::CORPSE_MELEE_WORD,
        Some("corpse_melee_run1542_s_word_window_is_widened_whole"),
        3971,
        Some(crate::diff::corpse_melee::WIDENING_CORPSE_MELEE),
    ),
    // **The Russians at a held Information age** (item 3721): East Indies
    // at difficulty 4 — first try 6153 of 6706, widened on run1401b over
    // 6095..6403, the rounds compared. Item 3744: whole at 6706 on
    // `find_nearby_target`'s siege-city arm, widened on run1423c over the
    // closing window 6450..6707.
    (
        "RUSSIAN_INFORMATION_PAIR_WORD",
        crate::diff::russian_information_pair::RUSSIAN_INFORMATION_PAIR_WORD,
        Some("russian_information_pair_run1423c_s_closing_frame_is_widened_whole"),
        3744,
        Some(crate::diff::russian_information_pair::WIDENING_RUSSIAN_INFORMATION_CLOSING),
    ),
    // **The Japanese at a held Modern age** (item 3722): Great Lakes at
    // Hard — first try 3160 of 3866, a farm's chance draw ours spends and
    // theirs does not, downstream of who=1's Infantry (piece 52, no row)
    // rounds landing a frame late on the Citizen `0/4`; widened on
    // run1403b over 3095..3411, the rounds compared — and item 3745 closed
    // it on piece 1108's and 1145's bays and piece 199's pivot rows:
    // **whole at 3866**, widened on run1424b over 3834..3867 (the closing
    // block), the rounds compared (`docs/AI.md` §369.1).
    (
        "JAPANESE_MODERN_PAIR_WORD",
        crate::diff::japanese_modern_pair::JAPANESE_MODERN_PAIR_WORD,
        Some("japanese_modern_pair_run1424b_s_closing_frame_is_widened_whole"),
        3745,
        Some(crate::diff::japanese_modern_pair::WIDENING_JAPANESE_MODERN_CLOSING),
    ),
    // **The Bantu at a held Modern age** (item 3723): Great Lakes at
    // Toughest — first try 3410 of 4395. Item 3746 → 4304: the orphan
    // check's builder scans walk by object number (the builder pick on
    // 3376, run1405c); widened on run1425 over 4295..4395, the rounds
    // compared — and item 3748 closed it on piece 441's bay: **whole at
    // 4395**, the same window reaching the game's last frame
    // (`docs/AI.md` §370.2).
    (
        "BANTU_MODERN_PAIR_WORD",
        crate::diff::bantu_modern_pair::BANTU_MODERN_PAIR_WORD,
        Some("bantu_modern_pair_run1425_s_word_frame_is_widened_whole"),
        3746,
        Some(crate::diff::bantu_modern_pair::WIDENING_BANTU_MODERN_FRAME_4304),
    ),
    // **The Aztecs at a held Modern age** (item 3750): Great Lakes at
    // Toughest — first try 3313 of 3389, a round of who=1's Jaguar
    // Infantry `1/24` exploding a frame early in theirs, launched from
    // piece 60's bay where ours has no row; widened on run1429b over
    // 3295..3390, the rounds compared. Item 3766: whole at 3389 on piece
    // 60's bays and piece 196's pivot rows.
    (
        "AZTEC_MODERN_PAIR_WORD",
        crate::diff::aztec_modern_pair::AZTEC_MODERN_PAIR_WORD,
        Some("aztec_modern_pair_run1429b_s_word_frame_is_widened_whole"),
        3750,
        Some(crate::diff::aztec_modern_pair::WIDENING_AZTEC_MODERN_FRAME_3313),
    ),
    // **The Chinese at a held Modern age** (item 3751): East Indies at
    // Hard — whole on its first try, 4130 of 4130, the closing state
    // compared; widened on run1431b over 3875..4131 (the closing block),
    // the rounds compared.
    (
        "CHINESE_MODERN_PAIR_WORD",
        crate::diff::chinese_modern_pair::CHINESE_MODERN_PAIR_WORD,
        Some("chinese_modern_pair_run1431b_s_closing_frame_is_widened_whole"),
        3751,
        Some(crate::diff::chinese_modern_pair::WIDENING_CHINESE_MODERN_CLOSING),
    ),
    // **The British at a held Modern age** (item 3752): Great Lakes at
    // Toughest — whole on its first try, 3793 of 3793, the closing state
    // compared; widened on run1433b over 3538..3794 (the closing block),
    // the rounds compared.
    (
        "BRITISH_MODERN_PAIR_WORD",
        crate::diff::british_modern_pair::BRITISH_MODERN_PAIR_WORD,
        Some("british_modern_pair_run1433b_s_closing_frame_is_widened_whole"),
        3752,
        Some(crate::diff::british_modern_pair::WIDENING_BRITISH_MODERN_CLOSING),
    ),
    // **The Romans at a held Modern age** (item 3771): East Indies at
    // Hard — whole on its first try, 5234 of 5234, the closing state
    // compared; widened on run1444b over 4979..5235 (the closing block),
    // the rounds compared.
    (
        "ROMAN_MODERN_PAIR_WORD",
        crate::diff::roman_modern_pair::ROMAN_MODERN_PAIR_WORD,
        Some("roman_modern_pair_run1444b_s_closing_frame_is_widened_whole"),
        3771,
        Some(crate::diff::roman_modern_pair::WIDENING_ROMAN_MODERN_CLOSING),
    ),
    // **The Turks at a held Information age** (item 3772): East Indies at
    // Hard — first try 2551 of 5036; widened on run1446b over 2495..2801,
    // the rounds compared. Item 3780 moved it to 3952 (`come_out`'s
    // `FILTER_ALL` sweep, `docs/AI.md` §378.1) and widened it on run1452
    // over 3895..4202, the rounds compared. Item 3782 closed it whole
    // (`find_unit_with_radius` walks the disc's cells, `docs/AI.md` §378.2)
    // and widened it on run1454 over 4781..5037 (the closing block), the
    // rounds compared.
    (
        "TURKISH_INFORMATION_PAIR_WORD",
        crate::diff::turkish_information_pair::TURKISH_INFORMATION_PAIR_WORD,
        Some("turkish_information_pair_run1454_s_closing_frame_is_widened_whole"),
        3782,
        Some(crate::diff::turkish_information_pair::WIDENING_TURKISH_INFORMATION_CLOSING),
    ),
    // **The French at a held Information age** (item 3773): Great Sahara at
    // Moderate — whole on the first try at 3191; widened on run1448b over
    // 2935..3192 (the closing block), the rounds compared.
    (
        "FRENCH_INFORMATION_PAIR_WORD",
        crate::diff::french_information_pair::FRENCH_INFORMATION_PAIR_WORD,
        Some("french_information_pair_run1448b_s_closing_frame_is_widened_whole"),
        3773,
        Some(crate::diff::french_information_pair::WIDENING_FRENCH_INFORMATION_CLOSING),
    ),
    // **The Spanish at a held Information age** (item 3866): Great Lakes at
    // Moderate — whole on the first try at 3500; widened on run1489b over
    // 3244..3501 (the closing block), the rounds compared.
    (
        "SPANISH_INFORMATION_PAIR_WORD",
        crate::diff::spanish_information_pair::SPANISH_INFORMATION_PAIR_WORD,
        Some("spanish_information_pair_run1489b_s_closing_frame_is_widened_whole"),
        3866,
        Some(crate::diff::spanish_information_pair::WIDENING_SPANISH_INFORMATION_CLOSING),
    ),
    // **The Germans at a held Industrial age, at Moderate** (item 3867):
    // Great Lakes at Moderate — whole on the first try at 4784; widened on
    // run1491b over 4528..4785 (the closing block), the rounds compared.
    (
        "GERMAN_INDUSTRIAL_MODERATE_PAIR_WORD",
        crate::diff::german_industrial_moderate_pair::GERMAN_INDUSTRIAL_MODERATE_PAIR_WORD,
        Some("german_industrial_moderate_pair_run1491b_s_closing_frame_is_widened_whole"),
        3867,
        Some(crate::diff::german_industrial_moderate_pair::WIDENING_GERMAN_INDUSTRIAL_MODERATE_CLOSING),
    ),
    // **The Egyptians at a held Modern age** (item 3724): Great Lakes at
    // Hard — first try 3451 of 3878, theirs' `Unit::close` on the Special
    // Forces `0/0` where ours spends a farm's chance draw, downstream of
    // who=1's Churchills (piece 195, no row) rounds landing late; widened
    // on run1407b over 3395..3702, the rounds compared (`docs/AI.md` §371)
    // — and item 3747 closed it on piece 195's `pivot::SAME_AS` row and
    // piece 52's and 89's bays: **whole at 3878**, widened on run1426 over
    // 3695..3878 (to the game's last frame), the rounds compared
    // (`docs/AI.md` §371.1).
    (
        "EGYPTIAN_MODERN_PAIR_WORD",
        crate::diff::egyptian_modern_pair::EGYPTIAN_MODERN_PAIR_WORD,
        Some("egyptian_modern_pair_run1426_s_word_frame_is_widened_whole"),
        3747,
        Some(crate::diff::egyptian_modern_pair::WIDENING_EGYPTIAN_MODERN_FRAME_3748),
    ),
    // **The Americans at a held Information age** (item 3725): Great
    // Lakes at 5 — first try 2385 of 4320, theirs' sixth slot expiry
    // (`Leader::make_stuff+0x63d`) where ours has five, the make list
    // parted on 2384 downstream of who=1's Jet Fighters (295) priced
    // without `AMERICANS_AIRCRAFT`; widened on run1409b over 2295..2635
    // (`docs/AI.md` §372). Item 3755 built the arm: the word moved to 3653,
    // widened on run1434b over 3495..3903 (§372.1). Item 3756's piece 170
    // pivot rows moved it to 3898, inside the same window (§372.2). Item
    // 3758's piece 204 pivot rows (the Abrams) moved it to 4291, widened
    // on run1437b over 4285..4321, the closing block (§372.3). Item 3760
    // closed it — the Jet Fighter's guns, the Strategic Bomber's bays, the
    // TOW's rows and the Abrams' tracers: **whole at 4320**, the gap
    // widened on run1439 over 3897..4292 and the closing block on run1437b,
    // the rounds compared (§372.4).
    (
        "AMERICAN_INFORMATION_PAIR_WORD",
        crate::diff::american_information_pair::AMERICAN_INFORMATION_PAIR_WORD,
        Some("american_information_pair_run1437b_s_word_frame_is_widened_whole"),
        3760,
        Some(crate::diff::american_information_pair::WIDENING_AMERICAN_INFORMATION_FRAME_4291),
    ),
    // **The Japanese at a held Enlightenment age** (item 3696): East Indies
    // at Hard — whole on its first try, 4701 of 4701, the closing state
    // compared; widened on run1366b over 4446..4702 (the closing block),
    // the rounds compared.
    (
        "JAPANESE_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::japanese_enlightenment_pair::JAPANESE_ENLIGHTENMENT_PAIR_WORD,
        Some("japanese_enlightenment_pair_run1366b_s_closing_frame_is_widened_whole"),
        3696,
        Some(crate::diff::japanese_enlightenment_pair::WIDENING_JAPANESE_ENLIGHTENMENT_CLOSING),
    ),
    // **The Germans from an Ancient start** (item 3596): Great Sahara —
    // whole on its first try, 5314 of 5314, the closing state compared;
    // widened on run1244b over 5059..5315 (the closing block).
    (
        "GERMAN_ANCIENT_PAIR_WORD",
        crate::diff::german_ancient_pair::GERMAN_ANCIENT_PAIR_WORD,
        Some("german_ancient_pair_run1244b_s_closing_frame_is_widened_whole"),
        3596,
        Some(crate::diff::german_ancient_pair::WINDOW_GERMAN_ANCIENT_CLOSING),
    ),
    // **The Spanish at a held Classical age** (item 3586): Great Sahara —
    // whole on its first try, 8565 of 8565, the closing state compared;
    // widened on run1232b over 8310..8566 (the closing block).
    (
        "SPANISH_CLASSICAL_PAIR_WORD",
        crate::diff::spanish_classical_pair::SPANISH_CLASSICAL_PAIR_WORD,
        Some("spanish_classical_pair_run1232b_s_closing_frame_is_widened_whole"),
        3586,
        Some(crate::diff::spanish_classical_pair::WINDOW_SPANISH_CLASSICAL_CLOSING),
    ),
    // **The Iroquois from an Ancient start** (item 3584): Great Sahara —
    // whole on its first try, 8420 of 8420, the closing state compared;
    // widened on run1228b over 8165..8421 (the closing block).
    (
        "IROQUOIS_ANCIENT_PAIR_WORD",
        crate::diff::iroquois_ancient_pair::IROQUOIS_ANCIENT_PAIR_WORD,
        Some("iroquois_ancient_pair_run1228b_s_closing_frame_is_widened_whole"),
        3584,
        Some(crate::diff::iroquois_ancient_pair::WINDOW_IROQUOIS_ANCIENT_CLOSING),
    ),
    // **The land map's held Enlightenment pair** (item 3513): the Turks at
    // a held Enlightenment age, Great Sahara — 2501 first try (ours turns a
    // unit on a move where theirs idles it), widened on run1159b over
    // 2495..2751 (block 2502). **3812**, the game's last frame, with
    // `Wall::update_los`'s tower term (item 3543), walked back on run1186
    // (1395..1502) and run1186b's packet; widened on run1186c over
    // 3557..3813 (the closing block 3813), and the closing state scored by
    // `run1159_turkish_enlightenment_pair_closing_state`.
    (
        "TURKISH_ENLIGHTENMENT_PAIR_WORD",
        crate::diff::turkish_enlightenment_pair::TURKISH_ENLIGHTENMENT_PAIR_WORD,
        Some("turkish_enlightenment_pair_run1186c_s_closing_frame_is_widened_whole"),
        3543,
        Some(crate::diff::turkish_enlightenment_pair::WIDENING_TURKISH_ENLIGHTENMENT_CLOSING),
    ),
    // **The peace pair's first word** (item 2320): frame 1384, widened on
    // run848 over 1378..1634 (block 1385); **1984** after item 2351's
    // Lakota food term, widened on run849 over 1978..2235 (block 1985);
    // **2040** after item 2384's `Leader::diplomacy`, in the same window
    // (block 2041). **Item 2388 moved it 2040 → 3302**, past run849's last
    // block (2235), with `release_mustering`'s pre-war gate: run849's test
    // keeps 2040's value diff (block 2041 holds no row). Item 2412 widened
    // 3302 on run853 over 3296..3552 (block 3303) and moved it **3302 →
    // 3479** with `do_queue`'s silo return, in the same window (block
    // 3480). **Item 2423 moved it 3479 → 4544** with `calc_cost`'s no-rush
    // timer, past run853's last block (3552), and widened 4544 on run855
    // over 4538..4794 (block 4545). **Item 2460 moved it 4544 → 4859**
    // with the peace's end (`Game::do_frame:202`), past run855's last
    // block (4794): run855's test keeps 4544's value diff, and 4859 is
    // widened on run861 over 4853..5109 (block 4860). **Item 2491 moved it
    // 4859 → 5036** with `train_time`'s President arm, in the same window
    // (block 5037). **Item 2526 moved it 5036 → 5135** with `train_time`'s
    // Space Program arm, past run861's last block (5109): run861's test
    // keeps 5036's value diff (block 5037), and 5135 is widened on run866
    // over 5129..5385 (block 5136, item 2554). **Item 2554 moved it 5135 →
    // 5225** with `attack_dist`'s `is_plane`, and **item 2609 5225 → 5315**
    // with the crash round's held slot, both in the same window (blocks
    // 5226 and 5316). **Item 2638 moved it 5315 → 5407** with `move_step`'s
    // snap-arm tile refusal, past run866's last block (5385): run866's test
    // keeps 5315's value diff (block 5316), and 5407 is widened on run867
    // over 5401..5657 (block 5408, item 2677). **Item 2677 moved it 5407 →
    // 5476** with the crash round's strike, in the same window (block
    // 5477), widened there by item 2737, which **moved it 5476 → 5499**
    // with `find_upath`'s zeroed near goal, in the same window (block
    // 5500), widened there by item 2761, which **moved it 5499 → 5564**
    // with `Unit::close`'s count, in the same window (block 5565).
    // **Item 2780 moved it 5564 → 5982** with `was_really_seen`'s leader
    // exits, past run867's last block (5657): run867's test keeps 5564's
    // value diff (block 5565), and 5982 is widened on run879 over
    // 5976..6232 (block 5983, item 2779). **Item 2779 moved it 5982 →
    // 5985** with Capitalism's oil (`calc_gather`'s `006cf454`), in the
    // same window (block 5986). **Item 2808 moved it 5985 → 6452** with
    // `think_carry`'s attack arm, past run879's last block (6232):
    // run879's test keeps 5985's value diff (block 5986, `1/225` from
    // 5976), and 6452 is widened on run881 over 6446..6701 (block 6453,
    // item 2825). **Item 2825 moved it 6452 → 6808** with `max_range`'s
    // CEO term, past run881's last block (6701): run881's test keeps
    // 6452's value diff (block 6453, `1/137`'s `recharging`), and 6808 is
    // widened on run882 over 6802..6821 (block 6809, item 2845). **Item
    // 2845 moved it 6808 → 6821** with `find_attack_pos`'s held-clear
    // `0x800000`, in the same window (block 6822 is not captured: run882
    // ends at 6821 and the closing 6823); run882's test keeps 6808's
    // value diff (block 6809, `1/63`'s ring), and 6821's widening is
    // owed by item 2864. **Item 2864 widened 6821 on run883 over 6815..6823
    // (block 6822, on to the closing block 6823) and moved it 6821 →
    // 6822, the game's last frame**, with the MLRS' army shortcut, the
    // mandatory chase and `fight:482`'s slot test: the draw stream agrees
    // to the end, and the closing state is scored by
    // `run883_lakota_pair_closing_state`.
    (
        "LAKOTA_PAIR_WORD",
        crate::diff::lakota_pair::LAKOTA_PAIR_WORD,
        Some("run883_s_closing_frame_is_widened_whole"),
        2864,
        Some(crate::diff::lakota_pair::WIDENING_LAKOTA_CLOSING),
    ),
    // **The battery's word** (item 2904, DECISIONS 72): frame 576, the
    // battery's first try, widened on run886 over 570..826 (block 577).
    // **Item 2931 moved it 576 → 5577** with the Germans' flat per-city
    // gather, past run886's last block (826): run886's test keeps 576's
    // value diff (block 577, who=1's Village `1/2007` and its `income`),
    // and 5577 is widened on run891 over 5571..5827 (block 5578, item
    // 2931). **Item 2956 moved it 5577 → 6585** with `blocked_site`'s
    // unseen tally, past run891's last block (5827): run891's test keeps
    // 5577's value diff (block 5578, who=1's two Village offers), run893's
    // the site table's on 3976, and 6585 is widened on run893c over
    // 6579..6836 (block 6586, item 2956). **Item 2974 moved it 6585 →
    // 12815** with the Germans' Fire Raft line, past run893c's last block
    // (6836): run893c's test keeps 6585's value diff (block 6581, who=1's
    // make list heading the Fire Raft), and 12815 is widened on run910 over
    // 12809..13066 (block 12816, item 2974). **Item 3086 moved it 12836 →
    // 13519, the game's last frame**, with the attackers' overreach on a
    // dead target and the orderless recharging gate: run910's test keeps
    // 12836's value diff (block 12837, `1/31`'s `collide`) and 13054's
    // (block 13055, `1/65`'s `idle`), and the close is compared whole on
    // run643's own closing block 13520 by `run643_german_closing_state`.
    (
        "GERMAN_WORD",
        crate::diff::german_word::GERMAN_WORD,
        Some("run643_german_closing_state"),
        3086,
        Some(crate::diff::german_word::WIDENING_GERMAN_CLOSING),
    ),
    // **The battery's second word** (item 3107, DECISIONS 72): frame 0,
    // the Iroquois lobby's first try, widened on run897's own block 1 (the
    // state frame 0 writes; `run897_s_word_frame_is_widened_whole` keeps
    // its value diff). **Item 3107 moved it 0 → 1120** with the Iroquois
    // Scout's forest walker, past the start dump's blocks (1, 36, 37) and
    // into run897b's `cover=0` stream, which dumps no block there: 1120's
    // widening was run918's, 1114..1370, and run918b's stride-4 gap 38..1114
    // walked it back to block 894 (item 3117, `run918_s_word_frame_is_
    // widened_whole`, `run918b_s_gap_is_widened_whole`). **Item 3117 moved
    // it 1120 → 1496**, past run918's last block (1370): 1496's widening is
    // run921's, 1371..1626 (item 3140, `run921_s_word_frame_is_widened_
    // whole`), which holds the parting on block 1378 — who=1's `1/7`
    // taking a gather where the original took the re-placed camp's
    // build. **Item 3140 moved it 1496 → 1772** (`action_swarm_around`'s
    // builder mark, `unit_masks |= 0x400`), past run921's last block:
    // 1772 is widened on run922 over 1620..2022 (block 1771, who=1's
    // `1/6` taking the camp's gather in the original; item 3156,
    // `run922_s_word_frame_is_widened_whole`). **Item 3170 moved it 1772
    // → 5144** (`IROQUOIS_FOOD`, and setup's border fixes leaving frame
    // 0's rares count standing; run923 over 1..40 dated both to block 8,
    // `run923_s_food_row_is_widened_whole`), past run922's last block
    // (2022): 5144's widening was item 3186's, run926 over 5138..5394
    // (block 5145 quiet: theirs' extra draw is `1/22`'s special coin under
    // `Army::use_scouts`, which writes nothing; `run926_s_word_frame_is_
    // widened_whole`). **Item 3186 moved it 5144 → 5576** (the scouts' and
    // spies' turn), past run926's last block: 5576's widening is item
    // 3202's, run928 over 5570..5826 (`run928_s_word_frame_is_widened_
    // whole`), whose first block already parts; run930 over 5556..5578 at
    // `GUYS=4` walks it back to block 5564, the Slinger squad's
    // `ATTACKTO` (the followers' offsets, the figures' speed 28 against
    // 35), and names the word's drawer, `1/26`'s figure stopping on 5574
    // and wrapping into its idle roll on 5576 (`run930_s_squad_is_
    // widened_whole`). **Item 3211 moved it 5576 → 5843 → 6982**
    // (`is_modern_infantry`'s Iroquois arm, then `UnitData::speed`'s spear
    // arm); 5843 was widened on run932 over 5826..6094
    // (`run932_s_word_frame_is_widened_whole`), and 6982 is past it, owed
    // as 3230 (the lane's 3229, renumbered at the merge; `docs/audit/parked-archive.md`).
    // 6982 was widened by item 3231 on run934 over 6976..7232
    // (`run934_s_word_frame_is_widened_whole`): block 6982's `MAKE[3]`, the
    // Senate theirs listed and ours priced. **Item 3231 moved it 6982 →
    // 7033 → 7982** (`get_cost`'s and `construct_time`'s Iroquois Senate
    // arms), past run934's last block: owed as 3241 (the lane's 3232, renumbered at the merge; `docs/audit/parked-archive.md`).
    // 7982 was widened by item 3242 on run937 over 7976..8232
    // (`run937_s_word_frame_is_widened_whole`): block 7980's `MAKE[7].t`,
    // the Javelineers' upgrade ours priced 80/80 and theirs 68/68. **Item
    // 3242 moved it 7982 → 8415** (`get_cost`'s Despotism arm on a
    // Barracks unit), past run937's last block: owed as 3247
    // (`docs/audit/parked-archive.md`). 8415 was widened by item 3248 on run940 over
    // 8409..8665 (`run940_s_word_frame_is_widened_whole`): block 8416's
    // birth, theirs' Javelineers finished under Cotton. **Item 3248 moved
    // it 8415 → 10695** (`train_time`'s Cotton arm), past run940's last
    // block: owed as 3255 (`docs/QUEUE.md`; parked 3254, renumbered from
    // the lane's 3253 at the merge). 10695 was widened by item 3255 on
    // run943 over 10689..10945: block 10692's Scout struck a frame late by
    // the Archers' arrow loosed from the figure. **Item 3255 moved it
    // 10695 → 10700 → 10852** (the bays of pieces 1529 and 1441, the Horse
    // Archers' 1545 pivot releases), inside run943's window, whose state
    // first parts on 10843 (`run943_s_word_frame_is_widened_whole`).
    // **Item 3287 moved it 10917 → 11585** (`set_diags`' corner tail, the
    // Peltasts' bays, `init_real`'s `guy_flags`), past run943's last block
    // (10945): owed as 3297 (`docs/QUEUE.md`; parked 3296, the row item
    // 3287 filed under its heading, numbered at the merge). 11585 was
    // widened by item 3297 on run952 over 11579..11835 and run952b over
    // the gap 10940..11579 (`run952b_s_gap_is_widened_whole`): block
    // 11259's food, The Despot's cut on `0/2002`. **Item 3297 moved it
    // 11585 → 12156** (`Build::plunder`'s hero cut, Ambush's hold), past
    // run952's last block (11835): owed as 3306 (`docs/QUEUE.md`; parked
    // 3305, the row item 3297 filed under its heading, numbered at the merge).
    // 12156 was widened by item 3306 on run954 over 12150..12406 (block
    // 12156's `order:target`, the held building's yield). **Item 3306 moved
    // it 12156 → 12658, the game's last frame**: run954's test keeps
    // 12156's value diff, and the close is compared whole on run897b's own
    // closing block 12659 by `run897b_iroquois_closing_state`.
    (
        "IROQUOIS_WORD",
        crate::diff::iroquois_word::IROQUOIS_WORD,
        Some("run897b_iroquois_closing_state"),
        3306,
        Some(crate::diff::iroquois_word::WIDENING_IROQUOIS_CLOSING),
    ),
    // **The battery's Persian word** (item 3355, DECISIONS 72, 83, 84):
    // frame 6046, the battery's first try, widened on run984 over
    // 6020..6276 (block 6047). Item 3355 moved it 6046 → 6252 with piece
    // 112's release bays, 6252 → 6323 with `do_move`'s captain search,
    // and — widened on run984d over 6317..6573 (block 6324) — 6323 → 6387
    // with piece 1792's bays and 6387 → 7105, the game's last frame, with
    // the Immortals' special strike. The close is compared whole on
    // run979b's own closing block 7106 by `run979b_persian_closing_state`.
    (
        "PERSIAN_WORD",
        crate::diff::persian_word::PERSIAN_WORD,
        Some("run979b_persian_closing_state"),
        3355,
        Some(crate::diff::persian_word::WIDENING_PERSIAN_CLOSING),
    ),
    // **The battery's East Indies Spanish word** (item 3367, DECISIONS 72,
    // 83, 84): frame 9028, the battery's first try (item 3360), promoted
    // here and widened on run993 over 9022..9278 (block 9029). The same item
    // moved it 9028 → 12756 (the danger pass's `ever_seen`, run993b's
    // `danger` plane), widened 12756 on run993c over 12750..13006, moved it
    // 12756 → 14942 (a trained Bark's combat stance, a building find that
    // does not end the think) and widened 14942 on run993d over
    // 14936..15192 (block 14943). **Item 3370 moved it 14942 → 24000, the
    // long's last frame** (a caravan's slot goes with it onto the Merchant
    // Fleet and back): run993d's test keeps 14943's value diff, and the
    // close is compared whole on run986b's own closing block 24001 by
    // `run986b_spanish_east_closing_state`.
    (
        "SPANISH_EAST_WORD",
        crate::diff::spanish_east_word::SPANISH_EAST_WORD,
        Some("run986b_spanish_east_closing_state"),
        3370,
        Some(crate::diff::spanish_east_word::WIDENING_SPANISH_EAST_CLOSING),
    ),
    // **The battery's Aztec word** (item 3361, DECISIONS 72, 83, 84):
    // frame 9130, the battery's first try (item 2975), promoted here and
    // widened on run989 over 9124..9380 (block 9131). Item 3361 moved it
    // 9130 → 17394 with `come_out`'s inside arm lighting no disc (run989b's
    // fog, run989c the Horse Archer's birth), and — widened on run989d
    // over 17388..17554 (block 17395) — 17394 → 17554, the game's last
    // frame, with a detected decoy's bleed. The close is compared whole on
    // run895b's own closing block 17555 by `run895b_aztec_closing_state`.
    (
        "AZTEC_WORD",
        crate::diff::aztec_word::AZTEC_WORD,
        Some("run895b_aztec_closing_state"),
        3361,
        Some(crate::diff::aztec_word::WIDENING_AZTEC_CLOSING),
    ),
    // **The battery's Korean word** (item 3365, DECISIONS 72, 83, 84):
    // frame 9185, the battery's first try (item 3331), promoted here and
    // widened on run991 over 9179..9435 (block 9186). Item 3365 moved it
    // 9185 → 15291 with `get_cost`'s Korean tower step, and — widened on
    // run991b over 15285..15541 (block 15292) — 15291 → 15944, the game's
    // last frame, with the Royal Hwarang's release bays (run991c's rounds,
    // run991d's packet). The close is compared whole on run964b's own
    // closing block 15945 by `run964b_korean_closing_state`.
    (
        "KOREAN_WORD",
        crate::diff::korean_word::KOREAN_WORD,
        Some("run964b_korean_closing_state"),
        3365,
        Some(crate::diff::korean_word::WIDENING_KOREAN_CLOSING),
    ),
    // **The battery's Spanish word at Great Lakes** (item 3390, DECISIONS
    // 72, 83, 84): frame 8384, the battery's first try (item 3384),
    // promoted here and moved 8384 → 13496 with the terraform in the
    // original's singles; widened on run1013 over 13490..13746, run1013b's
    // gap 8381..13485 at a stride of 16 and run1013c's 13463..13489. Item
    // 3390 moved it 13496 → 13639 with the Monarch's siege doubling in
    // `get_speed` and 13639 → 14068, the game's last frame, with the same
    // arm in `do_cast`'s pack clock. The close is compared whole on
    // run1008b's own closing block 14069 by
    // `run1008b_spanish_lakes_closing_state`.
    (
        "SPANISH_LAKES_WORD",
        crate::diff::spanish_lakes_word::SPANISH_LAKES_WORD,
        Some("run1008b_spanish_lakes_closing_state"),
        3390,
        Some(crate::diff::spanish_lakes_word::WIDENING_SPANISH_LAKES_CLOSING),
    ),
    // **The battery's American word at Great Lakes** (item 3384,
    // DECISIONS 72, 83, 84): frame 3176, the battery's first try (item
    // 3380), promoted here and widened on run1009 over 3170..3426 (block
    // 3177). Item 3384 moved it 3176 → 6152, the game's last frame, with
    // `calc_gather`'s American Barracks gather. The close is compared whole
    // on run1004b's own closing block 6153 by
    // `run1004b_american_lakes_closing_state`.
    (
        "AMERICAN_LAKES_WORD",
        crate::diff::american_lakes_word::AMERICAN_LAKES_WORD,
        Some("run1004b_american_lakes_closing_state"),
        3384,
        Some(crate::diff::american_lakes_word::WIDENING_AMERICAN_LAKES_CLOSING),
    ),
    // **The battery's Turkish word** (item 3380, DECISIONS 72, 83, 84):
    // frame 14991, the battery's measure on `56f23ba5` (item 2975's lobby,
    // moved by item 3160 and the forty-fifth tranche), promoted here and
    // widened on run1005 over 14985..15241 (block 14992). Item 3380 moved
    // it 14991 → 15503, the game's last frame, with `max_range`'s Turkish
    // siege term. The close is compared whole on run898b's own closing
    // block 15504 by `run898b_turkish_closing_state`.
    (
        "TURKISH_WORD",
        crate::diff::turkish_word::TURKISH_WORD,
        Some("run898b_turkish_closing_state"),
        3380,
        Some(crate::diff::turkish_word::WIDENING_TURKISH_CLOSING),
    ),
    // **The battery's American word** (item 3374, DECISIONS 72, 83, 84):
    // frame 9382, the battery's first try (item 3314), promoted here and
    // widened on run999 over 9376..9632 (block 9383). Item 3374 moved it
    // 9382 → 10982 with `get_cost`'s American land-upgrade arm, — widened
    // on run999b over 10976..11232 (block 10983) — 10982 → 17215 with its
    // government arm, and — widened on run999c over 17209..17465 (block
    // 17216) — 17215 → 24000, the long's last frame, with
    // `construct_time`'s free first wonder. The close is compared whole on
    // run955b's own closing block 24001 by `run955b_american_closing_state`.
    (
        "AMERICAN_WORD",
        crate::diff::american_word::AMERICAN_WORD,
        Some("run955b_american_closing_state"),
        3374,
        Some(crate::diff::american_word::WIDENING_AMERICAN_CLOSING),
    ),
    // **The battery's Dutch word at Great Sahara** (item 3369, DECISIONS
    // 72, 83, 84): frame 311, the battery's first try (item 3365),
    // promoted here and widened on run995 over 305..561 (block 312). Item
    // 3369 moved it 311 → 15725 with the merchant's `think_attack` leg,
    // its `go_to_city` tail and the pack's re-piece, and — widened on
    // run995c over 15719..15975 (block 15726), walked back on run995d over
    // 15462..15718 — 15725 → 16109, the game's last frame, with an
    // unpacked merchant's "over time" piece. The close is compared whole
    // on run990b's own closing block 16110 by
    // `run990b_dutch_sahara_closing_state`.
    (
        "DUTCH_SAHARA_WORD",
        crate::diff::dutch_sahara_word::DUTCH_SAHARA_WORD,
        Some("run990b_dutch_sahara_closing_state"),
        3369,
        Some(crate::diff::dutch_sahara_word::WIDENING_DUTCH_SAHARA_CLOSING),
    ),
    // **The battery's Iroquois word at Great Sahara** (item 3375,
    // DECISIONS 72, 83, 84): frame 13757, the battery's first try (item
    // 3369), promoted here and widened on run1001 over 13751..14007 (block
    // 13758). Item 3375 moved it 13757 → 13810 with `HEAVYARCHERS-NA`'s
    // release bays (piece 1531, run1001d's packet), and — widened on
    // run1001c over 13755..14007 (block 13811) — 13810 → 16371, the game's
    // last frame, with the Cavalry Archers' pivot releases (piece 1546).
    // The close is compared whole on run994b's own closing block 16372 by
    // `run994b_iroquois_sahara_closing_state`.
    (
        "IROQUOIS_SAHARA_WORD",
        crate::diff::iroquois_sahara_word::IROQUOIS_SAHARA_WORD,
        Some("run994b_iroquois_sahara_closing_state"),
        3375,
        Some(crate::diff::iroquois_sahara_word::WIDENING_IROQUOIS_SAHARA_CLOSING),
    ),
    // **The battery's German word at Great Sahara** (item 3378, DECISIONS
    // 72, 83, 84): frame 13582, the battery's first try (item 3375),
    // promoted here and widened on run1003 over 13576..13832 (block 13583).
    // Item 3378 moved it 13582 → 19483, the game's last frame, with
    // `GERMAN_INDUSTRY_DISCOUNT` on `get_cost`'s industry lines (block
    // 13579's Carpentry, `val` 30000 against 120000). The close is compared
    // whole on run1000b's own closing block 19484 by
    // `run1000b_german_sahara_closing_state`.
    (
        "GERMAN_SAHARA_WORD",
        crate::diff::german_sahara_word::GERMAN_SAHARA_WORD,
        Some("run1000b_german_sahara_closing_state"),
        3378,
        Some(crate::diff::german_sahara_word::WIDENING_GERMAN_SAHARA_CLOSING),
    ),
    // **The battery's Inca word at Great Sahara** (items 3385 and 3393,
    // DECISIONS 72, 83, 84): frame 13126, the battery's first try (item
    // 3383), promoted by item 3385 and moved to 13416 on run1011's window
    // (13104..13360). Item 3393 widened 13416 on run1014 over
    // 13410..13666 (block 13417) and moved it 13416 → 15632, the game's
    // last frame, with a decoy's overflow striking its captain (run1015's
    // gap blocks 13355..13412, run1015b's packet at 13392). The close is
    // compared whole on run1006b's own closing block 15633 by
    // `run1006b_inca_sahara_closing_state`.
    (
        "INCA_SAHARA_WORD",
        crate::diff::inca_sahara_word::INCA_SAHARA_WORD,
        Some("run1006b_inca_sahara_closing_state"),
        3393,
        Some(crate::diff::inca_sahara_word::WIDENING_INCA_SAHARA_CLOSING),
    ),
    // **The battery's Indian word at Great Sahara** (item 3383, DECISIONS
    // 72, 83, 84): frame 15922, the battery's first try (item 3378),
    // promoted here and widened on run1007 over 15916..16172 (block 15923).
    // Item 3383 moved it 15922 → 16548 with piece 1898's pivot releases
    // (the Indian Heavy Horse Archer, run1007b's packet and round), and —
    // widened on run1007c over 16542..16564 (block 16549) — 16548 →
    // 16564, the game's last frame, with `cavarch_fight`'s second-range
    // bracket for the Gun Mahout. The close is compared whole on run1002b's
    // own closing block 16565 by `run1002b_indian_sahara_closing_state`.
    (
        "INDIAN_SAHARA_WORD",
        crate::diff::indian_sahara_word::INDIAN_SAHARA_WORD,
        Some("run1002b_indian_sahara_closing_state"),
        3383,
        Some(crate::diff::indian_sahara_word::WIDENING_INDIAN_SAHARA_CLOSING),
    ),
    // **The battery's Lakota word** (item 3345, DECISIONS 72, 83, 84):
    // frame 6071, the battery's first try, widened on run980 over
    // 6065..6321 (block 6072). Item 3345 moved it 6071 → 7902, the game's
    // last frame, with the `NA`-style Slinger's release bays (piece 1440;
    // run980 keeps 6071's value diff, run980b the stones' `sx, sy`). The
    // close is compared whole on run975b's own closing block 7903 by
    // `run975b_lakota_closing_state`.
    (
        "LAKOTA_WORD",
        crate::diff::lakota_word::LAKOTA_WORD,
        Some("run975b_lakota_closing_state"),
        3345,
        Some(crate::diff::lakota_word::WIDENING_LAKOTA_CLOSING),
    ),
    // **The battery's Bantu word** (item 3343, DECISIONS 72, 83): frame
    // 4, the battery's first try, widened on run978 over 1..256 (block 5).
    // Item 3343 moved it 4 → 3184 with `update_speed`'s Bantu arm, 3184 →
    // 4376 with a script's research priced against the whole bucket and a
    // group's escrow flag (run978b over 3178..3434, run978c the gap,
    // run978d the escrow window), 4376 → 15582 with a tech in research
    // refused (run978e over 4370..4626), and 15582 → 23627, the game's
    // last frame, with `get_cost`'s rares' tail (run978f over
    // 15576..15832 keeps 15582's value diff, who=1's Enlightenment Age
    // offer). The close is compared whole on run972b's own closing block
    // 23628 by `run972b_bantu_closing_state`.
    (
        "BANTU_WORD",
        crate::diff::bantu_word::BANTU_WORD,
        Some("run972b_bantu_closing_state"),
        3343,
        Some(crate::diff::bantu_word::WIDENING_BANTU_CLOSING),
    ),
    // **The battery's French word** (item 3347, DECISIONS 72, 83, 84):
    // frame 13422, the battery's first try (item 3343), promoted here.
    // Item 3347 moved it 13422 → 13843 with `train_time`'s French siege
    // arm and 13843 → 14604 with the Crossbowman's and the Cavalry
    // Archer's release nodes (run982 over 13416..14093), and 14604 →
    // 16764, the game's last frame, with a decoy's own-cell sight
    // (run982b over 14598..14854 keeps 14604's value diff, the decoy
    // Hussars `1/100`'s attack on `0/1`). The close is compared whole on
    // run977b's own closing block 16765 by `run977b_french_closing_state`.
    (
        "FRENCH_WORD",
        crate::diff::french_word::FRENCH_WORD,
        Some("run977b_french_closing_state"),
        3347,
        Some(crate::diff::french_word::WIDENING_FRENCH_CLOSING),
    ),
    // **The battery's Maya word** (item 3338, DECISIONS 72, 83): frame
    // 776, the battery's first try, widened on run973 over 770..1026
    // (block 777). Item 3338 moved it 776 → 10497 with `get_cost`'s Maya
    // timber arm, 10497 → 12197 with `find_target`'s bordering read off
    // the city's owner (run973b over 10491..10747, run973c the gap), and
    // 12197 → 13086, the game's last frame, with the Horse Archer's
    // release nodes (run973d over 12191..12447 keeps 12197's value diff,
    // the Scout `0/0`'s `damage_frame`; run973e/f the rounds). The close
    // is compared whole on run966b's own closing block 13087 by
    // `run966b_maya_closing_state`.
    (
        "MAYA_WORD",
        crate::diff::maya_word::MAYA_WORD,
        Some("run966b_maya_closing_state"),
        3338,
        Some(crate::diff::maya_word::WIDENING_MAYA_CLOSING),
    ),
    // **The battery's Egyptian word** (item 3332, DECISIONS 72, 83): frame
    // 2974, the Egyptian lobby's first try, widened on run967 over
    // 2968..3225 with run967b the gap at stride 50 (the Egyptian Farm's
    // wealth and `reveal_fog`'s `ever_seen`). **Item 3332 moved it 2974 →
    // 15782**, widened on run967c over 15776..16033
    // (`run967c_s_word_frame_is_widened_whole`: who=1's Metal Alloys
    // value on the make list, 54000 against 216000: the Hanging Gardens'
    // industry discount). **And 15782 → 15982** on the same window
    // (who=1's building 417 offered where theirs researches Metal Alloys),
    // **and 15982 → 20031** on it again (the census's `gather_slots`, one
    // field with the ledger's), widened on **run967g** over 20025..20282
    // (`run967g_s_word_frame_is_widened_whole`: who=1's `1/162` and
    // `1/163` in a fight, 3286 keys on the first try). **Item 3336 moved
    // it 20031 → 20380, the game's last frame** (`do_move`'s `ATTACK`
    // retarget, a follower's fire on the move, a packer's kept pack):
    // run967g's test keeps 20031's value diff, run971 holds the last
    // blocks (20368..20380, the Musketeer's release nodes), and the close
    // is compared whole on run645's own closing block 20381 by
    // `run645_egyptian_closing_state`.
    (
        "EGYPTIAN_WORD",
        crate::diff::egyptian_word::EGYPTIAN_WORD,
        Some("run645_egyptian_closing_state"),
        3336,
        Some(crate::diff::egyptian_word::WIDENING_EGYPTIAN_CLOSING),
    ),
    // **The battery's Japanese word** (item 3331, DECISIONS 72, 83): frame
    // 576, the Japanese lobby's first try. run960 dumps blocks 0..36 and
    // run960b its setup and closing blocks only, so no dump on disk held
    // the word's block: its widening is run965's window over 570..826
    // (`run965_s_word_frame_is_widened_whole`: who=1's timber and food,
    // the Japanese farm arms). **Item 3331 moved it 576 → 24000, the
    // long's last frame**: run965's test keeps 576's value diff, and the
    // close is compared whole on run960b's own closing block 24001 by
    // `run960b_japanese_closing_state`.
    (
        "JAPANESE_WORD",
        crate::diff::japanese_word::JAPANESE_WORD,
        Some("run960b_japanese_closing_state"),
        3331,
        Some(crate::diff::japanese_word::WIDENING_JAPANESE_CLOSING),
    ),
    // **The battery's Greek word** (item 3326, DECISIONS 72, 83): frame
    // 176, the Greek lobby's first try. run957 dumps blocks 0..36 and
    // run957b its setup and closing blocks only, so no dump on disk held
    // the word's block: its widening is run961's window over 170..426
    // (`run961_s_word_frame_is_widened_whole`). **Item 3326 moved it 176 →
    // 1976** (the Greek research-time arm), widened on run961b over
    // 1970..2226, with run961c the gap 37..170; **and 1976 → 19182** (the
    // Greek research cost and Library arms), widened on run961d over
    // 19176..19432 (`run961d_s_word_frame_is_widened_whole`: who=1's
    // `pop_cap`, the Colossus' 50). **And 19182 → 24000, the long's last
    // frame** (the Colossus' cap): run961d's test keeps 19182's value diff,
    // and the close is compared whole on run957b's own closing block 24001
    // by `run957b_greek_closing_state`.
    (
        "GREEK_WORD",
        crate::diff::greek_word::GREEK_WORD,
        Some("run957b_greek_closing_state"),
        3326,
        Some(crate::diff::greek_word::WIDENING_GREEK_CLOSING),
    ),
    // **The battery's Great Sahara word** (item 3318, DECISIONS 72, 83):
    // frame 576, the Spanish lobby's first try. run896 dumps blocks 0..36
    // and run896b its setup and closing blocks only, so no dump on disk
    // held the word's block: its widening is run958's window over
    // 570..826 (`run958_s_word_frame_is_widened_whole`). The item's
    // `leader_flags 0x1000` arm moved it 576 → 7785, past the window and
    // past every dump on disk; run958d widened 7785 over 7779..8035
    // (`run958d_s_word_frame_is_widened_whole`), and Salt's Barracks arm
    // moved it 7785 → 14382, past that window too; run958e widened 14382
    // over 14376..14632 (`run958e_s_word_frame_is_widened_whole`), and
    // Relics' research arm moved it 14382 → 22692, eight frames from the
    // game's end; run958f widened 22692 over 22686..22701
    // (`run958f_s_word_frame_is_widened_whole`), and **22692 → 22700**, the
    // game's end, with a decoy counting for neither side of
    // `check_capture`'s tally; the close is compared whole on run896b's
    // closing block 22701 by `run896b_spanish_closing_state`.
    (
        "SPANISH_WORD",
        crate::diff::spanish_word::SPANISH_WORD,
        Some("run896b_spanish_closing_state"),
        3318,
        Some(crate::diff::spanish_word::WIDENING_SPANISH_CLOSING),
    ),
    // **The battery's Russian word** (item 3342, DECISIONS 72, 83): frame
    // 6563, the Russian lobby's first try (item 1465's). run647 dumps
    // blocks 0..36 and run644 its setup and closing blocks only, so no
    // dump on disk held the word's block: its widening is run976's window
    // over 6557..6814 (`run976_s_word_frame_is_widened_whole`: block 6562,
    // the Slinger `1/22`'s move killed in reach with a mate in its block).
    // **Item 3342 moved it 6563 → 7303, the game's last frame**
    // (`do_move`'s unit arm asking `find_collision`): run976's test keeps
    // 6562's value diff, and the close is compared whole on run644's own
    // closing block 7304 by `run644_russian_closing_state`.
    (
        "RUSSIAN_WORD",
        crate::diff::russian_word::RUSSIAN_WORD,
        Some("run644_russian_closing_state"),
        3342,
        Some(crate::diff::russian_word::WIDENING_RUSSIAN_CLOSING),
    ),
    // **The battery's Indian word** (item 3335, DECISIONS 72, 83): frame
    // 221, the Indian lobby's first try. run962 dumps blocks 0..36 and
    // run962b its setup and closing blocks only; the word's windows are
    // run970's (37..472: a goody box's own `ever_seen`, 221 → 1176, and
    // the Indian ramp, → 1177), run970b's (1171..1428: a closed
    // building's number held, 1177 → 9985), run970c's (9979..10236, with
    // run970d's gap behind it: the elephant arm and the Stable's group,
    // 9985 → 14594) and run970e's, which holds 14594
    // (`run970e_s_word_frame_is_widened_whole`). **Item 3340 moved it
    // 14631 → 24000, the long's last frame** (`think_carry_civilian`'s
    // boat region from `get_tregion`): run970e's test keeps 14595's value
    // diff, and the close is compared whole on run962b's own closing block
    // 24001 by `run962b_indian_closing_state`.
    // **The battery's Inca word** (item 3360, DECISIONS 72, 83, 84): frame
    // 7782, the Inca lobby's first try. run969 dumps blocks 0..36 and
    // run969b its setup and closing blocks only; the word's windows are
    // run987's (7776..8032: `calc_gather`'s Inca arm, 7782 → 16516) and
    // run987b's (16510..16766: `Guy::move`'s moving arm spares no turn
    // slot, 16516 → 24000, the long's last frame). run987b's test keeps
    // 16512's value diff, and the close is compared whole on run969b's own
    // closing block 24001 by `run969b_inca_closing_state`.
    (
        "INCA_WORD",
        crate::diff::inca_word::INCA_WORD,
        Some("run969b_inca_closing_state"),
        3360,
        Some(crate::diff::inca_word::WIDENING_INCA_CLOSING),
    ),
    (
        "INDIAN_WORD",
        crate::diff::indian_word::INDIAN_WORD,
        Some("run962b_indian_closing_state"),
        3340,
        Some(crate::diff::indian_word::WIDENING_INDIAN_CLOSING),
    ),
    // **The battery's fifth word** (item 3329, DECISIONS 72, 83): frame
    // 1567, the Dutch lobby's first try, moved 1567 → 23985 by the item.
    // run915 dumps blocks 0..36 and run917 its setup and closing blocks
    // only; the word's windows are run963's (1567), run963b's (5583,
    // 5782), run963c's (22935) and run963d's, which holds 23782 and
    // 23985 to the trace's last block. **Item 3333 moved it 23985 → 24000,
    // the long's last frame** (an Oil Platform priced by the Oil Wells):
    // run963d's test keeps 23985's value diff, and the close is compared
    // whole on run917's own closing block 24001 by
    // `run917_dutch_closing_state`.
    (
        "DUTCH_WORD",
        crate::diff::dutch_word::DUTCH_WORD,
        Some("run917_dutch_closing_state"),
        3333,
        Some(crate::diff::dutch_word::WIDENING_DUTCH_CLOSING),
    ),
    // **The battery's third word** (item 3314, DECISIONS 72, 83): frame
    // 576, the Roman lobby's first try. run899 dumps blocks 0..36 and
    // run899b its setup and closing blocks only, so no dump on disk held
    // the word's block: item 3314 widened it on run956 over 570..826
    // (`run956_s_word_frame_is_widened_whole`): block 570's bucket, the
    // Tower priced without the Romans' quarter off. **Item 3314 moved it
    // 576 → 18026** (`get_cost`'s fort arm), past run956's last block, and
    // widened it on run956b over 18020..18276
    // (`run956b_s_word_frame_is_widened_whole`): nothing on block 18027,
    // the caravan's road search parting on tile (28, 40), the Library
    // `0/2005`'s ring. **And 18026 → 18620**, the game's end, with
    // `place_roads`' teardown; the close is compared whole on run899b's
    // closing block 18621 by `run899b_roman_closing_state`.
    (
        "ROMAN_WORD",
        crate::diff::roman_word::ROMAN_WORD,
        Some("run899b_roman_closing_state"),
        3314,
        Some(crate::diff::roman_word::WIDENING_ROMAN_CLOSING),
    ),
    // **The third map in the coverage pair's lobby** (item 1538): its word
    // was frame 12 on run675/676 (widened on run677 over 6..262), 718 after
    // item 1538's build and **720** on the merged tree, widened on run680
    // over 713..969 (block 721, item 1549), **1182** after item 1549's
    // build, past run680's last block, and **1197** once item 1546's
    // second-capital arm merged; run680's test keeps the move's value diff
    // on 720. Item 1555 widened 1197 on run681 over 1191..1447 (block 1198)
    // and moved it to **1250** by the border pass's rare arm, inside the
    // same window (block 1251); run681's test keeps the move's value diff
    // on the Merchant `1/38`. Item 1561 moved it to **1582** (a walker
    // blocked by a walking animal repaths) and widened it on run683 over
    // 1577..1833 (block 1583); run681's test keeps the move's value diff
    // on `1/35`. Item 1565 moved it to **1818** (a gather enhancer is
    // seated only in the city it is placed for), inside run683 (block
    // 1819); run683's test keeps the move's value diff on the Refinery
    // `1/2045` from 1583. Item 1581 moved it to **1830** (a restarted
    // caravan search consumes the reset flag), inside the same window
    // (block 1831); `run683_s_road_searches_hold_node_for_node` keeps the
    // move's value diff, every road search from 1577 to 1829. Merged with
    // item 1586's army normalize it moved to **1985** (count 2048), past
    // run683's last block (1833), and took run702 over 1979..2235 (block
    // 1986). Item 1583 moved it to **2048** (the silo's launch, the Spy's
    // discount, `reg_free_peasants` read unsigned, the nuke census, the
    // air cap and the lobby's military level: `docs/AI.md` §158), inside
    // the same window (block 2049); the test keeps the move's value diff
    // on `1/43`'s path from 2046.
    (
        "SAHARA_COVERAGE_WORD",
        crate::diff::sahara_coverage::SAHARA_COVERAGE_WORD,
        // Item 1870 built the nuke embargo and the Fort's count escalation
        // and the word moved 3182 -> 3767, past run767 (its test keeps
        // 3182's value diff: 142 -> 112 keys); parked 1877 owes 3767's widening.
        // Item 2055 widened 4266 on run817 over 4260..4341 (block 4267) and
        // moved it to **4340**, the game's last frame: `get_final_loc` from
        // the ring's bottom. run817 runs to the closing block 4341, so the
        // last blocks are widened on it, and the closing state is scored by
        // `run676_sahara_coverage_closing_state`.
        Some("run817_s_word_frame_is_widened_whole"),
        2055,
        Some(crate::diff::sahara_coverage::WIDENING_SAHARA_COVERAGE_FRAME_4266),
    ),
    // **The third map in the successor pair's lobby** (item 2107): frame
    // 2995 on run831, walked from run832's start; widened on run834 over
    // 2989..3269 (block 2996), which runs to the game's closing block. The
    // same item moved it to **3268**, the game's last frame (a done Caravan
    // the limit holds): run834 runs to the closing block 3269, so the last
    // blocks are widened on it, and the closing state is scored by
    // `run831_sahara_mongol_closing_state`.
    (
        "SAHARA_MONGOL_WORD",
        crate::diff::sahara_mongol::SAHARA_MONGOL_WORD,
        Some("run834_s_word_frame_is_widened_whole"),
        2107,
        Some(crate::diff::sahara_mongol::WIDENING_SAHARA_MONGOL_FRAME_2995),
    ),
    (
        "THIRD_WORD_GREAT_SAHARA_TOUGHEST",
        THIRD_WORD_GREAT_SAHARA_TOUGHEST,
        // Item 1398 moved the word to 11882, past run571's window; item
        // 1416 widened it on run574 over 11876..12133, whose test keeps the
        // move's value diff on 11876..11988; item 1429 widened 12538 → 12569
        // on run584 over 12532..12789 (the word's block 12570); item 1472
        // moved the word 12575 → 12744 inside the same window (block 12745);
        // item 1477 moved it 12744 → 12816, past it, and widened it on run640
        // over 12811..12834; item 1493 moved it 12816 → 14363 and widened it
        // on run653 over 14357..14380; item 1503 moved it 14363 → 14512 and
        // widened it on run659 over 14506..14529; item 1510 moved it 14512 →
        // 15101, past it, and widened it on run663 over 15095..15118; item
        // 1517 moved it 15101 → 15213, past it, and widened it on run664 over
        // 15207..15230; item 1522 moved it 15213 → 15275, past run664's and
        // run666's last block (15230), and item 1524 took run668 over
        // 15230..15433, to the game's end, and moved it 15275 → 15378,
        // inside it (block 15379). run668's test keeps the move's value diff
        // on 15247 (`1/153`'s `coll`, gone) and the new word's own block;
        // item 1528 moved it 15378 → 15432, the trace's end, inside run668's
        // window (15230..15433), its closing state scored by
        // `run470_great_sahara_at_toughest_closing_state`;
        // run664's keeps 15207..15230 (empty past the 92 that stand);
        // run663's keeps 15095..15103, run659's 14506..14514, run653's
        // 14357..14364, run640's 12811..12817, run584's 12532.
        Some("run668_s_word_frame_is_widened_whole"),
        1528,
        Some(crate::diff::sahara_toughest::WIDENING_GREAT_SAHARA_TOUGHEST_15275),
    ),
    // **The Aztecs at All Technologies, Great Sahara** (item 3507, DECISIONS
    // 90): a late-age pair's first try, frame 4382 on run1147, walked from
    // run1146's start; widened on run1147b over 4376..4566 (block 4383),
    // which runs to the game's closing block. Item 3514: whole at 4565,
    // the game's last frame, its closing block 4566 the window's last and
    // scored by `run1147_aztec_alltech_pair_closing_state`.
    (
        "AZTEC_ALLTECH_WORD",
        crate::diff::aztec_alltech_pair::AZTEC_ALLTECH_WORD,
        Some("aztec_alltech_pair_run1147b_s_word_frame_is_widened_whole"),
        3514,
        Some(crate::diff::aztec_alltech_pair::WIDENING_AZTEC_ALLTECH_FRAME_4382),
    ),
    // Item 3912: run1506, chapter one hundred and nine, the Airbase's
    // recall and scramble. The widening is run1506 whole; closed at 2600,
    // the trace's end, on the first take.
    (
        "GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINE",
        GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINE,
        Some("chapter_one_hundred_and_nine_s_window_is_widened_whole"),
        3912,
        Some(WIDENING_CHAPTER_ONE_HUNDRED_AND_NINE),
    ),
];

/// **A test that holds several pins reports every one that moved** (parked
/// 973, built by the nineteenth pass). `assert_eq!` stops its test at the
/// first pin that moved, so a re-pin read off one failing run leaves the
/// test's later pins unseen: items 882, 904, 989, 1034 and 1072 each paid a
/// second gate for a pin that sat behind an earlier one's panic, and one
/// of 1072's nine made a killer look as if it had fired.
///
/// A test takes the guard first — `let _pins = Pins::hold();` — and pins
/// with [`pin_eq!`], [`pin_ne!`] and [`pin!`], which read as the `assert`
/// macros do. A pin that moved is recorded and the test goes on; the guard
/// fails the test once, when it drops, with every one. **With no guard on
/// the thread a pin panics where it stands**, so a test that pins and
/// forgot the guard fails as it always did and can never pass on a moved
/// pin. A test that panics past a moved pin prints what it had collected.
pub(crate) mod pins {
    use std::cell::RefCell;

    thread_local! {
        static HELD: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    /// The guard. One to a test, taken on its first line.
    pub(crate) struct Pins(());

    impl Pins {
        pub(crate) fn hold() -> Pins {
            let was = HELD.with(|h| h.borrow_mut().replace(Vec::new()));
            assert!(was.is_none(), "a second `Pins::hold()` on one thread");
            crate::diff::cant_reach::clear();
            crate::diff::coverage_rows::clear();
            Pins(())
        }
    }

    /// Whether this thread's test holds the guard.
    pub(crate) fn held() -> bool {
        HELD.with(|h| h.borrow().is_some())
    }

    /// Record a pin that moved, or panic where no guard holds.
    pub(crate) fn moved(what: String) {
        let unheld = HELD.with(|h| match h.borrow_mut().as_mut() {
            Some(held) => {
                held.push(what);
                None
            }
            None => Some(what),
        });
        if let Some(what) = unheld {
            panic!("{what}");
        }
    }

    impl Drop for Pins {
        fn drop(&mut self) {
            let mut moved = HELD.with(|h| h.borrow_mut().take()).unwrap_or_default();
            // The `cant_reach` tally's own pin (item 3962).
            moved.extend(crate::diff::cant_reach::check());
            if moved.is_empty() {
                // A green widening leaves its windows' rows (item 5780).
                if !std::thread::panicking() {
                    crate::diff::coverage_rows::flush();
                }
                return;
            }
            let report = format!(
                "{} pin{} moved:\n{}",
                moved.len(),
                if moved.len() == 1 { "" } else { "s" },
                moved.join("\n")
            );
            if std::thread::panicking() {
                eprintln!("before the panic, {report}");
            } else {
                panic!("{report}");
            }
        }
    }

    #[test]
    fn a_test_that_holds_several_pins_reports_every_one_that_moved() {
        use crate::diff::testkit::{pin, pin_eq, pin_ne};
        let caught = std::panic::catch_unwind(|| {
            let _pins = Pins::hold();
            pin_eq!((1, 2, 3), (1, 2, 4), "the floor");
            pin_eq!(7, 7, "a pin that holds");
            pin!(1 + 1 == 3, "every row standing on block {}", 20_800);
            pin_ne!(5, 5);
        })
        .expect_err("three pins moved and the guard let the test pass");
        let said = caught.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(said.starts_with("3 pins moved:"), "{said}");
        for want in [
            "the floor",
            "got  (1, 2, 3)",
            "want (1, 2, 4)",
            "every row standing on block 20800",
            "both 5",
        ] {
            assert!(said.contains(want), "the report names no {want:?}: {said}");
        }
        assert!(!said.contains("a pin that holds"), "{said}");
        // The guard is gone with its test: a pin with none panics in place.
        let bare = std::panic::catch_unwind(|| pin_eq!(1, 2, "no guard"))
            .expect_err("a pin with no guard passed");
        let bare = bare.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            bare.contains("no guard") && !bare.contains("pins moved"),
            "{bare}"
        );
        // A guard whose pins all hold says nothing.
        let _pins = Pins::hold();
        pin_eq!(2 + 2, 4, "arithmetic");
    }
}

pub(crate) use pins::Pins;

/// [`pins`]' `assert_eq!`: both sides by reference, printed when they part.
macro_rules! pin_eq {
    ($got:expr, $want:expr $(,)?) => {
        $crate::diff::testkit::pin_eq!($got, $want, "pin_eq")
    };
    ($got:expr, $want:expr, $($arg:tt)+) => {{
        match (&$got, &$want) {
            (got, want) => {
                if *got != *want {
                    $crate::diff::testkit::pins::moved(format!(
                        "  {}:{}: {}\n    got  {:?}\n    want {:?}",
                        file!(),
                        line!(),
                        format_args!($($arg)+),
                        got,
                        want
                    ));
                }
            }
        }
    }};
}
pub(crate) use pin_eq;

/// [`pins`]' `assert_ne!`.
macro_rules! pin_ne {
    ($got:expr, $not:expr $(,)?) => {
        $crate::diff::testkit::pin_ne!($got, $not, "pin_ne")
    };
    ($got:expr, $not:expr, $($arg:tt)+) => {{
        match (&$got, &$not) {
            (got, not) => {
                if *got == *not {
                    $crate::diff::testkit::pins::moved(format!(
                        "  {}:{}: {}\n    both {:?}",
                        file!(),
                        line!(),
                        format_args!($($arg)+),
                        got
                    ));
                }
            }
        }
    }};
}
pub(crate) use pin_ne;

/// [`pins`]' `assert!`.
macro_rules! pin {
    ($ok:expr $(,)?) => {
        $crate::diff::testkit::pin!($ok, "{}", stringify!($ok))
    };
    ($ok:expr, $($arg:tt)+) => {{
        if !$ok {
            $crate::diff::testkit::pins::moved(format!(
                "  {}:{}: {}",
                file!(),
                line!(),
                format_args!($($arg)+)
            ));
        }
    }};
}
pub(crate) use pin;

/// **The AI track's words, one row a game** (parked 1121, 1080 and 1108;
/// the nineteenth pass). Until this table the handoff's guards each read
/// two constants by name, and none of them knew a game's length: when East
/// Indies' second word passed Great Lakes' 5,930 — that game's **end**,
/// closed by item 1099 — the default-map guard asked the queue to name the
/// map no item can move; nothing read the third map's line at all; and
/// the compared pin's window was held to the word by a comment.
///
/// A row is *closed* when its word is its game's length. A closed row owes
/// the test that scored its closing whole-map state: a draw stream that
/// agrees to a game's end says nothing of the end itself (run347's last
/// event was wrong under an agreeing stream, item 1099). An open row names
/// the function that walks its word's window with the recorder on, and
/// `coverage`'s compared pin walks every one.
#[derive(Clone, Copy)]
pub(crate) struct AiWord {
    /// The handoff line that carries it, without its colon.
    pub line: &'static str,
    /// The map as that line spells it, and as the queue's prose does.
    pub map: &'static str,
    pub named: &'static str,
    pub word: i64,
    /// The trace's last frame, or the frame the game ends on.
    pub length: i64,
    /// Owed once the row is closed: the closing state's own test.
    pub endpoint: Option<&'static str>,
    /// Owed while the row is open: the word's window, under `src/diff/`.
    pub window: Option<&'static str>,
}

impl AiWord {
    pub(crate) fn closed(&self) -> bool {
        self.word >= self.length
    }

    /// The row's closing pin, where its line carries its close
    /// ([`AI_CLOSINGS`]).
    pub(crate) fn closing_off(&self) -> Option<usize> {
        AI_CLOSINGS
            .iter()
            .find(|(m, _)| *m == self.map)
            .map(|(_, off)| *off)
    }
}

/// **The handoff lines whose parts carry their close** (Loop 3842): on
/// these a closed row's part reads `<map> w<word> of <length> <n> off`,
/// the `<n>` its closing-state test's pin in [`AI_CLOSINGS`], and an open
/// row's part has no suffix. The third melee's draw stream read `w2600 of
/// 2,600` beside one unit extra at its close (3836c), the line the two
/// closed melees' read, and only the handoff's prose said the game was not
/// closed.
pub(crate) const CLOSING_LINES: &[&str] = &["Melee"];

/// Each closing pin by its row's map, every row of [`CLOSING_LINES`] with
/// an `endpoint` (`floors::tests::every_closing_line_row_has_its_close`).
pub(crate) const AI_CLOSINGS: &[(&str, usize)] = &[
    (
        "GreatSaharaGunpowderMelee",
        crate::diff::gunpowder_melee::GUNPOWDER_MELEE_CLOSING_OFF,
    ),
    (
        "GreatSaharaClassicalMelee",
        crate::diff::classical_melee::CLASSICAL_MELEE_CLOSING_OFF,
    ),
    (
        "GreatSaharaInformationMelee",
        crate::diff::information_melee::INFORMATION_MELEE_CLOSING_OFF,
    ),
    (
        "EastIndiesInformationMelee",
        crate::diff::sea_melee::SEA_MELEE_CLOSING_OFF,
    ),
    (
        "EastIndiesAirbaseMelee",
        crate::diff::airbase_melee::AIRBASE_MELEE_CLOSING_OFF,
    ),
    (
        "GreatSaharaCorpseMelee",
        crate::diff::corpse_melee::CORPSE_MELEE_CLOSING_OFF,
    ),
];

/// A game's length by its line's spelling of the map; the walks that read
/// each trace to its end hold the table to it.
pub(crate) fn ai_word_length(map: &str) -> i64 {
    AI_WORDS
        .iter()
        .find(|w| w.map == map)
        .unwrap_or_else(|| panic!("AI_WORDS has no row for {map}"))
        .length
}

/// The pair whose lower open word is the AI track's default
/// (`docs/DECISIONS.md` 41 §1, 53 §2).
///
/// **The coverage pair since item 1511** (DECISIONS 62 §3): the French
/// pair closed at its end on item 1519, and the coverage pair's row is
/// the newest. **The peace pair since item 2320**: the successor pair
/// closed at its game's end on item 2293 (DECISIONS 61 §6). **The
/// battery's word since item 2904** (DECISIONS 72): the peace pair closed at
/// its end on item 2864, every pair is closed, and the battery's lowest
/// lobby is promoted; it is one game, so its line holds one row. **Two
/// since item 3107**: the Germans closed at 13519 on item 3086 and the
/// battery's next lowest lobby, the Iroquois, joins the line first; the
/// closed row chooses nothing. **The late-age pairs since item 3507**
/// (DECISIONS 90): the late-age pairs are the headline and the battery is
/// closed; the Germans closed whole on their first try (item 3506), and the
/// Aztecs at All Technologies on Great Sahara are the line's first open row.
pub(crate) const NEWEST_PAIR: &str = "Late ages";

pub(crate) const AI_WORDS: &[AiWord] = &[
    // **The battery's Spanish word at Great Lakes** (DECISIONS 72, 83, 84;
    // item 3390): Great Lakes, the Spanish at Difficulty 4 — the held-out
    // battery's lowest open lobby on the measure of `02005991`, minted by
    // item 3384 under rule (2); the game ends itself on 14068. It joins the
    // `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesSpanishTier4",
        named: "Great Lakes (Spanish)",
        word: crate::diff::spanish_lakes_word::SPANISH_LAKES_WORD,
        length: 14_068,
        // Closed by item 3390: the draw stream agrees to 14068, and
        // run1008b's closing block 14069 scores the end itself.
        endpoint: Some("run1008b_spanish_lakes_closing_state"),
        window: Some("spanish_lakes_frame_13496_window"),
    },
    // **The battery's American word at Great Lakes** (DECISIONS 72, 83, 84;
    // item 3384): Great Lakes, the Americans at Difficulty 4 — the held-out
    // battery's lowest open lobby on the measure of `689ddb67`, minted by
    // item 3380 under rule (2); the game ends itself on 6152. It joins the
    // `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesAmericanTier4",
        named: "Great Lakes (Americans)",
        word: crate::diff::american_lakes_word::AMERICAN_LAKES_WORD,
        length: 6_152,
        // Closed by item 3384: the draw stream agrees to 6152, and
        // run1004b's closing block 6153 scores the end itself.
        endpoint: Some("run1004b_american_lakes_closing_state"),
        window: Some("american_lakes_frame_3176_window"),
    },
    // **The battery's Turkish word** (DECISIONS 72, 83, 84; item 3380):
    // Great Lakes, the Turks at Difficulty 4 — the held-out battery's
    // second open lobby on the measure of `56f23ba5`, minted by item 2975;
    // the game ends itself on 15503. It joins the `Battery word` line
    // first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesTurkishTier4",
        named: "Great Lakes (Turks)",
        word: crate::diff::turkish_word::TURKISH_WORD,
        length: 15_503,
        // Closed by item 3380: the draw stream agrees to 15503, and
        // run898b's closing block 15504 scores the end itself.
        endpoint: Some("run898b_turkish_closing_state"),
        window: Some("turkish_frame_14991_window"),
    },
    // **The battery's East Indies Spanish word** (DECISIONS 72, 83, 84;
    // item 3367): East Indies, the Spanish at Difficulty 3 — the held-out
    // battery's lowest open lobby on the measure of `9e63ec11`, minted by
    // item 3360 under rule (2); the game does not end itself (the long runs
    // to 24000). It joins the `Battery word` line first; the closed rows
    // choose nothing.
    AiWord {
        line: "Battery word",
        map: "EastIndiesSpanishTier3",
        named: "East Indies (Spanish)",
        word: crate::diff::spanish_east_word::SPANISH_EAST_WORD,
        length: 24_000,
        // Closed by item 3370: the draw stream agrees to 24000, and
        // run986b's closing block 24001 scores the end itself.
        endpoint: Some("run986b_spanish_east_closing_state"),
        window: Some("spanish_east_frame_14942_window"),
    },
    // **The battery's Inca word** (DECISIONS 72, 83, 84; item 3360): East
    // Indies, the Inca at Difficulty 3 — the held-out battery's lowest open
    // lobby on the measure of `3eb2c76c`, minted by item 3335; the game does
    // not end itself (the long runs to 24000). It joins the `Battery word`
    // line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "EastIndiesIncaTier3",
        named: "East Indies (Inca)",
        word: crate::diff::inca_word::INCA_WORD,
        length: 24_000,
        // Closed by item 3360: the draw stream agrees to 24000, and
        // run969b's closing block 24001 scores the end itself.
        endpoint: Some("run969b_inca_closing_state"),
        window: Some("inca_frame_16516_window"),
    },
    // **The battery's French word** (DECISIONS 72, 83, 84; item 3347):
    // Great Sahara, the French at Difficulty 4 — the held-out battery's
    // second open lobby once item 3343 closed the Bantu; the game ends
    // itself on 16764. It joins the `Battery word` line first; the closed
    // rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaFrenchTier4",
        named: "Great Sahara (French)",
        word: crate::diff::french_word::FRENCH_WORD,
        length: 16_764,
        // The draw stream agrees to 16764 since item 3347, and run977b's
        // closing block 16765 scores the end itself: four buildings and a
        // city apart (who=1's capture of `0/2000` on the last frame, which
        // ours does not make).
        endpoint: Some("run977b_french_closing_state"),
        window: Some("french_frame_14604_window"),
    },
    // **The battery's Persian word** (DECISIONS 72, 83, 84; item 3355):
    // Great Lakes, the Persians at Difficulty 2 — the held-out battery's
    // lowest open lobby once item 3345 closed the Lakota, minted by item
    // 3345 under entry 72's rule (2); the game ends itself on 7105. It
    // joins the `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesPersianTier2",
        named: "Great Lakes (Persians)",
        word: crate::diff::persian_word::PERSIAN_WORD,
        length: 7_105,
        // Closed by item 3355: the draw stream agrees to 7105, and
        // run979b's closing block 7106 scores the end itself.
        endpoint: Some("run979b_persian_closing_state"),
        window: Some("persian_frame_6323_window"),
    },
    // **The battery's Aztec word** (DECISIONS 72, 83, 84; item 3361):
    // Great Sahara, the Aztecs at Difficulty 2 — the held-out battery's
    // next open lobby once item 3359 closed the French; the game ends
    // itself on 17554. It joins the `Battery word` line first; the closed
    // rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaAztecTier2",
        named: "Great Sahara (Aztecs)",
        word: crate::diff::aztec_word::AZTEC_WORD,
        length: 17_554,
        // Closed by item 3361: the draw stream agrees to 17554, and
        // run895b's closing block 17555 scores the end itself.
        endpoint: Some("run895b_aztec_closing_state"),
        window: Some("aztec_frame_17394_window"),
    },
    // **The battery's American word** (DECISIONS 72, 83, 84; item 3374):
    // East Indies, the Americans at Difficulty 1 — the held-out battery's
    // lowest open lobby on the measure of `13bebf18`, minted by item 3314;
    // the game does not end itself (the long runs to 24000). It joins the
    // `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "EastIndiesAmericanTier1",
        named: "East Indies (Americans)",
        word: crate::diff::american_word::AMERICAN_WORD,
        length: 24_000,
        // Closed by item 3374: the draw stream agrees to 24000, and
        // run955b's closing block 24001 scores the end itself.
        endpoint: Some("run955b_american_closing_state"),
        window: Some("american_frame_17215_window"),
    },
    // **The battery's Korean word** (DECISIONS 72, 83, 84; item 3365):
    // Great Sahara, the Koreans at Difficulty 3 — the held-out battery's
    // next open lobby once item 3361 closed the Aztecs, minted by item 3331;
    // the game ends itself on 15944. It joins the `Battery word` line
    // first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaKoreanTier3",
        named: "Great Sahara (Koreans)",
        word: crate::diff::korean_word::KOREAN_WORD,
        length: 15_944,
        // Closed by item 3365: the draw stream agrees to 15944, and
        // run964b's closing block 15945 scores the end itself.
        endpoint: Some("run964b_korean_closing_state"),
        window: Some("korean_frame_15291_window"),
    },
    // **The battery's Dutch word at Great Sahara** (DECISIONS 72, 83, 84;
    // item 3369): Great Sahara, the Dutch at Difficulty 3 — the held-out
    // battery's lowest open lobby on the measure of `efc5d4c1`, minted by
    // item 3365 under entry 72's rule (2); the game ends itself on 16109.
    // It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaDutchTier3",
        named: "Great Sahara (Dutch)",
        word: crate::diff::dutch_sahara_word::DUTCH_SAHARA_WORD,
        length: 16_109,
        // run990b's closing block 16110 scores the end itself.
        endpoint: Some("run990b_dutch_sahara_closing_state"),
        window: Some("dutch_sahara_frame_15725_window"),
    },
    // **The battery's Iroquois word at Great Sahara** (DECISIONS 72, 83,
    // 84; item 3375): Great Sahara, the Iroquois at Difficulty 3 — the
    // held-out battery's lowest open lobby on the measure of `ac79accd`,
    // minted by item 3369 under entry 72's rule (2); the game ends itself
    // on 16371. It joins the `Battery word` line first; the closed rows
    // choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaIroquoisTier3",
        named: "Great Sahara (Iroquois)",
        word: crate::diff::iroquois_sahara_word::IROQUOIS_SAHARA_WORD,
        length: 16_371,
        // Closed by item 3375: the draw stream agrees to 16371, and
        // run994b's closing block 16372 scores the end itself.
        endpoint: Some("run994b_iroquois_sahara_closing_state"),
        window: Some("iroquois_sahara_frame_13810_window"),
    },
    // **The battery's German word at Great Sahara** (DECISIONS 72, 83, 84;
    // item 3378): Great Sahara, the Germans at Difficulty 3 — the held-out
    // battery's lowest open lobby on the measure of `56f23ba5`, minted by
    // item 3375 under entry 72's rule (2); the game ends itself on 19483.
    // It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaGermanTier3",
        named: "Great Sahara (Germans)",
        word: crate::diff::german_sahara_word::GERMAN_SAHARA_WORD,
        length: 19_483,
        // Closed by item 3378: the draw stream agrees to 19483, and
        // run1000b's closing block 19484 scores the end itself.
        endpoint: Some("run1000b_german_sahara_closing_state"),
        window: Some("german_sahara_frame_13582_window"),
    },
    // **The battery's Inca word at Great Sahara** (DECISIONS 72, 83, 84;
    // item 3385): Great Sahara, the Inca at Difficulty 3 — the held-out
    // battery's lowest open lobby on the measure of `60438302`, minted by
    // item 3383 under entry 72's rule (2); the game ends itself on 15632.
    // It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaIncaTier3",
        named: "Great Sahara (Inca)",
        word: crate::diff::inca_sahara_word::INCA_SAHARA_WORD,
        length: 15_632,
        // Closed by item 3393: the draw stream agrees to 15632, and
        // run1006b's closing block 15633 scores the end itself.
        endpoint: Some("run1006b_inca_sahara_closing_state"),
        // run1014's, 13410..13666, the word 13416's own (item 3393).
        window: Some("inca_sahara_frame_13416_window"),
    },
    // **The battery's Indian word at Great Sahara** (DECISIONS 72, 83, 84;
    // item 3383): Great Sahara, the Indians at Difficulty 3 — the held-out
    // battery's lowest open lobby on the measure of `bb82188d`, minted by
    // item 3378 under entry 72's rule (2); the game ends itself on 16564.
    // It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaIndianTier3",
        named: "Great Sahara (Indians)",
        word: crate::diff::indian_sahara_word::INDIAN_SAHARA_WORD,
        length: 16_564,
        // Closed by item 3383: the draw stream agrees to 16564, and
        // run1002b's closing block 16565 scores the end itself.
        endpoint: Some("run1002b_indian_sahara_closing_state"),
        window: Some("indian_sahara_frame_15922_window"),
    },
    // **The battery's Lakota word** (DECISIONS 72, 83, 84; item 3345):
    // Great Lakes, the Lakota at Difficulty 2 — the held-out battery's
    // lowest open lobby once item 3343 closed the Bantu, minted by item
    // 3342 under entry 72's rule (2); the game ends itself on 7902. It
    // joins the `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesLakotaTier2",
        named: "Great Lakes (Lakota)",
        word: crate::diff::lakota_word::LAKOTA_WORD,
        length: 7_902,
        // Closed by item 3345: the draw stream agrees to 7902, and
        // run975b's closing block 7903 scores the end itself.
        endpoint: Some("run975b_lakota_closing_state"),
        window: Some("lakota_frame_6071_window"),
    },
    // **The battery's Bantu word** (DECISIONS 72, 83; item 3343): Great
    // Sahara, the Bantu at Difficulty 4 — the held-out battery's lowest open
    // lobby once item 3338 closed the Maya; the game ends itself on 23627.
    // It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaBantuTier4",
        named: "Great Sahara (Bantu)",
        word: crate::diff::bantu_word::BANTU_WORD,
        length: 23_627,
        // Closed by item 3343: the draw stream agrees to 23627, and
        // run972b's closing block 23628 scores the end itself.
        endpoint: Some("run972b_bantu_closing_state"),
        window: Some("bantu_frame_15582_window"),
    },
    // **The battery's Russian word** (DECISIONS 72, 83; item 3342): Great
    // Lakes, the Russians at Difficulty 2 — the held-out battery's lowest
    // open lobby once item 3340 closed the Indians (the Maya being item
    // 3338's); the game ends itself on 7303. It joins the `Battery word`
    // line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatLakesRussianTier2",
        named: "Great Lakes (Russians)",
        word: crate::diff::russian_word::RUSSIAN_WORD,
        length: 7_303,
        // Closed by item 3342: the draw stream agrees to 7303, and run644's
        // closing block 7304 scores the end itself.
        endpoint: Some("run644_russian_closing_state"),
        window: Some("russian_frame_6563_window"),
    },
    // **The battery's Indian word** (DECISIONS 72, 83; item 3335): East
    // Indies, the Indians at Difficulty 2 — the held-out battery's lowest
    // lobby once item 3333 closed the Dutch; the game does not end itself,
    // and the long runs to 24000. It joins the `Battery word` line first;
    // the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "EastIndiesIndianTier2",
        named: "East Indies (Indians)",
        word: crate::diff::indian_word::INDIAN_WORD,
        length: 24_000,
        // Closed by item 3340: the draw stream agrees to 24000, and
        // run962b's closing block 24001 scores the end itself.
        endpoint: Some("run962b_indian_closing_state"),
        window: Some("indian_frame_14594_window"),
    },
    // **The battery's Maya word** (DECISIONS 72, 83; item 3338): Great
    // Sahara, the Maya at Difficulty 4 — the held-out battery's lowest open
    // lobby once item 3336 closed the Egyptians; the game ends itself on
    // 13086. It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaMayaTier4",
        named: "Great Sahara (Maya)",
        word: crate::diff::maya_word::MAYA_WORD,
        length: 13_086,
        // Closed by item 3338: the draw stream agrees to 13086, and
        // run966b's closing block 13087 scores the end itself.
        endpoint: Some("run966b_maya_closing_state"),
        window: Some("maya_frame_12197_window"),
    },
    // **The battery's Egyptian word** (DECISIONS 72, 83; item 3332): Great
    // Sahara, the Egyptians at Difficulty 4 — the held-out battery's lowest
    // open lobby on the measure of `987c4c33`; the game ends itself on
    // 20380. It joins the `Battery word` line first; the closed rows choose
    // nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaEgyptianTier4",
        named: "Great Sahara (Egyptian)",
        word: crate::diff::egyptian_word::EGYPTIAN_WORD,
        length: 20_380,
        // Closed by item 3336: the draw stream agrees to 20380, and
        // run645's closing block 20381 scores the end itself.
        endpoint: Some("run645_egyptian_closing_state"),
        window: Some("egyptian_close_971_window"),
    },
    // **The battery's fifth word** (DECISIONS 72, 83; item 3329): East
    // Indies, the Dutch at Difficulty 4 — the held-out battery's lowest
    // lobby after the Greeks, which does not end itself: the long runs to
    // 24000. It joins the `Battery word` line first; the closed rows
    // choose nothing.
    AiWord {
        line: "Battery word",
        map: "EastIndiesDutchTier4",
        named: "East Indies (Dutch)",
        word: crate::diff::dutch_word::DUTCH_WORD,
        length: 24_000,
        // Closed by item 3333: the draw stream agrees to 24000, and
        // run917's closing block 24001 scores the end itself.
        endpoint: Some("run917_dutch_closing_state"),
        window: Some("dutch_frame_23782_window"),
    },
    // **The battery's Japanese word** (DECISIONS 72, 83; item 3331): Great
    // Sahara, the Japanese at Difficulty 1 — the held-out battery's lowest
    // lobby once item 3326 closed the Greeks; the game does not end itself,
    // and the long runs to 24000. It joins the `Battery word` line first;
    // the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaJapaneseTier1",
        named: "Great Sahara (Japanese)",
        word: crate::diff::japanese_word::JAPANESE_WORD,
        length: 24_000,
        // Closed by item 3331: the draw stream agrees to 24000, and
        // run960b's closing block 24001 scores the end itself.
        endpoint: Some("run960b_japanese_closing_state"),
        window: Some("japanese_frame_576_window"),
    },
    // **The battery's Greek word** (DECISIONS 72, 83; item 3326): Great
    // Sahara, the Greeks at Difficulty 1 — the held-out battery's lowest
    // lobby once item 3318 closed the Spanish; the game does not end
    // itself, and the long runs to 24000. It joins the `Battery word` line
    // first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaGreekTier1",
        named: "Great Sahara (Greeks)",
        word: crate::diff::greek_word::GREEK_WORD,
        length: 24_000,
        // Closed by item 3326: the draw stream agrees to 24000, and
        // run957b's closing block 24001 scores the end itself.
        endpoint: Some("run957b_greek_closing_state"),
        window: Some("greek_frame_19182_window"),
    },
    // **The battery's Great Sahara word** (DECISIONS 72, 83; item 3318):
    // the Spanish at Difficulty 3 — the held-out battery's lowest lobby
    // once item 3306 closed the Iroquois, which ends itself at 22700. It
    // joins the `Battery word` line first; the closed rows choose nothing.
    AiWord {
        line: "Battery word",
        map: "GreatSaharaSpanishTier3",
        named: "Great Sahara (Spanish)",
        word: crate::diff::spanish_word::SPANISH_WORD,
        length: 22_700,
        // Closed by item 3318: the draw stream agrees to 22700, and
        // run896b's closing block 22701 scores the end itself.
        endpoint: Some("run896b_spanish_closing_state"),
        window: Some("spanish_frame_22692_window"),
    },
    // **The battery's second word** (DECISIONS 72; item 3107): Great
    // Lakes, the Iroquois at Difficulty 3 — the held-out battery's lowest
    // lobby once the Germans closed, which ends itself at 12658. It shares
    // the `Battery word` line with the closed German row, first.
    AiWord {
        line: "Battery word",
        map: "GreatLakesIroquoisTier3",
        named: "Great Lakes (Iroquois)",
        word: crate::diff::iroquois_word::IROQUOIS_WORD,
        length: 12_658,
        // Closed by item 3306: the draw stream agrees to 12658, and
        // run897b's closing block 12659 scores the end itself.
        endpoint: Some("run897b_iroquois_closing_state"),
        window: Some("iroquois_frame_12156_window"),
    },
    // **The battery's third word** (DECISIONS 72, 83; item 3314): East
    // Indies, the Romans at Difficulty 2 — the held-out battery's lowest
    // lobby beside the Spanish, which ends itself at 18620. It shares the
    // `Battery word` line with the Iroquois row and the closed German row.
    AiWord {
        line: "Battery word",
        map: "EastIndiesRomanTier2",
        named: "East Indies (Romans)",
        word: crate::diff::roman_word::ROMAN_WORD,
        length: 18_620,
        // Closed by item 3314: the draw stream agrees to 18620, and
        // run899b's closing block 18621 scores the end itself, with the
        // capture of who=0's Village its residue.
        endpoint: Some("run899b_roman_closing_state"),
        window: Some("roman_frame_18026_window"),
    },
    // **The battery's word** (DECISIONS 72; item 2904): East Indies, the
    // Germans at Difficulty 3 — the held-out battery's lowest lobby, which
    // ends itself at 13519.
    AiWord {
        line: "Battery word",
        map: "EastIndiesGermanTier3",
        named: "East Indies (Germans)",
        word: crate::diff::german_word::GERMAN_WORD,
        length: 13_519,
        // Closed by item 3086: the draw stream agrees to 13519, and
        // run643's closing block 13520 scores the end itself.
        endpoint: Some("run643_german_closing_state"),
        window: Some("german_frame_12815_window"),
    },
    // **The peace pair** (DECISIONS 53 §2, 61 §6; item 2320): East Indies,
    // the Lakota at Difficulty 3 and All Technologies, with five minutes'
    // peace (`RUSH_RULES 10`); the idle human is defeated at 6822.
    AiWord {
        line: "Peace pair",
        map: "EastIndiesLakotaPeace",
        named: "East Indies (Lakota)",
        word: crate::diff::lakota_pair::LAKOTA_PAIR_WORD,
        length: 6_822,
        // Closed by item 2864: the draw stream agrees to 6822, and run883's
        // closing block scores the end itself.
        endpoint: Some("run883_lakota_pair_closing_state"),
        window: Some("lakota_frame_4859_window"),
    },
    // **The successor pair** (DECISIONS 53 §2, 61 §6; item 1728): East
    // Indies, the Mongols at Difficulty 3 and All Technologies.
    AiWord {
        line: "Successor pair",
        map: "EastIndiesMongolAllTech",
        named: "East Indies (Mongols)",
        word: crate::diff::mongol_pair::MONGOL_PAIR_WORD,
        length: 5_056,
        // Item 2293: closed at the game's last frame.
        endpoint: Some("run775_mongol_pair_closing_state"),
        window: None,
    },
    // **The late-age pairs** (DECISIONS 90, item 3506): the Germans at All
    // Technologies, East Indies — the coverage pair's lobby with the nation
    // varied. Whole on its first try: the idle human is defeated at 4175.
    AiWord {
        line: "Late ages",
        map: "EastIndiesGermanAllTech",
        named: "East Indies (Germans, All Technologies)",
        word: crate::diff::german_alltech_pair::GERMAN_ALLTECH_PAIR_WORD,
        length: 4_175,
        endpoint: Some("run1145b_german_alltech_pair_closing_state"),
        window: None,
    },
    // **The Aztecs at All Technologies, Great Sahara** (DECISIONS 90, item
    // 3507): the line's second late-age pair, human Nubians against the Aztecs at Difficulty
    // 3, `STARTING_TECHNOLOGY 8`; the game ends itself on 4565. Whole by
    // item 3514, its closing state compared.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaAztecAllTech",
        named: "Great Sahara (Aztecs)",
        word: crate::diff::aztec_alltech_pair::AZTEC_ALLTECH_WORD,
        length: 4_565,
        endpoint: Some("run1147_aztec_alltech_pair_closing_state"),
        window: Some("aztec_alltech_frame_4382_window"),
    },
    // The Russians at a held Modern age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 6), East Indies (item 3508): the sequence parted
    // on frame 8, the computer's first make-list pass; 3682 after item 3515;
    // 3778 after item 3516; 3921 after item 3519; 4097 after item 3520;
    // 4207 after item 3522; 5651 after item 3524; whole after item 3527.
    AiWord {
        line: "Late ages",
        map: "EastIndiesRussianModern",
        named: "East Indies (Russians, Modern)",
        word: crate::diff::russian_modern_pair::RUSSIAN_MODERN_PAIR_WORD,
        length: 5_841,
        endpoint: Some("run1149_russian_modern_pair_closing_state"),
        window: Some("russian_modern_frame_5651_window"),
    },
    // The Americans at a held Modern age, Great Sahara (item 3509): first
    // try 1995, the Airbase's free Bomber; 4488 with the gate on the tree's
    // Modern Age, of a game that ends itself on 4548. Whole by item 3517,
    // its closing state compared; the closing whole by item 3518.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaAmericanModern",
        named: "Great Sahara (Americans, Modern)",
        word: crate::diff::american_modern_pair::AMERICAN_MODERN_PAIR_WORD,
        length: 4_548,
        endpoint: Some("run1151_american_modern_pair_closing_state"),
        window: Some("american_modern_frame_4488_window"),
    },
    // The Japanese at a held Industrial age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 5), East Indies (item 3510): first try 1351, the
    // Barracks' Riflemen; 3674 with the Japanese Barracks arms, of a game
    // that ends itself on 4547; 4343 with the Destroyer's turrets and the
    // captain retarget on its own target (item 3525), on run1171's window;
    // 4434 with `fight`'s capture approach (item 3528), the same window;
    // 4443 with the Light Tank's turret rows (item 3529). Whole by item
    // 3539, its closing state compared.
    AiWord {
        line: "Late ages",
        map: "EastIndiesJapaneseIndustrial",
        named: "East Indies (Japanese, Industrial)",
        word: crate::diff::japanese_industrial_pair::JAPANESE_INDUSTRIAL_PAIR_WORD,
        length: 4_547,
        endpoint: Some("run1153_japanese_industrial_pair_closing_state"),
        window: Some("japanese_industrial_frame_4343_window"),
    },
    // The Chinese at a held Industrial age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 5), Great Sahara (item 3511): first try 3007, the
    // Armored Cars' rounds from the hull; 3017 with piece 166's turret
    // rows; 3271 with the fire on the move's bearing off the heading (item
    // 3530), widened on run1175; of a game that ends itself on 4467. Whole
    // by item 3538, the Anti-tank Rifle's launch rows; its closing state
    // compared, 14 off, and none off with item 3540's emplaced latch,
    // widened on run1184.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaChineseIndustrial",
        named: "Great Sahara (Chinese, Industrial)",
        word: crate::diff::chinese_industrial_pair::CHINESE_INDUSTRIAL_PAIR_WORD,
        length: 4_467,
        endpoint: Some("run1155_chinese_industrial_pair_closing_state"),
        window: Some("chinese_industrial_closing_window"),
    },
    // The British at a held Enlightenment age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 4), East Indies (item 3512): first try 4587, the
    // Sloop's round a frame early, of a game that ends itself on 5522.
    // Whole at 5522 with the Sloop's and the Highlanders' launch rows (item
    // 3542), the closing state none off.
    AiWord {
        line: "Late ages",
        map: "EastIndiesBritishEnlightenment",
        named: "East Indies (British, Enlightenment)",
        word: crate::diff::british_enlightenment_pair::BRITISH_ENLIGHTENMENT_PAIR_WORD,
        length: 5_522,
        endpoint: Some("run1157_british_enlightenment_pair_closing_state"),
        window: Some("british_enlightenment_closing_window"),
    },
    // The Turks at a held Enlightenment age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 4), Great Sahara (item 3513): first try 2501, ours
    // turning a unit on a move where theirs idles it, of a game that ends
    // itself on 3812; widened on run1159b. Whole by item 3543, the tower
    // term of a building's sight; its closing state compared, none off,
    // widened on run1186c.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaTurkishEnlightenment",
        named: "Great Sahara (Turks, Enlightenment)",
        word: crate::diff::turkish_enlightenment_pair::TURKISH_ENLIGHTENMENT_PAIR_WORD,
        length: 3_812,
        endpoint: Some("run1159_turkish_enlightenment_pair_closing_state"),
        window: Some("turkish_enlightenment_closing_window"),
    },
    // The Persians at a held Medieval age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 2), East Indies (item 3535): first try 2226, the
    // Explorer idling where theirs walks on, of a game that ends itself on
    // 4759; widened on run1181b. 4038 by item 3550, the ferried Explorer
    // keeping its army's attack; widened on run1189b. 4523 by item 3568,
    // the Mahout past `fight`'s reload gate; widened on run1211.
    AiWord {
        line: "Late ages",
        map: "EastIndiesPersianMedieval",
        named: "East Indies (Persians, Medieval)",
        word: crate::diff::persian_medieval_pair::PERSIAN_MEDIEVAL_PAIR_WORD,
        length: 4_759,
        endpoint: Some("run1181_persian_medieval_pair_closing_state"),
        window: Some("persian_medieval_frame_4523_window"),
    },
    // The Greeks at a held Classical age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 1), East Indies (item 3557): first try 8, the
    // AI's make list parting behind the Greeks' opening knowledge, of a
    // game that ends itself on 8126; widened on run1196b. Item 3566: 2616,
    // widened on run1209. Item 3569: 4341, widened on run1212. Item 3571:
    // 7865, widened on run1214. Item 3574: whole at 8126, the Archers'
    // bays; its closing state compared, none off.
    AiWord {
        line: "Late ages",
        map: "EastIndiesGreekClassical",
        named: "East Indies (Greeks, Classical)",
        word: crate::diff::greek_classical_pair::GREEK_CLASSICAL_PAIR_WORD,
        length: 8_126,
        endpoint: Some("run1196_greek_classical_pair_closing_state"),
        window: Some("greek_classical_frame_7865_window"),
    },
    // The Koreans from an Ancient start (`STARTING_TECHNOLOGY` 0,
    // `ENDING_TECHNOLOGY` 1, the lobby's floor), East Indies (item 3559):
    // first try 4350, ours' `Unit::fight` drawing where theirs' unit
    // steps, of a game that ends itself on 5639; widened on run1200b.
    // Item 3578: whole at 5639, the Slingers' and the Hwarang's bays; its
    // closing state compared, none off.
    AiWord {
        line: "Late ages",
        map: "EastIndiesKoreanAncient",
        named: "East Indies (Koreans, Ancient)",
        word: crate::diff::korean_ancient_pair::KOREAN_ANCIENT_PAIR_WORD,
        length: 5_639,
        endpoint: Some("run1200_korean_ancient_pair_closing_state"),
        window: Some("korean_ancient_closing_window"),
    },
    // The Romans at a held Classical age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3556): first try 4069, the
    // Citizen `0/13` dying in theirs alone, of a game that ends itself on
    // 7130; widened on run1194b. Item 3567: whole at 7130, a blow struck
    // in contact doubled; its closing state compared, none off, widened on
    // run1210.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaRomanClassical",
        named: "Great Sahara (Romans, Classical)",
        word: crate::diff::roman_classical_pair::ROMAN_CLASSICAL_PAIR_WORD,
        length: 7_130,
        endpoint: Some("run1194_roman_classical_pair_closing_state"),
        window: Some("roman_classical_closing_window"),
    },
    // The Mongols at a held Classical age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3558): first try 8444,
    // ours' who=1 group 64 leaving its guard, of a game that ends itself on
    // 9884; widened on run1198b. Item 3575: 9744, widened on run1218.
    // Item 3581: whole at 9884, widened on run1224 to the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaMongolClassical",
        named: "Great Sahara (Mongols, Classical)",
        word: crate::diff::mongol_classical_pair::MONGOL_CLASSICAL_PAIR_WORD,
        length: 9_884,
        endpoint: Some("run1198_mongol_classical_pair_closing_state"),
        window: Some("mongol_classical_frame_9772_window"),
    },
    // The Chinese at a held Medieval age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 2), Great Sahara (item 3560): first try 2981, of
    // a game that ends itself on 4520; widened on run1202b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaChineseMedieval",
        named: "Great Sahara (Chinese, Medieval)",
        word: crate::diff::chinese_medieval_pair::CHINESE_MEDIEVAL_PAIR_WORD,
        length: 4_520,
        endpoint: Some("run1202_chinese_medieval_pair_closing_state"),
        window: Some("chinese_medieval_closing_window"),
    },
    // The Lakota at a held Medieval age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 2), East Indies (item 3561): first try 4168, of a
    // game that ends itself on 4973; widened on run1204b. Item 3588: whole
    // at 4973, the closing state scored, the last blocks on run1235c.
    AiWord {
        line: "Late ages",
        map: "EastIndiesLakotaMedieval",
        named: "East Indies (Lakota, Medieval)",
        word: crate::diff::lakota_medieval_pair::LAKOTA_MEDIEVAL_PAIR_WORD,
        length: 4_973,
        endpoint: Some("run1204_lakota_medieval_pair_closing_state"),
        window: Some("lakota_medieval_closing_window"),
    },
    // The Bantu from an Ancient start (`STARTING_TECHNOLOGY` 0, the ending
    // age read back 1), East Indies (item 3562): first try 4185, of a game
    // that ends itself on 6210; widened on run1206b. 5072 with the lobby's
    // type ages (item 3589), widened on run1236b. 5322 with the Umpakati's
    // bays (item 3591), widened on run1238d. Whole from item 3593: the
    // closing state compared, widened on run1240.
    AiWord {
        line: "Late ages",
        map: "EastIndiesBantuAncient",
        named: "East Indies (Bantu, Ancient)",
        word: crate::diff::bantu_ancient_pair::BANTU_ANCIENT_PAIR_WORD,
        length: 6_210,
        endpoint: Some("bantu_ancient_pair_run1206_s_closing_state"),
        window: Some("bantu_ancient_closing_window"),
    },
    // The Japanese at a held Gunpowder age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 3), Great Sahara (item 3563): first try 2839, of
    // a game that ends itself on 3673; widened on run1208b. Whole from
    // item 3590: the closing state compared, widened on run1237b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaJapaneseGunpowder",
        named: "Great Sahara (Japanese, Gunpowder)",
        word: crate::diff::japanese_gunpowder_pair::JAPANESE_GUNPOWDER_PAIR_WORD,
        length: 3_673,
        endpoint: Some("japanese_gunpowder_pair_run1208_s_closing_state"),
        window: Some("japanese_gunpowder_closing_window"),
    },
    // The Iroquois from an Ancient start (`STARTING_TECHNOLOGY` 0, the
    // ending age read back 1), Great Sahara (item 3584): whole on its first
    // try, a game that ends itself on 8420; the closing state compared,
    // widened on run1228b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaIroquoisAncient",
        named: "Great Sahara (Iroquois, Ancient)",
        word: crate::diff::iroquois_ancient_pair::IROQUOIS_ANCIENT_PAIR_WORD,
        length: 8_420,
        endpoint: Some("iroquois_ancient_pair_run1228_s_closing_state"),
        window: Some("iroquois_ancient_closing_window"),
    },
    // The Egyptians at a held Classical age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 1), East Indies (item 3585): first try 5961, of
    // a game that ends itself on 6748; widened on run1230b. Item 3594:
    // 6537, widened on run1241b. Item 3595: 6718, the same window. Whole
    // from item 3598: the closing state compared, run1241b the closing
    // window (it runs to the closing block 6749).
    AiWord {
        line: "Late ages",
        map: "EastIndiesEgyptianClassical",
        named: "East Indies (Egyptians, Classical)",
        word: crate::diff::egyptian_classical_pair::EGYPTIAN_CLASSICAL_PAIR_WORD,
        length: 6_748,
        endpoint: Some("egyptian_classical_pair_run1230_s_closing_state"),
        window: Some("egyptian_classical_frame_6537_window"),
    },
    // The Spanish at a held Classical age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3586): whole on its first
    // try, a game that ends itself on 8565; the closing state compared,
    // widened on run1232b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaSpanishClassical",
        named: "Great Sahara (Spanish, Classical)",
        word: crate::diff::spanish_classical_pair::SPANISH_CLASSICAL_PAIR_WORD,
        length: 8_565,
        endpoint: Some("spanish_classical_pair_run1232_s_closing_state"),
        window: Some("spanish_classical_closing_window"),
    },
    // The Maya from an Ancient start (`STARTING_TECHNOLOGY` 0, read back
    // `ENDING_TECHNOLOGY` 1), East Indies (item 3587): first try 4182, of
    // a game that ends itself on 5935; widened on run1234b. Item 3600:
    // whole, the closing state compared, widened on run1248.
    AiWord {
        line: "Late ages",
        map: "EastIndiesMayaAncient",
        named: "East Indies (Maya, Ancient)",
        word: crate::diff::maya_ancient_pair::MAYA_ANCIENT_PAIR_WORD,
        length: 5_935,
        endpoint: Some("maya_ancient_pair_run1234_s_closing_state"),
        window: Some("maya_ancient_closing_window"),
    },
    // The Germans from an Ancient start (`STARTING_TECHNOLOGY` 0,
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3596): whole on its first
    // try, a game that ends itself on 5314; the closing state compared,
    // widened on run1244b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaGermanAncient",
        named: "Great Sahara (Germans, Ancient)",
        word: crate::diff::german_ancient_pair::GERMAN_ANCIENT_PAIR_WORD,
        length: 5_314,
        endpoint: Some("german_ancient_pair_run1244_s_closing_state"),
        window: Some("german_ancient_closing_window"),
    },
    // The Koreans at a held Classical age (`STARTING_TECHNOLOGY` 1,
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3601): first try 8379 of
    // a game that ends itself on 8777, widened on run1250b. Item 3609:
    // whole at 8777, the Elite Hwarang's bays; its closing state compared.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaKoreanClassical",
        named: "Great Sahara (Koreans, Classical)",
        word: crate::diff::korean_classical_pair::KOREAN_CLASSICAL_PAIR_WORD,
        length: 8_777,
        endpoint: Some("run1250_korean_classical_pair_closing_state"),
        window: Some("korean_classical_closing_window"),
    },
    // The Japanese from an Ancient start (`STARTING_TECHNOLOGY` 0, read
    // back `ENDING_TECHNOLOGY` 1), East Indies (item 3602): first try 4934
    // of a game that ends itself on 6126, widened on run1252b. Item 3610:
    // whole at 6126, piece 1176's bays; the closing state compared,
    // widened on run1264c.
    AiWord {
        line: "Late ages",
        map: "EastIndiesJapaneseAncient",
        named: "East Indies (Japanese, Ancient)",
        word: crate::diff::japanese_ancient_pair::JAPANESE_ANCIENT_PAIR_WORD,
        length: 6_126,
        endpoint: Some("japanese_ancient_pair_run1252_s_closing_state"),
        window: Some("japanese_ancient_closing_window"),
    },
    // The Egyptians at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), Great Sahara (item 3603): first try 3118 of
    // a game that ends itself on 4454, moved to 3238 by piece 48's bays
    // and to 3281 by the squad's dead tail (item 3612), widened on
    // run1254b. Item 3614: whole at 4454, the dead tail's number held; the
    // closing state compared, widened on run1267.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaEgyptianGunpowder",
        named: "Great Sahara (Egyptians, Gunpowder)",
        word: crate::diff::egyptian_gunpowder_pair::EGYPTIAN_GUNPOWDER_PAIR_WORD,
        length: 4_454,
        endpoint: Some("egyptian_gunpowder_pair_run1254_s_closing_state"),
        window: Some("egyptian_gunpowder_closing_window"),
    },
    // The Aztecs from an Ancient start (`STARTING_TECHNOLOGY` 0, read back
    // `ENDING_TECHNOLOGY` 1), East Indies (item 3604): first try 8716 of a
    // game that ends itself on 9258, widened on run1256b. Item 3613: whole
    // at 9258, piece 36's bays; the closing state compared, widened on
    // run1266d.
    AiWord {
        line: "Late ages",
        map: "EastIndiesAztecAncient",
        named: "East Indies (Aztecs, Ancient)",
        word: crate::diff::aztec_ancient_pair::AZTEC_ANCIENT_PAIR_WORD,
        length: 9_258,
        endpoint: Some("aztec_ancient_pair_run1256_s_closing_state"),
        window: Some("aztec_ancient_closing_window"),
    },
    // The Russians at a held Medieval age (`STARTING_TECHNOLOGY` and
    // `ENDING_TECHNOLOGY` 2), Great Sahara (item 3605): first try 3349 (3149
    // before item 3614's slot rule) of a game that ends itself on 4541,
    // widened on run1258b; 4442 on item 3615's tree, widened on run1268b.
    // Item 3618: whole at 4541, attrition's remainder share; the closing
    // state compared, widened on run1268b.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaRussianMedieval",
        named: "Great Sahara (Russians, Medieval)",
        word: crate::diff::russian_medieval_pair::RUSSIAN_MEDIEVAL_PAIR_WORD,
        length: 4_541,
        endpoint: Some("russian_medieval_pair_run1258_s_closing_state"),
        window: Some("russian_medieval_run1268b_window"),
    },
    // The Inca at a held Classical age (`STARTING_TECHNOLOGY` 1,
    // `ENDING_TECHNOLOGY` 1), East Indies (item 3606): first try 4501 of a
    // game that ends itself on 6073, widened on run1260b; 5357 since item
    // 3616, widened on run1269; whole since item 3617, its closing state
    // compared and widened on run1270b.
    AiWord {
        line: "Late ages",
        map: "EastIndiesIncaClassical",
        named: "East Indies (Inca, Classical)",
        word: crate::diff::inca_classical_pair::INCA_CLASSICAL_PAIR_WORD,
        length: 6_073,
        endpoint: Some("inca_classical_pair_run1260_s_closing_state"),
        window: Some("inca_classical_closing_window"),
    },
    // The French at a held Classical age (`STARTING_TECHNOLOGY` 1,
    // `ENDING_TECHNOLOGY` 1), Great Sahara (item 3607): whole on its first
    // try, a game that ends itself on 6106; the closing state compared,
    // widened on run1262's whole long.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaFrenchClassical",
        named: "Great Sahara (French, Classical)",
        word: crate::diff::french_classical_pair::FRENCH_CLASSICAL_PAIR_WORD,
        length: 6_106,
        endpoint: Some("french_classical_pair_run1262_s_closing_state"),
        window: Some("french_classical_closing_window"),
    },
    // The Dutch at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), East Indies (item 3619): first try 7063 of a
    // game that ends itself on 7095, widened on run1273b; whole since item
    // 3621, its closing state compared and the window re-walked.
    AiWord {
        line: "Late ages",
        map: "EastIndiesDutchMedieval",
        named: "East Indies (Dutch, Medieval)",
        word: crate::diff::dutch_medieval_pair::DUTCH_MEDIEVAL_PAIR_WORD,
        length: 7_095,
        endpoint: Some("dutch_medieval_pair_run1273_s_closing_state"),
        window: Some("dutch_medieval_frame_7063_window"),
    },
    // The Romans at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), East Indies (item 3620): first try 1875 of a
    // game that ends itself on 5979, widened on run1275b; 3607 since item
    // 3622, widened on run1277; 5582 since item 3631, widened on run1293b;
    // 5971 since item 3633, widened on run1295; whole since item 3635, its
    // closing state compared and the window re-walked.
    AiWord {
        line: "Late ages",
        map: "EastIndiesRomanMedieval",
        named: "East Indies (Romans, Medieval)",
        word: crate::diff::roman_medieval_pair::ROMAN_MEDIEVAL_PAIR_WORD,
        length: 5_979,
        endpoint: Some("roman_medieval_pair_run1275_s_closing_state"),
        window: Some("roman_medieval_frame_5971_window"),
    },
    // The Mongols at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), East Indies (item 3623): first try 1973 of a
    // game that ends itself on 5399, widened on run1279b; 4499 since item
    // 3630, widened on run1292b; 4632 since item 3632, the same window;
    // 5047 since item 3634, widened on run1296b; whole since item 3636,
    // its closing state compared and widened on run1298.
    AiWord {
        line: "Late ages",
        map: "EastIndiesMongolGunpowder",
        named: "East Indies (Mongols, Gunpowder)",
        word: crate::diff::mongol_gunpowder_pair::MONGOL_GUNPOWDER_PAIR_WORD,
        length: 5_399,
        endpoint: Some("mongol_gunpowder_pair_run1279_s_closing_state"),
        window: Some("mongol_gunpowder_frame_5399_window"),
    },
    // The Bantu at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Sahara (item 3624): whole on its first
    // try, 4914 of a game that ends itself on 4914, its closing state
    // compared; widened on run1281b over the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaBantuMedieval",
        named: "Great Sahara (Bantu, Medieval)",
        word: crate::diff::bantu_medieval_pair::BANTU_MEDIEVAL_PAIR_WORD,
        length: 4_914,
        endpoint: Some("bantu_medieval_pair_run1281_s_closing_state"),
        window: Some("bantu_medieval_closing_window"),
    },
    // The Chinese at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), East Indies (item 3625): first try 4884 of a
    // game that ends itself on 5568; 5196 by item 3637, 5384 by item 3639,
    // widened on run1299; whole since item 3641, its closing state
    // compared and widened on run1302.
    AiWord {
        line: "Late ages",
        map: "EastIndiesChineseGunpowder",
        named: "East Indies (Chinese, Gunpowder)",
        word: crate::diff::chinese_gunpowder_pair::CHINESE_GUNPOWDER_PAIR_WORD,
        length: 5_568,
        endpoint: Some("chinese_gunpowder_pair_run1283_s_closing_state"),
        window: Some("chinese_gunpowder_frame_5568_window"),
    },
    // The Greeks at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), Great Sahara (item 3626): whole on its first
    // try, 4074 of a game that ends itself on 4074, its closing state
    // compared; widened on run1285b over the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaGreekGunpowder",
        named: "Great Sahara (Greeks, Gunpowder)",
        word: crate::diff::greek_gunpowder_pair::GREEK_GUNPOWDER_PAIR_WORD,
        length: 4_074,
        endpoint: Some("greek_gunpowder_pair_run1285_s_closing_state"),
        window: Some("greek_gunpowder_closing_window"),
    },
    // The Spanish at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), East Indies (item 3627): first try 2168 of a
    // game that ends itself on 6128, widened on run1287b; 3866 since item
    // 3640, widened on run1301b; 3876 since item 3642, the same window;
    // 4859 since item 3643, widened on run1304b. Whole since item 3646,
    // 6128 of 6128 (a sea-only attacker takes only a sea unit), the
    // closing state compared; widened on run1306 (the closing window).
    AiWord {
        line: "Late ages",
        map: "EastIndiesSpanishGunpowder",
        named: "East Indies (Spanish, Gunpowder)",
        word: crate::diff::spanish_gunpowder_pair::SPANISH_GUNPOWDER_PAIR_WORD,
        length: 6_128,
        endpoint: Some("spanish_gunpowder_pair_run1287_s_closing_state"),
        window: Some("spanish_gunpowder_frame_6128_window"),
    },
    // The Lakota at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), Great Sahara (item 3628): first try 4187 of a
    // game that ends itself on 4750, widened on run1289b; 4477 since item
    // 3645, widened on run1305c; whole since item 3654, its closing state
    // compared, widened on run1319 over the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaLakotaGunpowder",
        named: "Great Sahara (Lakota, Gunpowder)",
        word: crate::diff::lakota_gunpowder_pair::LAKOTA_GUNPOWDER_PAIR_WORD,
        length: 4_750,
        endpoint: Some("lakota_gunpowder_pair_run1289_s_closing_state"),
        window: Some("lakota_gunpowder_closing_window"),
    },
    // The Iroquois at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), East Indies (item 3629): first try 3962 of a
    // game that ends itself on 5128, widened on run1291b. Whole since item
    // 3655, 5128 of 5128 (the Bomb Ketch fires from its pivots), the
    // closing state compared; widened on run1320 (the closing window).
    AiWord {
        line: "Late ages",
        map: "EastIndiesIroquoisEnlightenment",
        named: "East Indies (Iroquois, Enlightenment)",
        word: crate::diff::iroquois_enlightenment_pair::IROQUOIS_ENLIGHTENMENT_PAIR_WORD,
        length: 5_128,
        endpoint: Some("iroquois_enlightenment_pair_run1291_s_closing_state"),
        window: Some("iroquois_enlightenment_frame_5128_window"),
    },
    // The Aztecs at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Sahara (item 3647): first try 2556 of a
    // game that ends itself on 4602, widened on run1308b; 2569 (item 3657).
    // Whole since item 3658, 4602 of 4602 (the Horse Archer's piece 842
    // through 138's pivot), the closing state compared; widened on run1322
    // (the closing window).
    AiWord {
        line: "Late ages",
        map: "GreatSaharaAztecMedieval",
        named: "Great Sahara (Aztecs, Medieval)",
        word: crate::diff::aztec_medieval_pair::AZTEC_MEDIEVAL_PAIR_WORD,
        length: 4_602,
        endpoint: Some("aztec_medieval_pair_run1308_s_closing_state"),
        window: Some("aztec_medieval_frame_4602_window"),
    },
    // The Inca at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), Great Sahara (item 3648): first try 3095 of a
    // game that ends itself on 4045, widened on run1310b; whole since item
    // 3659, its closing state compared and its closing window run1323c.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaIncaEnlightenment",
        named: "Great Sahara (Inca, Enlightenment)",
        word: crate::diff::inca_enlightenment_pair::INCA_ENLIGHTENMENT_PAIR_WORD,
        length: 4_045,
        endpoint: Some("inca_enlightenment_pair_run1310_s_closing_state"),
        window: Some("inca_enlightenment_frame_4045_window"),
    },
    // The Indians at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), East Indies (item 3649): first try 4157 of a
    // game that ends itself on 5000, widened on run1312b; whole at 5000
    // since item 3660, the closing state compared, widened on run1324b.
    AiWord {
        line: "Late ages",
        map: "EastIndiesIndianEnlightenment",
        named: "East Indies (Indians, Enlightenment)",
        word: crate::diff::indian_enlightenment_pair::INDIAN_ENLIGHTENMENT_PAIR_WORD,
        length: 5_000,
        endpoint: Some("indian_enlightenment_pair_run1312_s_closing_state"),
        window: Some("indian_enlightenment_frame_4911_window"),
    },
    // The Americans at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), East Indies (item 3650): first try 3215 of a
    // game that ends itself on 6669, widened on run1314b; whole since item
    // 3661, its closing state compared and its closing window run1325d.
    AiWord {
        line: "Late ages",
        map: "EastIndiesAmericanEnlightenment",
        named: "East Indies (Americans, Enlightenment)",
        word: crate::diff::american_enlightenment_pair::AMERICAN_ENLIGHTENMENT_PAIR_WORD,
        length: 6_669,
        endpoint: Some("american_enlightenment_pair_run1314_s_closing_state"),
        window: Some("american_enlightenment_frame_6669_window"),
    },
    // The British at a held Classical age (`STARTING_TECHNOLOGY` 1,
    // `ENDING_TECHNOLOGY` 1) at difficulty 4, East Indies (item 3651):
    // first try 4567 of a game that ends itself on 8980, widened on
    // run1316b; whole at 8980 since item 3662, the closing state compared,
    // widened on run1326b.
    AiWord {
        line: "Late ages",
        map: "EastIndiesBritishClassical",
        named: "East Indies (British, Classical)",
        word: crate::diff::british_classical_pair::BRITISH_CLASSICAL_PAIR_WORD,
        length: 8_980,
        endpoint: Some("british_classical_pair_run1316_s_closing_state"),
        window: Some("british_classical_frame_8980_window"),
    },
    // The Persians at a held Classical age (`STARTING_TECHNOLOGY` 1,
    // `ENDING_TECHNOLOGY` 1), Great Lakes (item 3652): first try 10937 of
    // a game that ends itself on 11633, widened on run1318b; whole since
    // item 3663, its closing state compared and its closing window run1327b.
    AiWord {
        line: "Late ages",
        map: "GreatLakesPersianClassical",
        named: "Great Lakes (Persians, Classical)",
        word: crate::diff::persian_classical_pair::PERSIAN_CLASSICAL_PAIR_WORD,
        length: 11_633,
        endpoint: Some("persian_classical_pair_run1318_s_closing_state"),
        window: Some("persian_classical_frame_11633_window"),
    },
    // The Japanese at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Lakes (item 3664): whole on its first
    // try, 5140 of 5140, the closing state compared.
    AiWord {
        line: "Late ages",
        map: "GreatLakesJapaneseMedieval",
        named: "Great Lakes (Japanese, Medieval)",
        word: crate::diff::japanese_medieval_pair::JAPANESE_MEDIEVAL_PAIR_WORD,
        length: 5_140,
        endpoint: Some("japanese_medieval_pair_run1329_s_closing_state"),
        window: Some("japanese_medieval_frame_5140_window"),
    },
    // The Koreans at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Lakes (item 3665): first try 3401 of a
    // game that ends itself on 4559, widened on run1331b; closed by item
    // 3679 (the spent arrow), its closing window run1353.
    AiWord {
        line: "Late ages",
        map: "GreatLakesKoreanMedieval",
        named: "Great Lakes (Koreans, Medieval)",
        word: crate::diff::korean_medieval_pair::KOREAN_MEDIEVAL_PAIR_WORD,
        length: 4_559,
        endpoint: Some("korean_medieval_pair_run1331_s_closing_state"),
        window: Some("korean_medieval_frame_4559_window"),
    },
    // The Germans at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Lakes (item 3667): first try 4323 of a
    // game that ends itself on 4772, widened on run1334b. Item 3682
    // closed it: whole, the closing state compared, the closing window
    // run1354.
    AiWord {
        line: "Late ages",
        map: "GreatLakesGermanIndustrial",
        named: "Great Lakes (Germans, Industrial)",
        word: crate::diff::german_industrial_pair::GERMAN_INDUSTRIAL_PAIR_WORD,
        length: 4_772,
        endpoint: Some("german_industrial_pair_run1334_s_closing_state"),
        window: Some("german_industrial_frame_4772_window"),
    },
    // The Romans at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), Great Lakes (item 3671): first try 2926 of a
    // game that ends itself on 4062, widened on run1342b; whole since item
    // 3688, 4062 of 4062, widened on run1357c through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesRomanGunpowder",
        named: "Great Lakes (Romans, Gunpowder)",
        word: crate::diff::roman_gunpowder_pair::ROMAN_GUNPOWDER_PAIR_WORD,
        length: 4_062,
        endpoint: Some("roman_gunpowder_pair_run1342_s_closing_state"),
        window: Some("roman_gunpowder_frame_4062_window"),
    },
    // The French at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), East Indies, at difficulty 4 (item 3672):
    // first try 4505 of a game that ends itself on 4940, widened on
    // run1344b; whole since item 3691, 4940 of 4940, widened on run1360
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesFrenchEnlightenment",
        named: "East Indies (French, Enlightenment)",
        word: crate::diff::french_enlightenment_pair::FRENCH_ENLIGHTENMENT_PAIR_WORD,
        length: 4_940,
        endpoint: Some("french_enlightenment_pair_run1344_s_closing_state"),
        window: Some("french_enlightenment_frame_4940_window"),
    },
    // The Mongols at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), Great Lakes (item 3673): first try 4854 of a
    // game that ends itself on 4949, widened on run1346c; whole since item
    // 3692, 4949 of 4949, the same window through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesMongolEnlightenment",
        named: "Great Lakes (Mongols, Enlightenment)",
        word: crate::diff::mongol_enlightenment_pair::MONGOL_ENLIGHTENMENT_PAIR_WORD,
        length: 4_949,
        endpoint: Some("mongol_enlightenment_pair_run1346_s_closing_state"),
        window: Some("mongol_enlightenment_frame_4854_window"),
    },
    // The British at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Sahara, at difficulty 4 (item 3668):
    // first try 2382 of a game that ends itself on 4767, widened on
    // run1336b; 2939 since item 3678, widened on run1352; whole since item
    // 3683, 4767 of 4767, widened on run1355c through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaBritishIndustrial",
        named: "Great Sahara (British, Industrial)",
        word: crate::diff::british_industrial_pair::BRITISH_INDUSTRIAL_PAIR_WORD,
        length: 4_767,
        endpoint: Some("british_industrial_pair_run1336_s_closing_state"),
        window: Some("british_industrial_frame_4767_window"),
    },
    // The Americans at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Sahara (item 3669): first try 3174 of
    // a game that ends itself on 5861, widened on run1338b; item 3686
    // moved it to 5678, widened on run1356; whole since item 3693, 5861
    // of 5861, run1356 widened through the closing block 5862.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaAmericanIndustrial",
        named: "Great Sahara (Americans, Industrial)",
        word: crate::diff::american_industrial_pair::AMERICAN_INDUSTRIAL_PAIR_WORD,
        length: 5_861,
        endpoint: Some("american_industrial_pair_run1338_s_closing_state"),
        window: Some("american_industrial_frame_5678_window"),
    },
    // The Russians at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), Great Lakes (item 3670): first try 3711 of a
    // game that ends itself on 5341, widened on run1340b; whole since item
    // 3688, 5341 of 5341, widened on run1357b through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesRussianGunpowder",
        named: "Great Lakes (Russians, Gunpowder)",
        word: crate::diff::russian_gunpowder_pair::RUSSIAN_GUNPOWDER_PAIR_WORD,
        length: 5_341,
        endpoint: Some("russian_gunpowder_pair_run1340_s_closing_state"),
        window: Some("russian_gunpowder_frame_5341_window"),
    },
    // The Greeks at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), Great Lakes (item 3674): whole on its first
    // try, 4705 of a game that ends itself on 4705, widened on run1348b
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesGreekEnlightenment",
        named: "Great Lakes (Greeks, Enlightenment)",
        word: crate::diff::greek_enlightenment_pair::GREEK_ENLIGHTENMENT_PAIR_WORD,
        length: 4_705,
        endpoint: Some("greek_enlightenment_pair_run1348_s_closing_state"),
        window: Some("greek_enlightenment_closing_window"),
    },
    // The Lakota at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), Great Lakes (item 3695): whole on its first
    // try, 4673 of a game that ends itself on 4673, widened on run1364b
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesLakotaEnlightenment",
        named: "Great Lakes (Lakota, Enlightenment)",
        word: crate::diff::lakota_enlightenment_pair::LAKOTA_ENLIGHTENMENT_PAIR_WORD,
        length: 4_673,
        endpoint: Some("lakota_enlightenment_pair_run1364_s_closing_state"),
        window: Some("lakota_enlightenment_closing_window"),
    },
    // The Chinese at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), Great Lakes (item 3675): its first try parts
    // at 3263 of a game that ends itself on 3836, widened on run1350b;
    // whole since item 3704, 3836 of 3836, widened on run1381b through the
    // closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesChineseEnlightenment",
        named: "Great Lakes (Chinese, Enlightenment)",
        word: crate::diff::chinese_enlightenment_pair::CHINESE_ENLIGHTENMENT_PAIR_WORD,
        length: 3_836,
        endpoint: Some("chinese_enlightenment_pair_run1350_s_closing_state"),
        window: Some("chinese_enlightenment_closing_window"),
    },
    // The Japanese at a held Enlightenment age (`STARTING_TECHNOLOGY` 4,
    // `ENDING_TECHNOLOGY` 4), East Indies at Hard (item 3696): whole on its
    // first try, 4701 of a game that ends itself on 4701, widened on
    // run1366b through the closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesJapaneseEnlightenment",
        named: "East Indies (Japanese, Enlightenment)",
        word: crate::diff::japanese_enlightenment_pair::JAPANESE_ENLIGHTENMENT_PAIR_WORD,
        length: 4_701,
        endpoint: Some("japanese_enlightenment_pair_run1366_s_closing_state"),
        window: Some("japanese_enlightenment_closing_window"),
    },
    // The Spanish at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Lakes at Toughest (item 3697): its first
    // try parts at 3229 of a game that ends itself on 4200, widened on
    // run1368b; whole since item 3705, 4200 of 4200, widened on run1382b
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesSpanishIndustrial",
        named: "Great Lakes (Spanish, Industrial)",
        word: crate::diff::spanish_industrial_pair::SPANISH_INDUSTRIAL_PAIR_WORD,
        length: 4_200,
        endpoint: Some("spanish_industrial_pair_run1368_s_closing_state"),
        window: Some("spanish_industrial_closing_window"),
    },
    // The Persians at a held Gunpowder age (`STARTING_TECHNOLOGY` 3,
    // `ENDING_TECHNOLOGY` 3), East Indies at Hard (item 3698): its first
    // try parts at 1180 of a game that ends itself on 5673, widened on
    // run1370b; item 3706 moved it to 3020, widened on run1383b; item 3708
    // moved it to 3130, inside the same window; item 3709 to 4842 and item
    // 3710 to 4948, widened on run1387 over 4795..5093; item 3713 closed
    // it, 5673 of 5673, widened on run1390 through the closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesPersianGunpowder",
        named: "East Indies (Persian, Gunpowder)",
        word: crate::diff::persian_gunpowder_pair::PERSIAN_GUNPOWDER_PAIR_WORD,
        length: 5_673,
        endpoint: Some("persian_gunpowder_pair_run1370_s_closing_state"),
        window: Some("persian_gunpowder_closing_window"),
    },
    // The Inca at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Lakes at Toughest (item 3699): whole on
    // its first try, 4471 of 4471, the game ending on who=1's capture of
    // the human's capital; widened on run1372b through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesIncaIndustrial",
        named: "Great Lakes (Inca, Industrial)",
        word: crate::diff::inca_industrial_pair::INCA_INDUSTRIAL_PAIR_WORD,
        length: 4_471,
        endpoint: Some("inca_industrial_pair_run1372_s_closing_state"),
        window: Some("inca_industrial_closing_window"),
    },
    // The Egyptians at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), East Indies at Hard (item 3700): its first
    // try parts at 4959 of a game that ends itself on 5689, widened on
    // run1374b; whole since item 3707, 5689 of 5689, widened on run1384
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesEgyptianIndustrial",
        named: "East Indies (Egyptian, Industrial)",
        word: crate::diff::egyptian_industrial_pair::EGYPTIAN_INDUSTRIAL_PAIR_WORD,
        length: 5_689,
        endpoint: Some("egyptian_industrial_pair_run1374_s_closing_state"),
        window: Some("egyptian_industrial_closing_window"),
    },
    // The British at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Lakes at Hard (item 3701): whole on its
    // first try, 5282 of 5282, the game ending on who=1's capture of the
    // human's last city; widened on run1376b through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesBritishMedieval",
        named: "Great Lakes (British, Medieval)",
        word: crate::diff::british_medieval_pair::BRITISH_MEDIEVAL_PAIR_WORD,
        length: 5_282,
        endpoint: Some("british_medieval_pair_run1376_s_closing_state"),
        window: Some("british_medieval_closing_window"),
    },
    // The Mongols at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), East Indies at Hard (item 3702): first try
    // 2595 of 5592, the Fishermen `1/85`'s first `think_fish` accepting one
    // cell more in ours; widened on run1378b over 2495..2846. Item 3709:
    // 2595 → 3989, theirs' round from the Crossbowmen `1/45` lands a frame
    // sooner; widened on run1386 over 3895..4240. Item 3712: 3989 → 4220,
    // the Crossbowmen's piece 1178 launch rows; theirs' `0/13` dies, on the
    // same window. Item 3714 closed it, 5592 of 5592, widened on run1391b
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesMongolMedieval",
        named: "East Indies (Mongol, Medieval)",
        word: crate::diff::mongol_medieval_pair::MONGOL_MEDIEVAL_PAIR_WORD,
        length: 5_592,
        endpoint: Some("mongol_medieval_pair_run1378_s_closing_state"),
        window: Some("mongol_medieval_closing_window"),
    },
    // The Greeks at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), East Indies at Hard (item 3703): first try
    // 5626 of 5942, the Heavy Fire Raft `1/70` spending one `do_move` draw
    // more in ours and keeping no order; widened on run1380b over
    // 5595..5877.
    // Item 3711 closed it, 5942 of 5942, widened on run1388 through the
    // closing block.
    AiWord {
        line: "Late ages",
        map: "EastIndiesGreekMedieval",
        named: "East Indies (Greek, Medieval)",
        word: crate::diff::greek_medieval_pair::GREEK_MEDIEVAL_PAIR_WORD,
        length: 5_942,
        endpoint: Some("greek_medieval_pair_run1380_s_closing_state"),
        window: Some("greek_medieval_closing_window"),
    },
    // The French at a held Medieval age (`STARTING_TECHNOLOGY` 2,
    // `ENDING_TECHNOLOGY` 2), Great Lakes at Hard (item 3717): first try
    // 3108 of 4664, the Trebuchet `1/98` ending a `CHAR_TURN_LEFT` with one
    // draw more in ours; widened on run1393b over 3077..3359. Item 3735
    // closed it, 4664 of 4664, widened on run1414 over 4408..4665.
    AiWord {
        line: "Late ages",
        map: "GreatLakesFrenchMedieval",
        named: "Great Lakes (French, Medieval)",
        word: crate::diff::french_medieval_pair::FRENCH_MEDIEVAL_PAIR_WORD,
        length: 4_664,
        endpoint: Some("french_medieval_pair_run1393_s_closing_state"),
        window: Some("french_medieval_closing_window"),
    },
    // The Spanish at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), East Indies at Hard (item 3718): first try
    // 3770 of 4081, the Citizen `0/13`'s `do_idle` draw in theirs alone;
    // widened on run1395b over 3677..4021. Item 3736: 4021, the citizen's
    // death in theirs alone; widened on run1415 over 4015..4082. Item
    // 3737: whole at 4081, the closing state compared (one unit off, the
    // Submarine `1/109`, 3718a).
    AiWord {
        line: "Late ages",
        map: "EastIndiesSpanishModern",
        named: "East Indies (Spanish, Modern)",
        word: crate::diff::spanish_modern_pair::SPANISH_MODERN_PAIR_WORD,
        length: 4_081,
        endpoint: Some("spanish_modern_pair_run1395_s_closing_state"),
        window: Some("spanish_modern_frame_4021_window"),
    },
    // The Germans at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Hard (item 3719): first try
    // 4077 of 5304, the Citizen `0/12`'s `do_idle` draw in theirs alone;
    // widened on run1397b over 3995..4328. Item 3738: 4299, the Special
    // Forces `0/0`'s cast in theirs alone; the same window. Item 3739:
    // 4586, `1/0`'s `think_scout` draws; widened on run1418 over
    // 4495..4836. Item 3742 closed it, 5304 of 5304, widened on run1422
    // through the closing block.
    AiWord {
        line: "Late ages",
        map: "GreatLakesGermanModern",
        named: "Great Lakes (German, Modern)",
        word: crate::diff::german_modern_pair::GERMAN_MODERN_PAIR_WORD,
        length: 5_304,
        endpoint: Some("german_modern_pair_run1397_s_closing_state"),
        window: Some("german_modern_closing_window"),
    },
    // The Egyptians at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), Great Lakes at difficulty 5 (item 3720):
    // first try 3244 of 3797, the T80DES `1/42`'s `Unit::fight` draw in
    // ours alone; widened on run1399b over 3195..3494. Item 3740: 3519,
    // a death in theirs alone; widened on run1421 over 3495..3770. Item
    // 3743: whole at 3797; the closing window run1421b over 3765..3798.
    AiWord {
        line: "Late ages",
        map: "GreatLakesEgyptianInformation",
        named: "Great Lakes (Egyptian, Information)",
        word: crate::diff::egyptian_information_pair::EGYPTIAN_INFORMATION_PAIR_WORD,
        length: 3_797,
        endpoint: Some("egyptian_information_pair_run1399_s_closing_state"),
        window: Some("egyptian_information_closing_window"),
    },
    // The Russians at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), East Indies at difficulty 4 (item 3721):
    // first try 6153 of 6706, the MLRS `1/99`'s `do_idle` draw in ours
    // alone; widened on run1401b over 6095..6403. Item 3744: whole at 6706,
    // the closing window run1423c over 6450..6707.
    AiWord {
        line: "Late ages",
        map: "EastIndiesRussianInformation",
        named: "East Indies (Russian, Information)",
        word: crate::diff::russian_information_pair::RUSSIAN_INFORMATION_PAIR_WORD,
        length: 6_706,
        endpoint: Some("russian_information_pair_run1401_s_closing_state"),
        window: Some("russian_information_closing_window"),
    },
    // The Japanese at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Hard (item 3722): first try
    // 3160 of 3866, a farm's `Farms::inc_time` chance draw in ours alone;
    // widened on run1403b over 3095..3411. Item 3745: whole at 3866; the
    // closing window run1424b over 3834..3867.
    AiWord {
        line: "Late ages",
        map: "GreatLakesJapaneseModern",
        named: "Great Lakes (Japanese, Modern)",
        word: crate::diff::japanese_modern_pair::JAPANESE_MODERN_PAIR_WORD,
        length: 3_866,
        endpoint: Some("japanese_modern_pair_run1403_s_closing_state"),
        window: Some("japanese_modern_closing_window"),
    },
    // The Bantu at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Toughest (item 3723): first
    // try 3410 of 4395, a `Unit::move_step` anim draw in ours alone, the
    // state parted on 3376's builder pick; widened on run1405b over
    // 3395..3661. Item 3746: 4304, widened on run1425 over 4295..4395.
    // Item 3748: whole at 4395, run1425's window reaching the last frame.
    AiWord {
        line: "Late ages",
        map: "GreatLakesBantuModern",
        named: "Great Lakes (Bantu, Modern)",
        word: crate::diff::bantu_modern_pair::BANTU_MODERN_PAIR_WORD,
        length: 4_395,
        endpoint: Some("bantu_modern_pair_run1405_s_closing_state"),
        window: Some("bantu_modern_frame_4304_window"),
    },
    // The Egyptians at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Hard (item 3724): first try
    // 3451 of 3878, theirs' `Unit::close` on the Special Forces `0/0` in
    // theirs alone; widened on run1407b over 3395..3702. Item 3747: whole
    // at 3878; the window run1426 over 3695..3878.
    AiWord {
        line: "Late ages",
        map: "GreatLakesEgyptianModern",
        named: "Great Lakes (Egyptian, Modern)",
        word: crate::diff::egyptian_modern_pair::EGYPTIAN_MODERN_PAIR_WORD,
        length: 3_878,
        endpoint: Some("egyptian_modern_pair_run1407_s_closing_state"),
        window: Some("egyptian_modern_frame_3748_window"),
    },
    // The Americans at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), Great Lakes at 5 (item 3725): first try 2385
    // of 4320, theirs' sixth slot expiry where ours has five; widened on
    // run1409b over 2295..2635. Item 3755's American aircraft arm moved it
    // to 3653, widened on run1434b over 3495..3903; item 3756's piece 170
    // pivot rows to 3898, inside the same window; item 3758's piece 204
    // pivot rows to 4291, widened on run1437b over 4285..4321. Item 3760:
    // whole at 4320; the gap run1439 over 3897..4292.
    AiWord {
        line: "Late ages",
        map: "GreatLakesAmericanInformation",
        named: "Great Lakes (American, Information)",
        word: crate::diff::american_information_pair::AMERICAN_INFORMATION_PAIR_WORD,
        length: 4_320,
        endpoint: Some("american_information_pair_run1409_s_closing_state"),
        window: Some("american_information_frame_4291_window"),
    },
    // The Maya at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), Great Lakes at difficulty 5 (item 3726):
    // whole on its first try, 3330 of 3330; the closing window run1411b
    // over 3075..3331, the rounds compared.
    AiWord {
        line: "Late ages",
        map: "GreatLakesMayaInformation",
        named: "Great Lakes (Maya, Information)",
        word: crate::diff::maya_information_pair::MAYA_INFORMATION_PAIR_WORD,
        length: 3_330,
        endpoint: Some("maya_information_pair_run1411_s_closing_state"),
        window: Some("maya_information_closing_window"),
    },
    // The Aztecs at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Toughest (item 3750): first
    // try 3313 of 3389, a Jaguar Infantry round exploding in theirs a
    // frame early — pieces 60 and 196 have no launch bays; widened on
    // run1429b over 3295..3390. Item 3766: whole at 3389, the closing
    // state scored, on piece 60's bays and piece 196's pivot rows.
    AiWord {
        line: "Late ages",
        map: "GreatLakesAztecModern",
        named: "Great Lakes (Aztecs, Modern)",
        word: crate::diff::aztec_modern_pair::AZTEC_MODERN_PAIR_WORD,
        length: 3_389,
        endpoint: Some("aztec_modern_pair_run1429_s_closing_state"),
        window: Some("aztec_modern_frame_3313_window"),
    },
    // The Chinese at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), East Indies at Hard (item 3751): whole on its
    // first try, 4130 of 4130; the closing window run1431b over
    // 3875..4131, the rounds compared.
    AiWord {
        line: "Late ages",
        map: "EastIndiesChineseModern",
        named: "East Indies (Chinese, Modern)",
        word: crate::diff::chinese_modern_pair::CHINESE_MODERN_PAIR_WORD,
        length: 4_130,
        endpoint: Some("chinese_modern_pair_run1431_s_closing_state"),
        window: Some("chinese_modern_closing_window"),
    },
    // The British at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), Great Lakes at Toughest (item 3752): whole on
    // its first try, 3793 of 3793; the closing window run1433b over
    // 3538..3794, the rounds compared.
    AiWord {
        line: "Late ages",
        map: "GreatLakesBritishModern",
        named: "Great Lakes (British, Modern)",
        word: crate::diff::british_modern_pair::BRITISH_MODERN_PAIR_WORD,
        length: 3_793,
        endpoint: Some("british_modern_pair_run1433_s_closing_state"),
        window: Some("british_modern_closing_window"),
    },
    // The Romans at a held Modern age (`STARTING_TECHNOLOGY` 6,
    // `ENDING_TECHNOLOGY` 6), East Indies at Hard (item 3771): whole on its
    // first try, 5234 of 5234; the closing window run1444b over
    // 4979..5235, the rounds compared.
    AiWord {
        line: "Late ages",
        map: "EastIndiesRomanModern",
        named: "East Indies (Roman, Modern)",
        word: crate::diff::roman_modern_pair::ROMAN_MODERN_PAIR_WORD,
        length: 5_234,
        endpoint: Some("roman_modern_pair_run1444_s_closing_state"),
        window: Some("roman_modern_closing_window"),
    },
    // The Turks at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), East Indies at Hard (item 3772): first try
    // 2551 of 5036; the word's window run1446b over 2495..2801, the rounds
    // compared. Moved to 3952 (item 3780), its window run1452 over
    // 3895..4202. Whole (item 3782), its window run1454 over 4781..5037.
    AiWord {
        line: "Late ages",
        map: "EastIndiesTurkishInformation",
        named: "East Indies (Turkish, Information)",
        word: crate::diff::turkish_information_pair::TURKISH_INFORMATION_PAIR_WORD,
        length: 5_036,
        endpoint: Some("turkish_information_pair_run1446_s_closing_state"),
        window: Some("turkish_information_closing_window"),
    },
    // The French at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), Great Sahara at Moderate (item 3773): whole on
    // the first try at 3191; the closing window run1448b over 2935..3192,
    // the rounds compared.
    AiWord {
        line: "Late ages",
        map: "GreatSaharaFrenchInformation",
        named: "Great Sahara (French, Information)",
        word: crate::diff::french_information_pair::FRENCH_INFORMATION_PAIR_WORD,
        length: 3_191,
        endpoint: Some("french_information_pair_run1448_s_closing_state"),
        window: Some("french_information_closing_window"),
    },
    // The Spanish at a held Information age (`STARTING_TECHNOLOGY` 7,
    // `ENDING_TECHNOLOGY` 7), Great Lakes at Moderate (item 3866): whole on
    // the first try at 3500, the Spanish seat's two 78s standing from the
    // start; the closing window run1489b over 3244..3501, the rounds
    // compared.
    AiWord {
        line: "Late ages",
        map: "GreatLakesSpanishInformation",
        named: "Great Lakes (Spanish, Information)",
        word: crate::diff::spanish_information_pair::SPANISH_INFORMATION_PAIR_WORD,
        length: 3_500,
        endpoint: Some("spanish_information_pair_run1489_s_closing_state"),
        window: Some("spanish_information_closing_window"),
    },
    // The Germans at a held Industrial age (`STARTING_TECHNOLOGY` 5,
    // `ENDING_TECHNOLOGY` 5), Great Lakes at Moderate (item 3867): whole on
    // the first try at 4784, the German seat's first Machine Gun
    // [MACHINEGUNGERMAN] (124) standing on block 4601; the closing window
    // run1491b over 4528..4785, the rounds compared.
    AiWord {
        line: "Late ages",
        map: "GreatLakesGermanIndustrialModerate",
        named: "Great Lakes (Germans, Industrial, Moderate)",
        word: crate::diff::german_industrial_moderate_pair::GERMAN_INDUSTRIAL_MODERATE_PAIR_WORD,
        length: 4_784,
        endpoint: Some("german_industrial_moderate_pair_run1491_s_closing_state"),
        window: Some("german_industrial_moderate_closing_window"),
    },
    // **The first melee** (item 3733, `docs/GOLDEN.md` §149, §155): Great
    // Sahara with three seats at a held Gunpowder age, the two computers
    // granted 100,000 a good and twelve of the age's types a side from
    // 610 (`tools/gamelog/golden/melee-gunpowder.cmd`). First try 182 of
    // 2600, before the script's first line; run1413's word window over
    // 101..432, the rounds compared. Moved to 684 (3757) and to 759 (3759,
    // the Apedemak Archers' launch bays), its window 701..1009. Whole
    // (item 3788, the Inca refund and the hero's plunder, §149.12): the
    // closing state run1413's block 2601, the window 2101..2601.
    AiWord {
        line: "Melee",
        map: "GreatSaharaGunpowderMelee",
        named: "Great Sahara (the melee, Gunpowder)",
        word: crate::diff::gunpowder_melee::GUNPOWDER_MELEE_WORD,
        length: 2_600,
        endpoint: Some("gunpowder_melee_run1413_s_closing_state"),
        window: Some("gunpowder_melee_closing_window"),
    },
    // **The second melee** (item 3774, `docs/GOLDEN.md` §150, §155): Great
    // Sahara with three seats at a held Classical age, the Greeks and the
    // Egyptians granted 100,000 a good and twelve of the age's types a
    // side from 610 (`tools/gamelog/golden/melee-classical.cmd`). First try
    // 718 of 2600; run1450's word window over 601..968, the rounds compared.
    // Moved to 784 (3785, the Royal Balamob Slingers' bays, piece 39), the
    // same window. Whole (item 3793, a unit offer weighs the matchup
    // table, §150.5): the closing state run1450's block 2601, the window
    // 1301..2601.
    AiWord {
        line: "Melee",
        map: "GreatSaharaClassicalMelee",
        named: "Great Sahara (the melee, Classical)",
        word: crate::diff::classical_melee::CLASSICAL_MELEE_WORD,
        length: 2_600,
        endpoint: Some("classical_melee_run1450_s_closing_state"),
        window: Some("classical_melee_closing_window"),
    },
    // **The third melee** (item 3797, `docs/GOLDEN.md` §152, §155): Great
    // Sahara with three seats at a held Information age, the French and
    // the Russians granted 100,000 a good and thirteen of the age's types
    // a side from 610, the air, anti-air and missile lines among them
    // (`tools/gamelog/golden/melee-information.cmd`). First try 623
    // of 2600, 628 since item 3800; run1468's word window over 601..878,
    // the rounds compared. Whole (item 3836, a bomb released under its
    // landing never comes down, §152.14): the closing state run1468's
    // block 2601, the window 2501..2601.
    AiWord {
        line: "Melee",
        map: "GreatSaharaInformationMelee",
        named: "Great Sahara (the melee, Information)",
        word: crate::diff::information_melee::INFORMATION_MELEE_WORD,
        length: 2_600,
        endpoint: Some("information_melee_run1468_s_closing_state"),
        window: Some("information_melee_closing_window"),
    },
    // **The fourth melee** (item 3847, `docs/GOLDEN.md` §153, §155): East
    // Indies with three seats at a held Information age — the map the
    // lever moved — the French and the Russians granted 100,000 a good
    // and seven ships a side from 610 across the strait between their
    // islands, `Fluyt` and the Aircraft Carrier among them
    // (`tools/gamelog/golden/melee-sea.cmd`). First try 677 of 2600;
    // run1483's word window over 601..927, the rounds compared; the
    // closing state run1483's block 2601.
    AiWord {
        line: "Melee",
        map: "EastIndiesInformationMelee",
        named: "East Indies (the melee, Information)",
        word: crate::diff::sea_melee::SEA_MELEE_WORD,
        length: 2_600,
        endpoint: Some("sea_melee_run1483_s_closing_state"),
        window: Some("sea_melee_closing_window"),
    },
    // **The fifth melee** (item 3868, `docs/GOLDEN.md` §156, §155 as the
    // sixty-sixth pass amended it): the fourth's lobby, no lever moved,
    // with an Airbase `add`ed for each computer inside its capital's city
    // on 603 and 605 (`tools/gamelog/golden/melee-airbase.cmd`). First try
    // 1817 of 2600; run1492's word window over 1801..2067, the rounds
    // compared; the closing state run1492's block 2601.
    AiWord {
        line: "Melee",
        map: "EastIndiesAirbaseMelee",
        named: "East Indies (the melee, an Airbase a computer)",
        word: crate::diff::airbase_melee::AIRBASE_MELEE_WORD,
        length: 2_600,
        endpoint: Some("airbase_melee_run1492_s_closing_state"),
        window: Some("airbase_melee_closing_window"),
    },
    // **The sixth melee** (item 3971, `docs/GOLDEN.md` §177): the third's
    // lobby, no lever moved, with two massed armies `add`ed a tile apart
    // from 610 (`tools/gamelog/golden/melee-corpses.cmd`), so the death
    // pool of 100 fills on both sides from 1001. First try 744 of 2600;
    // run1542's word window over 701..995, the rounds compared; the
    // closing state run1542's block 2601.
    AiWord {
        line: "Melee",
        map: "GreatSaharaCorpseMelee",
        named: "Great Sahara (the melee, two massed armies)",
        word: crate::diff::corpse_melee::CORPSE_MELEE_WORD,
        length: 2_600,
        endpoint: Some("corpse_melee_run1542_s_closing_state"),
        window: Some("corpse_melee_closing_window"),
    },
    // **The coverage pair** (DECISIONS 61 §6, 62 §3; item 1511): one game,
    // East Indies with the Persians at All Technologies, which ends when
    // the idle human is defeated at 4730.
    AiWord {
        line: "Coverage pair",
        map: "EastIndiesPersianAllTech",
        named: "East Indies (All Technologies)",
        word: crate::diff::coverage_pair::COVERAGE_PAIR_WORD,
        length: 4_730,
        endpoint: Some("run652_coverage_pair_closing_state"),
        window: None,
    },
    AiWord {
        line: "Third pair",
        map: "EastIndiesFrench",
        named: "East Indies (French)",
        word: THIRD_PAIR_WORD_EAST_INDIES,
        length: 17_379,
        endpoint: Some("run600_french_east_indies_closing_state"),
        window: None,
    },
    AiWord {
        line: "Third pair",
        map: "GreatLakesFrench",
        named: "Great Lakes (French)",
        word: THIRD_PAIR_WORD_GREAT_LAKES,
        length: 5_638,
        endpoint: Some("run598_french_great_lakes_closing_state"),
        window: None,
    },
    AiWord {
        line: "Second pair",
        map: "EastIndies",
        named: "East Indies",
        word: SECOND_WORD_EAST_INDIES,
        length: 18_140,
        endpoint: Some("run346_is_east_indies_at_toughest_and_its_word_holds"),
        window: None,
    },
    AiWord {
        line: "Second pair",
        map: "GreatLakes",
        named: "Great Lakes",
        word: SECOND_WORD_GREAT_LAKES,
        length: 5_930,
        endpoint: Some("run347_is_great_lakes_at_toughest_and_its_word_holds"),
        window: None,
    },
    AiWord {
        line: "Third map",
        map: "GreatSahara",
        named: "Great Sahara",
        word: LONG_WORD_GREAT_SAHARA,
        length: 24_000,
        endpoint: Some("great_sahara_endpoint_is_pinned"),
        window: None,
    },
    // **The closed map in the newest pair's lobby** (DECISIONS 56 §1, item
    // 1221): run470 ends when the idle human is defeated, its trace's last
    // frame 15432 and its closing dump block 15433.
    AiWord {
        line: "Third map",
        map: "GreatSaharaToughest",
        named: "Great Sahara at Toughest",
        word: THIRD_WORD_GREAT_SAHARA_TOUGHEST,
        length: 15_432,
        endpoint: Some("run470_great_sahara_at_toughest_closing_state"),
        window: None,
    },
    // **The third map in the coverage pair's lobby** (DECISIONS 56 §1,
    // item 1538): Great Sahara with the Persians at All Technologies, which
    // ends when the idle human is defeated at 4340.
    AiWord {
        line: "Third map",
        map: "GreatSaharaPersianAllTech",
        named: "Great Sahara (All Technologies)",
        word: crate::diff::sahara_coverage::SAHARA_COVERAGE_WORD,
        length: 4_340,
        // Item 2055: closed at the game's last frame.
        endpoint: Some("run676_sahara_coverage_closing_state"),
        window: None,
    },
    // **The third map in the successor pair's lobby** (DECISIONS 56 §1,
    // item 2107): Great Sahara with the Mongols at Difficulty 3 and All
    // Technologies, which ends at 3268.
    AiWord {
        line: "Third map",
        map: "GreatSaharaMongolAllTech",
        named: "Great Sahara (Mongols)",
        word: crate::diff::sahara_mongol::SAHARA_MONGOL_WORD,
        length: 3_268,
        // Item 2107: closed at the game's last frame.
        endpoint: Some("run831_sahara_mongol_closing_state"),
        window: None,
    },
];

/// **The `Long captures:` line's rows** (the pass of 2026-11-14, R1 of
/// `docs/audit/2026-11-14-docs-compaction.md`): the two long tests' words,
/// [`LONG_WORD_EAST_INDIES`] and [`LONG_WORD_GREAT_LAKES`], each of its
/// trace's length — run54's and run53's traces are 0..23999, and the word
/// is the trace's last frame. Not in [`AI_WORDS`]: those rows owe an
/// endpoint or a window, and these are scored by the floors and the long
/// tests. The handoff's guards (`floors::ai_line_rows`) and the correction
/// audit read the line against these as they read the others against
/// [`AI_WORDS`], so the line may take the closed form too.
pub(crate) const LONG_CAPTURES: &[AiWord] = &[
    AiWord {
        line: "Long captures",
        map: "EastIndies",
        named: "East Indies",
        word: LONG_WORD_EAST_INDIES,
        length: 24_000,
        endpoint: None,
        window: None,
    },
    AiWord {
        line: "Long captures",
        map: "GreatLakes",
        named: "Great Lakes",
        word: LONG_WORD_GREAT_LAKES,
        length: 24_000,
        endpoint: None,
        window: None,
    },
];
