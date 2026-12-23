//! The allied arm on a fixture (`docs/LEADERS.md` §8.7): who=0 a human and
//! who=1 a computer, mutual allies; who=2 and who=3 at peace with both.
//! Item 5529's file on 3,842 is the diff (`rondata::diff::held_orders`).

use crate::{Sim, Tuning, World};

/// Four seats at `TEAM_STYLE` 0, Easiest, no rush rules, `ELIMINATION` off.
fn allies() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 4);
    for l in 0..4 {
        sim.cities.nation[l].human = l == 0;
    }
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.difficulty = 0;
    sim.ai.lobby.rush_rules = 0;
    for a in 0..4u8 {
        for b in 0..a {
            sim.set_diplo(a, b, 1);
        }
    }
    sim.set_diplo(0, 1, 2);
    // Every pair has met, which the pass's own walk asks.
    for (a, row) in sim.leaders.treaties.iter_mut().enumerate().take(4) {
        for (b, t) in row.iter_mut().enumerate().take(4) {
            *t = i32::from(a != b);
        }
    }
    sim.frame = 3_842;
    sim
}

fn agrees(sim: &Sim) -> (i32, i32) {
    (
        sim.leaders.tribute[0].dip[1].agree,
        sim.leaders.tribute[1].dip[0].agree,
    )
}

/// The human asks its ally to attack who=2 and commits, which forces the
/// ally's pass. The term is `(25·0 − 100)·(0 + 1) = −100`, halved for an ally:
/// the need is 50, with nothing given, so it is a counteroffer. Both
/// agreements are withdrawn, the attack asked stands, and nothing is drawn.
#[test]
fn an_ally_asked_to_attack_a_peaceful_third_counteroffers() {
    let mut sim = allies();
    sim.action_attack(0, 1, 2, 1);
    sim.action_respond(0, 1, 1);
    assert_eq!(agrees(&sim), (1, 0));
    assert_eq!(sim.leaders.agendas[1][0] & 4, 4, "the pass is forced");
    let before = sim.rng.seed;
    sim.diplomacy(1);
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 1);
    assert_eq!(agrees(&sim), (0, 0));
    assert_eq!(sim.leaders.tribute[0].dip[1].attacks[2], 1);
    assert_eq!(sim.leaders.agendas[1][0], 0);
    assert_eq!(sim.rng.seed, before, "no draw");
}

/// Asked again, the counteroffer forgives 99 of the 50 and the ally accepts:
/// both parties are at war with who=2 (`action_respond`'s hires).
#[test]
fn an_ally_asked_twice_accepts() {
    let mut sim = allies();
    for _ in 0..2 {
        sim.action_attack(0, 1, 2, 1);
        sim.action_respond(0, 1, 1);
        sim.diplomacy(1);
    }
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 0);
    assert!(sim.is_enemy(1, 2) && sim.is_enemy(0, 2));
    assert_eq!(sim.leaders.tribute[0].dip[1].attacks[2], 0);
}

/// `6bd489`: while a victory clock runs, the pass ends on an ally, and the
/// proposal waits.
#[test]
fn a_victory_clock_ends_the_pass_on_an_ally() {
    let mut sim = allies();
    sim.ai.lobby.victory = 0;
    sim.ai.ai[3].popwin_timer = 1;
    sim.action_attack(0, 1, 2, 1);
    sim.action_respond(0, 1, 1);
    sim.diplomacy(1);
    assert_eq!(agrees(&sim), (1, 0));
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 0);
}

/// `6bd583`–`6bd6c8`, team styles 0, 8 and 11: with one other leader in play,
/// an ally wants the war at difficulty 4 against a human, or when the other
/// scores under me and my ally does too.
#[test]
fn the_last_other_leader_turns_an_ally() {
    let mut sim = allies();
    assert!(!sim.ally_wants_war(1, 0), "two others in play");
    sim.leaders.defeated[3] = true;
    assert!(!sim.ally_wants_war(1, 0), "every score is level");
    sim.ai.lobby.difficulty = 4;
    assert!(sim.ally_wants_war(1, 0), "difficulty 4, a human");
    sim.ai.lobby.difficulty = 3;
    sim.leaders.score[1].score = 10;
    sim.leaders.score[2].score = 9;
    sim.leaders.score[0].score = 10;
    assert!(!sim.ally_wants_war(1, 0), "my ally is not under me");
    sim.leaders.score[0].score = 9;
    assert!(sim.ally_wants_war(1, 0), "both are under me");
    sim.ai.lobby.difficulty = 2;
    assert!(!sim.ally_wants_war(1, 0), "never a human at difficulty 2");
    sim.ai.lobby.difficulty = 3;
    sim.ai.lobby.team_style = 1;
    assert!(!sim.ally_wants_war(1, 0), "a style with teams");
}

