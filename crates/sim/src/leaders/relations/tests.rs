use super::Seat;
use crate::{Sim, Tuning, World};

/// Three seats, the lobby defaulting to the harness's (`TEAM_STYLE 1`,
/// no rush rules, Ancient); every seat on team 8 unless given one.
fn three(teams: [i32; 3]) -> (Sim, Vec<Seat>) {
    let sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    let seats = (0..3)
        .map(|w| Seat {
            who: w as crate::Player,
            flags: 1,
            team: teams[w],
        })
        .collect();
    (sim, seats)
}

fn rows(sim: &mut Sim, seats: &[Seat]) -> (Vec<Vec<bool>>, Vec<Vec<bool>>) {
    for w in 0..3 {
        sim.init_diplos(w, seats);
    }
    (sim.leaders.at_war.clone(), sim.leaders.allied.clone())
}

/// The harness lobby's arm, which every start dump on disk prints (item
/// 4046: 633 logs, 1,322 pairs): no teams under a locked style is war
/// off the diagonal, and the diagonal is left alone.
#[test]
fn a_locked_style_with_no_teams_opens_at_war() {
    let (mut sim, seats) = three([8, 8, 8]);
    let (war, ally) = rows(&mut sim, &seats);
    assert_eq!(
        war,
        [
            [false, true, true],
            [true, false, true],
            [true, true, false]
        ]
    );
    assert!(ally.iter().flatten().all(|a| !a));
}

/// Rush rules above the starting age are peace (`RUSH_RULES 10`, the
/// peace pair's lobby — 12 pairs on disk); at or below it, war again.
#[test]
fn rush_rules_above_the_starting_age_open_at_peace() {
    let (mut sim, seats) = three([8, 8, 8]);
    sim.ai.lobby.rush_rules = 10;
    let (war, _) = rows(&mut sim, &seats);
    assert!(war.iter().flatten().all(|w| !w));
    let (mut sim, seats) = three([8, 8, 8]);
    sim.ai.lobby.rush_rules = 1;
    sim.ai.lobby.starting_technology = 1;
    sim.setup().sync_setup_from_lobby();
    let (war, _) = rows(&mut sim, &seats);
    assert!(war[0][1], "a rush row at the starting age is no peace");
}

/// Teammates (the same team in `0..4`) are allied whatever the style;
/// the others follow the style. Reading-only: no capture on disk has a
/// team game.
#[test]
fn teammates_open_allied() {
    let (mut sim, seats) = three([0, 0, 1]);
    let (war, ally) = rows(&mut sim, &seats);
    assert!(ally[0][1] && ally[1][0] && !war[0][1]);
    assert!(war[0][2] && war[2][1] && !ally[2][0]);
}

/// **`treaties` opens at `reveal_map == 3`, or'd with the team bit**
/// (item 5361, `docs/RECGAME.md` §188; `Leader::init@006e3930:191`,
/// `:239`): under a revealed map every seat has met every other from the
/// start, and otherwise only a teammate has. Row 160's state 0 parted on
/// the leaders line without it.
#[test]
fn a_revealed_map_opens_every_seat_met_and_a_normal_one_only_teammates() {
    let (mut sim, seats) = three([0, 0, 1]);
    rows(&mut sim, &seats);
    assert_eq!(sim.leaders.treaties[0], [0, 1, 0]);
    assert_eq!(sim.leaders.treaties[2], [0, 0, 0]);
    let (mut sim, seats) = three([0, 0, 1]);
    sim.ai.lobby.reveal_map = 3;
    rows(&mut sim, &seats);
    assert_eq!(sim.leaders.treaties[0], [0, 1, 1]);
    assert_eq!(sim.leaders.treaties[2], [1, 1, 0]);
}

/// An unlocked style (0, 8 or 11) opens at peace, and a conquest game
/// leaves the matrix as it was. Reading-only.
#[test]
fn an_unlocked_style_opens_at_peace_and_conquest_writes_nothing() {
    for style in [0, 8, 11] {
        let (mut sim, seats) = three([8, 8, 8]);
        sim.ai.lobby.team_style = style;
        let (war, ally) = rows(&mut sim, &seats);
        assert!(
            war.iter().chain(&ally).flatten().all(|b| !b),
            "style {style}"
        );
    }
    let (mut sim, seats) = three([0, 0, 8]);
    sim.ai.lobby.conquest = true;
    sim.leaders.at_war[0][2] = true;
    let (war, ally) = rows(&mut sim, &seats);
    assert!(war[0][2] && !war[2][0] && !ally[0][1]);
}

