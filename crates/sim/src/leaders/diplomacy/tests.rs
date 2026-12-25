use crate::{Sim, Tuning, World};

/// The peace pair's shape (`docs/AI.md` §220): who=1 a computer at
/// difficulty 3, who=0 a human it has met, `TEAM_STYLE 1`, five
/// minutes' peace, no shared region and no buildings.
fn peace_pair() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 2);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.ai.lobby.team_style = 1;
    sim.ai.lobby.difficulty = 3;
    sim.ai.lobby.rush_rules = 10;
    sim.ai.lobby.rush_minutes = 5;
    sim.leaders.treaties[1][0] = 1;
    sim
}

/// who=1's view of who=0 is taken on 448, 960, 1472, 1984, … — the
/// period 512 while `agendas & 8` is clear, phased by `(t + who·8)·8`
/// — and on no other frame; a target not yet met is never visited.
#[test]
fn a_pair_is_viewed_once_a_period_on_its_own_phase() {
    let mut sim = peace_pair();
    let mut fired = Vec::new();
    for f in 0..2100 {
        sim.frame = f;
        let before = sim.ai.ai[0].got_diplo_message;
        sim.diplomacy(1);
        if sim.ai.ai[0].got_diplo_message != before || sim.ai.ai[1].strong[0] != 0 {
            fired.push(f);
            sim.ai.ai[0].got_diplo_message = 0;
            sim.ai.ai[1].strong[0] = 0;
            sim.leaders.agendas[1][0] = 0;
        }
    }
    assert_eq!(fired, [448, 960, 1472, 1984]);
    sim.leaders.treaties[1][0] = 0;
    sim.frame = 2496;
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[1].strong[0], 0, "an unmet target is skipped");
}

/// Run849's block 1985: `aggression` 1 (difficulty > 1, one
/// non-ally), `strong` `1 << 5` (difficulty 3 against a human, no
/// building line), and with war not yet allowed the one message:
/// `agendas |= 0x40`, the receiver stamped with the frame. A second
/// view inside 450 frames of the stamp, or with `0x40` set, sends none.
#[test]
fn the_peace_arm_sends_one_message_and_stamps_the_receiver() {
    let mut sim = peace_pair();
    sim.frame = 1984;
    assert!(!sim.war_allowed(), "1984 is inside the five minutes");
    let seed = sim.rng.seed;
    sim.diplomacy(1);
    assert_ne!(sim.rng.seed, seed, "the peace coin draws");
    assert_eq!(sim.ai.ai[1].aggression[0], 1);
    assert_eq!(sim.ai.ai[1].strong[0], 1 << 5);
    assert_eq!(sim.ai.ai[1].weak[0], 0);
    assert_eq!(sim.leaders.agendas[1][0], 0x40);
    assert_eq!(sim.ai.ai[0].got_diplo_message, 1984);
    assert_eq!(
        sim.ai.ai[1].got_diplo_message, 0,
        "the stamp is the target's"
    );

    // Inside the quiet window, a cleared bit sends nothing.
    sim.leaders.agendas[1][0] = 0;
    sim.frame = 1984 + 512 - 64; // not on the phase: nothing at all
    sim.diplomacy(1);
    assert_eq!(sim.leaders.agendas[1][0], 0);
    sim.ai.ai[0].got_diplo_message = 1984 + 100;
    sim.frame = 2496;
    sim.diplomacy(1);
    assert_eq!(
        sim.leaders.agendas[1][0], 0,
        "the receiver heard one 412 frames ago"
    );

    // At difficulty 1 nothing raises `aggression` and nothing is sent.
    let mut sim = peace_pair();
    sim.ai.lobby.difficulty = 1;
    sim.frame = 1984;
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[1].aggression[0], 1, "team style 1 still sets it");
    assert_eq!(sim.ai.ai[1].strong[0], 0, "no human bonus below 3");
}

