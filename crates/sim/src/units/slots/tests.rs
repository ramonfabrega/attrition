use super::*;

/// `init_special`'s first free below the mark, else the mark; the
/// close walks the mark down past the free top (`docs/SCOUT.md` §16).
#[test]
fn a_slot_list_reuses_the_first_free_and_walks_its_mark_down() {
    let mut l = SlotList::default();
    assert_eq!((l.take(), l.take(), l.take()), (0, 1, 2));
    l.give_back(1);
    assert_eq!(l.mark, 3, "a hole below the top leaves the mark");
    assert_eq!(l.take(), 1, "the hole is taken first");
    l.give_back(2);
    l.give_back(1);
    assert_eq!(l.mark, 1, "the mark walks down past both");
    assert_eq!(l.take(), 1);
    assert_eq!(l.in_use.len(), 3, "the array never shrinks");
}

/// `add_hold_doober` takes the first fade-0 slot; a removed slot is
/// free on the 26th `inc_time`, and the free tail is trimmed
/// (`docs/ORDERS.md` §6.12).
#[test]
fn a_removed_hold_doober_frees_its_slot_on_the_26th_step() {
    let mut d = HoldDoobers::default();
    assert_eq!((d.add(), d.add(), d.add()), (0, 1, 2));
    d.remove(1);
    for _ in 0..25 {
        d.inc_time();
    }
    assert_eq!(d.fade[1], -5, "still fading after 25 steps");
    assert_eq!(d.add(), 3, "a fading slot is not free");
    d.inc_time();
    assert_eq!(d.fade[1], 0);
    assert_eq!(d.add(), 1, "free on the 26th");
    assert_eq!(d.fade[0], 255, "a held fade climbs to 255 and stays");
    d.remove(3);
    d.remove(2);
    for _ in 0..26 {
        d.inc_time();
    }
    assert_eq!(d.fade.len(), 2, "the free tail is trimmed");
    d.remove(9);
    assert_eq!(d.fade.len(), 2, "an index past the table writes nothing");
}

/// Differential check of `ObjectSlots` against direct linear scans after
/// same-length in-place `owner`/`index` mutations between ticks without
/// calling `Sim::setup()` (`pass-1215` F2).
#[test]
fn object_slots_catches_same_length_owner_and_index_mutation_across_ticks() {
    use crate::cities::build::BuildType;
    use crate::combat::Obj;
    use crate::{Pos, Tuning, Unit, UnitType, World};

    let build_sim = || {
        let mut s = Sim::new(Tuning::RON, World::new(16, 16), 2);
        let uty = s.add_unit_type(UnitType {
            hits: 100,
            ..UnitType::default()
        });
        let bty = s.add_build_type(BuildType {
            hits: 500,
            ..BuildType::default()
        });
        let mut u0 = Unit::new(0, 0, Pos::new(4000, 4000), 100);
        u0.ty = Some(uty);
        u0.on_map = true;
        let mut u1 = Unit::new(1, 1, Pos::new(5000, 5000), 100);
        u1.ty = Some(uty);
        u1.on_map = true;
        let h0 = s.add_unit(u0);
        let h1 = s.add_unit(u1);
        let hb = s.add_building(0, Pos::new(6000, 6000), 0);
        s.buildings[hb].ty = Some(bty);
        s.buildings[hb].index = 2;
        s.buildings[hb].active = true;
        // First tick populates the tick caches.
        s.tick();
        (s, h0, h1, hb)
    };

    let (mut direct, h0, h1, hb) = build_sim();
    let (mut via_setup, _, _, _) = build_sim();

    // Mutate owners and indices in place at unchanged vector lengths.
    for s in [&mut direct, &mut via_setup] {
        s.units[h0].owner = 1;
        s.units[h0].index = 5;
        s.units[h1].owner = 0;
        s.units[h1].index = 0;
        s.buildings[hb].owner = 1;
        s.buildings[hb].index = 7;
    }
    let _ = via_setup.setup();

    let assert_matches_uncached = |s: &Sim, label: &str| {
        for who in 0..3u8 {
            for o in 0..9i16 {
                let want_unit_by_o = s
                    .units
                    .iter()
                    .position(|u| u.owner == who && u.index == o && u.alive());
                let want_unit_holding =
                    s.units.iter().rposition(|u| u.owner == who && u.index == o);
                let want_building_holding = s
                    .buildings
                    .iter()
                    .rposition(|b| b.owner == who && b.index == o);
                let want_obj = want_unit_holding
                    .map(Obj::Unit)
                    .or_else(|| want_building_holding.map(Obj::Building));
                assert_eq!(
                    s.unit_by_o(who, o),
                    want_unit_by_o,
                    "{label}: unit_by_o({who}, {o})"
                );
                assert_eq!(
                    s.unit_holding(i32::from(who), i32::from(o)),
                    want_unit_holding,
                    "{label}: unit_holding({who}, {o})"
                );
                assert_eq!(
                    s.building_holding(who, o),
                    want_building_holding,
                    "{label}: building_holding({who}, {o})"
                );
                assert_eq!(
                    s.object_holding(who, o),
                    want_obj,
                    "{label}: object_holding({who}, {o})"
                );
            }
        }
    };

    // Out-of-tick reads must match uncached scans.
    assert_matches_uncached(&direct, "out-of-tick direct");
    // Enter the next tick (without `Sim::setup()`): `sync_object_slots` must
    // catch the same-length mutation and serve exact results while `in_tick` is active.
    direct.sync_object_slots();
    via_setup.sync_object_slots();
    assert!(direct.roster.object_slots.in_tick && direct.roster.object_slots.ready);
    assert_matches_uncached(&direct, "in-tick direct");
    assert_matches_uncached(&via_setup, "in-tick via_setup");
    // Complete the tick on both and confirm identical state.
    direct.tick();
    via_setup.tick();
    assert!(!direct.roster.object_slots.in_tick);
    assert_matches_uncached(&direct, "post-tick direct");
}

