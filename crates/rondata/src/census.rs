//! The census by layer, and the board's number: the simulation layer's
//! backed share (item 1467; DECISIONS 63 (iv), the sweep lane's score).
//!
//! `tools/census.py --layers` files every function the Ghidra export lists
//! under a layer — simulation, AI, engine, interface or unknown — by its
//! PDB source path, and marks it **backed** when a document's coverage
//! section cites it in a diff-backed span or a sweep `#[test]` in
//! `crates/sim` or `diff/pivot_tables/` (one that runs the original under the
//! emulator, or reads the table it wrote) names it.
//! The rule and what it cannot count are the tool's docstring.
//!
//! This module pins the number, as [`crate::blind`] pins the blind list:
//! a document's new coverage citation, or a new sweep, moves it, and the
//! landing that moves it re-pins it here and says so; the handoff's
//! `Census:` line is read against the same two constants
//! (`diff::floors`). The export, the PDB and `llvm-pdbutil` live outside
//! the repo; a machine without them skips and says so.

/// Simulation-layer functions a coverage section's diff or a sweep backs (item 2117: 566 -> 571,
/// `docs/GOLDEN.md` §77.1 — `think_attack`, `add_to_army`, `get_unit`, `go_to_unit`, `go_to`; item
/// 2129: 571 -> 581, the sweep's fifty-first batch; item 2149: 581 -> 591, the fifty-second; item
/// 2131: 591 -> 602, `docs/GOLDEN.md` §78.1 — `get_final_loc`, `get_loc_to`, `action_move_near`,
/// `action_move_to`, `process_move_to`, `compute_form`, `add_group_move_order`, and chapter twelve's
/// follow line, `process_follow`, `action_follow`, `add_follow_order`, `do_follow`; item 2160: 602 -> 612, the sweep's
/// fifty-third batch; item 2170: 612 -> 622, the fifty-fourth; item 2181: 622 -> 632, the
/// fifty-fifth; item 2165: 632 -> 639, `docs/GOLDEN.md` §79.1 — `Unit::init`'s Bark arm,
/// `set_stance`, `fight`'s re-search, `issue_stance`, `process_stance`, `action_stance`,
/// `get_stance_option`, `get_stance_type`; item 2187: 639 -> 649, the sweep's fifty-sixth batch; item
/// 2200: 649 -> 659, a second sweep lane's ten with a port consumer; item 2211: 659 -> 669, the
/// sweep's fifty-seventh batch; item 2205: 669 -> 670, `compare_target`, by golden chapter sixty-four's
/// sea arm, `docs/GOLDEN.md` §80.1; item 2223: 670 -> 680, the sweep's fifty-eighth batch; item 2217:
/// 680 -> 690, the second sweep lane's ten with a port consumer; item 2241: 690 -> 700, the sweep's
/// fifty-ninth batch; item 2253: 700 -> 710, the sweep's sixtieth batch; item 2247: 710 -> 720, the second
/// sweep lane's next ten, the territory family through `obj --sparse`; item 2235: 720 -> 721,
/// `UnitData::get_action`, by the city alarm's worker arm, `docs/GOLDEN.md` §81.1; item 2271: 721 ->
/// 731, the sweep's sixty-first batch, the backups and restores through `obj --ptrarg-null`; item
/// 2276: 731 -> 741, the second sweep lane's ten, the squad and city chains through `obj --link`; item
/// 2281: 741 -> 751, the sweep's sixty-second batch, seven of its ten through `obj --record`; item
/// 2298: 751 -> 761, the sweep's sixty-third batch, the unbuilt lists, the speed and the spells;
/// item 2287: 761 -> 771, the second sweep lane's ten with a port consumer, five through `obj --record`;
/// item 2309: 771 -> 782, the sweep's sixty-fourth batch, the leaders-table walks through `obj --record IDX@S`;
/// item 2325: 782 -> 793, the sweep's sixty-fifth batch, eleven, `get_inside`'s out-pointer through
/// `obj --outarg` and `memcpy` through `--stub-cdecl`;
/// item 2314: 793 -> 803, the second sweep lane's ten with a port consumer, four through `obj --rows N`;
/// item 2336: 803 -> 813, the sweep's sixty-sixth batch, a `bool`'s low byte through `obj --ret al` and
/// `timeGetTime` through `--stub iat`;
/// item 2331: 813 -> 815, chapter sixty-seven's coverage, `train_time` and `get_cost` diff-backed by run845;
/// item 2346: 815 -> 825, the sweep's sixty-seventh batch, `edx` beside `ecx` through `obj --edx`, a table
/// index through `--tame`, a container emptied through `--stub-write`;
/// item 2341: 825 -> 835, the second sweep lane's next ten with a port consumer, the order adders and the
/// gaia walks, five through `obj --record-order`;
/// item 2362: 835 -> 845, the sweep's sixty-eighth batch, eight `vtordisp` thunks through `fwd`'s
/// `vtordisp` token, `set_shooter_vis` and `issue_unqueue`;
/// item 2374: 845 -> 873, the sweep's sixty-ninth batch, the twenty-eight `vtordisp` thunks left, one `fwd`
/// line each, the band empty on `census.py --unbacked`;
/// item 2357: 873 -> 874, chapter sixty-eight's coverage, `get_military_level_slow` diff-backed by run852;
/// item 2379: 874 -> 884, the sweep's seventieth batch, ten `CommandManager::issue_*` whose command
/// bytes `obj --deref` reads at the call;
/// item 2368: 884 -> 894, the second sweep lane's ten with a port consumer, `Caravan::trade_value`'s eight
/// windows among them, on `--regen`'s kept port block and `--seq`'s terminator;
/// item 2395: 894 -> 904, the sweep's seventy-first batch, ten `issue_*` issuers left after 2379
/// (`CommandManager` six, `GroupOut` four), re-pinned by the commander at booking;
/// item 2400: 904 -> 916, the port-consumer sweep's eleven on `--record-edx`, `--ring` and `--ecx-answer`,
/// `compute_trade` and `kill_group_move` regenerated without hand edits;
/// item 2421: 916 -> 926, the sweep's seventy-second batch, ten `GroupOut::issue_*`, seven of them
/// forwarders written as hand `--port`s;
/// item 2443: 926 -> 936, the sweep's seventy-third batch, eight `GroupOut` and two `CommandManager`
/// issuers, `--fwd-gate` built and most of the list `issue_halt`'s shape after all;
/// item 2454: 936 -> 946, the sweep's seventy-fourth batch, ten issuers on the new `--cmd-gate`,
/// `issue_camera`'s truncation ported as integers;
/// item 2464: 946 -> 956, the sweep's seventy-fifth batch, the `this+OFF` token and ten `CommandManager`
/// issuers, six on `--cmd-gate` and four hand `--port`s reading an object argument;
/// item 2469: 956 -> 963, the sweep's seventy-sixth batch, `--cmd-obj` built (the three object-argument
/// issuers regenerated from it) and seven group-first issuers on `--cmd-gate`;
/// item 2481: 963 -> 965, the sweep's seventy-seventh batch, three of ten, `--cmd-byte` built and three
/// group-first issuers on `--cmd-gate`, the rest of the list read and not the shape;
/// item 2486: 965 -> 974, the sweep's seventy-eighth batch, `--cmd-seh` built and the treaty family's seven
/// on it, `_chat_set` and `_player_speed` by hand on existing flags;
/// item 2495: 974 -> 984, the sweep's seventy-ninth batch, `--chain` built and `PathFinder`'s four
/// forwarders on it, `issue_cannon_time`'s by-value `String` arm and five more, ten of ten;
/// item 2507: 984 -> 994, the sweep's eightieth batch, `mix`'s `stale` token and the three `walk_data` on it,
/// `TurnControl`'s three issuers, two `PathFinder` forwarders and `MapFairness`'s two, ten of ten;
/// item 2513: 994 -> 997, the sweep's eighty-first batch, `--deref`'s call-time cell read and the three `find_*`
/// regenerated on it, `Border::build_border`, `find_global_render_z` and `air_alt_speed`, three of ten;
/// item 2537: 997 -> 1003, the sweep's eighty-second batch, `obj --ret xmm0` and `GuyData`'s five render getters
/// and `get_game_fps_average` on it, six of ten;
/// item 2547: 1003 -> 1013, the sweep's eighty-third batch, `mix --gate-this` and `--vbase` and ten `walk_data`s on
/// them — `Army`, six orders, `Land`, `Groups`, `DeathObjData` — ten of ten;
/// item 2562: 1013 -> 1023, the sweep's eighty-fourth batch, `--gate-this OFF:MASK` and `--len-at` and seven order
/// `walk_data`s, `Player`, `CommandPackage` and `Caravan` on them, ten of ten;
/// item 2567: 1023 -> 1033, the sweep's eighty-fifth batch, `stale` on any step and three `walk_data`s on it, two
/// `walk_rules_data` and five `get_name`, ten of ten;
/// item 2583: 1033 -> 1036, the sweep's eighty-sixth batch, `mix --gate-ne`, `--ret-arg` and `--gate-bare`, and
/// `Rivers::walk_data` and two `get_name`s on them, three new and five regenerated;
/// item 2588: 1036 -> 1046, the sweep's eighty-seventh batch, `mix` `rec` and `--store`, `Constants` and `Dock`
/// `walk_data` on them, five empty-body voids and three `obj`s, ten of ten;
/// item 2593: 1046 -> 1052, the sweep's eighty-eighth batch, `mix --elems` and the `g` tokens, `Types` and
/// `TerrainList` `walk_data` on them and four more, six new;
/// item 2604: 1052 -> 1059, the sweep's eighty-ninth batch, `obj --ret arg:N`, five inlined-`String` `get_name`s
/// and `Doober::find_x_pos`/`find_y_pos` on it, seven new;
/// item 2615: 1059 -> 1060, the sweep's ninetieth batch, `obj --jump` and `Setup::get_starting_citizens` on it;
/// item 2621: 1060 -> 1063, the sweep's ninety-first batch, `obj --table`, `WorldData::get_bottom`,
/// `UnitData::is_corner` and `SubObjectData::play_sound`;
/// item 2633: 1063 -> 1068, the sweep's ninety-second batch, `--answer-win` a call, `is_gathering`, `is_seen`,
/// `Guy::update_z`, `BorderNodes::find` and `is_here`;
/// item 2644: 1068 -> 1074, the sweep's ninety-third batch, `--deref` with a written-byte mask, `issue_come_out`,
/// `action_hotkey`, `default_setting`, `add_to_openlist`, `sort_objects` and `Map::set_file`;
/// item 2655: 1074 -> 1083, the sweep's ninety-fourth batch, nine harvested on the built shapes, no generator change;
/// item 2672: 1083 -> 1087, the sweep's ninety-fifth batch, `fwd --record-order` and `walk --count-only`, three
/// `walk_rules_data`s and `Tribe::walk_data`;
/// item 2688: 1087 -> 1094, the sweep's ninety-seventh batch, `mix --stale-col`, `--vbase2` and `--bit-at`, the six
/// two-displacement order `walk_data`s and `City::walk_data`;
/// item 2698: 1094 -> 1095, the sweep's ninety-eighth batch, `mix --elems count:`, `BuildQueue::walk_data`;
/// item 2683: 1095 -> 1104, the sweep's ninety-sixth batch, ten harvested on the built shapes, no generator change;
/// item 2709: 1104 -> 1107, the sweep's ninety-ninth batch, `--gtab`, `inside_bottom`, `has_damage` and `equals_group`;
/// item 2714: 1107 -> 1110, the sweep's hundredth batch, three harvested on the built shapes, no generator change;
/// item 2749: 1110 -> 1115, the sweep's hundred-and-fourth batch, slot ED's four and `verify_gather_tiles`,
/// `--stub-write … dec`;
/// item 2743: 1115 -> 1125, the sweep's hundred-and-third batch, ten harvested on the built shapes, no generator change;
/// item 2768: 1125 -> 1129, the sweep's hundred-and-fifth batch, four `GroupData` list sweeps;
/// item 2774: 1129 -> 1140, the sweep's hundred-and-sixth batch, ten harvested on the built shapes, no generator
/// change).
/// the thirty-eighth pass: 1233 -> 1224, nine functions that were backed only by a chunk whose script stubbed
/// them (`// Map::point (stub 0) answers …` in a port's comment); `census.py`'s `sweep_backed` now subtracts a
/// script's hooked callees, so a function a sweep answers for is never counted as one it ran.
/// item 2863: 1224 -> 1229, the sweep's hundred-and-nineteenth batch, `--answer-by` built (a stub that answers by
/// `ecx`) for `is_disbanding` and `get_building`, and three more.
/// item 2877: 1229 -> 1238, the sweep's hundred-and-twentieth batch, nine harvested on the built shapes (its
/// `Group::kill_next_order` dropped for 2863's at the merge).
/// item 2893: 1238 -> 1247, the sweep's hundred-and-twenty-second batch, nine harvested on the built shapes.
/// item 2900: 1247 -> 1252 on the merged tree, the sweep's hundred-and-twenty-third batch, `--vtat-keep`,
/// `--link-hi` and `--place-null K:WIN+OFF=V` built, four swept on them.
/// item 2910: 1252 -> 1260 on the merged tree, the sweep's hundred-and-twenty-fourth batch, eight harvested
/// (its two copies of 2900's functions dropped at the merge).
/// item 2959: 1319 -> 1329 on the merged tree, the sweep's hundred-and-thirtieth batch, ten `CommandPackage::process_*`
/// bodies that are not the three shapes (a table field before the action, a virtual slot, the objects table by owner).
/// item 2966: 1329 -> 1339 on the merged tree, the sweep's hundred-and-thirty-first batch, ten harvested
/// (`Unit::execute_events`, `do_idle`, `Supplies::find_supply`, `WorldData::was_seen_wcoord` and six more).
/// item 2990: 1339 -> 1349 on the merged tree, the sweep's hundred-and-thirty-second batch, ten more
/// `CommandPackage::process_*` bodies (`board_ship`, `siege_attack`, `attack`, `build`, `move_near` and five more).
/// item 3004: 1349 -> 1359 on the merged tree, the sweep's hundred-and-thirty-third batch, ten harvested
/// (`Balance::lookup_absolute_name`, `CityData::count_farms`, `BuildData::get_queue` and seven more).
/// item 3014: 1359 -> 1369 on the merged tree, the sweep's hundred-and-thirty-fourth batch, ten more
/// `CommandPackage::process_*` bodies (`ping`, `sell`, `trade`, `quit`, `speed_set` and five more).
/// item 3008: 1369 -> 1379 on the merged tree, the sweep's hundred-and-thirty-fifth batch, ten world and table bodies
/// (`Borders::check_border_blocked`, `Map::is_near_ocean`, `Map::land_dist` and seven more).
/// item 3024: 1379 -> 1389 on the merged tree, the sweep's hundred-and-thirty-sixth batch, ten type and group bodies
/// (`Region::walk_data`, `TypeData::count_discovered`, `ObjectData::get_inside` and seven more).
/// item 3038: 1389 -> 1399 on the merged tree, the sweep's hundred-and-thirty-seventh batch, ten world and map bodies
/// (`Doober::remove_hold_doobers`, `World::set_seen2`, `Fractal::get_height` and seven more).
/// item 3030: 1399 -> 1407 on the merged tree, the sweep's hundred-and-thirty-eighth batch, eight shapes
/// (`CommandPackage::process_rename_city`, `Tribes::find`, `Object::poor_target`, `Wall::swap_team` and four more).
/// item 3044: 1407 -> 1418 on the merged tree, the sweep's hundred-and-thirty-ninth batch, eleven unit and border bodies
/// (`Armies::process_all`, `Borders::process_all`, `Unit::update_z` and eight more).
/// item 3064: 1418 -> 1429 on the merged tree, the sweep's hundred-and-fortieth batch, eleven order-adders, clocks and records
/// (`Unit::add_board_order`, `TurnControl::check_new_frame_solo`, `World::set_edge_flags` and eight more).
/// item 3058: 1429 -> 1434 on the merged tree, the sweep's hundred-and-forty-first batch, five shapes
/// (`Unit::update_armor`, `Build::swap_team`, `SubObject::swap_team`, `AmmoData::walk_data`, `Game::walk_data`;
/// `TurnControl::end_cannon_time` and `Tribes::find`'s import arm beside them).
/// item 3049: 1434 -> 1444 on the merged tree, the sweep's hundred-and-forty-second batch, ten small bodies
/// (`Border::rebuild_visible_list`, `Roads::generate`, `Doober::remove_doobers` and seven more).
/// item 3120: 1450 -> 1454 on the merged tree, the shape lane's four parked shapes
/// (`ObjectData::num_aircraft_here`, `ObjectTypeData::get_wonder_value`, `ObjectsData::find_dock`, `Caravans::new_danger`).
/// item 3134: 1454 -> 1459 on the merged tree, the shape lane's seventh batch
/// (`ObjectsData::find_town_at`, `ObjectsData::find_good_at`, `Build::process_ejection`, `Unit::cavarch_fight`, `Army::send_here`).
/// item 3182: 1469 -> 1471 on the merged tree, the shape lane's tenth batch
/// (`Unit::check_idle`, `ObjectData::is_in_range@006486b0`).
/// item 3200: 1471 -> 1477 on the merged tree, the shape lane's eleventh batch (`Ammo::check_hit`,
/// `Ammo::hit_target`, `Group::action_buildmask`, `Unit::add_build_order`, `World::compute_all_territory`,
/// `Army::release_mustering`).
/// item 3219: 1477 -> 1483 on the merged tree, the shape lane's twelfth batch (`Army::use_scouts`,
/// `Army::use_spies`, `City::count_gather_slots`, `Unit::add_repair_order`, `Unit::find_repair_spot`,
/// `Unit::build_done`).
/// item 3234: 1483 -> 1489 on the merged tree, the shape lane's thirteenth batch (`Armies::find_local_army`,
/// `Wall::check_ever_seen`, `Unit::find_new_bomber_target`, `Unit::do_patrol`, `Unit::add_trade_order`,
/// `Unit::same_damage`).
/// item 3229: 1489 -> 1494 on the merged tree, the nations seat's shape batch (`Caster::process_spells`,
/// `Guy::update_gpiece`, `Unit::find_garrison_build`, `Group::is_attacking_near`,
/// `ObjectsData::find_building_placed_at`).
/// item 3238: 1494 -> 1500 on the merged tree, the shape lane's fourteenth batch
/// (`PathFinderData::valid_roadcoord`, `ObjectsData::find_unit_ordered_with_radius`, `Build::find_gather_tiles`,
/// `Army::do_marching`, `Unit::end_trade_route`, `Unit::add_cast_order`).
/// item 3239: 1500 -> 1506 on the merged tree, the nations seat's third shape batch
/// (`Roads::scan_and_kill_stray_roads`, `Army::engagement`, `Unit::go_inside`, `BuildTypeData::snap_center`,
/// `ObjectsData::find_any_building_at`, `Unit::find_goody_box`).
/// item 3250: 1506 -> 1512 on the merged tree, the shape lane's fifteenth batch (`UnitTypeData::can_garrison`,
/// `Group::target_opportunity`, `Unit::find_new_air_target`, `Build::add_to_city`, `Army::do_forming`,
/// `Unit::think_peasant`).
/// item 3259: 1512 -> 1518 on the merged tree, the nations seat's fourth shape batch (`Animal::think_farm_animal`,
/// `ObjectData::has_nuke`, `Army::do_transporting`, `BuildTypeData::blocked_site`, `Animal::think_bird`,
/// `Army::march_to_target`).
/// item 3268: 1518 -> 1525 on the merged tree, the nations seat's fifth shape batch (`Build::remove_from_city`,
/// `ObjectsData::find_unit_with_radius`, `Object::update_seen`, `Unit::ungroup_move_order`, `Unit::add_gather_order`,
/// `Roads::redo_changed_roads`), and one layout-backed function besides.
/// item 3272: 1525 -> 1531 on the merged tree, the nations seat's sixth shape batch (`City::check_upgrade`,
/// `World::gather_at`, `Build::add_gather_point`, `Unit::bank_aircraft`, `TechType::is_ultimate_preq`,
/// `ObjectData::valid_target_const`).
/// item 3261: 1531 -> 1537 on the merged tree, the shape lane's sixteenth batch (`TypeData::get_preq`,
/// `Group::action_eject_all`, `Guy::set_all_pivots`, `BuildData::construct_time`, `Objects::find_ordered_collision`,
/// `BuildTypeData::is_dock_tile`).
/// item 3281: 1537 -> 1540 on the merged tree, the nations seat's seventh shape batch, three of six
/// (`Unit::think_carry`, `Farms::add`, `Army::find_besieged_city`).
/// item 3289: 1540 -> 1546 on the merged tree, the nations seat's eighth shape batch (`Unit::find_melee_pos`,
/// `Wall::do_construct`, `Unit::do_attack_ground`, `Unit::set_new_location`, `CollCheck::collide_here`,
/// `Unit::do_air_patrol`).
/// item 3282: 1546 -> 1549 on the merged tree, the shape lane's seventeenth batch, three of six (`Build::finished`,
/// `Object::fire_ammo`, `Unit::think_fish`).
/// item 3295: 1549 -> 1555 on the merged tree, the nations seat's ninth shape batch (`ObjectsData::find_building_at`,
/// `Build::start`, `City::assimilate`, `UnitType::find_nearby_spot`, `Unit::explore_goody`, `Unit::do_build`).
/// item 3304: 1555 -> 1561 on the merged tree, the nations seat's tenth shape batch (`Wall::update_local_seen`,
/// `Build::new_library`, `Unit::do_attack`, `Unit::detect_boat_collision`, `Unit::check_target_path`,
/// `City::find_buildings`).
/// item 3320: 1561 -> 1566 on the merged tree, the nations seat's eleventh shape batch, five of six
/// (`SpellType::cast_ambush`, `Unit::find_gather_spot`, `Objects::add_flock`, `Unit::do_air_physics`,
/// `SpellType::cast_create_decoy`).
/// item 3330: 1566 -> 1572 on the merged tree, the nations seat's twelfth shape batch, all six
/// (`Group::action_queue_up`, `UnitData::calc_gather`, `Unit::think_spellcaster`, `TechType::compute_ai_values`,
/// `SpellType::cast_transport`, `Unit::go_around_building`).
/// item 3337: 1572 -> 1576 on the merged tree, the nations seat's thirteenth shape batch, four of six
/// (`Object::replace_hotunit`, `ObjectsData::find`, `World::reveal_fog`, `PathFinder::find_tpath`).
/// item 3339: 1576 -> 1580 on the merged tree, the nations seat's fourteenth shape batch, four of six
/// (`BuildTypeData::find_friends`, `ObjectsData::find_unit`, `PathFinder::find_wpath`, `PathFinder::find_upath`).
/// item 3346: 1580 -> 1586 on the merged tree, the nations seat's fifteenth shape batch, all six
/// (`Wall::process`, `Unit::think`, `Unit::do_repair`, `Unit::think_carry_civilian`, `Object::disband`,
/// `BuildTypeData::blocked_tcoord`).
/// item 3348: 1586 -> 1589 on the merged tree, the second sweep lane's first shape batch, three of six
/// (`Unit::work`, `Unit::target_opportunity`, `Army::find_muster_spot`).
/// item 3358: 1589 -> 1590 on the merged tree, the second sweep lane's second batch, one of six
/// (`Group::action_gather_point`).
/// item 3356: 1590 -> 1596 on the merged tree, the nations seat's sixteenth shape batch, all six
/// (`Unit::plunder`, `Build::check_capture`, `ObjectData::get_damage`, `Object::eject_contents`, `Ammo::do_damage`,
/// `Unit::do_gather`).
/// item 3362: 1596 -> 1601 on the merged tree, the second sweep lane's third batch, five of six
/// (`Group::action_attack`, `Balance::type_damage`, `Cities::capture_city`, `Army::find_target`, `Unit::come_out`).
/// item 3364: 1601 -> 1607 on the merged tree, the nations seat's seventeenth shape batch, all six
/// (`Object::die`, `ObjectsData::find_building`, `SpellTypeData::is_castable`, `BuildTypeData::blocked_location`,
/// `Group::action_alarm`, `Build::activate`).
/// item 3372: 1607 -> 1613 on the merged tree, the second sweep lane's fourth batch, all six
/// (`Unit::suffer_attrition`, `Object::remove_from_inside`, `Unit::check_build_order`, `Balance::compute_modifier`,
/// `Unit::find_build_spot`, `Group::finish_insert`).
/// item 3376: 1613 -> 1619 on the merged tree, the nations seat's eighteenth shape batch, six of six reached
/// (`Unit::think_civilian_transport`, `Group::action_garrison`, `Unit::do_cast`, `Object::take_damage`,
/// `Unit::do_group_move`, `Roads::add_roads`); item 3381: 1619 -> 1624, the second sweep's fifth batch, five of six
/// (`Unit::do_non_flat_gather`, `Group::action_trade`, `Group::distribute_attack`, `Group::action_attack_ground`,
/// `PathFinder::astar_path`; `Unit::find_build_spot` already answered by 3372); item 3379: 1624 -> 1630, the nations
/// seat's nineteenth batch, six of six (`Group::update_positions`, `Group::redo_patrol_order`, `Group::action_halt`,
/// `Group::action_form`, `Object::add_to_world`, `Objects::find_builds`); item 3387: 1630 -> 1636, the nations seat's
/// twentieth batch, six of six (`Group::normalize`, `Army::normalize`, `SpellTypeData::find_target`,
/// `ObjectData::attack`, `BuildData::attack`, `Animal::work`); item 3386: 1636 -> 1641, the second sweep's sixth
/// batch, five of six counted (`Unit::find_path` swept, the census not yet crediting it); item 3391: 1641 -> 1647, the
/// nations seat's twenty-first batch, six of six (`ObjectData::count_inside`, `Herd::create_units`,
/// `Unit::action_unqueue`, `Guy::set_angle`, `Wall::update_los`, `SpellType::cast`); item 3395: 1647 -> 1653, the
/// second sweep's seventh batch, six of six (`SpellTypeData::get_job_time`, `SpellTypeData::is_valid_target`,
/// `GroupData::count`, `Army::is_moving`, `Wall::update_gpiece`, and `Unit::find_path`, the census's own miscount);
/// item 3396: 1653 -> 1659, the nations seat's twenty-second batch, six of six (`Army::do_defending`,
/// `HeroData::get_radius`, `Groups::process`, `Unit::land_plane`, `CommandManager::start`, `Guy::process`); item 3397:
/// 1659 -> 1665, the third sweep's first batch, six of six (`Map::point`, `Regions::find`, `Guy::set_new_location`,
/// `Build::do_attack`, `Wall::activate`, `PathFinder::find_road`); item 3399: 1665 -> 1671, the second sweep's eighth
/// batch, six of six (`Build::unqueue`, `Caravan::process`, `UnitData::attack`, `Unit::update_hits`, `Army::process`,
/// `UnitData::speed`); item 3400: 1671 -> 1676, the fourth sweep's first batch, five of six (`Unit::think_merchant`,
/// `BuildType::mask_me`, `Unit::repair_damage`, `Unit::process_attrition`, `Tribe::parse`; `CircleRender::scale` parked); item 3403: 1676 -> 1680, the third
/// sweep's second batch, by slices (`CommandPackage::process`, `Unit::process`, `Build::process`); item 3402: 1680 ->
/// 1686, the nations seat's twenty-third batch, six of six (`Build::plunder`, `BuildType::place_roads`,
/// `Unit::swap_team`, `Unit::set_type`, `Map::make`, `Unit::detect_unit_collision`); item 3410: 1686 -> 1691, the
/// forty-eighth tranche's first sweep, five of five (`Unit::check_meet_ship`, `SpellType::cast_bribe`,
/// `SpellType::cast_sabotage`, `SpellType::cast_pilfer`, `Unit::do_group_attack`); item 3411: 1691 -> 1696, the
/// census's last five sweep rows, five of five (`Group::action_repair`, `Unit::think_carry_military`,
/// `Unit::think_carry_idle`, `AnimalData::is_seen`, `Unit::do_await_board`); item 3731: 1696 -> 1446, the
/// 254 layout-only sweeps of the five `census.REPLACED_BY_DESIGN` groups deleted (port-backed unmoved at 568; the
/// territory's `replaced` unmoved at 318, four `vtordisp` destructor sweeps kept for it, parked 3731a, and
/// `process_sell`'s, docs/NATIONS.md's witness of the Nubian market gate); item 3809: 1446 -> 1447, a `Terrain::init` function `sim::mapgen::terrain_init` now spells; item 3820: 1447 -> 1448, East Indies' mask (`sim::mapgen::map_east_indies`); item 4170: 1448 -> 1456, CHECKSUM §22's whole-line walkers and the twins' spellings, measured at its booking; item 4394: 1456 -> 1457, the start's seen-sharing (`sim::vision::seen_ally`), measured (1457, 737, 3611) at its booking.
/// **The commander re-pins this constant in the booking commit** (Loop 2367,
/// the thirty-fourth pass): it is the two sweep lanes' shared pin, seven of
/// thirteen merges backed out on it, and the lane gate forgives its red
/// (`release_gate.py`'s `COMMANDERS_LINES`); a lane reports the count
/// `tools/census.py --layers` measures on its tree.
/// 1458 → 1459 at item 5528's booking: a spent missile takes the whole head of the unit's close (`Unit::close`,
/// run whole on a V2 by `tools/emu/missile_close.py`), measured by `tools/census.py --layers` on the merged tree.
/// 1459 → 1460 at item 5549's booking: the alliance rig is a sweep of the crate (`sweep/leader_set_diplo.rs`), measured
/// by `tools/census.py --layers` on the merged tree.
/// 1460 → 1462 at item 5635's booking: a sweep's own writes read to the last (`crates/sim`, `sweep_guard`), measured (1462, 751, 3611).
pub const SIMULATION_BACKED: usize = 1462;
/// Of those, the **port-backed**: a document's coverage section diffs the
/// function, or `crates/sim` spells its own `Class::method` outside
/// `sweep/` — a consumer this crate runs. The rest are **layout-backed**: a
/// sweep test asserts the raw word and nothing here reads it (Loop 3093,
/// 1725: Ramon's answer at the fortieth steer; the forty-first pass
/// measured 293 of 1459 on this tree). `tools/census.py --layers` prints
/// both, the `Census:` line carries both, and the commander re-pins both at
/// booking. Item 3182: 303 -> 305 (both of its bodies have a port consumer); item
/// 3200: 305 -> 311 (all six); item 3219: 311 -> 317 (all six); item 3234: 317 -> 323 (all six); item 3229: 323 -> 328 (five of six); item 3238: 328 -> 334 (all six); item 3239: 334 -> 340 (all six); item 3250: 340 -> 347 (all six, and one backed function the crate now spells); item 3259: 347 -> 353 (all six); item 3268: 353 -> 359 (all six); item 3272: 359 -> 365 (all six); item 3261: 365 -> 371 (all six); item 3281: 371 -> 376 (three of six, and two backed functions the crate now spells); item 3289: 376 -> 382 (all six); item 3282: 382 -> 385 (three of six); item 3295: 385 -> 393 (all six, and two backed functions the crate now spells); item 3304: 393 -> 402 (all six, and three backed functions the crate now spells); item 3320: 402 -> 411 (five of six, and four backed functions the crate now spells); item 3330: 411 -> 423 (all six, and six backed functions the crate now spells); item 3336: 423 -> 424 (a backed function the Egyptian word's fixes spell); item 3337: 424 -> 430 (four of six, and two backed functions the crate now spells); item 3339: 430 -> 436 (four of six, and two backed functions the crate now spells); item 3346: 436 -> 443 (all six, and one backed function the crate now spells); item 3348: 443 -> 446 (three of six); item 3358: 446 -> 447 (one of six); item 3356: 447 -> 459 (all six, and six backed functions the crate now spells); item 3362: 459 -> 471 (five of six, and seven backed functions the crate now spells); item 3369: 471 -> 473 (two backed functions the Dutch word's fixes spell); item 3364: 473 -> 486 (all six, and seven backed functions the crate now spells); item 3372: 486 -> 492 (all six); item 3376: 492 -> 501 (all six, and three backed functions the crate now spells); item 3381: 501 -> 507 (five of six, and one backed function the crate now spells); item 3379: 507 -> 516 (all six, and three backed functions the crate now spells); item 3387: 516 -> 520; item 3386: 520 -> 547; item 3391: 547 -> 551; item 3395: 551 -> 557; item 3396: 557 -> 559; item 3399: 559 -> 562; item 3403: 562 -> 563; item 3402: 563 -> 568; item 3776: 568 -> 569 (map generation's first port step, `MapGreatSahara::make_continents`); item 3798: 569 -> 570 (the zero-draw passes); item 3807: 570 -> 573 (the values, `World::compute_all_vals` and `adjust_for_blocking`); item 3809: 573 -> 575 (`Terrain::init`'s height-free writes, `sim::mapgen::terrain_init`); item 3812: 575 -> 576 (the heights, `sim::mapgen::map_heights`); item 3815: 576 -> 580 (Great Lakes' mask, `sim::mapgen::map_lakes`); item 3820: 580 -> 581 (East Indies' mask, `sim::mapgen::map_east_indies`); items 3835, 3841 and 3843: 581 -> 583 (Great Lakes' heights' shore blend, `Leader::defeat`'s plane arm in `sim::leaders::resign`, and `_wcoord`'s body in `sim::mapgen::halfland`, measured together at 3843's booking); item 3862: 583 -> 584 (`Object::kill_contents`, a sunk transport's rider, in `sim::combat::fight`); item 3941: 584 -> 585 (East Meets West's mask, the held-out style's port); item 3993: 585 -> 586 (a backed function the regrown figure's port spells, `Unit::repair_damage` in `sim::units::heal`); item 3988: 586 -> 587 (`UnitData::is_busy`, `Sim::is_busy`); item 3992: 587 -> 588 (a backed function the dock's border ring spells, `check_enemy_adjacent`); item 3995: 588 -> 589 (`Unit::think_carry_idle`, wired for the idle boat; re-pinned at its booking gate's red); item 4113: 589 -> 590 (a backed function the units line's slot rules spell in `sim::units::slots`, measured at its booking).
/// 591 → 669 at item 4039's booking: the territory's port test is the census's `is_port_backed`, and the twins' spellings landed.
/// 669 → 731 at item 4170's booking: CHECKSUM §22 credits the eight whole lines' walkers, and 44 twin rows were spelled by hand.
/// 731 → 733 at item 4185's booking: step V of 4159 ports §10's end of the game and §11's lost capital (`sim::leaders::endgame`, `capital`).
/// 733 → 734 at item 4159's step VII-d: a backed function the alliance's gates spell (`sim::leaders::diplomacy::alliance`).
/// 734 → 735 at item 4259's booking: the market's order door spells a backed function (`process_sell`/`process_buy`, measured (1456, 735, 3611) by its lane).
/// 735 → 736 at item 4159's twelfth residue: the CEO's tile step spells a backed function (`Unit::update_ceo_position`, `sim::economy::holdings`), measured (1456, 736, 3611) at its booking gate's red.
/// 736 → 737 at item 4394's booking: the start's seen-sharing spells a backed function (`sim::vision::seen_ally`), measured (1457, 737, 3611) by `tools/census.py --layers`.
/// 737 → 738 at item 4415's booking: the oil-well stand passes `Unit::set_new_location`'s `param_4`, a backed function `crates/sim` now spells; measured (1457, 738, 3611) at its booking gate's red.
/// 738 → 739 at item 4541's booking: the special forces jam spells a backed function (`ObjectData::is_jammed`, `sim::combat::jam`), measured (1457, 739, 3611) at its booking gate's red.
/// 747 → 748 at item 5129's booking: the Armageddon count spells a backed function (`sim::combat::nuke`), measured (1457, 748, 3611) by `tools/census.py --layers`.
/// 748 → 749 at item 5170's booking: a double-placed tile's sites in the chain's order spell a backed function (`Wall::kill_at_tile`), measured (1457, 749, 3611) on the merged tree.
/// 749 → 750 at item 5226's booking: a launched missile's post-think process spells a backed function (`Sim::figures_after_work`), measured (1457, 750, 3611) by `tools/census.py --layers`.
/// 750 → 751 at item 5249's booking: the world's end spells a backed function (`Game::defeat_all`, `sim::leaders::endgame`), measured (1457, 751, 3611) on the merged tree.
/// 752 → 761 at item 5454's booking, measured (1458, 761, 3611) by `tools/census.py --layers` on the merged tree:
/// the liveness lister (`core/sibling_reads/alive.rs`) spells nine backed functions, at least five of them named
/// nowhere else in `crates/sim` (`CommandPackage::process_attack`, `SelectGroups::copy_group`): a lister's row, not a
/// port. Whether the census should read the listers is the pass's.
/// 761 → 747 at the pass of 2026-12-21 (DECISIONS 205 §6): `tools/census.py` skips `core/sibling_reads`, whose rows
/// name the original's function at a site and port nothing. The nine of item 5454 leave (reader B names them, and
/// the two examples above are not among them: neither is backed), and six more the older listers alone spelled;
/// measured (1458, 747, 3611).
/// 747 → 748 at item 5479's booking: the ledger's three A-14 rows (a carrier's count, `come_out`'s inbound walk,
/// `set_attack`'s pivot) spell a backed function; measured (1458, 748, 3611) by its lane on the merged tree.
/// 748 → 749 at item 5528's booking: the same function, spelled in `sim::air`; measured (1459, 749, 3611).
/// 749 → 750 at item 5549's booking: the same function; measured (1460, 750, 3611).
/// 750 → 751 at item 5624's booking: a leader's wonder sites in the original's order (`crates/sim`, the observer's list), measured (1460, 751, 3611).
pub const SIMULATION_PORT_BACKED: usize = 751;
/// Simulation-layer functions: those whose PDB line record starts in a
/// `game\` file the layer rule files under simulation.
pub const SIMULATION_FUNCTIONS: usize = 3611;

