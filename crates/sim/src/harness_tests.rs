use super::*;
use crate::territory::attrition::{PlayerState, Resistance, StrengthMods, strength};
use crate::territory::{City, NationBonuses, PlayerBorders, Wonders, city_source};
use crate::world::UNITS_PER_CELL;

const T_PEACE: i32 = Tuning::RON.peace_attrition;

fn centre_of(c: Cell) -> Pos {
    Pos::new(
        c.x * UNITS_PER_CELL + UNITS_PER_CELL / 2,
        c.y * UNITS_PER_CELL + UNITS_PER_CELL / 2,
    )
}

/// A cell's centre, on a quarter-tile centre: every move destination is
/// snapped to one (`docs/ORDERS.md` §4.1), so a unit told to walk to
/// `centre_of(c)` arrives at `quarter_of(c)`; a unit that starts on one and
/// walks due east or west stays on the row.
fn quarter_of(c: Cell) -> Pos {
    let p = centre_of(c);
    Pos::new(p.x.div_euclid(48) * 48 + 24, p.y.div_euclid(48) * 48 + 24)
}

/// Two players on a strip of land. Player 1 holds a city at one end and enough
/// attrition tech to make its border bite; player 0 has the units.
fn skirmish(tech_steps: usize) -> Sim {
    skirmish_of(tech_steps, 2)
}

/// [`skirmish`] with `players` seats, the others with nothing.
fn skirmish_of(tech_steps: usize, players: usize) -> Sim {
    let t = Tuning::RON;
    let mut world = World::new(24, 1);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(23, 0));

    let mut sim = Sim::new(t, world, players);
    let borders = PlayerBorders::new(
        &t,
        0,
        1,
        1,
        &Wonders::default(),
        &NationBonuses::default(),
        0,
    );
    sim.territory.sources.push(city_source(
        &t,
        1,
        &borders,
        &City {
            pos: centre_of(Cell::new(20, 0)),
            level: 0,
            capital: false,
            temple: false,
            owner_agrees: true,
        },
    ));
    sim.territory.players[1] = PlayerState {
        strength: strength(&t, tech_steps, &StrengthMods::default()),
        ..PlayerState::default()
    };
    sim.declare_war(0, 1);
    sim.recompute_territory();
    sim
}

/// Parks a supply wagon on a cell, registered in its owner's supply list the
/// way `Unit::init` registers one.
///
/// A wagon in a war zone takes no attrition itself — the supply-unit
/// exemption at the computed-period step — so one standing there is inert
/// apart from what it supplies. Over a peaceful border it bleeds like anything
/// else; see `a_wagon_bleeds_over_a_peaceful_border_and_nothing_shelters_it`.
fn wagon_at(sim: &mut Sim, owner: Player, index: i16, c: Cell) -> usize {
    let mut w = Unit::new(owner, index, centre_of(c), 100);
    w.kind.supply_unit = true;
    sim.add_unit(w)
}

/// A Citizen's turning: 45° a frame, on foot, so it turns instantly from a
/// standstill and turning is not what any test here is measuring.
const CITIZEN_TURNING: movement::Turning = movement::Turning {
    type_turn_speed: movement::degrees_to_angle(45).0,
    packed: false,
    instant_from_stop: true,
    wide_limit: false,
};

/// Gives a unit a Citizen's speed and turning, facing a given way.
fn make_mobile(sim: &mut Sim, unit: usize, facing: movement::Angle) {
    let m = &mut sim.units[unit].movement;
    m.speed = 25;
    m.turning = CITIZEN_TURNING;
    m.set_facing(facing);
}

/// Runs `frames` frames and returns every attrition tick that happened.
fn run(sim: &mut Sim, frames: i64) -> Vec<Tick> {
    let mut log = Vec::new();
    for _ in 0..frames {
        log.extend(sim.tick());
    }
    log
}

fn frames_of(ticks: &[Tick], unit: usize) -> Vec<i64> {
    ticks
        .iter()
        .filter(|t| t.unit == unit)
        .map(|t| t.frame)
        .collect()
}

#[test]
fn a_unit_outside_the_border_never_bleeds() {
    let mut sim = skirmish(1);
    // Cell 8 is 48 tiles from the city, past its 44-tile limit.
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(8, 0)), 100));
    assert_eq!(sim.world.owner_at(sim.units[0].pos), Owner::None);
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[0].health, 100);
}

#[test]
fn a_unit_inside_a_hostile_border_bleeds_on_schedule() {
    let mut sim = skirmish(1);
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    assert_eq!(sim.world.owner_at(sim.units[0].pos), Owner::Player(1));

    // One attrition tech, a lone figure: 48 frames a tick, sixteen sixteenths
    // a tick — one whole hit point every 3.2 seconds, so a hundred-point unit
    // lasts over five minutes. Slow, and the right order of magnitude: a
    // campaign abroad without supply is a bleed, not a rout. Index 0, so the
    // phase is the raw frame and ticks land on multiples of 48 — including
    // frame 0, where the first refresh also happens.
    let ticks = run(&mut sim, 48 * 3);
    assert_eq!(frames_of(&ticks, 0), vec![0, 48, 96]);
    assert!(ticks.iter().all(|t| t.sixteenths == 16 && t.lost == 1));
    assert_eq!(sim.units[0].health, 100 - 3);
    assert_eq!(sim.units[0].damage_frac, 0);
    assert_eq!(48 / FRAMES_PER_SECOND, 3);
}

#[test]
fn the_unit_index_staggers_the_schedule() {
    // The whole reason `SubObjectData::o` is in the phase: two identical units
    // standing in the same place bleed on different frames.
    let mut sim = skirmish(1);
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    sim.units
        .push(Unit::new(0, 12, centre_of(Cell::new(15, 0)), 100));
    let ticks = run(&mut sim, 100);
    assert_eq!(frames_of(&ticks, 0), vec![0, 48, 96]);
    // Unit 1 is twelve frames ahead in phase, so it ticks twelve frames
    // earlier on the same 48-frame grid.
    assert_eq!(frames_of(&ticks, 1), vec![36, 84]);
    // Same rate, different frames — which is the point.
    assert_eq!(sim.units[0].attrition, sim.units[1].attrition);
}

#[test]
fn attrition_kills() {
    let mut sim = skirmish(4);
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 10));
    // Four tech steps is strength 8, so six frames a tick and one hit point
    // a tick: a ten-point lone figure dies on its tenth tick, the first of
    // them on frame 0.
    let ticks = run(&mut sim, 600);
    assert_eq!(ticks.iter().find(|t| t.killed).map(|t| t.frame), Some(54));
    assert!(!sim.units[0].alive());
    // And nothing happens after death.
    assert_eq!(frames_of(&ticks, 0).len(), 10);
}

#[test]
fn a_dead_tail_is_not_counted_in_the_squad() {
    // `UnitData::curr_uber_size@0060a760` follows `o_down` only while the
    // next figure's `flags & 1` holds, and `Unit::close` re-appends a dead
    // figure at its chain's tail rather than unlinking it: run1254b's
    // `1/45 → 1/47 → 1/46` after `1/46`'s death on 3225 is a squad of two,
    // and `1/47` takes eight sixteenths there (item 3612).
    let mut sim = skirmish(1);
    for k in 0..3 {
        let mut u = Unit::new(0, k, centre_of(Cell::new(15, 0)), 100);
        u.o_up = (k > 0).then(|| k as usize - 1);
        u.o_down = (k < 2).then(|| k as usize + 1);
        sim.units.push(u);
    }
    assert_eq!(sim.curr_uber_size(1), 3);
    sim.units[2].health = 0;
    assert_eq!(sim.curr_uber_size(0), 2);
    assert_eq!(sim.curr_uber_size(1), 2);
}

#[test]
fn a_bigger_squad_bleeds_slower_per_figure() {
    let mut sim = skirmish(1);
    // A squad of four **linked** figures, captain first: the damage counts
    // the `o_up`/`o_down` chain the way `curr_uber_size` does (item 552),
    // not a stored size.
    for k in 0..4 {
        let mut u = Unit::new(0, k, centre_of(Cell::new(15, 0)), 100);
        u.o_up = (k > 0).then(|| k as usize - 1);
        u.o_down = (k < 3).then(|| k as usize + 1);
        sim.units.push(u);
    }
    assert_eq!(sim.curr_uber_size(2), 4);
    let ticks: Vec<_> = run(&mut sim, 48 * 4)
        .into_iter()
        .filter(|t| t.unit == 0)
        .collect();
    // Four ticks at four sixteenths rather than four at sixteen: one whole
    // point over the run, landing on the fourth tick, nothing carried over.
    assert_eq!(ticks.iter().map(|t| t.sixteenths).sum::<i32>(), 16);
    assert_eq!(
        ticks.iter().map(|t| t.lost).collect::<Vec<_>>(),
        [0, 0, 0, 1]
    );
    assert_eq!(sim.units[0].health, 99);
    assert_eq!(sim.units[0].damage_frac, 0);
}

#[test]
fn leaving_the_border_stops_the_bleeding_only_at_the_next_refresh() {
    // The behaviour a countdown implementation would get wrong. The period is
    // refreshed every 32 frames, so a stale one can still fire after the unit
    // is safely outside.
    let mut sim = skirmish(1);
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    run(&mut sim, 40);
    assert_eq!(sim.units[0].attrition, 48);

    // Step outside on frame 40. The refresh at 64 clears the period, but the
    // tick at 48 lands first — while the unit is already out.
    sim.units[0].pos = centre_of(Cell::new(8, 0));
    assert_eq!(sim.world.owner_at(sim.units[0].pos), Owner::None);
    let after = run(&mut sim, 600);
    assert_eq!(frames_of(&after, 0), vec![48]);
    assert_eq!(sim.units[0].attrition, 0);
}

#[test]
fn a_ground_owner_an_age_ahead_halves_the_period() {
    // `UnitData::get_attrition@00608fd0`'s aged-up arm: the ground owner's
    // `ages` less the unit owner's, each the leader's `+0x6eb8 +0xdc` word
    // (`PlayerTech::ages`); at or past zero, strength becomes `((25 × ahead
    // + 100) × strength + 99) / 100`, rounded up. One step of strength 1
    // and one age ahead is 2: the 2017 sample's Bushi `3/37` on computer
    // 0's ground on 6108, leader 0's `ages` 2 against the person's 1, 24
    // where 48 (item 4543).
    let period = |owner_ages: i32, victim_ages: i32| {
        let mut sim = skirmish(1);
        sim.tech[1].ages = owner_ages;
        sim.tech[0].ages = victim_ages;
        sim.units
            .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
        run(&mut sim, 1);
        sim.units[0].attrition
    };
    assert_eq!(period(1, 1), 48, "the same age: the strength as it is");
    assert_eq!(period(2, 1), 24, "one age ahead: strength 1 rounds up to 2");
    assert_eq!(period(3, 1), 24, "two ahead: (150 + 99) / 100, still 2");
    assert_eq!(period(1, 2), 48, "behind: no bump");
}

#[test]
fn entering_the_border_costs_nothing_until_the_next_refresh() {
    // The same fact from the other side, and the one that makes a raid work:
    // dash in, dash out, and the border may never notice.
    let mut sim = skirmish(1);
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(8, 0)), 100));
    run(&mut sim, 33);
    // Enter on frame 33 and leave on frame 63, before the refresh at 64.
    sim.units[0].pos = centre_of(Cell::new(15, 0));
    assert!(run(&mut sim, 30).is_empty());
    sim.units[0].pos = centre_of(Cell::new(8, 0));
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[0].health, 100);
}

#[test]
fn a_supply_radius_shelters_a_unit_from_a_war_zone() {
    let mut sim = skirmish(4);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    wagon_at(&mut sim, 0, 1, Cell::new(15, 0));
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[0].health, 100);
    // The period is still set — the unit is in hostile territory and the
    // interface says so. It is the damage that supply prevents.
    assert!(sim.units[0].attrition > 0);
    assert!(sim.units[0].sheltered());
}

#[test]
fn a_wagon_stops_supplying_at_the_edge_of_its_radius() {
    // Fourteen tiles is three and a half cells, so a wagon three cells away
    // reaches and one four cells away does not. Cell centres are half a tile
    // off the grid in each axis, which cancels between two of them.
    let mut sim = skirmish(4);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    let near = wagon_at(&mut sim, 0, 1, Cell::new(12, 0));
    assert!(sim.supplied_at(0, sim.units[0].pos));
    // Move it one cell further and the same wagon is out of reach: 16 tiles.
    sim.units[near].pos = centre_of(Cell::new(11, 0));
    assert!(!sim.supplied_at(0, sim.units[0].pos));
    assert!(!run(&mut sim, 600).is_empty());
}

#[test]
fn an_allys_wagon_supplies_nobody() {
    // Player 0 and player 1 are at war in `skirmish`; make a third player who
    // is nobody's enemy and give them the wagon. The list is per player and
    // never consulted across players, so it does not matter that they are
    // friendly — which is the point.
    let mut sim = skirmish(4);
    let third = sim.add_player();
    assert_eq!(third, 2);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    wagon_at(&mut sim, 2, 1, Cell::new(15, 0));
    assert!(!sim.supplied_at(0, sim.units[0].pos));
    assert!(!run(&mut sim, 600).is_empty());
    assert!(sim.units[0].health < 100);
}

#[test]
fn a_wagon_in_a_transport_supplies_nobody() {
    let mut sim = skirmish(4);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    let w = wagon_at(&mut sim, 0, 1, Cell::new(15, 0));
    sim.units[w].on_map = false;
    assert!(!sim.supplied_at(0, sim.units[0].pos));
    assert!(!run(&mut sim, 600).is_empty());
}

#[test]
fn supply_does_not_shelter_militia() {
    let mut sim = skirmish(4);
    let mut u = Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100);
    u.kind.militia = true;
    sim.add_unit(u);
    wagon_at(&mut sim, 0, 1, Cell::new(15, 0));
    assert!(!run(&mut sim, 600).is_empty());
    assert!(sim.units[0].health < 100);
}

#[test]
fn a_wagon_is_safe_in_a_war_zone() {
    // The supply-unit exemption: at war a wagon gets no period at all, not
    // even one that supply would then have to veto.
    let mut sim = skirmish(4);
    let w = wagon_at(&mut sim, 0, 0, Cell::new(15, 0));
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[w].attrition, 0);
    assert_eq!(sim.units[w].health, 100);
}

#[test]
fn a_wagon_bleeds_over_a_peaceful_border_and_nothing_shelters_it() {
    // The same exemption is lifted by the peace flag, so over a peaceful
    // border a wagon takes the peace period like anything else — and since
    // that flag also defeats supply before the "not itself a supply unit"
    // refusal is reached, a second wagon standing on it changes nothing. The
    // self-shelter refusal is real but unobservable from attrition: the only
    // bleeds a wagon ever has are the ones that bypass supply anyway.
    let mut sim = skirmish(4);
    sim.leaders.at_war = vec![vec![false; 2]; 2];
    let w = wagon_at(&mut sim, 0, 0, Cell::new(15, 0));
    wagon_at(&mut sim, 0, 1, Cell::new(15, 0));
    assert!(sim.supplied_at(0, sim.units[w].pos));
    let ticks = run(&mut sim, 96);
    // Strength 8 computes to 6 frames, shorter than the 8-frame peace period,
    // and the shorter wins — the wagon gets both, like anything else.
    assert_eq!(sim.units[w].attrition, 6);
    assert!(sim.units[w].ignores_supply);
    assert!(!sim.units[w].sheltered());
    assert!(!ticks.is_empty());
    assert!(sim.units[w].health < 100);
}

#[test]
fn supply_does_not_shelter_a_peacetime_border_violation() {
    let mut sim = skirmish(1);
    sim.leaders.at_war = vec![vec![false; 2]; 2];
    // Health well above what the run can remove, so the cadence is what this
    // measures rather than how fast the unit dies.
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000));
    wagon_at(&mut sim, 0, 1, Cell::new(15, 0));
    let ticks = run(&mut sim, 96);
    // The 8-frame peace period, and supply is no help against it. Six times
    // the rate of the war zone next door, through a supply wagon that would
    // have stopped the war zone entirely.
    assert_eq!(sim.units[0].attrition, T_PEACE);
    assert!(sim.units[0].ignores_supply);
    assert!(!sim.units[0].sheltered());
    assert_eq!(frames_of(&ticks, 0).len(), 96 / T_PEACE as usize);
}

/// Eligibility check 6 (`Unit::process_attrition@005e11a0`, the `diplos`
/// pair at `+0x74`): an ally's ground takes nothing, and only an alliance
/// both ways counts (item 4429: the sample's computer 2's Citizen on its
/// ally 0's ground bled the peace period on 2111 in ours alone).
#[test]
fn an_allys_ground_takes_no_attrition_and_one_way_is_no_alliance() {
    let mut sim = skirmish(1);
    sim.leaders.at_war = vec![vec![false; 2]; 2];
    sim.leaders.allied = vec![vec![true; 2]; 2];
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000));
    assert!(run(&mut sim, 96).is_empty(), "an ally's ground bled");
    assert_eq!(sim.units[0].attrition, 0);
    assert!(!sim.units[0].ignores_supply);
    assert_eq!(sim.units[0].health, 1000);

    // Player 1 calls player 0 an ally and player 0 does not: the peace
    // period, as on any peaceful border.
    sim.leaders.allied[0][1] = false;
    let ticks = run(&mut sim, 96);
    assert_eq!(sim.units[0].attrition, T_PEACE);
    assert!(sim.units[0].ignores_supply);
    assert!(!ticks.is_empty());
}

/// **A bleed is first contact** (`Unit::process_attrition@005e11a0:251`,
/// `:283`, `:315`; item 5138, `docs/VISION.md` §6.2): past every exemption,
/// each arm that gives a period calls `Leader::meet(owner, ground)`, both
/// ways, unless the owner's met bit is set. Run2265's seat 7 Citizen, at war
/// on seat 6's ground, met them on 5956 in theirs and never in ours before.
#[test]
fn a_bleed_on_another_player_s_ground_is_first_contact() {
    let met = |sim: &Sim| {
        (
            sim.leaders.treaties[0][1] & 1,
            sim.leaders.treaties[1][0] & 1,
        )
    };

    // At war, inside the border: the generic arm, on the first refresh.
    let mut sim = skirmish(1);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    assert_eq!(met(&sim), (0, 0));
    run(&mut sim, 1);
    assert_eq!(met(&sim), (1, 1), "a war bleed did not meet");

    // Outside the border, nothing bleeds and nothing meets.
    let mut sim = skirmish(1);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(8, 0)), 100));
    run(&mut sim, 600);
    assert_eq!(met(&sim), (0, 0), "unowned ground met");

    // At peace, not allied: the peace arm meets.
    let mut sim = skirmish(1);
    sim.leaders.at_war = vec![vec![false; 2]; 2];
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000));
    run(&mut sim, 1);
    assert_eq!(sim.units[0].attrition, T_PEACE);
    assert_eq!(met(&sim), (1, 1), "a peace bleed did not meet");

    // An ally's ground is exempt before any arm: no meeting.
    let mut sim = skirmish(1);
    sim.leaders.at_war = vec![vec![false; 2]; 2];
    sim.leaders.allied = vec![vec![true; 2]; 2];
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000));
    run(&mut sim, 96);
    assert_eq!(met(&sim), (0, 0), "an exempt unit met");
}

/// **The period's two `unit_masks` bits** (`Unit::process_attrition@005e11a0`,
/// item 4514, `docs/CHECKSUM.md` §18.3): the refresh clears `0x400080`, the war
/// arm's period sets `0x80`, and the peace and assassin arms set both, the
/// `0x400000` that `Unit::process_supply@005e0560` reads first. The units
/// line carries them (run1739's who=1 `1/6` on 3771 read `0xc40088`).
#[test]
fn the_units_line_carries_the_attrition_period_s_two_bits() {
    let masks = |sim: &Sim| {
        let b = sim.unit_record_bytes(0);
        u32::from_le_bytes([b[32], b[33], b[34], b[35]]) & 0x0040_0080
    };
    let mut sim = skirmish(1);
    sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000));
    run(&mut sim, 40);
    assert!(sim.units[0].attrition > T_PEACE && !sim.units[0].ignores_supply);
    assert_eq!(masks(&sim), 0x80, "the war arm's period");

    sim.leaders.at_war = vec![vec![false; 2]; 2];
    run(&mut sim, 32);
    assert_eq!(sim.units[0].attrition, T_PEACE);
    assert_eq!(masks(&sim), 0x0040_0080, "the peace arm");

    // Outside the border the next refresh clears both.
    sim.units[0].pos = centre_of(Cell::new(8, 0));
    run(&mut sim, 32);
    assert_eq!(sim.units[0].attrition, 0);
    assert_eq!(masks(&sim), 0, "no period");
}

/// **Under the assassin's rule every rival's ground but the target's bleeds
/// by the assassin's period** (`Unit::process_attrition@005e11a0:265`-`:291`,
/// item 5607, `docs/RECGAME.md` §244.1). The original run on run2906's packet
/// (`tools/recomp/assassin_readers.py`): at war under style 2, `0x400080` and
/// 8 on the ground of each leader but the unit owner's target, and 4 for an
/// aircraft; on the target's, and on any ground under style 1, the war arm's.
#[test]
fn the_assassin_s_period_bleeds_off_every_ground_but_the_target_s() {
    use crate::territory::attrition::Domain;
    const T_ASSASSIN: i32 = Tuning::RON.assassin_attrition;
    let bled = |style: i32, list: [usize; 8], domain: Domain| {
        // A third seat, so that a target can be another than the ground's.
        let mut sim = skirmish_of(1, 3);
        sim.ai.lobby.team_style = style;
        sim.ai.lobby.start_list = list;
        let mut u = Unit::new(0, 0, centre_of(Cell::new(15, 0)), 1000);
        u.kind.domain = domain;
        sim.add_unit(u);
        run(&mut sim, 40);
        let b = sim.unit_record_bytes(0);
        let mark = u32::from_le_bytes([b[32], b[33], b[34], b[35]]) & 0x0040_0080;
        (sim.leader_target(0), sim.units[0].attrition, mark)
    };
    let hunts_1 = [0, 1, 2, 3, 4, 5, 6, 7];
    let hunts_2 = [0, 2, 1, 3, 4, 5, 6, 7];
    let war = bled(1, hunts_2, Domain::Land);
    assert!(war.1 > T_ASSASSIN && war.2 == 0x80, "{war:?}");
    assert_eq!(bled(2, hunts_1, Domain::Land), (1, war.1, 0x80));
    assert_eq!(bled(2, hunts_2, Domain::Land), (2, T_ASSASSIN, 0x0040_0080));
    assert_eq!(bled(2, hunts_1, Domain::Air), (1, 0, 0));
    assert_eq!(
        bled(2, hunts_2, Domain::Air),
        (2, T_ASSASSIN / 2, 0x0040_0080)
    );
    assert_eq!(bled(2, hunts_2, Domain::Sea), (2, 0, 0));
}

#[test]
fn a_garrisoned_unit_is_not_processed_at_all() {
    let mut sim = skirmish(4);
    let mut u = Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100);
    u.on_map = false;
    sim.units.push(u);
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[0].attrition, 0);
}

#[test]
fn a_players_own_territory_is_safe() {
    let mut sim = skirmish(1);
    // Give the unit to the player who owns the border.
    sim.units
        .push(Unit::new(1, 0, centre_of(Cell::new(15, 0)), 100));
    assert!(run(&mut sim, 600).is_empty());
}

#[test]
fn the_statue_of_liberty_walks_through_anything() {
    let mut sim = skirmish(4);
    sim.territory.players[0].resistance = Resistance::Immune;
    sim.units
        .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[0].health, 100);
}

#[test]
fn the_whole_run_is_deterministic() {
    // The property the entire project rests on. Two independent runs of the
    // same setup must agree frame for frame, not merely in the end state.
    let once = || {
        let mut sim = skirmish(3);
        sim.units
            .push(Unit::new(0, 0, centre_of(Cell::new(15, 0)), 100));
        sim.units
            .push(Unit::new(0, 7, centre_of(Cell::new(21, 0)), 100));
        let log = run(&mut sim, 500);
        (log, sim.units.clone())
    };
    let (log_a, units_a) = once();
    let (log_b, units_b) = once();
    assert_eq!(log_a, log_b);
    assert_eq!(units_a, units_b);
    assert!(!log_a.is_empty());
}

// ---------------------------------------------------------------------------
// Four mechanics at once
//
// Everything above exercises one mechanic. These run territory, movement,
// attrition and supply together over a few hundred frames, which is the only
// place an ordering mistake between them can show up.
// ---------------------------------------------------------------------------

/// The first cell `skirmish`'s city actually owns.
///
/// Worth stating rather than assuming: a plain city reaches 44 tiles, which is
/// eleven cells, so a city at cell 20 owns cell 9 and stops. A unit starting at
/// cell 8 is one cell outside the border, not seven.
const FIRST_HOSTILE_CELL: i32 = 9;

#[test]
fn the_border_starts_where_the_limit_puts_it() {
    let sim = skirmish(1);
    assert_eq!(
        sim.world.owner(Cell::new(FIRST_HOSTILE_CELL, 0)),
        Owner::Player(1)
    );
    assert_eq!(
        sim.world.owner(Cell::new(FIRST_HOSTILE_CELL - 1, 0)),
        Owner::None
    );
}

#[test]
fn a_unit_ordered_over_the_border_walks_in_and_starts_bleeding() {
    let mut sim = skirmish(1);
    let home = quarter_of(Cell::new(8, 0));
    let target = quarter_of(Cell::new(15, 0));
    let u = sim.add_unit(Unit::new(0, 0, home, 200));
    make_mobile(&mut sim, u, movement::Angle::EAST);
    sim.order_move(u, target);

    // The border is 384 units east, and the unit covers 25 a frame — its
    // quoted speed, not the body's 34 — so it crosses on its sixteenth step.
    // But the period is only refreshed every 32 frames and the first bleed
    // then waits for the 48-frame grid, so nothing happens for the first 40
    // frames even though it is already inside.
    let early = run(&mut sim, 40);
    assert!(early.is_empty(), "bled sooner than the cadence allows");
    assert_eq!(
        sim.world.owner_at(sim.units[u].pos),
        Owner::Player(1),
        "should be over the border by now"
    );
    assert_eq!(sim.units[u].health, 200);

    // Then it bleeds, and it still gets where it was going.
    let ticks = run(&mut sim, 400);
    assert_eq!(sim.units[u].pos, target, "never arrived");
    assert_eq!(
        sim.units[u].movement.dest, None,
        "order not cleared on arrival"
    );
    assert_eq!(sim.units[u].pos.y, home.y, "wandered off the strip");
    assert!(!ticks.is_empty(), "stood in hostile territory unharmed");
    assert!(sim.units[u].health < 200);
}

#[test]
fn a_wagon_covering_the_march_makes_it_free() {
    // The same march with supply in place. The wagon sits at cell 12: fourteen
    // tiles is three and a half cells, so from there it covers cell 9 — where
    // the border starts — through to the destination at cell 15. This is the
    // one test that needs territory, movement, attrition and supply to agree at
    // the same time.
    let mut sim = skirmish(1);
    let target = quarter_of(Cell::new(15, 0));
    let u = sim.add_unit(Unit::new(0, 0, quarter_of(Cell::new(8, 0)), 200));
    make_mobile(&mut sim, u, movement::Angle::EAST);
    sim.order_move(u, target);
    wagon_at(&mut sim, 0, 1, Cell::new(12, 0));

    // Stopping on frame 480 is deliberate: the refresh clears the shelter flag
    // every 32 frames, and 480 is both a refresh and a bleed, so the flag is
    // set by the veto that just happened rather than by an older one.
    let ticks = run(&mut sim, 481);
    assert_eq!(sim.units[u].pos, target, "never arrived");
    assert!(ticks.is_empty(), "bled while inside a supply radius");
    assert_eq!(sim.units[u].health, 200);
    // The period is still computed and still shown. Supply vetoes the damage;
    // it does not slow the rate.
    assert!(sim.units[u].attrition > 0);
    assert!(sim.units[u].sheltered());
}

#[test]
fn walking_out_does_not_stop_the_bleeding_until_the_next_refresh() {
    // `docs/ATTRITION.md` claims a unit can take one more tick up to two
    // seconds after leaving hostile ground, because the period is stale until
    // the next refresh. With movement wired in that is finally testable end to
    // end rather than by teleporting a unit between frames.
    //
    // From the middle of cell 10, walking west at 25 a frame: the border is
    // 1152 units away, so it leaves hostile ground on its 47th step, the
    // refresh that would clear the period is not until 64, and the 48-frame
    // bleed grid fires at 48 — in the gap. (At the body's 34 a frame, which an
    // earlier draft used for the unit, it was out by 34.) It reaches the
    // middle of cell 8, 1536 units, on its 62nd.
    let mut sim = skirmish(1);
    let safe = quarter_of(Cell::new(8, 0));
    let u = sim.add_unit(Unit::new(0, 0, quarter_of(Cell::new(10, 0)), 200));
    make_mobile(&mut sim, u, movement::Angle::WEST);
    sim.order_move(u, safe);

    let ticks = run(&mut sim, 63);
    assert_eq!(sim.units[u].pos, safe, "never got clear");
    assert_eq!(
        sim.world.owner_at(sim.units[u].pos),
        Owner::None,
        "not actually out of hostile territory"
    );
    let stale: Vec<_> = ticks.iter().filter(|t| t.frame == 48).collect();
    assert_eq!(
        stale.len(),
        1,
        "expected the stale tick at frame 48, got {ticks:?}"
    );
    assert!(sim.units[u].attrition > 0, "period cleared too early");

    // And the refresh at 64 does finally stop it.
    let after = run(&mut sim, 200);
    assert!(after.is_empty(), "still bleeding on safe ground: {after:?}");
    assert_eq!(sim.units[u].attrition, 0);
}

