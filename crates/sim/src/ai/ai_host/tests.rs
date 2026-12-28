use super::*;

#[test]
fn the_table_binds_every_shipped_call_and_nothing_else() {
    assert_eq!(
        HOST.len(),
        55,
        "the report's 55: 54 ScenarioFuncSet calls and rand_int"
    );
    assert_eq!(
        Signatures.signature("find_build_at_city", 4),
        Some((vec![Ty::Int, Ty::Str, Ty::Str, Ty::Int], Ty::Int))
    );
    assert_eq!(Signatures.signature("find_build_at_city", 3), None);
    assert_eq!(
        Signatures.signature("get_mapstyle", 0).map(|s| s.1),
        Some(Ty::Str)
    );
    assert!(Signatures.signature("print_game_msg", 1).is_none());
}

#[test]
fn timers_are_ticks_keyed_by_string_and_expiry_consumes() {
    let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
    let mut h = ScriptHost {
        sim: &mut sim,
        who: 0,
    };
    assert_eq!(h.set_timer("1", 0), BAD);
    assert_eq!(h.set_timer("", 5), BAD);
    assert_eq!(h.set_timer("1", 2), OK);
    assert_eq!(
        h.call("timer_expired", &[Value::Str("1".into())]).unwrap(),
        NO
    );
    assert_eq!(
        h.call("timer_expired", &[Value::Str("2".into())]).unwrap(),
        BAD
    );
    h.sim.frame = 2 * FRAMES_PER_TICK;
    assert_eq!(
        h.call("timer_expired", &[Value::Str("1".into())]).unwrap(),
        OK
    );
    // Consumed: asking again finds nothing.
    assert_eq!(
        h.call("timer_expired", &[Value::Str("1".into())]).unwrap(),
        BAD
    );
    assert_eq!(
        h.call("stop_timer", &[Value::Str("1".into())]).unwrap(),
        BAD
    );
    assert_eq!(h.set_timer("1", 3), OK);
    assert_eq!(h.call("stop_timer", &[Value::Str("1".into())]).unwrap(), OK);
}

#[test]
fn rand_int_is_the_sync_stream_with_an_exclusive_bound() {
    let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
    let mut oracle = sim.rng;
    let mut h = ScriptHost {
        sim: &mut sim,
        who: 0,
    };
    for _ in 0..50 {
        let v = h
            .call("rand_int", &[Value::Int(1), Value::Int(10)])
            .unwrap()
            .as_int();
        assert_eq!(v, oracle.get(1, 10));
        assert!((1..10).contains(&v));
    }
}

#[test]
fn a_bad_who_is_minus_one_everywhere_and_a_bad_name_too() {
    let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
    let mut h = ScriptHost {
        sim: &mut sim,
        who: 0,
    };
    for who in [0, 2, -1] {
        assert_eq!(h.call("age", &[Value::Int(who)]).unwrap(), BAD, "who {who}");
        assert_eq!(h.call("num_cities", &[Value::Int(who)]).unwrap(), BAD);
        assert_eq!(
            h.call("find_nation", &[Value::Int(who)]).unwrap(),
            Value::Str(String::new())
        );
    }
    assert_eq!(h.call("age", &[Value::Int(1)]).unwrap(), NO);
    assert_eq!(
        h.call("num_type", &[Value::Int(1), Value::Str("Nothing".into())])
            .unwrap(),
        BAD
    );
    assert_eq!(
        h.call("find_city_with_num", &[Value::Int(1), Value::Int(1)])
            .unwrap(),
        Value::Str(String::new())
    );
    assert_eq!(
        h.call("find_city_id", &[Value::Str(String::new())])
            .unwrap(),
        BAD
    );
}