/// **Team style 7 with no team-8 leader in the pair** (item 5631,
/// `docs/RECGAME.md` §255; `6bdf25`–`6bdf78`): a stranger is wanted at war
/// and an ally never, and the pass goes on to the tail — the one message at
/// peace, the quiet coin at an ally. At difficulty 1 no earlier arm raises
/// `aggression`. A team-8 leader on either side is not wanted by this arm.
#[test]
fn style_7_without_a_neutral_takes_style_1_s_arm_and_the_tail() {
    let pass = |style: u8, teams: [i32; 2], allied: bool| {
        let mut sim = peace_pair();
        sim.ai.lobby.difficulty = 1;
        sim.ai.lobby.team_style = style.into();
        sim.leaders.team = teams.to_vec();
        sim.frame = 1984;
        if allied {
            sim.leaders.allied[0][1] = true;
            sim.leaders.allied[1][0] = true;
            // `agendas & 8` is a period of 2,048, whose phase is 1,792.
            sim.leaders.agendas[1][0] = 8;
            sim.frame = 1792;
        }
        let seed = sim.rng.seed;
        sim.diplomacy(1);
        (
            sim.ai.ai[1].aggression[0],
            sim.leaders.agendas[1][0],
            sim.ai.ai[0].got_diplo_message,
            sim.rng.seed != seed,
        )
    };
    assert_eq!(pass(7, [0, 1], false), (1, 0x40, 1984, false), "a stranger");
    assert_eq!(pass(7, [1, 1], true), (0, 8, 0, true), "an ally");
    for (teams, allied) in [([0, 1], false), ([1, 1], true)] {
        assert_eq!(pass(7, teams, allied), pass(1, teams, allied), "style 1's");
    }
    // A team-8 target is not wanted by this arm, nor by its own walk; a team-8
    // `me` at war with nobody wants its stranger (item 5641, cell K6).
    for (teams, want) in [([0, 8], 1), ([8, 0], 0), ([8, 8], 0)] {
        assert_eq!(pass(7, teams, false).0, want, "a team-8 leader, {teams:?}");
    }
}

/// Run855's block 4538: `diplos` 0 both ways between who=0 and
/// who=1, written on 4500 and on no other frame; an ally keeps its
/// peace, a rule of 8 or below declares nothing, and team style 0
/// leaves the declaring to `Leader::diplomacy`.
#[test]
fn the_peace_s_end_declares_war_both_ways_on_its_one_frame() {
    let mut sim = peace_pair();
    for f in [4499, 4501] {
        sim.frame = f;
        sim.end_the_peace();
        assert!(
            !sim.leaders.at_war[0][1] && !sim.leaders.at_war[1][0],
            "frame {f}"
        );
    }
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(sim.leaders.at_war[0][1] && sim.leaders.at_war[1][0]);
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (0, 0));

    let mut sim = peace_pair();
    sim.leaders.allied[0][1] = true;
    sim.leaders.allied[1][0] = true;
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(
        !sim.leaders.at_war[0][1] && !sim.leaders.at_war[1][0],
        "allies keep it"
    );

    let mut sim = peace_pair();
    sim.leaders.allied[0][1] = true; // one way only: not `is_ally`
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(sim.leaders.at_war[0][1] && sim.leaders.at_war[1][0]);
    assert_eq!(sim.diplos(1, 0), 0);

    let mut sim = peace_pair();
    sim.ai.lobby.rush_rules = 8;
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(!sim.leaders.at_war[0][1], "an age rule ends no clock");

    let mut sim = peace_pair();
    sim.ai.lobby.team_style = 0;
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(!sim.leaders.at_war[0][1], "style 0 declares in `diplomacy`");
}

