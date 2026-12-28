//! The offers arm on a fixture (`docs/LEADERS.md` §7.2, §8.2): who=0 a
//! human, who=1 a computer at war with it, team style 0, difficulty 0.
//! run1575's accept of 1027 is the diff (`rondata::diff::diplomacy_take`).

use crate::economy::Resource;
use crate::leaders::diplomacy::alliance::Rivals;
use crate::{Sim, Tuning, World};

const FOOD: usize = Resource::Food.index();

/// who=0 human, who=1 computer, at war, `TEAM_STYLE 0`, Easiest, no rush
/// rules, each with 5000 of every good it can use.
fn at_war() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 2);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.difficulty = 0;
    sim.ai.lobby.rush_rules = 0;
    for (l, h) in sim
        .economy
        .ledgers
        .iter_mut()
        .zip(sim.economy.holdings.iter_mut())
    {
        l.bucket = [5_000; 6];
        h.available = [true; 6];
    }
    sim.set_diplo(0, 1, 0);
    sim.frame = 5_000;
    sim
}

/// The human asks peace (`action_treaty`) and commits to it
/// (`action_respond`), which forces the computer's pass.
fn propose(sim: &mut Sim, w: i32) {
    sim.action_treaty(0, 1, w);
    sim.action_respond(0, 1, 1);
}

/// `action_treaty` writes the treaty into both records and withdraws both
/// agreements, its own `any_offer` with them; a treaty is a proposal.
#[test]
fn a_treaty_is_written_both_ways_and_withdraws_agreement() {
    let mut sim = at_war();
    sim.leaders.tribute[1].dip[0].agree = 1;
    assert!(!sim.any_proposals(0, 1));
    sim.action_treaty(0, 1, 1);
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!((a.treaty, b.treaty), (1, 1));
    assert_eq!((a.agree, a.any_offer, b.agree), (0, 0, 0));
    assert!(sim.any_proposals(0, 1) && sim.any_proposals(1, 0));
}

/// run1575's shape: a peace asked for nothing, the computer not weak, the
/// target's `dow` under 2. `S` is 0 plus 100 for each difficulty gate under
/// 2 and under 3, so the need is −200: accepted, the peace set both ways,
/// `made_peace` this frame on both, both records cleared, and the surplus
/// credited to `good_deeds` (`good_deeds −= need`).
#[test]
fn a_peace_asked_for_nothing_is_accepted() {
    let mut sim = at_war();
    propose(&mut sim, 1);
    assert_eq!(
        sim.leaders.agendas[1][0] & 4,
        4,
        "the commit forces the pass"
    );
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (1, 1));
    let d = &sim.leaders.declare;
    assert_eq!((d[0].made_peace[1], d[1].made_peace[0]), (5_000, 5_000));
    assert_eq!(d[1].good_deeds[0], 200);
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!((a.treaty, b.treaty, a.agree, b.agree), (-1, -1, 0, 0));
}

/// A fresh tribute of mine held by the target (`is_tribute_period(t, me)`)
/// skips the shortfall's adjustments: `S` is `good_deeds` alone, run1575's
/// need of 0, still an accept, and `good_deeds` unchanged.
#[test]
fn a_fresh_tribute_skips_the_adjustments() {
    let mut sim = at_war();
    sim.leaders.tribute[0].tribute_stamp[1] = 4_000;
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 1);
    assert_eq!(sim.leaders.declare[1].good_deeds[0], 0);
}

/// Strong, not weak, against a target fighting one war: `S −= (epoch + 1)
/// · strong`, a need of 64, no give of mine — a counteroffer: the flag set,
/// both agreements withdrawn, the treaty left standing, still at war. A
/// pending counteroffer forgives 99 next time: accepted.
#[test]
fn found_short_is_a_counteroffer_and_its_grace_accepts() {
    let mut sim = at_war();
    sim.ai.ai[1].strong[0] = 64;
    sim.ai.ai[0].census.wars = 1;
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 1);
    assert_eq!(sim.leaders.tribute[0].dip[1].agree, 0, "withdrawn");
    assert_eq!(sim.leaders.tribute[0].dip[1].treaty, 1, "still asked");
    assert_eq!(sim.diplos(1, 0), 0);
    sim.action_respond(0, 1, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 1);
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 0);
    assert_eq!(sim.leaders.declare[1].good_deeds[0], 35, "need 64 − 99");
}