/// **`was_city_raided` reads the city's `raid_stamp`** (item 4359;
/// `ScenarioFuncSet::was_city_raided@009fd3e0`, `CityData +0x18`, beside
/// `was_city_attacked@009fd510`'s `+0x14`): the 2017 sample's computer 4,
/// whose capital takes a light blow on 2887 (`raid_stamp` 2887, no attack
/// stamp), answers `economic`'s head on 2901 with a raid. It read never.
/// A window in seconds (ticks of 15 frames) bounds it; a stamp of 0 is no
/// raid.
#[test]
fn a_raid_is_the_city_s_raid_stamp_and_an_attack_its_attack_stamp() {
    let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
    sim.cities.cities.push(crate::cities::city::City {
        alive: true,
        owner: 0,
        race: Some(0),
        founder: 0,
        building: 0,
        members: Vec::new(),
        reg: None,
        pos: Pos::new(0, 0),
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
        pop: 0,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    });
    sim.frame = 2901;
    let ask = |sim: &mut Sim, f: &str, seconds: i32| {
        let mut h = ScriptHost { sim, who: 0 };
        h.call(
            f,
            &[
                Value::Int(1),
                Value::Str(String::new()),
                Value::Int(seconds),
            ],
        )
        .unwrap()
    };
    assert_eq!(
        ask(&mut sim, "was_city_raided", -1),
        NO,
        "no stamp, no raid"
    );
    sim.cities.cities[0].raid_stamp = 2887;
    assert_eq!(ask(&mut sim, "was_city_raided", -1), OK, "the raid stamp");
    assert_eq!(
        ask(&mut sim, "was_city_attacked", -1),
        NO,
        "not the attack's"
    );
    assert_eq!(ask(&mut sim, "was_city_raided", 1), OK, "0 ticks ago");
    sim.frame = 2887 + 3 * FRAMES_PER_TICK;
    assert_eq!(ask(&mut sim, "was_city_raided", 2), NO, "3 ticks > 2");
    sim.cities.cities[0].attack_stamp = 2887;
    assert_eq!(ask(&mut sim, "was_city_attacked", -1), OK);
}

/// **The scripts' `""` reads the leader's first live city alone** (item
/// 4548; `get_city_index@009e2ba0` matches a city's `id`, empty on every
/// random-map city, so `was_city_attacked@009fd510`'s walk over every city
/// runs only for a name no city holds). run1796's who=1 has its third
/// city captured on 4756, stamped 4756, and its first city unstamped; the
/// original's `defensive` head answers no attack on 4776 and blocks. A
/// zero stamp is no attack under a window too, on the found city's arm.
#[test]
fn the_empty_city_name_asks_the_first_live_city_alone() {
    let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
    let city = |capital: bool| crate::cities::city::City {
        alive: true,
        owner: 0,
        race: Some(0),
        founder: 0,
        building: 0,
        members: Vec::new(),
        reg: None,
        pos: Pos::new(0, 0),
        capital,
        founding_capital: capital,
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
        pop: 0,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    };
    sim.cities.cities.push(city(true));
    sim.cities.cities.push(city(false));
    sim.cities.cities.push(city(false));
    sim.frame = 4776;
    let ask = |sim: &mut Sim, f: &str, name: &str, seconds: i32| {
        let mut h = ScriptHost { sim, who: 0 };
        h.call(
            f,
            &[
                Value::Int(1),
                Value::Str(name.to_string()),
                Value::Int(seconds),
            ],
        )
        .unwrap()
    };
    sim.cities.cities[2].attack_stamp = 4756;
    sim.cities.cities[2].raid_stamp = 4756;
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "", -1),
        NO,
        "the third city's stamp is not the first's"
    );
    assert_eq!(ask(&mut sim, "was_city_raided", "", -1), NO);
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "City 2", -1),
        OK,
        "by its name"
    );
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "Nowhere", -1),
        OK,
        "a name no city holds walks them all"
    );
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "", 400),
        NO,
        "no stamp is no attack, inside any window"
    );
    sim.cities.cities[0].alive = false;
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "", -1),
        NO,
        "the first live city is the second, unstamped"
    );
    sim.cities.cities[1].alive = false;
    assert_eq!(
        ask(&mut sim, "was_city_attacked", "", -1),
        OK,
        "and then the third"
    );
}