/// **`Leader::set_diplo@006ec6a0` runs `this`'s armies on every level**
/// (item 4207): a change to war, peace or alliance runs `Armies::
/// diplo_change(a)` — `a`'s armies, never `b`'s — and a same-value set
/// (`a`'s view of `b`) runs nothing. Observed through `Army::process`'s
/// first act, the `human_frame` countdown.
#[test]
fn set_diplo_runs_this_leader_s_armies_on_every_level_and_only_on_a_change() {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.cities.nation[2].human = false;
    let one = sim.init_army(1, None);
    let two = sim.init_army(2, None);
    sim.ai.armies[1].list[one].human_frame = 100;
    sim.ai.armies[2].list[two].human_frame = 100;
    let frames = |s: &Sim| {
        (
            s.ai.armies[1].list[one].human_frame,
            s.ai.armies[2].list[two].human_frame,
        )
    };
    sim.set_diplo(1, 0, 1);
    assert_eq!(frames(&sim), (100, 100), "peace on peace: no change");
    sim.set_diplo(1, 2, 2);
    assert_eq!(frames(&sim), (99, 100), "to alliance: this's armies only");
    assert!(sim.is_ally(1, 2) && !sim.is_enemy(1, 2));
    sim.set_diplo(1, 2, 1);
    assert_eq!(frames(&sim), (98, 100), "to peace");
    assert!(!sim.is_ally(1, 2) && !sim.is_enemy(1, 2));
    sim.set_diplo(1, 2, 0);
    assert_eq!(frames(&sim), (97, 100), "to war");
    assert!(sim.leaders.at_war[1][2] && sim.leaders.at_war[2][1]);
    sim.set_diplo(2, 1, 0);
    assert_eq!(frames(&sim), (97, 100), "war on war: no change");
    sim.set_diplo(2, 1, 1);
    assert_eq!(frames(&sim), (97, 99), "the other side as this");
    sim.declare_war(1, 2);
    assert_eq!(frames(&sim), (96, 99), "declare_war is set_diplo at 0");
    sim.declare_war(1, 2);
    assert_eq!(frames(&sim), (96, 99), "and a repeat is no change");
}

/// **Barbarians at the Gates reaches the tree, the team and the reveal**
/// (item 5405, `docs/RECGAME.md` §196): with `GAME_RULES` 8 the lobby's
/// rule set is the tree's, each seat's `get_team` is its row's team (a
/// team of 8 is its own `who`), a defender (team 0) opens in
/// `starting_technology + starting_technology2`, its objects reach every
/// leader, and its starting goods are the other row's multiple of the
/// unscaled amount the economy score subtracts.
#[test]
fn barbarians_at_the_gates_opens_the_defenders_one_age_up_and_revealed() {
    let (mut sim, seats) = three([0, 1, 8]);
    sim.ai.lobby.game_rules = 8;
    sim.ai.lobby.starting_technology = 0;
    sim.ai.lobby.starting_technology2 = 1;
    sim.ai.lobby.ending_technology = 7;
    sim.ai.lobby.starting_resources2 = 1;
    sim.setup().sync_setup_from_lobby();
    for s in &seats {
        sim.set_team(s.who, s.flags, s.team);
        sim.cities.nation[s.who as usize].human = false;
    }
    let teams: Vec<i32> = (0..3).map(|w| sim.get_team(w)).collect();
    assert_eq!(teams, [0, 1, 2]);
    let ages: Vec<i32> = (0..3)
        .map(|w| {
            sim.tables
                .tech_tree
                .starting_age(&sim.tables.setup, &sim.tech[w])
        })
        .collect();
    assert_eq!(ages, [1, 0, 0]);
    assert_eq!(sim.seen_ally_reach(0), 0b111);
    assert_eq!(sim.seen_ally_reach(1), 0b010);
    for g in 0..crate::economy::RESOURCES {
        let base = sim.starting_good_unscaled(g);
        assert_eq!(sim.starting_good(0, g), 2 * base, "good {g}");
        assert_eq!(sim.starting_good(1, g), base, "good {g}");
    }
    assert!((0..crate::economy::RESOURCES).any(|g| sim.starting_good_unscaled(g) != 0));
    // Under the standard rules nobody defends.
    sim.ai.lobby.game_rules = 1;
    sim.setup().sync_setup_from_lobby();
    assert_eq!(
        sim.tables
            .tech_tree
            .starting_age(&sim.tables.setup, &sim.tech[0]),
        0
    );
    assert_eq!(sim.seen_ally_reach(0), 0b001);
}