/// The selector is `aggression[t]`, not the treaty: with it set the need is
/// `(epoch + t.blacken + 1) · 100 · ((strong != 0) + 1) − S'`, `S'` here
/// 100 (difficulty under 2), so 0 accepts — and a target's `blacken` of 1
/// makes it 100, a counteroffer.
#[test]
fn aggression_selects_the_price_of_peace() {
    let mut sim = at_war();
    sim.ai.ai[1].aggression[0] = 1;
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 1, "a need of 0");
    let mut sim = at_war();
    sim.ai.ai[1].aggression[0] = 1;
    sim.leaders.declare[0].blacken = 1;
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 0);
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 1, "a need of 100");
}

/// A give of mine over my stock refuses a deal I would otherwise take:
/// rejected, both records cleared.
#[test]
fn an_over_ask_refuses() {
    let mut sim = at_war();
    sim.leaders.declare[1].good_deeds[0] = 1_000_000;
    sim.leaders.tribute[1].dip[0].offers[FOOD] = 6_000;
    sim.leaders.tribute[0].dip[1].offers[FOOD] = -6_000;
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 0);
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!((a.treaty, b.treaty, a.offers[FOOD]), (-1, -1, 0));
}

/// An ask of the target's goods raises `S` by their worth to me
/// (`resource_value`: 0xaa, over 1000 in stock with no `econ` bit),
/// unmultiplied with no give before it: a peace that also asks 300 food is
/// credited `300 · 0xaa / 256` = 199 more, and the food arrives through
/// the human's scale (51 %).
#[test]
fn an_ask_is_valued_at_its_worth_to_me() {
    let mut sim = at_war();
    sim.action_offer(1, 0, Resource::Food, -300);
    propose(&mut sim, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 1);
    assert_eq!(sim.leaders.declare[1].good_deeds[0], 200 + 300 * 0xaa / 256);
    assert_eq!(
        sim.economy.ledgers[1].bucket[FOOD],
        5_000 + (300 * 51 + 99) / 100
    );
}

/// With nothing committed to me, a standing proposal ends the pass: the
/// offers arm neither answers nor proposes.
#[test]
fn an_uncommitted_proposal_waits() {
    let mut sim = at_war();
    sim.action_treaty(0, 1, 1);
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 0);
    assert_eq!(sim.leaders.tribute[1].dip[0].treaty, 1);
}

/// The victory arm at team style 0: a target running the territory clock
/// is turned on — its committed proposal rejected, `agendas |= 0x20` — and
/// the pass ends before the offers arm; at war already, no declaration.
#[test]
fn a_target_racing_a_clock_is_turned_on() {
    let mut sim = at_war();
    sim.ai.lobby.victory = 0;
    sim.ai.ai[0].popwin_timer = 1;
    propose(&mut sim, 1);
    assert!(sim.style_zero_arms(1, 0).is_none());
    assert_eq!(sim.leaders.agendas[1][0] & 0x20, 0x20);
    assert_eq!(sim.leaders.tribute[0].dip[1].treaty, -1, "rejected");
    assert_eq!(sim.diplos(1, 0), 0);
    sim.ai.ai[0].popwin_timer = 0;
    assert!(sim.style_zero_arms(1, 0).is_some(), "no clock, no arm");
}

/// The hires: an executed deal that names a third slot to attack stamps
/// both parties' `hire_stamp` and `hire_who`, and each party not yet at war
/// with it declares — a computer quietly, a human counted.
#[test]
fn an_attack_deal_hires_both_parties() {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.cities.nation[2].human = false;
    sim.frame = 7_000;
    sim.leaders.tribute[0].dip[1].attacks[2] = 1;
    sim.leaders.tribute[1].dip[0].attacks[2] = 1;
    sim.leaders.tribute[1].dip[0].agree = 1;
    sim.action_respond(0, 1, 1);
    let d = &sim.leaders.declare;
    assert_eq!((d[0].hire_stamp[2], d[1].hire_stamp[2]), (7_000, 7_000));
    assert_eq!((d[0].hire_who[2], d[1].hire_who[2]), (1, 0));
    assert_eq!(d[0].hire_who[1], -1, "an unnamed slot stays −1");
    assert!(sim.is_enemy(0, 2) && sim.is_enemy(1, 2));
    assert_eq!((d[0].dow[2], d[1].dow[2]), (1, 0), "the human's counts");
}