/// **An age rule's own age declares war on its gain** (item 5466,
/// `docs/RECGAME.md` §205; `Leader::gain_tech@006dcb60:196`, `:2314`). Row
/// 1059 (`RUSH_RULES` 5): who 7 takes the Industrial Age on 20,875, and on
/// 20,876 every pair's `diplos` is 0 and every `attrition_stamp` 0 in the
/// original. Under rule 5 the Enlightenment Age declares nothing; the
/// Industrial Age declares both ways and zeroes the stamps; it declares
/// nothing once war is already allowed, nor under team style 0.
#[test]
fn an_age_rule_s_own_age_declares_war_on_its_gain() {
    let rule5 = || {
        let mut sim = peace_pair();
        sim.ai.lobby.rush_rules = 5;
        sim.ai.lobby.rush_minutes = 0;
        let mut tree = crate::tech::TechTree::new();
        for (n, name) in [
            "Classical",
            "Medieval",
            "Gunpowder",
            "Enlightenment",
            "Industrial",
            "Modern",
            "Information",
        ]
        .into_iter()
        .enumerate()
        {
            tree.add(crate::tech::TypeDef::age(name, n as u8));
        }
        sim.set_tech_tree(tree);
        sim.leaders.tallies[0].attrition_stamp = 18_616;
        sim.leaders.tallies[1].attrition_stamp = 20_351;
        sim
    };
    let age = |sim: &Sim, n: usize| sim.tables.tech_tree.ages[n].expect("the age's type");

    let mut sim = rule5();
    let enlightenment = age(&sim, 3);
    sim.gain_tech(1, enlightenment);
    assert!(!sim.leaders.at_war[0][1] && !sim.leaders.at_war[1][0]);
    assert_eq!(sim.leaders.tallies[0].attrition_stamp, 18_616);

    let mut sim = rule5();
    let industrial = age(&sim, 4);
    sim.gain_tech(1, industrial);
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (0, 0));
    assert_eq!(
        (
            sim.leaders.tallies[0].attrition_stamp,
            sim.leaders.tallies[1].attrition_stamp
        ),
        (0, 0)
    );

    let mut sim = rule5();
    sim.tech[0].ages = 5;
    sim.gain_tech(1, industrial);
    assert!(
        !sim.leaders.at_war[0][1],
        "war already allowed declares nothing"
    );

    let mut sim = rule5();
    sim.ai.lobby.team_style = 0;
    sim.gain_tech(1, industrial);
    assert!(!sim.leaders.at_war[0][1], "teams unlocked declare nothing");
}

/// **A defeated leader is still in play for the rush rules** (item 5481,
/// the ledger's A-15 row; `docs/RECGAME.md` §205). `Leader::defeat@006ecb00:63`
/// clears `leader_flags & 2`, sets `0x40` and leaves `1`; `Game::current_age
/// @005946d0:12`–`:46` and both walks of the declared war — `Leader::gain_tech
/// @006dcb60:2327`, `:2334` and `Game::do_frame@00591ef0`'s timed arm — ask
/// `& 1` alone. So a leader defeated before the rule's age is declared on at
/// the age, and its own age still counts toward the war being allowed.
#[test]
fn a_defeated_leader_is_still_in_play_for_the_rush_rules() {
    let rule5 = || {
        let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
        sim.cities.nation[0].human = true;
        sim.ai.lobby.team_style = 1;
        sim.ai.lobby.rush_rules = 5;
        let mut tree = crate::tech::TechTree::new();
        for (n, name) in [
            "Classical",
            "Medieval",
            "Gunpowder",
            "Enlightenment",
            "Industrial",
            "Modern",
            "Information",
        ]
        .into_iter()
        .enumerate()
        {
            tree.add(crate::tech::TypeDef::age(name, n as u8));
        }
        sim.set_tech_tree(tree);
        sim.leaders.defeated[2] = true;
        sim
    };
    let industrial = |sim: &Sim| sim.tables.tech_tree.ages[4].expect("the age's type");

    // The age's war is declared on the defeated leader, both ways.
    let mut sim = rule5();
    let t = industrial(&sim);
    sim.gain_tech(1, t);
    assert_eq!((sim.diplos(1, 2), sim.diplos(2, 1)), (0, 0));
    assert_eq!((sim.diplos(0, 2), sim.diplos(2, 0)), (0, 0));

    // The defeated leader's own age counts toward `current_age`.
    let mut sim = rule5();
    sim.tech[2].ages = 5;
    assert!(sim.war_allowed(), "a defeated leader's age allows the war");
    let t = industrial(&sim);
    sim.gain_tech(1, t);
    assert!(
        !sim.leaders.at_war[0][1],
        "war already allowed declares nothing"
    );

    // The timed rule's walk asks the same bit.
    let mut sim = rule5();
    sim.ai.lobby.rush_rules = 10;
    sim.ai.lobby.rush_minutes = 5;
    sim.frame = 4500;
    sim.end_the_peace();
    assert_eq!((sim.diplos(0, 2), sim.diplos(2, 1)), (0, 0));
}

