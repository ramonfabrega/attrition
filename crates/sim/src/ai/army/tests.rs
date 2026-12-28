/// §4.1's coin, all four outcomes: a citizen leaving a building spends
/// nothing, a **scout** spends one draw on the `% 2` arm, a **Bark**
/// one on the `% 3` arm, and a **spy** joins with no draw at all.
///
/// The whole point of the predicate is that the site is *rare*: it is
/// reached eleven times in run54's 24,000 frames, and the citizen row
/// here is why. A version that threw the coin for every AI unit passes
/// the scout and Bark rows and fails the other two.
#[test]
fn come_out_s_army_coin_is_thrown_by_the_two_scout_lineages_alone() {
    use crate::ai::ai_load::uflags2;

    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 2);
    sim.world.fill_region(
        crate::world::Terrain::Land,
        crate::world::Cell::new(0, 0),
        crate::world::Cell::new(7, 7),
    );
    sim.cities.nation[1].human = false;

    let make = |sim: &mut crate::Sim, flags2: u32, tree: Option<crate::tech::TypeId>| {
        let t = sim.add_unit_type(crate::UnitType {
            hits: 40,
            ..crate::UnitType::default()
        });
        sim.tables.unit_types[t].cols.unit_flags2 = flags2;
        sim.tables.unit_types[t].tree = tree;
        let index = sim
            .find_free(1, crate::UNIT_BASE, crate::BUILD_BASE)
            .unwrap();
        let mut u = crate::Unit::new(1, index, crate::world::Pos::new(384, 384), 40);
        u.ty = Some(t);
        sim.add_unit(u)
    };

    // A plain citizen: neither `is_special` nor `is(BARK)`, and no
    // draw — this is the row that keeps the site rare.
    let citizen = make(&mut sim, 0, None);
    let before = sim.rng.seed;
    sim.come_out_join_army(citizen);
    assert_eq!(sim.rng.seed, before, "a citizen throws no coin");
    assert!(sim.army_of(citizen).is_none());

    // A scout: `is_special` is `is(SCOUT)` folded into `unit_flags2`.
    let scout = make(&mut sim, uflags2::FLAG2_SCOUT, None);
    let before = sim.rng.seed;
    sim.come_out_join_army(scout);
    assert_ne!(sim.rng.seed, before, "the scout arm's `% 2`");

    // A Bark: the naval-scout lineage, the `% 3` arm, and no
    // `unit_flags2` bit of its own.
    let bark = make(&mut sim, 0, Some(0x143));
    let before = sim.rng.seed;
    sim.come_out_join_army(bark);
    assert_ne!(sim.rng.seed, before, "the Bark arm's `% 3`");

    // A spy: the draw-free arm, and the only one that always joins.
    let spy = make(&mut sim, 0, Some(0x3a));
    let before = sim.rng.seed;
    sim.come_out_join_army(spy);
    assert_eq!(sim.rng.seed, before, "the `is(SPY)` arm spends nothing");
    // It reaches `add_to_army` unconditionally; whether a slot comes
    // back is that function's own business, and this bare world has no
    // city to seed one at (§4).
    assert!(sim.army_of(spy).is_none(), "no city, so no army to seed");

    // The human's own units never reach any of it.
    let index = sim
        .find_free(0, crate::UNIT_BASE, crate::BUILD_BASE)
        .unwrap();
    let t = sim.units[scout].ty.unwrap();
    let mut h = crate::Unit::new(0, index, crate::world::Pos::new(384, 384), 40);
    h.ty = Some(t);
    let h = sim.add_unit(h);
    let before = sim.rng.seed;
    sim.come_out_join_army(h);
    assert_eq!(sim.rng.seed, before, "`unit_masks & 0x40000` gates it");
}

use super::*;

fn sim_with_city() -> (Sim, usize) {
    sim_with_city_slots(2)
}

fn sim_with_city_slots(slots: usize) -> (Sim, usize) {
    let mut sim = Sim::new(
        crate::core::tuning::Tuning::RON,
        crate::world::World::new(60, 60),
        slots,
    );
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let pos = Pos::new(0x3000, 0x3000);
    let b = sim.add_building(1, pos, 1);
    let c = sim.cities.cities.len();
    sim.cities.cities.push(crate::cities::city::City {
        alive: true,
        owner: 1,
        race: Some(1),
        founder: 1,
        building: b,
        members: Vec::new(),
        reg: None,
        pos,
        capital: true,
        founding_capital: true,
        was_founding_capital: false,
        unassimilated: false,
        no_heal: false,
        attacking: false,
        ever_attacked: false,
        alarm: false,
        no_muster: false,
        was_capital: 0,
        capture_stamp: 0,
        assimilation_timer: 0,
        attack_stamp: 0,
        reduce_stamp: 0,
        raid_stamp: 0,
        scouted: 0,
        capture_strength: 0,
        pop: 1,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    });
    (sim, c)
}

#[test]
fn census_seeds_armies_in_region_order_not_city_creation_order() {
    let (mut sim, c) = sim_with_city();
    sim.cities.cities[c].reg = Some(6);
    for region in [11, 5] {
        let mut city = sim.cities.cities[c].clone();
        city.reg = Some(region);
        city.capital = false;
        sim.cities.cities.push(city);
    }
    sim.census_seed_army(1);
    let armies: Vec<_> = sim.ai.armies[1]
        .valid()
        .map(|(slot, a)| (slot, a.reg, a.city))
        .collect();
    assert_eq!(
        armies,
        vec![
            (0, Some(5), Some(2)),
            (1, Some(6), Some(0)),
            (2, Some(11), Some(1))
        ]
    );
    assert!(
        sim.ai.armies[1].list[1].ticks_on(250),
        "region six gets slot one's phase, independent of city order"
    );
}

/// **The strength terms skip a decoy** (twenty-fourth pass, group 1):
/// `GroupData::count`'s `COUNT_NON_DECOY_TYPE` skips every decoy, so the
/// hoplite term does too; `COUNT_SIEGE` skips a decoy only under
/// computer control (`unit_masks & 0x40001 == 0x40001`).
#[test]
fn the_hoplite_and_siege_terms_skip_decoys() {
    for (human, siege_expected) in [(false, 2), (true, 3)] {
        let (mut sim, c) = sim_with_city();
        sim.cities.nation[1].human = human;
        let hop = soldier_type(&mut sim);
        sim.tables.unit_types[hop].cols.role |= role::ROLE_HOPLITE;
        let ram = soldier_type(&mut sim);
        sim.tables.unit_types[ram].combat.siege = true;
        let slot = sim.init_army(1, Some(c));
        for i in 0..3 {
            for t in [hop, ram] {
                let u = put(&mut sim, 1, t, Pos::new(0x3000 + i * 48, 0x3000));
                sim.army_add_unit(1, slot, u);
                sim.units[u].decoy = i == 2;
            }
        }
        assert_eq!(sim.army_count_hoplites(1, slot), 2, "decoys never count");
        assert_eq!(
            sim.army_count_siege(1, slot),
            siege_expected,
            "a decoy siege engine is skipped under computer control only"
        );
    }
}

/// **`find_target` counts no decoy wagon and the joiner's cap counts it**
/// (item 5535): `COUNT_NON_DECOY_TYPE` at `find_target@006f69b0:78`,
/// `COUNT_TYPE` at `find_local_army@006f32e0:80`. Row 2019's army `1/1`
/// holds the wagon `1/80` and the decoy `1/58`, and at one wagon the clause
/// past Military 4 divides an assimilated enemy city's score by ten.
#[test]
fn a_decoy_wagon_is_no_wagon_to_the_target_and_one_to_the_joiner_s_cap() {
    use crate::ai::army::target_gate::{SimGate, TargetGateView};
    let (mut sim, c) = sim_with_city();
    let wagon = soldier_type(&mut sim);
    sim.tables.unit_types[wagon].cols.unit_flags2 |= uflags2::SUPPLY_OR_HERO;
    let slot = sim.init_army(1, Some(c));
    for i in 0..3 {
        let u = put(&mut sim, 1, wagon, Pos::new(0x3000 + i * 48, 0x3000));
        sim.army_add_unit(1, slot, u);
        sim.units[u].decoy = i > 0;
    }
    let joiner = put(&mut sim, 1, wagon, Pos::new(0x3000, 0x3100));
    assert!(
        !sim.army_admits(1, slot, Some(joiner), 3, 2),
        "the cap counts the two decoys"
    );
    let mut gate = SimGate {
        sim: &mut sim,
        who: 1,
        slot,
    };
    assert_eq!(gate.count(0x13, 0x3f), 1, "the target's count skips them");
}

/// **A navy's city filter asks the city's `ocean` too** (twenty-fourth
/// pass, group 4; A5 #31, `6f70b5..6f70e0`): a coastal-region city with no
/// water counted by its owner's census is skipped before its draw.
#[test]
fn a_navy_skips_a_coastal_city_with_no_ocean() {
    let mut draws = Vec::new();
    for (ocean, team_style, start_list) in [
        (0, 1, [0, 1, 2, 3, 4, 5, 6, 7]),
        (3, 1, [0, 1, 2, 3, 4, 5, 6, 7]),
        // `team_style == 2`: an enemy that is neither me, an ally nor the
        // start list's target is skipped whole (group 4; A5 #30).
        (3, 2, [1; 8]),
        (3, 2, [0, 1, 2, 3, 4, 5, 6, 7]),
    ] {
        let (mut sim, c) = sim_with_city();
        sim.ai.lobby.difficulty = 5;
        sim.ai.lobby.team_style = team_style;
        sim.ai.lobby.start_list = start_list;
        sim.ai.ai[1].pers.early_army = 1;
        sim.world
            .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
        sim.cities.cities[c].reg = sim.world.region_of(sim.cities.cities[c].pos.cell());
        let slot = sim.init_army(1, Some(c));
        sim.ai.armies[1].list[slot].navy = true;
        sim.cities.cities[c].no_muster = true;
        let fb = sim.add_building(0, Pos::new(0x6000, 0x3000), 1);
        let mut foe = sim.cities.cities[c].clone();
        foe.owner = 0;
        foe.founder = 0;
        foe.no_muster = false;
        foe.building = fb;
        foe.pos = sim.buildings[fb].pos;
        let fc = sim.cities.cities.len();
        sim.cities.cities.push(foe);
        sim.buildings[fb].city = Some(fc);
        sim.ai.ai[0]
            .city_ai
            .resize(fc + 1, crate::ai::CityAi::default());
        sim.ai.ai[0].city_ai[fc].ocean = ocean;
        sim.declare_war(1, 0);
        let before = sim.rng.seed;
        sim.find_target(1, slot);
        draws.push(sim.rng.seed != before);
    }
    assert_eq!(
        draws,
        [false, true, false, true],
        "the city is drawn for only when its census found water, and under \
             team style 2 only when its owner is the start list's target"
    );
}

/// **An enemy city's `bordering` is its own** (item 3338, `docs/AI.md`
/// §273): `find_target@006f69b0:486`–`489` reads `CityData +0x65` off
/// the city record, which `compute_reg_territory` writes into the
/// city's owner's row. Two enemy cities: B is already this army's
/// target (×8), A borders who=1 in who=0's row (×4, and ×3 twice for
/// a quiet leader and city at a high difficulty) — A wins. Read off the
/// scoring army's own table, A is never bordering and B wins (run973b's
/// 10490: Napata scored 192 against who=1's own cities' 313..347).
#[test]
fn an_enemy_city_s_bordering_is_read_off_its_owner() {
    let (mut sim, c) = sim_with_city();
    sim.ai.lobby.difficulty = 5;
    sim.ai.ai[1].pers.early_army = 1;
    sim.frame = 20_000;
    sim.cities.cities[c].no_muster = true;
    let slot = sim.init_army(1, Some(c));
    let hop = soldier_type(&mut sim);
    sim.tables.unit_types[hop].cols.role |= role::ROLE_HOPLITE;
    for i in 0..4 {
        let u = put(&mut sim, 1, hop, Pos::new(0x3000 + i * 48, 0x3000));
        sim.army_add_unit(1, slot, u);
    }
    let mut foes = Vec::new();
    for x in [0x6000, 0x6800] {
        let fb = sim.add_building(0, Pos::new(x, 0x3000), 1);
        let mut foe = sim.cities.cities[c].clone();
        foe.owner = 0;
        foe.founder = 0;
        foe.capital = false;
        foe.founding_capital = false;
        foe.no_muster = false;
        foe.building = fb;
        foe.pos = sim.buildings[fb].pos;
        let fc = sim.cities.cities.len();
        sim.cities.cities.push(foe);
        sim.buildings[fb].city = Some(fc);
        foes.push((fc, fb));
    }
    let (a, a_b) = foes[0];
    let (_, b_b) = foes[1];
    sim.ai.ai[0]
        .city_ai
        .resize(sim.cities.cities.len(), crate::ai::CityAi::default());
    sim.ai.ai[0].city_ai[a].bordering = 3;
    sim.declare_war(1, 0);
    sim.ai.armies[1].list[slot].status = status::FORMING;
    sim.ai.armies[1].list[slot].target = Some(Obj::Building(b_b));
    sim.find_target(1, slot);
    assert_eq!(
        sim.ai.armies[1].list[slot].target,
        Some(Obj::Building(a_b)),
        "the bordering city, read off its owner"
    );
}

/// **`team_style == 2` narrows the leaders** (group 4; A5 #30): me, the
/// start list's next live leader, or a mutual ally. Seat `k`'s next in a
/// shuffled list (`1 0 3 2 …`, a kept dump's) is not seat `k + 1`.
#[test]
fn the_start_list_s_target_is_the_next_live_leader() {
    let (mut sim, _) = sim_with_city();
    assert_eq!(sim.leader_target(0), 1);
    assert_eq!(sim.leader_target(1), 0, "unseated seats are skipped");
    sim.ai.lobby.start_list = [4, 7, 6, 1, 0, 3, 2, 5];
    assert_eq!(sim.leader_target(1), 0, "the list's order: 6 1 0");
    assert_eq!(sim.leader_target(0), 1, "the list's order: 0 3 2 5 4 7 6 1");
    sim.leaders.defeated[1] = true;
    assert_eq!(sim.leader_target(0), 0, "nobody left but me: me");
}

/// **`get_target` is the original's own, on every set of the living**
/// (item 5606): `tools/recomp/get_target.py` ran `LeaderData::get_target@006da000` on a packet for
/// each of eight leaders, under three lists and 256 sets each.
#[test]
fn each_leader_s_target_is_the_original_s_on_every_set_of_the_living() {
    let (mut sim, _) = sim_with_city();
    let seat = sim.territory.players[0];
    sim.territory.players = vec![seat; 8];
    let digits = |s: &str| -> Vec<usize> {
        s.chars()
            .map(|c| c.to_digit(10).expect("a seat") as usize)
            .collect()
    };
    let mut rows = 0;
    for row in include_str!("get_target.tsv").lines() {
        if row.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = row.split('\t').collect();
        let living = u32::from_str_radix(cells[1], 16).expect("a set");
        sim.ai.lobby.start_list = digits(cells[0]).try_into().expect("eight seats");
        sim.leaders.defeated = (0..8).map(|k| living >> k & 1 == 0).collect();
        let ours: Vec<usize> = (0..8).map(|k| sim.leader_target(k) as usize).collect();
        assert_eq!(
            ours,
            digits(cells[2]),
            "list {} living {}",
            cells[0],
            cells[1]
        );
        rows += 1;
    }
    assert_eq!(rows, 768);
}

/// **An army is sent at its leader's target and at no other rival**, on
/// lists that are no identity (item 5606, `docs/RECGAME.md` §243.4):
/// `Army::find_target@006f69b0:169` spells the walk out itself, and the
/// leader it lets through is [`Sim::leader_target`]'s.
#[test]
fn an_army_goes_to_the_kept_list_s_target() {
    use crate::ai::army::target_gate::{SimGate, target_leader_gate};
    let (mut sim, c) = sim_with_city_slots(4);
    sim.ai.lobby.difficulty = 5;
    sim.ai.ai[1].pers.early_army = 1;
    for (a, b) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))) {
        sim.leaders.at_war[a][b] = a != b;
    }
    let slot = sim.init_army(1, Some(c));
    let passes = |sim: &Sim| -> Vec<usize> {
        let mut s = sim.clone();
        (0..4)
            .filter(|&i| {
                let mut gate = SimGate {
                    sim: &mut s,
                    who: 1,
                    slot,
                };
                i != 1 && matches!(target_leader_gate(&mut gate, i), Ok(Some(_)))
            })
            .collect()
    };
    assert_eq!(passes(&sim), [0, 2, 3], "another style: every rival");
    sim.ai.lobby.team_style = 2;
    for (list, target) in [
        ([3, 2, 5, 4, 7, 6, 1, 0], 0),
        ([5, 4, 7, 6, 1, 3, 0, 2], 3),
        ([1, 0, 3, 2, 5, 4, 7, 6], 0),
        ([0, 1, 2, 3, 4, 5, 6, 7], 2),
    ] {
        sim.ai.lobby.start_list = list;
        assert_eq!(sim.leader_target(1), target, "{list:?}");
        assert_eq!(passes(&sim), [usize::from(target)], "{list:?}");
    }
}

/// **An army's pushed group is normalized by `add_group`** (item 4242):
/// `Army::add_unit@006f9f40`'s push arm hands the slot to
/// `Army::add_group@006f8c00`, which calls the record's vslot `+0x8`,
/// `Group::get_num_cap` (`6f8dae`); a group of fewer than four is
/// `normalize`d whole, so `find_role` and the speed tail run on the copy
/// `copy_group` left. The minted game's Longbowmen `1/24..1/26`, pushed
/// into army 1/1 on 6780, read `role` 0x150c00 and speed 26 on run1592.
#[test]
fn an_army_s_pushed_group_takes_add_group_s_normalize() {
    use crate::ai::ai_load::role;
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    sim.tables.unit_types[t].cols.role |= role::ROLE_HOPLITE;
    let slot = sim.init_army(1, Some(c));
    let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, u);
    let st = &sim.ai.armies[1].list[slot].group;
    assert!(st.pool.is_some(), "the push seats the group");
    assert_eq!(st.role, role::ROLE_HOPLITE, "find_role ran");
    assert_eq!((st.speed, st.new_speed), (25, 25), "the speed tail ran");
    assert_eq!(sim.units[u].group_ptr, st.pool, "the member names the slot");
    assert_eq!(
        sim.ai.armies[1].list[slot].units,
        vec![u],
        "the prune kept it"
    );
}

/// **A full pool's takeover leaves the old group seated** (group 4; A5
/// #10): `Army::init` touches no group, so the evicted army's members
/// still name a group the pool holds.
#[test]
fn taking_over_a_valid_slot_orphans_its_group() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, u);
    let pool = sim.ai.armies[1].list[slot].group.pool;
    assert!(pool.is_some(), "the unit is seated");
    sim.army_init(1, slot, Some(c));
    assert!(
        sim.orders
            .pushed
            .iter()
            .any(|x| x.who == 1 && x.state.pool == pool && x.list.contains(&u)),
        "the old group stays in the pool"
    );
}

/// **The recount's `remove_group` leaves the emptied record on its index**
/// (item 4676, `docs/RECGAME.md` §14.4): `Army::normalize@006f9b50`
/// removes a linked group whose last member died, and
/// `Army::remove_group@006f8b50` writes only its `army` −1. The groups
/// line prints that record on the slot (`army` −1, its own `who` and
/// `stamp`), not the stale empty entry the slot held before the army took
/// it, and the army's next join pushes a fresh group.
#[test]
fn the_recount_removes_an_emptied_group_and_leaves_its_record_on_the_slot() {
    use crate::groups::group::{GroupState, Pushed};
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, u);
    let s = sim.ai.armies[1].list[slot].group.pool.expect("seated");
    {
        let st = &mut sim.ai.armies[1].list[slot].group;
        st.stamp = 1523;
        st.order_num = 4;
    }
    // The empty entry the slot held before the army took it (row 88's 741).
    sim.orders.pushed.push(Pushed {
        who: 1,
        list: Vec::new(),
        state: GroupState {
            pool: Some(s),
            stamp: 741,
            ..GroupState::default()
        },
        builds: Vec::new(),
    });
    sim.units[u].health = 0;
    sim.army_normalize(1, slot);
    let id = 64 + i16::from(s);
    let line = sim.checksum_groups();
    let rec = line
        .ranges
        .iter()
        .find(|r| r.record == id && r.field == "id..march")
        .expect("the slot's record");
    // The walk starts at `+0x4`: the field at `+f` is `bytes[f − 4..]`.
    let word = |f: usize| i32::from_le_bytes(rec.bytes[f - 4..f].try_into().unwrap());
    assert_eq!(word(0x8), -1, "`remove_group` writes `army` −1");
    assert_eq!(word(0x14), 1523, "the army's record, not the stale 741");
    assert_eq!(word(0x2c), 4, "its `order_num` stands");
    assert_eq!(rec.bytes[0x4a - 4], 1, "`who` stands");
    assert!(
        sim.ai.armies[1].list[slot].group.pool.is_none(),
        "the army holds no group, so its next join pushes"
    );
}