const WEALTH: usize = Resource::Wealth.index();

/// Item 4331's demand arm: who=0 human, who=1 a computer at peace with it
/// and set against it (`aggression[0]`), Military 0 and `blacken` 0, so
/// `D` is `1 · 1 · 100`. Food is the one good the computer is short of
/// (`econ` 4, 500 in stock).
fn demanding() -> Sim {
    let mut sim = at_war();
    sim.set_diplo(0, 1, 1);
    sim.ai.ai[1].aggression[0] = 1;
    sim.ai.ai[1].econ = [4, 0, 0, 0, 0, 0];
    sim.economy.ledgers[1].bucket[FOOD] = 500;
    sim
}

/// **The demand** (`LAB_006be54c`, `006be6d0`–`006be8a3`): the deal is
/// cleared, Food is asked (`−min(5000, D)`), then WEALTH (`−min(D,
/// 5000)`), the computer commits, `agendas[0] |= 8` and
/// `tribute_demanded[0]` is 1 — after the commit, whose entry clears it.
#[test]
fn the_demand_asks_the_short_good_and_wealth_and_commits() {
    let mut sim = demanding();
    sim.diplomacy_tail(1, 0, true, Rivals::default(), false, 0);
    let mine = sim.leaders.tribute[1].dip[0];
    assert_eq!((mine.offers[FOOD], mine.offers[WEALTH]), (-100, -100));
    assert_eq!(mine.agree, 1);
    assert_eq!(sim.leaders.tribute[0].dip[1].offers[FOOD], 100);
    assert_eq!(sim.leaders.tribute[1].tribute_demanded[0], 1);
    assert_eq!(sim.leaders.agendas[1][0] & 8, 8);
    assert_eq!(
        (sim.diplos(1, 0), sim.diplos(0, 1)),
        (1, 1),
        "still at peace"
    );
}

/// **The war instead**: the target holds less WEALTH than `D` (99 of
/// 100), so the computer declares (`action_declare(me, t, 0, quiet)`),
/// stamps the target's `got_diplo_message` and `agendas[t] |= 8`, and
/// demands nothing.
#[test]
fn a_target_short_of_wealth_is_declared_on_instead() {
    let mut sim = demanding();
    sim.economy.ledgers[0].bucket[WEALTH] = 99;
    sim.diplomacy_tail(1, 0, true, Rivals::default(), false, 0);
    assert_eq!((sim.diplos(1, 0), sim.diplos(0, 1)), (0, 0));
    assert_eq!(sim.ai.ai[0].got_diplo_message, 5_000);
    assert_eq!(sim.leaders.agendas[1][0] & 8, 8);
    assert_eq!(sim.leaders.tribute[1].tribute_demanded[0], 0);
}

/// **The gate**: before the planned war's frame (`local_40`) the arm is
/// not entered; the pass takes `LAB_006bed3f` (`agendas[t] |= 0x40`).
#[test]
fn the_demand_waits_for_the_planned_war_s_frame() {
    let mut sim = demanding();
    sim.diplomacy_tail(1, 0, true, Rivals::default(), false, 5_001);
    assert_eq!(sim.leaders.tribute[1].tribute_demanded[0], 0);
    assert_eq!(sim.leaders.agendas[1][0] & 0x48, 0x40);
    sim.leaders.agendas[1][0] = 0;
    sim.ai.ai[0].got_diplo_message = 0;
    sim.diplomacy_tail(1, 0, true, Rivals::default(), false, 5_000);
    assert_eq!(sim.leaders.tribute[1].tribute_demanded[0], 1);
}

/// Three seats at peace at style 0, who=0 a human and the rest computers;
/// who=1's view of who=2 falls on 432 + 512·k.
fn at_peace() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    for l in 0..3 {
        sim.cities.nation[l].human = l == 0;
    }
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.difficulty = 0;
    sim.ai.lobby.rush_rules = 0;
    sim.ai.lobby.seed = Some(12_345);
    sim.leaders.treaties[1][2] = 1;
    sim.frame = 1_456;
    sim
}