/// **A script's city number is a slot, dead ones counted** (item 5658;
/// `ScenarioFuncSet::find_city_with_num@009eff00`: slot n - 1 under
/// `city_mark`, its live bit asked, else `""`). The rows are the original's
/// own answers on three packets (`pass-1239/runner-4/city_slots.py b6`), an
/// empty answer `None`. What a caller makes of `""` is the first live city:
/// `get_city_index@009e2ba0` run on run1857b's two answers gives slot 0 for
/// n = 2 and slot 3 for n = 4.
#[test]
fn a_script_s_city_number_is_its_slot() {
    let stage = |live: &[bool]| {
        let mut sim = Sim::new(crate::Tuning::RON, crate::World::new(2, 2), 1);
        for &alive in live {
            // Another leader's record between each two: a slot is no pool index.
            for owner in [1, 0] {
                sim.cities.cities.push(crate::cities::city::City {
                    alive,
                    owner,
                    race: Some(owner),
                    founder: owner,
                    building: 0,
                    members: Vec::new(),
                    reg: None,
                    pos: Pos::new(0, 0),
                    capital: false,
                    founding_capital: false,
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
                    pop: 0,
                    source: None,
                    trade_val: 0,
                    traded_with: [0; 8],
                });
            }
        }
        sim
    };
    let slots = |n: usize, live: &[usize]| (0..n).map(|k| live.contains(&k)).collect::<Vec<_>>();
    type Row = (
        &'static str,
        usize,
        &'static [usize],
        &'static [Option<usize>],
    );
    let rows: [Row; 5] = [
        (
            "run1857b",
            4,
            &[0, 3],
            &[Some(0), None, None, Some(3), None],
        ),
        (
            "run1973",
            5,
            &[0, 1, 4],
            &[Some(0), Some(1), None, None, Some(4), None],
        ),
        (
            "run2030",
            8,
            &[0, 1, 2, 4, 5, 7],
            &[
                Some(0),
                Some(1),
                Some(2),
                None,
                Some(4),
                Some(5),
                None,
                Some(7),
                None,
            ],
        ),
        (
            "run2030, slot 0 closed",
            8,
            &[1, 2, 4, 5, 7],
            &[None, Some(1)],
        ),
        ("a lost tail", 3, &[0], &[Some(0), None, None, None]),
    ];
    for (run, n, live, want) in rows {
        let mut sim = stage(&slots(n, live));
        let mut h = ScriptHost {
            sim: &mut sim,
            who: 0,
        };
        let mut ask = |num: i32| {
            h.call("find_city_with_num", &[Value::Int(1), Value::Int(num)])
                .unwrap()
        };
        let got: Vec<_> = (1..=want.len() as i32).map(&mut ask).collect();
        let want: Vec<_> = want
            .iter()
            .map(|slot| Value::Str(slot.map_or(String::new(), |k| city_name(2 * k + 1))))
            .collect();
        assert_eq!(got, want, "{run}: numbers 1 on");
        assert_eq!(ask(0), Value::Str(String::new()), "{run}: no slot -1");
    }

    // The answer handed on, asked of the raid stamps: one slot stamped.
    for (num, slot) in [(2, 0), (4, 3)] {
        for stamped in 0..4 {
            let mut sim = stage(&slots(4, &[0, 3]));
            sim.cities.cities[2 * stamped + 1].raid_stamp = 1;
            let mut h = ScriptHost {
                sim: &mut sim,
                who: 0,
            };
            let name = h
                .call("find_city_with_num", &[Value::Int(1), Value::Int(num)])
                .unwrap();
            assert_eq!(
                h.call("was_city_raided", &[Value::Int(1), name, Value::Int(-1)])
                    .unwrap(),
                if stamped == slot { OK } else { NO },
                "run1857b, number {num}: read at slot {slot}, slot {stamped} stamped"
            );
        }
    }
}

/// **A cursor past the leader's last object restarts the lap at `base + 1`**
/// (item 4546; `ScenarioFuncSet::find_build@009e2970`'s and
/// `find_unit@009e2850`'s opening: a counter at or past the player's count,
/// or under zero, is reset to 2000 (to 0), and the walk starts one past it,
/// so `base` itself is reached last). `find_counters` is one array for every
/// player: row 123's who=2 left `TRAIN_PRODUCER` at 2011, exactly who=1's
/// count (its mark 2011), and who=1's three `train_unit_with_cost` calls on 2976
/// went to 2007, 2000, 2007 in the original (run1785).
#[test]
fn a_cursor_past_the_leader_s_count_laps_from_one_past_the_base() {
    let laps = |base, mark, cursor| lap(base, mark, cursor).collect::<Vec<_>>();
    // In range: from `cursor + 1`, wrapping to `base`.
    assert_eq!(
        laps(2000, 2008, 2000),
        [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2000]
    );
    assert_eq!(
        laps(2000, 2008, 2007),
        [2000, 2001, 2002, 2003, 2004, 2005, 2006, 2007]
    );
    // At the count (row 123's case, 2011 of 2011) and past it: reset to
    // 2000, so 2001 first.
    assert_eq!(
        laps(2000, 2011, 2011),
        [
            2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009, 2010, 2000
        ]
    );
    assert_eq!(
        laps(2000, 2008, 2011),
        [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2000]
    );
    assert_eq!(
        laps(2000, 2008, 2008),
        [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2000]
    );
    // Under zero: the same reset.
    assert_eq!(laps(2000, 2003, -1), [2001, 2002, 2000]);
    // Units: a counter past the count restarts at 1, and 0 comes last.
    assert_eq!(laps(0, 4, 9), [1, 2, 3, 0]);
    assert_eq!(laps(0, 4, 2), [3, 0, 1, 2]);
    // One object, and none.
    assert_eq!(laps(2000, 2001, 2005), [2000]);
    assert!(laps(2000, 2000, 2005).is_empty());
}