#[test]
fn a_citizen_reverses_on_the_spot_and_its_body_keeps_up() {
    // The two-position model end to end. A foot unit standing still turns
    // instantly, so a unit facing east and sent west covers a full 25 on the
    // first frame; its body, a step behind, closes at 34 and is back on the
    // unit by the end of the same frame, every frame, so the unit never stops
    // being "moving" until it arrives — and then its average speed decays
    // until it is stopped again and can turn instantly once more.
    let mut sim = skirmish(1);
    let start = quarter_of(Cell::new(4, 0));
    let u = sim.add_unit(Unit::new(0, 0, start, 200));
    make_mobile(&mut sim, u, movement::Angle::EAST);
    sim.order_move(u, quarter_of(Cell::new(3, 0)));

    sim.tick();
    let m = sim.units[u].movement;
    assert_eq!(m.facing, movement::Angle::WEST);
    assert_eq!(sim.units[u].pos, Pos::new(start.x - 25, start.y));
    assert_eq!(m.body.pos, sim.units[u].pos, "body fell behind");
    assert_eq!(m.body.last_speed, 25);

    // Thirty more frames is well past the 768-unit walk (31 steps in all); the
    // body is on the unit, last_speed has gone to zero and the average is
    // draining.
    run(&mut sim, 30);
    assert_eq!(sim.units[u].pos, quarter_of(Cell::new(3, 0)));
    assert_eq!(sim.units[u].movement.dest, None);
    run(&mut sim, 5);
    let m = sim.units[u].movement;
    assert_eq!(m.body.pos, sim.units[u].pos);
    assert_eq!(m.body.last_speed, 0);
    assert!(m.body.avg_speed < 25 && m.body.avg_speed > 0);
}

/// **A standing body swallows its whole owed turn in one frame**, however
/// slowly its type turns — `Guy::move@005d9240:53` writes `last_speed = 0` at
/// the head of its at-des branch, ahead of the `turn_towards` at the foot of
/// the same branch, and `GuyData::turn_speed@005de340:29` answers a zero
/// `last_speed` on a foot or mounted type (`guy_flags & 0x10`) with
/// `0x80000000`, which exceeds any turn that can be owed.
///
/// The arrival frame itself still reads the step it just took, so the snap
/// lands on the frame **after** the arrival — which is exactly the run10 rows
/// item 37 was: the AI scout at 96, 362 and 721, where the original's body had
/// already reached the order's angle and this crate's was still five degrees
/// short (`docs/MOVEMENT.md`, "The body step").
///
/// A five-degree turner is the whole of the test: at a Citizen's forty-five it
/// would land in one frame either way.
#[test]
fn a_standing_body_takes_its_whole_turn_in_one_frame() {
    const SLOW: movement::Turning = movement::Turning {
        type_turn_speed: movement::degrees_to_angle(5).0,
        packed: false,
        instant_from_stop: true,
        wide_limit: false,
    };
    let mut sim = skirmish(1);
    let start = quarter_of(Cell::new(4, 0));
    let u = sim.add_unit(Unit::new(0, 0, start, 200));
    make_mobile(&mut sim, u, movement::Angle::EAST);
    sim.units[u].movement.turning = SLOW;

    // The order's own facing, a quarter turn off the bearing the walk ends
    // on — `add_move_facing_order`'s second argument, which `arrive` hands to
    // `set_angle` and nothing snaps.
    let owed = movement::Angle::SOUTH;
    sim.add_move_facing_order(
        u,
        quarter_of(Cell::new(3, 0)),
        orders::MoveKind::MoveTo,
        orders::QueuePos::New,
        false,
        owed,
        None,
        false,
    );
    let mut arrived = None;
    for f in 0..64 {
        sim.tick();
        if sim.units[u].orders.is_empty() {
            arrived = Some(f);
            break;
        }
    }
    let arrived = arrived.expect("the walk finishes inside 64 frames");
    let m = sim.units[u].movement;
    assert_eq!(sim.units[u].pos, quarter_of(Cell::new(3, 0)));
    assert_eq!(m.heading, owed, "`arrive` set the order's angle");
    assert_eq!(
        m.facing,
        movement::Angle::WEST,
        "the arrival frame still reads the step it took, so it turns by the rate"
    );
    assert_ne!(m.body.last_speed, 0, "and that step is what it reads");

    // One frame later — and it is one, not the eighteen a five-degree turner
    // would need for a quarter turn.
    sim.tick();
    assert_eq!(sim.units[u].movement.facing, owed);
    assert_eq!(sim.units[u].movement.body.last_speed, 0);
    assert!(arrived > 0);
}

#[test]
fn the_border_that_kills_also_pays() {
    // Territory is the only thing in the game that both damages whoever stands
    // in it and earns its owner money, and the two halves read the same
    // ownership map. `skirmish` gives player 1 a city on a 24-cell strip; the
    // cells its border claims are the cells the territory tax divides by.
    let mut sim = skirmish(4);
    sim.update_territory_holdings();

    let owned = sim.economy.holdings[1].territory;
    assert!(owned > 0 && owned < 24, "border claims {owned} of 24");
    assert_eq!(sim.economy.holdings[1].land_size, 24);
    assert_eq!(sim.economy.holdings[0].territory, 0, "player 0 has no city");

    // Full taxation, and nothing else at all: no cities in the economy sense,
    // no citizens, no markets. Every coin below comes from holding ground.
    // The level is the player's `TAX_n` ladder since item 232, so it is
    // granted rather than poked into `Holdings` — where the assembly would
    // now overwrite it.
    let mut tree = tech::TechTree::new();
    let tax = [
        Some(tree.add(tech::TypeDef::epoch("TAX_1", tech::Line::Commerce, 0))),
        Some(tree.add(tech::TypeDef::epoch("TAX_2", tech::Line::Commerce, 0))),
        None,
        None,
    ];
    tree.roles.taxation_preq = tax;
    sim.set_tech_tree(tree);
    sim.tech[1].tech[tax[1].unwrap()] = true;
    sim.assemble_holdings(1);
    assert_eq!(sim.economy.holdings[1].taxation, 2);
    let wealth = economy::Resource::Wealth.index();
    let period = Tuning::RON.gather_rate as i64;
    let before = sim.economy.ledgers[1].bucket[wealth];
    run(&mut sim, period);
    let earned = sim.economy.ledgers[1].bucket[wealth] - before;

    // A share f of the map at 100% taxation is f * 100 wealth per period.
    assert_eq!(earned, owned * 100 / 24);
    assert_eq!(
        sim.economy.ledgers[0].bucket[wealth],
        Tuning::RON.starting_goods[wealth],
        "player 0 holds no ground and earns nothing"
    );
}

#[test]
fn a_city_pays_from_the_first_frame_of_the_game() {
    // Income runs before objects, and the reassembly is unconditional on frame
    // zero, so a player who owns something is earning on the very first tick
    // rather than waiting out the 512-frame cadence. The holdings are
    // assembled from the live state (`crates/sim/src/economy/holdings.rs`), so the
    // "something" is a real city: a finished Small City is worth
    // `CITY_GATHER` of food and timber on its own.
    let mut world = World::new(16, 16);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    sim.cities.nation[0].human = true;
    let village = sim.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Village,
        x_size: 7,
        y_size: 7,
        flags: crate::cities::build::flags::parse("ean"),
        job_time: 150,
        hits: 400,
        price: crate::economy::cost::Price {
            kind: crate::economy::cost::Kind::Building,
            ..crate::economy::cost::Price::free()
        },
        ..crate::cities::build::BuildType::default()
    });
    let b = sim.init_build(0, village, Pos::new(32 * 192, 32 * 192), false);
    sim.activate(b, false, false);
    assert!(
        sim.buildings[b].city.is_some(),
        "a finished city has a record"
    );

    sim.tick();
    let shown =
        |r: economy::Resource| sim.economy.ledgers[0].income[r.index()] / economy::RATE_SCALE;
    let city_gather = Tuning::RON.city_gather;
    assert_eq!(shown(economy::Resource::Food), city_gather[0]);
    assert_eq!(shown(economy::Resource::Timber), city_gather[1]);
    assert_eq!(shown(economy::Resource::Wealth), 0, "no market");
    assert_eq!(shown(economy::Resource::Knowledge), 0, "no university");

    // And the starting goods are there and untouched by the first frame.
    let food = economy::Resource::Food.index();
    assert_eq!(
        sim.economy.ledgers[0].bucket[food],
        Tuning::RON.starting_goods[food]
    );
}

/// **The lobby's `startingresources` row prices the opening stockpile**
/// (`Game::init_starting_resources@0058a500`, `docs/ORDERS.md` §9.4; item
/// 1496, run651's block 1). Row 1 pays `STARTING_GOODS` as it stands;
/// Deathmatch (row 7, `lo` 100) pays a hundred times `STARTING_GOODS[0]` in
/// every good but knowledge, which keeps its own constant — the original's
/// 20000/20000/20000/10000/20000/20000 — and the Low row (`lo` 0) halves it.
#[test]
fn the_lobbys_resource_row_prices_the_opening_stockpile() {
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    let paid = |sim: &mut Sim| {
        sim.lay_starting_goods(0);
        sim.economy.ledgers[0].bucket
    };
    assert_eq!(
        paid(&mut sim),
        Tuning::RON.starting_goods,
        "row 1: as written"
    );

    sim.ai.lobby.starting_resources = 7;
    sim.ai.lobby.starting_resources_row = (100, 100);
    assert_eq!(
        paid(&mut sim),
        [20000, 20000, 20000, 10000, 20000, 20000],
        "Deathmatch"
    );

    sim.ai.lobby.starting_resources = 0;
    sim.ai.lobby.starting_resources_row = (0, 0);
    assert_eq!(paid(&mut sim), [100, 100, 50, 50, 50, 50], "Low halves");

    sim.ai.lobby.starting_resources = 5;
    sim.ai.lobby.starting_resources_row = (10, 10);
    assert_eq!(
        paid(&mut sim),
        [2000, 2000, 1000, 1000, 1000, 1000],
        "x10 multiplies each good's own constant"
    );
}

/// **A row with a spread pays what its draws chose, the same to every
/// leader** (`Game::init_starting_resources@0058a500`, `docs/START.md` §8;
/// item 5385). The survey's s009 — row 9 (`1`/`2`), seed 12345, seven
/// seats — reads 235, 242, 117, 132 and 195 in each of the original's
/// seven leader records at state 0: the stream's first five draws over
/// each good's span. "Random" (12) rolls its row first and the lobby keeps
/// the rolled one; the tribes' roll takes the stream where this left it.
#[test]
fn a_spread_row_pays_its_draws_to_every_leader() {
    let rows = [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (5, 5),
        (10, 10),
        (20, 20),
        (100, 100),
        (100, 100),
        (1, 2),
        (3, 5),
        (5, 20),
        (1, 20),
    ];
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    let paid = |sim: &mut Sim, who: Player| {
        sim.lay_starting_goods(who);
        sim.economy.ledgers[who as usize].bucket
    };

    sim.ai.lobby.starting_resources = 9;
    let mut rng = crate::combat::Rng::new(12345);
    let w = sim.setup().init_starting_resources(&mut rng, &rows);
    assert_eq!(w.draws, 6);
    assert_eq!(sim.ai.lobby.starting_resources_row, (1, 2));
    for who in 0..2 {
        assert_eq!(paid(&mut sim, who), [235, 242, 117, 132, 195, 170], "{who}");
    }
    // Six draws in, the stream is where the tribes' roll takes it up.
    assert_eq!(rng.roll(), 39849);

    // "Random": 7235 % 12 = 11, row (5, 20), then six draws over its spans.
    sim.ai.lobby.starting_resources = 12;
    let mut rng = crate::combat::Rng::new(12345);
    let w = sim.setup().init_starting_resources(&mut rng, &rows);
    assert_eq!((w.draws, sim.ai.lobby.starting_resources), (7, 11));
    assert_eq!(sim.ai.lobby.starting_resources_row, (5, 20));
    assert_eq!(
        paid(&mut sim, 1),
        [
            1000 + 31442 % 3000,
            1000 + 16917 % 3000,
            500 + 4732 % 1500,
            500 + 45495 % 1500,
            500 + 18870 % 1500,
            500 + 39849 % 1500
        ]
    );

    // A flat row walked after a spread one leaves nothing behind.
    sim.ai.lobby.starting_resources = 1;
    let mut rng = crate::combat::Rng::new(12345);
    assert_eq!(
        sim.setup().init_starting_resources(&mut rng, &rows).draws,
        0
    );
    assert_eq!(paid(&mut sim, 0), Tuning::RON.starting_goods);
    assert_eq!(rng, crate::combat::Rng::new(12345));
}

/// **A random starting age is the stream's first draw**
/// (`Game::init_rules_and_teams@00589bb0:108`, `docs/START.md` §8; item
/// 5385): written back to the lobby with the defenders' ages held under
/// it, and the resources' draws follow it.
#[test]
fn a_random_age_draws_ahead_of_the_resources() {
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    sim.ai.lobby.starting_technology = 9;
    sim.ai.lobby.starting_technology2 = 5;
    sim.ai.lobby.ending_technology = 4;
    sim.ai.lobby.starting_resources = 9;
    let mut rng = crate::combat::Rng::new(12345);
    assert_eq!(sim.setup().roll_starting_age(&mut rng), 1);
    // 7235 % 5 = 0: Ancient, and the defenders' ages fall to 0 with it.
    assert_eq!(
        (
            sim.ai.lobby.starting_technology,
            sim.ai.lobby.starting_technology2
        ),
        (0, 0)
    );
    let mut rows = [(1, 1); 10];
    rows[9] = (1, 2);
    let w = sim.setup().init_starting_resources(&mut rng, &rows);
    assert_eq!(w.spread[0], 31442 % 200, "the second draw, not the first");
}

/// **The Greeks' opening knowledge is taken back only in the Ancient age**
/// (`Leader::init@006e3930`'s goods loop, `006e4fe0`: `has_tribe_bonus(5)`,
/// the leader's `ages` at `+0xdc` (key `0x62766`) equal to 0, and
/// `GREEK_DELAY_KNOWLEDGE`; item 3566, `docs/AI.md` §310). A Greek leader
/// started at Classical keeps the 10000 of run1196b's block 2; one started
/// at Ancient is paid it on the Classical age instead.
#[test]
fn the_greeks_keep_their_opening_knowledge_past_the_ancient_age() {
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    sim.tables.setup.starting_town = true;
    sim.tech[0].power = Some(5);
    let knowledge = economy::Resource::Knowledge.index();
    let paid = |sim: &mut Sim, ages: i32| {
        sim.tech[0].ages = ages;
        sim.lay_starting_goods(0);
        sim.economy.ledgers[0].bucket[knowledge]
    };
    assert_eq!(
        paid(&mut sim, 0),
        0,
        "Ancient: delayed to the Classical age"
    );
    assert_eq!(
        paid(&mut sim, 1),
        Tuning::RON.starting_goods[knowledge],
        "Classical: kept"
    );
    sim.tech[0].power = None;
    assert_eq!(
        paid(&mut sim, 0),
        Tuning::RON.starting_goods[knowledge],
        "not Greek: paid"
    );
}

/// The Citizen, as `unitrules.xml` writes it: `2f`, `1f support`,
/// `PROGRESSION 0`, `POP 1`, forty hit points, `JOB_TIME 50`,
/// `JOB_EXTRA_TIME 1/10tsx`, `RESEARCH_PREMIUM_TIME 2`.
fn citizen_type() -> UnitType {
    UnitType {
        price: crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::Worker,
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, 2)
                .with_support(economy::Resource::Food, 1)
        },
        kind: crate::territory::attrition::UnitKind::default(),
        group: None,
        hits: 40,
        combat: combat::Profile::default(),
        times: crate::cities::production::Times {
            job_time: 50,
            // `2` through `String::fraction(s, 0x100)`.
            research_premium_time: 512,
            // `1/10tsx` through the unit loader's own `(1 * 100) / 10`.
            job_extra_time: 10,
        },
        tree: None,
        garrison: crate::units::garrison::UnitTraits::default(),
        ..UnitType::default()
    }
}

#[test]
fn income_buys_a_citizen_and_the_next_one_costs_more() {
    // The loop closing: a player earns, the earnings buy a unit, and the
    // unit's price has moved by the time the next one is asked for. This is
    // `docs/ECONOMY.md` feeding `docs/COSTS.md`.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let at = centre_of(Cell::new(2, 0));

    assert_eq!(sim.price_of(0, citizen)[food], 20, "the first is unramped");

    let purse = sim.economy.ledgers[0].bucket[food];
    sim.produce(0, citizen, at)
        .expect("two hundred starting food buys one");
    assert_eq!(sim.economy.ledgers[0].bucket[food], purse - 20);
    assert_eq!(sim.roster.muster[0].control, 1);

    // One owned, one food of ramp.
    assert_eq!(sim.price_of(0, citizen)[food], 21);
    sim.produce(0, citizen, at).unwrap();
    assert_eq!(sim.price_of(0, citizen)[food], 22);
    assert_eq!(sim.economy.ledgers[0].bucket[food], purse - 41);

    // And they are real units, standing where they were put — snapped to
    // the 48-grid's cell centre, as `Unit::init` births every unit
    // (twenty-fourth pass, group 17).
    assert_eq!(sim.units.len(), 2);
    let snapped = Pos::new(gaia::init_snap(at.x), gaia::init_snap(at.y));
    assert!(sim.units.iter().all(|u| u.alive() && u.pos == snapped));
}

/// **Every unit is born on the 48-grid's cell centre, and a negative
/// coordinate floors** (twenty-fourth pass, group 17; A3 rows 2 and 3):
/// `Unit::init@00612100:68-73` snaps with no predicate, and `div_3_table[−1]`
/// is −1, so −10 is −24.
#[test]
fn every_unit_is_born_snapped_and_a_negative_point_floors() {
    assert_eq!(gaia::init_snap(0), 24);
    assert_eq!(gaia::init_snap(47), 24);
    assert_eq!(gaia::init_snap(48), 72);
    assert_eq!(gaia::init_snap(-10), -24, "the floor, not the truncation");
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let u = sim.init_unit(0, citizen, Pos::new(96, 144));
    assert_eq!(
        sim.units[u].pos,
        Pos::new(120, 168),
        "a trainer's own point"
    );
}

#[test]
fn the_population_cap_refuses_before_the_price_does() {
    // `check_population` runs before `can_pay`, so a player at the cap is
    // turned away without being charged — which is observable, because the
    // stockpile is untouched.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let at = centre_of(Cell::new(2, 0));

    // A player with no Military tech is capped at twenty-five, and a citizen
    // is one pop.
    assert_eq!(sim.roster.muster[0].cap, 25);
    sim.economy.ledgers[0].bucket[food] = 100_000;
    for _ in 0..25 {
        sim.produce(0, citizen, at).expect("under the cap");
    }
    assert_eq!(sim.roster.muster[0].control, 25);

    let purse = sim.economy.ledgers[0].bucket[food];
    assert_eq!(sim.produce(0, citizen, at), Err(Refused::Population));
    assert_eq!(
        sim.economy.ledgers[0].bucket[food], purse,
        "refused, not charged"
    );

    // The Art of War raises the cap, and the same order goes through.
    sim.roster.muster[0].military_level = 1;
    sim.recompute_pop_caps();
    assert_eq!(sim.roster.muster[0].cap, 50);
    sim.produce(0, citizen, at)
        .expect("room once the Military line has one tech in it");
}

#[test]
fn an_empty_purse_refuses_and_takes_nothing() {
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let at = centre_of(Cell::new(2, 0));

    sim.economy.ledgers[0].bucket[food] = 19;
    assert_eq!(sim.produce(0, citizen, at), Err(Refused::Cost));
    assert_eq!(sim.economy.ledgers[0].bucket[food], 19);
    assert!(sim.units.is_empty());

    sim.economy.ledgers[0].bucket[food] = 20;
    sim.produce(0, citizen, at).expect("exactly enough");
    assert_eq!(sim.economy.ledgers[0].bucket[food], 0);
}

#[test]
fn a_bought_unit_walks_and_bleeds_like_any_other() {
    // The whole crate in one test: a citizen is paid for, walks into a hostile
    // border, and starts taking attrition there. Six mechanics, one unit.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let start = Cell::new(2, 0);
    let unit = sim
        .produce(0, citizen, centre_of(start))
        .expect("affordable");
    make_mobile(&mut sim, unit, movement::Angle::EAST);

    let inside = (0..24)
        .map(|x| Cell::new(x, 0))
        .find(|&c| sim.world.owner(c).player() == Some(1))
        .expect("player 1's border claims something");
    sim.order_move(unit, centre_of(inside));

    let mut ticks = 0;
    for _ in 0..4000 {
        ticks += sim.tick().len();
        if ticks > 0 {
            break;
        }
    }
    assert!(ticks > 0, "a unit that walked in should be bleeding");
    assert!(sim.units[unit].health < 40);
}

#[test]
fn a_queued_citizen_is_paid_for_up_front_and_arrives_on_time() {
    // `docs/PRODUCTION.md` end to end. The price leaves the stockpile the
    // moment the order is given, the counter climbs one frame's worth per
    // frame, and the unit appears when it lands on the target.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);

    let purse = sim.economy.ledgers[0].bucket[food];
    sim.queue_up(hall, citizen).expect("affordable and room");
    assert_eq!(
        sim.economy.ledgers[0].bucket[food],
        purse - 20,
        "charged on queue, not on delivery"
    );
    assert!(sim.units.is_empty());

    // The first of a type is a research job, and a research job skips the
    // ramp entirely — `UNIT_RATE_BASE` is applied *inside* the availability
    // branch, so the `6/5` that stretches every trained unit does not touch
    // this one. Fifty frames of `JOB_TIME`, doubled by
    // `RESEARCH_PREMIUM_TIME`, is a hundred; the counter is read before it is
    // advanced, so it completes on the hundred and first.
    //
    // And completing it sets the bit and delivers nothing: in the original
    // the entry falls through `Build::finished` to `Leader::gain_tech`, which
    // is `BitMask::set` and a return of 1. (An earlier draft of this test
    // expected a unit here; the second reading corrected it — see
    // `docs/PRODUCTION.md`, "Completion".)
    let mut frames = 0;
    while !sim.roster.muster[0].researched[citizen] {
        sim.tick();
        frames += 1;
        assert!(frames < 1000, "the queue should have completed by now");
    }
    assert_eq!(frames, 101);
    assert!(sim.units.is_empty(), "research trains nothing");
    assert_eq!(sim.roster.muster[0].control, 0);
    assert_eq!(sim.roster.muster[0].by_type[citizen], 0);
    assert!(sim.buildings[hall].queue.items.is_empty());

    // The second order is the first *train* job: the ordinary time stretched
    // by `UNIT_RATE_BASE`, with nothing yet owned to ramp against. Sixty
    // frames, observed on the sixty-first.
    sim.queue_up(hall, citizen).unwrap();
    let mut frames = 0;
    while sim.units.is_empty() {
        sim.tick();
        frames += 1;
        assert!(frames < 1000, "the queue should have delivered by now");
    }
    assert_eq!(frames, 61);
    assert_eq!(sim.roster.muster[0].control, 1);

    // The third pays one ramp step for the one already standing.
    sim.queue_up(hall, citizen).unwrap();
    let mut frames = 0;
    while sim.units.len() < 2 {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    assert_eq!(frames, 69);
}

#[test]
fn the_first_of_a_type_is_researched_and_trains_nothing() {
    // D4 of `docs/audit/2026-08-20-production.md`, end to end, with both
    // orders placed up front. The head is the research entry; the one behind
    // it waits, because a barracks advances slot 0 only. On the hundred and
    // first frame the bit flips, the entry leaves, and nothing is born. The
    // second entry is then the head, reads the bit as set, and is a train job
    // from its first frame — sixty frames, landing on the hundred and
    // sixty-second.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);
    sim.queue_up(hall, citizen).unwrap();
    sim.queue_up(hall, citizen).unwrap();

    for _ in 0..100 {
        sim.tick();
    }
    assert!(!sim.roster.muster[0].researched[citizen]);
    assert_eq!(sim.buildings[hall].queue.items.len(), 2);
    assert_eq!(
        sim.buildings[hall].queue.items[1].job_counter, 0,
        "the entry behind a live head does not move"
    );

    sim.tick();
    assert!(
        sim.roster.muster[0].researched[citizen],
        "frame 101: the bit"
    );
    assert!(sim.units.is_empty(), "and no unit");
    assert_eq!(sim.roster.muster[0].control, 0);
    assert_eq!(sim.roster.muster[0].queued_by_type[citizen], 1);
    assert_eq!(sim.buildings[hall].queue.items.len(), 1);
    assert_eq!(sim.buildings[hall].queue.items[0].job_counter, 0);

    let mut frames = 101;
    while sim.units.is_empty() {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    assert_eq!(frames, 162);
    assert_eq!(sim.roster.muster[0].control, 1);
    assert_eq!(sim.roster.muster[0].queued_by_type[citizen], 0);
}

#[test]
fn only_the_first_library_fans_out() {
    // D1 of `docs/audit/2026-08-20-production.md`. `do_queue` recurses into
    // slot `i + 1`, bounded by `get_building_cities`, inside its library
    // branch and nowhere else. A barracks with four library cities behind it
    // still advances one entry at a time; the player's first library advances
    // four; a second library's own queue never advances, because orders given
    // to it land on the first one anyway.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    // A second unit type, so the library holds two distinct research jobs —
    // with no technology types in the simulation, a unit type whose bit is
    // clear is what a research entry is.
    let other = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    sim.economy.ledgers[0].bucket[food] = 100_000;
    sim.roster.muster[0].library_cities = 4;
    sim.roster.muster[0].researched[citizen] = true;

    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);
    let library = sim.add_library(0, centre_of(Cell::new(3, 0)), 8);
    let annex = sim.add_library(0, centre_of(Cell::new(4, 0)), 8);
    // `get_first_library` asks that a library stand in a city (item 3969).
    let centre = sim.add_building(0, centre_of(Cell::new(5, 0)), 8);
    let c = sim.init_city(0, centre, false, false);
    for l in [library, annex] {
        sim.buildings[l].city = Some(c);
    }

    sim.queue_up(hall, citizen).unwrap();
    sim.queue_up(hall, citizen).unwrap();
    sim.queue_up(hall, citizen).unwrap();
    // One order at each library: both land on the first.
    sim.queue_up(library, citizen).unwrap();
    sim.queue_up(annex, other).unwrap();
    assert_eq!(sim.buildings[library].queue.items.len(), 2);
    assert!(sim.buildings[annex].queue.items.is_empty());

    for _ in 0..10 {
        sim.tick();
    }
    let counters = |sim: &Sim, at: usize| -> Vec<i32> {
        sim.buildings[at]
            .queue
            .items
            .iter()
            .map(|i| i.job_counter)
            .collect()
    };
    // The barracks: head only. (An earlier draft advanced all three.)
    assert_eq!(counters(&sim, hall), [1000, 0, 0]);
    // The first library: both slots, in step.
    assert_eq!(counters(&sim, library), [1000, 1000]);

    // One library city, and the same library advances one slot.
    sim.roster.muster[0].library_cities = 1;
    for _ in 0..10 {
        sim.tick();
    }
    assert_eq!(counters(&sim, library), [2000, 1000]);
}

#[test]
fn a_stuck_head_lets_a_research_entry_behind_it_advance() {
    // D2 of `docs/audit/2026-08-20-production.md`. When slot 0 is done and
    // `finished` refuses it, `do_queue` asks `get_next_non_unit` for the first
    // research entry behind the head and advances that one instead — the
    // population cap blocks every train job and only train jobs. A second
    // train entry behind the head never moves; the research entry runs to
    // completion while the head sits at full progress.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let other = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);
    sim.economy.ledgers[0].bucket[food] = 100_000;

    // At the Ancient cap of twenty-five, with the citizen already researched
    // and the other type not.
    sim.roster.muster[0].control = 25;
    sim.roster.muster[0].researched[citizen] = true;
    sim.queue_up(hall, citizen).unwrap();
    sim.queue_up(hall, citizen).unwrap();
    sim.queue_up(hall, other).unwrap();

    // Sixty frames to the head's target; nothing behind it moves yet.
    for _ in 0..60 {
        sim.tick();
    }
    assert_eq!(sim.buildings[hall].queue.items[0].job_counter, 6000);
    assert_eq!(sim.buildings[hall].queue.items[1].job_counter, 0);
    assert_eq!(sim.buildings[hall].queue.items[2].job_counter, 0);

    // Frame 61: the head is done, offered, refused — and the research entry
    // in slot 2 takes the frame. The train entry in slot 1 does not.
    sim.tick();
    assert!(sim.units.is_empty());
    assert_eq!(sim.buildings[hall].queue.items[0].job_counter, 6000);
    assert_eq!(sim.buildings[hall].queue.items[1].job_counter, 0);
    assert_eq!(sim.buildings[hall].queue.items[2].job_counter, 100);

    // A hundred frames of research at one frame per frame, observed on the
    // hundred and first — all while the head is stuck.
    for _ in 0..100 {
        sim.tick();
    }
    assert!(
        sim.roster.muster[0].researched[other],
        "the research got through"
    );
    assert!(sim.units.is_empty(), "and the cap still holds");
    assert_eq!(sim.buildings[hall].queue.items.len(), 2);
    assert_eq!(sim.buildings[hall].queue.items[1].job_counter, 0);

    // Room appears and the head is handed over at once.
    sim.roster.muster[0].military_level = 1;
    sim.recompute_pop_caps();
    sim.tick();
    assert_eq!(sim.units.len(), 1);
}

#[test]
fn the_population_cap_stalls_a_queue_at_full_progress() {
    // The finding of `docs/PRODUCTION.md`: the cap does not stop the clock,
    // it stops the handover. The item sits at a hundred percent, paid for,
    // until room appears — and then comes out on the next frame.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);
    sim.economy.ledgers[0].bucket[food] = 100_000;

    // Fill the Ancient cap of twenty-five, then order one more anyway.
    sim.roster.muster[0].control = 25;
    sim.roster.muster[0].researched[citizen] = true;
    sim.queue_up(hall, citizen)
        .expect("the cap does not gate a queue");

    for _ in 0..500 {
        sim.tick();
    }
    assert!(sim.units.is_empty(), "no room, so no unit");
    let counter = sim.buildings[hall].queue.items[0].job_counter;
    assert_eq!(counter, sim.queue_target(hall, 0), "but done");

    // A Military tech raises the cap and the stalled item is handed over at
    // once.
    sim.roster.muster[0].military_level = 1;
    sim.recompute_pop_caps();
    sim.tick();
    assert_eq!(sim.units.len(), 1);
    assert!(sim.buildings[hall].queue.items.is_empty());
}

#[test]
fn cancelling_gives_back_exactly_what_that_entry_was_charged() {
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let food = economy::Resource::Food.index();
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);

    let purse = sim.economy.ledgers[0].bucket[food];
    sim.queue_up(hall, citizen).unwrap();
    // The second order pays a ramp step, because the price counts what is
    // ordered and not only what exists.
    sim.queue_up(hall, citizen).unwrap();
    assert_eq!(sim.economy.ledgers[0].bucket[food], purse - 41);

    // Cancelling slot 0 removes the *last* of the run of two, so the one in
    // progress keeps its progress — and the refund is the twenty-one that
    // entry was charged, not the twenty the first one was.
    //
    // The comparison is a delta across the cancel rather than against the
    // opening purse, because the ten frames in between are ten frames of
    // income: `docs/ECONOMY.md` is running too.
    for _ in 0..10 {
        sim.tick();
    }
    let progress = sim.buildings[hall].queue.items[0].job_counter;
    assert!(progress > 0);
    let before = sim.economy.ledgers[0].bucket[food];
    let back = sim.cancel(hall, 0).expect("something to cancel");
    assert_eq!(back.job_counter, 0, "the untouched one is the one removed");
    assert_eq!(sim.economy.ledgers[0].bucket[food] - before, 21);
    assert_eq!(sim.buildings[hall].queue.items[0].job_counter, progress);
}