/// **A computer at peace with a leader it wants no war with tells it so,
/// once** (item 5537, run2872: seat 5 to seat 1 on 1,720, both computers;
/// `6c13ad`–`6c15e8`): `agendas[t] |= 0x40`, the receiver stamped, nothing
/// else, and no draw of the game's.
#[test]
fn a_computer_at_peace_says_so_to_a_computer_and_draws_nothing() {
    let mut sim = at_peace();
    let seed = sim.rng.seed;
    let deals = sim.leaders.tribute.clone();
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[1].aggression[2], 0);
    assert_eq!(sim.leaders.agendas[1][2], 0x40);
    assert_eq!(sim.ai.ai[2].got_diplo_message, 1_456);
    assert_eq!(
        sim.ai.ai[1].got_diplo_message, 0,
        "the stamp is the target's"
    );
    assert_eq!(sim.leaders.agendas[2][1], 0, "the bit is the sender's");
    assert_eq!(sim.rng.seed, seed, "no draw");
    assert!(sim.leaders.tribute == deals, "no deal is touched");
}

/// The block's own conditions, each alone (`6c13d7`–`6c144a`).
#[test]
fn the_peace_s_message_waits_675_frames_and_goes_once() {
    let say = |set: &dyn Fn(&mut Sim)| {
        let mut sim = at_peace();
        set(&mut sim);
        let before = sim.leaders.agendas[1][2];
        sim.offers_arm(1, 2, false, Rivals::default());
        let sent = sim.leaders.agendas[1][2] != before;
        assert_eq!(sent, sim.ai.ai[2].got_diplo_message == sim.frame);
        sent
    };
    assert!(say(&|_| ()));
    assert!(say(&|s| s.ai.ai[2].got_diplo_message = 1_456 - 0x2a3));
    assert!(!say(&|s| s.ai.ai[2].got_diplo_message = 1_456 - 0x2a2));
    assert!(!say(&|s| s.leaders.agendas[1][2] = 0x40));
    assert!(!say(&|s| s.leaders.agendas[1][2] = 8));
    assert!(say(&|s| s.leaders.agendas[1][2] = 0x10), "0x48 alone");
    assert!(!say(&|s| s.ai.ai[1].aggression[2] = 1));
    assert!(!say(&|s| s.set_diplo(1, 2, 2)), "allied");
    assert!(
        say(&|s| s.leaders.allied[1][2] = true),
        "allied one way is not both"
    );
}

/// **Past the alliance's own frame the message still goes unless the
/// alliance would** (`6c0a72`–`6c0e2f`): the gate is `((7·me + seed) % 15 +
/// 15) · 900`, 19,800 for seat 1 at seed 12,345, and each test past it that
/// refuses the alliance falls into the message.
#[test]
fn past_its_gate_an_alliance_wanted_keeps_the_message() {
    // Seat 1 scores under its target, and seat 3 over both.
    let wants = |set: &dyn Fn(&mut Sim)| {
        let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 4);
        for l in 0..4 {
            sim.cities.nation[l].human = l == 0;
            sim.leaders.score[l].score = 10 * l as i32;
        }
        sim.ai.lobby.team_style = 0;
        sim.ai.lobby.rush_rules = 0;
        sim.ai.lobby.seed = Some(12_345);
        sim.frame = 19_800;
        set(&mut sim);
        sim.own_alliance_against(1, 2, Rivals::default()).is_some()
    };
    assert!(wants(&|_| ()));
    assert!(!wants(&|s| s.frame = 19_799));
    assert!(!wants(&|s| {
        s.ai.lobby.rush_rules = 5; // no age reached
    }));
    assert!(!wants(&|s| s.ai.lobby.team_style = 1));
    assert!(!wants(&|s| s.leaders.declare[2].blacken = 2));
    assert!(!wants(&|s| s.leaders.score[1].score = 20), "not under it");
    assert!(!wants(&|s| s.set_diplo(1, 3, 2)), "an ally of mine");
    assert!(!wants(&|s| s.set_diplo(2, 0, 2)), "an ally of its");
    assert!(!wants(&|s| s.leaders.score[3].score = 19), "no third party");
    assert!(!wants(&|s| s.leaders.defeated[3] = true));
    // A human target is told instead when the seed is a multiple of eight.
    let human = |seed| {
        wants(&|s| {
            s.cities.nation[2].human = true;
            s.ai.lobby.seed = Some(seed);
            s.frame = 30_000;
        })
    };
    assert!(human(12_345) && !human(12_344));
}

