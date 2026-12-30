//! **Every leaf read off a held-out row, by its row** (item 5784, DECISIONS
//! 223 §3, 224 §10): [`LEAVES`] names each `row_<N>_s_…` test, and
//! [`faults`] holds the table to the sources of `diff/` both ways. It asks no
//! battery for a module, so a battery declared as rows of data has its leaves
//! here: from the forty-seventh on a lane writes two things under its row's
//! line, `// row <N>'s leaves`, which the lane that declares the battery lays
//! twice a row, at the end of [`LEAVES`] and at the end of `tests` below. Two
//! lanes' leaves on two rows then merge clean, and `held_out.rs`, where three
//! lanes each appended at one place, takes none of them.
//!
//! `diff::held_out::tests` runs it: `a_battery_s_leaf_tests_are_registered_by_their_rows`
//! and `a_battery_with_a_row_s_leaf_test_is_spent`.

use std::collections::{BTreeMap, BTreeSet};

/// A row's number and the name of a test read off it.
pub(crate) type Leaf = (usize, &'static str);

/// Every leaf test under `diff/`. One of the forty-sixth's rows or an older
/// battery's goes in by its row's number; one past them under its row's line.
#[rustfmt::skip]
pub(crate) const LEAVES: &[Leaf] = &[
    (1, "row_1_s_capital_rally_snaps_to_its_woodcutter_across_the_ring"),
    (3, "row_3_s_computer_blocks_on_its_captured_city_s_library_on_run1796_s_ranges"),
    (3, "row_3_s_foundation_disband_refreshes_no_neighbour_on_run1796_s_ranges"),
    (5, "row_5_s_slinger_stone_leaves_from_the_original_s_socket_on_run1753_s_ranges"),
    (10, "row_10_s_citizen_casting_the_transport_is_an_xport_peasant_on_run1739_s_ranges"),
    (10, "row_10_s_citizen_over_a_peaceful_border_carries_the_attrition_bits_on_run1739_s_ranges"),
    (10, "row_10_s_helicopters_set_apart_keep_their_dest_angle_on_run1739_s_ranges"),
    (10, "row_10_s_jet_fighter_shot_down_falls_as_the_ammo_line_s_record_on_run1739_s_ranges"),
    (10, "row_10_s_sam_finishes_with_the_air_defense_counter_on_run1739_s_ranges"),
    (10, "row_10_s_walker_steps_inside_a_freed_cell_and_marks_nothing_on_run1739_s_ranges"),
    (13, "row_13_s_probe_marks_the_farm_seen_before_it_attacks_on_run1850"),
    (14, "row_14_s_longbowman_posts_its_attack_on_its_own_cell_on_run2044"),
    (16, "row_16_s_scout_drops_auto_explore_on_round_20_s_right_press"),
    (23, "row_23_s_fishermen_takes_copper_s_hit_points_on_run1781_s_ranges"),
    (23, "row_23_s_setup_claims_oil_under_the_colonized_limit_on_run1781_s_ranges"),
    (28, "row_28_s_bazookas_drop_their_chase_of_a_citizen_on_run1813_s_ranges"),
    (28, "row_28_s_round_at_the_capital_on_run1820_s_ranges"),
    (28, "row_28_s_round_on_run1821_s_ranges"),
    (29, "row_29_s_citizens_keep_their_height_over_a_nuke_s_crater_on_run2198"),
    (30, "row_30_s_aa_gun_repaints_its_disc_as_it_boards_its_transport_on_run1755_s_ranges"),
    (30, "row_30_s_decoy_member_lights_its_disc_on_run1755_s_ranges"),
    (30, "row_30_s_freighter_heads_its_cell_as_it_dies_into_its_platform_on_run1755_s_ranges"),
    (33, "row_33_s_musket_ball_leaves_from_the_original_s_socket_on_run1801_s_ranges"),
    (34, "row_34_s_mahout_aims_from_its_howdah_on_run2041"),
    (38, "row_38_s_citizen_0_19_is_set_down_where_theirs_is_on_run1918_s_ranges"),
    (41, "row_41_s_army_group_keeps_its_dead_through_a_push_s_kill"),
    (41, "row_41_s_bark_weighs_no_merchant_fleet_s_hit_points"),
    (41, "row_41_s_merchant_unpacks_on_its_heading"),
    (43, "row_43_s_follower_keeps_its_captain_s_target_past_the_leash_on_run1787_s_ranges"),
    (43, "row_43_s_muster_and_first_steps_match_run1787"),
    (43, "row_43_s_slinger_stones_leave_from_piece_736_s_sockets_on_run1787_s_ranges"),
    (43, "row_43_s_unbuilt_village_close_fixes_the_borders_on_run1787_s_ranges"),
    (43, "row_43_s_village_holds_the_wounded_spearmen_on_run1787_s_ranges"),
    (53, "row_53_s_archers_drop_the_dromon_off_their_shore_on_run1847_s_ranges"),
    (53, "row_53_s_dromon_looses_from_its_figure_s_own_point_on_run1847_s_ranges"),
    (53, "row_53_s_fire_raft_rams_and_sinks_on_run1835_s_ranges"),
    (53, "row_53_s_rammed_fire_raft_plunders_nothing_on_run1835_s_ranges"),
    (53, "row_53_s_unchained_phalanx_keeps_its_height_under_the_smelter_on_run1812_s_ranges"),
    (53, "row_53_s_village_keeps_the_round_that_came_down_on_itself_on_run1847_s_ranges"),
    (54, "row_54_s_builders_mend_the_camp_when_their_site_is_done_on_run2045"),
    (55, "row_55_s_army_keeps_the_member_whose_number_a_newborn_took_on_run1769_s_ranges"),
    (55, "row_55_s_dutch_merchant_fleet_is_born_with_its_update_hits_on_run1769_s_ranges"),
    (57, "row_57_s_armed_caravan_aims_from_its_turret_on_run2013"),
    (57, "row_57_s_armed_caravan_fires_on_the_march_from_its_turret_on_run2013"),
    (57, "row_57_s_closed_army_keeps_its_emptied_group_s_stamp_on_run2062"),
    (57, "row_57_s_patriot_drops_its_ambush_on_the_first_cast_s_end_on_run2052"),
    (57, "row_57_s_spy_s_bribe_on_a_boarded_figure_is_handed_back_on_run2056"),
    (58, "row_58_s_abandoned_site_leaves_on_its_blow_on_run1903"),
    (58, "row_58_s_archers_take_obsidian_on_6807"),
    (58, "row_58_s_army_walks_to_the_building_that_holds_its_target_s_number"),
    (58, "row_58_s_capital_keeps_an_attacker_whose_head_is_no_move_on_8963"),
    (58, "row_58_s_garrisoned_siege_paints_its_disc_as_it_dies_inside_on_9916"),
    (58, "row_58_s_mine_pays_its_four_slots_under_five_miners_on_8008"),
    (58, "row_58_s_trebuchet_crew_keeps_the_arrival_s_angle_on_7026"),
    (58, "row_58_s_trebuchet_walks_to_a_door_spot_that_ignores_the_units_on_8435"),
    (60, "row_60_s_army_push_zeroes_the_empty_last_slot_s_origin_on_run1722_s_ranges"),
    (60, "row_60_s_dragoon_keeps_its_dropped_target_s_uid_on_run1722_s_ranges"),
    (60, "row_60_s_observation_post_lights_seen3_on_run1722_s_ranges"),
    (60, "row_60_s_pushed_caravan_keeps_its_crew_s_des_on_run1722_s_ranges"),
    (61, "row_61_s_gun_mahout_bears_from_its_howdah"),
    (63, "row_63_s_army_skips_an_ally_it_does_not_call_strong_on_run1782"),
    (63, "row_63_s_colosseum_is_priced_by_its_ally_s_wonder_site_on_run1782_s_ranges"),
    (63, "row_63_s_fort_pick_walks_the_fort_records_on_run1782"),
    (63, "row_63_s_fusilier_round_leaves_from_the_original_s_socket_on_run1782"),
    (66, "row_66_s_culverin_mahout_seats_its_trackless_crew_on_run1946_s_ranges"),
    (66, "row_66_s_india_carabineer_bears_from_its_saddle_on_4326"),
    (72, "row_72_s_greyhound_finds_itself_when_its_target_has_gone_on_5253"),
    (72, "row_72_s_muster_keeps_the_last_of_a_tied_enemy_on_5611"),
    (75, "row_75_s_crossbow_bolt_leaves_from_the_original_s_socket_on_run1768_s_ranges"),
    (78, "row_78_s_culverin_mahout_aims_from_its_node_on_3891"),
    (78, "row_78_s_round_on_3600_moves_the_citizen_that_took_number_0"),
    (80, "row_80_s_fusiliers_take_the_guard_turn_s_dest_angle_on_run1720_s_ranges"),
    (83, "row_83_s_airbase_does_not_count_an_air_defense_site_on_run1784_s_ranges"),
    (83, "row_83_s_airbase_keeps_its_biplane_when_a_wonder_outscores_the_city_on_run1784_s_ranges"),
    (83, "row_83_s_artillery_carries_the_supply_veto_s_mark_on_run1784_s_ranges"),
    (83, "row_83_s_artillery_keeps_its_group_s_attack_move_under_a_re_search_on_run1784_s_ranges"),
    (83, "row_83_s_artillery_seats_its_crew_with_last_on_the_seat_on_run1784_s_ranges"),
    (83, "row_83_s_barracks_re_homes_when_its_city_is_taken_on_run1784_s_ranges"),
    (83, "row_83_s_biplane_and_row_48_s_javelins_leave_where_theirs_do_on_their_ranges"),
    (83, "row_83_s_bribed_riflemen_drop_their_dead_figure_from_the_world_on_run1784_s_ranges"),
    (83, "row_83_s_commando_keeps_its_sniper_on_the_dead_riflemen_s_captain_on_run1784_s_ranges"),
    (83, "row_83_s_computer_lists_a_caravan_by_its_ally_s_city_on_run1784_s_ranges"),
    (83, "row_83_s_flamethrower_burns_citizens_out_of_a_garrisoned_city_on_run1784_s_ranges"),
    (83, "row_83_s_site_that_goes_back_keeps_the_village_s_shared_tiles_on_run1784_s_ranges"),
    (83, "row_83_s_taj_mahal_site_keeps_its_hits_through_a_blow_on_run1784_s_ranges"),
    (83, "row_83_s_taken_city_assimilates_faster_by_its_owner_s_citizen_on_run1784_s_ranges"),
    (85, "row_85_s_refresh_prunes_the_member_its_sort_unpointed_on_run1751_s_ranges"),
    (86, "row_86_s_army_musters_off_its_dock_s_sea_region_on_run2466_s_ranges"),
    (86, "row_86_s_army_on_a_shared_index_claims_the_record_it_sends_home_on_run2466_s_ranges"),
    (86, "row_86_s_army_on_a_shared_index_walks_and_normalizes_the_record_on_run2466_s_ranges"),
    (88, "row_88_s_carrack_round_forgets_its_dead_target_where_it_sticks_on_run1846_s_ranges"),
    (88, "row_88_s_despot_pushed_onto_army_3_s_emptied_slot_moves_that_record_on_run1846_s_ranges"),
    (88, "row_88_s_fire_raft_sunk_in_its_own_work_repaints_its_disc_on_run1843_s_ranges"),
    (88, "row_88_s_general_comes_out_facing_its_heading_on_run1846_s_ranges"),
    (88, "row_88_s_riders_closed_aboard_leave_their_owner_above_the_market_on_run1846_s_ranges"),
    (88, "row_88_s_tower_seats_a_sixth_citizen_at_its_owners_garrison_level_on_run1846_s_ranges"),
    (90, "row_90_s_barge_turns_with_the_snap_on_run1738_s_ranges"),
    (93, "row_93_s_army_slides_by_the_taker_s_form_id_on_run1799_s_ranges"),
    (93, "row_93_s_bazooka_collides_with_a_wreck_at_its_corner_on_run1799_s_ranges"),
    (93, "row_93_s_blocked_follower_hands_its_enemy_to_the_group_on_run1799_s_ranges"),
    (93, "row_93_s_city_repair_beside_its_president_takes_the_long_clock_on_run1799_s_ranges"),
    (93, "row_93_s_dead_fort_keeps_its_region_s_count_on_run1799_s_ranges"),
    (93, "row_93_s_dead_missile_s_blow_costs_the_site_its_progress_on_run1799_s_ranges"),
    (93, "row_93_s_dead_squad_s_round_strikes_under_its_own_number_on_run1799_s_ranges"),
    (93, "row_93_s_decoy_tiger_tank_leaves_the_chain_at_its_death_on_run1799_s_ranges"),
    (93, "row_93_s_fighter_on_a_reused_number_inherits_its_held_z_on_run1799_s_ranges"),
    (93, "row_93_s_flak_dies_by_a_sniper_with_the_sabotage_s_death_on_run1799_s_ranges"),
    (93, "row_93_s_flak_rolls_the_reload_idle_on_its_order_s_target_on_run1799_s_ranges"),
    (93, "row_93_s_flamethrowers_hold_the_one_attack_their_search_finds_on_run1799_s_ranges"),
    (93, "row_93_s_followers_take_their_captain_s_head_attack_on_run1799_s_ranges"),
    (93, "row_93_s_hanging_gardens_close_walks_the_wonder_mark_down_on_run1799_s_ranges"),
    (93, "row_93_s_howitzer_fires_on_at_a_site_past_its_hit_points_on_run1799_s_ranges"),
    (93, "row_93_s_howitzer_takes_its_new_attack_with_an_empty_path_on_run1799_s_ranges"),
    (93, "row_93_s_howitzer_takes_the_unbuilt_city_mandatory_on_run1799_s_ranges"),
    (93, "row_93_s_infantry_takes_the_number_a_regrown_figure_freed_on_run1799_s_ranges"),
    (93, "row_93_s_kremlin_spy_gives_its_population_back_on_its_close_on_run1799_s_ranges"),
    (93, "row_93_s_launched_fighter_snaps_its_last_angle_on_run1799_s_ranges"),
    (93, "row_93_s_marchers_measure_their_overreach_to_their_order_s_target_on_run1799_s_ranges"),
    (93, "row_93_s_mg42_keeps_its_held_move_s_made_offset_on_run1799_s_ranges"),
    (93, "row_93_s_nation_state_costs_half_the_food_under_versailles_on_run1799_s_ranges"),
    (93, "row_93_s_new_library_takes_the_first_s_queue_on_run1799_s_ranges"),
    (93, "row_93_s_regrown_infantry_takes_the_captain_s_attrition_mark_on_run1799_s_ranges"),
    (93, "row_93_s_scholar_leaving_a_university_dirties_its_economy_on_run1799_s_ranges"),
    (93, "row_93_s_scholar_seated_on_its_university_paints_its_disc_on_run1799_s_ranges"),
    (93, "row_93_s_scout_car_at_the_map_s_edge_takes_no_soft_one_shot_on_run1799_s_ranges"),
    (93, "row_93_s_scout_car_fires_at_its_head_order_s_target_on_run1799_s_ranges"),
    (93, "row_93_s_siege_order_walks_its_point_on_run1799_s_ranges"),
    (93, "row_93_s_supply_wagon_stands_off_its_head_order_s_target_on_run1799_s_ranges"),
    (93, "row_93_s_volksgrenadiers_chase_their_head_order_s_target_on_run1799_s_ranges"),
    (93, "row_93_s_volksgrenadiers_heal_beside_their_president_on_run1799_s_ranges"),
    (94, "row_94_s_citizen_walks_near_the_building_it_was_gathered_onto_on_run2061"),
    (94, "row_94_s_oil_well_on_another_s_land_pays_by_its_tiles_on_15080"),
    (94, "row_94_s_round_chases_the_bomber_into_its_base_on_run2043"),
    (95, "row_95_s_ceo_dirties_its_economy_as_it_boards_its_freighter_on_run1770_s_ranges"),
    (95, "row_95_s_mlrs_bears_from_its_pivot_node_on_run1770_s_ranges"),
    (96, "row_96_s_bomber_breaks_a_tie_by_the_circle_walk"),
    (96, "row_96_s_caravan_with_no_partner_walks_to_the_next_city"),
    (96, "row_96_s_strafe_on_a_reused_number_is_cleared"),
    (96, "row_96_s_town_upgrade_remasks_its_footprint"),
    (97, "row_97_s_anti_air_round_leaves_from_the_stored_z_on_run2064"),
    (97, "row_97_s_builder_on_a_fallen_wonder_site_is_counted_on_run2042"),
    (97, "row_97_s_fighter_strafing_a_city_at_its_ceiling_flies_low_on_run2015"),
    (97, "row_97_s_flamethrower_staggers_off_a_dead_tank_s_slot_on_run2066"),
    (97, "row_97_s_nuke_leaves_its_crater_in_nuke_hits_on_run2050"),
    (97, "row_97_s_repairer_of_a_closed_tikal_finds_the_next_repair_on_run2055"),
    (97, "row_97_s_tikal_closed_restarts_the_border_pass_on_run2055"),
    (100, "row_100_s_assault_infantry_take_the_guard_turn_s_dest_angle_on_run1721_s_ranges"),
    (100, "row_100_s_caravan_crew_keep_guy_0_s_point_on_run1721_s_ranges"),
    (100, "row_100_s_jet_fighter_missile_walks_its_recycled_spline_on_run1721_s_ranges"),
    (100, "row_100_s_jet_fighter_turns_through_set_angle_at_its_airbase_on_run1721_s_ranges"),
    (100, "row_100_s_jet_fighter_walks_its_air_patrol_order_on_run1721_s_ranges"),
    (100, "row_100_s_jet_fighter_walks_its_strafe_order_on_run1721_s_ranges"),
    (100, "row_100_s_missile_walks_its_air_attack_ground_order_on_run1721_s_ranges"),
    (100, "row_100_s_nuke_strikes_its_citizens_in_find_units_order_on_run1721_s_ranges"),
    (100, "row_100_s_strategic_bomber_drops_its_slot_s_last_accuracy_on_run1721_s_ranges"),
    (103, "row_103_s_armored_scout_car_fires_from_its_turret_on_run1783_s_ranges"),
    (103, "row_103_s_army_record_keeps_its_role_when_a_squad_leaves_on_run1783_s_ranges"),
    (103, "row_103_s_caravan_road_is_laid_the_frame_after_the_budget_on_run1783_s_ranges"),
    (103, "row_103_s_president_clears_his_crew_by_their_cells_region_on_run1783_s_ranges"),
    (105, "row_105_s_ceo_carries_the_ceo_bit_from_its_set_type_on_run1752_s_ranges"),
    (105, "row_105_s_freighter_chains_its_riders_in_the_order_they_boarded_on_run1752_s_ranges"),
    (105, "row_105_s_pruned_oil_list_keeps_its_capacity_on_run1752_s_ranges"),
    (105, "row_105_s_pushed_unit_stays_listed_by_the_slot_it_left_on_run1752_s_ranges"),
    (105, "row_105_s_rider_to_sea_region_65_lands_in_reg_gatherers_on_run1752_s_ranges"),
    (106, "row_106_s_special_forces_attack_their_garrisoned_twin_on_1803"),
    (108, "row_108_s_probe_marks_the_farm_seen_before_it_attacks_on_run1849"),
    (110, "row_110_s_citizen_takes_the_civilian_heal_on_a_whole_unit_on_run1742_s_ranges"),
    (110, "row_110_s_guided_rounds_re_plan_to_the_citizen_s_figure_height_on_run1742_s_ranges"),
    (110, "row_110_s_losing_wonder_site_closes_without_the_unit_stats_bit_on_run1742_s_ranges"),
    (110, "row_110_s_rider_leaves_an_empty_block_where_it_boarded_on_run1742_s_ranges"),
    (110, "row_110_s_space_program_sees_every_enemy_building_in_the_danger_map_on_run1742_s_ranges"),
    (110, "row_110_s_special_forces_jam_the_tower_on_run1742_s_ranges"),
    (112, "row_112_s_a7v_names_the_wreck_above_its_neighbour_on_the_whole_chain_on_run2236"),
    (112, "row_112_s_airbase_skips_a_wonder_an_air_defense_gun_three_cells_off_guards_on_run2236"),
    (112, "row_112_s_bribed_decoy_s_round_strikes_5_122_on_run2236"),
    (113, "row_113_s_city_walks_its_caravan_links_in_the_order_they_were_made_on_run1802_s_ranges"),
    (117, "row_117_s_barge_lands_its_bowmen_on_its_queued_attack_on_run2016"),
    (120, "row_120_s_barge_is_born_with_form_zero_on_run1716_s_ranges"),
    (120, "row_120_s_mlrs_reads_cavarch_o_minus_two_on_run1716_s_ranges"),
    (120, "row_120_s_scout_lands_with_its_figure_s_last_on_its_point_on_run1716_s_ranges"),
    (123, "row_123_s_producer_lap_starts_past_the_base_on_run1785_s_ranges"),
    (128, "row_128_s_russian_age_fixes_the_borders_on_run1828_s_ranges"),
    (130, "row_130_s_computer_bomber_searches_round_itself_on_run1754_s_ranges"),
    (130, "row_130_s_helicopters_set_apart_keep_their_dest_angle_on_run1754_s_ranges"),
    (130, "row_130_s_kremlin_spy_carries_unit_masks2_0x400_on_run1754_s_ranges"),
    (130, "row_130_s_kremlin_spy_due_bit_is_in_the_leaders_flags_on_run1754_s_ranges"),
    (132, "row_132_s_army_3_5_does_not_charge_for_its_dead_mlrs_on_7745"),
    (132, "row_132_s_army_6_7_counts_and_stances_army_6_10_s_shared_group_on_5338"),
    (132, "row_132_s_citizen_6_36_leaves_the_oil_platform_aboard_a_new_freighter_on_3464"),
    (132, "row_132_s_elite_special_forces_0_0_casts_counterintelligence_on_3_122_on_4872"),
    (132, "row_132_s_missile_cruiser_4_140_launches_from_the_float_s_cell_on_3831"),
    (132, "row_132_s_senator_4_153_re_typed_the_president_stands_on_its_point_on_4328"),
    (132, "row_132_s_shipyard_5_2028_defers_its_ejection_under_the_mig_1_117_s_crash_on_3152"),
    (132, "row_132_s_who_5_takes_global_prosperity_s_caps_and_rates_on_7684"),
    (133, "row_133_s_aa_gun_bears_on_a_target_slot_off_the_map_on_run1797"),
    (133, "row_133_s_aa_unit_marks_the_special_forces_jamming_it_on_run1797_s_ranges"),
    (133, "row_133_s_army_is_not_hurried_by_citizens_on_run1797"),
    (133, "row_133_s_attack_helicopter_fires_from_its_pod_on_run1797_s_ranges"),
    (133, "row_133_s_bribed_bmp_keeps_its_own_node_flags_on_run1797"),
    (133, "row_133_s_bribed_infantry_keep_the_old_squad_s_marks_on_run1797"),
    (133, "row_133_s_building_fires_from_its_own_height_on_run1797"),
    (133, "row_133_s_burned_assault_infantry_lies_on_its_scorched_body_on_run1797"),
    (133, "row_133_s_captured_city_keeps_the_near_border_mark_on_run1797"),
    (133, "row_133_s_citizen_comes_out_at_the_ground_under_its_spot_on_run1797"),
    (133, "row_133_s_computer_calls_a_citizen_to_repair_its_capital_on_run1797_s_ranges"),
    (133, "row_133_s_computer_lists_no_bunker_in_its_attacked_capital_on_run1797_s_ranges"),
    (133, "row_133_s_computer_offers_no_nuke_at_an_enemy_researching_the_shield_on_run1797_s_ranges"),
    (133, "row_133_s_dead_farm_rolls_under_its_number_s_next_building_on_run1797"),
    (133, "row_133_s_flamethrower_drops_the_helicopter_its_attack_move_found_on_run1797"),
    (133, "row_133_s_general_bleeds_on_hostile_ground_on_run1797"),
    (133, "row_133_s_jet_fighter_banks_away_from_the_helicopter_under_its_nose_on_run1797"),
    (133, "row_133_s_merchant_is_not_kept_off_a_good_by_citizens_on_run1797"),
    (133, "row_133_s_mlrs_drops_its_chase_on_run1797_s_ranges"),
    (133, "row_133_s_new_city_sweeps_its_buildings_by_object_number_on_run1797_s_ranges"),
    (133, "row_133_s_new_heavy_tank_joins_army_1_on_run1797_s_ranges"),
    (133, "row_133_s_orphan_check_walks_its_sites_by_object_number_on_run1797_s_ranges"),
    (133, "row_133_s_redoubt_kills_with_the_explosive_death_on_run1797_s_ranges"),
    (133, "row_133_s_repair_recruit_walks_under_a_move_order_on_run1797_s_ranges"),
    (133, "row_133_s_rival_wonder_refund_takes_marble_s_tenth_on_run1797_s_ranges"),
    (133, "row_133_s_sam_flies_its_rockets_on_their_splines_on_run1797_s_ranges"),
    (133, "row_133_s_sam_rocket_strikes_its_own_capital_with_the_recapture_bonus_on_run1797_s_ranges"),
    (133, "row_133_s_sam_winds_and_turns_at_its_sighting_on_run1797_s_ranges"),
    (133, "row_133_s_spy_bribes_an_enemy_infantryman_from_its_army_s_turn_on_run1797"),
    (133, "row_133_s_spy_marks_itself_as_it_bribes_on_run1797"),
    (133, "row_133_s_temple_site_close_fixes_the_borders_on_run1797_s_ranges"),
    (133, "row_133_s_turret_rests_when_its_attack_move_drops_a_helicopter_on_run1797_s_ranges"),
    (133, "row_133_s_wonder_site_counts_a_rival_s_running_clock_on_run1797"),
    (136, "row_136_s_candidates_on_run1967"),
    (137, "row_137_s_raiding_follower_strikes_its_captain_s_site_down_on_run2017"),
    (140, "row_140_s_boarder_keeps_its_walk_s_last_z_on_run1725_s_ranges"),
    (140, "row_140_s_dutch_merchants_keep_their_cached_armour_on_run1725_s_ranges"),
    (140, "row_140_s_dutch_seat_starts_with_both_stats_bits_on_run1725_s_ranges"),
    (148, "row_148_s_aztec_slayer_marks_its_victim_on_run1836_s_ranges"),
    (2015, "row_2015_s_defeated_leaders_leave_their_queue_and_no_scout_ring_on_run2867_s_ranges"),
    (2019, "row_2019_s_army_counts_no_decoy_wagon_on_run2869_s_ranges"),
    (2020, "row_2020_s_fortress_is_spaced_from_a_defeated_leader_s_city_on_run2875_s_ranges"),
    (2020, "row_2020_s_offers_count_a_defeated_leader_s_units_on_run2870_s_ranges"),
    (2024, "row_2024_s_mlrs_aims_from_its_turret_on_run2890"),
    (2024, "row_2024_s_pieces_walk_to_a_fallen_city_as_a_group_on_run2927"),
    (2024, "row_2024_s_sam_turns_at_the_unit_born_into_its_target_s_number_on_run2938"),
    (2025, "row_2025_s_freighter_patrols_for_its_passenger_on_run2920_s_ranges"),
    (2026, "row_2026_s_armed_caravan_aims_from_its_turret_on_run2892"),
    (2026, "row_2026_s_armed_caravan_fires_on_the_march_from_its_turret_on_run2899"),
    (2026, "row_2026_s_escort_is_laid_out_with_the_leader_s_guards_on_run2912"),
    (2027, "row_2027_s_armed_caravan_aims_from_its_turret_on_run2893"),
    (2027, "row_2027_s_armed_caravan_fires_on_the_march_from_its_turret_on_run2901"),
    (2027, "row_2027_s_attack_helicopter_lets_a_helicopter_pass_on_run2926"),
    (2027, "row_2027_s_caravan_is_refused_an_unfinished_far_end_on_run2913"),
    (2027, "row_2027_s_helicopter_closes_on_the_spot_ahead_of_it_on_run2921"),
    (2028, "row_2028_s_age_copies_its_planes_heights_on_run2900"),
    (2028, "row_2028_s_armed_caravan_aims_from_its_turret_on_run2894"),
    (2028, "row_2028_s_armed_caravan_fires_on_the_march_from_its_turret_on_run2900"),
    (2028, "row_2028_s_jet_fighter_brings_the_jet_fighter_bomber"),
    (2029, "row_2029_s_age_climbs_its_helicopters_on_run2914"),
    (2029, "row_2029_s_armed_caravan_aims_from_its_turret_on_run2895"),
    (2029, "row_2029_s_armed_caravan_makes_no_round_from_its_hull_on_run2902"),
    (2029, "row_2029_s_dead_dock_stays_on_its_region_s_count_on_run2916"),
    (2029, "row_2029_s_helicopter_lets_an_attack_helicopter_pass_on_run2923"),
    (2029, "row_2029_s_jet_fighter_brings_the_jet_fighter_bomber"),
    (2030, "row_2030_s_caravan_is_refused_a_second_route_on_run2917"),
    (2031, "row_2031_s_industrial_script_counts_shipyards_on_run2898"),
    (2032, "row_2032_s_airbases_each_take_a_bomber_with_the_modern_age_on_run2942"),
    (2032, "row_2032_s_merchant_is_redrawn_when_its_pack_is_killed_on_run2949_s_ranges"),
    (2033, "row_2033_s_detour_reads_its_order_s_signed_offset_on_run2943_s_ranges"),
    (2034, "row_2034_s_setup_citizen_keeps_its_birth_point_on_run2948_s_ranges"),
    (2036, "row_2036_s_far_city_is_marked_with_its_own_index_on_run2950_s_ranges"),
    (2036, "row_2036_s_nineteen_citizens_stand_where_the_original_s_do_on_run2945_s_ranges"),
    (2037, "row_2037_s_army_relieves_the_original_s_city_on_run2953_s_ranges"),
    (2037, "row_2037_s_follower_walks_on_to_its_last_path_s_goal_on_run2951_s_ranges"),
    (2039, "row_2039_s_eject_all_writes_its_group_s_form_on_run2952_s_ranges"),
    (2039, "row_2039_s_upgraded_submarine_is_no_detector_on_run2947_s_ranges"),
    (2040, "row_2040_s_census_keeps_the_ally_s_bit_on_run2962_s_ranges"),
    (2041, "row_2041_s_fighter_strikes_the_ground_on_run2968_s_ranges"),
    (2042, "row_2042_s_caravan_is_refused_its_own_city_on_run2970_s_ranges"),
    (2042, "row_2042_s_strangers_are_wanted_at_war_on_run2963_s_ranges"),
    (2043, "row_2043_s_empires_stand_on_the_original_s_cells_on_run2964_s_ranges"),
    (2043, "row_2043_s_teammates_make_peace_with_a_neutral_on_run2969_s_ranges"),
    (2044, "row_2044_s_fighter_takes_a_bribed_figure_s_height_on_run2965_s_ranges"),
    (2045, "row_2045_s_lost_capital_offers_no_oil_well_on_run2966_s_ranges"),
    (2045, "row_2045_s_statue_takes_its_owner_s_upgrades_on_run2966_s_ranges"),
    (2046, "row_2046_s_statue_takes_its_owner_s_upgrades_on_run2967_s_ranges"),
    (2048, "row_2048_s_citizen_is_given_its_gather_back_on_run2982_s_ranges"),
    (2048, "row_2048_s_militia_searches_by_its_stance_byte_on_run2986_s_ranges"),
    (2049, "row_2049_s_march_is_given_again_over_a_dead_leader_on_run2993_s_ranges"),
    (2049, "row_2049_s_militia_attacks_by_its_stance_byte_on_run2987_s_ranges"),
    (2050, "row_2050_s_caravan_loses_the_route_inserted_over_on_run2981_s_ranges"),
    (2051, "row_2051_s_caravan_loses_the_route_inserted_over_on_run2980_s_ranges"),
    (2052, "row_2052_s_purse_is_raised_on_run2983_s_ranges"),
    (2052, "row_2052_s_to_arms_on_a_merchant_is_refused_on_run2988_s_ranges"),
    (2053, "row_2053_s_purse_is_emptied_on_run2984_s_ranges"),
    (2054, "row_2054_s_dutch_merchant_walks_to_its_city_on_run2991_s_ranges"),
    (2054, "row_2054_s_next_patrol_keeps_its_order_s_size_on_run2989_s_ranges"),
    (2054, "row_2054_s_shifted_patrol_appends_its_point_on_run2985_s_ranges"),
    (2055, "row_2055_s_merchant_walks_to_its_city_on_run2994_s_ranges"),
    (2055, "row_2055_s_next_patrol_keeps_its_order_s_size_on_run2990_s_ranges"),
    (2055, "row_2055_s_strafe_is_leashed_on_run2992_s_ranges"),
    (2056, "row_2056_s_computer_turns_on_the_leader_on_run3006_s_ranges"),
    (2058, "row_2058_s_broken_alliance_empties_the_capital_on_run3004_s_ranges"),
    (2059, "row_2059_s_birth_behind_an_ally_keeps_his_who_on_run3003_s_ranges"),
    (2061, "row_2061_s_general_abroad_keeps_its_march_on_run3005_s_ranges"),
    (2062, "row_2062_s_razed_city_takes_no_farm_on_run3007_s_ranges"),
    (2066, "row_2066_s_captor_makes_a_trainer_again_as_its_newest_on_run3016_s_ranges"),
    (2066, "row_2066_s_merchant_killed_as_it_packs_leaves_its_square_on_run3023_s_ranges"),
    (2070, "row_2070_s_five_trainers_come_over_a_tier_up_on_run3021_s_ranges"),
    (2071, "row_2071_s_six_trainers_come_over_a_tier_up_on_run3022_s_ranges"),
    (2072, "row_2072_s_patrol_takes_a_ninth_point_on_run3046_s_ranges"),
    (2073, "row_2073_s_plane_takes_a_ninth_point_on_run3050_s_ranges"),
    (2074, "row_2074_s_spy_keeps_its_march_on_run3047_s_ranges"),
    (2075, "row_2075_s_spy_keeps_its_march_on_run3051_s_ranges"),
    (2076, "row_2076_s_cap_stands_where_military_fell_on_run3048_s_ranges"),
    (2077, "row_2077_s_transports_go_with_science_on_run3052_s_ranges"),
    (2078, "row_2078_s_razed_library_leaves_its_count_on_run3049_s_ranges"),
    (2079, "row_2079_s_farm_in_a_taken_city_stands_longer_on_run3053_s_ranges"),
    (2079, "row_2079_s_re_typed_car_takes_its_own_turn_on_run3054_s_ranges"),
    (2080, "row_2080_s_recall_at_a_number_taken_again_on_run3063_s_ranges"),
    (2081, "row_2081_s_recall_at_a_number_taken_again_on_run3064_s_ranges"),
    (2082, "row_2082_s_soldiers_carry_the_moves_last_byte_on_run3065_s_ranges"),
    (2083, "row_2083_s_orders_carry_the_moves_last_byte_on_run3066_s_ranges"),
    (2084, "row_2084_s_soldier_steps_aside_on_run3067_s_ranges"),
    (2085, "row_2085_s_citizen_steps_aside_on_run3068_s_ranges"),
    (2086, "row_2086_s_spaniard_loses_the_map_on_run3069_s_ranges"),
    (2087, "row_2087_s_spaniard_loses_the_map_on_run3070_s_ranges"),
];

/// Every source under `diff/`, by its path from there.
pub(crate) fn sources() -> BTreeMap<String, String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/diff");
    let mut dirs = vec![root.clone()];
    let mut out = BTreeMap::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("src/diff") {
            let path = entry.expect("src/diff").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let name = path.strip_prefix(&root).expect("under diff/");
                let text = std::fs::read_to_string(&path).expect("a source");
                out.insert(name.display().to_string(), text);
            }
        }
    }
    out
}

