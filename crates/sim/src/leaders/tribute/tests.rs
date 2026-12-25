//! The deal record, `action_respond`'s commit and exchange, the scale and
//! `is_tribute_period` on a two-seat fixture (`docs/LEADERS.md` §8.2).
//! run1575's taunt gift is the diff (`rondata::diff::diplomacy_take`).

use crate::economy::Resource;
use crate::{Sim, Tuning, World};

const FOOD: usize = Resource::Food.index();
const WEALTH: usize = Resource::Wealth.index();

/// Two computers at peace, each with 5000 of every good.
fn two() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 2);
    for n in &mut sim.cities.nation {
        n.human = false;
    }
    for l in &mut sim.economy.ledgers {
        l.bucket = [5_000; 6];
    }
    sim.frame = 500;
    sim
}

/// `scale_tribute`'s three roundings at 58 %, the whole gift at 100 % and
/// over, and the floor of 1 %.
#[test]
fn scale_tribute_rounds_by_size() {
    let mut sim = two();
    sim.tech[0].epoch[crate::tech::Line::Commerce.index()] = 1;
    let got: Vec<i32> = [10, 19, 20, 99, 100, 3_290]
        .iter()
        .map(|&x| sim.scale_tribute(0, x))
        .collect();
    assert_eq!(got, vec![5, 11, 12, 57, 58, 1_909]);
    sim.tech[0].epoch[crate::tech::Line::Commerce.index()] = 7;
    assert_eq!(sim.scale_tribute(0, 333), 333, "51 + 49 = 100");
    sim.tables.tuning.base_tribute = -60;
    sim.tech[0].epoch[crate::tech::Line::Commerce.index()] = 0;
    assert_eq!(sim.scale_tribute(0, 333), 4, "(333 + 99) / 100 at 1 %");
}

/// A deal that asks something of the partner waits for it: the commit
/// moves the give into `tributes` and nothing is exchanged until the
/// partner accepts. Withdrawing refunds the bucket, not the escrow.
#[test]
fn a_two_way_deal_waits_for_the_partner() {
    let mut sim = two();
    sim.economy.ledgers[0].escrow[FOOD] = 300;
    sim.action_offer(0, 1, Resource::Food, 1_000);
    sim.action_offer(1, 0, Resource::Wealth, 200);
    sim.action_offer(0, 1, Resource::Wealth, -200);
    assert_eq!(
        sim.leaders.tribute[1].dip[0].offers[WEALTH], 400,
        "both asks"
    );
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.economy.ledgers[0].bucket[FOOD], 4_000);
    assert_eq!(sim.economy.ledgers[0].escrow[FOOD], 0);
    assert_eq!(sim.leaders.tribute[0].tributes[FOOD], 1_000);
    assert_eq!(sim.leaders.tribute[0].dip[1].agree, 1);
    assert_eq!(sim.leaders.agendas[1][0], 4);
    assert_eq!(sim.economy.ledgers[1].bucket[FOOD], 5_000, "not exchanged");
    // Withdrawn: the bucket back, the escrow not.
    sim.action_respond(0, 1, 0);
    assert_eq!(sim.economy.ledgers[0].bucket[FOOD], 5_000);
    assert_eq!(sim.economy.ledgers[0].escrow[FOOD], 0);
    assert_eq!(sim.leaders.tribute[0].tributes[FOOD], 0);
    // Committed again, and accepted by the partner: both gifts scaled at
    // 51 % and stamped on both sides.
    sim.action_respond(0, 1, 1);
    sim.action_respond(1, 0, 1);
    assert_eq!(sim.economy.ledgers[1].bucket[FOOD], 5_000 + 510);
    assert_eq!(sim.economy.ledgers[0].bucket[WEALTH], 5_000 + 204);
    assert_eq!(sim.economy.ledgers[1].bucket[WEALTH], 5_000 - 400);
    let (a, b) = (&sim.leaders.tribute[0], &sim.leaders.tribute[1]);
    assert_eq!((a.tribute_sent, a.tribute_received), (1_000, 204));
    assert_eq!((b.tribute_sent, b.tribute_received), (400, 510));
    assert_eq!((a.gift_stamp[1], b.gift_stamp[0]), (500, 500));
    assert_eq!((a.tributes, b.tributes), ([0; 6], [0; 6]));
}