/// **A building group pushed onto an army's slot is the slot's record when
/// the recount drops it** (item 5022, `docs/RECGAME.md` §20.5):
/// `copy_group` writes the slot's one record and leaves its `army`, so
/// `Army::normalize@006f9b50` asks the pushed record, removes it for its
/// `buildings` byte (`+0x49`), and `Army::remove_group@006f8b50` writes
/// `army` −1 on it. Row 81's who=2: `city_struck_alarm` pushes `[2/2033]`
/// onto army 0's emptied slot 3 (record 131) on 3825, and run1978's record
/// reads the building group on 3826 (`num` 1, `stamp` 3825), where the
/// army's emptied record seated over it printed `num` 0, `stamp` 1658.
///
/// Made to fail with the push's arm removed: the slot prints the army's
/// emptied record, `num` 0 and `stamp` 1658.
#[test]
fn a_building_push_onto_an_army_s_emptied_slot_keeps_the_slot_when_the_recount_drops_it() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, u);
    let s = sim.ai.armies[1].list[slot].group.pool.expect("seated");
    sim.ai.armies[1].list[slot].group.stamp = 1658;
    // The army's member no longer names the slot, so `get_num` reads 0 and
    // `get_open_slot` hands the slot out; another slot was pushed last.
    sim.units[u].group_ptr = None;
    sim.orders.last_group[1] = if s == 0 { 45 } else { 0 };
    let b = sim.add_building(1, Pos::new(0x2000, 0x2000), 0);
    sim.frame = 3825;
    sim.push_buildings_group(1, &[b]);
    assert_eq!(sim.orders.last_group[1], s, "the push took the army's slot");
    assert!(sim.ai.armies[1].list[slot].valid, "the army still names it");
    sim.army_normalize(1, slot);
    assert!(
        sim.ai.armies[1].list[slot].group.pool.is_none(),
        "the recount dropped the army's group"
    );
    let id = 64 + i16::from(s);
    let line = sim.checksum_groups();
    let rec = line
        .ranges
        .iter()
        .find(|r| r.record == id && r.field == "id..march")
        .expect("the slot's record");
    let word = |f: usize| i32::from_le_bytes(rec.bytes[f - 4..f].try_into().unwrap());
    assert_eq!(word(0x8), -1, "`army` −1");
    assert_eq!(word(0xc), 1, "the building group's `num`");
    assert_eq!(word(0x14), 3825, "the push's `stamp`, not the army's 1658");
    assert_eq!(rec.bytes[0x49 - 4], 1, "`buildings`");
}

/// **A building pushed again onto an army's emptied slot equals the record
/// there** (item 5120, `docs/RECGAME.md` §37): `Groups::push_group@0070f9e0`
/// asks `Group::equals_group@00708000` of `last_group`'s record alone —
/// `who`, the count, `buildings` and the list — and no army. Row 92's who=7
/// pushed `[7/2000]` onto army 2's emptied slot 8 (record 456) on 6942,
/// and the AI's `queue_up` on 6978 pushes `[7/2000]` again before the
/// army's recount: theirs reuses 456 and writes nothing (run2209's groups
/// sum on 6979 is ours with record 463 and `last_group[7]` held at 6978),
/// where ours refused the army's slot and seated record 463.
///
/// Made to fail with the army refusal restored: the second push takes
/// another slot.
#[test]
fn a_building_pushed_again_onto_an_army_s_emptied_slot_reuses_it() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, u);
    let s = sim.ai.armies[1].list[slot].group.pool.expect("seated");
    sim.units[u].group_ptr = None;
    sim.ai.armies[1].list[slot].units.clear();
    sim.orders.last_group[1] = if s == 0 { 45 } else { 0 };
    let b = sim.add_building(1, Pos::new(0x2000, 0x2000), 0);
    sim.frame = 6942;
    sim.push_buildings_group(1, &[b]);
    assert_eq!(sim.orders.last_group[1], s, "the push took the army's slot");
    assert!(sim.ai.armies[1].list[slot].valid, "the army still names it");
    let pushed = sim.orders.pushed.len();
    let before = sim.checksum_groups();
    sim.frame = 6978;
    sim.push_buildings_group(1, &[b]);
    assert_eq!(
        sim.orders.last_group[1], s,
        "equals_group reuses the army's slot"
    );
    assert_eq!(sim.orders.pushed.len(), pushed, "no slot is seated");
    assert_eq!(
        sim.checksum_groups().adler(),
        before.adler(),
        "the groups line is unchanged"
    );
}

#[test]
fn target_strength_counts_living_nondecoy_cavalry_lineage() {
    use crate::tech::{TypeDef, UnitTraits};
    for (last_decoy, last_dead, expected) in [(false, false, 4), (true, false, 3), (false, true, 3)]
    {
        let (mut sim, c) = sim_with_city();
        sim.ai.lobby.difficulty = 5;
        sim.ai.ai[1].pers.early_army = 1;
        sim.world
            .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
        sim.cities.cities[c].reg = sim.world.region_of(sim.cities.cities[c].pos.cell());
        let root = sim
            .tables
            .tech_tree
            .add(TypeDef::unit("Cataphract", UnitTraits::default()));
        let upgrade = sim
            .tables
            .tech_tree
            .add(TypeDef::unit("Knight", UnitTraits::default()).from(root));
        sim.tables.tech_tree.roles.cataphract = Some(root);
        let t = soldier_type(&mut sim);
        sim.tables.unit_types[t].tree = Some(upgrade);
        let slot = sim.init_army(1, Some(c));
        for i in 0..4 {
            let u = put(&mut sim, 1, t, Pos::new(0x3000 + i * 48, 0x3000));
            sim.army_add_unit(1, slot, u);
            if i == 3 {
                sim.units[u].decoy = last_decoy;
                if last_dead {
                    sim.units[u].health = 0;
                }
            }
        }
        assert_eq!(sim.army_count_cataphracts(1, slot), expected);
        sim.cities.cities[c].no_muster = true;
        let fb = sim.add_building(0, Pos::new(0x6000, 0x3000), 1);
        let mut foe = sim.cities.cities[c].clone();
        foe.owner = 0;
        foe.founder = 0;
        foe.no_muster = false;
        foe.building = fb;
        foe.pos = sim.buildings[fb].pos;
        let fc = sim.cities.cities.len();
        sim.cities.cities.push(foe);
        sim.buildings[fb].city = Some(fc);
        sim.declare_war(1, 0);
        sim.find_target(1, slot);
        assert_eq!(
            sim.ai.armies[1].list[slot].target == Some(Obj::Building(fb)),
            expected == 4,
            "only four live real cavalry admit an enemy city"
        );
    }
}

/// [`sim_with_city`] at difficulty 5, at war with player 0, whose one
/// city one cell-region away is my city's clone; my capital is under
/// attack, so it scores `×10 ×10` over its draw. An army of four
/// hoplites at my city, and the enemy city's building, are returned.
fn sim_with_rival_city() -> (Sim, usize, usize) {
    let (mut sim, c) = sim_with_city();
    sim.ai.lobby.difficulty = 5;
    sim.ai.ai[1].pers.early_army = 1;
    sim.world
        .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
    sim.cities.cities[c].reg = sim.world.region_of(sim.cities.cities[c].pos.cell());
    sim.cities.cities[c].no_heal = true;
    let hop = soldier_type(&mut sim);
    sim.tables.unit_types[hop].cols.role |= role::ROLE_HOPLITE;
    let slot = sim.init_army(1, Some(c));
    for i in 0..4 {
        let u = put(&mut sim, 1, hop, Pos::new(0x3000 + i * 48, 0x3000));
        sim.army_add_unit(1, slot, u);
    }
    let fb = sim.add_building(0, Pos::new(0x6000, 0x3000), 1);
    let mut foe = sim.cities.cities[c].clone();
    foe.owner = 0;
    foe.founder = 0;
    foe.no_heal = false;
    foe.building = fb;
    foe.pos = sim.buildings[fb].pos;
    let fc = sim.cities.cities.len();
    sim.cities.cities.push(foe);
    sim.buildings[fb].city = Some(fc);
    sim.declare_war(1, 0);
    // `declare_war` retargets the armies; the call under test starts
    // from none.
    sim.ai.armies[1].list[slot].target = None;
    (sim, slot, fb)
}

/// **`about_to_win`** (`find_target@006f69b0`, `local_34`, the `imul
/// 0x64` at `6f79de`): while my territory timer runs an enemy's city
/// scores a hundred times over — French East Indies' Napata on 15088,
/// 20040 against Paris's 345 on run649's packet (item 1487).
#[test]
fn my_running_territory_timer_makes_an_enemy_city_the_target() {
    for (timer, enemy_wins) in [(0, false), (1, true)] {
        let (mut sim, slot, fb) = sim_with_rival_city();
        sim.ai.ai[1].popwin_timer = timer;
        sim.find_target(1, slot);
        assert_eq!(
            sim.ai.armies[1].list[slot].target == Some(Obj::Building(fb)),
            enemy_wins,
            "timer {timer}: my attacked capital wins unless the timer runs"
        );
        assert_eq!(sim.ai.ai[0].attacked_by == 1, enemy_wins, "the stamp");
    }
}

/// **A wagon-less army past Military 2 is weak** (`local_54`,
/// `6f6a1b..6f6a6b`) while its leader can have a wagon at all: it
/// scores no enemy city. French East Indies' army 0 on 14332..14844
/// carries none and leaves Napata alone under a running timer; army 6
/// carries one on 15088 and takes it (item 1487).
#[test]
fn a_wagonless_army_past_military_two_scores_no_enemy_city() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};
    for (wagon, enemy_wins) in [(false, false), (true, true)] {
        let (mut sim, slot, fb) = sim_with_rival_city();
        sim.ai.ai[1].popwin_timer = 1;
        // My capital untroubled: an enemy city one wagon short of two
        // still loses a tenth past Military 2, and wins at that.
        sim.cities.cities[0].no_heal = false;
        let mut tree = TechTree::default();
        while tree.types.len() <= SUPPLYWAGON {
            let mut d = TypeDef::unit("Unit", UnitTraits::default());
            d.tribe_mask = u32::MAX;
            tree.add(d);
        }
        sim.set_tech_tree(tree);
        sim.tech[1].epoch[crate::tech::Line::Military.index()] = 3;
        // Past `early_army`'s Military 2 the gate wants seven standard.
        sim.ai.armies[1].list[slot].num_standard = 7;
        if wagon {
            let t = soldier_type(&mut sim);
            sim.tables.unit_types[t].cols.unit_flags2 |= uflags2::SUPPLY_OR_HERO;
            let u = put(&mut sim, 1, t, Pos::new(0x3000, 0x3030));
            sim.army_add_unit(1, slot, u);
        }
        sim.find_target(1, slot);
        assert_eq!(
            sim.ai.armies[1].list[slot].target == Some(Obj::Building(fb)),
            enemy_wins,
            "wagon {wagon}: the enemy city is scored only with a wagon"
        );
    }
}

// ---- the order-issuing half (§8, §9, §11, §14; docs/GROUPS.md) ----

fn soldier_type(sim: &mut Sim) -> usize {
    sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: crate::combat::Profile {
            attack: 15,
            uber_size: 1,
            // `role & 0x10000`: `FILTER_COMBAT`'s unit arm (`0067debf`)
            // keeps an attack and the combat role (item 4691).
            combat_role: true,
            ..crate::combat::Profile::default()
        },
        ..crate::UnitType::default()
    })
}

fn put(sim: &mut Sim, who: Player, ty: usize, p: Pos) -> usize {
    let index = i16::try_from(sim.units.len()).unwrap();
    let hits = sim.tables.unit_types[ty].hits;
    let mut u = crate::Unit::new(who, index, p, hits);
    u.ty = Some(ty);
    u.on_map = true;
    u.kind = sim.tables.unit_types[ty].kind;
    u.movement.speed = 25;
    u.movement.turning = crate::movement::Turning {
        type_turn_speed: crate::movement::degrees_to_angle(45).0,
        packed: false,
        instant_from_stop: true,
        wide_limit: false,
    };
    sim.add_unit(u)
}

/// **A record `Army::init` takes over still names its army** (item 5229,
/// `docs/RECGAME.md` §109): with all sixteen slots valid, `init_army`
/// re-initialises the one with fewest units, and `Army::init@006f9000`
/// writes no group's `army` (`+0x8`). The old group stays on its pool
/// index naming the army `Army::add_group@006f8c00` wrote — run2434's
/// records 411, 420 and 423 read `army` 13 on 9689 — while the unit is in
/// no army (`Object::get_army` asks the army's own list).
#[test]
fn a_record_army_init_takes_over_still_names_the_army() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let mut first = Vec::new();
    for i in 0..SLOTS as i32 {
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x2000 + i * 0x200, 0x3000));
        sim.army_add_unit(1, slot, u);
        first.push((slot, u));
    }
    let (slot, old) = first[SLOTS - 1];
    let pool = sim.ai.armies[1].list[slot]
        .group
        .pool
        .expect("a pushed group");
    let id = 64 + usize::from(pool);
    assert_eq!(sim.group_slot_image(id).0[1], slot as i64, "linked before");
    let again = sim.init_army(1, Some(c));
    assert_eq!(again, slot, "the fewest units, ties to the later slot");
    let (f, members) = sim.group_slot_image(id);
    assert_eq!(members.len(), 1, "the old group keeps its member");
    assert_eq!(f[1], slot as i64, "and its record still names the army");
    assert_eq!(sim.army_of(old), None, "while the unit is in no army");
}

/// **A push onto a record `Army::init` took over keeps its army** (item
/// 5337, `docs/RECGAME.md` §180): `Groups::copy_group@006fa690` writes no
/// `+0x8`, so once the record's member dies, the next push that
/// `get_open_slot` hands it keeps naming the army until an
/// `Army::add_group` writes its own. Row 57's who=6 army 14 was taken over
/// with record 402 holding `[130]`; 130 died, and the Corvette `6/68`'s push
/// on 19683 took the record: run2524 prints `army` 14 on 19684.
#[test]
fn a_push_onto_a_record_army_init_took_over_keeps_its_army() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let mut first = Vec::new();
    for i in 0..SLOTS as i32 {
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x2000 + i * 0x200, 0x3000));
        sim.army_add_unit(1, slot, u);
        first.push((slot, u));
    }
    let (slot, old) = first[SLOTS - 1];
    let pool = sim.ai.armies[1].list[slot]
        .group
        .pool
        .expect("a pushed group");
    let id = 64 + usize::from(pool);
    assert_eq!(sim.init_army(1, Some(c)), slot, "the takeover");
    // A push elsewhere, so the taken record is not the last pushed.
    let other = put(&mut sim, 1, t, Pos::new(0x6000, 0x3000));
    let mut g = crate::groups::group::Group::stack(1);
    sim.group_add(&mut g, other);
    assert!(sim.push_group(&mut g, true));
    assert_ne!(sim.orders.last_group[1], pool, "the fixture");
    sim.units[old].health = 0;
    sim.frame += 1;
    let ship = put(&mut sim, 1, t, Pos::new(0x7000, 0x3000));
    let mut g = crate::groups::group::Group::stack(1);
    sim.group_add(&mut g, ship);
    assert!(sim.push_group(&mut g, true));
    assert_eq!(sim.orders.last_group[1], pool, "the push takes the record");
    let (f, members) = sim.group_slot_image(id);
    assert_eq!(
        members.iter().map(|m| m.0).collect::<Vec<_>>(),
        vec![sim.units[ship].index],
        "the push's member"
    );
    assert_eq!(f[1], slot as i64, "and the record still names the army");
}

/// **A push onto a record that keeps its army plans as the army** (item
/// 5339, `docs/RECGAME.md` §181): `Group::action_move_near@00704990` asks
/// the group record's own `+0x8` (`706178`..`70619f`: `cmpl $0x0, 0x8(%eax)`,
/// then `movl $0x1, 0xe85eb0` around `find_wpath`), and `copy_group` never
/// writes it, so a push onto a record that still names an army plans in
/// the pathfinder's `army` mode whether or not that army holds the slot.
/// Row 57's who=6 Fire Lancer `6/89` lands on 20381 and its squad's group is
/// pushed onto record 402, which reads `army` 14 with no army on it: the
/// original's leader search takes the mode, and its path runs west round
/// the shore, 26 steps against 20.
#[test]
fn a_push_onto_a_record_that_keeps_its_army_plans_as_the_army() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let mut first = Vec::new();
    for i in 0..SLOTS as i32 {
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x2000 + i * 0x200, 0x3000));
        sim.army_add_unit(1, slot, u);
        first.push((slot, u));
    }
    let (slot, old) = first[SLOTS - 1];
    let pool = sim.ai.armies[1].list[slot]
        .group
        .pool
        .expect("a pushed group");
    assert_eq!(sim.init_army(1, Some(c)), slot, "the takeover");
    let other = put(&mut sim, 1, t, Pos::new(0x6000, 0x3000));
    let mut g = crate::groups::group::Group::stack(1);
    sim.group_add(&mut g, other);
    assert!(sim.push_group(&mut g, true));
    sim.units[old].health = 0;
    sim.frame += 1;
    let lander = put(&mut sim, 1, t, Pos::new(0x7000, 0x3000));
    let mut g = crate::groups::group::Group::stack(1);
    sim.group_add(&mut g, lander);
    assert!(sim.push_group(&mut g, true));
    assert_eq!(sim.orders.last_group[1], pool, "the push takes the record");
    assert!(
        !sim.ai.armies[1]
            .list
            .iter()
            .any(|a| a.valid && a.num_units != 0 && a.group.pool == Some(pool)),
        "the fixture: no army with units holds the slot"
    );
    assert_eq!(
        sim.pool_record_army(1, pool),
        slot as i64,
        "the record names the army"
    );
    assert!(
        sim.slot_keeps_army_link(&g),
        "the leader's plan reads the record's +0x8 and takes army mode"
    );
}

/// **A push's kill leaves the army's counts** (item 5235, `docs/RECGAME.md`
/// §114): `Groups::push_group@0070f9e0` takes a squad out of the army's
/// group through `Group::kill@00714110`, and neither calls into `Army`, so
/// `num_units` (`+0x10`) is the army's last `Army::normalize`'s until its
/// next. `Armies::init_army@006f36a0` reads it for the fewest: run2434's
/// who=6 army 11 loses three Phalanxes to a push on 9812 and still counts
/// four, so `6/43`'s join on 9813 takes over army 9, not 11.
#[test]
fn a_push_s_kill_leaves_the_army_s_count_for_init_army() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    for i in 0..SLOTS as i32 {
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x2000 + i * 0x200, 0x3000));
        sim.army_add_unit(1, slot, u);
    }
    let last = SLOTS - 1;
    let second = put(&mut sim, 1, t, Pos::new(0x2000, 0x3400));
    sim.army_add_unit(1, last, second);
    sim.army_normalize(1, last);
    assert_eq!(sim.ai.armies[1].list[last].num_units, 2, "the fixture");
    let mut g = crate::groups::group::Group::stack(1);
    sim.group_add(&mut g, second);
    assert!(sim.push_group(&mut g, true));
    assert_eq!(sim.army_of(second), None, "the push takes it out");
    assert_eq!(
        sim.ai.armies[1].list[last].num_units, 2,
        "and the army still counts it"
    );
    assert_eq!(
        sim.init_army(1, Some(c)),
        last - 1,
        "so the fewest is the slot before"
    );
}

/// **`Army::normalize` puts the group's cap back to its leader's
/// speed** (`docs/AI.md` §161): it calls `Group::normalize@00711540`
/// on each of the army's groups, and that ends with `speed =
/// new_speed = UnitData::speed(find_leader)` whatever the members
/// reported. run679's army `1/0` walks at the slow squad's 25 until
/// its periodic normalize on 1434 and at its leader `1/28`'s 47 after.
/// Made to fail first: without the tail the cap stays 25.
#[test]
fn an_army_normalize_resets_its_group_s_cap_to_the_leader_s_speed() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let leader = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let slow = put(&mut sim, 1, t, Pos::new(0x1200, 0x1000));
    sim.units[leader].movement.speed = 47;
    sim.army_add_unit(1, slot, leader);
    sim.army_add_unit(1, slot, slow);
    let g = sim.army_group(1, slot);
    assert_eq!(
        sim.group_find_leader(&g),
        Some(leader),
        "the fixture: a tie on `type_cat` goes to the first"
    );
    // A follower's report has driven both halves down to its 25.
    sim.ai.armies[1].list[slot].group.speed = 25;
    sim.ai.armies[1].list[slot].group.new_speed = 25;
    assert_eq!(sim.group_speed_of(slow), 25);
    sim.army_normalize(1, slot);
    assert_eq!(sim.group_speed_of(slow), 47, "the leader's own speed");
    assert_eq!(
        sim.ai.armies[1].list[slot].group.new_speed, 47,
        "both halves"
    );
}

#[test]
fn do_forming_walks_the_army_to_the_projected_muster_origin() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let b = put(&mut sim, 1, t, Pos::new(0x1200, 0x1000));
    sim.army_add_unit(1, slot, a);
    sim.army_add_unit(1, slot, b);
    sim.ai.armies[1].list[slot].muster = Cell { x: 20, y: 20 };
    sim.ai.armies[1].list[slot].muster_angle = Angle(0);
    sim.do_forming(1, slot);
    // One group, so the origin is the muster cell's centre projected
    // one tile north (§8: `num_groups × 0xc0` along the muster angle,
    // which is 0 — due north, `y − 0xc0`).
    let want = step_along(cell_centre(Cell { x: 20, y: 20 }), Angle(0), 0xc0);
    for u in [a, b] {
        let o = sim
            .current_order(u)
            .expect("an order from do_forming")
            .clone();
        // Two of them in a land formation, so the order the original
        // hands each is a `GroupAttackToOrder` — `GROUP_ATTACK_TO`,
        // not the plain `ATTACK_TO` (item 237; §1.2).
        assert_eq!(o.index(), crate::orders::index::GROUP_ATTACK_TO);
        let crate::orders::Body::Move(m) = o.body else {
            panic!("a move");
        };
        // The destination is the origin snapped to its 48-unit centre
        // (`docs/ORDERS.md` §4.3).
        assert_eq!(m.dest.x.div_euclid(0x30), want.x.div_euclid(0x30));
        assert_eq!(m.dest.y.div_euclid(0x30), want.y.div_euclid(0x30));
    }
}

/// **The retarget forms the army itself** (§9, item 811):
/// `do_marching@006f3df0`'s retarget arm is `find_target(); if found
/// { status |= 0x10; do_forming(); return; }`, and `Army::process`'s
/// dispatch then reads `& 0x10` and forms it **again** on the same
/// tick. So on a retarget tick the army's group is moved twice, and the
/// second move's `get_loc` reads the first one's `(ox, oy)` and order
/// (`docs/ARMY.md` §21). Made to fail first: with the arm's
/// `do_forming` removed, `do_marching` leaves the members with no order.
#[test]
fn a_retarget_forms_the_army_inside_do_marching() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    // An enemy city for `find_target` to pick.
    let foe_pos = Pos::new(0x6000, 0x3000);
    let fb = sim.add_building(0, foe_pos, 1);
    let mut foe = sim.cities.cities[c].clone();
    foe.owner = 0;
    foe.building = fb;
    foe.pos = foe_pos;
    foe.capital = true;
    let fc = sim.cities.cities.len();
    sim.cities.cities.push(foe);
    sim.buildings[fb].city = Some(fc);
    sim.declare_war(1, 0);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let b = put(&mut sim, 1, t, Pos::new(0x1200, 0x1000));
    sim.army_add_unit(1, slot, a);
    sim.army_add_unit(1, slot, b);
    sim.ai.armies[1].list[slot].target = None;
    sim.ai.armies[1].list[slot].status = status::MARCHING;
    sim.do_marching(1, slot);
    assert!(
        sim.ai.armies[1].list[slot].target.is_some(),
        "the fixture: `find_target` found the enemy city"
    );
    assert_ne!(sim.ai.armies[1].list[slot].status & status::FORMING, 0);
    for u in [a, b] {
        let o = sim
            .current_order(u)
            .expect("`do_marching`'s retarget formed the army itself");
        assert_eq!(o.index(), crate::orders::index::GROUP_ATTACK_TO);
    }
}

