//! A team-8 leader's own walk and the pairs it opens, on row 2043's lobby
//! (`docs/RECGAME.md` §261). Every expected value is a cell of the original run
//! on run2969's own leaders, state 1,432; the cell is named beside it.

use crate::{Sim, Tuning, World};

/// Row 2043's leaders on 1,432: eight computers under team style 7, teams
/// 0 0 1 1 8 8 2 2, each allied with its teammate, at war with everybody else
/// and met by all. Slot 1's side scores the highest, 2,290, and 5 scores 1,600,
/// over two thirds of it. No rush rules, difficulty 1.
pub(in crate::leaders) fn row_2043() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 8);
    for n in &mut sim.cities.nation {
        n.human = false;
    }
    sim.ai.lobby.team_style = 7;
    sim.ai.lobby.difficulty = 1;
    sim.ai.lobby.rush_rules = 0;
    sim.leaders.team = vec![0, 0, 1, 1, 8, 8, 2, 2];
    sim.frame = 1_432;
    for a in 0..8u8 {
        for b in 0..a {
            let mates = a != 5 && a / 2 == b / 2;
            sim.set_diplo(a, b, if mates { 2 } else { 0 });
        }
    }
    for (a, row) in sim.leaders.treaties.iter_mut().enumerate().take(8) {
        for (b, t) in row.iter_mut().enumerate().take(8) {
            *t = i32::from(a != b);
        }
    }
    for (s, v) in sim
        .leaders
        .score
        .iter_mut()
        .zip([2_290, 2_290, 1_500, 1_500, 1_400, 1_600, 1_800, 1_800])
    {
        s.score = v;
    }
    sim
}

/// [`row_2043`] with 5 at peace with each of `with`.
fn at_peace(with: &[u8]) -> Sim {
    let mut sim = row_2043();
    for &k in with {
        sim.set_diplo(5, k, 1);
    }
    sim
}

const ALL: [u8; 7] = [0, 1, 2, 3, 4, 6, 7];

/// The walk alone, clause by clause, on what the arms ahead of it left.
#[test]
fn the_walk_reads_the_scores_the_wars_and_the_peaces() {
    let walk = |with: &[u8], score: i32, t: usize, was: i32| {
        let mut sim = at_peace(with);
        sim.leaders.score[5].score = score;
        sim.neutral_wants_war(5, t, was)
    };
    assert_eq!(walk(&[], 1_600, 1, 1), 0, "K1: at peace with nobody");
    assert_eq!(walk(&[2], 1_600, 1, 0), 0, "K2: neither store");
    assert_eq!(walk(&[2], 1_600, 1, 1), 1, "K2: what was stands");
    assert_eq!(walk(&[2], 1_526, 1, 1), 0, "two thirds of 2,290 is 1,526");
    assert_eq!(walk(&[2], 1_527, 1, 1), 1, "one over it");
    assert_eq!(walk(&[2], 2_291, 1, 0), 1, "K3: the top score");
    assert_eq!(walk(&[2], 2_290, 1, 0), 1, "level with the top");
    assert_eq!(walk(&[], 2_291, 1, 0), 0, "K4");
    assert_eq!(walk(&[4], 2_291, 1, 0), 0, "K5: a neutral's peace");
    assert_eq!(walk(&ALL, 1_600, 1, 0), 1, "K6: at war with nobody");
    assert_eq!(walk(&ALL, 1_415, 1, 0), 1, "K7: whatever the score");
    assert_eq!(walk(&[2], 2_291, 4, 0), 0, "K8: a neutral target");
}

/// K6 whole: 5's pass at 1, forced, wants the war and sends the message. The
/// control is the walk's absence: K1's leaders, where it stores 0, ask a peace.
#[test]
fn a_neutral_at_war_with_nobody_wants_the_war() {
    let pass = |with: &[u8]| {
        let mut sim = at_peace(with);
        sim.leaders.agendas[5][1] = 4;
        sim.diplomacy(5);
        (
            sim.ai.ai[5].aggression[1],
            sim.leaders.agendas[5][1],
            sim.ai.ai[1].got_diplo_message,
            sim.leaders.tribute[5].dip[1].treaty,
        )
    };
    assert_eq!(pass(&ALL), (1, 0x40, 1_432, -1), "K6");
    assert_eq!(pass(&[]), (0, 8, 1_432, 1), "K1");
}