/// Four seats at peace with each other, 0 allied to 1.
fn four_at_peace() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 4);
    for a in 0..4 {
        for b in (0..4).filter(|&b| b != a) {
            sim.leaders.at_war[a][b] = false;
        }
    }
    sim.make_allies(0, 1);
    sim
}

/// **An alliance that leaves nobody outside it ends the game** (item 5529,
/// `Leader::set_diplo@006ec6a0:117`-`:137`): the live leaders that are
/// neither of the two and allied with neither are counted, and at none
/// `this` wins by conquest and `semaphore` bit 0x16 ends the game. A
/// defeated stranger is not counted, a live one is.
#[test]
fn an_alliance_that_leaves_nobody_outside_it_ends_the_game() {
    let mut sim = four_at_peace();
    sim.set_diplo(2, 0, 2);
    assert!(!sim.game_over(), "slot 3 stands outside");
    assert!(sim.leaders.endgame.iter().all(|e| !e.won));

    // 3 allies 2: 0 is 2's ally, and 1, allied with 0 alone, is outside.
    let mut open = sim.clone();
    open.set_diplo(3, 2, 2);
    assert!(!open.game_over(), "slot 1 is allied with neither");

    // The stranger defeated: the pair's alliance ends it.
    let mut sim = four_at_peace();
    sim.make_allies(2, 1);
    sim.leaders.defeated[3] = true;
    sim.set_diplo(2, 0, 2);
    assert!(sim.game_over());
    let won: Vec<_> = sim.leaders.endgame.iter().map(|e| e.won).collect();
    assert_eq!(won, [true, true, true, false]);
    let by: Vec<_> = sim.leaders.endgame.iter().map(|e| e.victory_type).collect();
    assert_eq!(by[..3], [0, 0, 0], "by conquest");
}

/// **The count asks for an ally of either; the cascade asks for an ally of
/// each winner in turn** (`Leader::victory@006ec9b0:55`-`:68`, whose gate is
/// `leader_flags & 3 == 3` alone, and `Leader::defeat@006ecb00`'s guard,
/// `& 0x40` alone: neither asks whether a leader has won). So where the
/// allies of `this` are not each other's, a leader can win and then fall.
#[test]
fn allies_of_one_side_alone_win_and_fall_by_the_cascade() {
    let end = |s: &Sim, w: usize| (s.leaders.endgame[w].won, s.leaders.defeated[w]);
    // 2 allies 0, whose other ally is 1. 2 wins, then 0, then 1, whose step
    // defeats 2; back in 2's own step 1 is no ally and falls.
    let mut sim = four_at_peace();
    sim.leaders.defeated[3] = true;
    sim.set_diplo(2, 0, 2);
    assert!(sim.game_over());
    let ends = [0, 1, 2].map(|w| end(&sim, w));
    assert_eq!(ends, [(true, false), (true, true), (true, true)]);

    // 2 allies 1, and 0 is met first: it falls before 1 can carry it.
    let mut sim = four_at_peace();
    sim.leaders.defeated[3] = true;
    sim.set_diplo(2, 1, 2);
    let ends = [0, 1, 2].map(|w| end(&sim, w));
    assert_eq!(ends, [(false, true), (true, false), (true, false)]);
}

/// A set that changes nothing, a peace and a war end nothing.
#[test]
fn only_a_new_alliance_ends_the_game() {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 2);
    sim.make_allies(0, 1);
    sim.set_diplo(0, 1, 2);
    assert!(!sim.game_over(), "allied already");
    sim.set_diplo(0, 1, 1);
    assert!(!sim.game_over(), "a peace");
    sim.set_diplo(0, 1, 0);
    assert!(!sim.game_over(), "a war");
    sim.set_diplo(1, 0, 2);
    assert!(sim.game_over());
}