#[test]
fn a_forming_army_actually_moves_its_units_over_the_ticks() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, a);
    sim.ai.armies[1].list[slot].muster = Cell { x: 30, y: 30 };
    let before = sim.units[a].pos;
    sim.do_forming(1, slot);
    // The order step and the body follow, as `Objects::process_all`
    // runs them; the rest of the tick needs a tech tree this fixture
    // has no use for.
    for f in 0..64 {
        sim.work(a, f);
        sim.process_movement(a);
    }
    assert_ne!(
        sim.units[a].pos, before,
        "the order the group issued is stepped by the order system"
    );
    let d = |p: Pos| {
        vector_dist(
            (p.x - cell_centre(Cell { x: 30, y: 30 }).x).abs(),
            (p.y - cell_centre(Cell { x: 30, y: 30 }).y).abs(),
        )
    };
    assert!(
        d(sim.units[a].pos) < d(before),
        "and it walks toward the muster spot"
    );
}

/// **The emergency is a city alarm, and a soldier never rings it**
/// (§15.8, `docs/COMBAT.md` §23, item 399). Made to fail first in the
/// unit direction: before the fix `do_damage` called
/// `armies_emergency` on any object of another player, so the unit hit
/// below cleared the army's target exactly as the building hit does.
#[test]
fn only_a_hit_on_a_city_s_building_rings_the_emergency() {
    // The witness is `normalize`'s recount, not the cleared target: the
    // tick that follows the clear runs `do_marching` and can find a new
    // one on the same call, exactly as the golden record's `ns 0 -> 1`
    // at 618 showed (`docs/COMBAT.md` §21.4).
    let ticked = |sim: &Sim, slot: usize| sim.ai.armies[1].list[slot].num_standard;
    // A unit of the AI leader takes a hit: nothing happens to its army.
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let victim = put(&mut sim, 1, t, Pos::new(0x5000, 0x5000));
    let foe = put(&mut sim, 0, t, Pos::new(0x5040, 0x5000));
    sim.army_add_unit(1, slot, victim);
    let mark = Obj::Unit(foe);
    let _ = mark;
    sim.ai.armies[1].list[slot].target = Some(mark);
    assert_eq!(
        ticked(&sim, slot),
        0,
        "the army has not been normalized yet"
    );
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Unit(victim),
        Angle(0),
        false,
        0x100,
        false,
        false,
        0,
    );
    assert_eq!(
        ticked(&sim, slot),
        0,
        "a soldier taking a hit rang the emergency: `do_damage`'s \
             `local_30` is set only by the city-alarm arms of the building \
             branch (§15.8)"
    );
    // The same leader's own city building takes one: the army drops its
    // target and ticks.
    let b = sim.cities.cities[c].building;
    // The fixture stands the city up around the building without the
    // back-pointer `Cities::add_to_city` writes; the predicate reads
    // that field, so set it here rather than assert on the fixture.
    sim.buildings[b].city = Some(c);
    sim.buildings[b].combat = Some(crate::combat::Profile::default());
    sim.buildings[b].hits = 1000;
    sim.buildings[b].health = 1000;
    // The alarm is the heavy arm's (item 2235, `docs/GOLDEN.md` §81):
    // the building stands at `hits / 4`, the higher of the two
    // ceilings, and the leader's `capital_stamp` is 0, so the
    // hit comes past the 300-frame cooldown.
    sim.buildings[b].active = true;
    sim.buildings[b].damage = 250;
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Building(b),
        Angle(0),
        false,
        0x100,
        false,
        false,
        301,
    );
    assert_eq!(
        ticked(&sim, slot),
        1,
        "a hit on the AI leader's city building did not reach \
             `Armies::emergency`"
    );
}

/// **The engaged army forms a cell behind its point** (§23, item
/// 1052): `march_to_target`'s origin is `(x, y)` stepped one cell
/// along `muster_angle − 0x80000000`, away from the target
/// (`6f4daa`–`6f4e2b`). The group's `(ox, oy)` is where the move was
/// ordered to. Great Lakes' army 0 on 4860 is the case: point
/// `(3168, 31584)`, one cell south of the human's city, and a muster
/// angle of `−165478400` pointing north at it — the origin is
/// `(3352, 32331)`, south, where stepping forward put it on the city.
/// Made to fail first: with the step along `muster_angle` the record
/// holds `(2983, 30838)`.
#[test]
fn an_engaged_army_forms_a_cell_behind_its_point() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(3168, 31584);
    let foe_pos = Pos::new(3168, 30816);
    let fb = sim.add_building(0, foe_pos, 1);
    sim.buildings[fb].hits = 1200;
    sim.buildings[fb].health = 1200;
    sim.declare_war(1, 0);
    {
        let a = &mut sim.ai.armies[1].list[slot];
        a.pos = p;
        a.muster_angle = Angle(-165_478_400);
        a.target = Some(Obj::Building(fb));
        a.status = status::MARCHING | status::FORMING;
    }
    let mine: Vec<usize> = (0..2)
        .map(|k| put(&mut sim, 1, t, Pos::new(p.x + k * 0x40, p.y - 0x200)))
        .collect();
    for &u in &mine {
        sim.army_add_unit(1, slot, u);
        sim.add_attack_order(u, Obj::Building(fb), QueuePos::New, true, true);
    }
    assert!(
        sim.army_is_engaged(1, slot),
        "the fixture: both are fighting"
    );
    sim.march_to_target(1, slot);
    assert_ne!(
        sim.ai.armies[1].list[slot].status & status::MARCHED,
        0,
        "the orders went out"
    );
    let g = sim.army_group(1, slot);
    let o = sim.gstate(&g).expect("the army's record").o;
    assert_eq!(
        o,
        Pos::new(3352, 32331),
        "a cell behind, away from the city"
    );
    assert_eq!(o, march_origin(p, Angle(-165_478_400)));
}

/// **An unfounded City site nine tenths down is walked to** (item 5315,
/// `docs/RECGAME.md` §168): `march_to_target@006f4d80` tests the target
/// object's `+0x8 & 0x20`, which `SubObject::init` sets from placement on
/// every type of the city lineage. Row 37's who 2 army 0 on 11,512 holds
/// who 5's City site `5/2086` (no city yet, not active) at 1,319 damage of
/// 1,320 hits: theirs walks group 134 to the site's point (41,568,
/// 30,816), and ours, asking for a founded city's centre, ordered the
/// siege at the origin a cell behind. At full hits both take the origin.
#[test]
fn an_unfounded_city_site_nine_tenths_down_is_walked_to() {
    let order = |health: i32| {
        let (mut sim, c) = sim_with_city();
        let t = soldier_type(&mut sim);
        let village = sim.add_build_type(crate::cities::build::BuildType {
            ident: crate::cities::build::Ident::Village,
            ..crate::cities::build::BuildType::default()
        });
        let slot = sim.init_army(1, Some(c));
        let p = Pos::new(3168, 31584);
        let site = Pos::new(3168, 30816);
        let fb = sim.add_building(0, site, 1);
        sim.buildings[fb].ty = Some(village);
        sim.buildings[fb].city = None;
        sim.buildings[fb].active = false;
        sim.buildings[fb].hits = 1320;
        sim.buildings[fb].health = health;
        sim.declare_war(1, 0);
        {
            let a = &mut sim.ai.armies[1].list[slot];
            a.pos = p;
            a.muster_angle = Angle(-165_478_400);
            a.target = Some(Obj::Building(fb));
            a.status = status::MARCHING | status::FORMING;
        }
        for k in 0..2 {
            let u = put(&mut sim, 1, t, Pos::new(p.x + k * 0x40, p.y - 0x200));
            sim.army_add_unit(1, slot, u);
            sim.add_attack_order(u, Obj::Building(fb), QueuePos::New, true, true);
        }
        assert!(
            sim.army_is_engaged(1, slot),
            "the fixture: both are fighting"
        );
        sim.march_to_target(1, slot);
        let g = sim.army_group(1, slot);
        (sim.gstate(&g).expect("the army's record").o, site, p)
    };
    let (o, site, _) = order(1);
    assert_eq!(o, site, "a site one hit from falling is walked to");
    let (o, _, p) = order(1320);
    assert_eq!(
        o,
        march_origin(p, Angle(-165_478_400)),
        "a whole site is not"
    );
}

#[test]
fn engagement_points_the_whole_army_at_the_first_fighter_s_target() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(0x5000, 0x5000);
    sim.ai.armies[1].list[slot].pos = p;
    // Three of mine at the army's point; one is already fighting, and
    // `is_engaged` wants more than a quarter (§11).
    let mine: Vec<usize> = (0..3)
        .map(|k| put(&mut sim, 1, t, Pos::new(p.x + k * 0x40, p.y)))
        .collect();
    for &u in &mine {
        sim.army_add_unit(1, slot, u);
    }
    let foe = put(&mut sim, 0, t, Pos::new(p.x + 0x100, p.y));
    sim.add_attack_order(mine[0], Obj::Unit(foe), QueuePos::New, true, true);
    assert!(
        sim.army_is_engaged(1, slot),
        "one of three is over the quarter"
    );
    sim.engagement(1, slot);
    for &u in &mine {
        assert_eq!(
            sim.units[u].combat.target,
            Some(Obj::Unit(foe)),
            "every member takes the engaged unit's target"
        );
    }
}

/// An armed enemy building at the army's point: `active`, so
/// `group_action_attack` will order against it. The earlier form of
/// the test below left it unarmed, and its "the army ignores a
/// building target" passed only because nobody could be ordered at
/// an inactive target — the opposite of §11's fallback rule.
fn armed_wall(sim: &mut Sim, p: Pos) -> usize {
    let wall = sim.add_building(0, p, 1);
    sim.buildings[wall].combat = Some(crate::combat::Profile::default());
    sim.buildings[wall].hits = 100;
    sim.buildings[wall].health = 50;
    wall
}

#[test]
fn engagement_falls_back_to_the_last_qualifier_s_building_target() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(0x5000, 0x5000);
    sim.ai.armies[1].list[slot].pos = p;
    let a = put(&mut sim, 1, t, p);
    let b = put(&mut sim, 1, t, Pos::new(p.x + 0x40, p.y));
    sim.army_add_unit(1, slot, a);
    sim.army_add_unit(1, slot, b);
    let wall = armed_wall(&mut sim, Pos::new(p.x + 0x100, p.y));
    sim.add_attack_order(a, Obj::Building(wall), QueuePos::New, true, true);
    sim.engagement(1, slot);
    assert_eq!(
        sim.units[b].combat.target,
        Some(Obj::Building(wall)),
        "`is_map_unit` gates only the break: with no map-unit target the \
             last qualifying unit's building is the army's (§11)"
    );
}

#[test]
fn engagement_yields_nothing_when_the_last_qualifier_s_target_is_gone() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(0x5000, 0x5000);
    sim.ai.armies[1].list[slot].pos = p;
    let a = put(&mut sim, 1, t, p);
    let b = put(&mut sim, 1, t, Pos::new(p.x + 0x40, p.y));
    let idle = put(&mut sim, 1, t, Pos::new(p.x + 0x80, p.y));
    for &u in &[a, b, idle] {
        sim.army_add_unit(1, slot, u);
    }
    let wall = armed_wall(&mut sim, Pos::new(p.x + 0x100, p.y));
    sim.add_attack_order(a, Obj::Building(wall), QueuePos::New, true, true);
    // `b` qualifies — it carries an attack action — but its target
    // order has gone negative, as an attack whose target died reads: the
    // order's own pair is cleared (`Unit::work`'s uid arm), the copy with
    // it — the seed reads the pair (item 5084).
    sim.add_attack_order(b, Obj::Building(wall), QueuePos::New, true, true);
    if let crate::orders::Body::Attack(o) = &mut sim.units[b].orders[0].body {
        o.target = None;
    }
    sim.units[b].combat.target = None;
    sim.engagement(1, slot);
    assert_eq!(
        sim.units[idle].combat.target, None,
        "`6f5345`: the last qualifier's −1 overwrites the earlier wall, \
             and the tail at `6f5383` gives nothing"
    );
}

/// **The seed's slot is ordered though its unit is dead** (item 5259,
/// `docs/RECGAME.md` §138): `Army::engagement@006f5160`'s tail asks only
/// `ox >= 0 && whom >= 0`, and `Group::action_attack@00712490` reads the
/// slot with no liveness test. Row 26's army 1 of who 5 on tick 5610: six
/// attackers still hold `ATTACK 1/92` (uid 130, dead), and theirs
/// re-issues it to the whole group (`order_num` 9 → 10, the movers halted).
#[test]
fn engagement_orders_a_dead_unit_s_slot_the_attackers_still_name() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(0x5000, 0x5000);
    sim.ai.armies[1].list[slot].pos = p;
    let mine: Vec<usize> = (0..3)
        .map(|k| put(&mut sim, 1, t, Pos::new(p.x + k * 0x40, p.y)))
        .collect();
    for &u in &mine {
        sim.army_add_unit(1, slot, u);
    }
    let foe = put(&mut sim, 0, t, Pos::new(p.x + 0x100, p.y));
    sim.add_attack_order(mine[0], Obj::Unit(foe), QueuePos::New, true, true);
    sim.units[foe].health = 0;
    assert!(!sim.units[foe].alive(), "the fixture: the target is dead");
    let g = sim.army_group(1, slot);
    let before = sim.gstate(&g).expect("the army's record").order_num;
    sim.engagement(1, slot);
    assert_eq!(
        sim.order_type(mine[2]),
        crate::orders::index::ATTACK,
        "the idle member takes the dead slot's attack, as theirs' group 356 does"
    );
    assert_eq!(
        sim.gstate(&g).expect("the army's record").order_num,
        before + 1,
        "the group's order count steps once"
    );
}

#[test]
fn close_halts_the_units_it_held() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, a);
    sim.add_move_order(
        a,
        Pos::new(0x4000, 0x4000),
        MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    sim.close_army(1, slot);
    assert!(
        sim.current_order(a).is_none(),
        "`Army::close` is `Group::action_halt(g, 0)` per group"
    );
}

/// **`go_to_unit` marks the whole squad, and `Unit::work` unmarks it
/// 32 frames later** — `unit_masks & 4`, the bit §6.6 step 6 of
/// `docs/GROUPS.md` exempts a `GroupMoveOrder` by and the one this
/// crate's invented army gate was standing in for (item 465,
/// `docs/ORDERS.md` §16).
///
/// Two halves, and the second is the one with teeth: a latch that is
/// set and never cleared would keep every marching squad on plain
/// moves for the rest of the game and look exactly like the gate that
/// was there before. The clear is `0060d19d`'s, inside the same
/// `(frame + o) & 31 == 0` that drops [`crate::Unit::visible`].
#[test]
fn go_to_unit_marks_the_squad_and_the_32_frame_tick_clears_it() {
    let (mut sim, _) = sim_with_city();
    let t = soldier_type(&mut sim);
    let cap = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 1, t, Pos::new(0x1050, 0x1000));
    let far = put(&mut sim, 1, t, Pos::new(0x9000, 0x9000));
    // One squad of two: the follower keys on the captain's index.
    let c = sim.units[cap].index as i32;
    sim.units[cap].combat.captain = c;
    sim.units[sub].combat.captain = c;
    sim.units[cap].captain = true;
    sim.units[sub].captain = false;
    sim.go_to_unit(sub, far);
    assert_eq!(
        (
            sim.units[cap].in_danger,
            sim.units[sub].in_danger,
            sim.units[far].in_danger
        ),
        (true, true, false),
        "the mark walks the captain's own chain and stops there"
    );
    // The captain's own tick, and only it.
    let o = i64::from(sim.units[cap].index);
    let ticks = |f: i64| (f + o).rem_euclid(32) == 0;
    while !ticks(sim.frame) {
        sim.tick();
        assert!(
            sim.units[cap].in_danger,
            "the latch survives every frame but its own"
        );
    }
    sim.tick();
    assert!(!sim.units[cap].in_danger, "and `Unit::work` drops it on it");
}

#[test]
fn send_here_moves_the_point_the_muster_cell_and_the_units() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, a);
    let to = Pos::new(0x6000, 0x7000);
    sim.send_here(1, slot, to, MoveKind::MoveTo);
    let army = &sim.ai.armies[1].list[slot];
    assert_eq!(army.pos, to);
    assert_eq!(army.muster, to.cell());
    assert_eq!(sim.order_type(a), crate::orders::index::MOVE_TO);
}