/// **A computer at war with a leader it wants no war with asks it for
/// peace** (item 5537, run2866: seat 1 to seat 2 on 2,480, both computers;
/// `6c0fa1`–`6c1299`): the deal cleared, a peace asked and committed to by
/// the asker alone, `agendas[t] |= 8`, the receiver stamped. It draws
/// nothing, does not wait on the last message, and says no more: the pair
/// is still at war at the message's own test.
#[test]
fn a_computer_at_war_without_aggression_asks_for_peace() {
    let ask = |last: i64| {
        let mut sim = at_peace();
        sim.set_diplo(1, 2, 0);
        sim.ai.ai[2].got_diplo_message = last;
        let seed = sim.rng.seed;
        sim.offers_arm(1, 2, false, Rivals::default());
        assert_eq!(sim.rng.seed, seed, "no draw before the gift's frame");
        sim
    };
    for last in [0, 1_455] {
        let sim = ask(last);
        let (mine, its) = (sim.leaders.tribute[1].dip[2], sim.leaders.tribute[2].dip[1]);
        assert_eq!((mine.treaty, its.treaty), (1, 1));
        assert_eq!((mine.agree, its.agree), (1, 0), "it waits on an answer");
        assert_eq!(sim.leaders.agendas[1][2], 8);
        assert_eq!(sim.leaders.agendas[2][1] & 4, 4, "the commit's");
        assert_eq!(sim.ai.ai[2].got_diplo_message, 1_456);
        assert_eq!((sim.diplos(1, 2), sim.diplos(2, 1)), (0, 0));
    }
    // A proposal standing is not asked again.
    let mut sim = ask(0);
    sim.frame += 512;
    sim.offers_arm(1, 2, false, Rivals::default());
    assert_eq!(sim.ai.ai[2].got_diplo_message, 1_456);
}

/// The peace of who=1 to who=2 at `frame`, both computers at war, `weak`
/// of it, the walk's first good forced to `start`: the goods given, and
/// whether the stream moved by one draw.
fn gifted(frame: i64, weak: i32, start: i32, set: &dyn Fn(&mut Sim)) -> ([i32; 6], bool) {
    let mut sim = at_peace();
    sim.set_diplo(1, 2, 0);
    sim.frame = frame;
    sim.ai.ai[1].weak[2] = weak;
    sim.economy.ledgers[1].bucket = [5_000; 6];
    set(&mut sim);
    while { sim.rng }.roll() % 6 != start {
        sim.rng.roll();
    }
    let (still, mut once) = (sim.rng.seed, sim.rng);
    once.roll();
    sim.offers_arm(1, 2, false, Rivals::default());
    let (mine, its) = (sim.leaders.tribute[1].dip[2], sim.leaders.tribute[2].dip[1]);
    assert_eq!(
        (mine.treaty, its.treaty, mine.agree, its.agree),
        (1, 1, 1, 0)
    );
    assert_eq!(its.offers, mine.offers.map(|o| -o), "both records");
    assert_eq!(
        sim.leaders.tribute[1].tributes, mine.offers,
        "the commit moves what is given"
    );
    let drew = sim.rng.seed == once.seed;
    assert!(drew || sim.rng.seed == still, "one draw or none");
    (mine.offers, drew)
}