/// K17 and K18: at a human target at peace, difficulty 3, a team-8 leader
/// passes over the peace coin; on a team of its own it draws it.
#[test]
fn a_neutral_draws_no_peace_coin_at_a_human() {
    let draws = |team: i32| {
        let mut sim = at_peace(&ALL);
        sim.leaders.team[5] = team;
        sim.cities.nation[0].human = true;
        sim.ai.lobby.difficulty = 3;
        sim.leaders.agendas[5][0] = 4;
        let seed = sim.rng.seed;
        sim.diplomacy(5);
        assert_eq!(sim.ai.ai[5].aggression[0], 1);
        assert_eq!(sim.leaders.agendas[5][0], 0x40);
        assert_eq!(sim.ai.ai[0].got_diplo_message, 1_432);
        sim.rng.seed != seed
    };
    assert!(!draws(8), "K17");
    assert!(draws(3), "K18");
}

/// K9 and K10: past the planned war's frame a team-8 leader's war is a
/// demand, where under style 1 it is the message.
#[test]
fn a_neutral_demands_before_it_declares() {
    let demanded = |style: i32| {
        let mut sim = at_peace(&ALL);
        sim.ai.lobby.team_style = style;
        sim.economy.ledgers[1].bucket = [5_000; 6];
        sim.leaders.agendas[5][1] = 4;
        sim.frame = 20_000;
        sim.diplomacy(5);
        (
            sim.leaders.tribute[5].tribute_demanded[1],
            sim.leaders.agendas[5][1],
        )
    };
    assert_eq!(demanded(7), (1, 8), "K9");
    assert_eq!(demanded(1), (0, 0x40), "K10");
}

/// K11 to K13: an alliance asked of a team-8 leader is accepted and carried
/// to the asker's teammate; it is refused off team 8, and where the leader has
/// an ally already.
#[test]
fn a_neutral_accepts_one_side_s_alliance() {
    let asked = |team: i32, ally: Option<u8>| {
        let mut sim = row_2043();
        sim.leaders.team[5] = team;
        if let Some(k) = ally {
            sim.set_diplo(5, k, 2);
        }
        sim.action_treaty(1, 5, 2);
        sim.action_respond(1, 5, 1);
        sim.diplomacy(5);
        // The accept's commit forces the asker's next pass; a refusal does not.
        (
            sim.diplos(5, 1),
            sim.diplos(0, 5),
            sim.leaders.agendas[1][5],
        )
    };
    assert_eq!(asked(8, None), (2, 2, 4), "K11");
    assert_eq!(asked(3, None), (0, 0, 0), "K12");
    assert_eq!(asked(8, Some(2)), (0, 0, 0), "K13");
}

/// K15 and K16: at its ally 1, with 4 the one other leader in play, a team-8
/// leader over both wants the war; on a team of its own it never does. At
/// difficulty 2 and under a human ally is wanted too, `6bdb8f` being past the
/// walk's exit.
#[test]
fn a_neutral_s_last_other_leader_turns_its_ally() {
    let mut sim = row_2043();
    sim.set_diplo(5, 1, 2);
    for k in [0, 2, 3, 6, 7] {
        sim.leaders.defeated[k] = true;
    }
    for (k, v) in [(1, 2_290), (4, 1_400), (5, 2_291)] {
        sim.leaders.score[k].score = v;
    }
    // 1's side is not asked: the arm reads the third leader's team.
    assert!(sim.ally_wants_war(5, 1), "K15");
    sim.cities.nation[1].human = true;
    assert!(sim.ally_wants_war(5, 1), "a human, at difficulty 1");
    sim.leaders.team[4] = 3;
    sim.leaders.team[5] = 3;
    assert!(!sim.ally_wants_war(5, 1), "K16");
}

/// T1 and T2: a team-8 leader is no side's in `is_tribute_period`. 2 holds
/// no tribute from 4 and a fresh one from 6, 4's ally.
#[test]
fn a_neutral_ally_s_tribute_is_passed_over() {
    let mut sim = row_2043();
    sim.set_diplo(4, 6, 2);
    sim.frame = 5_000;
    sim.leaders.tribute[2].tribute_stamp[6] = 4_990;
    assert!(sim.is_tribute_period(2, 6), "T1");
    sim.ai.lobby.team_style = 1;
    assert!(!sim.is_tribute_period(2, 6), "T2");
}