/// **`Unit::think`'s tail joins supply wagons and heroes, and nothing
/// else** (§4) — the rule item 68 was.
///
/// The listing at `005f7615` is `if (!is_supply && !is_hero) { … return
/// } add_to_army(this)`, so a fighting unit reaching the *tail* does
/// **not** join: `think_attack`'s own `add_to_army` is a different
/// site, behind that function's city search, and `think_attack` is not
/// reached by a unit that has a job. The implementation used to join
/// "an attacker that is not a scout or a caravan" here, which
/// conscripted run10's woodcutters.
/// **A computer army holding a Scout gives it the spellcaster's turn**
/// (`Army::process@006f93d0`'s `count(COUNT_NON_DECOY_TYPE, 0x45)` →
/// `Army::use_scouts@006f49a0`, item 3186, `docs/AI.md` §251): on the
/// 128-frame turn the Scout (`is_special`) is offered
/// `think_spellcaster`, whose special arm throws its coin at `+0x413` —
/// run897b's frame 5144, index 0, who=1's `1/22` (TI 79, `takohs`, of
/// the Scout's lineage) in its army 1. A decoy Scout is
/// not counted and throws nothing. Made to fail with the scouts' turn
/// not called.
#[test]
fn an_army_s_scout_throws_the_special_coin_on_the_spellcaster_turn() {
    use crate::units::think::spellcaster::SITE_SPECIAL_COIN;
    let (mut sim, c) = sim_with_city();
    sim.ai.lobby.difficulty = 3;
    // A tree whose `0x45` is a type, so the lineage test answers.
    let mut tree = crate::tech::TechTree::new();
    for _ in 0..=SCOUT {
        tree.add(crate::tech::TypeDef::unit(
            "Scout",
            crate::tech::UnitTraits::default(),
        ));
    }
    sim.set_tech_tree(tree);
    let scout = sim.add_unit_type(crate::UnitType {
        hits: 100,
        tree: Some(SCOUT),
        type_index: 0x45,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::FLAG2_SCOUT,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let soldier = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let s = put(&mut sim, 1, scout, Pos::new(0x1000, 0x1000));
    let f = put(&mut sim, 1, soldier, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, f);
    sim.army_add_unit(1, slot, s);
    sim.army_normalize(1, slot);
    assert_ne!(sim.ai.armies[1].list[slot].num_captains, 0);
    let phase = sim.ai.armies[1].list[slot].phase();
    // The 128-frame turn and not the 256-frame tick.
    let frame = (30 - phase).rem_euclid(128) + 128;
    assert_ne!((frame + phase) % 256, 0);
    sim.frame = frame;
    sim.trace.trace_phases = true;
    let seed = sim.rng.seed;
    sim.army_process(1, slot, false);
    assert_ne!(sim.rng.seed, seed, "the coin is thrown");
    assert!(
        sim.trace
            .phase_marks
            .iter()
            .any(|(m, _)| m == SITE_SPECIAL_COIN),
        "at the special arm's site"
    );
    sim.units[s].decoy = true;
    let seed = sim.rng.seed;
    sim.army_process(1, slot, false);
    assert_eq!(sim.rng.seed, seed, "a decoy Scout is not counted");
}

#[test]
fn only_a_supply_wagon_or_a_hero_joins_an_army_from_the_think_tail() {
    let (mut sim, _c) = sim_with_city();
    // A plain fighting type — an attack, no lineage bit.
    let soldier = soldier_type(&mut sim);
    let a = put(&mut sim, 1, soldier, Pos::new(0x1000, 0x1000));
    sim.think_join_army(a);
    assert_eq!(
        sim.army_of(a),
        None,
        "the tail is not `think_attack`: an attacker does not join here"
    );

    // The same type with the supply lineage bit — `unit_flags2 & 0x40`.
    let wagon = sim.add_unit_type(crate::UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::SUPPLY_OR_HERO,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let b = put(&mut sim, 1, wagon, Pos::new(0x1000, 0x1000));
    sim.think_join_army(b);
    assert!(
        sim.army_of(b).is_some(),
        "`is_supply` is the first of the tail's two ways in"
    );

    // And the hero bit — `unit_flags2 & 0x20`.
    let hero = sim.add_unit_type(crate::UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let h = put(&mut sim, 1, hero, Pos::new(0x1000, 0x1000));
    sim.think_join_army(h);
    assert!(sim.army_of(h).is_some(), "`is_hero` is the second");
}

/// **A government patriot is capped by the army's wagons, not its
/// heroes** (`find_local_army@006f32e0`, `docs/AI.md` §213): the arm is
/// the joiner's `is_supply` (`& 0x40`), and `is_hero` (`& 0x20`) is
/// asked only when that is clear. The Despot (`FROM General`, both
/// bits) refuses the near army's three wagons and takes the far army,
/// as run820's `1/191` does on 4344; a General (`0x20` alone) takes
/// the near one. Made to fail with the arm read as "a wagon is `0x40`
/// without `0x20`": the Despot joins the near army.
#[test]
fn a_government_patriot_is_capped_by_the_army_s_wagons() {
    let (mut sim, c) = sim_with_city();
    let near = sim.init_army(1, Some(c));
    let far = sim.init_army(1, Some(c));
    let here = sim.ai.armies[1].list[near].pos;
    sim.ai.armies[1].list[far].pos = Pos::new(here.x + 0x1800, here.y);
    let ty = |sim: &mut Sim, flags2: u32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            cols: crate::ai::ai_load::UnitCols {
                unit_flags2: flags2,
                ..crate::ai::ai_load::UnitCols::default()
            },
            ..crate::UnitType::default()
        })
    };
    let wagon = ty(&mut sim, uflags2::SUPPLY_OR_HERO);
    let general = ty(&mut sim, uflags2::FLAG2_GENERAL);
    let despot = ty(&mut sim, uflags2::FLAG2_GENERAL | uflags2::SUPPLY_OR_HERO);
    for _ in 0..3 {
        let w = put(&mut sim, 1, wagon, here);
        sim.army_add_unit(1, near, w);
    }
    let w = put(&mut sim, 1, wagon, here);
    sim.army_add_unit(1, far, w);
    for slot in [near, far] {
        sim.ai.armies[1].list[slot].status |= status::MUSTERING;
    }
    let d = put(&mut sim, 1, despot, here);
    assert_eq!(
        sim.find_local_army(1, here, Some(d)).map(|(s, _)| s),
        Some(far),
        "three wagons refuse a patriot"
    );
    let g = put(&mut sim, 1, general, here);
    assert_eq!(
        sim.find_local_army(1, here, Some(g)).map(|(s, _)| s),
        Some(near),
        "a General is asked about generals"
    );
    assert_eq!(
        sim.find_army(1, here, -1, Some(d)).map(|(s, _)| s),
        Some(far),
        "`find_army` has the same arm"
    );
}

/// **`think_attack`'s head is the one an AI soldier takes** (§4.2) —
/// the site the think tail's test above says is a different one.
///
/// Three gates, each made to fail: a type with an attack but no
/// `role & 0x10000` is an armed citizen and does not join (that
/// omission was run53's frame 307); a military type does; and a
/// **damaged foot** unit standing inside its own city's radius stays
/// where it is.
#[test]
fn think_attack_s_head_joins_a_military_unit_and_leaves_an_armed_citizen() {
    use crate::ai::ai_load::role;
    let (mut sim, _c) = sim_with_city();
    // An attack, and no military bit: `determine_roles`' civilian arm.
    let armed_citizen = soldier_type(&mut sim);
    let a = put(&mut sim, 1, armed_citizen, Pos::new(0x1000, 0x1000));
    assert_eq!(
        sim.think_attack_join_army(a),
        None,
        "`Unit::think`'s step 3 needs `role & 0x10000` as well as the attack"
    );

    let soldier = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: crate::combat::Profile {
            attack: 15,
            obj_masks: crate::combat::mask::FOOT,
            uber_size: 1,
            ..crate::combat::Profile::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            role: role::ROLE_MILITARY,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let b = put(&mut sim, 1, soldier, Pos::new(0x1000, 0x1000));
    assert!(
        sim.think_attack_join_army(b).is_some(),
        "a military type with an attack joins on its first idle think"
    );

    // The stay-and-heal arm: damaged, foot, inside my own city's
    // radius. Both halves of the territory test have to hold, so the
    // tile mask and the cell's owner are written together.
    let c = put(&mut sim, 1, soldier, Pos::new(0x1000, 0x1000));
    sim.units[c].health -= 1;
    let p = sim.units[c].pos;
    sim.world.set_owner(
        p.cell(),
        crate::world::Owner::Player(1),
        crate::world::Owner::None,
    );
    sim.world
        .set_tile_mask(p.tile(), crate::world::tile::CITY_RADIUS);
    assert_eq!(
        sim.think_attack_join_army(c),
        None,
        "a damaged foot unit at home stays there (`5f5d10`)"
    );
    // And the same unit one tile outside the radius does join.
    sim.world.set_tile_mask(p.tile(), 0);
    assert!(
        sim.think_attack_join_army(c).is_some(),
        "the stay-and-heal arm is the city radius', not the damage's alone"
    );

    // **The heal clock's leg** (item 4848, `5f5d1c`..`5f5d3f`): a
    // damaged unit that is neither foot nor mounted — row 53's Catapult
    // `1/68` — joins at home with its clock stopped, and stays while a
    // heal has it running.
    let engine = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: crate::combat::Profile {
            attack: 15,
            uber_size: 1,
            ..crate::combat::Profile::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            role: role::ROLE_MILITARY,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let q = Pos::new(0x1800, 0x1800);
    sim.world.set_owner(
        q.cell(),
        crate::world::Owner::Player(1),
        crate::world::Owner::None,
    );
    sim.world
        .set_tile_mask(q.tile(), crate::world::tile::CITY_RADIUS);
    let healing = put(&mut sim, 1, engine, q);
    sim.units[healing].health -= 1;
    sim.units[healing].healing = 20;
    assert_eq!(
        sim.think_attack_join_army(healing),
        None,
        "a damaged engine at home with its heal clock running stays"
    );
    let idle = put(&mut sim, 1, engine, q);
    sim.units[idle].health -= 1;
    assert!(
        sim.think_attack_join_army(idle).is_some(),
        "the same engine with its clock stopped joins: the masks alone do not hold it"
    );
}

/// `think_attack`'s tail, each arm made to fail: the nearer city wins
/// on distance alone; a city's danger divides its distance, so a
/// farther city with danger 4 wins; `CITY_UNDER_ATTACK` halves it
/// again (danger 2 alone loses, danger 2 and `no_heal` wins); a unit
/// on its own territory, a human's, and one in another region, walk
/// nowhere (item 3369, `docs/AI.md` §285).
#[test]
fn think_attack_s_tail_picks_the_city_by_distance_over_danger() {
    let (mut sim, c0) = sim_with_city();
    let near = Pos::new(0x1000, 0x2000);
    let b = sim.add_building(1, near, 1);
    let mut city = sim.cities.cities[c0].clone();
    city.building = b;
    city.pos = near;
    city.capital = false;
    city.founding_capital = false;
    sim.cities.cities.push(city);
    let c1 = sim.cities.cities.len() - 1;
    for c in [c0, c1] {
        sim.cities.cities[c].reg = sim.world.tregion(sim.cities.cities[c].pos.tile());
    }
    let ty = soldier_type(&mut sim);
    let u = put(&mut sim, 1, ty, Pos::new(0x1000, 0x1000));
    assert_eq!(
        sim.think_attack_city(u),
        Some(c1),
        "the nearer city, on distance alone"
    );

    let far = sim.cities.cities[c0].pos.cell();
    sim.world.set_danger_at(1, far, 4);
    assert_eq!(
        sim.think_attack_city(u),
        Some(c0),
        "danger divides the distance"
    );
    sim.world.set_danger_at(1, far, 2);
    assert_eq!(
        sim.think_attack_city(u),
        Some(c1),
        "danger 2 alone is not enough"
    );
    sim.cities.cities[c0].no_heal = true;
    assert_eq!(
        sim.think_attack_city(u),
        Some(c0),
        "`CITY_UNDER_ATTACK` halves it"
    );

    sim.cities.cities[c0].reg = sim.cities.cities[c0].reg.map(|r| r + 1).or(Some(1));
    assert_eq!(
        sim.think_attack_city(u),
        Some(c1),
        "a city in another region is not a candidate"
    );

    let p = sim.units[u].pos;
    sim.world.set_owner(
        p.cell(),
        crate::world::Owner::Player(1),
        crate::world::Owner::None,
    );
    sim.world
        .set_tile_mask(p.tile(), crate::world::tile::CITY_RADIUS);
    assert_eq!(
        sim.think_attack_city(u),
        None,
        "a unit on its own territory stays"
    );
    sim.world.set_tile_mask(p.tile(), 0);

    sim.cities.nation[1].human = true;
    assert_eq!(sim.think_attack_city(u), None, "a human's unit is not sent");
}

/// **A Dutch merchant that finds a building goes on to its city** (item
/// 5672, `docs/RECGAME.md` §270): `think_attack@005f5a80`'s search adds the
/// `ATTACK` for either kind of find, and only a unit's ends it there. A
/// building's goes on to the tail, whose `QUEUE_NEW` walk takes the
/// `ATTACK`'s place and pushes a group; at home, and for a person's
/// merchant, the tail sends nobody and the `ATTACK` stands. Each arm is a
/// deployed merchant's whole think on its first idle frame, so the
/// `think_merchant` a building's find goes on to is asked and gives nothing.
#[test]
fn a_dutch_merchant_that_finds_a_building_walks_to_its_city() {
    use crate::orders::index;
    let merchant = 0x3e;
    let stage = || {
        let (mut sim, c) = sim_with_city();
        sim.leaders.at_war[0][1] = true;
        sim.leaders.at_war[1][0] = true;
        let tree = &mut sim.tables.tech_tree;
        while tree.types.len() <= merchant {
            let of = crate::tech::UnitTraits::default();
            tree.add(crate::tech::TypeDef::unit("filler", of));
        }
        sim.tech = (0..2)
            .map(|_| crate::tech::PlayerTech::new(&sim.tables.tech_tree))
            .collect();
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            tree: Some(merchant),
            type_index: 0x3e,
            combat: crate::combat::Profile {
                attack: 15,
                max_range: 4,
                cost: 100,
                uber_size: 1,
                packs: true,
                ..crate::combat::Profile::default()
            },
            ..crate::UnitType::default()
        });
        let at = Pos::new(0x1080, 0x1080);
        let u = put(&mut sim, 1, ty, at);
        sim.units[u].type_index = 0x3e;
        sim.units[u].combat.packed = false;
        sim.units[u].idle = 1;
        sim.cities.cities[c].reg = sim.world.tregion(sim.cities.cities[c].pos.tile());
        (sim, u, ty)
    };
    let building = |sim: &mut Sim| {
        let bt = sim.add_build_type(crate::cities::build::BuildType {
            x_size: 2,
            y_size: 2,
            ..crate::cities::build::BuildType::default()
        });
        let b = sim.add_building(0, Pos::new(0x1080 + 4 * 0xc0, 0x1080), 0);
        sim.buildings[b].ty = Some(bt);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        sim.buildings[b].hits = 800;
        sim.buildings[b].health = 800;
        sim.buildings[b].combat = Some(crate::combat::Profile {
            attack: 10,
            cost: 200,
            x_size: 2,
            y_size: 2,
            ..crate::combat::Profile::default()
        });
        b
    };
    let home = |sim: &mut Sim, u: usize| {
        let p = sim.units[u].pos;
        let mine = crate::world::Owner::Player(1);
        sim.world
            .set_owner(p.cell(), mine, crate::world::Owner::None);
        sim.world
            .set_tile_mask(p.tile(), crate::world::tile::CITY_RADIUS);
    };
    let thought = |sim: &mut Sim, u: usize| {
        let frame = 64 - i64::from(sim.units[u].index);
        sim.think(u, frame);
        (sim.order_type(u), sim.units[u].combat.target)
    };

    // A building, off its own ground: the walk, in the `ATTACK`'s place.
    let (mut sim, u, _) = stage();
    let b = building(&mut sim);
    assert_eq!(
        sim.find_melee_target(u, -1),
        Some(Obj::Building(b)),
        "the search finds the building"
    );
    assert_eq!(thought(&mut sim, u).0, index::ATTACK_TO, "a building");
    assert_eq!(sim.units[u].orders.len(), 1, "and nothing under it");
    assert!(sim.seat_of(u).is_some(), "in a group of its own");

    // A unit: the `ATTACK` stands.
    let (mut sim, u, ty) = stage();
    let foe = put(&mut sim, 0, ty, Pos::new(0x1080 + 2 * 0xc0, 0x1080));
    let want = (index::ATTACK, Some(Obj::Unit(foe)));
    assert_eq!(thought(&mut sim, u), want, "a unit");

    // A building, at home, and one a person's merchant finds.
    let (mut sim, u, _) = stage();
    let b = building(&mut sim);
    home(&mut sim, u);
    let want = (index::ATTACK, Some(Obj::Building(b)));
    assert_eq!(thought(&mut sim, u), want, "at home");
    assert_eq!(sim.units[u].orders.len(), 1, "think_merchant adds nothing");
    let (mut sim, u, _) = stage();
    building(&mut sim);
    sim.cities.nation[1].human = true;
    assert!(
        !sim.think_attack_merchant(u),
        "a person's: the think goes on"
    );
    let got = (sim.order_type(u), sim.units[u].combat.target);
    assert_eq!(got, want, "a person's");
}

#[test]
fn charge_drags_the_army_onto_the_attacker() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, a);
    let foe = put(&mut sim, 0, t, Pos::new(0x2000, 0x2000));
    sim.army_charge(1, slot, Obj::Unit(foe));
    assert_eq!(sim.ai.armies[1].list[slot].target, Some(Obj::Unit(foe)));
    assert_eq!(sim.order_type(a), crate::orders::index::ATTACK_TO);
}

/// **A dead member is in no army** (item 5173, `docs/RECGAME.md` §63):
/// `Object::get_army@00649d70` asks `GroupData::member(o, who, 1)`, which
/// refuses a slot whose `flags & 1` is clear, though the army and its group
/// still list the number.
#[test]
fn a_dead_member_is_in_no_army() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, slot, a);
    assert_eq!(sim.army_of(a), Some(slot));
    sim.units[a].health = 0;
    assert!(sim.ai.armies[1].list[slot].units.contains(&a));
    assert_eq!(sim.army_of(a), None, "the dead number is no member");
}

#[test]
fn init_army_takes_the_first_free_slot_then_evicts_the_smallest() {
    let (mut sim, c) = sim_with_city();
    for s in 0..SLOTS {
        assert_eq!(sim.init_army(1, Some(c)), s);
        sim.ai.armies[1].list[s].num_units = (s as i32 % 5) + 1;
    }
    // Slots 0, 5, 10 and 15 hold one unit; `<=` on the scan sends the
    // tie to the later slot.
    assert_eq!(sim.init_army(1, Some(c)), 15);
    sim.ai.armies[1].list[15].num_units = 9;
    assert_eq!(sim.init_army(1, Some(c)), 10);
}

#[test]
fn the_muster_cell_is_one_row_below_the_city_and_the_record_is_run20_s() {
    let (mut sim, c) = sim_with_city();
    sim.cities.cities[c].pos = Pos::new(39264, 40032);
    let s = sim.init_army(1, Some(c));
    let a = &sim.ai.armies[1].list[s];
    assert_eq!((a.pos.x, a.pos.y), (39264, 40800));
    assert_eq!((a.muster.x, a.muster.y), (51, 53));
    assert_eq!(a.status, status::MUSTERING);
    assert_eq!(a.target, None);
    assert_eq!(a.num_groups(), 0);
    assert!(a.valid);
}

#[test]
fn the_cadence_is_slot_and_owner_phased() {
    let (mut sim, c) = sim_with_city();
    let s = sim.init_army(1, Some(c));
    let a = &sim.ai.armies[1].list[s];
    // Leader 1's army 0 ticks at frame ≡ 252 (mod 256) — run21's 252.
    assert!(a.ticks_on(252));
    assert!(!a.ticks_on(253));
    assert!(a.ticks_on(14588));
    // Its army 1 at 250 — run21's `do_transporting` at 14586.
    let s1 = sim.init_army(1, Some(c));
    assert!(sim.ai.armies[1].list[s1].ticks_on(14586));
}

#[test]
fn close_frees_the_slot_and_keeps_the_rest_of_the_record() {
    let (mut sim, c) = sim_with_city();
    let s = sim.init_army(1, Some(c));
    sim.ai.armies[1].list[s].rally_dist = 0x1200;
    sim.close_army(1, s);
    let a = &sim.ai.armies[1].list[s];
    assert!(!a.valid);
    assert_eq!(a.status, 0);
    assert_eq!(
        a.rally_dist, 0x1200,
        "close clears valid, status, human_frame and the groups only"
    );
}

/// **A closed army's group stays in the pool** (§22, item 829).
/// `Army::close@006f8ea0` writes the group's `army` to −1 and halts it;
/// the record, its index and its list stay, and so does every member's
/// `+0x80`. So a new army formed from one of them takes **another**
/// slot, and `get_open_slot`'s tail clears nobody's pointer. East
/// Indies' army 1 closed on 18682, the wagon formed army 1 again on
/// 18692, and the escort's pointers at the old group are what the
/// collision on 18938 read. Made to fail first: with the group dropped
/// at close, the new army takes the old slot and the two left behind
/// point at nothing.
#[test]
fn a_closed_army_s_group_keeps_its_slot_its_list_and_its_pointers() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let units: Vec<usize> = (0..3)
        .map(|i| put(&mut sim, 1, t, Pos::new(0x1000 + 0x100 * i, 0x1000)))
        .collect();
    for &u in &units {
        sim.army_add_unit(1, slot, u);
    }
    let pool = sim.units[units[0]].group_ptr.expect("the army's slot");
    sim.close_army(1, slot);
    assert!(!sim.ai.armies[1].list[slot].valid);
    assert_eq!(
        sim.pool_list(1, pool),
        units
            .iter()
            .map(|&u| sim.units[u].index)
            .collect::<Vec<_>>(),
        "the group is still listed on its own index"
    );
    assert!(
        units.iter().all(|&u| sim.units[u].group_ptr == Some(pool)),
        "and every member still names it"
    );
    assert_eq!(sim.army_of(units[0]), None, "in no army");
    // The first of them forms a new army: it takes another slot.
    let s2 = sim.init_army(1, Some(c));
    sim.army_add_unit(1, s2, units[0]);
    let fresh = sim.units[units[0]].group_ptr.expect("the new army's slot");
    assert_ne!(fresh, pool, "the old slot is still held");
    assert!(
        units[1..]
            .iter()
            .all(|&u| sim.units[u].group_ptr == Some(pool)),
        "the two left behind still point at the old group"
    );
}

/// **An emptied group stays on its index when its army closes** (§22,
/// item 5072). `Army::close@006f8ea0` frees no group, live members or
/// none, so the record `Group::kill` cleared keeps its `stamp` and counts.
/// Row 57's who=1 army 0 held slot 2 emptied since 12832 and closed on
/// 13053; run2062's record 66 reads `stamp` 12832 there, where ours
/// imaged `Groups::clear`'s 0 once the army no longer held it.
#[test]
fn a_closed_army_s_emptied_group_keeps_its_record_on_its_index() {
    let (mut sim, c) = sim_with_city();
    let slot = sim.init_army(1, Some(c));
    sim.frame = 13052;
    {
        let g = &mut sim.ai.armies[1].list[slot].group;
        g.pool = Some(2);
        g.clear(12832);
    }
    sim.close_army(1, slot);
    assert!(!sim.ai.armies[1].list[slot].valid);
    let (entry, rec) = sim.pool_record(1, 2);
    assert!(entry.is_some(), "the record is seated on its own index");
    assert_eq!(rec.stamp, 12832, "with the stamp kill wrote");
    assert_eq!(rec.form, -1);
    let line = sim.checksum_groups();
    let r = line
        .ranges
        .iter()
        .find(|r| r.record == 66 && r.field == "id..march")
        .expect("record 66");
    assert_eq!(
        i32::from_le_bytes(r.bytes[0x10..0x14].try_into().unwrap()),
        12832,
        "the groups line prints it"
    );
    assert_eq!(
        i32::from_le_bytes(r.bytes[0x4..0x8].try_into().unwrap()),
        -1,
        "army −1"
    );
}

/// **A closed army's emptied group defers to another army's newer seat on
/// its index** (item 5331, `docs/RECGAME.md` §178). Row 57's who=5 army 4,
/// unlinked and empty on index 4 since 12004, closes on 15844; army 0's push
/// cleared the index's one record on 15840. Run2522's record 324 keeps that
/// clear (`stamp` 15840, `order_num` 0); ours imaged army 4's 12004. Here
/// on who=1's index 4, record 68.
#[test]
fn a_closed_army_s_emptied_group_defers_to_another_army_s_newer_clear() {
    let (mut sim, c) = sim_with_city();
    let a = sim.init_army(1, Some(c));
    let b = sim.init_army(1, Some(c));
    sim.frame = 15844;
    {
        let g = &mut sim.ai.armies[1].list[a].group;
        g.pool = Some(4);
        g.clear(15840);
        g.unlinked = true;
    }
    {
        let g = &mut sim.ai.armies[1].list[b].group;
        g.pool = Some(4);
        g.stamp = 12004;
        g.order_num = 51;
        g.unlinked = true;
    }
    sim.close_army(1, b);
    assert!(!sim.ai.armies[1].list[b].valid);
    let (entry, rec) = sim.pool_record(1, 4);
    assert!(entry.is_none(), "no seat for the closed army's stale state");
    assert_eq!(rec.stamp, 15840, "the record is army 0's clear");
    let line = sim.checksum_groups();
    let r = line
        .ranges
        .iter()
        .find(|r| r.record == 68 && r.field == "id..march")
        .expect("record 68");
    assert_eq!(
        i32::from_le_bytes(r.bytes[0x10..0x14].try_into().unwrap()),
        15840,
        "the groups line prints the clear's stamp"
    );
}

/// **`Army::close` halts only a record that still names the army** (item
/// 5222, `docs/RECGAME.md` §98). `Army::close@006f8ea0` asks
/// `groups[i].army == this->+0x2` before `Group::action_halt`, whose first
/// write is `form` −1. Row 63's who=3 army 1 closes on 8690 with record 196
/// emptied, unlinked and `form` 0; run2415 reads `form` 0 on 8691, where
/// ours halted it to −1. A linked record is halted as before.
#[test]
fn a_closed_army_halts_only_a_record_that_still_names_it() {
    for (unlinked, want) in [(true, 0), (false, -1)] {
        let (mut sim, c) = sim_with_city();
        let slot = sim.init_army(1, Some(c));
        sim.frame = 8690;
        {
            let g = &mut sim.ai.armies[1].list[slot].group;
            g.pool = Some(4);
            g.form = 0;
            g.stamp = 8588;
            g.order_num = 1;
            g.unlinked = unlinked;
        }
        sim.close_army(1, slot);
        assert!(!sim.ai.armies[1].list[slot].valid);
        let (entry, rec) = sim.pool_record(1, 4);
        assert!(entry.is_some(), "the record is seated on its own index");
        assert_eq!(
            rec.form, want,
            "unlinked {unlinked}: `form` after the close (theirs 0 unlinked, −1 halted)"
        );
        let line = sim.checksum_groups();
        let r = line
            .ranges
            .iter()
            .find(|r| r.record == 68 && r.field == "id..march")
            .expect("record 68 (who 1, slot 4)");
        assert_eq!(
            i32::from_le_bytes(r.bytes[0xc..0x10].try_into().unwrap()),
            want,
            "the groups line prints `form`"
        );
    }
}