#[test]
fn a_trained_citizen_walks_and_bleeds_like_any_other() {
    // The same closing loop as the instant path, one mechanic longer: income
    // pays for an order, the order takes time, and what comes out of it walks
    // into a hostile border and starts dying there. Seven mechanics, one unit.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let start = Cell::new(2, 0);
    let hall = sim.add_building(0, centre_of(start), 8);
    // Two orders: the first of a type is a research job and trains nothing
    // (`docs/PRODUCTION.md`, "Completion"), so the unit this test wants is
    // the second entry's.
    sim.queue_up(hall, citizen).expect("affordable");
    sim.queue_up(hall, citizen).expect("affordable");

    let mut frames = 0;
    while sim.units.is_empty() {
        sim.tick();
        frames += 1;
        assert!(frames < 1000, "research, then a train job, then a unit");
    }
    let unit = sim.units.len() - 1;
    make_mobile(&mut sim, unit, movement::Angle::EAST);

    let inside = (0..24)
        .map(|x| Cell::new(x, 0))
        .find(|&c| sim.world.owner(c).player() == Some(1))
        .expect("player 1's border claims something");
    sim.order_move(unit, centre_of(inside));

    let mut ticks = 0;
    for _ in 0..4000 {
        ticks += sim.tick().len();
        if ticks > 0 {
            break;
        }
    }
    assert!(ticks > 0, "a trained unit should bleed like a bought one");
    assert!(sim.units[unit].health < 40);
}

/// **An age snaps every one of the leader's figures where it stands** —
/// `Leader::gain_tech@006dcb60:2366`'s `is_age_type` arm
/// (`docs/TECH.md`, "An age snaps every figure").
///
/// The visible half is the facing: a unit **mid-turn** takes its own
/// heading outright rather than the frame's worth of turn rate, which is
/// worth a frame to it. A unit already aligned notices nothing, which is
/// why the event hid for as long as it did — and a plain tech does not
/// take the arm at all, which is the half that can fail.
#[test]
fn an_age_snaps_the_leader_s_figures_and_a_plain_tech_does_not() {
    use crate::tech::{TechTree, TypeDef};

    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let library = tree.add(TypeDef::building("Library"));
    let writing = tree.add(TypeDef::plain("Writing", 0).at(library));

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    sim.start_techs(1);

    // One unit each, both owed a quarter turn: facing north, heading east.
    let mut turners = Vec::new();
    for who in 0..2u8 {
        let u = sim.add_unit(Unit::new(
            who,
            i16::from(who),
            centre_of(Cell::new(2 + i32::from(who), 0)),
            100,
        ));
        make_mobile(&mut sim, u, movement::Angle::NORTH);
        sim.units[u].movement.heading = movement::Angle::EAST;
        // The order's own angle, `UnitData +0x58`, somewhere else again.
        sim.units[u].movement.des_angle = movement::Angle::SOUTH;
        turners.push(u);
    }
    let owed = |s: &Sim, u: usize| s.units[u].movement.facing != s.units[u].movement.heading;
    assert!(owed(&sim, turners[0]) && owed(&sim, turners[1]));

    // A plain tech leaves both turns owed — the gate is the type, not the
    // gain.
    sim.gain_tech(0, writing);
    assert!(
        owed(&sim, turners[0]) && owed(&sim, turners[1]),
        "a plain tech takes no unit through `Unit::set_new_location`"
    );

    // The age settles player 0's and leaves player 1's alone: the loop is
    // over one leader's own objects.
    sim.gain_tech(0, classical);
    assert_eq!(sim.tech[0].ages, 1);
    assert!(
        !owed(&sim, turners[0]),
        "the age puts player 0's figure on its own heading"
    );
    assert!(owed(&sim, turners[1]), "and touches nothing of player 1's");
    // The body goes with it — `Guy::set_new_location(guy 0, des, 1)`.
    assert_eq!(
        sim.units[turners[0]].movement.body.pos,
        sim.units[turners[0]].pos
    );
    // And the order's angle stands: `Guy::set_angle(guy 0, +0x50, 1)`
    // writes the figure's `angle`, `last_angle` and `des_angle` and never
    // `UnitData::dest_angle` (item 1281: fifteen of who=1's units on
    // East Indies' block 11329).
    assert_eq!(
        sim.units[turners[0]].movement.des_angle,
        movement::Angle::SOUTH,
        "the snap leaves the order's `dest_angle`"
    );
}

/// **An age's snap is not a turn** (item 5211, `docs/RECGAME.md` §91):
/// `Guy::set_angle@005d9010` writes the figure's angles and no
/// `guy_flags`, and only `Guy::do_turn` sets the `2` that
/// `Guy::move@005d9240:108` gates its standing turn on. So a figure the
/// age has snapped, standing on its unit, takes the next turn an order asks
/// for on the next frame, at once for a foot type. Row 115's Citizen `7/7`
/// (TI 50): snapped to its move's angle after the units on 3986, turned by
/// its gather on 3987; theirs faces the gather on 3988, ours stood a frame.
#[test]
fn an_age_s_snap_leaves_the_next_standing_turn_to_the_figure() {
    use crate::tech::{TechTree, TypeDef};

    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);

    // Mid-turn when the age comes: facing north, heading east.
    let u = sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(2, 0)), 100));
    make_mobile(&mut sim, u, movement::Angle::NORTH);
    sim.units[u].movement.heading = movement::Angle::EAST;

    sim.gain_tech(0, classical);
    assert_eq!(sim.units[u].movement.facing, movement::Angle::EAST);

    // The order's own turn, `Unit::set_angle(a, a, 0)`: the heading moves,
    // the figure is left to turn.
    sim.unit_set_angle(u, movement::Angle::SOUTH);
    assert_eq!(
        sim.units[u].movement.body.pos, sim.units[u].pos,
        "the age put the body on its unit"
    );
    sim.process_movement(u);
    assert_eq!(
        sim.units[u].movement.facing,
        movement::Angle::SOUTH,
        "a standing foot figure turns at once: the age's snap set no turn bit"
    );
}

/// **The age's seating writes each unit's own `z` from the ground**
/// (item 4942, `docs/RECGAME.md` §18): `Unit::set_new_location` on the
/// unit's own point reaches `LAB_005f9033`, which writes `+0xc` from
/// `find_tcoord_z`, so a height a terraform left held under a unit on no
/// walked chain is gone after the age. Row 126's Citizen `1/13` held 94
/// over ground 102 until who=1's age on 9328, where theirs printed 102.
/// A plain tech and another leader's units keep theirs.
#[test]
fn an_age_writes_its_leader_s_units_z_from_the_ground() {
    use crate::tech::{TechTree, TypeDef};

    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let library = tree.add(TypeDef::building("Library"));
    let writing = tree.add(TypeDef::plain("Writing", 0).at(library));

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    sim.start_techs(1);

    let mut held = Vec::new();
    for who in 0..2u8 {
        let u = sim.add_unit(Unit::new(
            who,
            i16::from(who),
            centre_of(Cell::new(2 + i32::from(who), 0)),
            100,
        ));
        make_mobile(&mut sim, u, movement::Angle::NORTH);
        let ground = sim.world.object_z(sim.units[u].pos.tile());
        sim.units[u].z_held = Some(ground - 8);
        held.push((u, ground));
    }
    sim.gain_tech(0, writing);
    for &(u, ground) in &held {
        assert_eq!(
            sim.unit_stored_z(u),
            ground - 8,
            "a plain tech writes no `z`"
        );
    }
    sim.gain_tech(0, classical);
    assert_eq!(sim.tech[0].ages, 1);
    let (u0, g0) = held[0];
    assert_eq!(
        sim.unit_stored_z(u0),
        g0,
        "the age writes player 0's unit's `z` from the ground"
    );
    let (u1, g1) = held[1];
    assert_eq!(
        sim.unit_stored_z(u1),
        g1 - 8,
        "and keeps player 1's held height"
    );
}

/// **The age's seating writes every figure's `last`** (item 4238,
/// `docs/CHECKSUM.md` §24.4): `Unit::set_new_location(u, x, y, 1, 1)`
/// hands each figure to `Guy::set_new_location(…, 1)`, which copies the
/// point into `last_x`/`last_y`, and `Guy::set_angle(…, 1)` writes
/// `last_angle`. A unit walking on the age's tick ends it with `last` on
/// its point rather than one step behind — run1591's six figures on 6537.
/// **A trackless crew figure's `last_angle` is read after guy 0's turn**
/// (item 4260). `Guy::process` runs `Guy::move` figure by figure, guy 0
/// first; guy 0's standing turn (`turn_towards → Guy::do_turn@005d97a0`)
/// writes every trackless crew figure's angle, and that figure's own head
/// then copies it. Guy 0's own `last` is its facing before the turn.
/// run1597's Caravan 1/14 on 10541: guys 1 and 2 `last_angle` 682461312
/// ours, 968792448 theirs (its angle), guy 0 682461312 on both.
///
/// Made to fail with every figure's `last` written at the head.
#[test]
fn a_trackless_crew_figure_s_last_angle_follows_guy_0_s_turn() {
    let mut sim = skirmish(4);
    let u = sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(2, 0)), 100));
    make_mobile(&mut sim, u, movement::Angle::NORTH);
    sim.units[u].movement.heading = movement::Angle::EAST;
    while sim.units[u].guys.len() < 3 {
        sim.units[u].guys.push(crate::units::anim::Guy::fresh(-1));
    }
    assert!(sim.units[u].guys.iter().all(|g| g.follow.is_none()));
    assert_eq!(sim.units[u].movement.body.pos, sim.units[u].pos, "standing");
    sim.process_movement(u);
    let turned = sim.units[u].movement.facing;
    assert_ne!(turned, movement::Angle::NORTH, "guy 0 turned");
    let lasts: Vec<_> = sim.units[u]
        .guys
        .iter()
        .map(|g| g.last.map(|l| l.1))
        .collect();
    assert_eq!(
        lasts,
        vec![Some(movement::Angle::NORTH), Some(turned), Some(turned)],
        "guy 0 before its turn, the crew after it"
    );
}

#[test]
fn an_age_writes_each_figure_s_last_on_its_point() {
    use crate::tech::{TechTree, TypeDef};

    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    sim.start_techs(1);

    let mut walkers = Vec::new();
    for who in 0..2u8 {
        let u = sim.add_unit(Unit::new(
            who,
            i16::from(who),
            centre_of(Cell::new(2 + i32::from(who), 0)),
            100,
        ));
        make_mobile(&mut sim, u, movement::Angle::NORTH);
        sim.units[u].movement.heading = movement::Angle::EAST;
        while sim.units[u].guys.len() < 2 {
            sim.units[u].guys.push(crate::units::anim::Guy::fresh(-1));
        }
        // Where the last `Guy::move` began: one step behind the point.
        let pos = sim.units[u].pos;
        let behind = Pos::new(pos.x - 24, pos.y - 24);
        for g in &mut sim.units[u].guys {
            g.last = Some((behind, movement::Angle::NORTH));
        }
        walkers.push(u);
    }

    sim.gain_tech(0, classical);
    let u = walkers[0];
    let (pos, heading) = (sim.units[u].pos, sim.units[u].movement.heading);
    for (g, guy) in sim.units[u].guys.iter().enumerate() {
        let at = guy
            .follow
            .map_or(sim.units[u].movement.body.pos, |f| f.body.pos);
        assert_eq!(
            guy.last,
            Some((at, heading)),
            "figure {g}: `last` is its point and the unit's heading"
        );
    }
    assert_eq!(sim.units[u].guys[0].last.map(|l| l.0), Some(pos));
    // Player 1's age has not come: its figures keep their step.
    let v = walkers[1];
    assert!(
        sim.units[v]
            .guys
            .iter()
            .all(|g| g.last.map(|l| l.0) != Some(sim.units[v].pos)),
        "the loop is over one leader's units"
    );
}

/// **An age seats an aircraft's height too** (item 5582,
/// `docs/RECGAME.md` §230): the call's `Guy::set_new_location(guy 0, x, y,
/// 1)` has an air arm (`005d86f0:40`), which writes a plane's `z` not at all
/// and climbs a helicopter's toward 1000 over the ground, thirty at most, and
/// `param_3` then copies `z` into `last_z` (`:69`). Row 2028's five planes of
/// type 292 on 5438 and row 2029's four helicopters of type 310 on 8981. The
/// loop asks nothing of where the unit is, so a parked one climbs as well.
///
/// Made to fail with `age_snap_units` leaving `airframe` alone.
#[test]
fn an_age_climbs_a_helicopter_once_and_copies_every_aircraft_s_z() {
    use crate::tech::{TechTree, TypeDef};
    use crate::territory::attrition::{Domain, UnitKind};

    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let library = tree.add(TypeDef::building("Library"));
    let writing = tree.add(TypeDef::plain("Writing", 0).at(library));
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    sim.start_techs(1);

    let fly = |sim: &mut Sim, who: u8, o: i16, flags: u32, z: i32| {
        let kind = UnitKind {
            domain: Domain::Air,
            ..UnitKind::default()
        };
        let mut t = crate::UnitType {
            hits: 100,
            kind,
            ..crate::UnitType::default()
        };
        t.combat.domain = Domain::Air;
        t.cols.unit_flags = flags;
        let ty = sim.add_unit_type(t);
        let at = centre_of(Cell::new(2 + i32::from(o), 0));
        let mut unit = Unit::new(who, o, at, 100);
        unit.ty = Some(ty);
        unit.kind = kind;
        let u = sim.add_unit(unit);
        make_mobile(sim, u, movement::Angle::NORTH);
        // One flight step behind: a height it stepped down from.
        sim.units[u].airframe.z = z;
        sim.units[u].airframe.last_z = z + 37;
        u
    };
    let heights = |s: &Sim, u: usize| (s.units[u].airframe.z, s.units[u].airframe.last_z);
    const HELI: u32 = crate::ai::ai_load::uflags::FLAG_HELICOPTER;
    let ground = sim.ground_z(centre_of(Cell::new(2, 0)));
    let plane = fly(&mut sim, 0, 0, 0, ground + 1633);
    let low = fly(&mut sim, 0, 1, HELI, ground + 763);
    let near = fly(&mut sim, 0, 2, HELI, ground + 988);
    let high = fly(&mut sim, 0, 3, HELI, ground + 1200);
    let theirs = fly(&mut sim, 1, 4, HELI, ground + 763);
    let all = [plane, low, near, high, theirs];
    for u in all {
        assert_eq!(sim.ground_z(sim.units[u].pos), ground, "one flat ground");
    }

    let before = all.map(|u| heights(&sim, u));
    sim.gain_tech(0, writing);
    assert_eq!(all.map(|u| heights(&sim, u)), before, "a plain tech: none");

    sim.gain_tech(0, classical);
    let at = |z: i32| (ground + z, ground + z);
    assert_eq!(heights(&sim, plane), at(1633), "a plane keeps its `z`");
    assert_eq!(heights(&sim, low), at(793), "thirty up at most");
    assert_eq!(heights(&sim, near), at(1000), "and no higher than 1000");
    assert_eq!(heights(&sim, high), at(1170), "thirty down from above it");
    assert_eq!(heights(&sim, theirs), before[4], "one leader's own units");
}

/// **An age that crosses a bracket re-pieces every figure, and each keeps
/// the turn bit its old piece gave it** (item 1281, `docs/ANIM.md` §4.8).
///
/// `Leader::gain_tech@006dcb60:2372` runs `Unit::update_gpiece` on every
/// unit of the leader before it re-places it, and `get_unit_gpiece`'s age
/// coordinate is `ages < 5 ? ages / 3 : 2` — so the third age moves every
/// figure `0x840` up, which is East Indies' 65 `g.gpiece[0]` rows on block
/// 11329. `Guy::update_gpiece` writes no `guy_flags`, so the `& 8` bit
/// `init_real` read off the old piece stands: a figure whose new piece
/// names `CHAR_TURN_RIGHT` still walks through its turns, as `1/15` and
/// `1/33` do on 11349.
#[test]
fn an_age_that_crosses_a_bracket_re_pieces_the_figures_and_keeps_their_turn_bit() {
    use crate::tech::{TechTree, TypeDef};

    let mut tree = TechTree::new();
    let ages: Vec<usize> = (0..3u8)
        .map(|n| tree.add(TypeDef::age(&format!("Age {n}"), n)))
        .collect();
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let t = 0x32 + 9;
    let ty = sim.add_unit_type(UnitType {
        type_index: t,
        ..citizen_type()
    });
    let old = t - 0x32;
    let new = old + 0x840;
    sim.roster.art.insert_piece_lengths(
        old,
        [
            (crate::units::anim::DEFAULT, 31u32),
            (crate::units::anim::WALK, 30),
        ]
        .into_iter()
        .collect(),
    );
    sim.roster.art.insert_piece_lengths(
        new,
        [
            (crate::units::anim::DEFAULT, 31u32),
            (crate::units::anim::WALK, 30),
            (crate::units::anim::TURN_LEFT, 20),
            (crate::units::anim::TURN_RIGHT, 20),
        ]
        .into_iter()
        .collect(),
    );
    let u = sim.init_unit(0, ty, centre_of(Cell::new(3, 3)));
    assert_eq!(sim.units[u].guys[0].gpiece, old);

    sim.gain_tech(0, ages[0]);
    sim.gain_tech(0, ages[1]);
    assert_eq!(sim.tech[0].ages, 2);
    assert_eq!(
        sim.units[u].guys[0].gpiece, old,
        "ages 0 to 2 are one bracket"
    );

    sim.gain_tech(0, ages[2]);
    assert_eq!(sim.tech[0].ages, 3);
    assert_eq!(
        sim.units[u].guys[0].gpiece, new,
        "the third age moves the figure one bracket up"
    );
    assert!(
        !sim.guy_turns(u, 0),
        "the turn bit is the piece `init_real` saw, which names no turn"
    );
    // A figure born now is born on the new piece, and its bit is that one's.
    let v = sim.init_unit(0, ty, centre_of(Cell::new(5, 3)));
    assert_eq!(sim.units[v].guys[0].gpiece, new);
    assert!(
        sim.guy_turns(v, 0),
        "a fresh figure's bit is its own piece's"
    );
}

/// **A figure converted mid-walk comes out standing** (item 571,
/// `docs/ANIM.md` §11). `Unit::set_type` gives every kept guy
/// `Guy::init_real(guy, 1)`, which writes `stopped` 1, the owed and the
/// queued attack 0, and `last_speed` and `avg_speed` 0, as well as the
/// clock. Great Lakes' nine type-82 figures read exactly that on block
/// 11922, the block who=1's barracks research lands.
#[test]
fn a_figure_converted_mid_walk_stands_with_its_speeds_zeroed() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let hoplites_t = tree.add(TypeDef::unit("Hoplites", free).at(barracks));
    let phalanx_t = tree.add(
        TypeDef::unit("Phalanx", UnitTraits::default())
            .at(barracks)
            .from(hoplites_t)
            .needs(0, classical),
    );
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let hoplites = sim.add_unit_type(UnitType {
        tree: Some(hoplites_t),
        ..citizen_type()
    });
    let phalanx = sim.add_unit_type(UnitType {
        tree: Some(phalanx_t),
        ..citizen_type()
    });
    let a = sim.init_unit(0, hoplites, centre_of(Cell::new(3, 3)));
    // Walking: a moving body, and a swing owed and one queued.
    sim.units[a].movement.body.last_speed = 25;
    sim.units[a].movement.body.avg_speed = 23;
    for g in &mut sim.units[a].guys {
        g.stopped = false;
        g.pending_attack = 1;
        g.queued_attack = 1;
    }

    sim.gain_tech(0, phalanx_t);

    assert_eq!(sim.units[a].ty, Some(phalanx), "converted");
    let body = sim.units[a].movement.body;
    assert_eq!(
        (body.last_speed, body.avg_speed),
        (0, 0),
        "guy 0's speeds are the unit's body, zeroed"
    );
    for g in &sim.units[a].guys {
        assert!(g.stopped, "every kept guy stands");
        assert_eq!((g.pending_attack, g.queued_attack), (0, 0), "no swing owed");
    }
}

/// **An upgraded unit's crew is new, and takes the new pieces' tracks**
/// (item 1338, `docs/ANIM.md` §11). `Unit::set_type` kills every crew
/// figure and pops a fresh one (`6131bf`–`61334a`); `init_real` zeroes the
/// track, `Unit::update_gpiece` writes the new piece's, and the tail's
/// `Guy::set_new_location(guy 0, x, y, 1)` seats each figure on its
/// offset at guy 0's angle. Great Sahara at Toughest's Catapult `1/84`
/// kept its crew's two tracks here when it became a Trebuchet on 9710,
/// whose crew has none.
#[test]
fn an_upgraded_unit_s_crew_is_fresh_and_seated_on_the_new_pieces() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let medieval = tree.add(TypeDef::age("Medieval Age", 0));
    let works = tree.add(TypeDef::building("Siege Factory"));
    let catapult_t = tree.add(TypeDef::unit("Catapult", free).at(works));
    let trebuchet_t = tree.add(
        TypeDef::unit("Trebuchet", UnitTraits::default())
            .at(works)
            .from(catapult_t)
            .needs(0, medieval),
    );
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let mut catapult = UnitType {
        tree: Some(catapult_t),
        ..citizen_type()
    };
    catapult.combat.crew_size = 2;
    let mut trebuchet = UnitType {
        tree: Some(trebuchet_t),
        ..citizen_type()
    };
    trebuchet.combat.crew_size = 3;
    let catapult = sim.add_unit_type(catapult);
    let trebuchet = sim.add_unit_type(trebuchet);
    for (ty, base) in [(catapult, 100), (trebuchet, 200)] {
        for sub in 0..2 {
            for n in 0..4u8 {
                sim.roster
                    .art
                    .pieces
                    .insert((0, ty, sub, n), base + i32::from(n));
            }
        }
    }
    // The Catapult's crew walks on tracks; the Trebuchet's first two
    // figures have none, and its third one does.
    sim.roster.art.tracks.insert(101, (-120, 0));
    sim.roster.art.tracks.insert(102, (72, 216));
    sim.roster.art.tracks.insert(203, (-96, 48));
    let a = sim.init_unit(0, catapult, centre_of(Cell::new(5, 0)));
    assert!(
        sim.units[a].guys[1].follow.is_some() && sim.units[a].guys[2].follow.is_some(),
        "the Catapult's crew is tracked"
    );
    // Walk the crew off its offsets: a kept figure would keep this body.
    for g in 1..3 {
        let f = sim.units[a].guys[g].follow.as_mut().unwrap();
        f.body.pos = Pos::new(f.body.pos.x + 30, f.body.pos.y);
        f.facing = movement::Angle(12345);
    }
    let facing = sim.units[a].movement.facing;

    sim.gain_tech(0, trebuchet_t);

    assert_eq!(sim.units[a].ty, Some(trebuchet), "converted");
    let guys = &sim.units[a].guys;
    assert_eq!(guys.len(), 4, "a Trebuchet's squad and crew");
    assert_eq!(
        guys.iter().map(|g| g.gpiece).collect::<Vec<_>>(),
        [200, 201, 202, 203],
        "every figure on the new pieces"
    );
    assert!(
        guys[1].follow.is_none() && guys[2].follow.is_none(),
        "a crew piece with no track stands trackless on guy 0"
    );
    let f = guys[3].follow.expect("the tracked figure is seated");
    assert_eq!(f.track, (-96, 48), "the new piece's track");
    assert_eq!(f.body.pos, f.des, "seated on its offset, not walking to it");
    assert_eq!(
        (f.facing, f.des_angle),
        (facing, facing),
        "at guy 0's angle"
    );
}

/// **A snap writes `last_angle` on the trackless crew too** (item 5159,
/// `docs/RECGAME.md` §48): `Guy::set_angle@005d9010` with `param_2`
/// set on guy 0 walks every crew figure from `squad_size`, tracked or not,
/// and its `set_angle(crew, des_angle, 1)` writes `+0x1c`. Row 112's
/// German Artillery `7/182` (TI 270), born on 11887 facing 1547173888,
/// prints that `last_angle` on all four figures in run2236; ours kept the
/// seat's `INITIAL` on its two trackless ones.
///
/// Made to fail with the trackless arm taken out of `crew_des`: guys 1
/// and 2 keep `INITIAL`.
#[test]
fn a_snap_writes_last_angle_on_the_trackless_crew_too() {
    let mut sim = skirmish(4);
    let mut gun = citizen_type();
    gun.combat.crew_size = 3;
    let gun = sim.add_unit_type(gun);
    for sub in 0..2 {
        for n in 0..4u8 {
            sim.roster
                .art
                .pieces
                .insert((0, gun, sub, n), 200 + i32::from(n));
        }
    }
    sim.roster.art.tracks.insert(203, (-96, 144));
    let a = sim.init_unit(0, gun, centre_of(Cell::new(5, 0)));
    assert_eq!(sim.units[a].guys.len(), 4, "a squad of one and three crew");
    assert!(
        sim.units[a].guys[1].follow.is_none()
            && sim.units[a].guys[2].follow.is_none()
            && sim.units[a].guys[3].follow.is_some(),
        "two trackless crew and one tracked"
    );
    for (g, guy) in sim.units[a].guys.iter().enumerate() {
        assert_eq!(
            guy.last.map(|(_, a)| a),
            Some(movement::Angle::INITIAL),
            "guy {g}: the seat"
        );
    }
    let angle = movement::Angle(1_547_173_888);
    sim.guy_set_angle(a, angle, true);
    for (g, guy) in sim.units[a].guys.iter().enumerate() {
        assert_eq!(guy.last.map(|(_, a)| a), Some(angle), "guy {g}: the snap");
    }
}

/// **An upgrade clears the old disc around each crew figure it kills**
/// (item 1472, `docs/AI.md` §120). `Unit::set_type`'s second kill loop calls
/// `Objects::kill_guy` on every figure past the old `squad_size`, and
/// `kill_guy` clears `radius[coll_size]` — by the **old** type — around the
/// figure's own cell. Great Sahara at Toughest's Trebuchet `1/84` (size 3,
/// trackless crew) became a Bombard (size 2) on 11833, and this crate left
/// the old block's outer ring set for 700 frames: the original's live block
/// on 12541 held none of it, so its `1/109` found `1/101` on the cell this
/// crate's sweep passed over.
#[test]
fn an_upgrade_clears_its_old_disc_around_the_crew_it_kills() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let medieval = tree.add(TypeDef::age("Medieval Age", 0));
    let works = tree.add(TypeDef::building("Siege Factory"));
    let old_t = tree.add(TypeDef::unit("Trebuchet", free).at(works));
    let new_t = tree.add(
        TypeDef::unit("Bombard", UnitTraits::default())
            .at(works)
            .from(old_t)
            .needs(0, medieval),
    );
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let mut old = UnitType {
        tree: Some(old_t),
        ..citizen_type()
    };
    old.combat.crew_size = 3;
    old.combat.block_radius = 3 * 48;
    let mut new = UnitType {
        tree: Some(new_t),
        ..citizen_type()
    };
    new.combat.crew_size = 3;
    new.combat.block_radius = 2 * 48;
    let old = sim.add_unit_type(old);
    let new = sim.add_unit_type(new);
    let a = sim.init_unit(0, old, centre_of(Cell::new(5, 0)));
    let c = crate::movement::collide::ucell(sim.units[a].pos);
    assert!(
        sim.movement.coll.get(c.x + 3, c.y),
        "the size-3 block stands"
    );
    assert!(sim.movement.coll.get(c.x + 2, c.y), "and its inner cells");

    sim.gain_tech(0, new_t);

    assert_eq!(sim.units[a].ty, Some(new), "converted");
    assert!(
        !sim.movement.coll.get(c.x + 3, c.y),
        "the old block's outer ring is not left behind"
    );
    assert!(
        !sim.movement.coll.get(c.x, c.y),
        "the clear is the whole old disc, until the repaint"
    );
}