/// **The peace's gift** (item 5571, run2905: seat 6 to seat 3 on 10,656;
/// `6c0fbe`–`6c10f5`): from frame 9,000, to a target I am weak against.
/// One draw picks the good the walk starts from; the size is a hundred for
/// each of the target's Commerce levels and one more, and two hundred for
/// each age I trail it by. A good with less than the size in stock gives
/// its whole hundreds and the walk goes on; Knowledge, a good either of us
/// cannot use and one under a hundred in stock are passed over.
#[test]
fn a_peace_asked_of_a_stronger_leader_past_frame_9000_brings_goods() {
    const COMMERCE: usize = crate::tech::Line::Commerce.index();
    let none = |_: &mut Sim| {};
    // The gate: the frame, and `weak`.
    assert_eq!(gifted(8_999, 1, 0, &none), ([0; 6], false));
    assert_eq!(gifted(9_000, 0, 0, &none), ([0; 6], false));
    assert_eq!(gifted(9_000, 1, 0, &none), ([100, 0, 0, 0, 0, 0], true));
    // The start is the draw's, and Knowledge is not given.
    assert_eq!(gifted(9_000, 1, 2, &none), ([0, 0, 100, 0, 0, 0], true));
    assert_eq!(gifted(9_000, 1, 3, &none), ([0, 0, 0, 0, 100, 0], true));
    // The size: the target's Commerce, and the ages I trail; not a lead.
    let size = |its: i32, mine: i32, ages: [i32; 2]| {
        gifted(9_000, 1, 0, &move |sim: &mut Sim| {
            sim.tech[2].epoch[COMMERCE] = its;
            sim.tech[1].epoch[COMMERCE] = mine;
            (sim.tech[1].ages, sim.tech[2].ages) = (ages[0], ages[1]);
        })
        .0[0]
    };
    assert_eq!(size(3, 5, [2, 2]), 400);
    assert_eq!(size(3, 0, [1, 3]), 800);
    assert_eq!(size(3, 0, [3, 1]), 400);
    // Run as cell G1 of item 5567: a trail of 5.
    assert_eq!(size(3, 0, [0, 5]), 1_400);
    // The walk: 250 gives 200, 99 and a good it cannot use nothing, and the
    // rest comes off the next, round the end.
    let walked = gifted(9_000, 1, 4, &|sim: &mut Sim| {
        sim.tech[2].epoch[COMMERCE] = 4;
        sim.economy.ledgers[1].bucket = [99, 5_000, 5_000, 5_000, 250, 5_000];
        sim.economy.holdings[2].available[5] = false;
        sim.economy.holdings[1].available[1] = false;
    });
    assert_eq!(walked, ([0, 0, 300, 0, 200, 0], true));
    // A stock of exactly a hundred is given; of ninety-nine, not.
    let edge = gifted(9_000, 1, 0, &|sim: &mut Sim| {
        sim.tech[2].epoch[COMMERCE] = 1;
        sim.economy.ledgers[1].bucket = [100, 99, 5_000, 0, 0, 0];
    });
    assert_eq!(edge, ([100, 0, 100, 0, 0, 0], true));
    // Nothing to give: the peace is asked with nothing, the draw spent.
    let poor = gifted(9_000, 1, 0, &|sim: &mut Sim| {
        sim.economy.ledgers[1].bucket = [99; 6];
    });
    assert_eq!(poor, ([0; 6], true));
}

/// who=2 demands 600 food of who=1, both computers at peace and not
/// allied, and commits: run2879's slots 7 and 2 on 5,681.
fn demanded() -> Sim {
    let mut sim = at_peace();
    for a in 0..3u8 {
        for b in 0..a {
            sim.set_diplo(a, b, 1);
        }
    }
    for (l, h) in sim
        .economy
        .ledgers
        .iter_mut()
        .zip(sim.economy.holdings.iter_mut())
    {
        l.bucket = [5_000; 6];
        h.available = [true; 6];
    }
    sim.leaders.treaties[1][2] = 1;
    sim.leaders.treaties[2][1] = 1;
    sim.frame = 5_681;
    sim.action_offer(2, 1, Resource::Food, -600);
    sim.action_respond(2, 1, 1);
    sim
}

/// Who holds `agree` and the food in the deal, the demander's side first.
fn deal(sim: &Sim) -> [(i32, i32); 2] {
    let (a, b) = (sim.leaders.tribute[2].dip[1], sim.leaders.tribute[1].dip[2]);
    [(a.agree, a.offers[FOOD]), (b.agree, b.offers[FOOD])]
}

/// **A demand I would have to pay for is refused** (`6c035d`'s tail,
/// `6c04ec`–`6c085b`; item 5558, run2879 on 5,681): the need is positive
/// and the give is mine, so the demander's `got_diplo_message` is this
/// frame, the counteroffer is dropped, both records are cleared, nobody
/// pays and nothing is drawn. Through the pass, which the commit forces.
#[test]
fn a_demand_i_would_pay_for_is_refused() {
    let mut sim = demanded();
    assert_eq!(deal(&sim), [(1, -600), (0, 600)]);
    assert_eq!(sim.leaders.agendas[1][2] & 4, 4, "the pass is forced");
    sim.leaders.tribute[1].counteroffer[2] = 1;
    let before = sim.rng.seed;
    sim.diplomacy(1);
    assert_eq!(sim.ai.ai[2].got_diplo_message, 5_681);
    assert_eq!(sim.leaders.tribute[1].counteroffer[2], 0);
    assert_eq!(deal(&sim), [(0, 0), (0, 0)]);
    assert_eq!(sim.economy.ledgers[1].bucket[FOOD], 5_000);
    assert_eq!((sim.diplos(1, 2), sim.diplos(2, 1)), (1, 1));
    assert_eq!(sim.rng.seed, before, "no draw");
}