/// Differential check of `PieceCache` against uncached `BTreeMap` reads after
/// same-length `Art::piece_lengths` and `Art::gaia_lengths` mutations without
/// calling `Sim::setup()` (`pass-1215` F2).
#[test]
fn piece_cache_catches_same_length_art_mutation_in_and_out_of_tick() {
    use crate::units::anim::{DEFAULT, IDLE1, JOG, MISSING, WALK};
    use crate::{Pos, Tuning, Unit, UnitType, World};
    use std::collections::BTreeMap;

    let mut sim = Sim::new(Tuning::RON, World::new(16, 16), 2);
    let uty = sim.add_unit_type(UnitType {
        hits: 100,
        ..UnitType::default()
    });
    let mut u = Unit::new(0, 0, Pos::new(4000, 4000), 100);
    u.ty = Some(uty);
    u.type_index = 10;
    let hu = sim.add_unit(u);
    let mut g = Unit::new(9, 0, Pos::new(5000, 5000), 100);
    g.ty = Some(uty);
    g.type_index = 0x195;
    let hg = sim.add_unit(g);

    sim.roster
        .art
        .insert_piece_lengths(77, [(DEFAULT, 40u32), (WALK, 30)].into_iter().collect());
    sim.roster.art.insert_gaia_length((0x192, 0, WALK), 31);
    sim.tick();
    assert!(sim.roster.piece_cache.is_synced(&sim.roster.art));
    assert_eq!(sim.slot_length(hu, 77, DEFAULT), Some(40));
    assert_eq!(sim.slot_length(hu, 77, WALK), Some(30));
    assert_eq!(sim.slot_length(hg, 999, WALK), None);

    // Phase 1: mutate ONLY `piece_lengths` at the exact same outer (1) and inner (2)
    // lengths without `setup()` (leaving `gaia_lengths` untouched), so `piece_hash`
    // is tested independently of `gaia_hash`.
    sim.roster
        .art
        .insert_piece_lengths(77, [(DEFAULT, 99u32), (IDLE1, 55)].into_iter().collect());

    let uncached_slot_length = |s: &Sim, unit: usize, gpiece: i32, anim: i8| -> Option<u32> {
        let ty = s.units[unit].type_index;
        let v = s.gaia_variant(unit);
        if s.roster.art.knows_gaia(ty, v) {
            return Some(
                s.roster
                    .art
                    .gaia_lengths()
                    .get(&(ty, v, anim))
                    .copied()
                    .unwrap_or(MISSING),
            );
        }
        if let Some(slots) = s.roster.art.piece_lengths().get(&gpiece) {
            return Some(slots.get(&anim).copied().unwrap_or(MISSING));
        }
        s.roster.art.length(gpiece, anim)
    };
    let uncached_packet_has = |s: &Sim, unit: usize, gpiece: i32, anim: i8| -> bool {
        let ty = s.units[unit].type_index;
        let v = s.gaia_variant(unit);
        if s.roster.art.knows_gaia(ty, v) {
            return s.roster.art.gaia_lengths().contains_key(&(ty, v, anim));
        }
        match s.roster.art.piece_lengths().get(&gpiece) {
            Some(slots) => slots.contains_key(&anim),
            None => s.roster.art.length(gpiece, anim).is_some(),
        }
    };

    let check_all = |s: &Sim, phase: &str| {
        for anim in [DEFAULT, WALK, IDLE1, JOG] {
            for gp in [77, 999] {
                assert_eq!(
                    s.slot_length(hu, gp, anim),
                    uncached_slot_length(s, hu, gp, anim),
                    "{phase}: player slot_length({gp}, {anim})"
                );
                assert_eq!(
                    s.packet_has(hu, gp, anim),
                    uncached_packet_has(s, hu, gp, anim),
                    "{phase}: player packet_has({gp}, {anim})"
                );
            }
            assert_eq!(
                s.slot_length(hg, 999, anim),
                uncached_slot_length(s, hg, 999, anim),
                "{phase}: gaia slot_length({anim})"
            );
            assert_eq!(
                s.packet_has(hg, 999, anim),
                uncached_packet_has(s, hg, 999, anim),
                "{phase}: gaia packet_has({anim})"
            );
        }
    };

    // Out of tick (before next `tick()`): stale cache must not be consulted.
    assert!(!sim.roster.piece_cache.is_synced(&sim.roster.art));
    check_all(&sim, "out-of-tick after same-length piece_lengths mutation");

    // Next tick rebuilds `PieceCache` despite unchanged outer/inner lengths.
    sim.tick();
    assert!(sim.roster.piece_cache.is_synced(&sim.roster.art));
    assert_eq!(sim.slot_length(hu, 77, DEFAULT), Some(99));
    assert_eq!(sim.slot_length(hu, 77, WALK), Some(MISSING));
    assert_eq!(sim.slot_length(hu, 77, IDLE1), Some(55));
    check_all(&sim, "post-tick after piece_lengths mutation");

    // Phase 2: mutate ONLY `gaia_lengths` at the same length (1), moving from type
    // 0x192 to 0x195 (outside old `gaia_min_ty..=gaia_max_ty`), so `gaia_hash` is
    // tested independently of `piece_hash`.
    sim.roster.art.set_gaia_lengths(
        [((0x195, 0, WALK), 23u32)]
            .into_iter()
            .collect::<BTreeMap<_, _>>(),
    );
    assert!(!sim.roster.piece_cache.is_synced(&sim.roster.art));
    check_all(&sim, "out-of-tick after same-length gaia_lengths mutation");

    sim.tick();
    assert!(sim.roster.piece_cache.is_synced(&sim.roster.art));
    assert_eq!(sim.slot_length(hg, 999, WALK), Some(23));
    check_all(&sim, "post-tick after gaia_lengths mutation");
}