/// **A turn still turning is not idled** (item 1338, `docs/ANIM.md` §4):
/// `Guy::set_anim`'s early return for an idle request on slot `0x15` or
/// `0x16` while `des_angle != angle` — nothing, or a rewind once the turn
/// has run out. The trackless crew, whose pair `Guy::do_turn` writes
/// equal, is not spared. Great Sahara at Toughest's Trebuchet rolls its
/// crew and not its guy 0 on every frame 9756..9763.
#[test]
fn a_guy_still_turning_on_its_turn_slot_rolls_no_idle() {
    let mut sim = skirmish(0);
    let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
    ];
    let unit = sim.add_unit(u);
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    for g in &mut sim.units[unit].guys {
        g.anim = crate::units::anim::TURN_RIGHT;
        g.cur_time = 4;
        g.end_time = 30;
    }
    let draws = |sim: &mut Sim| {
        let before = sim.rng;
        let unit_guys = sim.units[unit].guys.len();
        sim.set_default_anim(unit);
        let mut r = before;
        (0..=unit_guys)
            .position(|_| {
                let hit = r == sim.rng;
                r.roll();
                hit
            })
            .expect("at most one draw a figure")
    };
    // Still turning: guy 0 is spared, its trackless crew rolls.
    sim.units[unit].movement.heading = movement::Angle(0);
    assert_ne!(
        sim.units[unit].movement.facing,
        sim.units[unit].movement.heading
    );
    assert_eq!(draws(&mut sim), 1, "the crew's roll alone");
    assert_eq!(
        (
            sim.units[unit].guys[0].anim,
            sim.units[unit].guys[0].cur_time
        ),
        (crate::units::anim::TURN_RIGHT, 4),
        "guy 0 plays on"
    );
    // Faced round: guy 0 rolls too.
    for g in &mut sim.units[unit].guys {
        g.anim = crate::units::anim::TURN_RIGHT;
        g.cur_time = 4;
        g.end_time = 30;
    }
    let f = sim.units[unit].movement.heading;
    sim.units[unit].movement.facing = f;
    assert_eq!(draws(&mut sim), 2, "both figures roll");
}

/// **Gaining a unit type converts the units of the line it replaces**
/// (`docs/TECH.md` §7's object half) — the pass that turns run53's three
/// Bowmen into Archers on frame 6736.
///
/// Three things at once: the `from` match and the `jump` chain both
/// convert; every figure of a converted unit pays a fresh
/// `Guy::init_real` draw and comes out with a zeroed clock; and the
/// damage carries across the swap onto the new type's hits.
#[test]
fn a_gained_unit_type_converts_the_line_below_it_and_carries_the_damage() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let jumpable = UnitTraits {
        jumpable: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let hoplites_t = tree.add(TypeDef::unit("Hoplites", free).at(barracks));
    let phalanx_t = tree.add(
        TypeDef::unit("Phalanx", jumpable)
            .at(barracks)
            .from(hoplites_t)
            .needs(0, classical),
    );
    tree.types[hoplites_t].jump = Some(phalanx_t);

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let hoplites = sim.add_unit_type(UnitType {
        tree: Some(hoplites_t),
        hits: 40,
        ..citizen_type()
    });
    let phalanx = sim.add_unit_type(UnitType {
        tree: Some(phalanx_t),
        hits: 60,
        ..citizen_type()
    });
    let a = sim.init_unit(0, hoplites, centre_of(Cell::new(3, 3)));
    let b = sim.init_unit(0, hoplites, centre_of(Cell::new(4, 3)));
    // One of them is hurt; the other is not.
    sim.units[b].health -= 9;
    let before = sim.roster.muster[0].by_type[hoplites];
    assert_eq!(sim.units[a].ty, Some(hoplites));

    sim.trace.trace_phases = true;
    sim.trace.phase_marks.clear();
    sim.gain_tech(0, phalanx_t);

    assert_eq!(sim.units[a].ty, Some(phalanx), "the `from` match converts");
    assert_eq!(sim.units[b].ty, Some(phalanx));
    assert_eq!(
        sim.units[a].max_health, 60,
        "the new type's hits, not the old"
    );
    assert_eq!(sim.units[a].health, 60, "undamaged stays undamaged");
    assert_eq!(sim.units[b].health, 51, "and nine points of damage carry");
    // The counters moved from one type to the other.
    assert_eq!(sim.roster.muster[0].by_type[hoplites], before - 2);
    assert_eq!(sim.roster.muster[0].by_type[phalanx], 2);
    // One `Guy::init_real` draw per figure of each converted unit, and the
    // clock is back to zero so the next `inc_time` wraps.
    let figures: usize = [a, b].iter().map(|&u| sim.units[u].guys.len()).sum();
    assert!(figures >= 2);
    assert_eq!(
        sim.trace
            .phase_marks
            .iter()
            .filter(|(l, _)| l == crate::units::anim::SITE_INIT_REAL)
            .count(),
        figures,
        "one variant roll per figure, and nothing else drew"
    );
    assert_eq!(
        sim.trace.phase_marks.len(),
        figures,
        "the conversion pass spends no other draw"
    );
    assert!(sim.units[a].guys.iter().all(|g| g.end_time == 0));
}

/// **`gain_tech`'s queue loop** (`docs/TECH.md` "The queue loop";
/// `docs/GOLDEN.md` §36, run300's 922): a gained unit type re-targets every
/// queued entry of its line in place — the type written, the progress and
/// the recorded price kept, nothing paid or refunded — and leaves an entry
/// of itself and one outside the line. A match by `from` moves the queued
/// count from the old type to the new; a match by the `jump` chain
/// decrements the new type instead, the original's overwritten register.
#[test]
fn a_gained_unit_type_retargets_the_queued_entries_of_its_line() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let jumpable = UnitTraits {
        jumpable: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let barracks_t = tree.add(TypeDef::building("Barracks"));
    let slingers_t = tree.add(TypeDef::unit("Slingers", free).at(barracks_t));
    let javelins_t = tree.add(
        TypeDef::unit("Javelineers", jumpable)
            .at(barracks_t)
            .from(slingers_t),
    );
    let elite_t = tree.add(
        TypeDef::unit("Elite Javelineers", jumpable)
            .at(barracks_t)
            .from(javelins_t),
    );
    let bowmen_t = tree.add(TypeDef::unit("Bowmen", free).at(barracks_t));
    tree.types[slingers_t].jump = Some(javelins_t);
    tree.types[javelins_t].jump = Some(elite_t);

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let rec = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            tree: Some(t),
            ..citizen_type()
        })
    };
    let slingers = rec(&mut sim, slingers_t);
    let javelins = rec(&mut sim, javelins_t);
    let elite = rec(&mut sim, elite_t);
    let bowmen = rec(&mut sim, bowmen_t);
    let barracks = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 3,
        y_size: 3,
        hits: 400,
        ..crate::cities::build::BuildType::default()
    });
    let b = sim.init_build(0, barracks, Pos::new(8 * 192, 8 * 192), false);
    sim.activate(b, false, false);
    let mut paid = [0; economy::RESOURCES];
    paid[economy::Resource::Food.index()] = 46;
    paid[economy::Resource::Timber.index()] = 46;
    for ty in [javelins, slingers, bowmen] {
        sim.buildings[b].queue.push(ty, &paid);
        sim.roster.muster[0].queued_by_type[ty] += 1;
    }
    sim.buildings[b].queue.items[1].job_counter = 3_000;
    let bucket = sim.economy.ledgers[0].bucket;

    sim.gain_tech(0, javelins_t);

    let q = &sim.buildings[b].queue.items;
    assert_eq!(q[0].ty, javelins, "an entry of the type itself is left");
    assert_eq!(q[1].ty, javelins, "the old type's entry is re-targeted");
    assert_eq!(q[1].job_counter, 3_000, "its progress kept");
    assert_eq!(q[1].cost[..2], [46, 46], "its recorded price kept");
    assert_eq!(q[2].ty, bowmen, "outside the line: left");
    assert_eq!(
        sim.economy.ledgers[0].bucket, bucket,
        "nothing paid or refunded"
    );
    assert_eq!(sim.roster.muster[0].queued_by_type[slingers], 0);
    assert_eq!(sim.roster.muster[0].queued_by_type[javelins], 2);

    // A match by the `jump` chain: a Slingers entry when Elite Javelineers
    // arrive. The decrement names the walker — the new type — so the
    // Slingers' count is left where it was.
    sim.buildings[b].queue.push(slingers, &paid);
    sim.roster.muster[0].queued_by_type[slingers] += 1;
    sim.gain_tech(0, elite_t);
    let q = &sim.buildings[b].queue.items;
    assert!(q.iter().filter(|i| i.ty != bowmen).all(|i| i.ty == elite));
    assert_eq!(
        sim.roster.muster[0].queued_by_type[slingers], 1,
        "the jump match decrements the new type, not the entry's"
    );
    assert_eq!(
        sim.roster.muster[0].queued_by_type[elite], 2,
        "the two Javelineers by `from`, and the jump match's -1 and +1 both on itself"
    );
    assert_eq!(sim.roster.muster[0].queued_by_type[javelins], 0);
}

/// **A research's finish gains before it unqueues** (`docs/TECH.md`, "The
/// queue loop"): `Build::do_queue@0061e410` calls `Build::finished`, and so
/// `gain_tech`, before `Build::unqueue`. So when the Elite Javelineers
/// research finishes with a Slingers entry behind it, the re-target's
/// `track_queued(elite, −1)` still finds the research's own count and takes
/// it, its `+1` puts it back, and the unqueue takes it off: Elite
/// Javelineers' count ends at **0** with the re-targeted entry in the queue,
/// and the Slingers keep theirs. run462's block 10178 holds the same shape
/// on who=1's Hoplites → Pikemen line (`num_queued[84]` 0, `1/2020`
/// holding a Pikemen entry).
/// Unqueued first, the guarded `−1` finds nothing and the count ends at 1.
/// And every decrement is guarded: a cancel of that entry leaves 0, not −1.
#[test]
fn a_unit_research_gains_before_it_unqueues_and_no_count_goes_below_zero() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let jumpable = UnitTraits {
        jumpable: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let barracks_t = tree.add(TypeDef::building("Barracks"));
    let slingers_t = tree.add(TypeDef::unit("Slingers", free).at(barracks_t));
    let javelins_t = tree.add(
        TypeDef::unit("Javelineers", jumpable)
            .at(barracks_t)
            .from(slingers_t),
    );
    let elite_t = tree.add(
        TypeDef::unit("Elite Javelineers", jumpable)
            .at(barracks_t)
            .from(javelins_t),
    );
    tree.types[slingers_t].jump = Some(javelins_t);
    tree.types[javelins_t].jump = Some(elite_t);

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    // One production group, so the group tally (`barracks_queued`) moves
    // beside the type's count.
    let rec = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            tree: Some(t),
            group: Some(0),
            ..citizen_type()
        })
    };
    let slingers = rec(&mut sim, slingers_t);
    let _javelins = rec(&mut sim, javelins_t);
    let elite = rec(&mut sim, elite_t);
    let barracks = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 3,
        y_size: 3,
        hits: 400,
        ..crate::cities::build::BuildType::default()
    });
    let b = sim.init_build(0, barracks, Pos::new(8 * 192, 8 * 192), false);
    sim.activate(b, false, false);
    let mut paid = [0; economy::RESOURCES];
    paid[economy::Resource::Food.index()] = 46;
    for ty in [elite, slingers] {
        sim.buildings[b].queue.push(ty, &paid);
        sim.roster.muster[0].queued_by_type[ty] += 1;
        sim.track_queued_for_test(0, ty, 1);
    }
    sim.roster.muster[0].researched[elite] = false;

    let mut guard = 0;
    while !matches!(sim.advance_slot(b, 0), Advanced::Researched) {
        guard += 1;
        assert!(guard < 100_000, "the research finishes");
    }

    let q = &sim.buildings[b].queue.items;
    assert_eq!(q.len(), 1, "the research entry is gone");
    assert_eq!(q[0].ty, elite, "the Slingers entry is re-targeted");
    assert_eq!(
        sim.roster.muster[0].queued_by_type[elite], 0,
        "the gain's -1 took the research's own count before the unqueue"
    );
    assert_eq!(
        sim.roster.muster[0].queued_by_type[slingers], 1,
        "the jump match leaves the Slingers' count one high"
    );
    assert_eq!(
        sim.roster.muster[0].queued_by_group[0], 1,
        "the group: two queued, the gain's -1 and +1, the unqueue's -1"
    );

    sim.cancel(b, 0).expect("the entry is there");
    assert_eq!(
        sim.roster.muster[0].queued_by_type[elite], 0,
        "an unqueue never takes a count below zero"
    );
    assert_eq!(
        sim.roster.muster[0].queued_by_group[0], 0,
        "the group's tally: 1 → 0"
    );
    sim.untrack_queued(0, elite);
    assert_eq!(
        sim.roster.muster[0].queued_by_group[0], 0,
        "nor the group's: `barracks_queued` comes off only when it is not zero"
    );
}

#[test]
fn the_tree_gates_the_queue_and_research_cascades_through_it() {
    // `docs/TECH.md`, end to end: a tree with Classical (two library techs'
    // quota away), a Barracks, and the Hoplites → Phalanx line; the unit
    // types joined to it through `UnitType::tree`. The free Hoplites are a
    // train job from frame 0; the Phalanx is refused before the price until
    // Classical arrives, then researched, and its completion goes through
    // `gain_tech` — which owns and obsoletes the Hoplites in one move — while
    // the Military epoch on the way moved the population cap.
    use crate::tech::{Gained, Kind, Line, TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let jumpable = UnitTraits {
        jumpable: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let written_word = tree.add(TypeDef::epoch("Written Word", Line::Science, 0));
    let art_of_war = tree.add(TypeDef::epoch("The Art of War", Line::Military, 0));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let hoplites_t = tree.add(TypeDef::unit("Hoplites", free).at(barracks));
    let phalanx_t = tree.add(
        TypeDef::unit("Phalanx", jumpable)
            .at(barracks)
            .from(hoplites_t)
            .needs(0, classical),
    );
    tree.types[hoplites_t].jump = Some(phalanx_t);
    assert!(matches!(tree.kind(barracks), Kind::Building { .. }));

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let hoplites = sim.add_unit_type(UnitType {
        tree: Some(hoplites_t),
        ..citizen_type()
    });
    let phalanx = sim.add_unit_type(UnitType {
        tree: Some(phalanx_t),
        ..citizen_type()
    });
    let hall = sim.add_building(0, centre_of(Cell::new(2, 0)), 8);

    // The free unit is owned from the start; the upgrade is not for sale.
    assert!(sim.roster.muster[0].researched[hoplites]);
    assert!(!sim.roster.muster[0].researched[phalanx]);
    assert_eq!(
        sim.queue_up(hall, phalanx),
        Err(crate::cities::production::QueueFail::CantTrain)
    );
    let cap_before = sim.roster.muster[0].cap;

    // Two library techs, then the age. The Military one moves the cap.
    sim.gain_tech(0, written_word);
    let events = sim.gain_tech(0, art_of_war);
    assert!(events.contains(&Gained::MilitaryEpoch));
    assert_eq!(sim.roster.muster[0].military_level, 1);
    assert!(
        sim.roster.muster[0].cap > cap_before,
        "POP_CAP[1] > POP_CAP[0]"
    );
    assert_eq!(sim.type_avail(0, phalanx_t), tech::NOT_AVAILABLE);
    let events = sim.gain_tech(0, classical);
    assert_eq!(events, vec![Gained::Type(classical)]);
    assert_eq!(sim.tech[0].ages, 1);
    assert_eq!(sim.type_avail(0, phalanx_t), tech::RESEARCHABLE);

    // Now it queues, and completes as research: no unit, the bit, and the
    // Hoplites owned-and-obsolete behind it.
    sim.queue_up(hall, phalanx).expect("researchable");
    assert_eq!(sim.tech[0].queued[phalanx_t], 1);
    let mut frames = 0;
    while !sim.roster.muster[0].researched[phalanx] {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    assert!(sim.units.is_empty());
    assert_eq!(sim.tech[0].queued[phalanx_t], 0);
    assert!(sim.tech[0].tech[phalanx_t]);
    assert!(sim.tech[0].obs[hoplites_t]);
    assert_eq!(sim.type_avail(0, phalanx_t), tech::AVAILABLE);
    assert_eq!(
        sim.type_avail(0, hoplites_t),
        tech::NOT_AVAILABLE,
        "obsolete"
    );
    assert_eq!(
        sim.queue_up(hall, hoplites),
        Err(crate::cities::production::QueueFail::CantTrain)
    );
    // The second Phalanx is a train job.
    sim.queue_up(hall, phalanx).expect("owned");
    let mut frames = 0;
    while sim.units.is_empty() {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    assert_eq!(sim.roster.muster[0].by_type[phalanx], 1);
}

/// **A spent nuke makes the next missile dearer, and Uranium cheaper**
/// (`LeaderData::get_support_count@006da110`, `TypeData::get_cost@00664090`
/// `:416`–`420` and `:546`, `docs/AI.md` §167). The ICBM (`0x13c`, `FROM` the
/// Nuclear Missile `0x13b`) counts `nukes_used` once as the support count
/// names its index and once as a type of the nuke's line; the rare's 5 % comes
/// off the scaled base before the ramp. Great Sahara's Persians price their
/// second ICBM at 927/1069 on frame 2183 for both.
///
/// Made to fail once with each arm removed.
#[test]
fn a_spent_nuke_ramps_the_next_missile_and_uranium_takes_five_percent_off() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};
    let mut tree = TechTree::new();
    let barracks = tree.add(TypeDef::building("Silo"));
    let mut ids = Vec::new();
    while tree.types.len() <= 0x13c {
        ids.push(tree.add(TypeDef::unit("filler", UnitTraits::default()).at(barracks)));
    }
    tree.types[0x13c].from = Some(0x13b);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let (kn, oil) = (economy::Resource::Knowledge, economy::Resource::Oil);
    let icbm = sim.add_unit_type(UnitType {
        tree: Some(0x13c),
        price: crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::Military,
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(kn, 75)
                .with_base(oil, 90)
                .with_support(oil, 75)
                .with_support(kn, 75)
        },
        ..citizen_type()
    });
    let at = |sim: &Sim, uranium: i32| {
        let m = crate::economy::cost::Modifiers {
            uranium,
            ..crate::economy::cost::Modifiers::default()
        };
        let p = sim.price_with(0, icbm, &m);
        (p[kn.index()], p[oil.index()])
    };
    assert_eq!(at(&sim, 0), (750, 900), "no nuke spent, nothing queued");
    sim.combat.nukes.used = vec![1, 0];
    assert_eq!(
        at(&sim, 0),
        (750 + 150, 900 + 150),
        "one spent nuke counts twice for the ICBM"
    );
    assert_eq!(sim.uranium_discount(0, icbm), 0, "without the rare");
    sim.economy.ledgers[0].rare |= 1 << (economy::URANIUM - economy::BASE_RARE);
    assert_eq!(sim.uranium_discount(0, icbm), 5);
    // `(100 − 5) × 750 / 100 = 712`, then the ramp's 150; 855 + 150 on oil.
    assert_eq!(at(&sim, 5), (712 + 150, 855 + 150));
}

#[test]
fn a_military_unit_is_priced_by_its_research_until_owned_then_at_the_military_discount() {
    // `docs/AI.md` §56, on Great Lakes' own numbers: the Phalanx whose
    // research the original queues at `1/2016` on 11582 for 90 food and 54
    // metal. Both lines cost 5f/3m, `RESEARCH_PREMIUM_COST` is 2, and the
    // leader is two Military levels up. The Phalanx needs the Classical Age
    // and the line's first library tech, so its own level is **1**; the
    // Hoplites need neither, level 0, which the train arm floors at 1.
    use crate::tech::{Line, TechTree, TypeDef, UnitTraits};

    let free = UnitTraits {
        free: true,
        ..UnitTraits::default()
    };
    let jumpable = UnitTraits {
        jumpable: true,
        ..UnitTraits::default()
    };
    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let art_of_war = tree.add(TypeDef::epoch("The Art of War", Line::Military, 0));
    let conscription = tree.add(TypeDef::epoch("Conscription", Line::Military, 1));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let hoplites_t = tree.add(TypeDef::unit("Hoplites", free).at(barracks));
    let phalanx_t = tree.add(
        TypeDef::unit("Phalanx", jumpable)
            .at(barracks)
            .from(hoplites_t)
            .needs(0, classical)
            .needs(1, art_of_war),
    );
    tree.types[hoplites_t].jump = Some(phalanx_t);
    assert_eq!(tree.military_level_of(phalanx_t), 1);
    assert_eq!(tree.military_level_of(hoplites_t), 0);

    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let line = |t, metal| UnitType {
        tree: Some(t),
        price: crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::Military,
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, 5)
                .with_base(economy::Resource::Metal, metal)
                .with_support(economy::Resource::Food, 1)
                .with_support(economy::Resource::Metal, 1)
        },
        cols: crate::ai::ai_load::UnitCols {
            role: crate::ai::ai_load::role::ROLE_MILITARY,
            research_premium_cost: 512,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..citizen_type()
    };
    let hoplites = sim.add_unit_type(line(hoplites_t, 3));
    let phalanx = sim.add_unit_type(line(phalanx_t, 3));
    let (food, metal) = (
        economy::Resource::Food.index(),
        economy::Resource::Metal.index(),
    );
    let pair = |p: [i32; economy::RESOURCES]| (p[food], p[metal]);

    // Military level 0: no discount on either arm, and the research is
    // twice one unit.
    assert_eq!(pair(sim.price_of(0, phalanx)), (100, 60));
    assert_eq!(pair(sim.price_of(0, hoplites)), (50, 30));
    sim.gain_tech(0, classical);
    sim.gain_tech(0, art_of_war);
    sim.gain_tech(0, conscription);
    assert_eq!(sim.tech[0].epoch[Line::Military.index()], 2);
    // Two levels up: the research 10% off (2 − 1), the Hoplites 5% (2 − 1).
    assert_eq!(pair(sim.price_of(0, phalanx)), (90, 54));
    assert_eq!(pair(sim.price_of(0, hoplites)), (47, 28));
    // Owned, the Phalanx is a train job at the unit discount: the base,
    // no ramp yet, less 5%.
    sim.tech[0].tech[phalanx_t] = true;
    assert_eq!(pair(sim.price_of(0, phalanx)), (47, 28));
    // A Military level the unit is not below costs nothing extra: the
    // discount never runs the other way.
    sim.tech[0].epoch[Line::Military.index()] = 0;
    assert_eq!(pair(sim.price_of(0, phalanx)), (50, 30));
}

#[test]
fn a_spy_costs_half_under_the_spies_and_generals_bonus() {
    // `get_cost@00664090:336`–`343`: a Spy (`TypeIndex 0x3a`) or a General
    // (`0x36`) takes `SPY_GENERAL_COST` (a half) off while the leader holds
    // `SPIES_GENERALS_CHEAPER`'s prerequisite — Strategy, `TECHBONUSES` row
    // 88. Great Sahara's Spy at `1/2030` queues at 25/25 on 1983, 50/50
    // before item 1583 (`docs/AI.md` §158). Made to fail with the arm
    // dropped (50 throughout) and with the gate read as always held.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let strategy = tree.add(TypeDef::epoch("Strategy", crate::tech::Line::Science, 0));
    while tree.types.len() < 0x3a {
        tree.add(TypeDef::building("pad"));
    }
    let spy_t = tree.add(TypeDef::unit("Spy", UnitTraits::default()));
    assert_eq!(spy_t, 0x3a);
    tree.roles.spy_general_cheaper_preq = Some(strategy);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let spy = sim.add_unit_type(UnitType {
        tree: Some(spy_t),
        price: crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::OtherCivilian,
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Wealth, 5)
        },
        ..citizen_type()
    });
    sim.tech[0].tech[spy_t] = true;
    sim.tech[1].tech[spy_t] = true;
    sim.tech[0].tech[strategy] = false;
    let wealth = economy::Resource::Wealth.index();
    assert_eq!(sim.price_of(0, spy)[wealth], 50, "no Strategy yet");
    sim.tech[0].tech[strategy] = true;
    assert_eq!(sim.price_of(0, spy)[wealth], 25, "Strategy: a half");
    // The player without it still pays the whole of it.
    assert_eq!(sim.price_of(1, spy)[wealth], 50);
}

#[test]
fn a_spy_trains_in_half_the_time_under_the_created_faster_bonus() {
    // `ObjectData::train_time@006508c0:271`–`283`: a Spy or a General under
    // `SPIES_GENERALS_CREATED_FASTER` (Tactics, `TECHBONUSES` row 87) takes
    // half. Great Sahara's Spy at `1/2030` is born on 2077 in the original
    // and ours finished it later (item 1584, `docs/AI.md` §159). Made to
    // fail with the arm dropped and with the gate read as always held.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let tactics = tree.add(TypeDef::epoch("Tactics", crate::tech::Line::Science, 0));
    while tree.types.len() < 0x3a {
        tree.add(TypeDef::building("pad"));
    }
    let spy_t = tree.add(TypeDef::unit("Spy", UnitTraits::default()));
    let citizen_t = tree.add(TypeDef::unit("Citizen", UnitTraits::default()));
    tree.roles.spy_general_faster_preq = Some(tactics);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let spy = sim.add_unit_type(UnitType {
        tree: Some(spy_t),
        ..citizen_type()
    });
    let citizen = sim.add_unit_type(UnitType {
        tree: Some(citizen_t),
        ..citizen_type()
    });
    sim.tech[0].tech[tactics] = false;
    let half = |s: &Sim, ty| {
        s.train_tail(0, ty)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Ratio(1, 2)))
    };
    assert!(!half(&sim, spy), "no Tactics yet");
    sim.tech[0].tech[tactics] = true;
    assert!(half(&sim, spy), "Tactics: a half");
    assert!(!half(&sim, citizen), "a Citizen is not a Spy");
}

#[test]
fn a_chinese_citizen_trains_at_once() {
    // `ObjectData::train_time@006508c0`'s arm 0xe (item 3092): a Chinese
    // leader's Citizen (unit type 0 or 1) takes `CHINESE_CITIZEN_CREATION`
    // off and, under `CHINESE_CITIZEN_INSTANT`, the function returns 1 with
    // the rest of the tail unapplied.
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    assert!(citizen < 2, "the Citizen's own slot");
    let _second = sim.add_unit_type(citizen_type());
    let other = sim.add_unit_type(citizen_type());
    assert!(other >= 2);
    let instant = |s: &Sim, ty| {
        s.train_tail(0, ty)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Scale(0)))
    };
    assert!(!instant(&sim, citizen), "not Chinese");
    sim.cities.nation[0].chinese = true;
    assert!(instant(&sim, citizen), "Chinese: a Citizen is instant");
    assert!(
        !instant(&sim, other),
        "only a Citizen, a merchant, a caravan"
    );
    sim.tables.tuning.chinese_citizen_instant = 0;
    assert!(
        sim.train_tail(0, citizen)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Faster(100))),
        "without the instant flag: the creation percentage"
    );
}

#[test]
fn a_citizen_trains_faster_for_a_player_holding_wool() {
    // `ObjectData::train_time@006508c0`'s wool arm: a Citizen (unit type 0
    // or 1) of a player whose `rare` mask holds Wool takes
    // `WOOL_CITIZENS_SPEED` percent off, after the speed-upgrade step.
    // Great Sahara's Persian peasant at `1/2031` ends at 9473 in the
    // original where ours ended at 12600 (item 1697, `docs/AI.md` §184).
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    assert!(citizen < 2, "the Citizen's own slot");
    let wool = |s: &Sim| {
        s.train_tail(0, citizen)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Faster(33)))
    };
    assert!(!wool(&sim), "no Wool yet");
    sim.economy.ledgers[0].rare |= 1 << (economy::WOOL - economy::BASE_RARE);
    assert!(wool(&sim), "Wool: a third faster");
    let _second = sim.add_unit_type(citizen_type());
    let other = sim.add_unit_type(citizen_type());
    assert!(other >= 2);
    assert!(
        !sim.train_tail(0, other)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Faster(33))),
        "only a Citizen"
    );
}

#[test]
fn a_barracks_stable_or_dock_unit_trains_faster_for_a_player_holding_cotton() {
    // `ObjectData::train_time@006508c0:268`–`273`: a unit whose trainer
    // (`TypeData +0x40`) is, by equality, the Barracks, the Stable or the
    // Dock (0x1ab, 0x1ac, 0x1b0) takes `COTTON_CREATION_SPEED` percent off
    // when its player holds Cotton. The battery's Iroquois Barracks
    // `1/2016` finishes its Javelineers on 8415, the frame who=1 gains
    // Cotton (item 3248, `docs/AI.md` §256).
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ab {
        tree.add(TypeDef::building("pad"));
    }
    let barracks = tree.add(TypeDef::building("Barracks"));
    let stable = tree.add(TypeDef::building("Stable"));
    let stable2 = tree.add(TypeDef::building("Stable II"));
    while tree.types.len() < 0x1b0 {
        tree.add(TypeDef::building("pad"));
    }
    let dock = tree.add(TypeDef::building("Dock"));
    assert_eq!(
        (barracks, stable, stable2, dock),
        (0x1ab, 0x1ac, 0x1ad, 0x1b0)
    );
    let at =
        |tree: &mut TechTree, name, w| tree.add(TypeDef::unit(name, UnitTraits::default()).at(w));
    let jav_t = at(&mut tree, "Javelineers", barracks);
    let horse_t = at(&mut tree, "Light Cavalry", stable);
    let ship_t = at(&mut tree, "Galley", dock);
    let other_t = at(&mut tree, "Hussar", stable2);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let typ = |t| UnitType {
        tree: Some(t),
        ..citizen_type()
    };
    let _first = sim.add_unit_type(citizen_type());
    let _second = sim.add_unit_type(citizen_type());
    let jav = sim.add_unit_type(typ(jav_t));
    let horse = sim.add_unit_type(typ(horse_t));
    let ship = sim.add_unit_type(typ(ship_t));
    let other = sim.add_unit_type(typ(other_t));
    let cotton = |s: &Sim, ty| {
        s.train_tail(0, ty)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Faster(25)))
    };
    for ty in [jav, horse, ship, other] {
        assert!(!cotton(&sim, ty), "no Cotton yet");
    }
    sim.economy.ledgers[0].rare |= 1 << (economy::COTTON - economy::BASE_RARE);
    assert!(cotton(&sim, jav), "Cotton: a Barracks unit");
    assert!(cotton(&sim, horse), "Cotton: a Stable unit");
    assert!(cotton(&sim, ship), "Cotton: a Dock unit");
    assert!(!cotton(&sim, other), "by equality, never by lineage");
    assert!(!cotton(&sim, 0), "a Citizen has no such trainer");
    assert_eq!(
        crate::cities::production::adjusted(18750, &sim.train_tail(0, jav)),
        15000,
        "run940's Javelineers: 18750 × 100 / 125"
    );
}