/// Leaders with the technology `ALLY_LOS` asks for (Mathematics, `docs/LEADERS.md` §10.2) in the tree, and held by
/// `holders`, under `reveal_map` 0.
fn no_ally_los(mut sim: Sim, holders: &[usize]) -> Sim {
    let mut tree = sim.tables.tech_tree.clone();
    let math = tree.types.len();
    tree.types.push(crate::tech::TypeDef::new(
        "Mathematics",
        crate::tech::Kind::Final,
    ));
    tree.roles.ally_los_preq = Some(math);
    sim.set_tech_tree(tree);
    for (w, p) in sim.tech.iter_mut().enumerate() {
        p.tech.resize(math + 1, false);
        p.tech[math] = holders.contains(&w);
    }
    sim.ai.lobby.reveal_map = 0;
    sim
}

/// **Under `REVEAL_MAP` 0 an alliance lends its sight to the side that holds `ALLY_LOS`'s technology, and to no
/// other** (item 5623, `Leader::set_diplo@006ec6a0:105`-`:109`: `has_preq` is asked of each leader for its own mask);
/// leaving it takes the bit whatever is held.
#[test]
fn an_alliance_lends_its_sight_to_the_side_that_holds_ally_los() {
    let (sim, _) = three([8, 8, 8]);
    let mut sim = no_ally_los(sim, &[1]);
    let masks = |sim: &Sim| [0, 1].map(|w: usize| sim.ai.ai[w].census.ally_mask);
    for w in 0..2 {
        sim.ai.ai[w].census.ally_mask = 1 << w;
    }
    sim.set_diplo(0, 1, 2);
    assert_eq!(masks(&sim), [0b01, 0b11], "the holder alone");
    sim.set_diplo(0, 1, 1);
    assert_eq!(masks(&sim), [0b01, 0b10], "and it leaves with the alliance");
    sim.ai.lobby.reveal_map = 1;
    sim.set_diplo(0, 1, 2);
    assert_eq!(masks(&sim), [0b11, 0b11], "the lobby lends it to both");
}

/// **`Leader::init`'s arm asks the same two** (item 5623, `Leader::init@006e3930:229`-`:235`).
#[test]
fn a_start_s_teammate_is_in_the_mask_of_a_leader_that_holds_ally_los() {
    let run = |holders: &[usize], reveal: i32| {
        let (sim, seats) = three([0, 0, 0]);
        let mut sim = no_ally_los(sim, holders);
        sim.ai.lobby.reveal_map = reveal;
        rows(&mut sim, &seats);
        [0, 1, 2].map(|w: usize| sim.ai.ai[w].census.ally_mask)
    };
    assert_eq!(run(&[], 0), [0b001, 0b010, 0b100], "neither");
    assert_eq!(run(&[2], 0), [0b001, 0b010, 0b111], "the holder alone");
    // Each reads the rows of those before it: `is_ally` is both ways.
    assert_eq!(run(&[], 1), [0b001, 0b011, 0b111], "the lobby's");
}