/// **A 0 from `do_transporting`'s search puts the muster on the city's own
/// cell, one row down** (item 5225, `docs/RECGAME.md` §104;
/// `Army::do_transporting@006f4690:108`–`:122`). Row 63's who=2 army 5 on
/// 9415: the search's friend arm left the muster on a damaged, attacked
/// building's cell (26, 46) + 1 with angle 0 and answered 0; the original
/// overwrote the cell with the city's (26, 48) + 1 and kept the angle, and
/// the forming move on 9454 went to `oy` 37824 where ours went to 36288.
/// On the world's last row the step is one row up.
#[test]
fn a_transporting_army_whose_search_answers_0_musters_on_its_city_s_cell() {
    use crate::ai::army::TransView;
    for (cy, want_y) in [(16, 17), (59, 58)] {
        let (mut sim, c) = sim_with_city();
        let slot = sim.init_army(1, Some(c));
        let pos = Pos::new(0x3000, cy * UNITS_PER_CELL + 0x100);
        sim.cities.cities[c].pos = pos;
        {
            let a = &mut sim.ai.armies[1].list[slot];
            a.muster = Cell { x: 26, y: 47 };
            a.muster_angle = Angle(0x1234_0000);
        }
        TransSim {
            sim: &mut sim,
            who: 1,
            slot,
        }
        .muster_fallback(c);
        let a = &sim.ai.armies[1].list[slot];
        assert_eq!(
            a.muster,
            Cell { x: 16, y: want_y },
            "city row {cy}: the city's cell, one row down (up on the last row)"
        );
        assert_eq!(
            a.muster_angle,
            Angle(0x1234_0000),
            "the fallback writes no angle"
        );
    }
}

/// **A transporting army's `city` is the attacked city it is sent to**
/// (item 5635, `docs/RECGAME.md` §259): `Army::do_transporting@006f4690:102`
/// writes `+0x20` between the target's owner and its building, and
/// `find_besieged_city` then quarters that city for every other army. Two
/// attacked cities of one score over the water: the transport takes the
/// last, and the next army, which takes the last of a tie, is sent to the
/// first.
#[test]
fn a_transporting_army_names_its_city() {
    for (captains, next) in [(5, 0), (4, 1)] {
        let (mut sim, home) = sim_with_city_slots(3);
        let here = sim
            .world
            .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(29, 59));
        let there = sim
            .world
            .fill_region(Terrain::Land, Cell::new(30, 0), Cell::new(59, 59));
        sim.cities.cities[home].reg = Some(here);
        let over = [0, 1].map(|_| {
            let mut far = sim.cities.cities[home].clone();
            far.capital = false;
            far.pos = Pos::new(0x7800, 0x3000);
            far.building = sim.add_building(1, far.pos, 1);
            far.reg = Some(there);
            far.no_heal = true;
            sim.cities.cities.push(far);
            sim.cities.cities.len() - 1
        });
        let strategy = &mut sim.ai.ai[1].census.strategy;
        strategy.resize(usize::from(there) + 1, 0);
        strategy[usize::from(there)] = 2;
        let sent = sim.init_army(1, Some(home));
        let a = &mut sim.ai.armies[1].list[sent];
        a.city = None;
        a.num_captains = captains;
        sim.do_transporting(1, sent);
        let a = &sim.ai.armies[1].list[sent];
        assert_eq!(a.reg, Some(there), "sent over the water");
        let building = |sim: &Sim, c: usize| Some(Obj::Building(sim.cities.cities[c].building));
        assert_eq!(a.target, building(&sim, over[1]));
        assert_eq!(a.city, Some(over[1]), "`+0x20` with the target");

        let other = sim.init_army(1, Some(over[0]));
        sim.ai.armies[1].list[other].city = None;
        assert!(sim.find_besieged_city(1, other));
        assert_eq!(
            sim.ai.armies[1].list[other].target,
            building(&sim, over[next]),
            "beside an army of {captains} captains"
        );
    }
}

#[test]
fn release_mustering_wants_five_and_the_city_count_before_the_thresholds() {
    let (mut sim, c) = sim_with_city();
    let s = sim.init_army(1, Some(c));
    sim.roster.muster[1].cap = 200;
    sim.ai.armies[1].list[s].num_standard = 1;
    assert!(!sim.release_mustering(1, s));
    sim.ai.armies[1].list[s].num_standard = 4;
    assert!(!sim.release_mustering(1, s), "fewer than five");
    // Five standard: `pop_cap / 8 = 25 > 5`, one mustering army → `200 / 2 = 100 > 5`,
    // difficulty 0 wants more than six, `rush 0`, `early_army 0` → 26.
    sim.ai.armies[1].list[s].num_standard = 5;
    assert!(!sim.release_mustering(1, s));
    sim.ai.armies[1].list[s].num_standard = 7;
    assert!(
        sim.release_mustering(1, s),
        "difficulty 0 releases at seven"
    );
    sim.ai.lobby.difficulty = 3;
    assert!(!sim.release_mustering(1, s));
    sim.ai.armies[1].list[s].num_standard = 26;
    assert!(sim.release_mustering(1, s));
    // My own city under attack releases at two.
    sim.ai.armies[1].list[s].num_standard = 2;
    sim.cities.cities[c].no_heal = true;
    assert!(sim.release_mustering(1, s));
}

/// **The rush rule reads the Military library level, not the age**
/// (`docs/ARMY.md` §20, item 657). `release_mustering`'s tail reads
/// `data_encrypted->epoch[0] ^ 0x63187` (`6f8997`, `6f89c3`); `ages`
/// is `+0xdc` and nothing in the function reads it. Great Lakes' who=1
/// on 12024 has age 1 and Military 2, and six standard stay.
#[test]
fn release_mustering_s_rush_rule_reads_the_military_level_not_the_age() {
    let (mut sim, c) = sim_with_city();
    let s = sim.init_army(1, Some(c));
    // Every threshold above the personality's is out of reach: `pop_cap
    // / 8 = 25 > 6`, `200 / 2 = 100 > 6`, difficulty 0 wants seven.
    sim.roster.muster[1].cap = 200;
    sim.ai.armies[1].list[s].num_standard = 6;
    sim.ai.ai[1].pers.rush = 1;
    sim.tech[1].ages = 1;
    sim.tech[1].epoch[crate::tech::Line::Military.index()] = 2;
    assert!(
        !sim.release_mustering(1, s),
        "Military 2 wants sixteen, whatever the age"
    );
    sim.tech[1].epoch[crate::tech::Line::Military.index()] = 1;
    sim.tech[1].ages = 3;
    assert!(
        sim.release_mustering(1, s),
        "Military 1 releases at once, whatever the age"
    );
}

/// **The pre-war gate holds a ready army** (`006f87c0`; item 2388,
/// `docs/AI.md` §221): `RUSH_RULES 10`, five minutes' peace, keeps an
/// army that every threshold would release at the muster until frame
/// 4500, and lets it go on that frame.
#[test]
fn release_mustering_holds_the_army_through_the_peace() {
    let (mut sim, c) = sim_with_city();
    let s = sim.init_army(1, Some(c));
    sim.roster.muster[1].cap = 200;
    sim.ai.armies[1].list[s].num_standard = 6;
    sim.ai.ai[1].pers.rush = 1;
    sim.tech[1].epoch[crate::tech::Line::Military.index()] = 1;
    assert!(sim.release_mustering(1, s), "no rush rules: released");
    sim.ai.lobby.rush_rules = 10;
    sim.ai.lobby.rush_minutes = 5;
    sim.frame = 4499;
    assert!(!sim.release_mustering(1, s), "inside the peace: held");
    sim.frame = 4500;
    assert!(sim.release_mustering(1, s), "the peace over: released");
}

// ---- the ring search (§13) ----

use crate::world::CellData;

/// [`sim_with_city`] with the city building wired to its city, as
/// `activate` leaves it, and one army mustering at the city: its
/// point is one cell south of the city's, cell (16, 17). A level-1
/// city's radius is 20 tiles, so `inner = 6` and `outer = 8`: the
/// search walks rings 7 and 8 — 40 and 52 entries — around (16, 17),
/// and the first entry of ring 7 is (−7, −3), the cell (9, 14).
fn sim_with_army() -> (Sim, usize, usize, usize) {
    let (mut sim, c) = sim_with_city();
    let b = sim.cities.cities[c].building;
    sim.buildings[b].city = Some(c);
    sim.buildings[b].combat = Some(crate::combat::Profile::default());
    sim.buildings[b].hits = 1000;
    sim.buildings[b].health = 1000;
    let s = sim.init_army(1, Some(c));
    assert_eq!(sim.ai.armies[1].list[s].pos.cell(), Cell::new(16, 17));
    assert_eq!(sim.radius_of(c) / 4 + 1, 6);
    (sim, c, b, s)
}

fn flag_cell(sim: &mut Sim, x: i32, y: i32, flags: u16) {
    let c = Cell::new(x, y);
    let mut d = sim.world.cell_data(c);
    d.flags = flags;
    sim.world.set_cell_data(c, d);
}

fn flag_all(sim: &mut Sim, flags: u16) {
    for y in 0..sim.world.height() {
        for x in 0..sim.world.width() {
            flag_cell(sim, x, y, flags);
        }
    }
}

#[test]
fn the_ring_search_takes_the_first_cell_of_the_ring_past_inner_in_walk_order() {
    let (mut sim, c, b, s) = sim_with_army();
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    let a = &sim.ai.armies[1].list[s];
    assert_eq!(a.muster, Cell::new(9, 14), "ring 7's first entry, (−7, −3)");
    assert_eq!(
        a.muster_angle,
        find_angle(-7, -3),
        "the angle is from the army's point"
    );
    assert!(!sim.cities.cities[c].no_muster);
    // The same cell whichever neighbourhood the flag walks: nothing is
    // out of bounds or foreign.
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 14));
}

#[test]
fn a_forest_coast_or_mountain_cell_in_the_3x3_puts_a_candidate_out() {
    let (mut sim, _, b, s) = sim_with_army();
    // Ring 7 opens (−7, −3), (−7, −2), (−7, −1) … (−7, 3), then (−6,
    // −4), (−6, 4), … — cells (9, 14) to (9, 20), then (10, 13), (10, 21).
    // A forest on (9, 14) is in the 3 × 3 of (9, 15) too.
    flag_cell(&mut sim, 9, 14, cell::FOREST);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 16));
    flag_cell(&mut sim, 10, 16, cell::COAST);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 18));
    flag_cell(&mut sim, 8, 17, cell::MOUNTAIN);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 19));
    // A cell two away is walked for bounds and owners only, not class:
    // the 7 × 7 walk does not read it.
    flag_cell(&mut sim, 11, 19, cell::FOREST);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 19));
    // Rock and road are admissible.
    flag_cell(&mut sim, 9, 19, cell::ROCK | cell::ROAD);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 19));
    // A building's cell in the 3 × 3 scores nothing: (9, 19) and (9,
    // 20) score eight neighbours, (10, 13) is out on the forest, and
    // (10, 21) is the first to score nine.
    flag_cell(&mut sim, 9, 19, cell::BUILDING);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(10, 21));
}

#[test]
fn another_leader_s_cell_two_steps_out_puts_a_candidate_out_and_the_flag_widens_the_walk() {
    let (mut sim, _, b, s) = sim_with_army();
    // The double of (9, 14)'s north-west neighbour.
    sim.world
        .set_owner(Cell::new(7, 12), Owner::Player(0), Owner::None);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 15));
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 15));
    sim.world
        .set_owner(Cell::new(7, 12), Owner::None, Owner::None);
    // The double of (9, 14)'s (3, 0) entry — six cells east — is walked
    // only with the flag.
    sim.world
        .set_owner(Cell::new(15, 14), Owner::Player(0), Owner::None);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 14));
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 15));
    // My own cell, or an ally's, is not foreign.
    sim.world
        .set_owner(Cell::new(15, 14), Owner::Player(1), Owner::None);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 14));
}

/// **The spacing test is `<= 4`, not `< 4`** — the listing at
/// `6f633a` is `cmp $0x4` then **`jle`** (and `cmp $0x2` / the same
/// `jle` on the enemy arm at `6f6313`), so a candidate *at* the
/// distance is dropped. This test asserted the off-by-one until item
/// 352, and it is what put Great Lakes' AI army on the wrong muster:
/// army 1/2's own spot sat exactly four from a cell it therefore kept,
/// which left army 1/1 the cell the original had already spent
/// (`docs/ARMY.md` §13,
/// `great_lakes_8442_musters_the_army_where_the_original_does`).
#[test]
fn a_candidate_within_four_cells_of_another_army_of_mine_is_dropped() {
    let (mut sim, c, b, s) = sim_with_army();
    let s2 = sim.init_army(1, Some(c));
    sim.ai.armies[1].list[s2].muster = Cell::new(9, 14);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(
        sim.ai.armies[1].list[s].muster,
        Cell::new(9, 19),
        "(9, 15) to (9, 18) are within four — (9, 18) is *at* four, and \
             `jle` drops it; (9, 19) is at five"
    );
    // An invalid slot does not count.
    sim.close_army(1, s2);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(9, 14));
}

/// The return is the last in-bounds candidate's verdict, not whether a
/// best was found (listing `6f6824`). Ring 7 and ring 8 hold 92 entries
/// and the early stop fires 0x28 past the best, so the best has to sit
/// near the end of ring 8 for the two to differ: with everything forest
/// but one 3 × 3 patch, the patch is the best, and the return says
/// whether the *last* entry, (8, 3), was admissible.
#[test]
fn the_return_is_the_last_candidate_s_verdict_not_the_best_s() {
    let (mut sim, c, b, s) = sim_with_army();
    flag_all(&mut sim, cell::FOREST);
    for y in 19..=21 {
        for x in 23..=25 {
            flag_cell(&mut sim, x, y, 0);
        }
    }
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(
        sim.ai.armies[1].list[s].muster,
        Cell::new(24, 20),
        "(8, 3), the last entry"
    );
    assert!(!sim.cities.cities[c].no_muster);

    let (mut sim, c, b, s) = sim_with_army();
    flag_all(&mut sim, cell::FOREST);
    for y in 18..=20 {
        for x in 23..=25 {
            flag_cell(&mut sim, x, y, 0);
        }
    }
    assert!(
        !sim.find_muster_spot(1, s, Obj::Building(b), true),
        "the last entry is out, so the search reports failure"
    );
    assert_eq!(
        sim.ai.armies[1].list[s].muster,
        Cell::new(24, 19),
        "with the best, (8, 2), set as the muster all the same"
    );
    assert!(
        !sim.cities.cities[c].no_muster,
        "the mark is the no-best path's"
    );
}

#[test]
fn no_cell_at_an_untroubled_city_of_my_own_sets_the_mark_and_a_find_clears_it() {
    let (mut sim, c, b, s) = sim_with_army();
    flag_all(&mut sim, cell::FOREST);
    let before = sim.ai.armies[1].list[s].muster;
    assert!(!sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert!(sim.cities.cities[c].no_muster);
    assert_eq!(
        sim.ai.armies[1].list[s].muster, before,
        "the muster is left alone"
    );
    // Under attack, no mark.
    sim.cities.cities[c].no_muster = false;
    sim.cities.cities[c].no_heal = true;
    assert!(!sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert!(!sim.cities.cities[c].no_muster);
    sim.cities.cities[c].no_heal = false;
    sim.cities.cities[c].no_muster = true;
    flag_all(&mut sim, 0);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert!(!sim.cities.cities[c].no_muster);
}

#[test]
fn no_cell_at_an_enemy_city_falls_back_to_the_city_s_cell_one_row_down() {
    let (mut sim, c, b, s) = sim_with_army();
    sim.cities.cities[c].owner = 0;
    sim.buildings[b].owner = 0;
    flag_all(&mut sim, cell::FOREST);
    // Not mine: `inner` halves to 3 without siege, and the rings are
    // 4 and 5 — all forest.
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(16, 17));
    assert_eq!(sim.ai.armies[1].list[s].muster_angle, find_angle(0, 1));
    assert!(!sim.cities.cities[c].no_muster);
}

/// **The escort** (`Armies::send_navy@006f2c90`, `docs/TRANSPORT.md`
/// §8.3): a land army's enemy target in another region is handed to
/// every navy of more than two captains whose sea coasts both regions,
/// and that navy is processed at once — off its frames, which only
/// counts `human_frame` down. East Indies' army 3 (corvettes,
/// fireships, a frigate) took army 0's target this way on 15612 and
/// kept it on its own turn, 15862.
#[test]
fn send_navy_hands_the_target_to_the_navy_that_coasts_both_regions() {
    let (mut sim, c, b, _) = sim_with_army();
    // Land A | sea S | land B | sea T: S coasts A and B, T only B.
    let a = sim.world.add_region(Terrain::Land);
    let sea = sim.world.add_region(Terrain::Sea);
    let bb = sim.world.add_region(Terrain::Land);
    let t = sim.world.add_region(Terrain::Sea);
    for y in 0..60 {
        for x in 0..60 {
            let r = match x {
                0..20 => a,
                20..30 => sea,
                30..40 => bb,
                _ => t,
            };
            sim.world.set_region(Cell::new(x, y), r);
        }
    }
    sim.world.rebuild_coasts();
    let mut navy = |reg: u16, captains: i32| {
        let k = sim.init_army(1, Some(c));
        let n = &mut sim.ai.armies[1].list[k];
        n.navy = true;
        n.reg = Some(reg);
        n.num_captains = captains;
        n.human_frame = 5;
        k
    };
    let escort = navy(sea, 3);
    let elsewhere = navy(t, 3);
    let small = navy(sea, 2);
    let target = Obj::Building(b);
    sim.send_navy(1, target, Some(a), Some(bb));
    let n = &sim.ai.armies[1].list;
    assert_eq!(n[escort].target, Some(target), "S coasts A and B");
    assert_eq!(n[escort].human_frame, 4, "and is processed at once");
    assert_eq!(n[elsewhere].target, None, "T does not coast A");
    assert_eq!(n[elsewhere].human_frame, 5);
    assert_eq!(n[small].target, None, "two captains are not enough");
    // A human leader sends nothing.
    sim.cities.nation[1].human = true;
    sim.ai.armies[1].list[small].num_captains = 3;
    sim.send_navy(1, target, Some(a), Some(bb));
    assert_eq!(sim.ai.armies[1].list[small].target, None);
}

#[test]
fn a_navy_musters_on_water_of_its_region_scoring_the_5x5() {
    let (mut sim, c, b, s) = sim_with_army();
    sim.cities.cities[c].owner = 0;
    sim.buildings[b].owner = 0;
    let sea = sim.world.add_region(Terrain::Sea);
    for y in 0..60 {
        for x in 0..60 {
            let k = Cell::new(x, y);
            sim.world.set_region(k, sea);
            sim.world.set_cell_data(
                k,
                CellData {
                    land: 2,
                    ..CellData::default()
                },
            );
        }
    }
    {
        let a = &mut sim.ai.armies[1].list[s];
        a.navy = true;
        a.reg = Some(sea);
    }
    // `inner = 5`, `outer = 13`: ring 6 opens (−6, −3) … (−6, 3), the
    // cells (10, 14) to (10, 20).
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(10, 14));
    // A land cell puts the candidate out — a coastal cell (`HALFLAND`)
    // is land to `is_ocean`. Without the flag only the 3 × 3 is
    // walked, so (11, 15) puts out (10, 14) to (10, 16).
    flag_cell(&mut sim, 11, 15, cell::HALFLAND);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(10, 17));
    // With it the 5 × 5 is, and (10, 17) is out as well.
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), true));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(10, 18));
    // Another army's spacing is two cells for an enemy target, and
    // `<= 2` rather than `< 2` (`6f6313`, the same `jle` as the ally
    // arm): (10, 18) is one away and (10, 19) exactly two, so the
    // first cell left is (10, 20).
    let s2 = sim.init_army(1, Some(c));
    sim.ai.armies[1].list[s2].muster = Cell::new(10, 17);
    assert!(sim.find_muster_spot(1, s, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[s].muster, Cell::new(10, 20));
}

// ---- gaia is outside the object searches (`world::PLAYER_SLOTS`) ----

/// A damaged friendly building with an animal standing beside it. The
/// muster search asks `find_unit(SEARCH_ENEMY)` about everything on the
/// map, and the diplomacy table a two-player lobby builds is two wide —
/// which is how the first fuzzed seed (424242) took `Sim::is_enemy`
/// down with `who 8`. The accessors are total now, so it merely
/// answers.
#[test]
fn the_muster_search_survives_a_gaia_unit_with_a_two_wide_table() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    assert_eq!(
        sim.leaders.at_war.len(),
        2,
        "the lobby's table, not a wide one"
    );
    let b = sim.cities.cities[c].building;
    sim.buildings[b].hits = 100;
    sim.buildings[b].damage = 50;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    let slot = sim.init_army(1, Some(c));
    let sheep = put(
        &mut sim,
        crate::world::PLAYER_SLOTS,
        t,
        Pos::new(0x3100, 0x3000),
    );
    assert!(sim.units[sheep].is_gaia());
    // No panic, and the animal is not an attacker to hurry towards.
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0);
}