#[test]
fn a_mongol_attacker_from_the_stable_trains_faster() {
    // `ObjectData::train_time@006508c0:109`–`117`: a Mongol leader's unit
    // with an attack whose trainer is of the Stable line takes
    // `MONGOL_STABLE_SPEED` percent off. East Indies' Mongol AI's first
    // Stable unit at `1/2024` ends on 1354 in the original where ours ran a
    // tick over (item 1744, `docs/AI.md` §193). Made to fail with the arm
    // dropped, with the Mongol gate always held and with the attack gate
    // dropped.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ac {
        tree.add(TypeDef::building("pad"));
    }
    let stable = tree.add(TypeDef::building("Stable"));
    assert_eq!(stable, 0x1ac);
    let mut rider = TypeDef::unit("Rider", UnitTraits::default());
    rider.where_ = Some(stable);
    let rider_t = tree.add(rider);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let mut rider_ty = citizen_type();
    rider_ty.tree = Some(rider_t);
    rider_ty.combat.attack = 40;
    let rider = sim.add_unit_type(rider_ty);
    let mut peaceful_ty = citizen_type();
    peaceful_ty.tree = Some(rider_t);
    let peaceful = sim.add_unit_type(peaceful_ty);
    let faster = |s: &Sim, ty| {
        s.train_tail(0, ty)
            .iter()
            .any(|a| matches!(a, crate::cities::production::Adjust::Faster(20)))
    };
    assert!(!faster(&sim, rider), "not a Mongol");
    sim.cities.nation[0].mongols = true;
    assert!(faster(&sim, rider), "a Mongol's Stable attacker");
    assert!(!faster(&sim, peaceful), "no attack, no bonus");
}

#[test]
fn a_mongol_stable_unit_costs_a_tenth_less_before_the_ramp() {
    // `TypeData::get_cost@00664090:216`–`222`, the pre-ramp tail right
    // after the Salt arm: a Mongol leader (`has_tribe_bonus(0x11)`)'s unit
    // whose trainer (`+0x40`) is of the Stable line (`is(0x1ac, 0)`) takes
    // `MONGOL_STABLE_COST`, 10, off the scaled base — with no attack test,
    // unlike `train_time`'s arm. run1198b's Mongol Light Horse at `1/2017`
    // on block 8586 are 110/82 in the original and were 116/86 here, the
    // undiscounted 60/40 plus the same ramp (item 4159r12b). Made to fail
    // with the arm dropped, and with the Stable test dropped.
    use crate::economy::Resource;
    use crate::economy::cost::{Kind, Price};
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ab {
        tree.add(TypeDef::building("pad"));
    }
    let barracks = tree.add(TypeDef::building("Barracks"));
    let stable = tree.add(TypeDef::building("Stable"));
    assert_eq!((barracks, stable), (0x1ab, 0x1ac));
    let mut rider = TypeDef::unit("Rider", UnitTraits::default());
    rider.where_ = Some(stable);
    let rider_t = tree.add(rider);
    let mut foot = TypeDef::unit("Foot", UnitTraits::default());
    foot.where_ = Some(barracks);
    let foot_t = tree.add(foot);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let price = Price {
        kind: Kind::Unit,
        ..Price::free()
            .with_base(Resource::Food, 6)
            .with_base(Resource::Timber, 4)
    };
    let mut ty = |t, attack| {
        let mut u = citizen_type();
        u.tree = Some(t);
        u.combat.attack = attack;
        u.price = price.clone();
        sim.add_unit_type(u)
    };
    let (rider, caravan, footman) = (ty(rider_t, 40), ty(rider_t, 0), ty(foot_t, 40));
    let food_timber = |s: &Sim, ty| {
        let p = s.price_of(0, ty);
        [p[Resource::Food.index()], p[Resource::Timber.index()]]
    };
    assert_eq!(food_timber(&sim, rider), [60, 40], "not a Mongol");
    sim.cities.nation[0].mongols = true;
    assert_eq!(food_timber(&sim, rider), [54, 36], "a Mongol's Stable unit");
    assert_eq!(
        food_timber(&sim, caravan),
        [54, 36],
        "no attack test on the cost"
    );
    assert_eq!(
        food_timber(&sim, footman),
        [60, 40],
        "the Barracks is not the Stable line"
    );
}

#[test]
fn a_government_speeds_its_trainer_lines_by_equality() {
    // `ObjectData::train_time@006508c0`'s two government arms, after the
    // wool arm: a Stable's unit under `MONARCHY_1` takes
    // `MONARCHY_UNIT_PROD`; a Siege Factory's, an Airbase's or a Dock's
    // under `SOCIALISM_1` takes `SOCIALISM_UNIT_BONUS`. The trainer is
    // tested by equality — the Auto Plant and the Factory are not on the
    // lists. The successor pair's Airbase `1/2010`'s MiG target falls
    // 27900 -> 22320 on 4782, the frame Socialism is researched (item 2293,
    // `docs/AI.md` §217).
    use crate::tech::{Preq, TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let monarchy = tree.add(TypeDef::epoch("Monarchy", crate::tech::Line::Civic, 0));
    let socialism = tree.add(TypeDef::epoch("Socialism", crate::tech::Line::Civic, 0));
    while tree.types.len() < 0x1ac {
        tree.add(TypeDef::building("pad"));
    }
    let stable = tree.add(TypeDef::building("Stable"));
    let auto_plant = tree.add(TypeDef::building("Auto Plant"));
    let siege = tree.add(TypeDef::building("Siege Factory"));
    let factory = tree.add(TypeDef::building("Factory"));
    assert_eq!((stable, factory), (0x1ac, 0x1af));
    while tree.types.len() < 0x1bf {
        tree.add(TypeDef::building("pad"));
    }
    let airbase = tree.add(TypeDef::building("Airbase"));
    assert_eq!(airbase, 0x1bf);
    let mut units = Vec::new();
    for at in [stable, auto_plant, siege, factory, airbase] {
        let mut u = TypeDef::unit("Unit", UnitTraits::default());
        u.where_ = Some(at);
        units.push(tree.add(u));
    }
    tree.roles.monarchy_preqs = [Some([Preq::Of(monarchy), Preq::None, Preq::None]), None];
    tree.roles.socialism_preqs = Some([Preq::Of(socialism), Preq::None, Preq::None]);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let tys: Vec<usize> = units
        .iter()
        .map(|&t| {
            sim.add_unit_type(UnitType {
                tree: Some(t),
                ..citizen_type()
            })
        })
        .collect();
    let faster = |s: &Sim| -> Vec<bool> {
        tys.iter()
            .map(|&ty| {
                s.train_tail(0, ty)
                    .iter()
                    .any(|a| matches!(a, crate::cities::production::Adjust::Faster(25)))
            })
            .collect()
    };
    sim.tech[0].tech[monarchy] = false;
    sim.tech[0].tech[socialism] = false;
    assert_eq!(faster(&sim), [false; 5], "no government yet");
    sim.tech[0].tech[monarchy] = true;
    assert_eq!(
        faster(&sim),
        [true, false, false, false, false],
        "Monarchy: the Stable"
    );
    // `get_cost@00664090:657`–`665`, the same trainer by equality: the
    // Stable's unit takes `MONARCHY_UNIT_PROD` off its price under either
    // tier, and no other trainer does (item 2331, `docs/GOLDEN.md` §84).
    let cheaper = |s: &Sim| -> Vec<i32> {
        tys.iter()
            .map(|&ty| s.monarchy_cost_discount(0, ty))
            .collect()
    };
    assert_eq!(
        cheaper(&sim),
        [25, 0, 0, 0, 0],
        "Monarchy prices the Stable's unit"
    );
    sim.tech[0].tech[monarchy] = false;
    assert_eq!(cheaper(&sim), [0; 5], "no government, no price arm");
    sim.tech[0].tech[socialism] = true;
    assert_eq!(
        faster(&sim),
        [false, false, true, false, true],
        "Socialism: the Siege Factory and the Airbase, not the Factory"
    );
    // `get_cost@00664090:666`–`672`, the same three trainers by equality:
    // Socialism prices the Siege Factory's and the Airbase's units, and
    // the Factory's and the Auto Plant's take nothing (item 2357,
    // `docs/GOLDEN.md` §85).
    let socialist = |s: &Sim| -> Vec<i32> {
        tys.iter()
            .map(|&ty| s.socialism_cost_discount(0, ty))
            .collect()
    };
    assert_eq!(
        socialist(&sim),
        [0, 0, 25, 0, 25],
        "Socialism prices the Siege Factory's and the Airbase's units"
    );
    sim.tech[0].tech[socialism] = false;
    assert_eq!(socialist(&sim), [0; 5], "no government, no price arm");
}

#[test]
fn a_despot_s_barracks_unit_costs_less_to_train_and_to_research() {
    // `get_cost@00664090:382`–`404`, the shared pre-ramp tail: a unit whose
    // trainer is the Barracks (`+0x40 == 0x1ab`, by equality) takes the
    // highest held `DESPOTISM_MILITARY_CHEAPER` tier before the research
    // arm splits off, so the research is cheaper as well as the training.
    // run937's Iroquois Javelineers upgrade is 68/68 on block 7983 where the
    // list price is 80/80 (item 3242, `docs/AI.md` §255).
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let despotism = tree.add(TypeDef::epoch("Despotism", crate::tech::Line::Civic, 0));
    while tree.types.len() < 0x1ab {
        tree.add(TypeDef::building("pad"));
    }
    let barracks = tree.add(TypeDef::building("Barracks"));
    let stable = tree.add(TypeDef::building("Stable"));
    assert_eq!((barracks, stable), (0x1ab, 0x1ac));
    let jav_t = tree.add(TypeDef::unit("Javelineers", UnitTraits::default()).at(barracks));
    let horse_t = tree.add(TypeDef::unit("Light Cavalry", UnitTraits::default()).at(stable));
    tree.roles.despotism_preq = [Some(despotism), None, None];
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let typ = |t| UnitType {
        tree: Some(t),
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, 4)
                .with_base(economy::Resource::Timber, 4)
        },
        cols: crate::ai::ai_load::UnitCols {
            research_premium_cost: 512,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..citizen_type()
    };
    let jav = sim.add_unit_type(typ(jav_t));
    let horse = sim.add_unit_type(typ(horse_t));
    let (food, timber) = (
        economy::Resource::Food.index(),
        economy::Resource::Timber.index(),
    );
    let paid = |s: &Sim, ty| {
        let p = s.price_of(0, ty);
        (p[food], p[timber])
    };
    sim.tech[0].tech[despotism] = false;
    assert_eq!(sim.despotism_unit_discount(0, jav), 0, "no government yet");
    assert_eq!(paid(&sim, jav), (80, 80), "the research at list price");
    sim.tech[0].tech[despotism] = true;
    assert_eq!(sim.despotism_unit_discount(0, jav), 15);
    assert_eq!(
        sim.despotism_unit_discount(0, horse),
        0,
        "the Stable's unit"
    );
    assert_eq!(paid(&sim, jav), (68, 68), "run937's Javelineers upgrade");
    assert_eq!(paid(&sim, horse), (80, 80));
    // Owned, the same step on the train arm: 40 → 34.
    sim.tech[0].tech[jav_t] = true;
    assert_eq!(sim.research_modifiers(0, jav), None);
    assert_eq!(paid(&sim, jav), (34, 34));
}

#[test]
fn a_research_is_charged_for_the_army_it_refits() {
    // `get_cost:438`–`505`: researching a type charges for every unit of
    // its own `FROM` (and of any type whose `JUMP` chain reaches it), per
    // resource, `UNIT_COST_FACTOR × n × min(d, UNIT_REFIT_MAX_COST)` with
    // `d` the base's difference — halved where the old unit costs nothing.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let barracks = tree.add(TypeDef::building("Barracks"));
    let old_t = tree.add(TypeDef::unit("Spearmen", UnitTraits::default()).at(barracks));
    let new_t = tree.add(
        TypeDef::unit("Pikemen", UnitTraits::default())
            .at(barracks)
            .from(old_t),
    );
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let typ = |t, food, wealth| UnitType {
        tree: Some(t),
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, food)
                .with_base(economy::Resource::Wealth, wealth)
        },
        cols: crate::ai::ai_load::UnitCols {
            research_premium_cost: 512,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..citizen_type()
    };
    let old = sim.add_unit_type(typ(old_t, 4, 0));
    let new = sim.add_unit_type(typ(new_t, 6, 3));
    let (food, wealth) = (
        economy::Resource::Food.index(),
        economy::Resource::Wealth.index(),
    );
    // Nobody to refit: twice the base.
    let p = sim.price_of(0, new);
    assert_eq!((p[food], p[wealth]), (120, 60));
    // Three Spearmen and one ordered: food `d = 2`, wealth `d = 3 / 2 = 1`.
    sim.roster.muster[0].by_type[old] = 3;
    sim.roster.muster[0].queued_by_type[old] = 1;
    let p = sim.price_of(0, new);
    assert_eq!((p[food], p[wealth]), (120 + 10 * 4 * 2, 60 + 10 * 4));
    // The old line unowned is priced by its research — unless it carries
    // `h`, which `get_cost:425` sends to the train arm regardless.
    assert!(sim.research_modifiers(0, old).is_some());
    sim.tables.unit_types[old].cols.unit_flags = crate::ai::ai_load::uflags::NO_RESEARCH_PRICE;
    assert_eq!(sim.research_modifiers(0, old), None);
    // And owned, a train job whatever its flags.
    sim.tables.unit_types[old].cols.unit_flags = 0;
    sim.tech[0].tech[old_t] = true;
    assert_eq!(sim.research_modifiers(0, old), None);
}

#[test]
fn a_unit_trained_while_its_upgrade_is_queued_pays_the_upgrade_s_base() {
    // `get_cost:158`–`205` (`0066446d`..`006646cb`): an owned type is
    // charged, per resource, `max(0, p.base − base)` for every type `p`
    // with `num_queued[p] != 0` whose `FROM` is this type or which lies on
    // this type's `JUMP` chain — before the factor. run523's block 13383:
    // the Bombard's research queued, a Trebuchet costs 80 × 95/100 = 76.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let factory = tree.add(TypeDef::building("Siege Factory"));
    let cat_t = tree.add(TypeDef::unit("Catapult", UnitTraits::default()).at(factory));
    let treb_t = tree.add(
        TypeDef::unit("Trebuchet", UnitTraits::default())
            .at(factory)
            .from(cat_t),
    );
    let bomb_t = tree.add(
        TypeDef::unit("Bombard", UnitTraits::default())
            .at(factory)
            .from(treb_t),
    );
    tree.types[cat_t].jump = Some(treb_t);
    tree.types[treb_t].jump = Some(bomb_t);
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let typ = |t, food, wealth| UnitType {
        tree: Some(t),
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, food)
                .with_base(economy::Resource::Wealth, wealth)
        },
        ..citizen_type()
    };
    let cat = sim.add_unit_type(typ(cat_t, 7, 9));
    let treb = sim.add_unit_type(typ(treb_t, 7, 9));
    let bomb = sim.add_unit_type(typ(bomb_t, 8, 6));
    let (food, wealth) = (
        economy::Resource::Food.index(),
        economy::Resource::Wealth.index(),
    );
    let pair = |p: [i32; economy::RESOURCES]| (p[food], p[wealth]);
    sim.tech[0].tech[cat_t] = true;
    sim.tech[0].tech[treb_t] = true;
    assert_eq!(pair(sim.price_of(0, treb)), (70, 90), "nothing queued");
    // The Bombard's research queued: the Trebuchet, its `FROM`, pays the
    // Bombard's food, and its own wealth — the difference never runs
    // negative.
    sim.roster.muster[0].queued_by_type[bomb] = 1;
    assert_eq!(pair(sim.price_of(0, treb)), (80, 90), "the FROM arm");
    // The Catapult reaches the Bombard along its `JUMP` chain.
    assert_eq!(pair(sim.price_of(0, cat)), (80, 90), "the JUMP arm");
    // Unowned, the Trebuchet is a research and the loop never runs.
    sim.tech[0].tech[treb_t] = false;
    assert_eq!(sim.upgrade_bump(0, treb), [0; economy::RESOURCES]);
}

#[test]
fn wine_takes_a_fifth_off_a_research_and_nothing_off_a_train() {
    // `get_cost:427`–`428` (`00664edd`): the research arm takes
    // `WINE_UNIT_UPGRADES` off before the premium when `rare` holds Wine.
    // Great Sahara's own numbers (`docs/AI.md` §94): the AI's Militia
    // research at `1/2014` on run416's 12784, 8 food and 8 metal at the
    // unit factor with `RESEARCH_PREMIUM_COST` 1 — 80 each here until
    // Wine was carried, 64 each in the original.
    use crate::tech::{TechTree, TypeDef, UnitTraits};

    let mut tree = TechTree::new();
    let barracks = tree.add(TypeDef::building("Barracks"));
    let militia_t = tree.add(TypeDef::unit("Militia", UnitTraits::default()).at(barracks));
    let mut sim = skirmish(4);
    sim.set_tech_tree(tree);
    let militia = sim.add_unit_type(UnitType {
        tree: Some(militia_t),
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, 8)
                .with_base(economy::Resource::Metal, 8)
        },
        cols: crate::ai::ai_load::UnitCols {
            research_premium_cost: 256,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..citizen_type()
    });
    let (food, metal) = (
        economy::Resource::Food.index(),
        economy::Resource::Metal.index(),
    );
    let pair = |p: [i32; economy::RESOURCES]| (p[food], p[metal]);
    assert_eq!(pair(sim.price_of(0, militia)), (80, 80), "no Wine");
    sim.economy.ledgers[0].rare |= 1 << (economy::WINE - economy::BASE_RARE);
    assert_eq!(
        pair(sim.price_of(0, militia)),
        (64, 64),
        "Wine takes 20% off the research"
    );
    // Another player's Wine is nobody else's discount.
    assert_eq!(sim.research_modifiers(1, militia).map(|r| r.wine), Some(0));
    // Owned, the Militia is a train job, and the arm is the research's alone.
    sim.tech[0].tech[militia_t] = true;
    assert_eq!(pair(sim.price_of(0, militia)), (80, 80), "the train arm");
}

// ---------------------------------------------------------------------------
// Combat — `docs/COMBAT.md`
// ---------------------------------------------------------------------------

use crate::combat::{self, Obj, Stance, mask};
use crate::world::vector_dist;

/// An arena: two players at war on open land, nobody's territory.
fn arena() -> Sim {
    let mut world = World::new(16, 16);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, world, 2);
    sim.declare_war(0, 1);
    sim
}

/// A melee type: 12 attack, 3 armour, 90 hits, reload 20 frames.
fn hoplite_type() -> UnitType {
    UnitType {
        hits: 90,
        combat: combat::Profile {
            attack: 120,
            armor: 3,
            recharge: 20,
            obj_masks: mask::FOOT | mask::HEAVY_INF | mask::MELEE,
            uber_size: 1,
            ammo_per_att: 1,
            block_radius: 24,
            big_radius: 48,
            target_size: 48,
            guy_radius: 24,
            combat_role: true,
            cost: 60,
            to_hit: -1,
            ..combat::Profile::default()
        },
        ..citizen_type()
    }
}

/// A ranged type: 6 attack, 1 armour, 60 hits, range 5, reload 30, 80 % to
/// hit less 1 % a tile, arrows at 200 a frame.
fn archer_type() -> UnitType {
    UnitType {
        hits: 60,
        combat: combat::Profile {
            attack: 60,
            armor: 1,
            recharge: 30,
            max_range: 5,
            to_hit: 80,
            attenuate: 1,
            proj_speed: 200,
            obj_masks: mask::FOOT | mask::FOOT_ARCHER | mask::ARCHERY,
            uber_size: 1,
            ammo_per_att: 1,
            block_radius: 24,
            big_radius: 48,
            target_size: 48,
            guy_radius: 24,
            combat_role: true,
            cost: 70,
            ..combat::Profile::default()
        },
        ..citizen_type()
    }
}

/// Places a unit of a type for a player at a position, facing a way.
fn combatant(sim: &mut Sim, owner: Player, ty: usize, at: Pos, facing: movement::Angle) -> usize {
    let index = i16::try_from(sim.units.len()).unwrap();
    let hits = sim.tables.unit_types[ty].hits;
    let mut u = Unit::new(owner, index, at, hits);
    u.ty = Some(ty);
    let i = sim.add_unit(u);
    make_mobile(sim, i, facing);
    i
}

fn hits_on(sim: &Sim, target: usize) -> Vec<&combat::Hit> {
    sim.combat
        .hits
        .iter()
        .filter(|h| h.target == Obj::Unit(target))
        .collect()
}

#[test]
fn a_melee_duel_lands_on_the_attack_frame_and_every_recharge_after() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    // A stands just south of B, facing north; B faces south into it, so the
    // attack is head-on and no flank applies.
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 900),
        movement::Angle::SOUTH,
    );
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    sim.set_stance(b, Stance::HoldFire);
    sim.order_attack(a, Obj::Unit(b));
    run(&mut sim, 61);
    let frames: Vec<i64> = hits_on(&sim, b).iter().map(|h| h.frame).collect();
    assert_eq!(
        frames,
        vec![0, 20, 40, 60],
        "one attack every RECHARGE frames"
    );
    // (120 × 100 / 100 + 5) / 10 − 3 = 9, delivered whole.
    for h in hits_on(&sim, b) {
        assert_eq!(h.damage, 9);
        assert_eq!(h.dealt, combat::Sixteenths { whole: 9, frac: 0 });
        assert!(!h.killed);
    }
    assert_eq!(sim.units[b].health, 90 - 4 * 9);
    // Ten hits kill; the tenth is at frame 180.
    run(&mut sim, 120);
    assert!(!sim.units[b].alive());
    let last = hits_on(&sim, b).last().copied().unwrap();
    assert_eq!(last.frame, 180);
    assert!(last.killed);
    // **The killer keeps the dead target, and drops it on the frame its
    // own reload reaches nought** (item 502, `docs/COMBAT.md` §43.3).
    // `Sim::forget` does not walk the object list clearing target slots;
    // the original leaves `ox`/`whom`/`uid` where they are and lets
    // `Object::valid_target` find out at the next use, which is behind
    // `Unit::fight`'s reload gate. The strike that killed `b` set the
    // reload to 20, so the order stands for those twenty frames and dies
    // on the twentieth — the same fact
    // `fight::tests::a_recharging_attacker_keeps_a_dead_target_s_order_
    // until_the_reload_ends` pins from the other end.
    assert_eq!(
        sim.units[a].combat.target,
        Some(Obj::Unit(b)),
        "the killer dropped its target on the frame the target died"
    );
    run(&mut sim, 19);
    assert_eq!(
        sim.units[a].combat.target,
        Some(Obj::Unit(b)),
        "the order died before the reload did"
    );
    run(&mut sim, 1);
    assert_eq!(sim.units[a].combat.target, None);
    assert!(sim.units[a].orders.is_empty());
    // Nothing to retarget onto in a two-unit arena, so no attack order
    // goes back in front — and with no order there is no "still ordered
    // to attack", which is the condition `Unit::fight`'s freeze mark
    // carries (`combat::umask2::NOT_FIRING`, §44.1).
    assert_eq!(sim.units[a].unit_masks2, 0);
}

/// **The ATTACK action under a move is a *ranged* attacker's**
/// (`docs/ORDERS.md` §4.4, `docs/COMBAT.md` §25, item 405).
///
/// `do_move@005f7b30:212` gates the whole action block on
/// `ptype->max_range != 0` — `SubObjectData +0x18`, `ObjectTypeData
/// +0x1fc`, both by the type record — so a **melee** type walks the leg it
/// was given even once its target is inside its reach, and a **ranged**
/// one drops the chase the moment the shot is on.
///
/// This crate asked every type, and the golden record paid five frames for
/// it: `1/8` at `(1332, 8121)` is `attack_dist` 246 from `0/7`, exactly the
/// HOPLITES `0xf6`, so its chase died 171 short of the `(1176, 8088)` the
/// original's dump walks it to.
///
/// Made to fail first in the melee direction: with the gate removed the
/// melee half says "the melee chase was dropped when the target came into
/// reach".
#[test]
fn only_a_ranged_attacker_drops_its_chase_when_the_target_comes_into_reach() {
    // The pair the duel test uses, a hundred units apart and in melee
    // reach — with an ATTACK order beneath a **transit** move, which is
    // the stack `get_action` reads through (`docs/ORDERS.md` §4.3).
    let chase = |ty: fn() -> UnitType| {
        let mut sim = arena();
        let t = sim.add_unit_type(ty());
        let hop = sim.add_unit_type(hoplite_type());
        let b = combatant(
            &mut sim,
            1,
            hop,
            Pos::new(1000, 900),
            movement::Angle::SOUTH,
        );
        let a = combatant(&mut sim, 0, t, Pos::new(1000, 1000), movement::Angle::NORTH);
        sim.set_stance(b, Stance::HoldFire);
        sim.add_attack_order(a, Obj::Unit(b), crate::orders::QueuePos::New, false, false);
        sim.add_move_order(
            a,
            Pos::new(1000, 1600),
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        assert!(
            sim.is_in_range(Obj::Unit(a), Obj::Unit(b)),
            "the premise: the target is already inside the attacker's reach"
        );
        assert!(
            sim.current_order(a)
                .is_some_and(crate::orders::Order::is_move),
            "the chase is the order on top"
        );
        run(&mut sim, 1);
        sim.current_order(a)
            .is_some_and(crate::orders::Order::is_move)
    };
    assert!(
        chase(hoplite_type),
        "the melee chase was dropped when the target came into reach"
    );
    assert!(
        !chase(archer_type),
        "the ranged chase outlived the shot it was walking to take"
    );
}

#[test]
fn attacking_from_behind_is_a_flank_and_from_the_side_a_bigger_one() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    // B faces north; A behind it (south), attacking northward: rear.
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 900),
        movement::Angle::NORTH,
    );
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    sim.set_stance(b, Stance::HoldFire);
    sim.order_attack(a, Obj::Unit(b));
    run(&mut sim, 1);
    // 120 × 1.5 = 180 → (180 + 5) / 10 − 3 = 15.
    assert_eq!(hits_on(&sim, b)[0].damage, 15);
    // From the side: ×2 → 24 − 3 = 21.
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let b = combatant(&mut sim, 1, hop, Pos::new(1000, 900), movement::Angle::EAST);
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    sim.set_stance(b, Stance::HoldFire);
    sim.order_attack(a, Obj::Unit(b));
    run(&mut sim, 1);
    assert_eq!(hits_on(&sim, b)[0].damage, 21);
}

#[test]
fn the_combat_table_multiplies_the_attack_before_armour() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let arc = sim.add_unit_type(archer_type());
    // Heavy infantry against foot archers: the shipped table says 86 %.
    sim.combat.table.set(hop, arc, 86);
    let b = combatant(
        &mut sim,
        1,
        arc,
        Pos::new(1000, 900),
        movement::Angle::SOUTH,
    );
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    sim.set_stance(b, Stance::HoldFire);
    sim.order_attack(a, Obj::Unit(b));
    run(&mut sim, 1);
    // 120 × 86 / 100 = 103 → (103 + 5) / 10 − 1 = 9.
    assert_eq!(hits_on(&sim, b)[0].damage, 9);
}