/// **The walk zeroes the seated slots' stamps, and ours holds no other**
/// (item 5489): `Game::do_frame@00591ef0:224` and
/// `Leader::gain_tech@006dcb60:2327` write `+0x1f4` under `leader_flags &
/// 1`. Slot 1 is defeated, which leaves the bit. A slot whose first flag
/// word is clear has no tally for the walk to reach.
#[test]
fn the_peace_s_end_zeroes_every_seated_stamp_and_ours_holds_no_other() {
    let mut sim = peace_pair();
    sim.leaders.defeated[1] = true;
    for w in 0..8 {
        let seated = sim.leader_flag_words(w).0.expect("ours writes it") & 1 != 0;
        assert_eq!(
            sim.leaders.tallies.len() > usize::from(w),
            seated,
            "slot {w}"
        );
    }
    for t in &mut sim.leaders.tallies {
        t.attrition_stamp = 7;
    }
    sim.frame = 4500;
    sim.end_the_peace();
    assert!(sim.leaders.tallies.iter().all(|t| t.attrition_stamp == 0));
}

/// The war gate: a timed rule's minutes × 900, or an age at the rule.
#[test]
fn war_is_allowed_after_the_rush_minutes() {
    let mut sim = peace_pair();
    sim.frame = 4499;
    assert!(!sim.war_allowed());
    sim.frame = 4500;
    assert!(sim.war_allowed());
    sim.ai.lobby.rush_rules = 0;
    sim.frame = 0;
    assert!(sim.war_allowed());
}

/// Item 4412 (run1697, leader 4 against its teammate 2 on 241, ours 32,
/// theirs 0): the third parties at war with the target count toward
/// `strong` only when the target is human — `6bd02a`'s `leader_flags & 4`
/// test jumps to the `<< 5` at `6bd228` past them, and past the four
/// building lines. Who=1, a computer at difficulty 3, views who=2, a
/// computer the human who=0 is at war with: `strong` 0. The same view of
/// a human target counts who=2's war on it.
#[test]
fn a_computer_target_s_strong_counts_no_third_party_at_war() {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.cities.nation[2].human = false;
    sim.ai.lobby.team_style = 1;
    sim.ai.lobby.difficulty = 3;
    sim.leaders.treaties[1][2] = 1;
    sim.leaders.at_war[0][2] = true;
    sim.leaders.at_war[2][0] = true;
    // `(t + who·8)·8 + frame ≡ 0 (mod 512)`: who=1 views who=2 on 432.
    sim.frame = 432;
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[1].aggression[2], 1, "the view ran (style 1)");
    assert_eq!(sim.ai.ai[1].strong[2], 0, "a computer target: no count");

    // The human target, viewed on 448: difficulty 3's 1, and who=2 at war
    // with it, 1.
    sim.leaders.treaties[1][0] = 1;
    sim.frame = 448;
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[1].strong[0], 2 << 5, "a human target counts");
}