/// `Leader::action_clear_tributes` (item 5326): a committed give is
/// withdrawn to the bucket (`clear_agree` each way) and both records'
/// offers are zeroed; the treaty asked and the attack requests stand, which
/// is where it parts from `action_clear_all`.
#[test]
fn clearing_tributes_keeps_the_treaty_and_the_attacks() {
    let mut sim = two();
    sim.action_offer(0, 1, Resource::Food, 1_000);
    sim.action_treaty(0, 1, 2);
    sim.action_attack(0, 1, 0, 1);
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.economy.ledgers[0].bucket[FOOD], 4_000, "committed");
    sim.action_clear_tributes(0, 1);
    assert_eq!(sim.economy.ledgers[0].bucket[FOOD], 5_000, "withdrawn");
    assert_eq!(sim.leaders.tribute[0].tributes[FOOD], 0);
    for (m, x) in [(0, 1), (1, 0)] {
        let d = sim.leaders.tribute[m].dip[x];
        assert_eq!((d.offers, d.agree, d.any_offer), ([0; 6], 0, 0), "{m}");
        assert_eq!((d.treaty, d.attacks[0]), (2, 1), "{m}");
    }
    sim.action_clear_all(0, 1);
    assert_eq!(sim.leaders.tribute[0].dip[1], super::Diplomacy::default());
}

/// The purse test refuses the whole answer: nothing moves.
#[test]
fn a_short_purse_refuses_the_commit() {
    let mut sim = two();
    sim.action_offer(0, 1, Resource::Food, 4_000);
    sim.economy.ledgers[0].bucket[FOOD] = 3_999;
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.leaders.tribute[0].dip[1].agree, 0);
    assert_eq!(sim.economy.ledgers[0].bucket[FOOD], 3_999);
    assert_eq!(sim.leaders.agendas[1][0], 0);
}

/// An offer the bucket cannot cover is refused at the offer.
#[test]
fn an_uncovered_offer_is_refused() {
    let mut sim = two();
    sim.action_offer(0, 1, Resource::Food, 5_001);
    assert_eq!(sim.leaders.tribute[0].dip[1].offers[FOOD], 0);
    assert_eq!(sim.leaders.tribute[0].dip[1].any_offer, 0);
}

/// A computer receiver stamps tribute only for a gift of at least
/// `100 · blacken`, under 3000 of the good after the credit, and of wealth
/// or a good its AI wants; the giver's `gift_stamp` regardless.
#[test]
fn a_computer_counts_tribute_by_need() {
    let mut sim = two();
    sim.economy.ledgers[1].bucket[FOOD] = 2_000;
    sim.action_offer(0, 1, Resource::Food, 300);
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.leaders.tribute[0].gift_stamp[1], 500);
    assert_eq!(
        sim.leaders.tribute[1].tribute_stamp[0], 0,
        "food not wanted"
    );
    sim.ai.ai[1].econ[FOOD] = 4;
    sim.frame = 600;
    sim.action_offer(0, 1, Resource::Food, 300);
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.leaders.tribute[1].tribute_stamp[0], 600);
    sim.leaders.declare[0].blacken = 4;
    sim.frame = 700;
    sim.action_offer(0, 1, Resource::Food, 300);
    sim.action_respond(0, 1, 1);
    assert_eq!(
        sim.leaders.tribute[1].tribute_stamp[0], 600,
        "under 100 · blacken"
    );
    // Wealth counts without the AI's want, under 3000 after the credit
    // (`+153`, the 51 % of 300).
    sim.leaders.declare[0].blacken = 0;
    sim.economy.ledgers[1].bucket[WEALTH] = 3_000 - 153;
    sim.frame = 800;
    sim.action_offer(0, 1, Resource::Wealth, 300);
    sim.action_respond(0, 1, 1);
    assert_eq!(
        sim.leaders.tribute[1].tribute_stamp[0], 600,
        "3000 after credit"
    );
    sim.economy.ledgers[1].bucket[WEALTH] = 3_000 - 154;
    sim.frame = 900;
    sim.action_offer(0, 1, Resource::Wealth, 300);
    sim.action_respond(0, 1, 1);
    assert_eq!(
        sim.leaders.tribute[1].tribute_stamp[0], 900,
        "2999 after credit"
    );
}