#[test]
fn a_shot_flies_for_its_distance_and_lands_where_the_rng_put_it() {
    let mut sim = arena();
    let arc = sim.add_unit_type(archer_type());
    let hop = sim.add_unit_type(hoplite_type());
    // Three tiles apart on the x axis.
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::WEST,
    );
    let a = combatant(
        &mut sim,
        0,
        arc,
        Pos::new(1000 - 3 * 192, 1000),
        movement::Angle::EAST,
    );
    sim.set_stance(b, Stance::HoldFire);
    sim.rng = combat::Rng::new(7);
    // The frame's own draws (the market on frame 0, the birds' sampling)
    // come from a control that fires nothing; the shot's are on top.
    let mut control = arena();
    control.rng = combat::Rng::new(7);
    sim.order_attack(a, Obj::Unit(b));
    sim.tick();
    control.tick();
    // One projectile, launched this frame.
    assert_eq!(sim.combat.projectiles.len(), 1);
    let p = sim.combat.projectiles[0];
    assert_eq!(p.shooter, Obj::Unit(a));
    assert_eq!(p.target, Some(Obj::Unit(b)));
    // Accuracy: 80 − attenuate × (attack_dist / 192). attack_dist: 576 − 48
    // − 48 = 480 → two whole tiles → 78. Scatter: 96 × 100 / ((100 − 78) /
    // 5 + 78) = 117.
    assert_eq!(p.accuracy, 78);
    assert!((p.landing.x - 1000).abs() <= 60 && (p.landing.y - 1000).abs() <= 60);
    // Flight time: sqrt(dx² + dy²) / 200, truncated.
    let dx = i64::from(p.landing.x - p.launch.x);
    let dy = i64::from(p.landing.y - p.launch.y);
    assert_eq!(p.total_time, combat::flight_time(dx * dx + dy * dy, 200));
    assert!(
        p.total_time == 2 || p.total_time == 3,
        "about three tiles at 200 a frame"
    );
    // It lands on the frame its time is up and is gone: `cur_time` is
    // counted up before the test, so a time of 2 lands on the second frame
    // after the launch frame.
    for _ in 1..(p.total_time - 1) {
        sim.tick();
        control.tick();
        assert_eq!(sim.combat.projectiles.len(), 1);
    }
    sim.tick();
    control.tick();
    // Whether it hit is whether the landing point was within target_size.
    let d = vector_dist(p.landing.x - 1000, p.landing.y - 1000);
    let hit = hits_on(&sim, b);
    if d <= 48 {
        assert_eq!(sim.combat.projectiles.len(), 0);
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].frame, i64::from(p.total_time) - 1);
        // 60 → (65) / 10 − 3 = 3.
        assert_eq!(hit[0].damage, 3);
    } else {
        // **A miss on a land unit does not puncture; it rolls on**
        // (`docs/COMBAT.md` §42.2). The shot carries `Ammo`'s flag 4, so
        // `inc_time` sets flag 8 and keeps it up to `3 × total_time`
        // rather than handing it to `do_damage` — which is what run112's
        // `0/8` arrow does on frame 683, and the two draws the old arm
        // spent there are the two the golden word was waiting on.
        assert!(hit.is_empty(), "a miss lands on nothing here");
        assert_eq!(sim.combat.projectiles.len(), 1, "a rolling miss stays up");
        assert!(sim.combat.projectiles[0].missed);
        assert!(
            sim.combat.projectiles[0].target.is_none(),
            "hit_target forgets it"
        );
    }
    // Two RNG draws were taken for the scatter, and **none** for a miss —
    // where the puncture pair used to be.
    let mut r = control.rng;
    r.roll();
    r.roll();
    assert_eq!(sim.rng, r);
    if d > 48 {
        // `if ((uint)(total_time * 3) < cur_time) close()` — and `close`
        // is not `do_damage`, so a shot that never meets the ground
        // damages nothing at all.
        for _ in 0..=2 * p.total_time {
            sim.tick();
        }
        assert!(
            sim.combat.projectiles.iter().all(|q| !q.missed),
            "a rolled shot is dropped past 3 × total_time"
        );
        assert!(hits_on(&sim, b).is_empty());
    }
}

#[test]
fn the_same_seed_gives_the_same_fight() {
    let fight = |seed: u32| {
        let mut sim = arena();
        let arc = sim.add_unit_type(archer_type());
        let hop = sim.add_unit_type(hoplite_type());
        sim.rng = combat::Rng::new(seed);
        for k in 0..4 {
            let at = Pos::new(800 + k * 60, 1000);
            let i = combatant(&mut sim, 1, hop, at, movement::Angle::NORTH);
            sim.set_stance(i, Stance::HoldFire);
        }
        for k in 0..4 {
            let at = Pos::new(800 + k * 60, 1000 + 4 * 192);
            let i = combatant(&mut sim, 0, arc, at, movement::Angle::NORTH);
            sim.order_attack(i, Obj::Unit(k as usize));
        }
        run(&mut sim, 300);
        (sim.combat.hits.clone(), sim.rng)
    };
    assert_eq!(fight(11), fight(11));
    let (h1, _) = fight(11);
    let (h2, _) = fight(12);
    assert!(!h1.is_empty());
    assert_ne!(h1, h2, "a different seed scatters differently");
}

#[test]
fn focus_fire_from_a_second_squad_is_overkill() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::SOUTH,
    );
    sim.set_stance(b, Stance::HoldFire);
    // Two archers of different squads, two tiles away, both on B, with
    // accuracy high enough that the scatter radius is under two and no draw
    // is taken.
    let mut exact = archer_type();
    exact.combat.to_hit = 400;
    exact.combat.attenuate = 0;
    let arc2 = sim.add_unit_type(exact);
    let a1 = combatant(
        &mut sim,
        0,
        arc2,
        Pos::new(1000, 1000 + 2 * 192),
        movement::Angle::NORTH,
    );
    let a2 = combatant(
        &mut sim,
        0,
        arc2,
        Pos::new(1000 + 60, 1000 + 2 * 192),
        movement::Angle::NORTH,
    );
    // Not on frame zero: a `damage_frame` of zero reads as "no record",
    // in the original as here.
    run(&mut sim, 1);
    sim.order_attack(a1, Obj::Unit(b));
    sim.order_attack(a2, Obj::Unit(b));
    run(&mut sim, 6);
    let h = hits_on(&sim, b);
    assert_eq!(h.len(), 2, "both arrows landed the same frame");
    // The first to land owns the window: full 3; the second, a different
    // captain inside 30 frames: 3 × 85 >> 8 = 0 — and then at least one.
    assert_eq!(h[0].damage, 3);
    assert_eq!(h[1].damage, 1);
    assert_eq!(h[0].attacker, Obj::Unit(a1));
    assert_eq!(h[1].attacker, Obj::Unit(a2));
}

#[test]
fn an_idle_unit_finds_a_target_on_its_cadence_and_a_hold_fire_one_never() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 3 * 192, 1000),
        movement::Angle::WEST,
    );
    sim.set_stance(b, Stance::HoldFire);
    assert_eq!(sim.units[a].combat.target, None);
    // `think` runs when `(index + frame) & 0x1f == 0`: for index 0, frame 0.
    sim.tick();
    assert_eq!(sim.units[a].combat.target, Some(Obj::Unit(b)));
    assert!(!sim.units[a].combat.mandatory);
    assert_eq!(sim.units[b].combat.targeted, 1);
    // It walks over and fights; B holds fire throughout.
    run(&mut sim, 200);
    assert!(!hits_on(&sim, b).is_empty());
    assert!(hits_on(&sim, a).is_empty());
    assert!(
        sim.units[a].movement.dest.is_none(),
        "it stands still to fight"
    );
}

#[test]
fn being_hit_makes_an_idle_combat_unit_fight_back() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 900),
        movement::Angle::SOUTH,
    );
    let a = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    sim.order_attack(a, Obj::Unit(b));
    sim.units[b].combat.stance = Stance::Defensive;
    run(&mut sim, 1);
    assert_eq!(
        sim.units[b].combat.target,
        Some(Obj::Unit(a)),
        "retaliation"
    );
    run(&mut sim, 25);
    assert!(!hits_on(&sim, a).is_empty());
}

#[test]
fn a_tower_picks_a_target_and_reloads_by_its_arrows() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
    sim.buildings[tower].combat = Some(combat::Profile {
        attack: 80,
        armor: 2,
        recharge: 60,
        max_range: 6,
        to_hit: 400,
        attenuate: 0,
        proj_speed: 200,
        ammo_per_att: 1,
        base_arrows: 1,
        most_shots: 4,
        x_size: 1,
        y_size: 1,
        big_radius: 96,
        ..combat::Profile::default()
    });
    sim.buildings[tower].hits = 400;
    sim.buildings[tower].health = 400;
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 3 * 192, 1000),
        movement::Angle::WEST,
    );
    sim.set_stance(b, Stance::HoldFire);
    // The building thinks on `(frame + o) & 0x1f == 0`, and `o` is 2000 —
    // the first of player 0's band, and 16 mod 32 — so the first think is
    // frame **16**, not frame 0 (item 233; `docs/CITIES.md` §12.1). This
    // test wrote the rule down correctly against code that keyed on the
    // handle, and counted the frames the code's way.
    assert_eq!(sim.buildings[tower].index, 2000);
    run(&mut sim, 17);
    assert_eq!(sim.buildings[tower].target, Some(Obj::Unit(b)));
    assert_eq!(sim.combat.projectiles.len(), 1);
    assert_eq!(
        sim.buildings[tower].recharging, 60,
        "one arrow: the full reload"
    );
    // Two archers' worth of garrison (12 tenths each = 24 → 24 / 8 = 3
    // arrows): base 1 + 3 = 4, reload 15.
    sim.buildings[tower].garrison_attack = 24;
    run(&mut sim, 61);
    assert_eq!(sim.buildings[tower].recharging, 15);
    // The arrows hurt: a hit is (80 + 5) / 10 − 3 = 5 whole.
    run(&mut sim, 30);
    let h = hits_on(&sim, b);
    assert!(!h.is_empty());
    assert!(
        h.iter()
            .all(|h| h.damage == 5 && h.attacker == Obj::Building(tower))
    );
}

/// **A building at no health left still counts its arrows down** (item
/// 4454, `docs/RECGAME.md` §7): `Build::process@0061edf0` reaches
/// `do_attack` on the type's attack (`+0x1e8`) and the finished bit, and
/// asks nothing of `health`; `do_attack`'s head then takes one off
/// `recharging`. The 2017 sample's `4/2000` fell to health 0 on 3878 and
/// went on 8, 7, 6 in theirs.
#[test]
fn a_building_at_no_health_still_counts_its_arrows_down() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
    sim.buildings[tower].combat = Some(combat::Profile {
        attack: 80,
        armor: 2,
        recharge: 60,
        max_range: 6,
        to_hit: 400,
        attenuate: 0,
        proj_speed: 200,
        ammo_per_att: 1,
        base_arrows: 1,
        most_shots: 4,
        x_size: 1,
        y_size: 1,
        big_radius: 96,
        ..combat::Profile::default()
    });
    sim.buildings[tower].hits = 400;
    sim.buildings[tower].health = 400;
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 3 * 192, 1000),
        movement::Angle::WEST,
    );
    sim.set_stance(b, Stance::HoldFire);
    run(&mut sim, 17);
    assert_eq!(sim.buildings[tower].target, Some(Obj::Unit(b)));
    assert_eq!(sim.buildings[tower].recharging, 60, "the first arrow");
    sim.buildings[tower].health = 0;
    run(&mut sim, 2);
    assert_eq!(
        sim.buildings[tower].recharging, 58,
        "health 0 does not stop the countdown"
    );
}

/// **A Tower's arrow flies at 90** (item 1380, `docs/GOLDEN.md` §57):
/// `BuildData::get_shot@0062dd90` is 0 for a type its switch does not
/// name while the owner's `ages` is at most 2, and `Ammo::init`'s
/// building arm then divides by `unit_move_speed × 0x5a`, not by the
/// type's `PROJ_SPEED`. From the fourth age it is 1 and the type's
/// speed applies.
#[test]
fn a_towers_arrow_flies_at_ninety_until_the_fourth_age() {
    let flight = |ages: i32| {
        let mut sim = arena();
        let hop = sim.add_unit_type(hoplite_type());
        let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
        sim.buildings[tower].combat = Some(combat::Profile {
            attack: 80,
            armor: 2,
            recharge: 60,
            max_range: 8,
            to_hit: 400,
            proj_speed: 200,
            ammo_per_att: 1,
            base_arrows: 1,
            x_size: 1,
            y_size: 1,
            big_radius: 96,
            ..combat::Profile::default()
        });
        sim.buildings[tower].hits = 400;
        sim.buildings[tower].health = 400;
        sim.tech[0].ages = ages;
        let b = combatant(
            &mut sim,
            1,
            hop,
            Pos::new(1000 + 5 * 192, 1000),
            movement::Angle::WEST,
        );
        sim.set_stance(b, Stance::HoldFire);
        run(&mut sim, 17);
        let p = sim.combat.projectiles[0];
        let dx = i64::from(p.landing.x - p.launch.x);
        let dy = i64::from(p.landing.y - p.launch.y);
        (p.total_time, dx * dx + dy * dy)
    };
    let (t0, d0) = flight(0);
    assert_eq!(t0, combat::flight_time(d0, 90));
    let (t2, d2) = flight(2);
    assert_eq!(t2, combat::flight_time(d2, 90), "the third age is still 0");
    let (t3, d3) = flight(3);
    assert_eq!(t3, combat::flight_time(d3, 200));
    assert!(t0 > 2 * t3, "{t0} against {t3}");
}

/// **A building's round at a building is aimed at its near face** (item
/// 4822, `docs/RECGAME.md` §7.1): `Ammo::init@0067bbf0:388`–`:416`
/// projects a building target's aim point back toward the shooter by the
/// target type's `x_size × 0x30` before the scatter, and a building
/// shooter answers no to `is_siege` and `is_tank`. The same tower, ordered
/// onto an enemy building due east of it, lands 96 nearer when the target
/// is three tiles wide than when it is one, on the same draws (the
/// mutation that drops the projection leaves the two landings equal).
#[test]
fn a_building_s_round_at_a_building_lands_on_its_near_face() {
    let shot = |x_size: i32| {
        let mut sim = arena();
        let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
        sim.buildings[tower].combat = Some(combat::Profile {
            attack: 80,
            armor: 2,
            recharge: 60,
            max_range: 8,
            to_hit: 400,
            proj_speed: 200,
            ammo_per_att: 1,
            base_arrows: 1,
            x_size: 1,
            y_size: 1,
            big_radius: 96,
            ..combat::Profile::default()
        });
        sim.buildings[tower].hits = 400;
        sim.buildings[tower].health = 400;
        let target = sim.add_building(1, Pos::new(1000 + 5 * 192, 1000), 0);
        sim.buildings[target].combat = Some(combat::Profile {
            armor: 2,
            x_size,
            y_size: x_size,
            big_radius: 96 * x_size,
            ..combat::Profile::default()
        });
        sim.buildings[target].hits = 4000;
        sim.buildings[target].health = 4000;
        sim.buildings[tower].target = Some(Obj::Building(target));
        sim.buildings[tower].ordered = true;
        run(&mut sim, 1);
        let p = sim.combat.projectiles[0];
        assert_eq!(p.target, Some(Obj::Building(target)));
        (p.landing, p.total_time)
    };
    let (one, three) = (shot(1), shot(3));
    // Due west toward the tower; the launch's footprint draw tilts the
    // bearing by a degree or so, which is the `y` a few units.
    assert_eq!(three.0.x - one.0.x, -2 * 0x30, "{one:?} against {three:?}");
    assert!(
        (three.0.y - one.0.y).abs() <= 4,
        "{one:?} against {three:?}"
    );
    assert!(three.1 <= one.1, "a nearer landing flies no longer");
}

/// **A building's shot leads a moving target** (item 1380): the lead
/// `Ammo::init` shares between a unit shooter and a building pushes the
/// landing along the target's heading, so a Hoplite walking away is
/// aimed past where it stands.
#[test]
fn a_towers_arrow_leads_a_target_that_is_walking() {
    let landing = |walking: bool| {
        let mut sim = arena();
        let hop = sim.add_unit_type(hoplite_type());
        let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
        sim.buildings[tower].combat = Some(combat::Profile {
            attack: 80,
            armor: 2,
            recharge: 60,
            max_range: 8,
            to_hit: 400,
            proj_speed: 200,
            ammo_per_att: 1,
            base_arrows: 1,
            x_size: 1,
            y_size: 1,
            big_radius: 96,
            ..combat::Profile::default()
        });
        sim.buildings[tower].hits = 400;
        sim.buildings[tower].health = 400;
        let b = combatant(
            &mut sim,
            1,
            hop,
            Pos::new(1000 + 5 * 192, 1000),
            movement::Angle::WEST,
        );
        sim.set_stance(b, Stance::HoldFire);
        if walking {
            sim.order_move(b, Pos::new(1000 + 5 * 192, 1000 + 40 * 192));
        }
        run(&mut sim, 17);
        sim.combat.projectiles[0].landing.y - sim.pos_of(Obj::Unit(b)).y
    };
    // The shot is aimed at the Hoplite's own position; a walker's is led.
    let (still, walk) = (landing(false), landing(true));
    assert!(walk > still + 50, "led south: {walk} against {still}");
}

/// **A site holds its fire** (item 1323, `docs/COMBAT.md` §8.6):
/// `Build::process@0061edf0` returns before `do_attack` while the
/// building is not `WallData::is_active` (`flags & 4`). The same tower,
/// finished, fires on its first think.
#[test]
fn a_tower_site_does_not_shoot_until_it_is_finished() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
    sim.buildings[tower].combat = Some(combat::Profile {
        attack: 80,
        armor: 2,
        recharge: 60,
        max_range: 6,
        to_hit: 400,
        attenuate: 0,
        proj_speed: 200,
        ammo_per_att: 1,
        base_arrows: 1,
        most_shots: 4,
        x_size: 1,
        y_size: 1,
        big_radius: 96,
        ..combat::Profile::default()
    });
    sim.buildings[tower].hits = 400;
    sim.buildings[tower].health = 400;
    sim.buildings[tower].active = false;
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 3 * 192, 1000),
        movement::Angle::WEST,
    );
    sim.set_stance(b, Stance::HoldFire);
    run(&mut sim, 49);
    assert_eq!(
        sim.buildings[tower].target, None,
        "a site looks for nothing"
    );
    assert!(sim.combat.projectiles.is_empty(), "and fires nothing");
    sim.buildings[tower].active = true;
    // The next think is frame 80, `(80 + 2000) & 0x1f == 0`.
    run(&mut sim, 32);
    assert_eq!(sim.buildings[tower].target, Some(Obj::Unit(b)));
    assert_eq!(sim.combat.projectiles.len(), 1);
}

/// **A site holds half its armour** (item 1350, `docs/COMBAT.md` §4.2):
/// a building's `armor()` is `WallData::armor@0063fa60`, whose tail
/// halves it toward zero while the building is not `is_active`. A
/// Hoplite's 12 attack on armour 5: `(120 + 5) / 10 − 5` = 7 on the
/// finished tower, and `− 5 / 2` = 10 on the same tower as a site.
#[test]
fn a_site_holds_half_its_armour() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
    sim.buildings[tower].combat = Some(combat::Profile {
        armor: 5,
        x_size: 1,
        y_size: 1,
        big_radius: 96,
        ..combat::Profile::default()
    });
    sim.buildings[tower].hits = 400;
    sim.buildings[tower].health = 400;
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 192, 1000),
        movement::Angle::WEST,
    );
    let (at, site) = (Obj::Unit(b), Obj::Building(tower));
    sim.buildings[tower].active = true;
    assert_eq!(sim.armor_of(site), 5);
    sim.do_damage(
        at,
        site,
        movement::Angle::WEST,
        false,
        0x100,
        false,
        true,
        1,
    );
    sim.buildings[tower].active = false;
    assert_eq!(sim.armor_of(site), 2, "5 / 2, toward zero");
    sim.do_damage(
        at,
        site,
        movement::Angle::WEST,
        false,
        0x100,
        false,
        true,
        2,
    );
    let dealt: Vec<i32> = sim
        .combat
        .hits
        .iter()
        .filter(|h| h.target == site)
        .map(|h| h.damage)
        .collect();
    assert_eq!(dealt, vec![7, 10], "the finished tower, then the site");
}

/// **A building in unfriendly territory holds no armour** (item 1375,
/// `docs/COMBAT.md` §6 step 18): `get_damage` asks the target's vslot
/// `+0x184`, `WallData::in_unfriendly_territory@0063eca0` — the cell
/// under it owned by a player who is not its owner and not allied both
/// ways — and zeroes the armour, quadrupling the blow only when the
/// building has no attack. A Hoplite's 12 on a site of armour 5 and attack
/// 12: 10 on its owner's ground, 12 on the attacker's, 10 again once the
/// two are allied both ways; with no attack, `(480 + 5) / 10` = 48.
#[test]
fn a_building_on_unfriendly_ground_holds_no_armour() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let tower = sim.add_building(0, Pos::new(1000, 1000), 0);
    sim.buildings[tower].combat = Some(combat::Profile {
        armor: 5,
        attack: 12,
        x_size: 1,
        y_size: 1,
        big_radius: 96,
        ..combat::Profile::default()
    });
    sim.buildings[tower].hits = 4000;
    sim.buildings[tower].health = 4000;
    sim.buildings[tower].active = false;
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 192, 1000),
        movement::Angle::WEST,
    );
    let (at, site) = (Obj::Unit(b), Obj::Building(tower));
    let cell = sim.buildings[tower].pos.cell();
    // A site's hits follow its progress, so each blow starts it whole.
    let blow = |sim: &mut Sim, frame: i64| {
        sim.buildings[tower].damage = 0;
        sim.buildings[tower].health = 4000;
        sim.do_damage(
            at,
            site,
            movement::Angle::WEST,
            false,
            0x100,
            false,
            true,
            frame,
        );
    };
    sim.world.set_owner(cell, Owner::Player(0), Owner::None);
    assert!(!sim.in_unfriendly_territory(tower));
    blow(&mut sim, 1);
    sim.world.set_owner(cell, Owner::Player(1), Owner::None);
    assert!(sim.in_unfriendly_territory(tower));
    blow(&mut sim, 2);
    sim.leaders.allied[0][1] = true;
    assert!(
        sim.in_unfriendly_territory(tower),
        "allied one way is not enough"
    );
    sim.leaders.allied[1][0] = true;
    assert!(!sim.in_unfriendly_territory(tower));
    blow(&mut sim, 3);
    sim.leaders.allied[0][1] = false;
    sim.leaders.allied[1][0] = false;
    sim.buildings[tower].combat.as_mut().unwrap().attack = 0;
    blow(&mut sim, 4);
    let dealt: Vec<i32> = sim
        .combat
        .hits
        .iter()
        .filter(|h| h.target == site)
        .map(|h| h.damage)
        .collect();
    assert_eq!(dealt, vec![10, 12, 10, 48]);
}

/// **A site loses the points a blow took, carry and all** (item 1350,
/// `Object::take_damage@00652020`): the listing rewrites the blow's whole
/// hits as `whole + (frac + hit.frac) / 16` at `0065230b`, and the
/// `imul $0x32` at `0065239b` reads it back. A blow of 4 and 5/16 on a
/// site holding 12/16: 5 points, 250 off its progress; the next, from
/// 1/16, 4 points and 200. An aircraft's blow costs nothing
/// (`domain` 2, `0065236d`), and neither does attrition (`param_5`).
#[test]
fn a_site_loses_progress_by_the_points_a_blow_took_and_none_to_an_aircraft() {
    use crate::territory::attrition::Domain;
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let mut plane = hoplite_type();
    plane.kind.domain = Domain::Air;
    plane.combat.domain = Domain::Air;
    let plane = sim.add_unit_type(plane);
    let tower_ty = sim.add_build_type(crate::cities::build::BuildType::default());
    let site = sim.add_building(0, Pos::new(1000, 1000), 0);
    {
        let bd = &mut sim.buildings[site];
        bd.ty = Some(tower_ty);
        bd.active = false;
        bd.hits = 1000;
        bd.construct_hits = 1000;
        bd.health = 1000;
        bd.job_counter = 10_000;
        bd.damage_frac = 12;
    }
    let b = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 192, 1000),
        movement::Angle::WEST,
    );
    let p = combatant(
        &mut sim,
        1,
        plane,
        Pos::new(1000, 1000 + 192),
        movement::Angle::NORTH,
    );
    sim.units[p].kind.domain = Domain::Air;
    let blow = combat::Sixteenths { whole: 4, frac: 5 };
    sim.damage_building(site, blow, Some(Obj::Unit(b)), 1, false);
    assert_eq!(
        sim.buildings[site].job_counter, 9_750,
        "5 points: 12 + 5 carried"
    );
    sim.damage_building(site, blow, Some(Obj::Unit(b)), 2, false);
    assert_eq!(
        sim.buildings[site].job_counter, 9_550,
        "4 points: 1 + 5 did not"
    );
    sim.damage_building(site, blow, Some(Obj::Unit(p)), 3, false);
    assert_eq!(sim.buildings[site].job_counter, 9_550, "an aircraft's blow");
    sim.damage_building(site, blow, None, 4, true);
    assert_eq!(sim.buildings[site].job_counter, 9_550, "attrition");
    // 12 + 5 carries, 1 + 5 and 6 + 5 do not, 11 + 5 does: 5 + 4 + 4 + 5.
    assert_eq!(sim.buildings[site].damage, 18, "every blow still lands");
}

/// **A dead aircraft's blow costs a site its progress** (item 4688,
/// `docs/COMBAT.md` §7.2): `Object::take_damage@00652020` reads the
/// attacker's domain only for a slot in use (`testb $0x1, 0x8(%eax)` at
/// `00652367`). A missile closes on its own impact, so its blow is cut
/// from `job_counter` as a land unit's would be; row 93's 6311-point blow
/// on 3268 zeroed who=1's Statue of Liberty site. A live aircraft still
/// costs nothing.
#[test]
fn a_dead_aircraft_s_blow_costs_a_site_its_progress() {
    use crate::territory::attrition::Domain;
    let mut sim = arena();
    let mut plane = hoplite_type();
    plane.kind.domain = Domain::Air;
    plane.combat.domain = Domain::Air;
    let plane = sim.add_unit_type(plane);
    let tower_ty = sim.add_build_type(crate::cities::build::BuildType::default());
    let site = sim.add_building(0, Pos::new(1000, 1000), 0);
    {
        let bd = &mut sim.buildings[site];
        bd.ty = Some(tower_ty);
        bd.active = false;
        bd.hits = 1000;
        bd.construct_hits = 1000;
        bd.health = 1000;
        bd.job_counter = 10_000;
    }
    let p = combatant(
        &mut sim,
        1,
        plane,
        Pos::new(1000, 1000 + 192),
        movement::Angle::NORTH,
    );
    sim.units[p].kind.domain = Domain::Air;
    let blow = combat::Sixteenths { whole: 4, frac: 0 };
    sim.damage_building(site, blow, Some(Obj::Unit(p)), 1, false);
    assert_eq!(sim.buildings[site].job_counter, 10_000, "a live aircraft");
    sim.units[p].health = 0;
    sim.damage_building(site, blow, Some(Obj::Unit(p)), 2, false);
    assert_eq!(
        sim.buildings[site].job_counter, 9_800,
        "a dead one: 4 points, 200 off"
    );
    let big = combat::Sixteenths {
        whole: 600,
        frac: 0,
    };
    sim.damage_building(site, big, Some(Obj::Unit(p)), 3, false);
    assert_eq!(sim.buildings[site].job_counter, 0, "never below zero");
}

#[test]
fn splash_hurts_the_neighbours_as_a_fringe_and_never_the_shooters_side() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let mut cat = archer_type();
    cat.combat.attack = 300;
    cat.combat.splash_area = 2;
    cat.combat.splash_percent = 100;
    cat.combat.to_hit = 400;
    cat.combat.attenuate = 0;
    cat.combat.obj_masks = mask::SIEGE | mask::BOMBARD;
    cat.combat.max_range = 8;
    let catapult = sim.add_unit_type(cat);
    // A line of three enemy hoplites — the second inside the splash fringe
    // (past the `0xc0 + guy_radius` the count starts falling at), the third
    // beyond it — and a friendly one standing among them.
    let t0 = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::SOUTH,
    );
    let t1 = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 312, 1000),
        movement::Angle::SOUTH,
    );
    let t2 = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000 + 800, 1000),
        movement::Angle::SOUTH,
    );
    let friend = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000 - 64, 1000),
        movement::Angle::SOUTH,
    );
    for &t in &[t0, t1, t2, friend] {
        sim.set_stance(t, Stance::HoldFire);
    }
    let c = combatant(
        &mut sim,
        0,
        catapult,
        Pos::new(1000, 1000 + 4 * 192),
        movement::Angle::NORTH,
    );
    sim.order_attack(c, Obj::Unit(t0));
    run(&mut sim, 12);
    let on = |u: usize| hits_on(&sim, u);
    assert_eq!(on(t0).len(), 1, "the target, at full count");
    assert!(!on(t0)[0].splash);
    assert_eq!(on(t1).len(), 1, "the neighbour, as a fringe");
    assert!(on(t1)[0].splash);
    // 96 units into the fringe of a two-tile splash: count 256 − 64 = 192,
    // three quarters of the hit.
    assert_eq!(on(t1)[0].damage, on(t0)[0].damage);
    assert_eq!(on(t1)[0].dealt.whole, (on(t0)[0].damage * 192) >> 8);
    assert!(on(t2).is_empty(), "four tiles off is beyond the splash");
    assert!(on(friend).is_empty(), "splash skips the shooter's own side");
}

#[test]
fn siege_fires_at_the_ground_under_a_unit_and_hits_whoever_stands_there() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let mut cat = archer_type();
    cat.combat.attack = 300;
    cat.combat.splash_area = 2;
    cat.combat.splash_percent = 100;
    cat.combat.to_hit = 400;
    cat.combat.attenuate = 0;
    cat.combat.obj_masks = mask::SIEGE | mask::BOMBARD;
    cat.combat.siege = true;
    cat.combat.packs = true;
    cat.combat.max_range = 8;
    let catapult = sim.add_unit_type(cat);
    let t0 = combatant(
        &mut sim,
        1,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::SOUTH,
    );
    sim.set_stance(t0, Stance::HoldFire);
    let c = combatant(
        &mut sim,
        0,
        catapult,
        Pos::new(1000, 1000 + 4 * 192),
        movement::Angle::NORTH,
    );
    // Unpacked: the ground order is `fight`'s arm for an unpacked siege
    // packer (`docs/COMBAT.md` §57.2). A packed one unpacks first, in the
    // original, and that arm is not carried.
    sim.units[c].combat.packed = false;
    sim.order_attack(c, Obj::Unit(t0));
    sim.tick();
    // The shot has no target: it is aimed at the ground where the unit stood.
    assert_eq!(sim.combat.projectiles.len(), 1);
    assert_eq!(sim.combat.projectiles[0].target, None);
    // A siege shot's flight time is its range, not its distance: 8 × 192 /
    // 200 = 7.
    assert_eq!(sim.combat.projectiles[0].total_time, 7);
    run(&mut sim, 8);
    // It found the unit standing there.
    assert_eq!(hits_on(&sim, t0).len(), 1);
}