/// And it is the leader bound that refuses it, not the table's length:
/// widen the table past the eight the original has, declare war on
/// gaia, and the animal is still not the muster point.
#[test]
fn a_gaia_unit_is_never_the_muster_point_even_at_war() {
    let slots = usize::from(crate::world::PLAYER_SLOTS) + 2;
    let (mut sim, c) = sim_with_city_slots(slots);
    let t = soldier_type(&mut sim);
    let b = sim.cities.cities[c].building;
    sim.buildings[b].hits = 100;
    sim.buildings[b].damage = 50;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    let slot = sim.init_army(1, Some(c));
    let g = usize::from(crate::world::PLAYER_SLOTS);
    sim.leaders.at_war[1][g] = true;
    sim.leaders.at_war[g][1] = true;
    let sheep = put(
        &mut sim,
        crate::world::PLAYER_SLOTS,
        t,
        Pos::new(0x3100, 0x3000),
    );
    assert!(
        sim.is_enemy(1, crate::world::PLAYER_SLOTS),
        "the table says enemy"
    );
    let sheep_cell = sim.units[sheep].pos.cell();
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0);
    assert_ne!(sim.ai.armies[1].list[slot].muster, sheep_cell);
    // A player's soldier in the same spot *is* the muster point, so the
    // search is otherwise working.
    let foe = put(&mut sim, 0, t, Pos::new(0x3100, 0x3000));
    sim.leaders.at_war[1][0] = true;
    sim.leaders.at_war[0][1] = true;
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 1);
    assert_eq!(
        sim.ai.armies[1].list[slot].muster,
        sim.units[foe].pos.cell()
    );
}

/// **The chase over a damaged building's attackers takes the nearest**
/// (item 4794, `docs/RECGAME.md` §14.3). `find_muster_spot`'s second
/// search is `find_unit(…, 0x1200, FILTER_TARGET, …)`, the walk
/// [`Sim::find_unit_walk`] ports: nearest by `vector_dist`, the last of a
/// tie. run1848's 8640 tick: who=2's armies chasing the attackers of
/// building 147 muster at the nearer `1/80`'s cell (23, 11) in the
/// original, where this crate took the first unit it stored, `1/79`, at
/// (22, 9). Only a unit whose action targets the building is kept.
///
/// Made to fail by taking the first match in storage order, or by
/// dropping the action test (the nearer idle unit is kept).
#[test]
fn the_chase_over_a_damaged_building_s_attackers_takes_the_nearest() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let b = sim.cities.cities[c].building;
    sim.buildings[b].hits = 100;
    sim.buildings[b].damage = 50;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    let slot = sim.init_army(1, Some(c));
    sim.leaders.at_war[1][0] = true;
    sim.leaders.at_war[0][1] = true;
    let at = sim.buildings[b].pos;
    // Both outside FILTER_COMBAT's 0x900, inside FILTER_TARGET's 0x1200.
    let far = put(&mut sim, 0, t, Pos::new(at.x + 0xd00, at.y + 0x600));
    let near = put(&mut sim, 0, t, Pos::new(at.x - 0xa00, at.y - 0x500));
    let idle = put(&mut sim, 0, t, Pos::new(at.x, at.y - 0x980));
    for u in [far, near, idle] {
        sim.units[u].kind.domain = crate::territory::attrition::Domain::Land;
    }
    sim.order_attack(far, Obj::Building(b));
    sim.order_attack(near, Obj::Building(b));
    // `idle` carries the target but no action naming it.
    sim.units[idle].combat.target = Some(Obj::Building(b));
    assert!(far < near, "the farther attacker is stored first");
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 1);
    assert_eq!(
        sim.ai.armies[1].list[slot].muster,
        sim.units[near].pos.cell(),
        "the nearer attacker's cell"
    );
}

/// **The chase over the damaged buildings looks for land units only**
/// (item 4159's sixth residue). Both of `find_muster_spot`'s searches,
/// `find_unit(…, 0x900, FILTER_COMBAT, …, FILTER_DOMAIN, 0)` and
/// `find_unit(…, 0x1200, FILTER_TARGET, …, FILTER_DOMAIN, 0)`
/// (`006f5cc0`), carry a second filter, and `Search::valid_filter`'s
/// `FILTER_DOMAIN` arm (`0067e06b`) is `type +0x218 == param`: 0, the
/// land. run1075's 2300 tick: who=0's staged ship `0/20` lies within
/// `0x900` of a damaged building of who=1's capital, and the original's army 0
/// keeps `hurry 0` and muster (45, 47) (its `ARMY` record on 2552), so
/// its `1/70` looks for a target on 2345 where the hurried one would not.
#[test]
fn an_enemy_ship_beside_a_damaged_building_is_never_the_muster_point() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let b = sim.cities.cities[c].building;
    sim.buildings[b].hits = 100;
    sim.buildings[b].damage = 50;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    let slot = sim.init_army(1, Some(c));
    sim.leaders.at_war[1][0] = true;
    sim.leaders.at_war[0][1] = true;
    let ship = put(&mut sim, 0, t, Pos::new(0x3100, 0x3000));
    sim.units[ship].kind.domain = crate::territory::attrition::Domain::Sea;
    let ship_cell = sim.units[ship].pos.cell();
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(
        sim.ai.armies[1].list[slot].hurry, 0,
        "FILTER_COMBAT's find is land-only"
    );
    assert_ne!(sim.ai.armies[1].list[slot].muster, ship_cell);
    // The second search, the attackers of the building out to 0x1200:
    // still the ship's domain that refuses it.
    sim.order_attack(ship, Obj::Building(b));
    assert_eq!(sim.units[ship].combat.target, Some(Obj::Building(b)));
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(
        sim.ai.armies[1].list[slot].hurry, 0,
        "FILTER_TARGET's find is land-only"
    );
    // The same unit on land is the muster point.
    sim.units[ship].kind.domain = crate::territory::attrition::Domain::Land;
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 1);
    assert_eq!(sim.ai.armies[1].list[slot].muster, ship_cell);
    // Old damage survives the latch. Its first-stage bit alone cannot start a chase.
    sim.buildings[b].under_attack = 1;
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0);
    // A partly built site can have fewer hits than its finished type without any damage.
    sim.buildings[b].active = false;
    sim.buildings[b].construct_hits = 50;
    sim.buildings[b].damage = 0;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0);
}

/// **The siege muster's third search** (item 4672, `docs/ARMY.md` §27):
/// with no enemy unit beside a damaged, attacked building of the target's
/// city and none targeting it, an army that holds siege musters at the
/// nearest enemy combat building within six cells
/// (`ObjectsData::find_building(.., SEARCH_ENEMY, who, 0x1200, 0x200,
/// FILTER_COMBAT)@0065d260`) and hurries. `FILTER_COMBAT`'s building arm
/// (`0067de47`) refuses a city and a type with no attack; the `0x200` flag
/// a cell of another region; the circle arm a building past six cells; and
/// an army with no siege never asks.
#[test]
fn a_siege_army_musters_at_the_enemy_combat_building_beside_its_damaged_city() {
    use crate::cities::build::{BuildType, Ident};
    let (mut sim, c) = sim_with_city();
    let b = sim.cities.cities[c].building;
    sim.buildings[b].hits = 100;
    sim.buildings[b].damage = 50;
    sim.buildings[b].sync_health();
    sim.buildings[b].under_attack = 2;
    let slot = sim.init_army(1, Some(c));
    sim.leaders.at_war[1][0] = true;
    sim.leaders.at_war[0][1] = true;
    let tower_ty = sim.tables.build_types.len();
    sim.tables.build_types.push(BuildType {
        attack: 8,
        ..BuildType::default()
    });
    let at = Pos::new(0x3000 + 4 * UNITS_PER_CELL, 0x3000);
    let tower = sim.add_building(0, at, 1);
    sim.buildings[tower].ty = Some(tower_ty);
    sim.buildings[tower].hits = 100;
    sim.buildings[tower].sync_health();
    let tower_cell = at.cell();
    // No siege: the third search is never asked.
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "no siege, no search");
    let st = soldier_type(&mut sim);
    sim.tables.unit_types[st].combat.siege = true;
    let u = put(&mut sim, 1, st, Pos::new(0x3000, 0x3060));
    sim.army_add_unit(1, slot, u);
    assert!(sim.army_count_siege(1, slot) > 0);
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 1);
    assert_eq!(sim.ai.armies[1].list[slot].muster, tower_cell);
    // A type with no attack is no combat building.
    sim.tables.build_types[tower_ty].attack = 0;
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "attack 0");
    sim.tables.build_types[tower_ty].attack = 8;
    // A city (`+8 & 0x20`) is refused, however armed.
    sim.tables.build_types[tower_ty].ident = Ident::Village;
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "a city");
    sim.tables.build_types[tower_ty].ident = BuildType::default().ident;
    // An unfinished site is not a candidate.
    sim.buildings[tower].active = false;
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "unfinished");
    sim.buildings[tower].active = true;
    // No hits left (`ObjectData::hits_left`, vslot `+0x114`).
    sim.buildings[tower].damage = 100;
    sim.buildings[tower].sync_health();
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "no hits left");
    sim.buildings[tower].damage = 0;
    sim.buildings[tower].sync_health();
    // The region flag: the tower's cell in another region than the
    // damaged building's.
    let land = sim.world.add_region(Terrain::Land);
    let other = sim.world.add_region(Terrain::Land);
    sim.world.set_region(sim.buildings[b].pos.cell(), land);
    sim.world.set_region(tower_cell, other);
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "another region");
    sim.world.set_region(tower_cell, land);
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(sim.ai.armies[1].list[slot].muster, tower_cell);
    // Seven cells out is past `circle_radius[6]`; six is in.
    // A building is moved off its cell's chain and onto the new one, as
    // `remove_from_world`/`add_to_world` do (the walk is by chain, item 5088).
    sim.object_chain_remove(Obj::Building(tower));
    sim.buildings[tower].pos.x = 0x3000 + 7 * UNITS_PER_CELL;
    sim.object_chain_add(Obj::Building(tower));
    sim.world.set_region(sim.buildings[tower].pos.cell(), land);
    sim.find_muster_spot(1, slot, Obj::Building(b), false);
    assert_eq!(sim.ai.armies[1].list[slot].hurry, 0, "seven cells");
    sim.object_chain_remove(Obj::Building(tower));
    sim.buildings[tower].pos.x = 0x3000 + 6 * UNITS_PER_CELL;
    sim.object_chain_add(Obj::Building(tower));
    sim.world.set_region(sim.buildings[tower].pos.cell(), land);
    assert!(sim.find_muster_spot(1, slot, Obj::Building(b), false));
    assert_eq!(
        sim.ai.armies[1].list[slot].muster,
        sim.buildings[tower].pos.cell()
    );
}

// ---- the forts pass (§12, item 4341) ----

/// [`sim_with_rival_city`] with two siege engines and a wagon in the army,
/// and a fort of player 0 (`fort_slot` taken, no city) `dx` east of the
/// army's units in the same region. Returns the sim, the slot and the
/// fort's building.
fn sim_with_rival_fort(siege: i32, dx: i32) -> (Sim, usize, usize) {
    let (mut sim, slot, _fb) = sim_with_rival_city();
    let st = soldier_type(&mut sim);
    sim.tables.unit_types[st].combat.siege = true;
    for i in 0..siege {
        let u = put(&mut sim, 1, st, Pos::new(0x3000 + i * 48, 0x3060));
        sim.army_add_unit(1, slot, u);
    }
    let wt = soldier_type(&mut sim);
    sim.tables.unit_types[wt].cols.unit_flags2 |= uflags2::SUPPLY_OR_HERO;
    let w = put(&mut sim, 1, wt, Pos::new(0x3000, 0x30c0));
    sim.army_add_unit(1, slot, w);
    let fort = sim.add_building(0, Pos::new(0x3000 + dx, 0x3000), 1);
    while sim.leaders.marks.len() < 2 {
        sim.leaders.marks.push(Default::default());
    }
    sim.buildings[fort].fort_slot = Some(sim.leaders.marks[0].forts.take());
    sim.buildings[fort].city = None;
    (sim, slot, fort)
}

/// The `find_target` draw sites a call spent, in order.
fn find_target_sites(sim: &mut Sim, slot: usize) -> Vec<String> {
    sim.trace.trace_phases = true;
    sim.trace.phase_marks.clear();
    sim.find_target(1, slot);
    sim.trace
        .phase_marks
        .iter()
        .map(|(p, _)| p.clone())
        .filter(|p| p.starts_with("Army::find_target"))
        .collect()
}

/// **The forts pass draws once per enemy fort, after its owner's cities
/// and before the next leader's** (`find_target@006f69b0`, `6f7f01..6f81ed`;
/// the call at `6f8026`, `+0x167b`): run1646's 5496 is five city scores, a
/// fort, seven city scores in theirs (item 4341). The army needs two siege
/// (`cmp $0x2, %edi`) and a wagon (`-0x54(%ebp)`); with one engine, or with
/// the fort in another region, the pass spends nothing.
#[test]
fn an_enemy_fort_draws_after_its_owner_s_cities() {
    use crate::ai::army::{SITE_FIND_TARGET_FORT as F, SITE_FIND_TARGET_SCORE as S};
    let (mut sim, slot, _) = sim_with_rival_fort(2, 0x600);
    assert_eq!(
        find_target_sites(&mut sim, slot),
        [S, F, S],
        "leader 0's city, its fort, then my own city"
    );
    let (mut sim, slot, _) = sim_with_rival_fort(1, 0x600);
    assert_eq!(
        find_target_sites(&mut sim, slot),
        [S, S],
        "one siege engine"
    );
    let (mut sim, slot, fort) = sim_with_rival_fort(2, 0x600);
    sim.world
        .fill_region(Terrain::Sea, Cell::new(50, 50), Cell::new(59, 59));
    sim.buildings[fort].pos = Pos::new(55 * 0x300, 55 * 0x300);
    assert_ne!(
        sim.world.region_of(sim.buildings[fort].pos.cell()),
        sim.ai.armies[1].list[slot].reg,
        "the fixture: the fort in its own region"
    );
    assert_eq!(find_target_sites(&mut sim, slot), [S, S], "another region");
}

/// **A near fort of a leader past three ages beats a quiet city of
/// mine**: `v = (draw % 200 + 900) × (ages + 1)`, halved with no city,
/// over `d / 0x300 + 1`, taken on `>=` (`6f8036..6f81c0`), and the tail
/// hands the army the fort's building, not a city's (item 4341).
#[test]
fn a_near_fort_of_an_old_enemy_is_the_target() {
    let (mut sim, slot, fort) = sim_with_rival_fort(2, 0x600);
    // The enemy's city gone; mine quiet on the first pass (`/ 3`): about
    // 300 to 366 against the fort's 600 to 733 at three ages, two cells
    // off (`/ 3`) with no city (`/ 2`) — and 150 to 183 were the ages
    // not multiplied in.
    let enemy = sim.cities.cities.len() - 1;
    sim.cities.cities[enemy].alive = false;
    sim.cities.cities[0].no_heal = false;
    sim.tech[0].ages = 3;
    sim.find_target(1, slot);
    assert_eq!(
        sim.ai.armies[1].list[slot].target,
        Some(Obj::Building(fort)),
        "the fort, by its building"
    );
    // The same fort with no siege to take it is never scored.
    let (mut sim, slot, fort) = sim_with_rival_fort(1, 0x600);
    let enemy = sim.cities.cities.len() - 1;
    sim.cities.cities[enemy].alive = false;
    sim.cities.cities[0].no_heal = false;
    sim.tech[0].ages = 3;
    sim.find_target(1, slot);
    assert_ne!(
        sim.ai.armies[1].list[slot].target,
        Some(Obj::Building(fort))
    );
}

/// **The fort is taken over its owner's city on the same `>=`**: scored
/// after that city, a fort of a leader a hundred ages deep (`× 101`)
/// replaces it as the best (`6f81c3`: `cmp -0x4c(%ebp), %eax` / `jl`, so
/// an equal value takes it too; item 4341).
#[test]
fn a_fort_outscoring_its_owner_s_city_replaces_it() {
    let (mut sim, slot, fort) = sim_with_rival_fort(2, 0x600);
    sim.cities.cities[0].no_heal = false;
    sim.tech[0].ages = 100;
    sim.find_target(1, slot);
    assert_eq!(
        sim.ai.armies[1].list[slot].target,
        Some(Obj::Building(fort)),
        "the fort, scored after the enemy's city"
    );
}

/// **The war arm's `about_to_win` and the `+0x7e8` arm read the leaders'
/// own fields** (item 4360, `docs/ARMY.md` §12): `w44c(who)` is
/// `LeaderData::wonderwin_timer` (run1655's 5667 holds the French clock at
/// 1, so a French army's war arm scores every Russian city x100) and
/// `f7e8(who)` is `LeaderData::pop_issues` (0 for every leader on run1655's
/// 5667 and 5668). The stand-ins answered 0 for both.
#[test]
fn find_target_s_wonder_clock_and_pop_issues_are_the_leaders() {
    use crate::ai::army::target_gate::{SimGate, TargetGateView};
    use crate::ai::army::target_score::TargetScoreView;

    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 3);
    sim.leaders.endgame[1].wonderwin_timer = 1;
    sim.leaders.pop_issues[2] = 1;
    let gate = SimGate {
        sim: &mut sim,
        who: 1,
        slot: 1,
    };
    assert_eq!((gate.w44c(1), gate.w44c(2)), (1, 0), "the wonder clock");
    assert_eq!((gate.f7e8(1), gate.f7e8(2)), (0, 1), "pop_issues");
}

/// **The ally arm reads the leader's own `strong[8]` and `weak[8]`** (item
/// 4553, `docs/ARMY.md` §12): `find_target@006f69b0` scores a mutual ally's
/// cities only when `weak[L] == 0` and `strong[L] != 0` (`+0x250`,
/// `+0x230` of the army's leader). run1782's 1788 holds who=1's `strong[2]`
/// at 0, so theirs spends three score draws (L0's city, its own two) where
/// the stand-ins (`strong` 1, `weak` 0) passed the ally and drew six.
#[test]
fn find_target_s_ally_arm_reads_strong_and_weak() {
    use crate::ai::army::target_gate::{SimGate, TargetGateView, target_leader_gate};

    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 3);
    sim.ai.ai[1].strong[2] = 7;
    sim.ai.ai[1].weak[0] = 3;
    let gate = SimGate {
        sim: &mut sim,
        who: 1,
        slot: 0,
    };
    assert_eq!((gate.x230(1, 2), gate.x230(1, 0)), (7, 0), "strong[]");
    assert_eq!((gate.x250(1, 0), gate.x250(1, 2)), (3, 0), "weak[]");

    // The arm itself: who=2 allied both ways with who=1 at `defense_mod`
    // 0x100 and a difficulty past the stamp clauses.
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 3);
    sim.leaders.allied[1][2] = true;
    sim.leaders.allied[2][1] = true;
    sim.ai.ai[1].defense_mod = 0x100;
    sim.ai.lobby.difficulty = 3;
    let gate_of = |sim: &mut crate::Sim| {
        target_leader_gate(
            &mut SimGate {
                sim,
                who: 1,
                slot: 0,
            },
            2,
        )
    };
    sim.ai.ai[1].strong[2] = 1;
    assert!(
        matches!(gate_of(&mut sim), Ok(Some(_))),
        "a strong ally passes"
    );
    sim.ai.ai[1].strong[2] = 0;
    assert!(
        matches!(gate_of(&mut sim), Ok(None)),
        "strong[2] 0: the ally is skipped"
    );
    sim.ai.ai[1].strong[2] = 1;
    sim.ai.ai[1].weak[2] = 1;
    assert!(
        matches!(gate_of(&mut sim), Ok(None)),
        "weak[2] set: the ally is skipped"
    );
}

/// **The raid-1 level arm reads the leaders' scores** (item 4354,
/// `docs/ARMY.md` §12): `find_target`'s `leaders[i] +0x18 * 4 / 3 <
/// leaders[who] +0x18` is `LeaderData::score` on both sides. run1655b's
/// 5496 holds the French at 12240 and the Russians at 11648, so the test
/// refuses and the city counts by `4 - kind`; the seam's answer (1 for the
/// army's leader, 0 for the rest) passed it always and took the French
/// `1/2000` by its level where theirs took `1/2040`.
#[test]
fn find_target_s_level_arm_compares_the_leaders_scores() {
    use crate::ai::army::target_gate::SimGate;
    use crate::ai::army::target_score::TargetScoreView;

    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 3);
    sim.leaders.score[1].score = 12240;
    sim.leaders.score[2].score = 11648;
    let gate = SimGate {
        sim: &mut sim,
        who: 2,
        slot: 1,
    };
    assert_eq!((gate.f18(1), gate.f18(2)), (12240, 11648));
    assert!(
        gate.f18(1).wrapping_shl(2) / 3 >= gate.f18(2),
        "the level arm is refused"
    );
}

/// **The army's assimilation test is `race != who`, never the `0x100` bit**
/// (ledger A-9, item 4863, `docs/RECGAME.md` §14.4).
/// `Army::do_marching@006f3df0` keeps an own, unattacked city centre less
/// than three quarters damaged only while `CityData::is_unassimilated@00738030`
/// answers 1, and that is `BuildData::is_unassimilated@0062d470` on the
/// centre: the city's `race` (`+0x5f`) against the building's owner.
/// `Army::find_target`'s three readers (`:246`, `:595`, `:684`) call the same
/// predicate. Row 88's who=2 army 6 holds its own city 7 (centre `2/2041`,
/// damage 700 of 1320) on its 6124 tick with `race` 2 and the bit still set:
/// the original retargets (`find_target`'s fourteen draws), and this crate
/// read the bit and kept it. Both directions: the bit set on an assimilated
/// city retargets, and the bit clear on a city of another race keeps it.
#[test]
fn an_army_s_own_city_is_unassimilated_by_its_race_not_the_flag_bit() {
    use crate::ai::army::target_gate::SimGate;
    use crate::ai::army::target_score::TargetScoreView;

    let held = |bit: bool, race: Player| {
        let (mut sim, c) = sim_with_city();
        let t = soldier_type(&mut sim);
        let b = sim.cities.cities[c].building;
        sim.buildings[b].city = Some(c);
        sim.buildings[b].hits = 1320;
        sim.buildings[b].health = 620;
        sim.buildings[b].combat = Some(crate::combat::Profile::default());
        sim.cities.cities[c].unassimilated = bit;
        sim.cities.cities[c].race = Some(race);
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x2000, 0x2000));
        sim.army_add_unit(1, slot, u);
        sim.ai.armies[1].list[slot].target = Some(Obj::Building(b));
        sim.ai.armies[1].list[slot].status = status::MARCHING;
        let gate = SimGate {
            sim: &mut sim,
            who: 1,
            slot,
        }
        .unassimilated(1, 0);
        // The witness is the capture's: a retarget runs `find_target`, which
        // draws its coin and a score per city (here it takes the damaged
        // city back); a kept target marches on and draws nothing.
        let seed = sim.rng.seed;
        sim.do_marching(1, slot);
        (sim.rng.seed != seed, gate)
    };
    assert_eq!(
        held(true, 1),
        (true, false),
        "race 1 on who=1's city: assimilated, the 0x100 bit notwithstanding, so retargeted"
    );
    assert_eq!(
        held(false, 0),
        (false, true),
        "race 0 on who=1's city: unassimilated with the bit clear, so kept"
    );
}