/// A stream whose next draw is odd, or even.
fn next_draw(sim: &mut Sim, odd: bool) {
    while ({ sim.rng }.roll() & 1 != 0) != odd {
        sim.rng.roll();
    }
}

/// **The five gates of the coin** (`6c0360`–`6c03ce`): with `aggression`
/// set and the pair at peace the arm draws once; an alliance asked,
/// `aggression` 0, a war on either side, an alliance on both, or the rush
/// rules each go to the refusal with no draw. Called at the arm itself:
/// the pass brings no such pair here (`6be4eb`–`6be508`).
#[test]
fn the_refusal_draws_only_at_a_peace_i_want_to_end() {
    let refused = |set: &dyn Fn(&mut Sim)| {
        let mut sim = demanded();
        sim.ai.ai[1].aggression[2] = 1;
        next_draw(&mut sim, true);
        set(&mut sim);
        let before = sim.rng.seed;
        sim.refuse_or_declare(1, 2);
        let stamped = sim.ai.ai[2].got_diplo_message == 5_681;
        assert_eq!(stamped, sim.rng.seed == before, "the refusal, or the coin");
        assert_eq!(deal(&sim), [(0, 0), (0, 0)], "answered either way");
        stamped
    };
    assert!(!refused(&|_| ()), "the coin is drawn");
    assert!(refused(&|s| s.leaders.tribute[1].dip[2].treaty = 2));
    assert!(refused(&|s| s.ai.ai[1].aggression[2] = 0));
    assert!(refused(&|s| s.leaders.at_war[1][2] = true));
    assert!(refused(&|s| s.leaders.at_war[2][1] = true));
    assert!(refused(&|s| s.set_diplo(1, 2, 2)));
    assert!(
        !refused(&|s| s.leaders.allied[1][2] = true),
        "one side allied"
    );
    assert!(refused(&|s| s.ai.lobby.rush_rules = 5));
}

/// **The coin** (`6c03e1`–`6c04df`): odd declares war, after the proposal
/// is answered, and stamps nothing of its own; even is the refusal.
#[test]
fn an_odd_coin_declares_and_an_even_one_refuses() {
    let mut sim = demanded();
    sim.ai.ai[1].aggression[2] = 1;
    sim.leaders.tribute[1].counteroffer[2] = 1;
    let mut even = sim.clone();
    next_draw(&mut sim, true);
    sim.refuse_or_declare(1, 2);
    assert!(sim.is_enemy(1, 2) && sim.is_enemy(2, 1));
    assert_eq!(deal(&sim), [(0, 0), (0, 0)]);
    assert_eq!(sim.ai.ai[2].got_diplo_message, 0, "not the refusal's stamp");

    next_draw(&mut even, false);
    let mut stream = even.rng;
    stream.roll();
    even.refuse_or_declare(1, 2);
    assert_eq!((even.diplos(1, 2), even.diplos(2, 1)), (1, 1));
    assert_eq!(even.ai.ai[2].got_diplo_message, 5_681);
    assert_eq!(even.leaders.tribute[1].counteroffer[2], 0);
    assert_eq!(even.rng.seed, stream.seed, "one draw");
}

/// **A target that holds World Government is turned on** (item 5600,
/// `docs/RECGAME.md` §241): the victory arm at team style 0, a target at
/// peace with no clock running, or while it is researching it. The same pass
/// goes on without the tech, under another `VICTORY`, and at a mutual ally.
#[test]
fn a_holder_of_world_government_is_turned_on() {
    let pass = |held: bool, queued: i32, victory: i32, diplo: i32| {
        let mut sim = at_war();
        let gg = sim.lay_world_government();
        sim.tech[0].queued.resize(gg + 1, 0);
        sim.tech[0].queued[gg] = queued;
        sim.set_diplo(0, 1, diplo);
        sim.ai.lobby.victory = victory;
        sim.tech[0].tech[gg] = held;
        let ended = sim.style_zero_arms(1, 0).is_none();
        (ended, sim.diplos(1, 0), sim.leaders.agendas[1][0] & 0x20)
    };
    assert_eq!(pass(true, 0, 0, 1), (true, 0, 0x20));
    assert_eq!(pass(false, 1, 0, 1), (true, 0, 0x20), "being researched");
    assert_eq!(pass(false, 0, 0, 1), (false, 1, 0), "nobody holds it");
    assert_eq!(pass(true, 0, 1, 1), (false, 1, 0), "no victory by it");
    assert_eq!(pass(true, 0, 0, 2), (false, 2, 0), "an ally's");
}

