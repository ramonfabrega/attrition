//! [`Family::Alive`]: every production caller of `Unit::alive`, a row a site
//! (item 5454; DECISIONS 203 §2; `docs/RECGAME.md` §201), and since item 5489
//! every production caller of `Sim::unit_by_o`, which hands it over by path.
//!
//! Five Opus 5.5 readers read all 237 sites at the original's address in the
//! pass of 2026-12-20, third (`gates/pass-1228-sweep-s{1,2,3,4,5}.tsv`, the
//! readers' notes there, a row a site at tip `594ec5409`). Each row is one
//! line of one function; a function's rows sum to its lines. The reader's
//! class is the verdict's head:
//!
//! - **B**: the original asks the slot's bit, `SubObjectData::is_active`
//!   (`flags & 1`, vslot `+8`), directly or through a helper that does
//!   (`ObjectData::valid_target_const`, `is_map_unit`, `is_in_range`).
//! - **N**: the original asks no liveness at the site.
//! - **M**: the original asks the map alone (vslot `+0xbc`, `is_on_map`).
//! - **X**: the original asks something else (a leader's flag, a counter,
//!   a captain link); the row's address names it.
//! - No counterpart: a seam of this crate's own (the store's previous
//!   occupant, the renderer's door, the seat model).
//!
//! The readers found the original asking hit points at **none**. The `// :N`
//! beside a row is the site's line at the item's base, for a reader; the
//! lister holds the function and the count, not the line.

use super::{Family, Site, Verdict, Verdict::*};

/// One line of a caller of `Unit::alive`.
const fn a(
    file: &'static str,
    func: &'static str,
    original: &'static str,
    verdict: Verdict,
) -> Site {
    Site {
        family: Family::Alive,
        file,
        func,
        hits: 1,
        original,
        verdict,
        needle: "",
    }
}

/// The original asks the slot's bit, and `Unit::alive` answers it (item
/// 5454: `Unit::alive` is `Unit::open`).
const B: Verdict = Built("5454 the slot's bit");
/// The original asks no liveness at the site.
const N: Verdict = Differs("N: the original asks no liveness here");
/// The original asks the map alone.
const M: Verdict = Differs("M: the original asks the map alone");
/// The original asks something else; the row's address names it.
const X: Verdict = Differs("X: the original asks another field (the row's address)");
/// A seam of this crate's own.
const NC: Verdict = NoCounterpart;