/// `is_tribute_period`: a stamp under 3000 frames old answers yes, a zero
/// no, an older one lets the walk go on to the next qualifying slot.
#[test]
fn the_tribute_period_is_three_thousand_frames() {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    sim.set_diplo(1, 2, 2);
    sim.frame = 4_000;
    assert!(!sim.is_tribute_period(0, 1));
    sim.leaders.tribute[0].tribute_stamp[1] = 1_001;
    assert!(sim.is_tribute_period(0, 1));
    sim.leaders.tribute[0].tribute_stamp[1] = 1_000;
    assert!(!sim.is_tribute_period(0, 1), "stale, and slot 2's is 0");
    sim.leaders.tribute[0].tribute_stamp[2] = 3_000;
    assert!(sim.is_tribute_period(0, 1), "the ally's fresh stamp");
    sim.leaders.tribute[0].tribute_stamp[1] = 0;
    assert!(
        !sim.is_tribute_period(0, 1),
        "the first qualifying slot's 0"
    );
    sim.frame = 0;
    sim.leaders.tribute[0].tribute_stamp[1] = 0;
    assert!(!sim.is_tribute_period(0, 1));
}

/// Row 2043's leaders on 1,432 (item 5641): eight computers under team style
/// 7, teams 0 0 1 1 8 8 2 2, each allied with its teammate and at war with
/// everybody else.
fn neutrals() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 8);
    for n in &mut sim.cities.nation {
        n.human = false;
    }
    sim.ai.lobby.team_style = 7;
    sim.leaders.team = vec![0, 0, 1, 1, 8, 8, 2, 2];
    sim.frame = 1_432;
    for a in 0..8u8 {
        for b in 0..a {
            let mates = a != 5 && a / 2 == b / 2;
            sim.set_diplo(a, b, if mates { 2 } else { 0 });
        }
    }
    sim
}

/// `t` answers the `treaty` that `p` asked and committed to.
fn answered(sim: &mut Sim, t: crate::Player, p: crate::Player, treaty: i32) {
    sim.action_treaty(p, t, treaty);
    sim.action_respond(p, t, 1);
    sim.action_respond(t, p, 1);
}

/// **A treaty with a team-8 leader is carried to the other party's
/// teammates** (item 5641, `docs/RECGAME.md` §261; the original run whole on
/// run2969's leaders, cells A1 to A8). The lifted leader's `made_peace` stays,
/// a leader already as high is left, no pair without a neutral carries, and
/// the teammates past frame 0 are the allies.
#[test]
fn a_neutral_s_treaty_is_carried_to_the_teammates() {
    let toward_5 = |sim: &Sim| [0, 1, 2, 3, 4, 6, 7].map(|k| sim.diplos(k, 5));
    // A1 and A2: either party answers.
    for (t, p) in [(5, 1), (1, 5)] {
        let mut sim = neutrals();
        answered(&mut sim, t, p, 1);
        assert_eq!(toward_5(&sim), [1, 1, 0, 0, 0, 0, 0], "{t} answers {p}");
        assert_eq!(sim.diplos(5, 0), 1, "both ways");
        let d = &sim.leaders.declare;
        assert_eq!((d[1].made_peace[5], d[5].made_peace[1]), (1_432, 1_432));
        assert_eq!((d[0].made_peace[5], d[5].made_peace[0]), (0, 0));
    }
    // A3: the control, seat 5 on team 3.
    let mut sim = neutrals();
    sim.leaders.team[5] = 3;
    answered(&mut sim, 5, 1, 1);
    assert_eq!(toward_5(&sim), [0, 1, 0, 0, 0, 0, 0]);
    // The same teams under style 1.
    let mut sim = neutrals();
    sim.ai.lobby.team_style = 1;
    answered(&mut sim, 5, 1, 1);
    assert_eq!(toward_5(&sim), [0, 1, 0, 0, 0, 0, 0]);
    // A5: 0 is allied with 5 already, and stays so.
    let mut sim = neutrals();
    sim.set_diplo(0, 5, 2);
    answered(&mut sim, 5, 1, 1);
    assert_eq!(toward_5(&sim), [2, 1, 0, 0, 0, 0, 0]);
    // A6: both on team 8, 4 allied with 6.
    let mut sim = neutrals();
    sim.set_diplo(4, 6, 2);
    answered(&mut sim, 5, 4, 1);
    assert_eq!(toward_5(&sim), [0, 0, 0, 0, 1, 0, 0]);
    // A7: an alliance.
    let mut sim = neutrals();
    answered(&mut sim, 5, 1, 2);
    assert_eq!(toward_5(&sim), [2, 2, 0, 0, 0, 0, 0]);
    // A8: 1 is allied with 2 besides, who is on another lobby team.
    let mut sim = neutrals();
    sim.set_diplo(1, 2, 2);
    answered(&mut sim, 5, 1, 1);
    assert_eq!(toward_5(&sim), [1, 1, 1, 0, 0, 0, 0]);
}