/// Differential check of `hero_index` and `wonder_index` after same-length
/// in-place mutations without calling `Sim::setup()`.
#[test]
fn hero_and_wonder_indices_catch_same_length_mutations() {
    use crate::cities::build::BuildType;
    use crate::tech::{TechTree, TypeId};
    use crate::{Pos, Tuning, Unit, UnitType, World};

    let mut sim = Sim::new(Tuning::RON, World::new(16, 16), 2);
    let mut tree = TechTree::default();
    let wonder_tid: TypeId = 7;
    tree.roles.wonder_line = vec![usize::MAX; crate::tech::wonder::RED_FORT + 1];
    tree.roles.wonder_line[crate::tech::wonder::RED_FORT] = wonder_tid;
    sim.set_tech_tree(tree);

    let plain_u = sim.add_unit_type(UnitType {
        hits: 100,
        ..UnitType::default()
    });
    let plain_b = sim.add_build_type(BuildType {
        hits: 500,
        ..BuildType::default()
    });
    let wonder_b = sim.add_build_type(BuildType {
        hits: 500,
        tree: Some(wonder_tid),
        ..BuildType::default()
    });

    let mut u = Unit::new(0, 0, Pos::new(4000, 4000), 100);
    u.ty = Some(plain_u);
    let hu = sim.add_unit(u);
    let hb = sim.add_building(0, Pos::new(6000, 6000), 0);
    sim.buildings[hb].ty = Some(plain_b);
    sim.buildings[hb].index = 1;
    sim.buildings[hb].active = true;

    sim.tick();
    assert_eq!(sim.wonders_held(0), 0);
    assert_eq!(
        sim.find_hero_unit_of(0, |i| sim.units[i].type_index
            == crate::ai::ai_sites::FOUCHE),
        None
    );

    // Mutate in place at unchanged vector lengths without calling `setup()`.
    sim.units[hu].type_index = crate::ai::ai_sites::FOUCHE;
    sim.buildings[hb].ty = Some(wonder_b);

    // Out of tick: falls back to uncached scan.
    assert_eq!(sim.wonders_held(0), 1 << crate::tech::wonder::RED_FORT);
    assert_eq!(
        sim.find_hero_unit_of(0, |i| sim.units[i].type_index
            == crate::ai::ai_sites::FOUCHE),
        Some(hu)
    );

    // Next tick entry rebuilds both indices cleanly.
    sim.sync_hero_index();
    sim.sync_wonder_index();
    assert!(sim.roster.hero_index.fouche_present);
    assert_eq!(sim.wonders_held(0), 1 << crate::tech::wonder::RED_FORT);
}