/// **The rubric** (`tools/rubric.py`, `docs/RUBRIC.md`; the forty-eighth
/// pass with Ramon, pinned by the forty-ninth, DECISIONS 88): the content
/// view beside the function view — how many of the PDB's simulation source
/// groups are wholly backed, how many of the eight ages a pinned trace's dump
/// has held a leader in, and how many of `unitrules.xml`'s unit types have
/// appeared in one. The queue's `Rubric:` line carries the six numbers and
/// `rondata::diff::floors::the_handoff_s_rubric_is_the_pinned_scorecard`
/// reads it against these; **the steering pass re-pins them, never a
/// booking** (Ramon: no minutes added to a landing) — `tools/rubric.py
/// --record "<the pass>"` reads the traces' dumps once (89 s), appends the
/// pass's row to `docs/audit/rubric.tsv` and prints the row against the pass
/// before, the table the record carries. The forty-ninth tranche moved
/// the ages 2 → 8 (item 3431's Gunpowder and Industrial starts, the long
/// Toughest and Iroquois games) and the unit types 30 → 70 on thirty-four
/// captures; the groups stayed at 36 (no sweep and no document landing).
pub const RUBRIC_GROUPS_FULL: usize = 36;
/// The PDB's simulation source groups (a header with the `.cpp` of its stem).
pub const RUBRIC_GROUPS: usize = 112;
/// **The territory** (Loop 3727; Ramon, the sixtieth pass's talk):
/// `tools/census.py --territory`, the scoreboard's first table — every
/// simulation-layer function as **ported** (backed, and `crates/sim`
/// consumes it), **replaced by design** (not ported, in one of the five
/// layers the project replaced on purpose — the command packaging and
/// manager, the turn pump, the XML loaders, the scripting VM, the order
/// classes' plumbing — each group marked whole on Ramon's word of
/// 2026-10-27, reversible per group), **open** (layout-only, name-only or
/// unmarked: neither ported, replaced nor excluded), or excluded (dead
/// weight, UI, operator, cut). The three sum with the excluded to
/// [`SIMULATION_FUNCTIONS`]; the queue's `Rubric:` line carries them first,
/// and the steering pass re-pins them with `tools/rubric.py --record`.
/// The sixtieth pass's sequel: ported 529, replaced 318 (the command
/// packaging and manager 168, the order classes' plumbing 97, the turn
/// pump 35, the XML loaders 15, the scripting VM 3), open 1305 (layout 903,
/// name 4, unmarked 398), excluded 1459. The sixty-fourth pass: ported
/// 541, open 1294 (twelve map-generation ports, the first move). The
/// sixty-fifth pass: ported 543, open 1292 (`sim::mapgen::halfland` and
/// `sim::mapgen::map_east_indies`, items 3843 and 3820). Item 3943: ported 545,
/// open 1290 — measured on its base `1bc2e2e0` as on its tip, so the move
/// is item 3942's (`sim::economy::cliff_mine`), re-pinned here. The seventy-fourth
/// pass: ported 549, open 1286 — the seventy-third tranche's three ports,
/// measured by `rubric.py --record` on `c8053180f`. The seventy-fifth pass:
/// ported 550, open 1285 — item 3995's `think_carry_idle`, measured on
/// `ce78c2179`. Item 4039, the census filler (`docs/RUBRIC.md` §0),
/// measured 555 · 318 · 1280 on its base `56df6369` and **ported 669
/// (+114), replaced 336 (+18), open 1066 (−214)** on its tip: defect A's
/// ordering 82 rows out of open, the port test aligned with the census's
/// own `is_port_backed` 36, the readers' groups 28, and 77 twin spellings
/// on their twins' closing braces 78 rows. Item 4170, the census filler's
/// next rows: **ported 731 (+62), replaced 332 (−4), open 576 (−490)** on its
/// merged tip: the readers' classes 181 rows, the reference scan and RESIDUE
/// as `dead` 252, CHECKSUM §22's walkers 13 (the four order-class walks
/// ported out of replaced), and 44 twin rows by hand.
// 733 → 734 ported and 574 → 573 open at the pass of 2026-11-14
// (`tools/rubric.py --record`, after items 4229 and 4230).
// 734 → 736 ported, 332 → 331 replaced and 573 → 572 open at the pass of
// 2026-11-15 (items 4259 and 4159's twelfth residue each spelled a backed
// function: one row out of `replaced` and one out of open, by the counts).
// 736 → 737 ported at the pass of 2026-11-18, second (`tools/rubric.py
// --record`, after item 4394's `update_all_seen`); replaced and open stand.
// 737 → 738 ported and 572 → 571 open at the pass of 2026-11-19, second
// (`tools/rubric.py --record`, after item 4415's `Unit::set_new_location`).
// 738 → 739 ported and 571 → 570 open at the pass of 2026-11-22, second
// (`tools/rubric.py --record`, after item 4541's `ObjectData::is_jammed`).
// 739 → 740 ported and 570 → 569 open at the pass of 2026-12-01, second:
// item 4927's term of `UnitData::attack` (`docs/audit/rubric.tsv`).
// 740 → 747 ported and 569 → 562 open at the pass of 2026-12-07, a pass
// late: the pass of 2026-12-06, second, recorded the row after its sixteen
// landings and left these and the queue's line as they stood, and
// `the_territory_s_pins_are_the_rubric_record_s_last_row` now holds them to
// the record (`docs/DECISIONS.md` entry 178 §8).
// 747 → 748 ported and 562 → 561 open at the pass of 2026-12-08
// (`tools/rubric.py --record`, after item 5129's Armageddon count).
// 748 → 749 ported and 561 → 560 open at the pass of 2026-12-10, second
// (`tools/rubric.py --record`, after the tranche's twenty-three landings;
// the record names no function).
// 751 → 752 ported and 558 → 557 open at the pass of 2026-12-19
// (`tools/rubric.py --record`, after the night's item 5387, which the
// census took 751 → 752 on its port count).
// 752 → 747 ported and 557 → 562 open at the pass of 2026-12-21: the
// census reads no lister (DECISIONS 205 §6).
// 747 → 748 ported and 562 → 561 open at the pass of 2026-12-21, second
// (`tools/rubric.py --record`, after item 5479, which the census took
// 747 → 748 on its port count).
// 748 → 749 ported, open unmoved at 561, at the pass of 2026-12-22, second
// (`tools/rubric.py --record`, after item 5528, which the census took
// 748 → 749 on its port count: `Unit::close`, spelled in `sim::air`).
// 749 → 750 ported and 561 → 560 open at the pass of 2026-12-23
// (`tools/rubric.py --record`, after item 5549, which the census took
// 749 → 750 on its port count and 1,459 → 1,460 on its backed count).
// 750 → 751 ported and 560 → 559 open at the pass of 2026-12-24, evening
// (`tools/rubric.py --record`, after item 5624, which the census took
// 750 → 751 on its port count: the unbuilt wonders' list).
pub const RUBRIC_TERRITORY_PORTED: usize = 751;
pub const RUBRIC_TERRITORY_REPLACED: usize = 331;
pub const RUBRIC_TERRITORY_OPEN: usize = 559;
/// **Lockstep since the fifty-first pass** (Ramon, 2026-10-22: the rubric
/// answers how close the port is to a 1:1 sim). The ages and the unit types
/// below are read from the dumps of **lockstep games** only — a game whose
/// pinned word (`FLOORS`' long words, `AI_WORDS`, `battery::BATTERY`) stands
/// at the game's own length, with the `cover=1` twins `blind::TRACES` says
/// are that game on every frame (`tools/rubric.py --sources` lists them); on
/// the pass's tree every pinned word is whole, 49 games and 99 runs. The
/// definition before it read every pinned coverage trace's dump
/// (`--traces`): 8 ages and 74 types.
///
/// Simulation bytes a lockstep game's trace entered, in tenths of a percent
/// of the simulation layer's (`census.py --layers`' functions, the decompile
/// file's size): table 4, `entered_in | hooked_in` over the whole games'
/// `rontrace` logs. The scored captures are `cover=0`, so the twins carry it.
/// Item 3531: 770 -> 770 with the German pair's twin run1176 (110 traces),
/// the first lockstep trace of an age-7 game. It enters 2,027 simulation
/// functions and only three no other lockstep trace does, 5,222 bytes —
/// 8,777,717 -> 8,782,939 of 11,392,782, 77.04 % -> 77.09 %.
/// Item 3532: 770 -> 771 with the Aztec pair's twin run1177 (113 traces).
/// It adds four simulation functions no other lockstep trace enters, 9,298
/// bytes — `Game::popwin_timer`, `Game::wonder_timer`, `Unit::resolve_block`,
/// `Ammo::init_crash` — 8,782,939 -> 8,792,237, 77.09 % -> 77.17 %.
/// Item 3533: 771 -> 771 with the American pair's twin run1178 (114
/// traces), the first lockstep trace of an age-6 game, landed after 3532.
/// One simulation function no other lockstep trace enters, 1,246 bytes —
/// `Unit::update_ceo_position` (its `Ammo::init_crash` 3532 had already
/// added) — 8,792,237 -> 8,793,483, 77.17 % -> 77.18 %.
/// Item 3534: 771 -> 772 with the Russian pair's twin run1179 (115
/// traces), the sea map's age-6 line, landed after 3533. Three simulation
/// functions no other lockstep trace enters, 9,383 bytes —
/// `Unit::change_target`, `Unit::think_carry_military`,
/// `AmmoOut::dirt_splash` (its `Unit::update_ceo_position` 3533 had already
/// added) — 8,793,483 -> 8,802,866, 77.18 % -> 77.27 %.
/// Item 3548: 772 -> 773 with the Turkish pair's twin run1187 (120
/// traces), the first lockstep trace of an age-5 game. One simulation
/// function no other lockstep trace enters, 10,783 bytes —
/// `DeathObjData::log_data`, entered once a frame — 8,802,866 ->
/// 8,813,649, 77.27 % -> 77.36 %.
/// Item 3549: 773 -> 773 with the British pair's twin run1188 (121
/// traces), the sea map's age-5 line. One simulation function no other
/// lockstep trace enters, 2,591 bytes — `Group::is_attacking_to` — 8,813,649
/// -> 8,816,240, 77.36 % -> 77.38 %, below the next tenth.
/// Item 3551: 773 -> 774 with the Japanese pair's twin run1190 (122
/// traces), the sea map's age-5 Industrial line. Seven simulation
/// functions no other lockstep trace enters, 7,565 bytes — the think-order
/// path (`Unit::add_think_order`, `Unit::do_think_order`,
/// `ThinkOrder::get_type`, `UnitOrder::walk_data`, `UnitOrder::clear`),
/// `Group::action_eject_all` and `Unit::find_nearby_spot` — 8,816,240 ->
/// 8,823,805, 77.38 % -> 77.45 %.
/// Item 3552: 774 -> 774 with the Chinese pair's twin run1191 (123
/// traces), the land map's age-5 Industrial line. No simulation function
/// no other lockstep trace enters — 8,823,805 -> 8,823,805, 2,247 of
/// 3,611 functions, 77.45 % unchanged.
/// Item 3572: 774 -> 774 with the Roman Classical pair's twin run1215
/// (126 traces), the land map's age-1 Classical line. No simulation
/// function no other lockstep trace enters — 8,823,805 -> 8,823,805,
/// 2,247 of 3,611 functions, 77.45 % unchanged.
/// Item 3573: 774 -> 774 with the Persian Medieval pair's twin run1216
/// (129 traces), the sea map's age-2 Medieval line. No simulation
/// function no other lockstep trace enters — 8,823,805 -> 8,823,805,
/// 2,247 of 3,611 functions, 77.45 % unchanged.
/// Item 3792: 774 -> 775, `rubric.py` reading a whole `Melee` literal as a
/// lockstep game (269 -> 275 traces): the two melees whole at 2600 and
/// their `cover=1` twins run1413b and run1450b. Eight simulation functions
/// no other lockstep trace enters, 13,129 bytes — 8,823,805 -> 8,836,934,
/// 2,247 -> 2,255 of 3,611 functions, 77.45 % -> 77.57 %; the Gunpowder
/// `unit` cell 106 -> 52 (the 54 parked 3733c measured), Classical's 51
/// unchanged (3774b). The sixty-fifth pass: 2,255 -> 2,258, 77.5 -> 77.6 %
/// (the third melee's twin joined). The sixty-seventh: 2,263 -> 2,278,
/// 77.7 -> 78.1 % (the fifth melee's twin run1492b, 288 dumps).
pub const RUBRIC_LOCKSTEP_BYTES_TENTHS: usize = 781;
/// Ages a lockstep game's dump has held an active leader in, of eight.
pub const RUBRIC_AGES_HELD: usize = 8;
/// Skirmish unit types seen in a lockstep game's dump. Item 3506: 128 ->
/// 131, the German pair whole on run1145b — the General `GENERALGERMAN`
/// (57), the Leopard Tank (259) and the Tornado (297). The fifty-second
/// pass: 131 -> 152 on the Aztec, American and Russian pairs whole
/// (`rubric.py --record`, 107 lockstep dumps), and ages held 7 -> 8.
/// Item 3512: 152 -> 158, read by `rubric.py` on the base `3d8b36822` and
/// on this tree alike — the Japanese and Chinese pairs whole (3538, 3539);
/// the British pair, open at 4587, adds none. Item 3542: 158 -> 160, the
/// British pair whole at 5522 — the Highlanders (114) and the Bomb Ketch
/// (`MORTARSHIP`, 347), read by `rubric.py` with and without its two dumps.
/// Item 3543: 160 -> 162, the Turkish Enlightenment pair whole — Royal
/// Janissaries (113, `JANISSARYROYAL`) and Basilica Cannon (277,
/// `BASILICACANNON`).
/// Item 3573: 162 -> 164, the Persian Medieval pair whole at 4759 (3570,
/// unpinned there) — Athanatoi (164) and Mahout (262), read by `rubric.py`
/// on the base `34147453` with and without run1216 alike, and gone with
/// the pair's four dumps left out. Item 3574: 164 -> 165, the Greek
/// Classical pair whole at 8126 — the Fire Raft (334, `FIRERAFT`), gone
/// with run1195 and run1196 left out (`rubric.py --tables 3`). Item 3578:
/// 165 -> 166, the Korean Ancient pair whole at 5639 — the Hwarang (180),
/// read by `rubric.py` on this tree. Item 3580: 166 -> 167, the Chinese
/// Medieval pair whole at 4520 — Fire Lances (96, `FIRELANCES`), read by
/// `rubric.py --tables 3` on the merged tree (re-pinned at the booking).
/// Item 3581: 167 -> 168, the Mongol Classical pair whole at 9884 — the
/// Nomad (199, `NOMADS`, ×744 in run1197 and run1198), read by `rubric.py
/// --tables 3` on this tree. Item 3588: 168 -> 169, the Lakota Medieval
/// pair whole at 4973 — the Eagle Feather Horse (206, `EAGLEFEATHER`, 378
/// figure rows over run1203 and run1204), read by `rubric.py --tables 3`
/// on the merged tree. Item 3590: 169 -> 170, the Japanese Gunpowder pair
/// whole at 3673 — the Samurai (160, 1098 figure rows over run1207 and
/// run1208), read by `rubric.py` on this tree. Item 3584: 170 -> 172, the
/// Iroquois Ancient pair whole at 8420 — `Spearmen` (166, 714 figure rows
/// over run1227 and run1228) and `Mohawk Spearmen` (167, 1020). Item
/// 3593: 172 -> 176, the Bantu Ancient pair whole at 6210 — `Umpakati`
/// (93), `Yangombi Umpakati` (94), `Bark` (323) and `Trireme` (340), the
/// four lines §315 booked, read by `rubric.py --tables 3` on this tree.
/// Item 3586: 176 -> 177, the Spanish Classical pair whole at 8565 —
/// `Scutari` (149, 5094 figure rows over run1231 and run1232), the line
/// §319 booked and 3556a never saw fielded. Item 3598: 177 -> 178, the
/// Egyptian Classical pair whole at 6748 — `Light Camel` (213, 1084
/// figure rows over run1229 and run1230), the line §318 booked, read by
/// `rubric.py --tables 3` on this tree. Item 3596: 178 -> 179, the German
/// Ancient pair whole at 5314 — `Solduri` (153, 1788 figure rows over
/// run1243 and run1244), one of the two lines §321 booked; `Barbarians`
/// (154) was not fielded (parked 3596b). Item 3609: 179 -> 181, the Korean
/// Classical pair whole at 8777 — `Elite Hwarang` (181, 5082 figure rows
/// over run1249 and run1250) and `Flaming Arrow` (279, 2532), the two
/// lines §322 booked, read by `rubric.py --tables 3` on this tree.
/// Item 3600's `Balamob Slingers` (88), the Maya Ancient pair whole at 5935,
/// landed beside it unpinned: 182 at 3609's booking, `rubric.py --tables 3`
/// on the tree holding both merges. Item 3610: 182 -> 183, the Japanese
/// Ancient pair whole at 6126 — `Ashigaru Spearmen` (157, 2268 figure
/// rows over run1251 and run1252), one of the two lines §323 booked;
/// `Bushi` (158) was not fielded (parked 3602a). Item 3613: 183 -> 184,
/// the Aztec Ancient pair whole at 9258 — `Atl-Atls` (85, 864 figure rows),
/// the line §325 booked; `Xopilli Atl-Atls` (87) was not fielded. Item
/// 3614: 184 -> 186 on the tree holding both merges, the Egyptian
/// Gunpowder pair whole at 4454 — `Mameluke` (197, 286 figure rows over
/// run1253 and run1254) and `Elite Camel Warrior` (215, 204), the two
/// lines §324 booked, read by `rubric.py --tables 3` on this tree.
/// Item 3617: 186 -> 187 on the tree holding 3615's merge, the Inca
/// Classical pair whole at 6073 — `Inti Clubmen` (91, 10266 figure rows
/// over run1259, run1260 and run1260b), the line §327 booked. Item 3618:
/// 187 -> 188 on the tree holding 3617's merge, the Russian Medieval pair
/// whole at 4541 — `Rusiny Lancer` (224, 288 figure rows), the line §326
/// booked, read by `rubric.py --tables 3` on this tree. Item 3621:
/// 188 -> 189, the Dutch Medieval pair whole at 7095 — the `Brig` (331,
/// sea; 618 figure rows), the line §329 booked, read by `rubric.py
/// --tables 3` on this tree. Item 3635: 189 -> 190, the Roman Medieval
/// pair whole at 5979 — `Caesar's Legions` (147, land; 2640 figure rows),
/// the line §330 booked, read by `rubric.py --tables 3` on this tree.
/// Item 3636: 190 -> 192 on the tree holding 3635's merge, the Mongol
/// Gunpowder pair whole at 5399 — the `Horde` (203, 736 figure rows) and
/// the `Bomb Vessel` (346, sea; 242), the line §331 booked, read by
/// `rubric.py --tables 3` on this tree. Item 3624: 192 -> 193 on the tree
/// holding 3636's merge, the Bantu Medieval pair whole at 4914 on its
/// first try — `Impi` (95, land; 3102 figure rows), the line §332 booked,
/// read by `rubric.py --tables 3` on this tree. Item 3626: 193 -> 194, the
/// Greek Gunpowder pair whole at 4074 on its first try — `Stratiotai`
/// (233, land; 260 figure rows), the line §334 booked, read by `rubric.py
/// --tables 3` on this tree. Item 3641: 194 -> 195, the Chinese Gunpowder
/// pair whole at 5568 — `Heavy Fire Lances` (97, land; 1620 figure rows),
/// the line §333 booked, read by `rubric.py --tables 3` on this tree.
/// Item 3646: 195 -> 196, the Spanish Gunpowder pair whole at 6128 —
/// `Tercios` (151, land; 552 figure rows), the line §335 booked, read by
/// `rubric.py --tables 3` on this tree. Item 3654: 196 -> 197 on the tree
/// holding 3646's merge, the Lakota Gunpowder pair whole at 4750 —
/// `Musket Horse` (207, land; 280 figure rows), the line §336 booked,
/// read by `rubric.py --tables 3` on this tree. Item 3655: 197 -> 198 on
/// the tree holding 3654's merge, the Iroquois Enlightenment pair whole at
/// 5128 — `Okwari` (81, land; 348 figure rows), the line §337 booked, read
/// by `rubric.py --tables 3` on this tree. Item 3659: 198 -> 199, the
/// Inca Enlightenment pair whole at 4045 — `Mortar` (274, land; 570
/// figure rows in run1310), the line §339 booked, read by `rubric.py
/// --tables 3` on this tree. Item 3658: 199 -> 200 on the tree holding
/// 3659's merge, the Aztec Medieval pair whole at 4602 — `Xopilli
/// Atl-Atls` (87, land; 1506 figure rows), the line §338 booked, read by
/// `rubric.py --tables 3` on this tree. Item 3660: 200 -> 201, the Indian
/// Enlightenment pair whole at 5000 — `Culverin Mahout` (264, land; 516
/// figure rows in run1312), the line §340 booked, read by `rubric.py
/// --tables 3` on this tree. Item 3661: 201 -> 202, the American
/// Enlightenment pair whole at 6669 — `Continental Marines` (119, land;
/// 3420 figure rows in run1314), the line §341 booked, read by `rubric.py
/// --tables 3` on this tree. Item 3662: 202 -> 203, the British
/// Classical pair whole at 8980 — `Longbowmen` (177, land; 9312 guy
/// records across run1316 and run1316b), the line §342 booked, read by
/// `rubric.py --tables 3` on this tree. Item 3663: 203 -> 204, the Persian
/// Classical pair whole at 11633 — `Anusiya` (163, land; 8976 figure rows),
/// the line §343 booked, read by `rubric.py --tables 3` on the merged tree.
/// Item 3664: 204 -> 205, the Japanese Medieval pair whole at 5140 —
/// `Elite Bushi` (159, land; 3444 guy records across run1329 and run1329b),
/// the line §344 booked, read by `rubric.py --tables 3` on the merged tree.
/// Item 3679: 205 -> 206, the Korean Medieval pair whole at 4559 — `Royal
/// Hwarang` (182, land; 1542 figure rows, every one in run1330 and
/// run1331), the line §345 booked, read by `rubric.py --tables 3` on the
/// merged tree.
/// Item 3682: 206 -> 211, the German Industrial pair whole at 4772 —
/// `Riflemen` (101), the German `Anti-tank Rifle` (138), the `A7V` (242),
/// the German `Artillery` (270) and the `Albatross` (288), all off the
/// never list, read by `rubric.py --tables 3` on the merged tree.
/// Item 3683: 211 -> 213, the British Industrial pair whole at 4767 —
/// `Black Watch` (115, land; 834 guy records in run1336) and `Light Tank`
/// (240, `MARK4`, land; 138), the two lines §347 named, read by `rubric.py
/// --tables 3` on the merged tree.
/// Item 3688: 213 -> 214, the Russian Gunpowder pair whole at 5341 —
/// `Cossack` (225, land; 422 guy records once the pair is lockstep), the
/// line §349 named, read by `rubric.py --tables 3` on this tree; and 214 ->
/// 215 with it, the Roman Gunpowder pair whole at 4062 on the same arm —
/// `Praetorian Guards` (148, `PIKELEGION`, land; 814 guy records), the line
/// §350 named, read by `rubric.py --tables 3` on the merged tree.
/// Item 3691: 215 -> 216, the French Enlightenment pair whole at 4940 —
/// `Horse Guard Grenadier` (238, `HORSEGUARDGREN`, land; 284 figure rows),
/// the line §351 named, read by `rubric.py --tables 3` on the merged tree.
/// Item 3692: 216 -> 217, the Mongol Enlightenment pair whole at 4949 —
/// `Golden Horde` (204, `GOLDENHORDE`, land; 646 figure rows), the line
/// §352 named, read by `rubric.py --tables 3`.
/// Item 3674: 216 -> 217, the Greek Enlightenment pair whole on its first
/// try at 4705 — `Royal Stratiotai` (234, `STRATIOTAIHEAVY`, land; 268
/// figure rows), the line §353 named, read by `rubric.py --tables 3`.
/// Both on the merged tree: 218 (`rubric.py --tables 3`).
/// Item 3693: 218 -> 220, the American Industrial pair whole at 5861 —
/// `Marine Riflemen` (120, `MARINERIFLEMEN`, land; 1230 figure rows) and
/// `Armored Car` (217, `GREYHOUND`, land; 62), the two lines §348 named,
/// read by `rubric.py --tables 3` on the tree merged with 3692's landing.
/// Item 3695: 220 -> 221, the Lakota Enlightenment pair whole on its first
/// try at 4673 — `Repeating Rifle Horse` (208, `RIFLEHORSE`, land; 352
/// figure rows), the line §355 named, read by `rubric.py --tables 3`.
/// Item 3696: 221 -> 222, the Japanese Enlightenment pair whole on its
/// first try at 4701 — `Gun Samurai` (161, `GUNSAMURAI`, land; 264 figure
/// rows), the line §356 named, read by `rubric.py --tables 3`.
/// Item 3704: 222 -> 223, the Chinese Enlightenment pair whole at 3836 —
/// `Manchu Musketeers` (116, `MANCHUMUSKETEERS`, land; 1356 figure rows),
/// the line §354 named, read by `rubric.py --tables 3` on the tree merged
/// with 3696's landing.
/// Item 3705: 223 -> 224, the Spanish Industrial pair whole at 4200 —
/// `Commando` (74, `COMMANDOSPANISH`, land; 200 figure rows), the line
/// §357 named, read by `rubric.py --tables 3` on the tree merged with
/// 3704's landing.
/// Item 3699: 224 -> 225, the Inca Industrial pair whole on its first try
/// at 4471 — `Siege Mortar` (275, `SIEGEMORTAR`, land; 738 figure rows),
/// the line §359 named, read by `rubric.py --tables 3`.
/// Item 3707: 225 -> 226, the Egyptian Industrial pair whole at 5689 —
/// `Light Tank` (243, `A7VDES`, land; 540 figure rows), the line §360
/// named, read by `rubric.py --tables 3`.
/// Item 3701: 226 -> 227, the British Medieval pair whole on its first try
/// at 5282 — `King's Longbowmen` (178, `LONGBOWMENELITE`, land; 2028 figure
/// rows, every one this pair's), the line §361 named, read by `rubric.py
/// --tables 3`.
/// Item 3711: 227 -> 228, the Greek Medieval pair whole at 5942 —
/// `Royal Companion` (232, `COMPANIONELITE`, land; 834 figure rows), the
/// line §363 named, read by `rubric.py --tables 3`.
/// Item 3713: 228 -> 229, the Persian Gunpowder pair whole at 5673 —
/// `Gun Mahout` (263, `GUNMAHOUT`, land; 1926 figure rows), the shooter
/// whose howdah bays closed the word (§358.4), read by `rubric.py
/// --tables 3`.
/// Item 3714: 229 -> 230, the Mongol Medieval pair whole at 5592 —
/// `Steppe Nomad` (200, `ELITENOMADS`, land), the shooter whose pivot
/// release rows closed the word (§362.3), read by `rubric.py --tables 3`.
/// Item 3735: 230 -> 231 on the merged tree, the French Medieval pair
/// whole at 4664 — `Heavy Chevalier` (236, `CHEVALIERHEAVY`, land; 242
/// figure rows), the line §364 named, read by `rubric.py --tables 3`.
/// Item 3737: 231 -> 238, the Spanish Modern pair whole at 4081 — the
/// seven lines §365 fielded: `Special Forces[SPECIALFORCESSPANISH]` (76),
/// `Infantry[INFANTRYGER]` (103), `Bazooka[BAZOOKAGERMAN]` (140), `Armored
/// Scout Car[ARMOREDCAR2]` (219), `Tank[PANZER]` (250), `Howitzer[HUMMEL]`
/// (272) and `Anti-Aircraft Battery[FLAKGUNGERMAN]` (283), all land; the
/// Tank's pivot rows and the Bazooka's bays closed the word (§365.2), read
/// by `rubric.py --tables 3`.
/// Item 3742: 238 -> 241, the German Modern pair whole at 5304 — its three
/// lines no other lockstep game fields: `Volksgrenadiers[INFANTRYGERMAN]`
/// (109, land), `Tiger Tank[TIGERTANK]` (258, land) and `Fighter[ME109]`
/// (292, air, whose speed the Aluminum arm closed the word on, §366.3),
/// read by `rubric.py --tables 3` with and without the pair's dumps.
/// Item 3743: 241 -> 245 on the tree merged with 3742's landing, the
/// Egyptian Information pair whole at 3797 — `Main Battle
/// Tank[HEAVYTANKCTWE]` (252), `Main Battle Tank[HEAVYTANKCTWW]` (253) and
/// `Main Battle Tank[T80DES]` (257), land, and `Jet Fighter[MIGDES]` (300),
/// air; piece 203's bays and piece 207's
/// pivot rows closed the word (§367.2), read by `rubric.py --tables 3`
/// against the same scan with run1398 and run1399 left out.
/// Item 3744: 245 -> 247, the Russian Information pair whole at 6706 —
/// `Shock Infantry` (108) and `T80 Tank[RUSSHEAVYTANK]` (260), land, the
/// two lines the lobby was booked for; `find_nearby_target`'s siege-city
/// arm closed the word (§368.1), read by `rubric.py --tables 3`.
/// Item 3745: 247 -> 250 on the tree merged with 3744's landing (245 -> 248
/// at its base), the Japanese Modern pair whole at 3866 —
/// `Infantry` (102) and `Tank[CHIHA]` (249), land, and the `Zero`
/// (`FIGHTERZERO`, 293), air, the three lines item 3722 found fielded and
/// new to the ledger; piece 1108's and 1145's bays and piece 199's pivot
/// rows closed the word (§369.1), read by `rubric.py --tables 3`.
/// Item 3748: 250 -> 252, the Bantu Modern pair whole at 4395 —
/// `Tank[SHERMANDES]` (247), land, and the `Hawk Fighter[HAWKFB]` (302),
/// air; piece 441's bays closed the word (§370.2), read by `rubric.py
/// --tables 3` against the same scan on the base.
/// Item 3747: 252 -> 254 on the tree merged with 3748's landing (250 ->
/// 252 at its base), the Egyptian Modern pair whole at 3878 —
/// `Tank[CHURCHILLDES]` (245), land, and the `P40DES` (291), air, the two
/// lines item 3724 found fielded and new to the ledger; piece 195's
/// `pivot::SAME_AS` row and piece 52's and 89's bays closed the word
/// (§371.1), read by `rubric.py --tables 3`.
/// Item 3726: 254 -> 255, the Maya Information pair whole on its first
/// try at 3330 — the `Dragon AT Missile[DRAGON]` (145), land, the pass's
/// never-fielded Maya line (§373), read by `rubric.py --tables 3`.
/// Item 3760: 255 -> 256, the American Information pair whole at 4320 —
/// `Assault Marines[ASSAULTMARINES]` (122), land, the line item 3725 found
/// fielded and new to the ledger; piece 255's bays closed the word
/// (§372.4), read by `rubric.py --tables 3`.
/// Item 3766: 256 -> 257, the Aztec Modern pair whole at 3389 — `Jaguar
/// Infantry[JAGINFANTRY]` (110), land, the refill's never-seen line (§374);
/// piece 60's bays closed the word (§374.1), read by `rubric.py --tables 3`.
/// Item 3751: 257 -> 258, the Chinese Modern pair whole on its first try at
/// 4130 — `Manchu Infantry[MANCHUINFANTRY]` (118), land, the refill's
/// never-seen line (§375), read by `rubric.py --tables 3`.
/// Item 3752: 258 -> 261, the British Modern pair whole on its first try at
/// 3793 — `Lancaster Bomber[LANCASTERBOMBER]` (307), air, the refill's
/// never-seen line (§376), and two generic lines the pair alone fields:
/// `Tank[MEDIUMTANK]` (244), land, and `Fighter` (289), air, read by
/// `rubric.py --tables 3`.
/// Item 3771: 261 -> 262, the Roman Modern pair whole on its first try at
/// 5234 — `Heavy Machine Gun[HVYMACHINEGUNGERMAN]` (126), land, the
/// refill's never-seen line (§377), read by `rubric.py --tables 3`.
/// Item 3782: 262 -> 263, the Turkish Information pair whole at 5036 —
/// `Jet Fighter[TORNADODES]` (298), air, the line item 3772 booked and
/// found fielded while the pair parted (§378); `find_unit_with_radius`'s
/// disc closed the word (§378.2), read by `rubric.py --tables 3`.
/// Item 3792: 263 -> 275, the two melees whole at 2600 read as lockstep
/// games (`Melee` literals, GOLDEN §149.13): eleven land lines and a gaia
/// animal no lockstep dump had held — `Militia` (66), `Royal Balamob
/// Slingers[BAMOBSLINGERSELITE]` (89), `Barbarians[BARBARIAN]` (154),
/// `Bushi` (158), `Kushite Archers[KUSHARCHERS]` (174), `Apedemak
/// Archers[APEDEMAK]` (176), `Camel Archer[CAMELARCHER]` (191), `Camel
/// Raider[CAMELRAIDER]` (193), `Chariot` (195), `Companion` (231),
/// `Chevalier` (235) and `Herd Bear[HERDBLACKBEAR]` (410), read by
/// `rubric.py --tables 3`.
/// The sixty-fifth pass: 275 -> 285, the third melee whole at 2600 (item
/// 3836, its close 0 off by 3841) read as a lockstep game — ten air,
/// missile and Modern land lines (`Partisan` 68, `MG42` 130, `Recoilless
/// Gun` 144, `Jet Fighter Bomber` 309, `Stealth Bomber` 306, `Advanced
/// Fighter` 301, `Eagle Fighter` 303, `Fighter Bomber` 308, `V2 Rocket`
/// 313, `Cruise Missile` 314); 17 never: three unnameable by `add` (296,
/// 312, 78), the two sea lines (332, 351), five land lines no lobby fields
/// (67, 124, 175, 192, 194), Boadicea and six gaia animals; read by
/// `rubric.py --record "the sixty-fifth pass"`.
/// Item 3866: 285 -> 293. The base already read 292 — the fourth melee
/// whole at 2600 (item 3862) read as a lockstep game and never re-pinned:
/// `Fluyt` 332, `Aircraft Carrier` 351, `Minuteman` 67, `Royal Kushite
/// Archers` 175, `Heavy Camel Archer` 192, `Camel Corps` 194 and a gaia
/// animal — and the Spanish Information pair whole at 3500 adds `Elite
/// Special Forces[ELITESPECIALSPANISH]` (78), standing from the start
/// (§380, GOLDEN §154); 9 never: 296, 312, 124, Boadicea and five gaia
/// animals; read by `rubric.py --tables 3`. Item 3867: 293 -> 294, the
/// German Industrial Moderate pair whole at 4784 adds `Machine
/// Gun[MACHINEGUNGERMAN]` (124), first standing on block 4601 (§381,
/// GOLDEN §154.1 3); 8 never: 296, 312, Boadicea and five gaia animals.
/// Item 3873: 294 -> 296, the fifth melee whole at 2600 (its close 0 off)
/// adds `Jet Fighter[MIRAGE]` (296, who 1 from block 1601) and `Attack
/// Helicopter[HIND]` (312, who 2 from 1501), each out of a computer's
/// `add`ed Airbase (GOLDEN §156, §156.1); 6 never; read by `rubric.py
/// --tables 3`.
pub const RUBRIC_UNIT_TYPES_SEEN: usize = 296;
/// `unitrules.xml`'s records.
pub const RUBRIC_UNIT_TYPES: usize = 364;
/// Records no skirmish trains: `TRIBE_MASK` all zero, so
/// `LeaderData::tribe_can_type` answers 0 for every nation (`docs/TECH.md`,
/// "Nation variants"), and not gaia (the types dump's loaded `age` −1, the
/// map's animals) — the `CTWE`/`CTWW` variants, the named heroes, the
/// barbarian and scenario records (`docs/RUBRIC.md`, "The denominator").
pub const RUBRIC_UNIT_TYPES_EXCLUDED: usize = 62;
// The rubric's parts are counts of their totals (checked at compile time).
const _: () = assert!(
    RUBRIC_AGES_HELD <= 8
        && RUBRIC_GROUPS_FULL <= RUBRIC_GROUPS
        && RUBRIC_TERRITORY_PORTED + RUBRIC_TERRITORY_REPLACED + RUBRIC_TERRITORY_OPEN
            <= SIMULATION_FUNCTIONS
        && RUBRIC_UNIT_TYPES_EXCLUDED <= RUBRIC_UNIT_TYPES
        && RUBRIC_UNIT_TYPES_SEEN <= RUBRIC_UNIT_TYPES - RUBRIC_UNIT_TYPES_EXCLUDED
        && RUBRIC_LOCKSTEP_BYTES_TENTHS <= 1000
);