/// **A technology lost owes the border pass and rewrites the ally byte** (item 5707, `Leader::fix_tech_flags@006d2480`,
/// `docs/RECGAME.md` §282): from `set_age` and `set_epoch` alike, for the loser alone. **An age lost** writes the ages
/// left on every building of its leader's (`lose_tech@006d2850`), one taken from a player further on with them.
#[test]
fn a_technology_lost_owes_the_borders_and_an_age_lost_writes_every_building() {
    use crate::tech::{Kind, Line, TechTree, TypeDef};
    let game = || {
        let (mut sim, _) = three([8, 8, 8]);
        let mut tree = TechTree::new();
        for n in 0..3 {
            tree.add(TypeDef::new("age", Kind::Age(n)));
            let line = Line::Science;
            tree.add(TypeDef::new("science", Kind::Epoch { line, level: n }));
        }
        tree.roles.ally_los_preq = tree.epochs[3][1];
        sim.set_tech_tree(tree);
        for p in &mut sim.tech {
            p.tech.iter_mut().for_each(|t| *t = true);
            (p.ages, p.epochs, p.epoch) = (3, 3, [0, 0, 0, 3]);
        }
        for w in 0..2 {
            let b = sim.add_building(w, crate::Pos::new(0, 0), 1);
            sim.buildings[b].max_age_floor = 5;
        }
        sim.make_allies(0, 1);
        for w in 0..3 {
            sim.ai.ai[w].census.ally_mask = 0b100;
        }
        sim.in_play = true;
        sim.territory.borders_fixed = false;
        sim
    };
    let state = |s: &Sim| {
        (
            [0, 1].map(|w: usize| s.ai.ai[w].census.ally_mask),
            s.territory.borders_fixed,
            [0, 1].map(|b| s.build_max_age(b)),
        )
    };
    let mut sim = game();
    sim.set_leader_epoch(0, 3, 3);
    assert_eq!(state(&sim), ([0b100, 0b100], false, [5, 5]), "nothing lost");
    sim.set_leader_epoch(0, 3, 2);
    assert_eq!(state(&sim), ([0b011, 0b100], true, [5, 5]), "the bit kept");
    sim.set_leader_epoch(0, 3, 1);
    assert_eq!(state(&sim), ([0b001, 0b100], true, [5, 5]), "the bit lost");
    let mut sim = game();
    sim.set_leader_age(0, 2);
    assert_eq!(state(&sim), ([0b011, 0b100], true, [2, 5]), "an age lost");
}

/// **A Military level lost leaves the population cap where it stood** (item 5724, `docs/RECGAME.md` §287): nothing on
/// `Leader::set_epoch@006d26f0`'s loss calls `calc_pop_cap`, run on run1962's and run2906's own leaders. The cap falls
/// at the next of its own callers for that leader, a Granary technology gained being one (`gain_tech@006dcb60:510`-
/// `:521`), a city of its own founded or closed another, and another leader's leaves it. **A level gained computes it on the spot**.
#[test]
fn a_lost_level_leaves_the_cap() {
    use crate::tech::{Kind, Line, TechTree, TypeDef};
    let (mut sim, _) = three([8, 8, 8]);
    let mut tree = TechTree::new();
    let line = Line::Military;
    for n in 0..3 {
        tree.add(TypeDef::new("military", Kind::Epoch { line, level: n }));
    }
    let granary = tree.add(TypeDef::new("granary", Kind::Final));
    tree.roles.granary_preq[0] = Some(granary);
    sim.set_tech_tree(tree);
    let of = sim.tables.tuning.pop_cap;
    let caps = |s: &Sim| [0, 1].map(|w: usize| s.roster.muster[w].cap);
    for w in 0..2 {
        sim.set_leader_epoch(w, 0, 3);
    }
    assert!(of[1] < of[3] && of[0] < of[1]);
    assert_eq!(caps(&sim), [of[3], of[3]], "gained");
    sim.set_leader_epoch(0, 0, 0);
    assert_eq!(sim.tech[0].epoch[0], 0);
    assert_eq!(caps(&sim), [of[3], of[3]], "lost, and the cap stands");
    sim.gain_tech(1, granary);
    sim.sync_pop_cities(1);
    assert_eq!(caps(&sim), [of[3], of[3]], "another leader's cause");
    sim.set_leader_epoch(0, 0, 1);
    assert_eq!(caps(&sim), [of[1], of[3]], "a level gained computes it");
    sim.set_leader_epoch(0, 0, 0);
    assert_eq!(caps(&sim), [of[1], of[3]], "lost again");
    sim.gain_tech(0, granary);
    assert_eq!(caps(&sim), [of[0], of[3]], "its own cause");
    sim.set_leader_epoch(1, 0, 0);
    assert_eq!(caps(&sim), [of[0], of[3]], "the other's lost");
    sim.sync_pop_cities(1);
    assert_eq!(caps(&sim), [of[0], of[0]], "and a city of its own");
}