/// **The tick's type table answers as the walk of the unit types does**
/// ([`TypeRows`], [`Sim::unit_rec_of_index`]): the first record of a
/// `TypeIndex` two records share (a nation's twin), none for an index no
/// record carries, and the walk again once a type is added behind the
/// table's back; and an index past the table's cap is the walk's, the
/// table no longer for it. Seen red with the table keeping the last record
/// of an index, with its rows one off, and with the cap five wider.
#[test]
fn the_type_table_is_the_first_record_of_each_type_index() {
    use crate::{Tuning, UnitType, World};

    let mut sim = Sim::new(Tuning::RON, World::new(16, 16), 2);
    let typed = |ti: i32| UnitType {
        hits: 100,
        type_index: ti,
        ..UnitType::default()
    };
    let first = sim.add_unit_type(typed(0x165));
    let other = sim.add_unit_type(typed(0x40));
    let twin = sim.add_unit_type(typed(0x165));
    assert_ne!(first, twin);

    // Out of a tick: the walk.
    assert!(!sim.roster.type_rows.ready);
    assert_eq!(sim.unit_rec_of_index(0x165), Some(first));

    // In one: the table, held to the walk by `unit_rec_of_index` itself.
    sim.sync_type_rows();
    assert!(sim.roster.type_rows.ready);
    assert_eq!(sim.unit_rec_of_index(0x165), Some(first));
    assert_eq!(sim.unit_rec_of_index(0x40), Some(other));
    assert_eq!(sim.unit_rec_of_index(0x41), None);
    assert_eq!(sim.unit_rec_of_index(-1), None);
    assert_eq!(sim.unit_rec_of_index(0x7fff_0000), None);

    // A type added since the table was built: the table is not read.
    let late = sim.add_unit_type(typed(0x41));
    assert_eq!(sim.unit_rec_of_index(0x41), Some(late));

    // An index past the table's cap is found by the walk, and the table
    // is no longer than the cap for it (a record may carry any `i32`).
    let past = sim.add_unit_type(typed(TypeRows::CAP + 5));
    let far = sim.add_unit_type(typed(i32::MAX));
    sim.sync_type_rows();
    assert!(sim.roster.type_rows.by_index.len() <= TypeRows::CAP as usize + 1);
    assert_eq!(sim.unit_rec_of_index(TypeRows::CAP + 5), Some(past));
    assert_eq!(sim.unit_rec_of_index(i32::MAX), Some(far));
    assert_eq!(sim.unit_rec_of_index(0x165), Some(first));

    // A tick drops the table at its end.
    sim.tick();
    assert!(!sim.roster.type_rows.ready);
}