/// The row a leaf's name says: `row_<N>_s_…`.
fn row_of(name: &str) -> Option<usize> {
    name.strip_prefix("row_")?.split_once("_s_")?.0.parse().ok()
}

/// The leaf a source's line declares: `fn row_<N>_s_…`, whatever its `pub`.
fn declared(line: &str) -> Option<(usize, &str)> {
    let (before, rest) = line.split_once("fn ")?;
    let before = before.trim();
    let name = rest
        .split(|c: char| c != '_' && !c.is_alphanumeric())
        .next()?;
    (before.is_empty() || before.starts_with("pub")).then_some((row_of(name)?, name))
}

/// The row of the leaf a line of [`LEAVES`] names: `(<N>, "row_<N>_s_…"),`.
fn entered(line: &str) -> Option<usize> {
    let (_, name) = line.trim_start().strip_prefix('(')?.split_once('"')?;
    row_of(name)
}

/// The row whose leaves stand under this line: `// row <N>'s leaves`. A bare
/// `// row <N>` is a battery's table's comment already.
fn marked(line: &str) -> Option<usize> {
    let row = line.trim().strip_prefix("// row ")?;
    row.strip_suffix("'s leaves")?.parse().ok()
}

/// What is wrong between a table of leaves and the sources, each said under
/// its kind. `late` is every row of the batteries past the forty-sixth.
///
/// - `absent`: the table names a leaf no source declares;
/// - `doubled`: a leaf the table names twice, or two functions of one name;
/// - `misplaced`: a leaf named for one row under another's, in the table or
///   under a row's line here; a late row's in `held_out.rs`;
/// - `unregistered`: a leaf a source declares and the table does not name;
/// - `unlaid`: a late row without its two lines here.
pub(crate) fn faults(
    leaves: &[(usize, &str)],
    sources: &BTreeMap<String, String>,
    late: &[usize],
) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut stands: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (file, text) in sources {
        for (row, name) in text.lines().filter_map(declared) {
            stands.entry(name).or_default().push(file);
            if file == "held_out.rs" && late.contains(&row) {
                wrong.push(format!(
                    "misplaced: `{name}` stands in held_out.rs, where every lane appends: a \
                     leaf of a battery past the forty-sixth stands in held_leaves.rs, under \
                     `// row {row}'s leaves`"
                ));
            }
        }
    }
    let mut named = BTreeSet::new();
    for &(row, name) in leaves {
        if !named.insert(name) {
            wrong.push(format!("doubled: the table names `{name}` twice"));
        } else if !stands.contains_key(name) {
            wrong.push(format!("absent: no source under diff/ declares `{name}`"));
        }
        if row_of(name) != Some(row) {
            wrong.push(format!("misplaced: the table has `{name}` under row {row}"));
        }
    }
    for (name, files) in &stands {
        if files.len() > 1 {
            wrong.push(format!("doubled: `{name}` is declared in {files:?}"));
        }
        if !named.contains(name) {
            wrong.push(format!(
                "unregistered: {} declares `{name}` and LEAVES in held_leaves.rs does not name it",
                files[0]
            ));
        }
    }
    let here = sources.get("held_leaves.rs").map_or("", String::as_str);
    let laid: Vec<usize> = here.lines().filter_map(marked).collect();
    if laid != [late, late].concat() {
        wrong.push(format!(
            "unlaid: held_leaves.rs has the lines `// row <N>'s leaves` of {laid:?}, and the rows \
             past the forty-sixth are {late:?}: one a row, in order, at the end of LEAVES and \
             again at the end of `tests`, laid at the declaration"
        ));
    }
    let mut under = None;
    for line in here.lines() {
        under = marked(line).or(under);
        let leaf = declared(line).map(|l| l.0).or_else(|| entered(line));
        if let Some(row) = leaf.filter(|row| late.contains(row) && under != Some(*row)) {
            wrong.push(format!(
                "misplaced: a leaf of row {row} stands off its line `// row {row}'s leaves` in \
                 held_leaves.rs"
            ));
        }
    }
    wrong
}

/// The leaf tests of the batteries past the forty-sixth, each under its row's
/// line; a leaf calls `super::super::held_out::tests::window_agrees`, or walks
/// its ranges take itself.
mod tests {}