/// Item 5454's 237 rows, by file and line, then item 5489's 15.
#[rustfmt::skip]
pub(super) const ALIVE: &[Site] = &[
    a("ai/ai_host.rs", "find_num_idle_unit", "ScenarioFuncSet::find_num_idle_unit@009f3390 :52-54", B), // :933 s3
    a("ai/ai_host.rs", "citizen_repair_order", "ScenarioFuncSet::citizen_repair_order@009f85b0 :32 → ScenarioFuncSet::valid_unit_o@009e3360 :16", B), // :1282 s3
    a("ai/ai_make.rs", "is_own_citizen", "Leader::check_orphaned_buildings@006c9f20 :149-150 (builder scan), :239-241 (recruit scan)", B), // :1128 s3
    a("ai/ai_place.rs", "enemy_object_within", "ObjectsData::find@0065c6b0 :51-53 (range 0xf00 → ring 6, the cell-chain walk)", B), // :535 s3
    a("ai/ai_place.rs", "produce_building", "Leader::produce_building@006e1400 :839-840", B), // :1069 s3
    a("ai/ai_sites.rs", "fouche_stands", "LeaderData::num_units[0x141] (+0x5762 + 0x141*2 = +0x59e4); decremented in Unit::close@0060ee50 :237 via Leader::track_unit_type@006e0dd0 (-1)", X), // :293 s3
    a("ai/ai_sites.rs", "site_reference", "Leader::compute_sites@006cc950 :127-131,:170-173 → ObjectsData::find_unit@0065ca80 :64-66", B), // :432 s3
    a("ai/ai_sites.rs", "compute_site_stats", "Leader::compute_site_stats@006cd040 :351-357 → ObjectsData::find_unit@0065ca80 :64-66", B), // :717 s3
    a("ai/ai_sites.rs", "produce_city", "Leader::produce_city@006cb120 :53-54", B), // :1283 s3
    a("ai/ai_sites.rs", "produce_city", "Leader::produce_city@006cb120 :128-129", B), // :1343 s3
    a("ai/army.rs", "add_to_army", "ArmyData::get_unit@006f9df0 :25-31 after Army::normalize@006f9b50 :34 → Group::normalize@00711540 :50-58", B), // :812 s3
    a("ai/army.rs", "army_pool_record", "Army::normalize@006f9b50 :34-40 → Group::normalize@00711540 :50-58", B), // :865 s3
    a("ai/army.rs", "use_generals", "Army::use_generals@006f4c30 :31-35", B), // :1243 s3
    a("ai/army.rs", "use_spies", "Army::use_spies@006f4af0 :30-34", B), // :1257 s3
    a("ai/army.rs", "use_scouts", "Army::use_scouts@006f49a0 :31-35", B), // :1272 s3
    a("ai/army.rs", "army_engagement_seed", "Army::engagement@006f5160 :35-37", B), // :1695 s3
    a("ai/army.rs", "army_engagement_seed", "Army::engagement@006f5160 :66-70 → ObjectData::is_map_unit@0046ffa0", B), // :1727 s3
    a("ai/army/army_is_moving_view.rs", "is_active", "Army::is_moving@006f5470 :33-34", B), // :103 s3
    a("ai/army/besieged_view.rs", "enemy_ship_near", "Army::find_besieged_city@006f58b0 :72-76 → ObjectsData::find_unit@0065ca80 :149-152", B), // :182 s3
    a("ai/army/muster.rs", "find_target", "Army::find_muster_spot@006f5cc0 :86-91 → ObjectsData::find_unit@0065ca80 :64-66,:149-152", B), // :553 s3
    a("ai/army/muster.rs", "nearest_enemy_attacker_in", "Army::find_muster_spot@006f5cc0 :78-83 → ObjectsData::find_unit@0065ca80", B), // :784 s3
    a("ai/scenario_add.rs", "group_action_transport", "Group::action_transport@00702620 :45-46", B), // :165 s3
    a("ai/scenario_add.rs", "group_dbg_jump_to_action", "Group::dbg_jump_to_action@00707a00 :22-24", B), // :207 s3
    a("ai/transport.rs", "unit_cycle_group", "Options::do_cycle_general@00720930 :166-168 → SelectGroups::copy_group@00716220", N), // :265 s3
    a("ai/transport.rs", "check_transport", "Leader::check_transport@006bc5f0 :65-66", B), // :401 s3
    a("ai/transport.rs", "check_transport", "Leader::check_transport@006bc5f0 :111", B), // :416 s3
    a("ai/transport.rs", "set_transport", "Group::action_set_transport@007024b0 :51-58", B), // :444 s3
    a("ai/transport.rs", "think_carry", "ObjectData::count_inside@0064dda0 :30,:46 (from Unit::think_carry@005f2ee0)", B), // :688 s3
    a("ai/transport.rs", "same_damage", "Unit::same_damage@005f9400 :17-20", B), // :1227 s3
    a("ai/transport.rs", "same_damage", "Unit::same_damage@005f9400 :70-73", B), // :1247 s3
    a("ai/transport.rs", "total_damage", "UnitData::total_damage@00609c00 :28-31", B), // :1293 s3
    a("ai/transport.rs", "cargo_chain", "ObjectData::inside_bottom@00644000 :16-23 (the chain itself, +0x28/+0x3e)", N), // :1333 s3
    a("ai/transport.rs", "cargo_chains", "ObjectData::inside_bottom@00644000 :16-23", N), // :1345 s3
    a("ai/transport.rs", "board", "Unit::go_inside@0061a2e0 :67-71", B), // :1414 s3
    a("ai/transport.rs", "boat_eject_all", "Group::action_eject_all@00710b40 :40", B), // :1502 s3
    a("ai/transport.rs", "rider_come_out", "Unit::come_out@00617c10 :535-539", B), // :1669 s3
    a("air.rs", "helicopter_spread", "Unit::work@0060d180 :418", B), // :686 s3
    a("air.rs", "nearest_of_own_type", "ObjectsData::find_unit@0065ca80 :64-66,:149-152", B), // :751 s3
    a("air.rs", "find_units_round", "Objects::find_units@0065a620 :100-106,:164-168", B), // :1226 s3
    a("air.rs", "do_launch", "Object::do_launch@0064f3b0 :103-108,:236-239", N), // :1511 s3
    a("air.rs", "own_object_within", "ObjectsData::find@0065c6b0 :51-53 (circle walk; range 0x1800 → ring 8 < 10)", B), // :1938 s3
    a("air.rs", "is_flying_low", "UnitData::is_flying_low@0060a140 :14-26", M), // :3090 s3
    a("air.rs", "is_flying_high", "UnitData::is_flying_high@0060a310 :10-19", M), // :3298 s3
    a("air/airbase.rs", "planes_inside", "Group::action_launch_flight@006fbfb0 :187-200 (and Group::action_launch_patrol@00703580 :90-105)", N), // :67 s3
    a("air/airbase.rs", "holds_line", "ObjectData::count_inside@0064dda0 :46", B), // :91 s3
    a("air/airbase.rs", "recall_homed_planes", "Group::action_recall@006fa7e0 :93-96", B), // :229 s3
    a("air/airbase.rs", "has_nuke", "ObjectData::has_nuke@00643d40 :86", B), // :386 s3
    a("air/airbase.rs", "aircraft_homed", "ObjectData::num_aircraft_here@00645330 :24", B), // :402 s3
    a("air/airbase.rs", "group_action_launch_flight", "Group::action_flight@006fb260 :103-104", B), // :517 s3
    a("air/carrier_queue.rs", "carrier_action_spell", "Group::action_spell@006fe1a0 :183-184", B), // :71 s3
    a("air/carrier_queue.rs", "num_aircraft_here", "ObjectData::num_aircraft_here@00645330 :24-26,:56-57", B), // :116 s3
    a("checksum/leaders.rs", "leaders_precomp", "Leader::track_unit_type@006e0dd0 :81 (LeaderData +0x9f0; -1 only at Unit::close@0060ee50 :237)", B), // :1644 s4
    a("checksum/units.rs", "occupant_links", "(checksum writer reconstructing the inside chain: ObjectData +0x28 inside_down / +0x2a up links; unlinked by Object::remove_from_inside@006480f0 from Object::close@00647160)", M), // :451 s4
    a("cities/capture.rs", "new", "Build::check_capture@006276a0 :152-162", M), // :377 s4
    a("cities/capture.rs", "in_use", "Build::check_capture@006276a0 :169", B), // :536 s4
    a("cities/city.rs", "hero_near_building", "HeroesData::find_hero@0073a1b0 :23-28", B), // :1722 s4
    a("cities/city.rs", "gov_hero_exists", "ObjectsData::find_unit@0065ca80 :68-73 as called by Build::activate@00623e20 :214-217 and Build::finished@00628490 :171-174 (radius -1, flags 0x20000, FILTER_GOV_HERO)", B), // :2320 s4
    a("cities/city.rs", "capture_enemy_near", "ObjectsData::find_unit@0065ca80 :120-125 (ring branch; caller Build::process@0061edf0 :649)", B), // :3222 s4
    a("cities/farms.rs", "close_pasture_animals", "Build::close@00628980 :276", B), // :1068 s4
    a("cities/nations.rs", "kremlin_activate", "Build::activate@00623e20 :1391", B), // :589 s4
    a("cities/queue.rs", "senate_patriot_near", "ObjectsData::find_unit@0065ca80 :68-73 (radius -1, flags 0x20000, FILTER_GOV_HERO; Build::activate@00623e20 :214-217)", B), // :1961 s4
    a("cities/queue.rs", "upgrade_units_to", "Leader::gain_tech@006dcb60 :667-673", NC), // :2217 s4
    a("cities/queue.rs", "upgrade_units_to", "Leader::gain_tech@006dcb60 :667", B), // :2229 s4
    a("cities/rally.rs", "homed_plane", "Build::add_gather_point@00622e70 :68", B), // :128 s4
    a("cities/rally.rs", "homed_planes", "Build::clear_gather@00623180 :55", B), // :363 s4
    a("cities/site_recruit.rs", "oil_platform_abandoned", "ObjectsData::find_unit@0065ca80 :68-73 via Wall::process@00640450 :75-78 (radius -1, flags 0, FILTER_TARGET)", B), // :159 s4
    a("cities/site_recruit.rs", "find_idle_citizen", "ObjectsData::find_unit@0065ca80 :68-73 / :120-125 via Wall::process@00640450 :161-164 (0xf00, flags 0x200, FILTER_TYPE 0x32)", B), // :305 s4
    a("combat/attack_pos.rs", "attack_pos_delegate", "Unit::find_attack_pos@00601280 :65-69", M), // :272 s5
    a("combat/build_family.rs", "count_inside_type", "ObjectData::count_inside@0064dda0 :46-47", B), // :150 s5
    a("combat/cloak.rs", "in_ambush_aura", "Unit::process_cloak@005e1c20 :73-77", B), // :103 s5
    a("combat/fight/attack_step.rs", "set_attack_on", "Unit::set_attack@005fce70 :27-31", B), // :375 s5
    a("combat/fight/delivery.rs", "spill_onto_builders", "Object::do_damage@0064a480 :1195-1209 (64c1xx)", B), // :681 s5
    a("combat/fight/delivery.rs", "take_damage_typed", "Object::take_damage@00652020 :619-631 (+ :55 head)", B), // :928 s5
    a("combat/fight/delivery.rs", "hero_near", "HeroesData::find_hero@0073a1b0 :24-30", B), // :1177 s5
    a("combat/fight/delivery.rs", "close_count", "Unit::close@0060ee50 :197-205, :318-328", B), // :1690 s5
    a("combat/fight/delivery.rs", "relink_squad", "Unit::close@0060ee50 :318-328", B), // :1757 s5
    a("combat/fight/delivery.rs", "set_in_danger", "Unit::set_in_danger@005fcfb0 :39-41", B), // :1839 s5
    a("combat/fight/delivery.rs", "set_in_danger", "Unit::set_in_danger@005fcfb0 :39-41", B), // :1846 s5
    a("combat/fight/delivery.rs", "set_in_danger", "Unit::set_in_danger@005fcfb0 :39-41", B), // :1859 s5
    a("combat/fight/delivery.rs", "kill_contents", "Object::kill_contents@00645550 :10-17", M), // :2118 s5
    a("combat/fight/delivery.rs", "kill_contents", "Object::kill_contents@00645550 :13-17", M), // :2133 s5
    a("combat/fight/delivery.rs", "die_uber_quietly", "Unit::die_uber@00606460 :26-30", B), // :2158 s5
    a("combat/fight/delivery.rs", "die_uber_quietly", "Unit::die_uber@00606460 :43-47", N), // :2164 s5
    a("combat/fight/delivery.rs", "cull_deaths", "DeathObj::inc_time@008d5240 :38-44, :96-103", N), // :2553 s5
    a("combat/fight/flame.rs", "flame_garrison", "Object::do_damage@0064a480 :955-975 -> ObjectData::num_inside@00646d50", X), // :45 s5
    a("combat/fight/stats.rs", "rally_armor", "UnitData::armor@00610160 :27-30 -> HeroesData::find_hero@0073a1b0 :24-30", B), // :427 s5
    a("combat/fight/stats.rs", "rally_armor", "UnitData::armor@00610160 :12-17", N), // :434 s5
    a("combat/fight/stats.rs", "rally_armor", "UnitData::armor@00610160 :12-17", N), // :438 s5
    a("combat/fight/stats.rs", "near_own_ceo", "UnitData::max_range@0060fe90 :18-20 -> ObjectData::has_general@00646b00 :42 -> find_hero@0073a1b0 :24-30", B), // :569 s5
    a("combat/fight/stats.rs", "in_range_from", "ObjectData::is_in_range@006486b0 :17-30 (and 00648d70, its wrapper)", B), // :881 s5
    a("combat/jam.rs", "find_special", "SpecialsData::find_special@00740070 :22-32", M), // :84 s5
    a("economy/calc_gather.rs", "active", "UnitData::calc_gather@00609180 :155", B), // :427 s4
    a("economy/caravan.rs", "caravan_killed", "Caravan::restart_trade_route@0073d070 :19 (via Caravans::new_danger@0073e0c0 :35)", B), // :1290 s4
    a("economy/caravan.rs", "close_city_caravans", "City::close@00737550 :197-201", B), // :1389 s4
    a("economy/holdings.rs", "ceo_city", "LeaderData::calc_city_resources@006d5530 :173-176", B), // :413 s4
    a("economy/pricing.rs", "scholar_militia", "Leader::track_unit_type@006e0dd0 :81 (writers: Objects::init_unit@0065e0c0 :82,:164; Unit::close@0060ee50 :237; Unit::set_type@00612fa0 :63,:274)", B), // :1111 s4
    a("gaia.rs", "live_birds", "Objects::process_all@0065dce0 :114", B), // :188 s4
    a("groups/action_spell_view.rs", "obj_flag1", "Group::action_spell@006fe1a0 :451-452 (lay loop)", B), // item 5740
    a("groups/action_spell_view.rs", "obj_alive", "Group::action_spell@006fe1a0 :121-124 (best-mana), also :183-184, :316-318", B), // item 5740
    a("groups/alarm.rs", "stranger_in_sight", "ObjectsData::find@0065c6b0:53-55 (chain branch), :92 (leader walk)", B), // :205 s2
    a("groups/alarm.rs", "group_gather", "Group::action_gather@00700b90:147-149", B), // :396 s2
    a("groups/alarm.rs", "group_gather", "Group::action_gather@00700b90:256-257", B), // :435 s2
    a("groups/alarm_view.rs", "obj_alive", "Group::action_alarm@0070ec30:284,:429", B), // :567 s2
    a("groups/attack_view.rs", "o_alive", "Group::action_attack@00712490:298", B), // :669 s2
    a("groups/form.rs", "group_form_mod_option", "GroupData::get_form_mod_option@0070bd00:31-32", B), // :1089 s2
    a("groups/form_view.rs", "get_form_option", "GroupData::get_form_option@0070beb0:15,:25-31 (count GroupData::get_num_const@0070d000:22)", B), // :244 s2
    a("groups/form_view.rs", "get_form_option", "GroupData::get_form_option@0070beb0:62", B), // :249 s2
    a("groups/garrison_view.rs", "obj_alive", "Group::action_garrison@00700490:138", B), // :405 s2
    a("groups/group/actions.rs", "group_action_build", "Group::action_build@00707510:74 (GroupData::num_valid@0070d7e0:21)", B), // :95 s2
    a("groups/group/actions.rs", "group_action_unitmask", "Group::action_unitmask@006fcb90:24-27", B), // :176 s2
    a("groups/group/actions.rs", "group_action_stance", "Group::action_stance@0070d440:60", B), // :215 s2
    a("groups/group/actions.rs", "split_move_group", "Group::action_move_near@00704990:159,:217", B), // :1082 s2
    a("groups/group/actions.rs", "group_action_patrol", "Group::action_patrol@007030c0:77 (GroupData::count@00711720:41,:201-207 COUNT_DOMAIN,4)", B), // :1704 s2
    a("groups/group/actions.rs", "group_action_air_patrol", "Group::action_air_patrol@007029d0:151-152 (split pass :87 is B)", N), // :1753 s2
    a("groups/group/actions.rs", "is_in_air_range", "GroupData::is_in_air_range@0070b6b0:34", B), // :1806 s2
    a("groups/group/actions.rs", "group_action_air_attack_ground", "Group::action_air_attack_ground@00703d80:108", N), // :1840 s2
    a("groups/group/actions.rs", "group_action_return", "Group::action_return@006fad40:50", B), // :1896 s2
    a("groups/group/actions.rs", "group_action_attack", "Group::action_attack@00712490 (head: is_on_map, whom>=0 only) ; CommandPackage::process_attack@00949c30:48-50", B), // :2133 s2
    a("groups/group/pool.rs", "kill_from_named", "Groups::push_group@0070f9e0:51-52", B), // :564 s2
    a("groups/group/pool.rs", "seat_closed_group", "(none; crate seat model) — proxy for Group::get_num@00714700:27 / Group::normalize@00711540:50", NC), // :658 s2
    a("groups/group/pool.rs", "army_take_held_record", "proxy for Army::normalize@006f9b50:34 -> Group::normalize@00711540:50", B), // :824 s2
    a("groups/group/pool.rs", "army_walk_target", "Unit::add_to_army@005f7740:57-66 (Army::normalize then ArmyData::get_unit@006f9df0, N, then vslot +8)", B), // :917 s2
    a("groups/group/pool.rs", "army_walk_target", "Unit::add_to_army@005f7740:62-66", B), // :921 s2
    a("groups/group/pool.rs", "seat_kill_reaches", "Group::kill@00714110:38-42", B), // :1012 s2
    a("groups/group/pool.rs", "pool_members", "proxy for Group::get_num@00714700:27 (and normalize :50)", B), // :1032 s2
    a("groups/group/pool.rs", "record_group", "proxy for Army::normalize@006f9b50:34-41 -> Group::normalize@00711540:50", B), // :1070 s2
    a("groups/group/pool.rs", "linked_record_holds_own", "proxy for Army::normalize@006f9b50:34 -> Group::normalize@00711540:50", B), // :1138 s2
    a("groups/group/pool.rs", "army_counted", "Army::normalize@006f9b50:34-50 (Group::normalize :50, GroupData::count :41)", B), // :1181 s2
    a("groups/group/pool.rs", "seat_of", "proxy for the one record groups[unit +0x80] (Group::normalize@00711540:50)", B), // :1232 s2
    a("groups/group/query.rs", "group_stance_option", "GroupData::get_stance_option@0070bab0:65", B), // :380 s2
    a("groups/group/query.rs", "group_get_form", "GroupData::get_form@0070b9f0:24-25", B), // :407 s2
    a("groups/group/query.rs", "obj_alive_pos", "UnitData::get_final_loc@00608040:36-37", B), // :614 s2
    a("groups/group/query.rs", "group_is_attacking_to", "Group::is_attacking_to@0070ea70:21-22", B), // :692 s2
    a("groups/halt_view.rs", "obj_alive", "Group::action_halt@0070d0c0:37", B), // :148 s2
    a("groups/redo_patrol_view.rs", "obj_alive", "Group::redo_patrol_order@00706d90:26", B), // :172 s2
    a("groups/swarm_around_view.rs", "m_alive", "Group::action_swarm_around@0070fbe0:179", B), // :594 s2
    a("leaders/relations.rs", "eject_from_ally", "Leader::eject_my_shit_from_his_ass@006d0220 :17-19 (vslot +8, SubObjectData::is_active)", B), // item 5688
    a("leaders/resign.rs", "defeat_unit_walk", "Leader::defeat@006ecb00 :107", B), // :98 s4
    a("leaders/stat_pages.rs", "economy_page", "StatWin::setup_entries@007ed7b0 :1037", B), // :145, item 5602
    a("leaders/score.rs", "plunder_victim", "Object::take_damage@00652020 :517-528", N), // :309 s4
    a("movement/collide.rs", "find_push_candidates", "Objects::find_units@0065a620:100,:106 (circle branch)", B), // :1519 s2
    a("movement/collide.rs", "find_push_candidates", "Objects::find_units@0065a620:164,:168 (list branch)", B), // :1538 s2
    a("movement/collide.rs", "coll_add", "Object::add_to_world@0064d8c0:86-87", B), // :1574 s2
    a("movement/collide.rs", "coll_come_out", "Unit::come_out@00617c10:514 -> Object::remove_from_inside@006480f0:29,:56 -> add_to_world :86 ; :518 Guy::set_new_location@005d86f0 (N)", B), // :1603 s2
    a("movement/collide.rs", "coll_rebirth", "Unit::init@00612100 (:549 set_new_location -> Guy::set_new_location@005d86f0, N; add_to_world B)", N), // :1616 s2
    a("movement/collide.rs", "coll_repaint", "Guy::process@005e0230:59-70", N), // :1665 s2
    a("movement/collide.rs", "birth_come_out", "Unit::come_out@00617c10:518 -> Guy::set_new_location@005d86f0:20-28 (from Setup::build_units@005aafc0)", N), // :1708 s2
    a("movement/collide.rs", "birth_come_out", "Object::add_to_world@0064d8c0:86 (a later birth's own paint)", B), // :1726 s2
    a("movement/step.rs", "coll_follow_off_map", "Guy::set_new_location@005d86f0:20-28", N), // :26 s2
    a("observe.rs", "on_the_map", "Console::execute_at_cursor@007c6630 :3338", B), // :645 s4
    a("observe.rs", "observe", "(none: the renderer's read door)", NC), // :677 s4
    a("observe.rs", "observe_garrisons", "(none: the renderer's read door)", NC), // :917 s4
    a("orders/attack.rs", "target_is_unit", "Unit::check_target_path@005e22d0 :78-79", B), // :2199 s4
    a("orders/attack.rs", "group_moving", "Group::is_moving_to@00713bd0 :17-19", B), // :2301 s4
    a("orders/attack.rs", "map_unit", "Unit::check_target_path@005e22d0 :224-226 (ObjectData::is_map_unit@0046ffa0)", B), // :2333 s4
    a("orders/attack.rs", "kill_next_order", "Group::kill_next_order@00713d90 :18-20", B), // :2346 s4
    a("orders/do_attack/live.rs", "target_alive", "Unit::do_attack@005f1b80 :45-47 (carrier arm), :157-159 (unarmed group arm)", B), // :41 s4
    a("orders/do_attack/live.rs", "group_max_range", "GroupData::get_max_range@00711080 :26-27", B), // :151 s4
    a("orders/jobs.rs", "total_units", "Unit::init@00612100 :379 (+1) and Unit::close@0060ee50 :65-69 (-1, inside `if (flags & 1)`, owner < 9)", B), // :507 s4
    a("orders/jobs.rs", "has_at_least_units", "(as jobs.rs:507: game->total_units >= circle_radius[ring], ObjectsData::find_unit@0065ca80 :55)", B), // :519 s4
    a("orders/jobs.rs", "find_units_friendly", "Objects::find_units@0065a620 :100-108 (circle) / :164-169 (list)", B), // :666 s4
    a("orders/jobs.rs", "kill_garrison_order", "Unit::kill_garrison_order@005e2bd0 :18-25", B), // :1020 s4
    a("orders/jobs.rs", "add_gatherer", "Build::add_gatherer@0062f640 :16-17", B), // :1087 s4
    a("orders/jobs.rs", "remove_gatherer", "Build::remove_gatherer@0062f8d0 :23-28", B), // :1139 s4
    a("orders/jobs.rs", "check_gatherers", "Build::check_gatherers@0062f710 :21-30, :50-63", B), // :1168 s4
    a("orders/jobs.rs", "group_peasants", "GroupData::count@00711720 :41 (COUNT_PEASANTS :58-60; caller Unit::do_build :198-199)", B), // :2054 s4
    a("orders/moving.rs", "up", "Unit::ungroup_move_order@005fd140 :24-35", N), // :297 s4
    a("orders/moving.rs", "down", "Unit::ungroup_move_order@005fd140 :124-126", B), // :303 s4
    a("orders/moving.rs", "group_move_follower", "Unit::do_group_move@005e79a0 :155-160", B), // :1840 s4
    a("orders/moving.rs", "squad_captain", "UnitData::get_captain@00610ab0 :8-14", N), // :2113 s4
    a("orders/moving.rs", "kill_group_move", "Group::kill_group_move@007123f0 :21-24", B), // :2166 s4
    a("orders/moving.rs", "adjacent_to", "Object::adjacent_to@00651f40 :9-15", B), // :2809 s4
    a("orders/order_list.rs", "strafe_lead", "Unit::do_strafe@005eab00 :119-133", N), // :1205 s4
    a("orders/think.rs", "do_attack_to_pause", "GroupData::member@0070f8f0 :13-16 (param_3=1)", B), // :716 s4
    a("orders/think.rs", "do_guard", "Unit::do_guard@005e5c70 :52", B), // :2043 s4
    a("orders/think.rs", "do_follow", "Unit::do_follow@005e65d0 :43-46, :57-61, :83-87", B), // :2247 s4
    a("orders/topp.rs", "up", "Unit::target_opportunity@005fffc0 :66-77", N), // :147 s4
    a("spells/cast.rs", "has_ceo_shield", "ObjectData::has_general@00646b00 :42 -> HeroesData::find_hero@0073a1b0 :24-30", B), // :517 s5
    a("spells/cast.rs", "group_action_spell", "GroupOut::validate_spell@007095e0 :321", B), // item 5664
    a("spells/cast.rs", "group_action_stop_spell", "Group::action_stop_spell@006fd7a0 :36-38", B), // :750 s5
    a("spells/cast.rs", "obj_alive", "no single original; its callers: Object::do_damage@0064a480 :194-195 (delivery.rs:255), Object::take_damage@00652020 :148-153 (delivery.rs:1557)", B), // :1356 s5
    a("spells/cast.rs", "cast_entrench", "SpellType::cast_entrench@00672820 :108-109", B), // :1637 s5
    a("spells/cast.rs", "verify_spell_flags", "Leader::verify_spell_flags@006ce190 :18-20, :35-37", X), // :1739 s5
    a("spells/cast.rs", "find_marching_hero", "HeroesData::find_hero@0073a1b0 :24-30 (via has_general(u,0x8000,-1))", B), // :1808 s5
    a("spells/cast.rs", "has_general", "ObjectData::has_general@00646b00 :42 -> HeroesData::find_hero@0073a1b0 :24-30", B), // :1866 s5
    a("spells/cast_decoy.rs", "alive", "SpellType::cast_create_decoy@00674370 :73, :97", B), // :235 s5
    a("spells/cast_transport.rs", "alive", "SpellType::cast_transport@00670db0 :32-33", B), // :260 s5
    a("spells/job_time.rs", "entrench_job_time", "SpellTypeData::get_job_time@00675800 :21-34", B), // :73 s5
    a("tech/gain.rs", "age_snap_units", "Leader::gain_tech@006dcb60 :2365-2380", B), // :533 s4
    a("territory/upkeep.rs", "supplied_at", "Supplies::find_supply@0073aba0 :19-20", B), // :148 s4
    a("units/anim.rs", "init_guys", "Unit::init@00612100 :486", NC), // :1478 s1
    a("units/anim.rs", "init_guys", "Unit::init@00612100 :549", NC), // :1516 s1
    a("units/anim.rs", "init_guys", "Unit::init@00612100 :486", NC), // :1531 s1
    a("units/disband.rs", "group_action_disband", "Group::action_disband@0070e260 :66-69", B), // :409 s1
    a("units/disband.rs", "disband_unit", "Object::disband@006455c0 :163-170", M), // :490 s1
    a("units/disband.rs", "unit_in_use", "Object::disband@006455c0 :77 (the gatherers' loop)", B), // item 5725
    a("units/garrison.rs", "squad_of", "Unit::go_inside@0061a2e0 :67-78 (the squad walk squad_of serves at garrison.rs:371/:519)", B), // :209 s1
    a("units/garrison.rs", "captain_of", "UnitData::get_captain@00610ab0 :8-15", N), // :217 s1
    a("units/garrison.rs", "captain_of", "UnitData::get_captain@00610ab0 :8-15", N), // :224 s1
    a("units/garrison.rs", "captain_of", "UnitData::get_captain@00610ab0 :8-15", N), // :235 s1
    a("units/garrison.rs", "garrison", "Unit::do_garrison@005e6b80 (no test of `this`; :224 is unit_masks&1, the decoy)", N), // :243 s1
    a("units/garrison.rs", "close_garrison_seat", "Object::close@00647160 -> Object::remove_from_inside@006480f0 (splices the dead figure alone)", N), // :339 s1
    a("units/garrison.rs", "come_out", "Unit::come_out@00617c10 :672-690", B), // :615 s1
    a("units/garrison.rs", "garrison_heal", "Unit::process_healing@005e0670 :20-38, :302-377", N), // :1115 s1
    a("units/garrison.rs", "garrison_attack_sum", "ObjectData::count_inside@0064dda0 :24-26", B), // :1183 s1
    a("units/heal.rs", "ceo_heal", "Unit::process_healing@005e0670 :20-38, :214", N), // :118 s1
    a("units/heal.rs", "supply_heal", "Unit::process_healing@005e0670 :233-263", N), // :177 s1
    a("units/heal.rs", "supply_heal", "Supplies::find_supply@0073aba0 :17-22", B), // :218 s1
    a("units/heal.rs", "senator_heal", "Unit::process_healing@005e0670 :160", N), // :335 s1
    a("units/heal.rs", "president_heal", "Unit::process_healing@005e0670 :187", N), // :393 s1
    a("units/heal.rs", "repair_unit_damage", "Unit::repair_damage@0060de10 :48-72", N), // :434 s1
    a("units/heal.rs", "repair_unit_damage", "Unit::repair_damage@0060de10 :74-86", B), // :451 s1
    a("units/heal.rs", "has_damage", "UnitData::has_damage@00609b50 :24-26", B), // :643 s1
    a("units/heal.rs", "ship_heal", "Unit::process_healing@005e0670 :39-70", N), // :692 s1
    a("units/heal.rs", "iroquois_heal", "Unit::process_healing@005e0670 :116-140", N), // :757 s1
    a("units/heal.rs", "civilian_heal", "Unit::process_healing@005e0670 :265-300", N), // :812 s1
    a("units/inside_links.rs", "inside_chain", "Object::insert_inside@00647e90 :16-21 → ObjectData::inside_bottom@00644000 :16-23; Object::remove_from_inside@006480f0", N), // item 5688
    a("units/process.rs", "process_unit", "Animal::process@005d72c0 :8-21", N), // :45 s1
    a("units/process.rs", "process_unit", "Unit::process@00610bc0 :148-176", N), // :77 s1
    a("units/process.rs", "figures_after_work", "Unit::process@00610bc0 :538-549", N), // :234 s1
    a("units/process.rs", "repaints_off_map", "Guy::process@005e0230 (repaint tail) via Unit::process@00610bc0 :538-549", N), // :330 s1
    a("units/process.rs", "repaints_off_map", "Guy::process@005e0230 (repaint tail) via Unit::process@00610bc0 :538-549", N), // :340 s1
    a("units/process.rs", "repaints_dead_on_map", "Guy::process@005e0230 (repaint tail)", N), // :351 s1
    a("units/slots.rs", "sync_hero_index", "HeroesData::find_hero@0073a1b0 :26-29", B), // :363 s1
    a("units/slots.rs", "note_hero_unit", "HeroesData::find_hero@0073a1b0 :26-29 (via Heroes::init_hero@0073a330 at Unit::init)", B), // :387 s1
    a("units/store.rs", "add_unit", "Unit::init@00612100 :549", NC), // :61 s1
    a("units/store.rs", "add_unit", "Unit::init@00612100 (path_recursion untouched; UnitData::UnitData@00606670 only)", NC), // :74 s1
    a("units/store.rs", "add_unit", "Unit::init@00612100 :549, :584", M), // :193 s1
    a("units/store.rs", "seat_lists_take_the_number", "Group lists hold shorts (Group::get_num@00714700); Objects::find_free@0065ad60 :105", NC), // :307 s1
    a("units/store.rs", "curr_uber_size", "UnitData::curr_uber_size@0060a760 :26-30", B), // :989 s1
    a("units/stored_z.rs", "wall_init_z", "Wall::init@0063e9b0 :103-110", B), // :146 s1
    a("units/think/carry_mil.rs", "cargo_slot", "Unit::think_carry_military@005f3260 :34, :94", M), // :274 s1
    a("units/think/merchant.rs", "merchant_refused", "Unit::think_merchant@005f4740 :77, :84 -> ObjectsData::find_unit@0065ca80 :64-71 and find_unit_ordered@0065bc40 :43", B), // :211 s1
    a("units/think/merchant.rs", "merchant_enemy_near", "Unit::think_merchant@005f4740 :90 -> ObjectsData::find_unit@0065ca80 :64-71, :149-152", B), // :235 s1
    a("units/think/scout.rs", "scout_unit_near", "ObjectsData::find_unit_ordered@0065bc40 :43", B), // :820 s1
    a("units/think/spellcaster.rs", "alive", "Unit::think_spellcaster@005f27a0 :176-179", B), // :417 s1
    a("units/think/spellcaster.rs", "caster_find", "ObjectsData::find@0065c6b0 :55-56 (chain), :92 (list)", B), // :514 s1
    a("units/think/spellcaster.rs", "caster_find_unit", "ObjectsData::find_unit@0065ca80 :64-71", B), // :585 s1
    // Item 5489: `Unit::alive` handed over as a path, and the callers of the
    // function that does it, each read at its address (`docs/RECGAME.md` §201).
    a("units/store.rs", "unit_by_o", "the lookup; its callers are the rows below", NC), // :339
    a("ai/ai_host.rs", "valid_unit", "ScenarioFuncSet::valid_unit_o@009e3360 :16", B), // :486
    a("ai/ai_host.rs", "find_unit", "ScenarioFuncSet::find_unit@009e2850 :32", B), // :821
    a("ai/ai_host.rs", "find_idle_citizen", "ScenarioFuncSet::find_idle_citizen@009ead70 :47", B), // :902
    a("units/come_out_order.rs", "process_come_out", "CommandPackage::process_come_out@009465d0 :40", B), // :17
    a("groups/hotkey.rs", "hotkey_slot_group", "GroupData::find_leader@0070ccb0 :30", B), // :213
    a("groups/hotkey.rs", "copy_rally_hotkeys", "Unit::come_out@00617c10 :344-355 (the head's `(o, who)`, no test on the target)", N), // :79
    a("groups/hotkey.rs", "copy_rally_hotkeys", "HotKeyGroups::copy@00714fd0 (no virtual call on a member)", N), // :107
    a("cities/rally.rs", "replace_gather", "Build::replace_gather@00622d10 (`param_3`'s captain, vslot +0xe4, no test)", N), // :395
    a("cities/rally.rs", "replace_gather", "Build::replace_gather@00622d10 (the point's captain, vslot +0xe4, no test)", N), // :412
    a("cities/rally.rs", "gather_object", "Unit::come_out@00617c10 :358-360 (the target's position, no test)", N), // :436
    a("economy/rares.rs", "unit_is_unit", "World::reveal_fog@006b3d30 :154 (vslot +0x18, a constant 1 on a unit)", N), // :1099
    a("economy/rares.rs", "unit_masks", "World::reveal_fog@006b3d30 :154 (the masks read behind +0x18)", N), // :1103
    a("economy/rares.rs", "get_goody_box", "World::reveal_fog@006b3d30 :154 (the call behind +0x18)", N), // :1107
    a("movement/collide.rs", "collider_of", "the pair's lookup; its callers are `Family::ColliderOf`'s rows", NC), // :3587
];