/// **"Is anybody at war with the target unafraid of it" reads my own `weak`
/// as this pass left it** (item 5567, run2866: seat 3 to seat 0 on 7,808,
/// a peace offered; `docs/RECGAME.md` §221). `6bcf27` stores `weak` and the
/// walk's read at `6bcf64` passes over nobody but the target, so a leader
/// that is itself at war with the target answers with the word of this pass
/// and never the last one's. The numbers are the run's cells: W1 the take
/// (two cities and combat 13 against one and 20 in the one region), C2 a third leader
/// at war with the target and unafraid, C3 that one afraid, C1 the target's
/// combat 19, C4 and C5 its `attack` over three times mine with `weak` 0, by
/// the last pass's word 0 and 32.
#[test]
fn a_leader_at_war_answers_the_unafraid_walk_with_this_pass_s_weak() {
    // `(aggression[0], weak[0], strong[0], the treaty asked)`.
    let pass = |combat: i32, attack: i32, last: i32, third: Option<i32>| {
        let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 4);
        let r = usize::from(sim.world.add_region(crate::Terrain::Land));
        for (l, nation) in sim.cities.nation.iter_mut().enumerate() {
            nation.human = l == 0;
        }
        sim.ai.lobby.team_style = 0;
        sim.ai.lobby.difficulty = 0;
        sim.ai.lobby.rush_rules = 0;
        sim.leaders.treaties[3][0] = 1;
        sim.set_diplo(3, 0, 0);
        // Seat 3's Stable, the line seat 0 has none of: `strong` 1.
        sim.tables
            .build_types
            .push(crate::cities::build::BuildType {
                ident: crate::cities::build::Ident::Stable,
                flags: crate::cities::build::flags::NO_CITY,
                ..Default::default()
            });
        let stable = sim.add_building(3, crate::Pos::default(), 0);
        sim.buildings[stable].ty = Some(sim.tables.build_types.len() - 1);
        for (l, cities, fight) in [(3, 2, 13), (0, 1, combat)] {
            let census = &mut sim.ai.ai[l].census;
            census.reg_cities = vec![0; r + 1];
            census.reg_combat = vec![0; r + 1];
            census.reg_defense = vec![0; r + 1];
            census.reg_cities[r] = cities;
            census.reg_combat[r] = fight;
        }
        sim.ai.ai[3].census.wars = 1;
        sim.ai.ai[3].census.attack = 248;
        sim.ai.ai[0].census.attack = attack;
        sim.ai.ai[3].aggression[0] = 1;
        sim.ai.ai[3].weak[0] = last;
        if let Some(weak) = third {
            sim.set_diplo(1, 0, 0);
            sim.ai.ai[1].weak[0] = weak;
        }
        // The take's own cadence: `counteroffer` doubles 512, and
        // `24 * 16 + 7,808` is 8,192.
        sim.leaders.tribute[3].counteroffer[0] = 1;
        sim.frame = 7_808;
        sim.diplomacy(3);
        let mine = &sim.ai.ai[3];
        let deal = &sim.leaders.tribute[3].dip[0];
        (
            mine.aggression[0],
            mine.weak[0],
            mine.strong[0],
            deal.treaty == 1 && deal.agree == 1,
        )
    };
    assert_eq!(pass(20, 0, 0, None), (0, 32, 32, true), "W1");
    assert_eq!(pass(20, 0, 32, None), (0, 32, 32, true), "C0");
    assert_eq!(pass(20, 0, 0, Some(0)), (1, 32, 32, false), "C2");
    assert_eq!(pass(20, 0, 0, Some(32)), (0, 32, 32, true), "C3");
    assert_eq!(pass(19, 0, 0, None), (1, 0, 14 << 5, false), "C1");
    assert_eq!(pass(19, 745, 0, None), (1, 0, 14 << 5, false), "C4");
    assert_eq!(pass(19, 745, 32, None), (1, 0, 14 << 5, false), "C5");
}