/// **A neutral ally stays out of a declaration** (the ledger's A-23;
/// `pass-1239/runner-4/declare_side.py`, run2230's packet): 1 declares on 0,
/// and 5, allied with 0 and at peace with 1, on team 8 under style 7, stays at
/// peace with 1 (A7.1). Under style 1, and on a team of its own, it goes to war
/// (A7.2, A7.3). With 0 on team 8 instead, nobody follows it (A7.6).
#[test]
fn an_allied_neutral_stays_out_of_its_partner_s_war() {
    let toward_1 = |style: i32, neutral: usize| {
        let mut sim = at_peace(&[0, 1]);
        sim.ai.lobby.team_style = style;
        sim.leaders.team = vec![0, 1, 0, 1, 2, 3, 2, 3];
        if neutral < 8 {
            sim.leaders.team[neutral] = 8;
        }
        sim.set_diplo(0, 1, 1);
        sim.set_diplo(5, 0, 2);
        sim.action_declare(1, 0, 0, true, false);
        assert_eq!((sim.diplos(1, 0), sim.diplos(0, 1)), (0, 0));
        (sim.diplos(5, 1), sim.diplos(1, 5))
    };
    assert_eq!(toward_1(7, 5), (1, 1), "A7.1");
    assert_eq!(toward_1(1, 5), (0, 0), "A7.2");
    assert_eq!(toward_1(7, 8), (0, 0), "A7.3");
    assert_eq!(toward_1(7, 0), (1, 1), "A7.6");
}

/// **The rush rules' peace ends without the neutrals** (the ledger's A-23;
/// `pass-1239/runner-5/peace_end.py`, run2230's packet), on the clock and on
/// the age: a team-8 leader keeps its peace with everybody, another neutral
/// too, and no ally takes it to war. Every `attrition_stamp` is zeroed, its own
/// among them.
#[test]
fn the_peace_s_end_leaves_the_neutral_at_peace() {
    let ended = |style: i32, neutrals: &[usize], by_age: bool| {
        let mut sim = row_2043();
        sim.ai.lobby.team_style = style;
        sim.leaders.team = vec![0, 1, 0, 1, 2, 3, 2, 3];
        for &n in neutrals {
            sim.leaders.team[n] = 8;
        }
        for a in 0..8u8 {
            for b in 0..a {
                let mates = a % 2 == b % 2 && a / 4 == b / 4;
                sim.set_diplo(a, b, if mates { 2 } else { 1 });
            }
        }
        for t in &mut sim.leaders.tallies {
            t.attrition_stamp = 777;
        }
        if by_age {
            let mut tree = crate::tech::TechTree::new();
            for n in 0..7 {
                tree.add(crate::tech::TypeDef::age(&format!("Age {n}"), n));
            }
            sim.set_tech_tree(tree);
            sim.ai.lobby.rush_rules = 5;
            let industrial = sim.tables.tech_tree.ages[4].expect("the age's type");
            sim.gain_tech(1, industrial);
        } else {
            sim.ai.lobby.rush_rules = 10;
            sim.ai.lobby.rush_minutes = 5;
            sim.frame = 4_500;
            sim.end_the_peace();
        }
        assert!(sim.leaders.tallies.iter().all(|t| t.attrition_stamp == 0));
        assert_eq!((sim.diplos(0, 1), sim.diplos(0, 2)), (0, 2));
        let row = |w: usize| [0, 1, 2, 3, 4, 6, 7].map(|k| sim.diplos(w, k));
        assert_eq!(row(5), [0, 1, 2, 3, 4, 6, 7].map(|k| sim.diplos(k, 5)));
        (row(5), sim.diplos(6, 0), sim.diplos(7, 0))
    };
    let (kept, war) = ([1, 1, 1, 1, 1, 1, 2], [0, 0, 0, 0, 0, 0, 2]);
    for by_age in [false, true] {
        assert_eq!(ended(7, &[5], by_age), (kept, 0, 0));
        assert_eq!(ended(1, &[5], by_age), (war, 0, 0), "style 1");
        assert_eq!(ended(7, &[], by_age), (war, 0, 0), "no neutral");
    }
    assert_eq!(ended(7, &[5, 6], false), (kept, 1, 0));
}

/// Two more readers of a team-8 seat: `get_team_terr:29` leaves its allies'
/// ground out on either side, and the gift's window binds it under a locked
/// style (`process_taunt:81`, `:89`). Style 1 is the control.
#[test]
fn a_neutral_s_ground_is_its_own_and_its_gifts_wait() {
    let sites = |style: i32| {
        let mut sim = row_2043();
        sim.ai.lobby.team_style = style;
        sim.set_diplo(5, 0, 2);
        sim.economy.holdings[0].territory = 100;
        sim.economy.holdings[1].territory = 20;
        sim.economy.holdings[5].territory = 7;
        let terr = (sim.team_terr(5), sim.team_terr(0));
        sim.economy.ledgers[5].bucket = [900; 6];
        sim.process_taunt(5, 1, 0);
        assert_eq!(sim.economy.ledgers[5].bucket[0], 600);
        sim.frame += 100;
        sim.process_taunt(5, 1, 0);
        (terr, sim.economy.ledgers[5].bucket[0])
    };
    assert_eq!(sites(7), ((7, 120), 600));
    assert_eq!(sites(1), ((107, 127), 400));
}