/// **A building that takes a dead target's number is the army's target**
/// (item 4920, `docs/RECGAME.md` §17.2): `ArmyData` keeps `target_o` and
/// `target_who` and no uid. A live target stays where it is, and a dead
/// one of another owner, or of another number, is not repointed.
#[test]
fn a_building_that_takes_a_dead_target_s_number_is_the_army_s_target() {
    let (mut sim, c) = sim_with_city();
    let slot = sim.init_army(1, Some(c));
    let old = sim.add_building(0, Pos::new(0x6000, 0x3000), 1);
    let other = sim.add_building(2, Pos::new(0x6000, 0x4000), 1);
    let new = sim.add_building(0, Pos::new(0x2000, 0x5000), 1);
    let target = |s: &Sim| s.ai.armies[1].list[slot].target;
    let rebind = |s: &mut Sim, t: usize, alive: bool, index: i16| {
        s.ai.armies[1].list[slot].target = Some(Obj::Building(t));
        s.buildings[t].alive = alive;
        s.buildings[new].index = index;
        s.armies_rebind_number(new);
    };
    let o = sim.buildings[old].index;
    rebind(&mut sim, old, true, o);
    assert_eq!(
        target(&sim),
        Some(Obj::Building(old)),
        "a live target stays"
    );
    rebind(&mut sim, old, false, o + 1);
    assert_eq!(target(&sim), Some(Obj::Building(old)), "another number");
    sim.buildings[other].index = o;
    rebind(&mut sim, other, false, o);
    assert_eq!(target(&sim), Some(Obj::Building(other)), "another owner");
    rebind(&mut sim, old, false, o);
    assert_eq!(
        target(&sim),
        Some(Obj::Building(new)),
        "the number's building now"
    );
}

/// **`FILTER_COMBAT` on a building is an attack on a finished non-city**
/// (`Search::valid_filter@0067dbb0`'s building arm, `0067de66`–`0067debc`;
/// item 5006, `docs/RECGAME.md` §19.6.1). The `+0x2c8 & 0x10000` test at
/// `0067debf` is the unit arm, and item 4919 had read it as the building's.
/// Row 96's who=2 tower `2/2021` (`attack` 120, `garrison_max` 5) stood
/// 228 units from who=1's army 0's forming point on 12991; the original's
/// search returned it and the army took the siege arm. Row 138's who=2
/// city `2/2029` (`attack` 80) stood 432 units off on 10234; the search
/// refused it and the army took the move arm, whatever its garrison count.
#[test]
fn an_enemy_tower_is_a_combat_building_and_an_enemy_city_is_not() {
    use crate::cities::build::{BuildType, Ident};
    let (mut sim, _slot, fb) = sim_with_rival_city();
    let tower_ty = sim.tables.build_types.len();
    sim.tables.build_types.push(BuildType {
        attack: 120,
        garrison_max: 5,
        ..BuildType::default()
    });
    sim.buildings[fb].ty = Some(tower_ty);
    sim.buildings[fb].active = true;
    sim.buildings[fb].health = 1477;
    let at = sim.buildings[fb].pos;
    let p = Pos::new(at.x - 4, at.y - 228);
    assert!(
        sim.army_enemy_combat_building_near(1, p),
        "an attack on a finished non-city is FILTER_COMBAT's keep"
    );
    let city_ty = sim.tables.build_types.len();
    sim.tables.build_types.push(BuildType {
        ident: Ident::Village,
        attack: 80,
        garrison_max: 20 | 0x10000,
        ..BuildType::default()
    });
    sim.buildings[fb].ty = Some(city_ty);
    let p = Pos::new(at.x - 288, at.y + 288);
    assert!(
        !sim.army_enemy_combat_building_near(1, p),
        "a city is refused at 67de77, garrison bit or none"
    );
}

/// **The army finders ask the point's `get_tregion`** (item 4974,
/// `tools/region_reads.py`): `Armies::find_local_army@006f32e0` and
/// `find_useful_army@006f2fe0` each call `WorldData::get_tregion` on the
/// point, which answers a `0x100` cell's `region2` when the tile is
/// ocean; this crate asked the plain region there. A point on a shore
/// cell's water finds the sea's army, and the land region (the cell's
/// `region`) finds none. Made to fail by asking either the plain region.
#[test]
fn the_army_finders_ask_the_point_s_get_tregion() {
    use crate::world::{Cell, Terrain, tile};
    let (mut sim, c) = sim_with_city();
    let land = sim
        .world
        .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(29, 59));
    let sea = sim
        .world
        .fill_region(Terrain::Sea, Cell::new(30, 0), Cell::new(59, 59));
    let shore = Cell::new(20, 20);
    let mut d = sim.world.cell_data(shore);
    d.flags |= 0x100;
    d.region2 = Some(sea);
    sim.world.set_cell_data(shore, d);
    sim.world
        .set_tile_field(shore.centre_tile(), tile::SURFACE, tile::SURFACE_OCEAN);
    assert_eq!(
        sim.world.region_of(shore),
        Some(land),
        "a land cell by `region`"
    );
    let s = sim.init_army(1, Some(c));
    sim.ai.armies[1].list[s].reg = Some(sea);
    sim.ai.armies[1].list[s].status |= status::MUSTERING;
    sim.ai.armies[1].list[s].num_captains = 1;
    let t = shore.centre_tile();
    let p = Pos::new(t.x * 192 + 96, t.y * 192 + 96);
    assert_eq!(
        sim.find_local_army(1, p, None).map(|(s, _)| s),
        Some(s),
        "`find_local_army`: the sea's army"
    );
    assert_eq!(
        sim.find_useful_army(1, p),
        Some(s),
        "`find_useful_army`: the sea's army"
    );
}

/// **A defending army's target is asked the slot's `+8 & 1` alone** (item
/// 5082): `Army::do_defending@006f4070:26`–`:29` reads the target's pair,
/// then its `flags & 1`, and enters the block on it — a held unit that
/// boarded or garrisoned (off the map) is cleared and the army musters
/// where it stands, without the friendly-city walk. A closed slot falls
/// through to that walk, which moves the army to its city.
///
/// Made to fail first: with `active` in the test, the off-map target falls
/// through and the army moves to its city.
#[test]
fn a_defending_army_clears_a_target_off_the_map_and_musters_in_place() {
    for closed in [false, true] {
        let (mut sim, c) = sim_with_city();
        let t = soldier_type(&mut sim);
        let slot = sim.init_army(1, Some(c));
        for k in 0..5 {
            let u = put(&mut sim, 1, t, Pos::new(0x1000 + k * 0x200, 0x1000));
            sim.army_add_unit(1, slot, u);
        }
        let held = put(&mut sim, 1, t, Pos::new(0x5000, 0x5000));
        sim.units[held].on_map = false;
        if closed {
            sim.units[held].health = 0;
        }
        let here = Pos::new(0x1400, 0x1000);
        {
            let a = &mut sim.ai.armies[1].list[slot];
            a.target = Some(Obj::Unit(held));
            a.pos = here;
            a.status = status::MARCHING | status::DEFENDING;
        }
        sim.do_defending(1, slot);
        let a = &sim.ai.armies[1].list[slot];
        assert_eq!(a.target, None, "closed {closed}: the target is cleared");
        if closed {
            assert_ne!(a.pos, here, "a closed slot: the walk to the city");
        } else {
            assert_eq!(
                (
                    a.pos,
                    a.muster,
                    a.status & (status::FORMING | status::MARCHING | status::DEFENDING)
                ),
                (here, here.cell(), status::FORMING),
                "off the map: mustered where it stands"
            );
        }
    }
}

/// **A marching army validates a target off the map** (item 5082):
/// `Army::do_marching@006f3df0:25`–`:27` asks the data record's `+8 & 1`
/// alone before the validation, so an own unit that boarded is a non-enemy
/// not under attack and is dropped (`find_target` retried); a closed slot
/// skips the validation and the army keeps it and marches.
///
/// Made to fail first: with `active` in `target_valid`, the off-map unit is
/// kept.
#[test]
fn a_marching_army_drops_a_friendly_target_off_the_map() {
    for closed in [false, true] {
        let (mut sim, c) = sim_with_city();
        let t = soldier_type(&mut sim);
        let slot = sim.init_army(1, Some(c));
        let u = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
        sim.army_add_unit(1, slot, u);
        let held = put(&mut sim, 1, t, Pos::new(0x5000, 0x5000));
        sim.units[held].on_map = false;
        if closed {
            sim.units[held].health = 0;
        }
        sim.ai.armies[1].list[slot].target = Some(Obj::Unit(held));
        sim.ai.armies[1].list[slot].status = status::MARCHING;
        sim.do_marching(1, slot);
        let kept = sim.ai.armies[1].list[slot].target == Some(Obj::Unit(held));
        assert_eq!(kept, closed, "closed {closed}: the target kept");
    }
}

/// **`Army::engagement@006f5160`'s seed reads the action's own pair**
/// (`6f5333`–`6f5369`, vslot `+0x3c`'s `+8`/`+0xc`, item 5084): a
/// fighter whose head attack is on one foe, with a mandatory attack on
/// another queued behind it, seeds the army with the head's foe, not the
/// copy's.
#[test]
fn the_engagement_seed_is_the_action_s_target_not_the_queued_one() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(0x5000, 0x5000);
    sim.ai.armies[1].list[slot].pos = p;
    let mine: Vec<usize> = (0..3)
        .map(|k| put(&mut sim, 1, t, Pos::new(p.x + k * 0x40, p.y)))
        .collect();
    for &u in &mine {
        sim.army_add_unit(1, slot, u);
    }
    let foe = put(&mut sim, 0, t, Pos::new(p.x + 0x100, p.y));
    let queued = put(&mut sim, 0, t, Pos::new(p.x + 0x200, p.y));
    sim.add_attack_order(mine[0], Obj::Unit(foe), QueuePos::New, false, true);
    sim.add_attack_order(mine[0], Obj::Unit(queued), QueuePos::Last, true, false);
    assert_eq!(sim.units[mine[0]].combat.target, Some(Obj::Unit(queued)));
    assert_eq!(
        sim.army_engagement_seed(1, slot),
        Some((mine[0], Obj::Unit(foe)))
    );
}

/// **The muster's enemy search keeps its element's region** (item 5253,
/// `docs/RECGAME.md` §132): `ObjectsData::find_unit@0065ca80` with
/// `0x200` in its flags keeps a candidate only when its cell's `WData`
/// region is the search point's (`uVar6 = param_6 & 0x200`). Row 86's 4584
/// tick (run2466): who=6's army searched round its dock `6/2021`, a sea
/// cell, and took nothing on the land beside it; ours took who=7's `7/39`
/// one cell off. Here the point is a sea cell: the nearer enemy stands on
/// the land and is no find, the farther one on a cell of the point's
/// region is. `cast_entrench`'s search (`0x2000`, no region flag) still
/// takes the nearer. Made to fail by dropping the gate: the gated search
/// answers the land unit.
#[test]
fn the_muster_s_enemy_search_keeps_the_element_s_region() {
    use crate::combat::Profile;
    use crate::world::{Cell, Pos, Terrain};
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let land = sim.world.add_region(Terrain::Land);
    let sea = sim.world.add_region(Terrain::Sea);
    for x in 0..60 {
        for y in 0..60 {
            sim.world
                .set_region(Cell::new(x, y), if x < 30 { land } else { sea });
        }
    }
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut crate::Sim, cx: i32| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(1, index, Pos::new(cx * 768 + 384, 30 * 768 + 384), 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.kind = sim.tables.unit_types[ty].kind;
        sim.add_unit(u)
    };
    let ashore = put(&mut sim, 29);
    let afloat = put(&mut sim, 32);
    let at = Pos::new(30 * 768 + 384, 30 * 768 + 384);
    let land_domain = Some(crate::territory::attrition::Domain::Land);
    assert_eq!(
        sim.nearest_enemy_attacker_in(0, at, 0x900, land_domain, true),
        Some(afloat),
        "0x200: the point's region only"
    );
    assert_eq!(
        sim.nearest_enemy_attacker_in(0, at, 0x900, land_domain, false),
        Some(ashore),
        "no region flag: the nearer"
    );
    assert_eq!(sim.nearest_enemy_attacker(0, at, 0x900), Some(ashore));
}

/// Two armies of who=1 on one pool index: `lister` holds the members (a
/// soldier and `extra`), and `bare`, its own list empty, names the same
/// index — row 86's who=7 armies 1 and 3 on group 455 (item 5260).
fn shared_index(sim: &mut Sim, c: usize, extra: usize) -> (usize, usize, usize) {
    let soldier = soldier_type(sim);
    let bare = sim.init_army(1, Some(c));
    let lister = sim.init_army(1, Some(c));
    let f = put(sim, 1, soldier, Pos::new(0x1000, 0x1000));
    let x = put(sim, 1, extra, Pos::new(0x1000, 0x1000));
    sim.army_add_unit(1, lister, f);
    sim.army_add_unit(1, lister, x);
    let p = sim.ai.armies[1].list[lister]
        .group
        .pool
        .expect("lister's index");
    sim.ai.armies[1].list[bare].group.pool = Some(p);
    sim.ai.armies[1].list[bare].units.clear();
    assert!(
        sim.record_seat(1, bare).is_some(),
        "bare's record is lister's"
    );
    (bare, lister, x)
}