#[cfg(test)]
mod tests {
    use super::*;

    /// The number the census measures from `json`'s key `"<key>": N`.
    fn field(json: &str, key: &str) -> Option<usize> {
        let at = json.find(&format!("\"{key}\":"))? + key.len() + 3;
        json[at..]
            .trim_start()
            .split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    }

    /// **The territory's pins are the rubric record's last row** (the pass
    /// of 2026-12-07, `docs/DECISIONS.md` entry 178 §8). A pass records its
    /// row with `tools/rubric.py --record` and re-pins `RUBRIC_TERRITORY_*`
    /// and the queue's `Rubric:` line from it by hand; the pass of
    /// 2026-12-06, second, recorded 747 · 331 · 562 and left the pins and
    /// the line at 740 · 331 · 569, and the handoff's own test agreed, since
    /// it reads the line against the pins. Read off `docs/audit/rubric.tsv`
    /// by its header's column names. Seen red on that row before the re-pin.
    #[test]
    fn the_territory_s_pins_are_the_rubric_record_s_last_row() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/audit/rubric.tsv");
        let tsv = std::fs::read_to_string(path).expect("docs/audit/rubric.tsv");
        let mut rows = tsv.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let header: Vec<&str> = rows.next().expect("a header").split('\t').collect();
        let last: Vec<&str> = rows
            .next_back()
            .expect("a pass's row")
            .split('\t')
            .collect();
        assert_eq!(
            header.len(),
            last.len(),
            "the last row has the header's columns"
        );
        let cell = |name: &str| -> usize {
            let at = header
                .iter()
                .position(|h| *h == name)
                .unwrap_or_else(|| panic!("no column `{name}`"));
            last[at]
                .parse()
                .unwrap_or_else(|_| panic!("`{name}` of {}: {}", last[1], last[at]))
        };
        assert_eq!(
            (cell("ported"), cell("replaced"), cell("open")),
            (
                RUBRIC_TERRITORY_PORTED,
                RUBRIC_TERRITORY_REPLACED,
                RUBRIC_TERRITORY_OPEN
            ),
            "`{}` recorded this territory and `census::RUBRIC_TERRITORY_*` reads another: the pass \
             re-pins the three and the queue's `Rubric:` line from its own row (docs/LOOP.md, act 7)",
            last[1]
        );
    }

    /// **The simulation layer's backed share is the pinned one**, measured
    /// by `tools/census.py --layers --json` on this tree. Made to fail first
    /// with the pin moved by one.
    #[test]
    fn the_census_s_simulation_share_is_pinned() {
        let home = std::env::var("HOME").unwrap_or_default();
        let index = format!("{home}/ghidra-projects/decomp/INDEX.tsv");
        if !std::path::Path::new(&index).is_file() {
            eprintln!("skipping: no {index} (the Ghidra export is not on this machine)");
            return;
        }
        let Some(install) = crate::testenv::install_root() else {
            eprintln!("skipping: no install (set RON_INSTALL) for sbl/rise.pdb");
            return;
        };
        let pdb = format!("{install}/sbl/rise.pdb");
        if !std::path::Path::new(&pdb).is_file() {
            eprintln!("skipping: no {pdb}");
            return;
        }
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let out = std::process::Command::new("python3")
            .arg(format!("{root}/tools/census.py"))
            .args(["--layers", "--json", "--index", &index, "--pdb", &pdb])
            .output()
            .expect("python3 runs");
        let text = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.contains("no llvm-pdbutil") {
                eprintln!("skipping: {err}");
                return;
            }
            panic!("census.py --layers failed: {err}");
        }
        let measured = (
            field(&text, "simulation_backed").expect("simulation_backed"),
            field(&text, "simulation_port_backed").expect("simulation_port_backed"),
            field(&text, "simulation_functions").expect("simulation_functions"),
        );
        assert_eq!(
            measured,
            (
                SIMULATION_BACKED,
                SIMULATION_PORT_BACKED,
                SIMULATION_FUNCTIONS
            ),
            "the census moved: re-pin `census::SIMULATION_BACKED`, \
             `SIMULATION_PORT_BACKED` and `SIMULATION_FUNCTIONS` to (backed, port, \
             functions) as measured, and the handoff's `Census:` line with them"
        );
    }

    #[test]
    fn a_measured_field_is_read_whole() {
        let json = r#"{"layers": {}, "simulation_backed": 45, "simulation_port_backed": 9, "simulation_functions": 3611}"#;
        assert_eq!(field(json, "simulation_backed"), Some(45));
        assert_eq!(field(json, "simulation_port_backed"), Some(9));
        assert_eq!(field(json, "simulation_functions"), Some(3611));
        assert_eq!(field(json, "simulation"), None);
    }
}