/// **A crew guy walks a body of its own**, end to end through `Sim::tick`
/// — the mechanic item 128 is, on a scenario built here rather than
/// borrowed from a capture.
///
/// The unit gets two figures, the second with a scout dog's own track
/// offset, and is sent due east. While it walks the crew keeps up: its
/// destination is rewritten every frame from guy 0's new position, and the
/// destination moves by the unit's step where the crew may take eleven
/// eighths of one, so it lands on it every frame.
///
/// Then the unit stands and **turns**, which is the other writer: guy 0's
/// `Guy::move` reaches `turn_towards → do_turn → Guy::set_angle`, and that
/// rotates the crew's destination about a stationary leader. A half turn
/// throws it the whole width of the offset, and the crew walks there on
/// its own over several frames while the unit does not move at all.
///
/// The two figures part in `stopped` as they do it, which is what decides
/// whether the *next* frame's idle request draws.
#[test]
fn a_crew_guy_walks_on_after_its_unit_has_arrived() {
    let mut sim = skirmish(0);
    let start = Pos::new(4000, 400);
    let mut u = Unit::new(0, 0, start, 100);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
    ];
    let unit = sim.add_unit(u);
    // A scout dog's pair, as `rondata::artdata::piece_tracks` reads it.
    sim.roster.art.tracks.insert(2, (-96, 48));
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    let seated = sim.units[unit].guys[1].follow.expect("the crew has a body");
    assert_ne!(seated.body.pos, start, "the crew stands off its leader");

    sim.order_move(unit, Pos::new(4000 + 40 * 25, 400));
    let (mut walking, mut still) = (0, 0);
    while still < 4 {
        let before = sim.units[unit].pos;
        sim.tick();
        if sim.units[unit].pos == before {
            still += 1;
            continue;
        }
        still = 0;
        walking += 1;
        assert!(walking < 200, "the unit never arrived");
        let f = sim.units[unit].guys[1].follow.unwrap();
        assert_eq!(f.body.pos, f.des, "the crew keeps up while the unit moves");
    }
    assert!(walking > 20, "the unit walked for {walking} frames");
    let arrived = sim.units[unit].pos;

    // Now turn the unit where it stands — `Unit::set_angle(a, a, 0)`, the
    // heading without the snap, which is what every ordinary order does.
    sim.units[unit].movement.set_heading(movement::Angle::WEST);
    sim.tick();
    let lagging = sim.units[unit].guys[1].follow.unwrap();
    assert_ne!(lagging.body.pos, lagging.des, "the crew is still coming");
    // Neither figure is stopped on the frame of the turn itself — guy 0
    // takes `Guy::move`'s turn arm, which marks it unstopped and puts it
    // back on the walk. On the next frame it is settled and stops, and the
    // crew, which is still walking, does not.
    assert!(!sim.units[unit].guys[0].stopped);
    assert!(!sim.units[unit].guys[1].stopped);
    sim.tick();
    assert!(sim.units[unit].guys[0].stopped, "guy 0 has settled");
    assert!(!sim.units[unit].guys[1].stopped, "the crew has not");

    // And it gets there on its own, with the unit standing still.
    let mut frames = 0;
    while sim.units[unit].guys[1].follow.unwrap().body.pos
        != sim.units[unit].guys[1].follow.unwrap().des
    {
        sim.tick();
        frames += 1;
        assert!(frames < 30, "the crew never arrived");
    }
    assert!(
        frames >= 2,
        "the crew arrived in one frame, so nothing lagged"
    );
    assert_eq!(
        sim.units[unit].pos, arrived,
        "and the unit never moved again"
    );
    assert!(
        sim.units[unit].guys[1].follow.unwrap().facing == movement::Angle::WEST.quarter_turn()
            || sim.units[unit].guys[1].follow.unwrap().body.pos
                == sim.units[unit].guys[1].follow.unwrap().des
    );
}

/// **A body that turned this frame leaves the crew where the arrival laid
/// it** (item 4846, `docs/RECGAME.md` §13.2). `Guy::move@005d9240`'s
/// standing arm reaches the crew only through `turn_towards → do_turn →
/// Guy::set_angle`, and only with `guy_flags & 2` clear; `move_step`'s
/// own `do_turn` sets the bit when it moves the body. So on the frame a
/// walk's last step turns guy 0 and `arrive`'s `set_angle(mo->angle)`
/// lays the crew about the order's angle, the crew walks to that point.
/// Row 53's Senator `1/14` (TI 353) on 10758: the arrival's angle 0 put
/// its crew at (12744, 14893) and (12552, 14897), and this crate laid
/// them back on the step's bearing, where they already stood.
#[test]
fn a_body_turned_this_frame_keeps_the_arrival_s_crew_point() {
    let mut sim = skirmish(0);
    let start = Pos::new(4000, 400);
    let mut u = Unit::new(0, 0, start, 100);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
    ];
    let unit = sim.add_unit(u);
    // The Senator's first crew figure's track.
    let track = (96, 96);
    sim.roster.art.tracks.insert(2, track);
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    assert_eq!(
        sim.units[unit].movement.body.pos, start,
        "guy 0 stands on its unit"
    );
    // The walk's last step: `move_step`'s `do_turn` moved the body's facing
    // off the frame's opening one (`guy_flags | 2`) ...
    sim.units[unit].movement.facing = movement::Angle::NORTH;
    // ... and the arrival turned the unit to the order's angle, whose
    // `Guy::set_angle` crew loop lays the crew about it.
    sim.unit_set_angle(unit, movement::Angle::WEST);
    let bound = Pos::new(
        sim.world.width() * crate::world::UNITS_PER_CELL,
        sim.world.height() * crate::world::UNITS_PER_CELL,
    );
    let laid = movement::follower_des(start, movement::Angle::WEST, track, bound);
    assert_ne!(
        laid,
        movement::follower_des(start, movement::Angle::NORTH, track, bound),
        "the two angles lay the crew on two points"
    );
    assert_eq!(sim.units[unit].guys[1].follow.unwrap().des, laid);
    sim.process_movement(unit);
    let f = sim.units[unit].guys[1].follow.unwrap();
    assert_eq!(
        (f.des, f.des_angle),
        (laid, movement::Angle::WEST),
        "the turned body's frame leaves the arrival's crew point"
    );
    // And without the turn the standing arm's own loop rewrites it, from
    // the facing the body turns to.
    let mut sim2 = skirmish(0);
    let mut u = Unit::new(0, 0, start, 100);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
    ];
    let unit = sim2.add_unit(u);
    sim2.roster.art.tracks.insert(2, track);
    make_mobile(&mut sim2, unit, movement::Angle::EAST);
    // At the type's rate, so the frame's turn stops short of the heading.
    sim2.units[unit].movement.turning.instant_from_stop = false;
    sim2.seat_guys(unit);
    sim2.unit_set_angle(unit, movement::Angle::WEST);
    sim2.process_movement(unit);
    let f = sim2.units[unit].guys[1].follow.unwrap();
    let facing = sim2.units[unit].movement.facing;
    assert_ne!(
        facing,
        movement::Angle::WEST,
        "a half turn takes more than a frame"
    );
    assert_eq!(
        (f.des, f.des_angle),
        (movement::follower_des(start, facing, track, bound), facing),
        "an untouched body's turn tells the crew its new facing"
    );
}

/// **A body that turned this frame leaves its trackless crew owed the
/// arrival's angle** (item 4929, `docs/RECGAME.md` §17.2) — the trackless
/// twin of the test above. `Unit::set_angle`'s `Guy::set_angle@005d9010`
/// writes every crew figure's `des_angle` (`+0x64`) and leaves its angle;
/// guy 0's standing `Guy::move` reaches `do_turn` only with `guy_flags &
/// 2` clear, so on the frame `move_step`'s own turn moved the body the
/// figures keep the arrival's angle, take `Guy::move:55`'s unsettled arm
/// and walk. Row 58's Trebuchet `1/250` (TI 266) on 7026: its three crew
/// print `des_angle` −1741029376 and `stopped` 0, theirs'.
#[test]
fn a_body_turned_this_frame_leaves_its_trackless_crew_owed_the_arrival_s_angle() {
    // `(turned, the crew's stopped, the printed des_angle)`.
    let run = |turned: bool| {
        let mut sim = skirmish(0);
        let start = Pos::new(4000, 400);
        let mut u = Unit::new(0, 0, start, 100);
        // No track for piece 2: the figure is trackless crew.
        u.guys = vec![
            crate::units::anim::Guy::fresh(1),
            crate::units::anim::Guy::fresh(2),
        ];
        let unit = sim.add_unit(u);
        make_mobile(&mut sim, unit, movement::Angle::EAST);
        // At the type's rate, so the standing turn stops short.
        sim.units[unit].movement.turning.instant_from_stop = false;
        sim.seat_guys(unit);
        assert!(sim.units[unit].guys[1].follow.is_none(), "trackless crew");
        sim.units[unit].guys[1].stopped = false;
        if turned {
            // `move_step`'s `do_turn` moved the body (`guy_flags | 2`).
            sim.units[unit].movement.facing = movement::Angle::NORTH;
        }
        // The arrival's `set_angle(mo->angle)`, after that turn.
        sim.unit_set_angle(unit, movement::Angle::WEST);
        sim.process_movement(unit);
        sim.frame += 1;
        let printed = sim.guy_record_bytes(unit, 1);
        let at = 0x64 - 0x8;
        let des = i32::from_le_bytes(printed[at..at + 4].try_into().unwrap());
        (
            sim.units[unit].guys[1].stopped,
            des,
            sim.units[unit].movement.facing.0,
        )
    };
    let (stopped, des, facing) = run(true);
    assert_eq!(facing, movement::Angle::NORTH.0, "a turned body stands");
    assert!(!stopped, "the crew takes the unsettled arm and walks");
    assert_eq!(
        des,
        movement::Angle::WEST.0,
        "the crew prints the arrival's angle"
    );
    // And without the turn guy 0's own `do_turn` closes the pair on the
    // facing it turns to, and the crew stands.
    let (stopped, des, facing) = run(false);
    assert_ne!(facing, movement::Angle::WEST.0, "a half turn takes more");
    assert!(stopped, "a closed pair stands");
    assert_eq!(des, facing, "the crew prints its angle");
}

/// **A tracked crew figure steps on its unit's order speed** (item 1461,
/// `docs/MOVEMENT.md`, "The crew's speed"). `Guy::move`'s tracked branch
/// asks `GuyData::get_speed@005de410`, which is the unit's own
/// `get_speed(x, y, 1)` asked at the figure's point: a computer's guard
/// scales the speed by ten eighths and a human's by nine, before the step's
/// eleven eighths. French East Indies' Senator, `1/67`, stepped its second
/// figure 71 on frame 12791 where the type's base 42 gave 57.
#[test]
fn a_guarding_computer_s_crew_steps_on_the_guard_s_speed() {
    for (human, step) in [(false, 71), (true, 64)] {
        let mut sim = skirmish(0);
        sim.cities.nation[1].human = human;
        let charge = sim.add_unit(Unit::new(1, 1, Pos::new(4000, 400), 100));
        let mut u = Unit::new(1, 2, Pos::new(4000, 400), 100);
        u.guys = vec![
            crate::units::anim::Guy::fresh(1),
            crate::units::anim::Guy::fresh(2),
        ];
        let unit = sim.add_unit(u);
        sim.roster.art.tracks.insert(2, (96, 96));
        make_mobile(&mut sim, unit, movement::Angle::EAST);
        sim.units[unit].movement.speed = 42;
        sim.seat_guys(unit);
        sim.add_guard_order(unit, charge, 0, 0, orders::QueuePos::New);
        // Three hundred short of its point, already facing it, so the
        // frame is not given up to the turn and the step is not a snap.
        let mut f = sim.units[unit].guys[1].follow.expect("the crew has a body");
        f.body.pos = Pos::new(f.des.x - 300, f.des.y);
        f.facing = movement::find_angle(300, 0);
        sim.units[unit].guys[1].follow = Some(f);
        sim.process_follower(unit, 1);
        let after = sim.units[unit].guys[1].follow.unwrap();
        assert_eq!(after.body.last_speed, step, "human {human}");
        assert_ne!(after.body.pos, f.body.pos, "the figure stepped");
    }
}

/// **And a tracked crew figure pays the turning stand of its own**
/// (`docs/ANIM.md` §4.8, item 212) — the frame Great Lakes' word parted at
/// 6463, on a scenario built here rather than borrowed from a capture.
///
/// The figure above walks to its rotated offset over several frames; the
/// frame it *lands* on it is the one that costs. `Guy::move`'s standing arm
/// is per-guy, so the crew figure reaches its own
/// `turn_towards -> do_turn(..., 1)` there, and `do_turn`'s override
/// answers `guy_flags & 8` — which `Guy::init_real@005db6b0:215` sets for
/// every guy of a type that **packs**, whatever the art says. A merchant
/// has no `CHAR_TURN_RIGHT`, so the request falls to `CHAR_DEFAULT` on a
/// figure whose category is the walk, and rolls.
///
/// The control is the same scenario with the type not packing: the mark is
/// taken either way — `turn_towards` is called either way — and only the
/// packing run draws.
#[test]
fn a_crew_figure_of_a_packing_type_pays_the_turning_stand() {
    /// The frame the crew figure lands back on its offset, and what that
    /// frame's `SITE_TURN_STAND` cost.
    fn arrival_draws(packs: bool) -> u32 {
        let mut sim = skirmish(0);
        sim.trace.trace_phases = true;
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 20,
            moves: 40,
            ..crate::UnitType::default()
        });
        sim.tables.unit_types[ty].combat.packs = packs;
        let start = Pos::new(4000, 400);
        let mut u = Unit::new(0, 0, start, 100);
        u.ty = Some(ty);
        u.guys = vec![
            crate::units::anim::Guy::fresh(1),
            crate::units::anim::Guy::fresh(2),
        ];
        let unit = sim.add_unit(u);
        sim.roster.art.tracks.insert(2, (-96, 48));
        make_mobile(&mut sim, unit, movement::Angle::EAST);
        sim.seat_guys(unit);

        // The heading without the snap, which is what every ordinary order
        // passes: guy 0 turns where it stands and rotates the crew's
        // destination the whole width of the offset.
        sim.units[unit].movement.set_heading(movement::Angle::WEST);
        let mut frames = 0;
        loop {
            sim.tick();
            frames += 1;
            assert!(frames < 60, "the crew never arrived");
            let f = sim.units[unit].guys[1].follow.expect("the crew has a body");
            if f.body.pos == f.des && f.facing == f.des_angle {
                break;
            }
        }
        // The last frame's marks: what the stand spent, from the stream's
        // word at the mark to the word at the next one.
        let marks = &sim.trace.phase_marks;
        let at = marks
            .iter()
            .position(|(l, _)| l == crate::units::anim::SITE_TURN_STAND)
            .expect("the crew figure reached Guy::move's standing arm");
        let to = marks.get(at + 1).map_or(sim.rng.seed, |m| m.1);
        let mut r = crate::combat::Rng::new(marks[at].1);
        for n in 0..16 {
            if r.seed == to {
                return n;
            }
            r.roll();
        }
        panic!("the turning stand spent more than fifteen draws");
    }

    assert_eq!(
        arrival_draws(true),
        1,
        "a packing type's crew figure asks for a turn animation it has not \
         got and pays the idle roll"
    );
    assert_eq!(
        arrival_draws(false),
        0,
        "a type that neither packs nor names a turn asks for nothing"
    );
}

/// **Guy 0's standing turn re-slots the crew before the crew's own
/// `Guy::move`** (`docs/AI.md` §118, item 1429) — Great Sahara at Toughest,
/// frame 12538, the Bombard `1/139`.
///
/// `Guy::process` runs `Guy::move` per figure in slot order. Guy 0's
/// standing arm ends in `turn_towards`, whose `do_turn` recurses into the
/// trackless crew and asks each for the turn slot, which a figure with no
/// turn animation answers with the idle — so each crew figure's own
/// `Guy::move`, a step later, finds `cur_anim` no longer the walk and its
/// arrival stand (`0x9c == 8 && 0x9d`) does not fire. A crew figure that
/// had already stopped on the walk is the frame's case: the original draws
/// three times, guy 0's turn and the two crew's `do_turn+0xe5`; this crate
/// drew the crew's two arrival stands first and guy 0's turn last.
#[test]
fn a_standing_turn_re_slots_the_crew_before_its_arrival_stand() {
    let mut sim = skirmish(0);
    sim.trace.trace_phases = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 20,
        moves: 40,
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[ty].combat.packs = true;
    let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
    u.ty = Some(ty);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
        crate::units::anim::Guy::fresh(3),
    ];
    let unit = sim.add_unit(u);
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    // The crew had stopped on the walk, as `1/139`'s two untracked figures
    // had on 12537 (the dump's `stopped` 1, `cur_anim` 8).
    for g in 1..3 {
        sim.units[unit].guys[g].anim = crate::units::anim::WALK;
        sim.units[unit].guys[g].stopped = true;
    }
    // Standing on its destination with the turn owed: the unit's frame
    // hands `guys_follow` the turn's angles, and guy 0 takes it in its place.
    let mut turn = Some((
        movement::Angle::EAST,
        movement::Angle::NORTH,
        movement::Angle::WEST,
    ));
    sim.guys_follow(unit, true, &mut turn);
    assert!(turn.is_none(), "guy 0 took the turn in its place");
    let labels: Vec<&str> = sim
        .trace
        .phase_marks
        .iter()
        .map(|(l, _)| l.as_str())
        .collect();
    assert!(
        !labels.contains(&crate::units::anim::SITE_ARRIVE),
        "no arrival stand after the turn re-slotted the crew: {labels:?}"
    );
    assert!(
        labels.contains(&crate::units::anim::SITE_TURN_CREW),
        "the crew's turn is the recursion's: {labels:?}"
    );
}

/// **A tracked crew figure takes its turn in its own slot, not after the
/// untracked ones** (`docs/AI.md` §136, item 1510) — Great Sahara at
/// Toughest, frame 14512, the Bombard `1/141`.
///
/// Its four figures are guy 0 and guys 1 and 3 untracked and guy 2 tracked
/// (`track_dx 163`). `Guy::process` runs `Guy::move` in slot order, so the
/// original's draws are arrival, arrival, **turn**, arrival — the dump's
/// `end_time` 31 / 15 / 31 / 15 follows the rolls `v1, v0, v2, v0` of
/// indices 38–41 in that order. This crate ran every untracked figure first
/// and the tracked one last: arrival, arrival, arrival, turn, which hands
/// guy 2 the roll that was guy 3's.
#[test]
fn a_tracked_crew_figure_between_untracked_ones_turns_in_its_slot() {
    let mut sim = skirmish(0);
    sim.trace.trace_phases = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 20,
        moves: 40,
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[ty].combat.packs = true;
    let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
    u.ty = Some(ty);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
        crate::units::anim::Guy::fresh(3),
        crate::units::anim::Guy::fresh(4),
    ];
    let unit = sim.add_unit(u);
    sim.roster.art.tracks.insert(3, (163, -24));
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    assert!(sim.units[unit].guys[2].follow.is_some(), "guy 2 is tracked");
    for g in [0, 1, 3] {
        assert!(sim.units[unit].guys[g].follow.is_none(), "guy {g} is not");
        sim.units[unit].guys[g].anim = crate::units::anim::WALK;
        sim.units[unit].guys[g].stopped = true;
    }
    // Guy 2 stands on its offset owed a turn.
    let mut f = sim.units[unit].guys[2].follow.unwrap();
    f.facing = movement::Angle::EAST;
    f.des_angle = movement::Angle::NORTH;
    sim.units[unit].guys[2].follow = Some(f);
    sim.units[unit].guys[2].anim = crate::units::anim::WALK;
    sim.units[unit].guys[2].stopped = true;
    sim.guys_follow(unit, true, &mut None);
    let labels: Vec<&str> = sim
        .trace
        .phase_marks
        .iter()
        .map(|(l, _)| l.as_str())
        .collect();
    let at = |site: &str| labels.iter().position(|l| *l == site);
    let turn = at(crate::units::anim::SITE_TURN_STAND).expect("guy 2 asks for its turn");
    let arrivals: Vec<usize> = labels
        .iter()
        .enumerate()
        .filter(|(_, l)| **l == crate::units::anim::SITE_ARRIVE)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(arrivals.len(), 3, "guys 0, 1 and 3 arrive: {labels:?}");
    assert!(
        arrivals[1] < turn && turn < arrivals[2],
        "the turn is the third figure's draw, between guy 1's arrival and guy 3's: {labels:?}"
    );
}

/// **A siege engine's unpack sets the unit's angle to guy 0's, and every crew
/// figure's `des_angle` from it** (item 1517, `docs/AI.md` §137).
///
/// `Unit::do_cast@005ebfe0`'s unpack arm calls `Unit::set_angle(guy 0's
/// angle)` at `005ecbe0` for **every** unit that unpacks — the rare
/// collector's `good_merchant_spot` and snap sit in front of it, and its
/// `jmp` target is the same instruction. A Bombard that has just arrived
/// and still owes a turn to its march heading (unit angle NORTH, guy 0's
/// body still EAST) unpacks facing EAST: the unit's own angle is brought
/// back to the figure's, the tracked crew figure's `des_angle` follows, and
/// nobody turns. Great Sahara at Toughest's frame 15101 (`1/96`).
#[test]
fn an_unpack_brings_the_units_angle_to_guy_zero_s_and_the_crew_with_it() {
    use crate::orders::{Body, QueuePos};
    let mut sim = skirmish(0);
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 20,
        moves: 40,
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[ty].combat.packs = true;
    let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
    u.ty = Some(ty);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
        crate::units::anim::Guy::fresh(3),
        crate::units::anim::Guy::fresh(4),
    ];
    let unit = sim.add_unit(u);
    sim.roster.art.tracks.insert(3, (163, -24));
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    sim.units[unit].combat.packed = true;
    // The siege row at `craftrules.xml`'s 80, so the first `do_cast`
    // frame is the animation's and not the cast's: with no table the
    // job time read 0 and the unpack landed at once (item 1608).
    sim.orders.spells = vec![crate::orders::SpellType::default(); 55];
    let row = usize::try_from(crate::orders::spell::UNPACK - crate::orders::spell::FIRST).unwrap();
    sim.orders.spells[row].job_time = 80;
    // The unit's own angle is ahead of the figure's: a turn still owed.
    sim.units[unit].movement.heading = movement::Angle::NORTH;
    assert_ne!(
        sim.units[unit].movement.heading, sim.units[unit].movement.facing,
        "the figure is behind the unit"
    );
    sim.add_cast_order_at(unit, crate::orders::spell::UNPACK, QueuePos::New);
    let Some(Body::Cast(c)) = sim.current_order(unit).map(|o| o.body.clone()) else {
        panic!("a cast order")
    };
    sim.do_cast(unit, c);
    let facing = sim.units[unit].movement.facing;
    assert_eq!(facing, movement::Angle::EAST, "guy 0 did not turn");
    assert_eq!(
        sim.units[unit].movement.heading, facing,
        "the unit's angle is guy 0's, not the march's"
    );
    assert_eq!(
        sim.units[unit].guys[2].follow.unwrap().des_angle,
        facing,
        "and the tracked figure's des_angle follows it"
    );
    assert_eq!(
        sim.units[unit].guys[0].anim,
        crate::units::anim::ANIM_UNPACK,
        "and unpacks"
    );
}

/// **A Monarch halves a siege unit's unpack** (item 3390, `docs/AI.md`
/// §294): `Unit::do_cast@005ebfe0`'s pack and unpack clock takes a second
/// `spell_time` step, and every figure's `cur_time` a second tick, for a
/// siege unit with `has_general(0, 0x162)` — run1013's Bombard `1/114`
/// reads `spell_time` 2, 4, … 78 from 13601 and is done on 13640. Out of
/// the Monarch's reach, or not of siege, the clock steps once.
#[test]
fn a_monarch_halves_a_siege_unit_s_unpack() {
    use crate::orders::{Body, QueuePos};
    let unpack_once = |siege: bool, monarch_at: Pos| {
        let mut sim = skirmish(0);
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 20,
            moves: 40,
            ..crate::UnitType::default()
        });
        sim.tables.unit_types[ty].combat.packs = true;
        sim.tables.unit_types[ty].combat.siege = siege;
        let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
        u.ty = Some(ty);
        u.guys = vec![crate::units::anim::Guy::fresh(1)];
        let unit = sim.add_unit(u);
        make_mobile(&mut sim, unit, movement::Angle::EAST);
        sim.seat_guys(unit);
        sim.units[unit].combat.packed = true;
        let hero = sim.add_unit_type(crate::UnitType::default());
        sim.tables.unit_types[hero].cols.unit_flags2 = crate::ai::ai_load::uflags2::FLAG2_GENERAL;
        let mut m = Unit::new(0, 1, monarch_at, 20);
        m.ty = Some(hero);
        m.type_index = 0x162;
        sim.add_unit(m);
        sim.orders.spells = vec![crate::orders::SpellType::default(); 55];
        let row =
            usize::try_from(crate::orders::spell::UNPACK - crate::orders::spell::FIRST).unwrap();
        sim.orders.spells[row].job_time = 80;
        sim.add_cast_order_at(unit, crate::orders::spell::UNPACK, QueuePos::New);
        let Some(Body::Cast(c)) = sim.current_order(unit).map(|o| o.body.clone()) else {
            panic!("a cast order")
        };
        sim.do_cast(unit, c);
        sim.units[unit].spell_time
    };
    assert_eq!(
        unpack_once(true, Pos::new(4200, 400)),
        2,
        "beside its Monarch"
    );
    assert_eq!(unpack_once(true, Pos::new(40000, 400)), 1, "out of reach");
    assert_eq!(unpack_once(false, Pos::new(4200, 400)), 1, "not of siege");
}

/// **The pack arm makes the same call** (`005ecb7e`, item 1517): a unit
/// that packs sets its angle to guy 0's before `CHAR_PACK`, as the unpack
/// arm does, and again for every unit — this arm has no collector's block.
#[test]
fn a_pack_brings_the_units_angle_to_guy_zero_s_too() {
    use crate::orders::{Body, QueuePos};
    let mut sim = skirmish(0);
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 20,
        moves: 40,
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[ty].combat.packs = true;
    let mut u = Unit::new(0, 0, Pos::new(4000, 400), 100);
    u.ty = Some(ty);
    u.guys = vec![
        crate::units::anim::Guy::fresh(1),
        crate::units::anim::Guy::fresh(2),
    ];
    let unit = sim.add_unit(u);
    make_mobile(&mut sim, unit, movement::Angle::EAST);
    sim.seat_guys(unit);
    sim.units[unit].combat.packed = false;
    sim.units[unit].movement.heading = movement::Angle::NORTH;
    sim.add_cast_order_at(unit, crate::orders::spell::PACK, QueuePos::New);
    let Some(Body::Cast(c)) = sim.current_order(unit).map(|o| o.body.clone()) else {
        panic!("a cast order")
    };
    sim.do_cast(unit, c);
    assert_eq!(
        sim.units[unit].movement.heading, sim.units[unit].movement.facing,
        "the unit's angle is guy 0's"
    );
    assert_eq!(
        sim.units[unit].guys[0].anim,
        crate::units::anim::ANIM_PACK,
        "and packs"
    );
}

/// **Three of the six resources are not available from the start, and until
/// they are, a price written in one of them is charged somewhere else**
/// (`docs/COSTS.md`, "Three of the six resources are not available from the
/// start"; `docs/ECONOMY.md`, "Availability, and where a price lands
/// instead").
///
/// `economy::Holdings::available` had been all-true from frame 0 since it
/// existed, so the whole undiscovered-redirect layer under it — read,
/// tabled, and tested against hand-built arrays — never fired in a played
/// game. This is the wiring: [`Sim::sync_goods_available`] writes the two
/// arrays from `type_avail`, and `apply_gained` keeps them there.
///
/// Coinage is the case that found it. It costs `14k/6t`, and an Ancient-age
/// player is charged `(140 × 384) >> 8` = **210 food** and the sixty timber,
/// not a hundred and forty knowledge they have no way to hold.
#[test]
fn a_knowledge_price_lands_in_food_until_the_classical_age() {
    use crate::economy::Resource;
    use crate::tech::{self, TypeDef};

    let mut tree = tech::TechTree::new().with_tuning(&Tuning::RON);
    let ancient = tree.add(TypeDef::age("Ancient Age", 0));
    let classical = tree.add(TypeDef::age("Classical Age", 1).needs(0, ancient));
    // The six goods in `goodrules.xml` order; the last three carry the
    // prerequisite `resourcerules.xml` gives them.
    for (i, name) in ["Food", "Timber", "Wealth", "Knowledge", "Metal", "Oil"]
        .iter()
        .enumerate()
    {
        let mut d = TypeDef::good(name);
        d.tribe_mask = u32::MAX;
        if i >= 3 {
            d = d.needs(0, classical);
        }
        tree.add(d);
    }
    let library = tree.add(TypeDef::building("Library"));
    let mut coinage = TypeDef::plain("Coinage", 1).at(library);
    coinage.cost[Resource::Knowledge.index()] = 140;
    coinage.cost[Resource::Timber.index()] = 60;
    coinage.tribe_mask = u32::MAX;
    let coinage = tree.add(coinage);

    let mut sim = skirmish(0);
    sim.set_tech_tree(tree);
    sim.start_techs(0);

    // Ancient: knowledge, metal and oil are none of the player's business.
    assert_eq!(
        sim.economy.holdings[0].available,
        [true, true, true, false, false, false],
        "knowledge, metal and oil wait for their age"
    );
    assert_eq!(
        sim.economy.holdings[1].available, sim.economy.holdings[0].available,
        "and a player whose `start_techs` was never called has it from \
         `set_tech_tree`, not from a gain"
    );
    assert_eq!(
        sim.economy.holdings[0].discovered, sim.economy.holdings[0].available,
        "for a good the two tests are the same one, which is why the \
         obsolete table never fires in a stock game"
    );
    // Nothing lands in the knowledge slot, and the food slot carries the
    // knowledge price at three halves. The Science penalty this player takes
    // for a tech two levels ahead of its own line (`docs/COSTS.md`, "The
    // discounts") scales both sides alike, so the ratio is the assertion and
    // the two arrays are printed beside it.
    let ancient = sim.tech_price(0, coinage);
    sim.gain_tech(0, classical);
    assert_eq!(sim.economy.holdings[0].available, [true; 6]);
    let classical_price = sim.tech_price(0, coinage);
    let k = Resource::Knowledge.index();
    let f = Resource::Food.index();
    let ti = Resource::Timber.index();
    assert_eq!(
        (ancient[k], classical_price[f]),
        (0, 0),
        "the two slots swap whole: {ancient:?} then {classical_price:?}"
    );
    assert!(classical_price[k] > 0 && ancient[f] > 0);
    assert_eq!(
        ancient[f],
        (classical_price[k] * 384) >> 8,
        "UNDISC_COST_GOOD Food at UNDISC_COST_RATE 3/2: {ancient:?} then \
         {classical_price:?}"
    );
    assert_eq!(
        (ancient[ti], classical_price[ti]),
        (classical_price[ti], ancient[ti]),
        "and the timber half of the price is untouched by either"
    );
}