/// **An army that lists nobody on a shared index walks the record's
/// members on its spellcaster turn** (item 5260, `docs/RECGAME.md`
/// §139): `Army::use_generals@006f4c30` (and `use_spies`, `use_scouts`,
/// one shape) reads the group record its slot names, as `Army::count`
/// does. Row 86's who=7 army 3 lists nobody on group 455, counts 16
/// captains there, and theirs throws the hero coin twice on run2466's
/// 6396 where ours, walking army 3's own empty list, threw none. Here
/// the Scout's coin stands for it. Made to fail with the walk back on
/// the army's own list.
#[test]
fn an_army_on_a_shared_index_offers_the_record_s_members_the_spellcaster_turn() {
    use crate::units::think::spellcaster::SITE_SPECIAL_COIN;
    let (mut sim, c) = sim_with_city();
    sim.ai.lobby.difficulty = 3;
    let mut tree = crate::tech::TechTree::new();
    for _ in 0..=SCOUT {
        tree.add(crate::tech::TypeDef::unit(
            "Scout",
            crate::tech::UnitTraits::default(),
        ));
    }
    sim.set_tech_tree(tree);
    let scout = sim.add_unit_type(crate::UnitType {
        hits: 100,
        tree: Some(SCOUT),
        type_index: 0x45,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::FLAG2_SCOUT,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let (bare, _, _) = shared_index(&mut sim, c, scout);
    let phase = sim.ai.armies[1].list[bare].phase();
    let frame = (30 - phase).rem_euclid(128) + 128;
    assert_ne!((frame + phase) % 256, 0);
    sim.frame = frame;
    sim.trace.trace_phases = true;
    let seed = sim.rng.seed;
    sim.army_process(1, bare, false);
    assert_ne!(
        sim.ai.armies[1].list[bare].num_captains, 0,
        "the record's members are counted"
    );
    assert_ne!(sim.rng.seed, seed, "the record's Scout throws the coin");
    assert!(
        sim.trace
            .phase_marks
            .iter()
            .any(|(m, _)| m == SITE_SPECIAL_COIN),
        "at the special arm's site"
    );
}

/// **An army that lists nobody on a shared index normalizes the record**
/// (item 5260, `docs/RECGAME.md` §139): `Army::normalize@006f9b50` runs
/// `Group::normalize` on the record its slot names, whose tail writes
/// `speed = new_speed = UnitData::speed(find_leader)`. Row 86's who=7
/// army 3 takes its turn on run2466's 6396 and group 455 reads `speed` 24
/// after the leader's report, where ours left the record's pair to the
/// report and read 27. Made to fail with the tail on the army's own seat.
#[test]
fn an_army_on_a_shared_index_resets_the_record_s_speed_pair_on_its_normalize() {
    let (mut sim, c) = sim_with_city();
    let soldier = soldier_type(&mut sim);
    let (bare, lister, _) = shared_index(&mut sim, c, soldier);
    let leader = sim.group_compute_speed(&sim.army_group(1, lister));
    assert_ne!(leader, 0, "the record has a leader with a speed");
    let st = &mut sim.ai.armies[1].list[lister].group;
    st.speed = 3;
    st.new_speed = 7;
    sim.army_normalize_as(1, bare, true);
    let st = &sim.ai.armies[1].list[lister].group;
    assert_eq!(
        (st.speed, st.new_speed),
        (leader, leader),
        "the record's pair is its leader's own"
    );
}

/// **An army that lists nobody on a shared index claims the record when it
/// sends it home** (item 5265, `docs/RECGAME.md` §144):
/// `Army::send_here@006f98a0:47` writes the army's number into each group
/// record whose `num` (`+0xc`) is set, and `Army::close@006f8ea0` then
/// finds the record naming it and writes `army` −1. Row 86's who=7 army 3,
/// unlinked on group 455 beside army 1, disbands on run2466's 7390, and
/// theirs reads `army` −1 on 7391 where ours, gating the claim on army 3's
/// own empty list, kept army 1's. Made to fail with the gate back on the
/// army's own list.
#[test]
fn an_army_on_a_shared_index_claims_the_record_it_sends_home_and_its_close_unlinks_it() {
    let (mut sim, c) = sim_with_city();
    let soldier = soldier_type(&mut sim);
    let (bare, lister, _) = shared_index(&mut sim, c, soldier);
    sim.ai.armies[1].list[bare].group.unlinked = true;
    let p = sim.ai.armies[1].list[lister]
        .group
        .pool
        .expect("lister's index");
    let id = 64 + usize::from(p);
    let army = |sim: &Sim| sim.group_slot_image(id).0[1];
    assert_eq!(
        army(&sim),
        i64::from(sim.ai.armies[1].list[lister].army),
        "the record names lister"
    );
    sim.send_here(1, bare, Pos::new(0x1800, 0x1800), MoveKind::MoveTo);
    assert_eq!(
        army(&sim),
        i64::from(sim.ai.armies[1].list[bare].army),
        "the send writes bare's number"
    );
    sim.close_army(1, bare);
    assert_eq!(army(&sim), -1, "bare's close writes -1 on the record");
    assert_eq!(
        sim.group_slot_image(id).1.len(),
        2,
        "the members stay listed"
    );
}

/// **A thin army that lists nobody on a shared index merges the record's
/// members** (item 5453, `docs/RECGAME.md` §198): `Army::process
/// @006f93d0`'s merge arm (`6f96ce`..`6f9788`) walks `groups[list[i]]`
/// back to front and `add_unit`s each member whose slot bit is set into
/// the stronger army, then closes. Row 42's who=7 army 0 shares record 448
/// with army 3 on run2824's packet at 5347; on 5,348 it hands `7/158`,
/// `7/16`, `7/157`, `7/156` and `7/155` to army 1 (each `add_unit` hooked,
/// `ecx` army 1), and `set_group` points `7/16` and `7/155` at 451. Ours
/// walked army 0's own empty list and moved nobody. Made to fail with the
/// walk back on the army's own list.
#[test]
fn a_thin_army_on_a_shared_index_merges_the_record_s_members() {
    let (mut sim, c) = sim_with_city();
    let soldier = soldier_type(&mut sim);
    let wagon = sim.add_unit_type(crate::UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::SUPPLY_OR_HERO,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let here = Pos::new(0x1000, 0x1000);
    let strong = sim.init_army(1, Some(c));
    for _ in 0..5 {
        let f = put(&mut sim, 1, soldier, here);
        sim.army_add_unit(1, strong, f);
    }
    // A thin record: one soldier and three wagons, `num_standard` 1 under
    // half of 4 captains.
    let (bare, lister, _) = shared_index(&mut sim, c, wagon);
    for _ in 0..2 {
        let w = put(&mut sim, 1, wagon, here);
        sim.army_add_unit(1, lister, w);
    }
    let members = sim.ai.armies[1].list[lister].units.clone();
    assert_eq!(members.len(), 4, "the record lists four");
    assert!(
        sim.ai.armies[1].list[bare].units.is_empty(),
        "bare lists nobody"
    );
    let a = &mut sim.ai.armies[1].list[strong];
    a.num_captains = 5;
    a.num_standard = 5;
    let into = sim.ai.armies[1].list[strong].group.pool;
    assert_ne!(into, sim.ai.armies[1].list[lister].group.pool);
    sim.army_process(1, bare, true);
    assert!(!sim.ai.armies[1].list[bare].valid, "bare merged and closed");
    for &m in &members {
        assert_eq!(
            sim.units[m].group_ptr, into,
            "the record's member {m} is pointed at the strong army's group"
        );
        assert!(
            sim.ai.armies[1].list[strong].units.contains(&m),
            "and listed there"
        );
    }
}

/// **The merge hands on a member by its slot bit** (item 5454, reader A's
/// F6 of the pass of 2026-12-20, third; `docs/RECGAME.md` §198, §201):
/// `Army::process@006f93d0`'s merge arm tests each record member's vslot
/// `+8` (`flags & 1`) before `add_unit`. The record of the test above, with
/// one wagon closed and one open past its hits: the closed one stays where
/// it was, the open one is handed on. `tick`'s `normalize` drops a closed
/// member before the arm on every path `army_process` takes, so the walk is
/// held through the view's own `merge_into`. Made to fail with the slot test
/// asking hit points. Dropped, it fails nothing: `army_add_unit`'s own head
/// refuses a closed unit (`open()`), so the closed arm is the callee's too.
#[test]
fn the_merge_hands_on_a_member_by_its_slot_bit() {
    use crate::ai::army::army_process_view::ArmyProcessView;
    let (mut sim, c) = sim_with_city();
    let soldier = soldier_type(&mut sim);
    let wagon = sim.add_unit_type(crate::UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::SUPPLY_OR_HERO,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let here = Pos::new(0x1000, 0x1000);
    let strong = sim.init_army(1, Some(c));
    for _ in 0..5 {
        let f = put(&mut sim, 1, soldier, here);
        sim.army_add_unit(1, strong, f);
    }
    let (bare, lister, _) = shared_index(&mut sim, c, wagon);
    let mut wagons = Vec::new();
    for _ in 0..2 {
        let w = put(&mut sim, 1, wagon, here);
        sim.army_add_unit(1, lister, w);
        wagons.push(w);
    }
    let (closed, past) = (wagons[0], wagons[1]);
    sim.units[closed].health = 0;
    sim.units[closed].open_past_hits = false;
    sim.units[past].health = -3;
    sim.units[past].open_past_hits = true;
    let was = sim.units[closed].group_ptr;
    let into = sim.ai.armies[1].list[strong].group.pool;
    SimProcess {
        s: &mut sim,
        who: 1,
        slot: bare,
    }
    .merge_into(strong);
    let listed = |sim: &Sim, u: usize| sim.ai.armies[1].list[strong].units.contains(&u);
    assert!(
        sim.units[past].group_ptr == into && listed(&sim, past),
        "the member open past its hits is handed on"
    );
    assert!(
        sim.units[closed].group_ptr == was && !listed(&sim, closed),
        "the closed member is not"
    );
}

/// Row 36 of the twenty-eighth's index 6 on 10978 (item 5274,
/// `docs/RECGAME.md` §153), built small: `old` holds `members` linked on
/// its index; `new`, unlinked and empty on the same index, claims the
/// record and closes, so the index's one record is the orphan the close
/// leaves, stamped as `old`'s copy is. Returns `(old, index)`.
fn claimed_and_closed(sim: &mut Sim, c: usize, members: &[usize]) -> (usize, u8) {
    let old = sim.init_army(1, Some(c));
    for &m in members {
        sim.army_add_unit(1, old, m);
    }
    let p = sim.ai.armies[1].list[old].group.pool.expect("old's index");
    let new = sim.init_army(1, Some(c));
    sim.ai.armies[1].list[new].group.pool = Some(p);
    sim.ai.armies[1].list[new].group.unlinked = true;
    sim.army_take_held_at_claim(1, new);
    assert_eq!(
        sim.ai.armies[1].list[new].units,
        members.to_vec(),
        "new takes old's record"
    );
    sim.ai.armies[1].list[new].group.unlinked = false;
    sim.close_army(1, new);
    assert!(sim.ai.armies[1].list[old].units.is_empty());
    assert!(sim.ai.armies[1].list[old].group.unlinked);
    (old, p)
}

/// **A record a closed army leaves on the index wins it from an unlinked
/// army stamped the same** (item 5274, `docs/RECGAME.md` §153). Row 36's
/// who=7 army 1 takes army 0's record 454 and closes on 10978; both
/// copies read `stamp` 10976, and theirs' `get_open_slot` counts the five
/// members and passes the index by: Catapult `7/193`'s push takes 464.
///
/// **Made to fail on purpose**: with the tie to the army (`>`), the
/// index answers `old`'s empty copy, reads open, and the push takes it.
#[test]
fn an_orphan_stamped_with_the_unlinked_army_holds_the_index() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let b = put(&mut sim, 1, t, Pos::new(0x1400, 0x1000));
    let j = put(&mut sim, 1, t, Pos::new(0x1800, 0x1000));
    let (old, p) = claimed_and_closed(&mut sim, c, &[a, b]);
    assert_eq!(
        sim.ai.armies[1].list[old].group.stamp,
        sim.pool_record(1, p).1.stamp,
        "the two copies are stamped alike"
    );
    assert_eq!(sim.pool_army(1, p), None, "old does not answer the index");
    assert_eq!(sim.pool_members(1, p), vec![a, b], "the orphan holds it");
    assert_ne!(sim.pool_slot_for(1, &[j]), p, "and it is not open");
    assert_eq!(sim.units[a].group_ptr, Some(p));
}

/// **A listed joiner that walks is appended to the record again**
/// (item 5274, `docs/RECGAME.md` §153): `go_to_unit`'s push kills it out
/// of the record its `+0x80` names, so `Army::add_unit`'s
/// `Army::member@006f8de0` finds it gone and `Group::add` appends it.
/// Row 36's who=7 Catapults `7/193` and `7/194` walk on 10978 and come
/// back to record 454's tail: run2481 reads `[189, 190, 191, 193, 194]`.
///
/// **Made to fail on purpose**: with membership asked before the walk,
/// the joiner is left out of the record (`[a, c]`) and points nowhere in it.
#[test]
fn a_listed_joiner_that_walks_is_appended_to_the_record_again() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let a = put(&mut sim, 1, t, Pos::new(0x1000, 0x1000));
    let b = put(&mut sim, 1, t, Pos::new(0x1000 + 0x900, 0x1000));
    let d = put(&mut sim, 1, t, Pos::new(0x1100, 0x1000));
    let (old, p) = claimed_and_closed(&mut sim, c, &[a, b, d]);
    assert_eq!(sim.army_of(b), None);
    assert_eq!(sim.add_to_army(b), Some(old));
    assert_eq!(
        sim.pool_members(1, p),
        vec![a, d, b],
        "killed out by the walk's push, appended by add_unit"
    );
    assert_eq!(sim.units[b].group_ptr, Some(p), "and pointed at it");
}

/// **The army's three readers ask the slot's bit** (item 5401,
/// `docs/RECGAME.md` §195.2): `Army::add_unit@006f9f40:25`-`:30` returns on
/// vslot `+8`, `Army::center_of_gravity@006f8a20:25`-`:30` sums a member
/// on `+8 & 1`, vslot `+8` and `+0xbc`, and `Army::is_engaged@006f56d0:30`
/// counts one on vslot `+8` and `+0xbc`. None reads hit points: a member
/// open past its hits joins, weighs in the centre, and counts as engaged.
#[test]
fn an_army_member_open_past_its_hits_joins_weighs_and_engages() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(3168, 31584);
    let fb = sim.add_building(0, Pos::new(3168, 30816), 1);
    sim.buildings[fb].hits = 1200;
    sim.buildings[fb].health = 1200;
    sim.declare_war(1, 0);
    {
        let a = &mut sim.ai.armies[1].list[slot];
        a.pos = p;
        a.target = Some(Obj::Building(fb));
    }
    // `a` stands, `b` (open past its hits) fights, three cells east.
    let a = put(&mut sim, 1, t, Pos::new(p.x, p.y - 0x200));
    let b = put(&mut sim, 1, t, Pos::new(p.x + 3 * 0x300, p.y - 0x200));
    sim.army_add_unit(1, slot, a);
    sim.units[b].health = -10;
    sim.units[b].open_past_hits = true;
    sim.army_add_unit(1, slot, b);
    assert!(
        sim.ai.armies[1].list[slot].units.contains(&b),
        "add_unit takes the open member"
    );
    let ca = sim.units[a].pos.cell();
    let cb = sim.units[b].pos.cell();
    assert_eq!(
        sim.army_centre_of_gravity(1, slot),
        Cell {
            x: (ca.x + cb.x) / 2,
            y: (ca.y + cb.y) / 2
        },
        "the open member weighs in the centre"
    );
    sim.add_attack_order(b, Obj::Building(fb), QueuePos::New, true, true);
    assert!(
        sim.army_is_engaged(1, slot),
        "the open member is the one fighting, one of two"
    );
}

/// **A member open past its hits is still its army's** (item 5412,
/// `docs/RECGAME.md` §195.3): `Object::get_army@00649d70` asks
/// `GroupData::member(o, who, 1)@0070f8f0`, whose third argument reads the
/// slot's `flags & 1` (`:12`-`:16`) and no hit points, so `Unit::add_to_army@005f7740`
/// returns the unit's own army at `:17`-`:20` and never looks for another.
/// Row 29's 14,318: who 4's `o` 42 (`damage` 210 on `myhits` 200, open), idle
/// in army group 259, stays there in the original and joined army 4/3's group
/// 256 in ours.
#[test]
fn a_member_open_past_its_hits_is_still_its_army_s() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let p = Pos::new(3168, 31584);
    sim.ai.armies[1].list[slot].pos = p;
    let a = put(&mut sim, 1, t, Pos::new(p.x, p.y - 0x200));
    let b = put(&mut sim, 1, t, Pos::new(p.x + 0x300, p.y - 0x200));
    sim.army_add_unit(1, slot, a);
    sim.army_add_unit(1, slot, b);
    let group = sim.units[b].group_ptr;
    sim.units[b].health = -10;
    sim.units[b].open_past_hits = true;
    assert_eq!(sim.army_of(b), Some(slot), "get_army reads the slot's bit");
    assert_eq!(
        sim.add_to_army(b),
        Some(slot),
        "add_to_army returns its own army"
    );
    assert_eq!(
        sim.units[b].group_ptr, group,
        "and the member keeps its group"
    );
    // Closed, it is in no army.
    sim.units[b].open_past_hits = false;
    assert_eq!(sim.army_of(b), None, "a closed slot is no member");
}

/// **`Army::count` counts a member open past its hits** (item 5431, the
/// ledger's A-12; `Army::count@006f9120:13`-`:22` →
/// `GroupData::count@00711720:43`, `(obj + 8 & 1) == 0` skips the member
/// ahead of the switch, on every arm, and reads no hit points).
#[test]
fn the_army_s_count_asks_the_slot_s_bit() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    let p = put(&mut sim, 1, t, Pos::new(0x3080, 0x3000));
    let d = put(&mut sim, 1, t, Pos::new(0x3100, 0x3000));
    for u in [a, p, d] {
        sim.army_add_unit(1, slot, u);
    }
    sim.units[p].health = -10;
    sim.units[p].open_past_hits = true;
    sim.units[d].health = 0;
    assert_eq!(sim.army_count(1, slot, |_, _| true), 2, "a and p, not d");
}

/// **`Army::add_unit`'s join asks the group's members on the slot's bit**
/// (item 5431, A-12): a group whose one member is open past its hits is
/// still the army's, and the next unit joins it rather than a new push.
#[test]
fn an_army_whose_member_is_open_past_its_hits_keeps_its_group_for_the_next_join() {
    let (mut sim, c) = sim_with_city();
    let t = soldier_type(&mut sim);
    let slot = sim.init_army(1, Some(c));
    let a = put(&mut sim, 1, t, Pos::new(0x3000, 0x3000));
    sim.army_add_unit(1, slot, a);
    let pool = sim.ai.armies[1].list[slot].group.pool;
    sim.units[a].health = -10;
    sim.units[a].open_past_hits = true;
    let b = put(&mut sim, 1, t, Pos::new(0x3080, 0x3000));
    sim.army_add_unit(1, slot, b);
    assert_eq!(sim.ai.armies[1].list[slot].group.pool, pool);
    assert_eq!(sim.units[b].group_ptr, pool);
}

/// **A defeated ally's attacked city still calls the armies** (item 5536):
/// `Army::release_mustering@006f87c0:41` and
/// `Army::find_besieged_city@006f58b0:33` walk the leaders on
/// `leader_flags & 1`, which a defeat keeps.
#[test]
fn a_defeated_ally_s_attacked_city_releases_and_calls_an_army() {
    let (mut sim, c) = sim_with_city_slots(3);
    sim.leaders.allied[1][2] = true;
    sim.leaders.allied[2][1] = true;
    let mut theirs = sim.cities.cities[c].clone();
    theirs.owner = 2;
    theirs.no_heal = true;
    theirs.building = sim.add_building(2, theirs.pos, 1);
    sim.cities.cities.push(theirs);
    sim.leaders.defeated[2] = true;
    let s = sim.init_army(1, Some(c));
    sim.roster.muster[1].cap = 200;
    sim.ai.lobby.difficulty = 3;
    sim.ai.armies[1].list[s].num_standard = 5;
    assert!(sim.release_mustering(1, s), "released at five");
    assert!(sim.find_besieged_city(1, s), "and sent to it");
}

/// **A city another army of its owner musters at is passed over by that
/// army's squads, not by its fighting line** (item 5629, `docs/RECGAME.md`
/// §254): `6f5aa6` is `cmpl $5, 0x14(army)`, `ArmyData::num_captains`. Two
/// cities of one score, the last taken on the tie; an army of five captains
/// with a wagon among them (`num_standard` 4) at the last sends the
/// caller to the first.
#[test]
fn a_besieged_city_with_an_army_of_five_captains_is_passed_over() {
    for (captains, standard, taken) in [(4, 4, 1), (5, 4, 0), (5, 5, 0)] {
        let (mut sim, first) = sim_with_city_slots(3);
        sim.cities.cities[first].no_heal = true;
        let mut last = sim.cities.cities[first].clone();
        last.building = sim.add_building(1, last.pos, 1);
        sim.cities.cities.push(last);
        let cities = [first, sim.cities.cities.len() - 1];
        let s = sim.init_army(1, Some(first));
        sim.ai.armies[1].list[s].city = None;
        let other = sim.init_army(1, Some(cities[1]));
        let a = &mut sim.ai.armies[1].list[other];
        a.num_captains = captains;
        a.num_standard = standard;
        assert!(sim.find_besieged_city(1, s));
        assert_eq!(
            sim.ai.armies[1].list[s].target,
            Some(Obj::Building(sim.cities.cities[cities[taken]].building)),
            "captains {captains}, standard {standard}"
        );
    }
}

/// **`find_target` reads a defeated leader's flags as they are** (item 5536):
/// its head averages the seas over `leader_flags & 1` and its cities' walk
/// asks `& 2`; `Leader::defeat` trades `2` for `0x40` and leaves `1` and `4`.
#[test]
fn find_target_s_head_counts_a_defeated_leader_and_its_walk_does_not() {
    use crate::ai::army::target_gate::{SimGate, TargetGateView};
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 3);
    sim.cities.nation[2].human = true;
    sim.leaders.defeated[2] = true;
    let gate = SimGate {
        sim: &mut sim,
        who: 1,
        slot: 0,
    };
    assert_eq!(gate.lflags(2) & 7, 5, "seated and human, out of play");
    assert_eq!(gate.lflags(7), 0, "an empty slot");
}

/// **A defeated leader's armies are not walked, and the hurry bit stands**
/// (item 5548, `docs/RECGAME.md` §217): `Armies::process_all@006f3b00:15`
/// skips a leader on `leader_flags2 & 10`, whose 2 the defeat raises
/// (`Leader::defeat@006ecb00:67`). A live leader's bit is consumed.
#[test]
fn a_defeated_leader_s_armies_are_not_walked_and_keep_the_hurry_bit() {
    for (defeated, hurry, left) in [(false, 0, 4), (true, status::HURRY, 5)] {
        let (mut sim, _, _, s) = sim_with_army();
        sim.leaders.defeated[1] = defeated;
        let a = &mut sim.ai.armies[1].list[s];
        a.status |= status::HURRY;
        a.human_frame = 5;
        sim.armies_process_all();
        let a = &sim.ai.armies[1].list[s];
        assert!(a.valid, "defeated {defeated}");
        assert_eq!(
            (a.status & status::HURRY, a.human_frame),
            (hurry, left),
            "defeated {defeated}"
        );
    }
}

/// `find_target`'s × 4 on an enemy capital asks the army's **owner** for
/// World Government (item 5600, `6f69b0:471`), not the city's.
#[test]
fn the_target_score_asks_the_army_s_owner_for_world_government() {
    use crate::ai::army::target_gate::SimGate;
    use crate::ai::army::target_score::TargetScoreView;
    let (mut sim, c) = sim_with_city();
    let gg = sim.lay_world_government();
    let slot = sim.init_army(1, Some(c));
    for (holder, want) in [(0, false), (1, true)] {
        sim.tech[holder].tech[gg] = true;
        let mut gate = SimGate {
            sim: &mut sim,
            who: 1,
            slot,
        };
        assert_eq!(gate.has_preq(), want, "held by {holder}");
    }
}

/// `who`'s city list, each record after `like`: one a slot, live where
/// `live` names it, each four cells east of the last.
fn city_slots(
    sim: &mut Sim,
    like: &crate::cities::city::City,
    who: Player,
    slots: usize,
    live: &[usize],
) -> Vec<usize> {
    (0..slots)
        .map(|k| {
            let mut city = like.clone();
            city.alive = live.contains(&k);
            (city.owner, city.founder, city.race) = (who, who, Some(who));
            city.capital = k == 0;
            city.pos = Pos::new(0x1800 + k as i32 * 0xc00, 0x3000 + i32::from(who) * 0x1800);
            city.building = sim.add_building(who, city.pos, 1);
            sim.cities.cities.push(city);
            let c = sim.cities.cities.len() - 1;
            sim.buildings[sim.cities.cities[c].building].city = Some(c);
            c
        })
        .collect()
}

/// [`sim_with_city`] on one land region, its city's record taken out and
/// handed back as [`city_slots`]'s pattern.
fn sim_with_no_city() -> (Sim, crate::cities::city::City) {
    let (mut sim, home) = sim_with_city();
    let land = sim
        .world
        .fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
    let mut like = sim.cities.cities.remove(home);
    like.reg = Some(land);
    (sim, like)
}

/// **An army with nobody left walks its leader's slots up to the live
/// count** (item 5658; `Army::process@006f93d0:64`-`:83`): from slot 0, dead
/// ones counted, to `city_num`. A live city under that is where the group is
/// sent before the army closes; one past it is never reached, and the army
/// closes with no order. `close` halts the group either way, so what is left
/// is its record: sent, `order_num` steps, `form_num` is the captains' and
/// `ox`, `oy` the city's; not sent, the four stand. The rows are the
/// original's cells on run1948 f 9357 (`pass-1239/runner-4/city_slots.py b5`).
#[test]
fn an_army_with_nobody_left_is_sent_to_a_slot_under_the_live_count() {
    // (cell, live slots of 4, the slot sent to, the army's `city` after)
    for (cell, live, sent, scan) in [
        ("5.1", &[0, 1, 3][..], Some(0), 0),
        ("5.2", &[3], None, 1),
        ("5.3", &[0], Some(0), 0),
        ("5.4", &[1, 3], Some(1), 1),
        ("5.5", &[1], None, 1),
        ("no city at all", &[], None, 0),
    ] {
        let (mut sim, like) = sim_with_no_city();
        let list = city_slots(&mut sim, &like, 1, 4, live);
        let ty = soldier_type(&mut sim);
        let slot = sim.init_army(1, None);
        for i in 0..3 {
            let u = put(&mut sim, 1, ty, Pos::new(0x4800 + i * 0x300, 0x6000));
            sim.units[u].decoy = true;
            sim.army_add_unit(1, slot, u);
        }
        let a = &mut sim.ai.armies[1].list[slot];
        a.status = 18;
        a.group.order_num = 18;
        a.group.form_num = 1;
        let pool = a.group.pool.expect("the army's group is pushed");
        sim.army_normalize(1, slot);
        let a = &sim.ai.armies[1].list[slot];
        assert_eq!((a.num_captains, a.num_standard), (3, 0), "run1948's army 2");

        sim.army_process(1, slot, true);
        let a = &sim.ai.armies[1].list[slot];
        assert!(!a.valid, "{cell}: closed");
        let line = sim.checksum_groups();
        let rec = line
            .ranges
            .iter()
            .find(|r| r.record == 64 + i16::from(pool) && r.field == "id..march")
            .expect("the closed group's record");
        let word = |f: usize| i32::from_le_bytes(rec.bytes[f - 4..f].try_into().unwrap());
        let at = sent.map_or(Pos::new(0, 0), |k| sim.cities.cities[list[k]].pos);
        assert_eq!(
            [0x18, 0x1c, 0x2c, 0x44].map(word),
            if sent.is_some() {
                [at.x, at.y, 19, 3]
            } else {
                [0, 0, 18, 1]
            },
            "{cell}: `ox`, `oy`, `order_num`, `form_num`"
        );
        assert_eq!(word(0x10), -1, "{cell}: halted");
        let a = &sim.ai.armies[1].list[slot];
        assert_eq!(
            a.city,
            Some(list[scan]),
            "{cell}: the walk's cursor, `+0x20`"
        );
    }
}

/// **A besieged city is looked for up to the army's own leader's
/// `city_mark`** (item 5658; `Army::find_besieged_city@006f58b0:40`, `:106`),
/// in every friendly leader's list, and `Cities::close_city@00733310` lowers
/// the mark past each dead tail slot and leaves it for a dead slot below. The
/// ally's slot 7 is run2266 f 8889's (`pass-1239/runner-4/city_slots.py b7`):
/// never reached at the mark of 7, taken at 8.
#[test]
fn a_besieged_city_is_looked_for_up_to_the_army_s_own_mark() {
    for (cell, slots, live, besieged, found) in [
        (
            "7.3, the tail lost",
            8,
            &[0, 1, 2, 3, 4, 5, 6][..],
            7,
            false,
        ),
        ("7.4, the mark 8", 8, &[0, 1, 2, 3, 4, 5, 6, 7], 7, true),
        ("a dead slot below the tail", 8, &[0, 7], 7, true),
        ("7.7, slot 6 lost too", 8, &[0, 1, 2, 3, 4, 5], 6, false),
        ("7.1, past the dead 2 and 1", 4, &[0], 1, false),
        ("7.1, under the mark", 4, &[0], 0, true),
    ] {
        let (mut sim, like) = sim_with_no_city();
        city_slots(&mut sim, &like, 1, slots, live);
        let ally = city_slots(&mut sim, &like, 0, 8, &[0, 1, 2, 3, 4, 5, 6, 7]);
        sim.leaders.allied[0][1] = true;
        sim.leaders.allied[1][0] = true;
        sim.cities.cities[ally[besieged]].no_heal = true;
        let own = sim.city_in_slot(1, 0);
        let slot = sim.init_army(1, own);
        assert_eq!(sim.find_besieged_city(1, slot), found, "{cell}");
        let want = found.then(|| Obj::Building(sim.cities.cities[ally[besieged]].building));
        assert_eq!(
            sim.ai.armies[1].list[slot].target, want,
            "{cell}: the target"
        );
    }
}