/// Six seats at team style 0, who=0 a person at war with who=1, a computer:
/// 22,500 on seed 12,340 at difficulty 3, who=0 on top, two above who=1, no
/// clock, and a `VICTORY` that asks for none.
fn led() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 6);
    for l in 0..6 {
        sim.cities.nation[l].human = l == 0;
        sim.leaders.score[l].score = [100, 10, 50, 10, 5, 0][l];
    }
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.difficulty = 3;
    sim.ai.lobby.rush_rules = 0;
    sim.ai.lobby.victory = 1;
    sim.ai.lobby.seed = Some(12_340);
    sim.set_diplo(0, 1, 0);
    sim.frame = 22_500;
    sim
}

/// **A computer turns on a person who leads the score** (item 5690,
/// `docs/RECGAME.md` §278; `Leader::diplomacy@006bc950`): each term of the gate off in turn, as the
/// original answered it on row 2056's 23,040. At war the bit is the whole of
/// it; at peace it declares, where the rush rules allow.
#[test]
fn a_person_who_leads_is_turned_on() {
    let pass = |change: &dyn Fn(&mut Sim)| {
        let mut sim = led();
        change(&mut sim);
        let (seed, was) = (sim.rng.seed, sim.leaders.tribute[1].dip[0]);
        let ended = sim.style_zero_arms(1, 0).is_none();
        assert_eq!(sim.rng.seed, seed, "no draw");
        assert_eq!(sim.leaders.tribute[1].dip[0], was, "nothing asked");
        assert_eq!(sim.ai.ai[0].got_diplo_message, 0, "no stamp");
        assert_eq!(sim.leaders.agendas[1][0] & 0x20 != 0, ended, "the bit");
        (ended, sim.diplos(1, 0))
    };
    let (turned, not) = ((true, 0), (false, 0));
    assert_eq!(pass(&|_| ()), turned);
    assert_eq!(pass(&|s| s.ai.lobby.victory = 0), turned, "any VICTORY");
    // The difficulty.
    assert_eq!(pass(&|s| s.ai.lobby.difficulty = 2), not);
    assert_eq!(pass(&|s| s.ai.lobby.difficulty = 4), turned);
    // A person, and the top score: a tie goes to the higher slot.
    assert_eq!(pass(&|s| s.cities.nation[0].human = false), not);
    // who=2 is over who=1 already, so the count stands at two throughout.
    assert_eq!(pass(&|s| s.leaders.score[2].score = 99), turned);
    assert_eq!(pass(&|s| s.leaders.score[2].score = 100), not, "a tie");
    assert_eq!(
        pass(&|s| s.leaders.score[2].score = 101),
        not,
        "not the top"
    );
    // Under three above: an equal is not above, an ally of mine is, the
    // defeated are not.
    assert_eq!(pass(&|s| s.leaders.score[3].score = 11), not, "three above");
    let ally = |s: &mut Sim| {
        s.leaders.score[3].score = 11;
        s.set_diplo(1, 3, 2);
    };
    assert_eq!(pass(&ally), not, "an ally counts");
    let fallen = |s: &mut Sim| {
        s.leaders.score[3].score = 11;
        s.leaders.defeated[3] = true;
    };
    assert_eq!(pass(&fallen), turned, "the defeated do not");
    // The frame, by the seed's last digit.
    assert_eq!(pass(&|s| s.frame = 22_499), not);
    let five = |frame: i64| {
        move |s: &mut Sim| {
            s.ai.lobby.seed = Some(12_345);
            s.frame = frame;
        }
    };
    assert_eq!(pass(&five(26_999)), not);
    assert_eq!(pass(&five(27_000)), turned);
    // Never a mutual ally; at peace the war is declared, or forbidden.
    assert_eq!(pass(&|s| s.set_diplo(0, 1, 2)), (false, 2));
    assert_eq!(pass(&|s| s.set_diplo(0, 1, 1)), (true, 0), "declared");
    let rushed = |s: &mut Sim| {
        s.set_diplo(0, 1, 1);
        s.ai.lobby.rush_rules = 7;
    };
    assert_eq!(pass(&rushed), (true, 1), "the bit alone");
}