/// `TypeData::get_cost`'s Incense arm and the lobby's Tech Cost bands on
/// [`Sim::tech_price`] (ledger A-3, item 4865; the packet's numbers are
/// `cost::tests`'): a tech researched at the Temple takes a quarter off for a
/// leader holding Incense, one researched elsewhere nothing; the lobby's
/// setting scales every tech, an age harder.
#[test]
fn incense_cheapens_temple_research_and_the_lobby_s_tech_cost_scales_every_tech() {
    use crate::economy::Resource;
    use crate::tech::{self, TypeDef};

    let mut tree = tech::TechTree::new().with_tuning(&Tuning::RON);
    let temple = tree.add(TypeDef::plain("Temple", 0));
    let ancient = tree.add(TypeDef::age("Ancient Age", 0));
    let mut classical = TypeDef::age("Classical Age", 0).needs(0, ancient);
    classical.cost[Resource::Food.index()] = 20;
    classical.tribe_mask = u32::MAX;
    let classical = tree.add(classical);
    let mut rite = TypeDef::plain("Rite", 0);
    rite.cost[Resource::Food.index()] = 4;
    rite.tribe_mask = u32::MAX;
    rite.where_ = Some(temple);
    let rite = tree.add(rite);
    let mut coinage = TypeDef::plain("Coinage", 0);
    coinage.cost[Resource::Food.index()] = 4;
    coinage.tribe_mask = u32::MAX;
    let coinage = tree.add(coinage);
    tree.roles.temple = Some(temple);

    let mut sim = skirmish(0);
    sim.set_tech_tree(tree);
    let f = Resource::Food.index();
    assert_eq!(sim.ai.lobby.tech_cost, 3, "every header on file");
    // Both 40 food written, both through the science term the same way.
    let plain = sim.tech_price(0, coinage)[f];
    assert_eq!(sim.tech_price(0, rite)[f], plain);
    sim.economy.ledgers[0].rare |= 1 << (economy::INCENSE - economy::BASE_RARE);
    let science = sim.science_ahead(0, rite);
    assert_eq!(
        sim.tech_price(0, rite)[f],
        crate::economy::cost::science_discount(&Tuning::RON, science, 30),
        "Incense at the Temple, 40 -> 30, before the science term"
    );
    assert_eq!(sim.tech_price(0, coinage)[f], plain, "not at the Temple");

    let age = sim.tech_price(0, classical)[f];
    sim.ai.lobby.tech_cost = 7;
    assert_eq!(sim.tech_price(0, coinage)[f], plain * 3 / 2, "half again");
    assert_eq!(sim.tech_price(0, classical)[f], age * 2, "an age, doubled");
    sim.ai.lobby.tech_cost = 1;
    assert_eq!(sim.tech_price(0, coinage)[f], plain * 2 / 3, "a third off");
}

/// `TypeData::get_cost`'s age-behind arm (item 4513): an age priced for a
/// leader one age behind a rival it is not allied with costs 90 %, two or
/// more behind 80 % (`(50 − 10) × 2`), knowledge at its own constant; an
/// ally ahead, or a tech that is not an age, takes nothing. The 2017
/// sample's person paid 180 food for the Classical Age where 200 is the
/// price (run1726, Library `3/2005` on 4320).
#[test]
fn an_age_is_cheaper_for_a_leader_behind_a_rival_it_is_not_allied_with() {
    use crate::economy::{Resource, cost};
    use crate::tech::{self, TypeDef};

    let mut tree = tech::TechTree::new().with_tuning(&Tuning::RON);
    let ancient = tree.add(TypeDef::age("Ancient Age", 0));
    let mut classical = TypeDef::age("Classical Age", 0).needs(0, ancient);
    classical.cost[Resource::Food.index()] = 20;
    classical.cost[Resource::Timber.index()] = 7;
    classical.tribe_mask = u32::MAX;
    let classical = tree.add(classical);
    let mut coinage = TypeDef::plain("Coinage", 0);
    coinage.cost[Resource::Timber.index()] = 60;
    coinage.tribe_mask = u32::MAX;
    let coinage = tree.add(coinage);

    let mut sim = skirmish(0);
    sim.set_tech_tree(tree);
    let full = sim.tech_price(0, classical);
    let plain = sim.tech_price(0, coinage);
    let (f, ti) = (Resource::Food.index(), Resource::Timber.index());
    assert_eq!(
        (full[f], full[ti]),
        (200, 70),
        "level with the rival: {full:?}"
    );

    sim.tech[1].ages = sim.tech[0].ages + 1;
    assert_eq!(sim.ages_behind(0, classical), 1);
    let one = sim.tech_price(0, classical);
    assert_eq!((one[f], one[ti]), (180, 63), "one age behind: {one:?}");
    assert_eq!(
        sim.tech_price(0, coinage),
        plain,
        "a plain tech takes nothing"
    );
    assert_eq!(
        sim.ages_behind(1, classical),
        0,
        "the leader ahead pays full"
    );

    sim.tech[1].ages = sim.tech[0].ages + 2;
    let two = sim.tech_price(0, classical);
    assert_eq!((two[f], two[ti]), (160, 56), "two ages behind: {two:?}");

    sim.set_diplo(0, 1, 2);
    sim.set_diplo(1, 0, 2);
    assert!(sim.is_ally(1, 0));
    assert_eq!(
        sim.tech_price(0, classical),
        full,
        "an ally ahead takes nothing"
    );

    let t = &Tuning::RON;
    assert_eq!(
        cost::age_behind_discount(t, 1, Resource::Knowledge, 100),
        80
    );
    assert_eq!(
        cost::age_behind_discount(t, 2, Resource::Knowledge, 100),
        60
    );
    assert_eq!(cost::age_behind_discount(t, 0, Resource::Food, 123), 123);
}

/// `TypeData::get_cost`'s final-tech ramp (`:1162`–`:1181`, item 4777): a
/// final tech (`is_final_type`, `0x243..0x247`) costs `(100 + RAMP_FINAL ×
/// n) / 100` of its price, `n` the finals `who` holds or is researching —
/// the priced one itself included when it is queued — after the age-behind
/// arm. run1797's who=1 holds the Missile Shield on 4582 and prices
/// Artificial Intelligence at 4950 timber, where 3300 is the price.
#[test]
fn a_final_tech_ramps_against_the_finals_its_leader_holds_or_researches() {
    use crate::economy::Resource;
    use crate::tech::{self, Kind, TypeDef};

    let mut tree = tech::TechTree::new().with_tuning(&Tuning::RON);
    let def = |name: &str, kind: Kind, timber: i32| {
        let mut d = TypeDef::new(name, kind);
        d.cost[Resource::Timber.index()] = timber;
        d.cost[Resource::Knowledge.index()] = timber * 4 / 3;
        d.tribe_mask = u32::MAX;
        d
    };
    let shield = tree.add(def("Missile Shield", Kind::Final, 330));
    let ai = tree.add(def("Artificial Intelligence", Kind::Final, 330));
    let vr = tree.add(def("Virtual Reality", Kind::Final, 330));
    let coinage = tree.add(def("Coinage", Kind::Plain, 60));

    let mut sim = skirmish(0);
    sim.set_tech_tree(tree);
    let (ti, k) = (Resource::Timber.index(), Resource::Knowledge.index());
    let at = |sim: &Sim, t| {
        let p = sim.tech_price(0, t);
        (p[ti], p[k])
    };
    assert_eq!(at(&sim, ai), (3300, 4400), "no final held");
    let plain = sim.tech_price(0, coinage);

    sim.tech[0].tech[shield] = true;
    assert_eq!(at(&sim, ai), (4950, 6600), "the Missile Shield held");
    assert_eq!(
        sim.tech_price(0, coinage),
        plain,
        "a plain tech takes nothing"
    );
    assert_eq!(at(&sim, ai), at(&sim, vr), "every final alike");
    let other = sim.tech_price(1, ai);
    assert_eq!(
        (other[ti], other[k]),
        (3300, 4400),
        "another leader's finals"
    );

    sim.tech[0].queued[vr] = 1;
    assert_eq!(at(&sim, ai), (6600, 8800), "one held, one researching");
    assert_eq!(at(&sim, vr), (6600, 8800), "the queued one counts itself");
}

#[test]
fn reduced_path_counterexample_stops_at_a_combined_final_flag() {
    // Reduced against the original executable from an injected equality-for-
    // bitmask fault. Authored semantic input; no install or capsule required.
    let previous_segment = orders::PathData {
        to: Pos::new(0, 0),
        tolerance: 0,
        flags: 0,
    };
    let current_segment = orders::PathData {
        flags: orders::path_flag::FINAL | orders::path_flag::SIDESTEP,
        ..previous_segment
    };
    let mut unit = Unit::new(0, 0, Pos::new(0, 0), 1);
    unit.path.extend([previous_segment, current_segment]);
    unit.discard_current_path_segment();
    assert_eq!(unit.path, vec![previous_segment]);
}

#[test]
fn salmon_prices_a_sea_unit_and_maize_halves_the_ramp() {
    // `TypeData::get_cost@00664090`'s two rare arms on a unit: Salmon
    // (`:673`–`677`, `+0x6da9 & 1`) takes `SALMON_NAVAL_COST` off a sea
    // unit's price (`+0x218 == 1`), a truncation of its own; Maize
    // (`:622`–`625`, `+0x6da9 & 4`) takes `MAIZE_RAMPING_BONUS` off each
    // ramp term. No capture on disk holds either rare, so the arms rest on
    // the listing (item 2389, `docs/GOLDEN.md` §86).
    let mut sim = skirmish(4);
    let land = sim.add_unit_type(citizen_type());
    let mut ship = citizen_type();
    ship.combat.domain = crate::territory::attrition::Domain::Sea;
    let sea = sim.add_unit_type(ship);
    let salmon = 1 << (economy::SALMON - economy::BASE_RARE);
    let maize = 1 << (economy::MAIZE - economy::BASE_RARE);

    assert_eq!(sim.salmon_cost_discount(0, sea), 0, "no Salmon");
    sim.economy.ledgers[0].rare = salmon;
    assert_eq!(sim.salmon_cost_discount(0, sea), 20);
    assert_eq!(sim.salmon_cost_discount(0, land), 0, "a land unit");
    assert_eq!(sim.salmon_cost_discount(1, sea), 0, "another player");

    sim.roster.muster[0].by_type[land] = 40;
    sim.economy.ledgers[0].rare = 0;
    let plain = sim.price_of(0, land);
    sim.economy.ledgers[0].rare = maize;
    let halved = sim.price_of(0, land);
    sim.economy.ledgers[0].rare = salmon;
    assert_eq!(sim.price_of(0, land), plain, "Salmon leaves a land unit");
    let f = economy::Resource::Food.index();
    assert!(halved[f] < plain[f], "{halved:?} < {plain:?}");
}

/// **An Entrench digs in each idle, armed captain on friendly ground** (item
/// 3919, `SpellType::cast_entrench@00672820`, `docs/GOLDEN.md` §166): of
/// five units inside the caster's radius only the idle combat captain on a
/// cell its owner holds takes the trench, with its heading as the trench's
/// angle; an unarmed one, a busy one, one on an unowned cell and one with an
/// enemy attacker within 0x600 do not — and the caster's own type, which
/// has no attack, never does.
#[test]
fn an_entrench_digs_in_each_idle_armed_captain_on_friendly_ground() {
    let mut sim = arena();
    for y in 0..16 {
        for x in 0..16 {
            sim.world
                .set_owner(Cell::new(x, y), Owner::Player(0), Owner::None);
        }
    }
    // Cell (1, 3) is no one's.
    sim.world
        .set_owner(Cell::new(1, 3), Owner::None, Owner::None);
    let hop = sim.add_unit_type(hoplite_type());
    let unarmed = sim.add_unit_type(UnitType {
        combat: combat::Profile {
            attack: 0,
            ..hoplite_type().combat
        },
        ..hoplite_type()
    });
    let n = movement::Angle::NORTH;
    let g = combatant(&mut sim, 0, unarmed, Pos::new(2000, 2000), n);
    let dug = combatant(&mut sim, 0, hop, Pos::new(2384, 2000), n);
    let busy = combatant(&mut sim, 0, hop, Pos::new(2000, 2384), n);
    let bare = combatant(&mut sim, 0, unarmed, Pos::new(1616, 2000), n);
    let wild = combatant(&mut sim, 0, hop, Pos::new(1000, 2400), n);
    let near = combatant(&mut sim, 0, hop, Pos::new(3400, 2000), n);
    let _foe = combatant(&mut sim, 1, hop, Pos::new(4400, 2000), n);
    // A walking figure down `dug`'s squad chain (`+0x90`): the chain is
    // walked from the captain, and each figure loses its orders.
    let follower = combatant(&mut sim, 0, hop, Pos::new(2480, 2000), n);
    sim.units[follower].captain = false;
    sim.units[dug].o_down = Some(follower);
    sim.order_move(follower, Pos::new(6000, 2000));
    sim.order_move(busy, Pos::new(2000, 6000));
    assert_eq!(sim.world.owner_at(sim.units[wild].pos), Owner::None);
    sim.cast_entrench(g);
    assert!(sim.units[follower].combat.entrenched, "the chain digs in");
    assert!(sim.is_idle(follower), "and its figures lose their orders");
    let unit = &sim.units[dug];
    assert!(unit.combat.entrenched, "the idle armed captain digs in");
    assert_eq!(unit.combat.trench_angle, unit.movement.heading);
    assert_eq!(unit.unit_masks2 & combat::umask2::ANTIPATER_TRENCH, 0);
    for (u, why) in [
        (g, "the caster's type has no attack"),
        (busy, "a unit with an order is not idle"),
        (bare, "no attack, no trench"),
        (wild, "an unowned cell refuses"),
        (near, "an enemy attacker within 0x600 refuses"),
    ] {
        assert!(!sim.units[u].combat.entrenched, "{why}");
    }
    assert!(
        !sim.is_idle(busy),
        "the trench leaves a refused unit's orders"
    );
}

/// **Only a Flamethrower's blow breaks a trench** (item 5152,
/// `docs/COMBAT.md` §7.4; `Object::do_damage@0064a480`, `64bc1b`..`64bc94`):
/// a false `is(0x83, 0)` on the attacker jumps past the arm. A Hoplite's
/// blow that does not kill leaves the target entrenched with its two
/// `unit_masks2` trench bits; a Flamethrower's clears all three. Row 92 of
/// the eighteenth (run2209, 10983): `6/58`, a Marine Infantry, kept its
/// trench under `2/58`'s blow in theirs and lost it in ours.
#[test]
fn only_a_flamethrower_s_blow_breaks_a_trench() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let mut flame_ty = hoplite_type();
    flame_ty.combat.roles |= combat::role::IS_FLAMETHROWER;
    let flame = sim.add_unit_type(flame_ty);
    let w = movement::Angle::WEST;
    let target = combatant(&mut sim, 0, hop, Pos::new(2000, 2000), w);
    let soldier = combatant(&mut sim, 1, hop, Pos::new(2192, 2000), w);
    let flamer = combatant(&mut sim, 1, flame, Pos::new(2192, 2192), w);
    let trench = combat::umask2::ANTIPATER_TRENCH | combat::umask2::MARINE_TRENCH;
    sim.units[target].combat.entrenched = true;
    sim.units[target].unit_masks2 |= trench;
    sim.do_damage(
        Obj::Unit(soldier),
        Obj::Unit(target),
        w,
        false,
        0x100,
        false,
        true,
        1,
    );
    let landed = |sim: &Sim| {
        sim.combat
            .hits
            .iter()
            .filter(|h| h.target == Obj::Unit(target) && h.dealt.whole > 0 && !h.killed)
            .count()
    };
    assert_eq!(landed(&sim), 1, "the blow lands and does not kill");
    assert!(sim.units[target].alive());
    assert!(
        sim.units[target].combat.entrenched,
        "a Hoplite's blow leaves the trench"
    );
    assert_eq!(sim.units[target].unit_masks2 & trench, trench);
    sim.do_damage(
        Obj::Unit(flamer),
        Obj::Unit(target),
        w,
        false,
        0x100,
        false,
        true,
        2,
    );
    assert_eq!(landed(&sim), 2);
    assert!(sim.units[target].alive());
    assert!(
        !sim.units[target].combat.entrenched,
        "a Flamethrower's blow breaks it"
    );
    assert_eq!(sim.units[target].unit_masks2 & trench, 0);
}

/// **An entrenched squad member re-adds its action's own target**
/// (`SpellType::cast_entrench@00672820:110`–`:136`, item 5084): the
/// action's vslot `+0xcc` pair, read before the clear and re-added
/// `QUEUE_NEW` when `ox` is non-negative. A member whose head attack is on
/// one foe, with a mandatory attack on another queued behind it, keeps the
/// head's foe, not the copy's.
#[test]
fn an_entrenched_member_keeps_its_action_s_target_not_the_queued_one() {
    let mut sim = arena();
    for y in 0..16 {
        for x in 0..16 {
            sim.world
                .set_owner(Cell::new(x, y), Owner::Player(0), Owner::None);
        }
    }
    let hop = sim.add_unit_type(hoplite_type());
    let unarmed = sim.add_unit_type(UnitType {
        combat: combat::Profile {
            attack: 0,
            ..hoplite_type().combat
        },
        ..hoplite_type()
    });
    let n = movement::Angle::NORTH;
    let g = combatant(&mut sim, 0, unarmed, Pos::new(2000, 2000), n);
    let dug = combatant(&mut sim, 0, hop, Pos::new(2384, 2000), n);
    let member = combatant(&mut sim, 0, hop, Pos::new(2480, 2000), n);
    sim.units[member].captain = false;
    sim.units[dug].o_down = Some(member);
    let head = combatant(&mut sim, 1, unarmed, Pos::new(2384, 4400), n);
    let queued = combatant(&mut sim, 1, unarmed, Pos::new(2384, 5400), n);
    sim.add_attack_order(
        member,
        Obj::Unit(head),
        crate::orders::QueuePos::New,
        false,
        true,
    );
    sim.add_attack_order(
        member,
        Obj::Unit(queued),
        crate::orders::QueuePos::Last,
        true,
        false,
    );
    assert_eq!(sim.units[member].combat.target, Some(Obj::Unit(queued)));
    sim.cast_entrench(g);
    assert!(sim.units[member].combat.entrenched, "the chain digs in");
    assert_eq!(
        sim.action_attack_target(member),
        Some((Some(Obj::Unit(head)), false)),
        "the head's target, re-added: {:?}",
        sim.units[member].orders
    );
    assert_eq!(sim.units[member].orders.len(), 1);
}

/// **The marines dig in at idle 7, and a step leaves the trench** (item
/// 3661, `check_idle@006032c0:33`–`41`, `move_step@005faf30:60`–`65`): a
/// unit carrying `unit_masks2 & 0x800` takes the trench on the frame its
/// idle count reaches `AMERICANS_MARINE_ENTRENCH` as loaded (5 → 7) and not
/// before, with `0x20000` and its own heading as the trench's angle; a unit
/// without the mark never does; and the trench is not the hard one
/// `fight`'s stand gate honours.
#[test]
fn a_marine_digs_in_at_idle_seven_and_a_step_leaves_the_trench() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let m = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    let plain = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(2000, 1000),
        movement::Angle::NORTH,
    );
    sim.units[m].unit_masks2 |= combat::umask2::MARINE;
    assert_eq!(sim.tables.tuning.marine_entrench_idle(), 7);
    let mut dug = None;
    for f in 0..200 {
        let before = sim.units[m].idle;
        sim.tick();
        let unit = &sim.units[m];
        if unit.combat.entrenched {
            dug.get_or_insert((f, before, unit.idle));
        } else {
            assert!(
                unit.idle < 7 || unit.idle == 0xff,
                "idle {} and no trench",
                unit.idle
            );
        }
        assert!(!sim.units[plain].combat.entrenched, "no mark, no trench");
    }
    let (_, before, at) = dug.expect("the marine dug in");
    assert_eq!((before, at), (6, 7), "the trench comes with idle 7");
    let unit = &sim.units[m];
    assert_ne!(unit.unit_masks2 & combat::umask2::MARINE_TRENCH, 0);
    assert_eq!(unit.combat.trench_angle, unit.movement.heading);
    assert!(
        !sim.hard_trench(m),
        "the marines' own trench is not the hard one"
    );
    sim.units[plain].combat.entrenched = true;
    assert!(sim.hard_trench(plain), "a trench without 0x20000 is");
    // A step leaves it: both bits go.
    sim.order_move(m, Pos::new(1000, 2000));
    run(&mut sim, 5);
    let unit = &sim.units[m];
    assert!(!unit.combat.entrenched);
    assert_eq!(unit.unit_masks2 & combat::umask2::MARINE_TRENCH, 0);
    assert_ne!(
        unit.unit_masks2 & combat::umask2::MARINE,
        0,
        "the mark stays"
    );
}

/// **The marines' boat takes its hits and its speed** (item 3661,
/// `Unit::update_hits@0060e930`, `Unit::update_speed@006055c0`): a unit
/// carrying `unit_masks2 & 0x200` has `AMERICANS_MARINE_HP_BONUS` more hits
/// than its type, and its speed gains the Military level times
/// `AMERICANS_MARINE_SPEED_BONUS` ahead of every percentage.
#[test]
fn the_marines_boat_takes_its_hits_and_its_speed() {
    let mut sim = arena();
    let hop = sim.add_unit_type(hoplite_type());
    let u = combatant(
        &mut sim,
        0,
        hop,
        Pos::new(1000, 1000),
        movement::Angle::NORTH,
    );
    let hits = sim.own_hits(u, hop);
    let speed = sim.own_speed(u, hop);
    assert_eq!(hits, sim.unit_hits(0, hop));
    assert_eq!(speed, sim.type_speed(0, hop));
    sim.units[u].unit_masks2 |= combat::umask2::MARINES;
    assert_eq!(sim.own_hits(u, hop), hits + 70);
    assert_eq!(sim.own_speed(u, hop), speed, "Military 0 adds nothing");
    sim.tech[0].epoch[0] = 3;
    assert_eq!(sim.own_speed(u, hop), speed + 3 * 2);
    assert_eq!(sim.type_speed(0, hop), speed, "the type's own is unmoved");
}

/// **A reused number keeps its dead occupant's `trench_angle`** (item 4907,
/// `docs/CHECKSUM.md` §23.16): `UnitData +0x5c` is zeroed by the
/// constructor alone, so the Transport Galleon that took run1325c's `1/48`
/// reads the angle its Marines predecessor dug in at. A fresh number reads 0.
#[test]
fn a_reused_number_keeps_its_dead_occupants_trench_angle() {
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let a = sim.init_unit(0, citizen, centre_of(Cell::new(5, 5)));
    let o = sim.units[a].index;
    sim.units[a].combat.trench_angle = crate::movement::Angle(0x6f77_0000);
    sim.units[a].health = 0;
    let b = sim.init_unit(0, citizen, centre_of(Cell::new(9, 9)));
    assert_eq!(sim.units[b].index, o, "the next unit takes the dead number");
    assert_eq!(sim.units[b].combat.trench_angle.0, 0x6f77_0000);
    let c = sim.init_unit(0, citizen, centre_of(Cell::new(12, 12)));
    assert_ne!(sim.units[c].index, o);
    assert_eq!(sim.units[c].combat.trench_angle.0, 0, "a fresh number");
}

/// **The `resource` cheat raises no economy flag** (item 4907,
/// `docs/CHECKSUM.md` §23.16): `ConsoleWin::run_cmd`'s case writes the
/// buckets and prints, and `calc_gather`'s `gather_stamp` waits for the
/// grid. run1469's who 2, given its goods on 602, reads 566 on 627.
#[test]
fn the_resource_cheat_raises_no_economy_flag() {
    let mut sim = skirmish(4);
    sim.economy.ledgers[1].dirty = false;
    let before = sim.economy.ledgers[1].bucket[0];
    sim.cheat_resource(1, Some(0), 100);
    assert_eq!(
        sim.economy.ledgers[1].bucket[0],
        before + 100,
        "the bucket moves"
    );
    assert!(!sim.economy.ledgers[1].dirty, "and nothing else");
}

/// **A reused number walks its dead occupant's figure allocation** (item
/// 4451, `docs/CHECKSUM.md` §23.10): `Unit::init@00612100:472`–`484` grows
/// `UnitData::guys.size` to the new crew only when the crew is larger, and
/// nothing shrinks it. run1327's Citizen `1/46` walks `guys.size` 3 on
/// 10930, the number a three-figure Heavy Elephant held until 5101; a
/// fresh number walks its own count, and a larger crew raises the size.
#[test]
fn a_reused_number_walks_its_dead_occupants_figure_allocation() {
    let mut sim = skirmish(4);
    let citizen = sim.add_unit_type(citizen_type());
    let mut elephant = citizen_type();
    elephant.combat.crew_size = 2;
    let elephant = sim.add_unit_type(elephant);
    let sizes = |sim: &Sim, field: &str| -> Vec<(i16, i32)> {
        sim.checksum_guys()
            .ranges
            .iter()
            .filter(|r| r.field == field)
            .map(|r| {
                (
                    r.record,
                    i32::from_le_bytes(r.bytes[0..4].try_into().unwrap()),
                )
            })
            .collect()
    };
    let a = sim.init_unit(0, elephant, centre_of(Cell::new(5, 5)));
    let o = sim.units[a].index;
    assert_eq!(sim.units[a].guys.len(), 3, "three figures");
    assert_eq!(sizes(&sim, "guys.size"), [(o, 3)]);
    sim.units[a].health = 0;
    let b = sim.init_unit(0, citizen, centre_of(Cell::new(9, 9)));
    assert_eq!(sim.units[b].index, o, "the Citizen takes the dead number");
    assert_eq!(sim.units[b].guys.len(), 1, "one figure");
    assert_eq!(sizes(&sim, "guys.length"), [(o, 1)]);
    assert_eq!(
        sizes(&sim, "guys.size"),
        [(o, 3)],
        "the elephant's allocation stands"
    );
    assert_eq!(sizes(&sim, "guys.size..increment"), [(o, 3)]);
    let c = sim.init_unit(0, citizen, centre_of(Cell::new(12, 12)));
    assert_ne!(sim.units[c].index, o);
    assert_eq!(
        sizes(&sim, "guys.size"),
        [(o, 3), (sim.units[c].index, 1)],
        "a fresh number walks its own count"
    );
    sim.units[b].health = 0;
    let replacement = sim.init_unit(0, elephant, centre_of(Cell::new(6, 9)));
    assert_eq!(sim.units[replacement].index, o);
    assert_eq!(
        sim.units[replacement].guys_alloc, 3,
        "one old figure plus two new crew"
    );
    sim.units[replacement].health = 0;
    let next = sim.init_unit(0, elephant, centre_of(Cell::new(7, 9)));
    assert_eq!(sim.units[next].index, o);
    assert_eq!(sim.units[next].guys.len(), 3);
    assert_eq!(
        sim.units[next].guys_alloc, 5,
        "three old figures plus two new crew"
    );
}

/// **A defeated ground owner bleeds nothing** (item 5232, `docs/RECGAME.md`
/// §111): `Unit::process_attrition@005e11a0:64`–`:69` exempts a unit whose
/// ground owner's `leader_flags` lacks bit 1, which `Leader::defeat` clears.
/// Row 103's 15424: who 7 falls to who 6, and theirs ends Flamethrower
/// 6/161's period 12 on its refresh that frame, where ours kept it.
#[test]
fn a_defeated_owner_s_ground_bleeds_nothing() {
    use crate::territory::attrition::{Exempt, Outcome};
    let mut sim = skirmish(1);
    let u = sim.add_unit(Unit::new(0, 0, centre_of(Cell::new(19, 0)), 100));
    assert_eq!(sim.world.owner_at(sim.units[u].pos).player(), Some(1));
    assert!(matches!(sim.attrition_for(u), Outcome::Period { .. }));
    sim.leaders.defeated[1] = true;
    assert_eq!(sim.attrition_for(u), Outcome::Exempt(Exempt::NoOwner));
    assert!(run(&mut sim, 600).is_empty());
    assert_eq!(sim.units[u].health, 100);
}