/// `6bd94d`–`6bdc0f`: past frame 40,500 (27,000 from difficulty 3), and from
/// difficulty 2 up, the top scorer is wanted at war with fewer than four
/// leaders over me when it is human and two when it is not; an ally only with
/// fewer than two.
#[test]
fn the_top_scorer_is_wanted_at_war_past_its_frame() {
    let mut sim = allies();
    sim.leaders.score[0].score = 30;
    sim.leaders.score[2].score = 20;
    sim.ai.lobby.difficulty = 2;
    sim.frame = 40_499;
    assert!(!sim.top_scorer_wanted(3, 0));
    sim.frame = 40_500;
    assert!(sim.top_scorer_wanted(3, 0), "two over me, a human");
    assert!(!sim.top_scorer_wanted(3, 2), "not the top scorer");
    assert!(!sim.top_scorer_wanted(1, 0), "an ally, two over me");
    sim.leaders.score[2].score = 0;
    assert!(sim.top_scorer_wanted(1, 0), "an ally, one over me");
    sim.leaders.score[0].score = 0;
    sim.leaders.score[2].score = 30;
    sim.leaders.score[1].score = 20;
    assert!(!sim.top_scorer_wanted(3, 2), "two over me, a computer");
    sim.leaders.score[1].score = 0;
    assert!(sim.top_scorer_wanted(3, 2), "one over me, a computer");
    sim.ai.lobby.difficulty = 1;
    assert!(!sim.top_scorer_wanted(3, 2), "difficulty 1");
    sim.ai.lobby.difficulty = 3;
    sim.frame = 27_000;
    assert!(sim.top_scorer_wanted(3, 2), "difficulty 3 from 27,000");
}

/// `6bdd87`–`6bddec`: an ally that hired me against a third inside 9,001
/// frames and is at peace with it while I still fight it.
#[test]
fn an_ally_that_made_peace_with_the_hire_s_target_is_wanted_at_war() {
    let mut sim = allies();
    sim.leaders.declare[1].hire_who[2] = 0;
    sim.leaders.declare[1].hire_stamp[2] = 100;
    sim.frame = 9_100;
    assert!(!sim.ally_left_the_hire(1, 0), "I am at peace with it");
    sim.set_diplo(1, 2, 0);
    assert!(sim.ally_left_the_hire(1, 0));
    sim.frame = 9_101;
    assert!(!sim.ally_left_the_hire(1, 0), "9,001 frames old");
    sim.frame = 9_100;
    sim.set_diplo(0, 2, 0);
    assert!(!sim.ally_left_the_hire(1, 0), "it fights it too");
    sim.set_diplo(0, 2, 1);
    sim.set_diplo(0, 1, 1);
    assert!(!sim.ally_left_the_hire(1, 0), "no ally of mine");
}

/// `6bdf25`: at a style with teams an ally is never wanted at war, whatever
/// the arms ahead of it left.
#[test]
fn a_teammate_is_never_wanted_at_war() {
    for (style, want) in [(1, 0), (0, 1)] {
        let mut sim = allies();
        sim.ai.lobby.team_style = style;
        sim.leaders.agendas[1][0] = 0x20 | 4;
        sim.diplomacy(1);
        assert_eq!(sim.ai.ai[1].aggression[0], want, "style {style}");
    }
}

/// `aggression` toward the human ally as a forced pass of who=1 leaves it.
fn wanted(sim: &mut Sim) -> i32 {
    sim.leaders.agendas[1][0] |= 4;
    sim.diplomacy(1);
    sim.ai.ai[1].aggression[0]
}

/// The pass itself reads each arm, and "I have one non-ally" (`6bd9b5`) is
/// not asked of an ally: at difficulty 2 it alone would want this war.
#[test]
fn the_pass_reads_each_arm_that_turns_an_ally() {
    let mut sim = allies();
    sim.ai.lobby.difficulty = 2;
    sim.leaders.defeated[3] = true;
    assert_eq!(wanted(&mut sim), 0, "one non-ally");

    let mut sim = allies();
    sim.ai.lobby.difficulty = 2;
    sim.leaders.score[0].score = 30;
    sim.frame = 40_500;
    assert_eq!(wanted(&mut sim), 1, "the top scorer");

    let mut sim = allies();
    sim.leaders.declare[1].hire_who[2] = 0;
    sim.leaders.declare[1].hire_stamp[2] = 100;
    sim.set_diplo(1, 2, 0);
    assert_eq!(wanted(&mut sim), 1, "the hire it left");

    let mut sim = allies();
    sim.ai.lobby.difficulty = 4;
    sim.leaders.defeated[3] = true;
    assert_eq!(wanted(&mut sim), 1, "the last other leader");
}