/// **A Granary technology that comes free computes the cap as its own gain does** (item 5727, `docs/RECGAME.md` §287):
/// `gain_tech@006dcb60:1789` gains an Egyptian's by a whole `gain_tech`. Run in the original with the Military level
/// taken first: run2365's Egyptian gains Laws of Nature, 125 to 25; its leader of tribe 15, the same gain, stays at 125.
#[test]
fn a_free_granary_technology_computes_the_cap() {
    use crate::tech::{FreeRule, Gate, Kind, Line, Shape, TechTree, TypeDef};
    let (mut sim, _) = three([8, 8, 8]);
    let mut tree = TechTree::new();
    let line = Line::Military;
    for n in 0..3 {
        tree.add(TypeDef::new("military", Kind::Epoch { line, level: n }));
    }
    let outer = tree.add(TypeDef::new("laws of nature", Kind::Final));
    let granary = tree.add(TypeDef::new("crop rotation", Kind::Final).needs(0, outer));
    tree.roles.granary_preq[1] = Some(granary);
    tree.free_rules.push(FreeRule {
        gate: Gate::Power(7),
        enabled: 1,
        candidates: vec![granary],
        shape: Shape::PreqMatchUnowned,
    });
    sim.set_tech_tree(tree);
    for w in 0..2 {
        sim.tech[usize::from(w)].has_city = true;
        sim.set_leader_epoch(w, 0, 3);
        sim.set_leader_epoch(w, 0, 0);
    }
    sim.tech[0].power = Some(7);
    sim.tech[1].power = Some(15);
    let of = sim.tables.tuning.pop_cap;
    let caps = |s: &Sim| [0, 1].map(|w: usize| s.roster.muster[w].cap);
    assert_eq!(caps(&sim), [of[3], of[3]], "lost, and the cap stands");
    sim.gain_tech(0, outer);
    sim.gain_tech(1, outer);
    assert_eq!(
        [0, 1].map(|w: usize| sim.tech[w].tech[granary]),
        [true, false]
    );
    assert_eq!(caps(&sim), [of[0], of[3]], "the Egyptian's came with it");
}

/// **A Spaniard who loses a level loses the map** (item 5745, `docs/RECGAME.md` §192): `leader_flags & 0x1000` is a
/// stored bit. `Leader::fix_tech_flags@006d2480` writes it from Electronics alone, so any technology lost takes the
/// nation's; run on five packets' own Spaniards (`pass-1242/runner-4/spanish.py`, `pass-1243/runner-3/found.py`),
/// where `was_seen` answers by the fog behind it.
///
/// The controls: one who holds Electronics, one who loses nothing, and another leader's loss.
#[test]
fn a_spaniard_who_loses_a_level_loses_the_map() {
    use crate::cities::nations::power::SPANISH;
    use crate::tech::{Kind, Line, TechTree, TypeDef};
    let game = || {
        let mut world = World::new(8, 8);
        world.fill_region(
            crate::world::Terrain::Land,
            crate::Cell::new(0, 0),
            crate::Cell::new(7, 7),
        );
        assert!(world.set_fog(vec![0; 8 * 8 * 4]));
        let mut sim = Sim::new(Tuning::RON, world, 3);
        let mut tree = TechTree::new();
        for n in 0..4 {
            let line = Line::Science;
            tree.add(TypeDef::new("science", Kind::Epoch { line, level: n }));
        }
        let electronics = tree.add(TypeDef::new("electronics", Kind::Final));
        tree.roles.explore_map_preq = Some(electronics);
        sim.set_tech_tree(tree);
        for w in [0, 1] {
            sim.setup().set_tribe(w, SPANISH as i64);
            sim.set_leader_epoch(w, 3, 4);
        }
        (sim, electronics)
    };
    let map = |s: &Sim| [0, 1, 2].map(|w| (s.sees_every_cell_bit(w), s.was_seen_fog(11, 11, w)));
    let (yes, no) = ((true, true), (false, false));
    let (mut sim, electronics) = game();
    let mut holder = sim.clone();
    assert_eq!(map(&sim), [yes, yes, no], "the setup's");
    sim.set_leader_epoch(1, 3, 4);
    assert_eq!(map(&sim), [yes, yes, no], "nothing lost");
    holder.gain_tech(1, electronics);
    holder.set_leader_epoch(1, 3, 3);
    assert_eq!(map(&holder), [yes, yes, no], "Electronics held");
    sim.set_leader_epoch(1, 3, 3);
    assert_eq!(map(&sim), [yes, no, no], "a level lost");
    sim.set_leader_epoch(1, 3, 4);
    assert_eq!(map(&sim), [yes, no, no], "the level again, and no map");
}
