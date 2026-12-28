//! An alliance asked, on a fixture (`docs/LEADERS.md` §7.2): who=0 a human,
//! who=1 a computer, who=2 a computer, all at peace, team style 0,
//! difficulty 0, `VICTORY` 0, every Military epoch 0. run1575's French
//! answer of 1051 is the diff (`rondata::diff::diplomacy_take::
//! run1575_s_alliance_is_found_short`).

use super::Rivals;
use crate::{Sim, Tuning, World};

fn three() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 3);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.cities.nation[2].human = false;
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.difficulty = 0;
    sim.ai.lobby.victory = 0;
    sim.frame = 5_000;
    sim
}

/// `p` asks `who=1` for an alliance (`action_treaty`) and commits to it.
fn ask(sim: &mut Sim, p: crate::Player) {
    sim.action_treaty(p, 1, 2);
    sim.action_respond(p, 1, 1);
}

fn answer(sim: &mut Sim, t: usize, rivals: Rivals) {
    sim.offers_arm(1, t, false, rivals);
}

/// run1575's shape: a human asks at peace for nothing. The price `(0 + 1) ·
/// 200` comes off `S` = 0, the need is 200, and with no give of mine it is
/// the counteroffer: `counteroffer[0]` 1, both agreements withdrawn, the
/// records kept (`treaty` 2), no alliance, `good_deeds` untouched.
#[test]
fn an_alliance_asked_for_nothing_is_found_short() {
    let mut sim = three();
    ask(&mut sim, 0);
    assert_eq!(
        sim.leaders.tribute[0].dip[1].agree, 1,
        "the human committed"
    );
    answer(&mut sim, 0, Rivals::default());
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 1);
    assert_eq!((a.agree, b.agree), (0, 0));
    assert_eq!((a.treaty, b.treaty), (2, 2));
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (1, 1));
    assert_eq!(sim.leaders.declare[1].good_deeds[0], 0);
}

/// The comparison can flip: `good_deeds` of 200 pays the price, the need is
/// 0 and the alliance is accepted — set both ways, both records cleared,
/// `counteroffer` 0, and `good_deeds` charged the need (0) again.
#[test]
fn good_deeds_that_pay_the_price_accept() {
    let mut sim = three();
    sim.leaders.declare[1].good_deeds[0] = 200;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (2, 2));
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 0);
    assert_eq!(sim.leaders.tribute[0].dip[1].treaty, -1);
    assert_eq!(sim.leaders.declare[1].good_deeds[0], 200);
}

/// At war the price doubles: 400 against `good_deeds` 200 is short, 400
/// pays it. A capital lost to a third party takes 400 off the price.
#[test]
fn war_doubles_the_price_and_a_lost_capital_takes_400_off() {
    let mut sim = three();
    sim.set_diplo(0, 1, 0);
    sim.leaders.declare[1].good_deeds[0] = 200;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 1, "400 against 200");
    assert_eq!(sim.diplos(1, 0), 0);
    let mut sim = three();
    sim.set_diplo(0, 1, 0);
    ask(&mut sim, 0);
    let lost = Rivals {
        capital: Some(2),
        racer: None,
    };
    answer(&mut sim, 0, lost);
    assert_eq!((sim.diplos(0, 1), sim.diplos(1, 0)), (2, 2), "400 − 400");
}

/// A rusher asks 100 more, a boomer below epoch 4 100 less.
#[test]
fn a_rusher_asks_more_and_a_boomer_less() {
    let mut sim = three();
    sim.ai.ai[1].player_flags = 1 << 13;
    sim.leaders.declare[1].good_deeds[0] = 100;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!(sim.diplos(1, 0), 2, "the boomer's 100 is paid");
    let mut sim = three();
    sim.ai.ai[1].player_flags = 1 << 12;
    sim.leaders.declare[1].good_deeds[0] = 200;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!(
        sim.leaders.tribute[1].counteroffer[0], 1,
        "the rusher's 300"
    );
}

/// An ally of mine refuses the alliance at team style 0 (`num_allies`):
/// rejected, since I had not committed — both records cleared, both
/// agreements withdrawn, no counteroffer.
#[test]
fn an_ally_of_mine_refuses() {
    let mut sim = three();
    sim.set_diplo(1, 2, 2);
    assert_eq!(sim.num_allies(1), 1);
    sim.leaders.declare[1].good_deeds[0] = 10_000;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!((a.treaty, b.treaty, a.agree, b.agree), (-1, -1, 0, 0));
    assert_eq!(sim.leaders.tribute[1].counteroffer[0], 0);
    assert_eq!(sim.diplos(1, 0), 1);
}

/// A victory clock anywhere refuses it, and so does any team style but 0,
/// 7, 8 and 11.
#[test]
fn a_victory_clock_or_a_locked_style_refuses() {
    let mut sim = three();
    sim.ai.ai[2].popwin_timer = 1;
    assert!(sim.is_victory_timer());
    sim.leaders.declare[1].good_deeds[0] = 10_000;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!(sim.leaders.tribute[0].dip[1].treaty, -1);
    assert_eq!(sim.diplos(1, 0), 1);
    sim.ai.lobby.victory = 1;
    assert!(!sim.is_victory_timer(), "no clock counts outside VICTORY 0");
    let mut sim = three();
    sim.ai.lobby.team_style = 1;
    sim.leaders.declare[1].good_deeds[0] = 10_000;
    ask(&mut sim, 0);
    answer(&mut sim, 0, Rivals::default());
    assert_eq!(sim.leaders.tribute[0].dip[1].treaty, -1);
}

/// Two computers with `aggression[t]` 0 ally at once, whatever the price,
/// and the counteroffer is cleared after the accept.
#[test]
fn two_computers_ally_at_once() {
    let mut sim = three();
    sim.leaders.tribute[1].counteroffer[2] = 1;
    ask(&mut sim, 2);
    answer(&mut sim, 2, Rivals::default());
    assert_eq!((sim.diplos(1, 2), sim.diplos(2, 1)), (2, 2));
    assert_eq!(sim.leaders.tribute[1].counteroffer[2], 0);
    let mut sim = three();
    sim.ai.ai[1].aggression[2] = 1;
    sim.set_diplo(1, 2, 0);
    ask(&mut sim, 2);
    answer(&mut sim, 2, Rivals::default());
    assert_eq!(sim.leaders.tribute[1].counteroffer[2], 1, "priced instead");
}

/// `num_allies` counts live mutual allies only; `num_team_members(·, 1)`
/// counts me and, at team style 0, a lobby teammate (0..3) I am allied
/// with; and `action_respond`'s team gate refuses an alliance to a party
/// with an ally off its team.
#[test]
fn the_counts_and_the_team_gate() {
    let mut sim = three();
    sim.leaders.team = vec![0, 1, 0];
    sim.set_diplo(0, 2, 2);
    assert_eq!((sim.num_allies(0), sim.num_team_members(0, true)), (1, 2));
    sim.leaders.defeated[2] = true;
    assert_eq!((sim.num_allies(0), sim.num_team_members(0, true)), (0, 1));
    sim.leaders.defeated[2] = false;
    assert!(
        sim.alliance_open(0, 1),
        "the human's one ally is his teammate"
    );
    sim.leaders.team = vec![0, 1, 1];
    assert!(!sim.alliance_open(0, 1), "an ally off his team");
    // The gate on an executed alliance: both committed, nothing exchanged.
    sim.action_treaty(1, 0, 2);
    sim.leaders.tribute[1].dip[0].agree = 1;
    sim.action_respond(0, 1, 1);
    let (a, b) = (sim.leaders.tribute[0].dip[1], sim.leaders.tribute[1].dip[0]);
    assert_eq!((a.treaty, b.treaty, a.agree, b.agree), (-1, -1, 0, 0));
    assert_eq!(sim.diplos(0, 1), 1, "refused");
    sim.leaders.team = vec![0, 1, 0];
    sim.action_treaty(1, 0, 2);
    sim.leaders.tribute[1].dip[0].agree = 1;
    sim.action_respond(0, 1, 1);
    assert_eq!(sim.diplos(0, 1), 2, "allowed");
}

/// `LAB_006be372`'s third party: a live slot neither side's ally running a
/// clock.
#[test]
fn a_third_party_racing_a_clock_is_noted() {
    let mut sim = three();
    assert_eq!(sim.racing_third_party(1, 0), None);
    sim.leaders.endgame[2].wonderwin_timer = 1;
    assert_eq!(sim.racing_third_party(1, 0), Some(2));
    sim.set_diplo(0, 2, 2);
    assert_eq!(sim.racing_third_party(1, 0), None, "the target's ally");
}

/// Six seats at peace, who=1 a computer scoring 10 and who=0 the human top
/// scorer at 100, `above` more of the rest scoring 20 to 40 (the others 0).
fn ranked(above: usize) -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 6);
    sim.cities.nation[0].human = true;
    for l in 1..6 {
        sim.cities.nation[l].human = false;
    }
    sim.ai.lobby.team_style = 0;
    sim.frame = 4_328;
    sim.leaders.score[0].score = 100;
    sim.leaders.score[1].score = 10;
    for (i, l) in (2..6).enumerate() {
        sim.leaders.score[l].score = if i + 1 < above { 20 + 10 * i as i32 } else { 0 };
    }
    sim
}

/// Item 4496's killer: with four leaders outscoring me and the top scorer
/// the target, the offers arm draws the game's random at `6c0980` (the
/// sample on 4328, theirs' `Leader::diplomacy+0x4035`), whether or not the
/// coin then proposes; with three it draws nothing. An odd coin to the
/// human proposes the alliance; an even one leaves the records alone.
#[test]
fn the_top_scorer_is_drawn_for_with_four_above_me() {
    let (above, top) = ranked(4).score_rank(1);
    assert_eq!((above, top), (4, Some(0)));
    let mut sim = ranked(3);
    assert_eq!(sim.score_rank(1).0, 3);
    let seed = sim.rng.seed;
    sim.offers_arm(1, 0, false, Rivals::default());
    assert_eq!(sim.rng.seed, seed, "three above: no draw");
    for s in 0..8u32 {
        let mut sim = ranked(4);
        sim.rng.seed = s;
        let mut coin = sim.rng;
        let odd = coin.roll() & 1 != 0;
        let before = sim.leaders.tribute[1].dip[0];
        sim.offers_arm(1, 0, false, Rivals::default());
        assert_ne!(sim.rng.seed, s, "four above: one draw");
        let (a, b) = (sim.leaders.tribute[1].dip[0], sim.leaders.tribute[0].dip[1]);
        if odd {
            assert_eq!((a.treaty, b.treaty, a.agree), (2, 2, 1), "proposed");
            assert_eq!(sim.leaders.agendas[1][0] & 8, 8);
            assert_eq!(sim.ai.ai[0].got_diplo_message, 4_328);
        } else {
            assert_eq!(a, before, "an even coin proposes nothing");
        }
    }
}

/// A tie for the top goes to the later slot, and a negative field has no
/// top scorer (the running best starts at 0).
#[test]
fn the_top_scorer_is_the_last_at_the_best() {
    let mut sim = ranked(0);
    sim.leaders.score[0].score = 10;
    assert_eq!(
        sim.score_rank(1),
        (0, Some(1)),
        "0 and 1 tie at 10: the later"
    );
    for l in 0..6 {
        sim.leaders.score[l].score = -1;
    }
    assert_eq!(sim.score_rank(1), (0, None));
}

/// Eight seats at team style 0 and nobody at war, none a person: who=6 at
/// 100 points on its target who=7 at 110, on row 2056's frame and seed. The
/// other six are under both, so no third party stands.
fn eight() -> Sim {
    let mut sim = Sim::new(Tuning::RON, World::new(2, 2), 8);
    for l in 0..8 {
        sim.cities.nation[l].human = false;
        sim.leaders.score[l].score = [10, 10, 10, 10, 10, 10, 100, 110][l];
        sim.ai.ai[l].got_diplo_message = 22_152;
    }
    sim.ai.lobby.team_style = 0;
    sim.ai.lobby.rush_rules = 0;
    sim.ai.lobby.victory = 1;
    sim.ai.lobby.seed = Some(12_340);
    sim.leaders.agendas[6][7] = 0x40;
    sim.frame = 23_112;
    sim
}

/// Whom who=6 asks who=7 to attack, on [`eight`] with `change` made: the
/// whole of the proposal is asserted where it asks, and that it asks nothing
/// where it does not.
fn asked_on(rivals: Rivals, change: &dyn Fn(&mut Sim)) -> Option<usize> {
    let mut sim = eight();
    change(&mut sim);
    let seed = sim.rng.seed;
    sim.offers_arm(6, 7, false, rivals);
    assert_eq!(sim.rng.seed, seed, "no draw");
    let (mine, its) = (sim.leaders.tribute[6].dip[7], sim.leaders.tribute[7].dip[6]);
    assert_eq!(mine.attacks, its.attacks, "both records");
    let on: Vec<usize> = (0..8).filter(|&k| mine.attacks[k] == 1).collect();
    assert!(on.len() < 2, "one war is asked");
    let stamp = sim.ai.ai[7].got_diplo_message;
    let agendas = (sim.leaders.agendas[6][7], sim.leaders.agendas[7][6]);
    if on.is_empty() {
        assert_eq!((mine.treaty, mine.agree, stamp), (-1, 0, 22_152));
        assert_eq!(agendas, (0x40, 0));
        return None;
    }
    assert_eq!((mine.treaty, its.treaty), (2, 2));
    assert_eq!((mine.agree, its.agree), (1, 0), "it waits on an answer");
    assert_eq!((mine.offers, its.offers), ([0; 6], [0; 6]), "no good");
    assert_eq!((stamp, agendas), (23_112, (0x48, 4)));
    Some(on[0])
}

/// **A computer allies with another against a third** (item 5699,
/// `docs/RECGAME.md` §280; `Leader::diplomacy@006bc950` `6c0a72`–`6c0f45`):
/// whom it asks the war on, each weight beside its control. Slot 0 stands
/// first, so it keeps every tie.
#[test]
fn a_computer_allies_against_a_third() {
    let free = Rivals::default();
    let weigh = |zero: i32, three: i32, change: &dyn Fn(&mut Sim)| {
        asked_on(free, &|s: &mut Sim| {
            s.leaders.score[0].score = zero;
            s.leaders.score[3].score = three;
            change(s);
        })
    };
    let none = |_: &mut Sim| {};
    // It scores as much as both of us, and a tie is the lower slot's.
    assert_eq!(weigh(10, 109, &none), None);
    assert_eq!(weigh(10, 110, &none), Some(3));
    assert_eq!(weigh(110, 110, &none), Some(0));
    // The top scorer has nothing for it: `6c0da2` compares a score with a
    // slot.
    assert_eq!(weigh(110, 149, &none), Some(0), "no more for the top");
    // Three halves of my score, then twice it.
    assert_eq!(weigh(149, 150, &none), Some(3));
    assert_eq!(weigh(150, 199, &none), Some(0));
    assert_eq!(weigh(199, 200, &none), Some(3));
    // My enemy, by three, on either side's word.
    assert_eq!(weigh(110, 110, &|s| s.set_diplo(6, 3, 0)), Some(3));
    assert_eq!(weigh(110, 110, &|s| s.leaders.at_war[3][6] = true), Some(3));
    assert_eq!(
        weigh(150, 110, &|s| s.set_diplo(6, 3, 0)),
        Some(3),
        "3 over 2"
    );
    assert_eq!(
        weigh(200, 110, &|s| s.set_diplo(6, 3, 0)),
        Some(0),
        "not over 4"
    );
    // The target's enemy is worth less than one it must turn on.
    assert_eq!(weigh(110, 110, &|s| s.set_diplo(7, 0, 0)), Some(3));
    let both = |s: &mut Sim| {
        s.set_diplo(7, 0, 0);
        s.set_diplo(7, 3, 0);
    };
    assert_eq!(weigh(110, 110, &both), Some(0));
    // A person, by two.
    assert_eq!(
        weigh(110, 110, &|s| s.cities.nation[3].human = true),
        Some(3)
    );
    assert_eq!(
        weigh(150, 110, &|s| s.cities.nation[3].human = true),
        Some(0),
        "2 is not over 2"
    );
    // Out of play, nobody.
    assert_eq!(weigh(10, 110, &|s| s.leaders.defeated[3] = true), None);

    // The racing third party at any score, over the most a score can weigh;
    // my capital's holder over both, and ahead of the target's `blacken`.
    let most = |s: &mut Sim| {
        s.leaders.score[0].score = 200;
        s.cities.nation[0].human = true;
        s.set_diplo(6, 0, 0);
    };
    let (capital, racer) = (Some(4), Some(3));
    assert_eq!(asked_on(free, &most), Some(0));
    let racing = Rivals {
        capital: None,
        racer,
    };
    assert_eq!(asked_on(racing, &most), Some(3));
    let held = Rivals { capital, racer };
    assert_eq!(asked_on(held, &most), Some(4));
    let first = Rivals {
        capital: Some(2),
        racer,
    };
    assert_eq!(asked_on(first, &most), Some(2), "the walk ends there");
    let feared = |s: &mut Sim| {
        most(s);
        s.leaders.declare[7].blacken = 2;
    };
    assert_eq!(asked_on(free, &feared), None);
    assert_eq!(asked_on(held, &feared), Some(4));
    assert_eq!(asked_on(racing, &feared), Some(3));
}

/// The original's answers on 240 seeded pokes of row 2056's 23,112, seat 6
/// at 3,635 points on seat 7 at 4,119: `Leader::diplomacy@006bc950` run whole
/// under the emulator by the pass of 2026-12-27, night
/// (`pass-1242/runner-1/third.py`, seed 1242; 240 of 240). A row is `scores:
/// relations:asked on`, a digit a seat for seats 0, 2, 3, 4 and 5: the
/// score's place in [`POKED`]; 1 at war with seat 6, 2 at war with seat 7
/// and 4 a person; and the seat the attack names.
const ASKED: &str = "\
    16276:45222:2 5a536:30122:3 66798:46433:4 72239:05617:5 27496:30601:5 3a029:13032:2 \
    81353:14115:0 69995:04213:4 54970:32061:0 9252a:03362:0 15492:30030:4 21706:50020:0 \
    7307a:23247:5 61434:74250:0 64422:32140:3 33566:37211:4 6592a:54327:5 11529:33721:5 \
    21958:70307:5 05397:27010:4 87439:25141:2 17344:61241:2 78533:30502:3 4aa96:32036:4 \
    27290:70140:4 50082:36222:0 78536:24554:3 0354a:31221:5 0a109:30753:5 18836:02257:5 \
    8aa60:22113:3 3807a:02640:4 04252:15130:2 83215:32302:0 54827:31016:2 83327:50540:0 \
    22916:52761:3 567a6:00300:3 62234:74021:0 85546:11210:0 94399:27341:5 54936:05620:2 \
    28823:00140:3 63367:30215:5 44727:03306:2 16037:01675:5 54908:23213:5 58534:62325:5 \
    359a7:63150:4 13018:04137:5 77574:51416:0 73148:50130:0 56125:16210:0 30040:30130:4 \
    38934:32077:5 11970:73310:3 94879:01407:5 47667:03413:4 29802:70261:0 26357:27010:2 \
    0a823:15125:2 31485:11116:4 22141:25641:2 91858:13114:0 a6067:37500:0 13556:21014:4 \
    6717a:23005:5 a6a0a:14300:0 61022:71212:0 75689:23520:3 32900:60034:3 61046:24643:4 \
    5311a:72712:0 a9333:20010:2 81614:62352:4 96044:53473:0 a6222:20032:0 42322:20734:3 \
    65165:73101:0 13026:06040:4 46490:70176:4 46784:61310:4 53a21:77400:0 24280:32532:4 \
    133a0:23061:4 89681:01252:4 130a3:47115:4 a4803:50444:0 59697:02110:4 0a11a:17400:2 \
    7916a:54212:0 47739:12172:0 a8329:57150:0 a2459:03114:5 47332:60202:0 65796:22142:4 \
    31121:30331:5 73858:21701:3 14a11:16110:3 a8613:71230:0 97686:30262:0 93253:02202:0 \
    503aa:01342:4 60845:31772:3 31a32:40422:3 53975:21741:3 71320:47232:0 94951:01301:3 \
    75788:33115:5 05819:54133:3 0131a:20260:5 3aa09:00340:3 15961:30015:4 34158:62202:5 \
    78464:67101:2 15492:50173:4 85236:30205:5 66794:62007:5 50707:12076:0 a1a10:60336:3 \
    00793:04331:4 a9268:42321:5 24126:04450:4 7a702:22517:3 71094:32001:5 25526:32410:3 \
    84008:12623:0 76454:11023:0 07294:57257:4 62714:43102:3 18a89:34026:2 45941:02003:3 \
    683a0:21252:4 02793:73102:3 48905:15603:2 77793:50000:0 36863:72005:5 14809:01126:3 \
    66474:35734:2 84136:25240:2 45134:51001:0 76931:35056:2 26336:31325:5 a9102:31116:2 \
    701a0:21054:4 25a3a:30162:3 00677:02206:5 a105a:71210:0 93767:71522:0 46a18:06160:3 \
    10a81:67132:3 71442:34120:3 5223a:70716:0 54018:01503:5 64674:43101:3 72799:73057:4 \
    575a0:11312:4 54654:35445:2 42984:05232:4 7a286:73721:0 77850:11247:0 55281:41224:2 \
    13619:10171:5 11648:35716:3 28334:14013:2 aa852:25300:2 59800:21402:2 1340a:17771:5 \
    13075:32614:4 893a6:23461:2 396a0:10500:3 56436:71320:0 86611:03030:0 96799:65102:2 \
    1a049:73226:2 a6304:61020:2 16336:60362:2 75762:22702:3 59407:11033:2 79a31:71100:2 \
    01831:12110:3 945a1:03054:4 72220:50276:0 9797a:63522:3 36658:64077:5 87993:71231:0 \
    2331a:10366:5 51a58:40330:3 01099:62022:4 3a692:40123:3 337a4:31106:3 a146a:22633:5 \
    a748a:10324:0 7202a:44104:5 943a3:53155:0 a62a0:14605:0 99088:35003:2 14453:12252:4 \
    61578:26656:4 42179:32406:5 2a747:62224:5 7367a:30043:5 09866:02114:3 4284a:13406:3 \
    88013:12216:0 a0670:31420:0 11514:16203:5 04784:17031:2 82655:31131:0 a8471:41236:2 \
    74932:13471:3 71468:55407:5 08527:73204:2 6a354:04302:2 431a7:33371:4 2285a:52104:3 \
    29a56:00323:3 aa441:61060:2 51a70:63413:3 86502:30662:0 82521:23643:0 a3808:54232:0 \
    5247a:57307:5 a3993:01032:4 91082:01200:0 99632:03032:2 16a42:31130:3 67a08:40111:3 \
    3a092:12513:4 16039:40411:5 64221:12134:0 90712:20104:3 31464:34303:3 1128a:62222:4 \
    315a2:02343:4 40779:53612:0 a3920:22210:4 83890:07221:0 8a136:46506:0 9a616:21174:2";

/// The scores [`ASKED`] was poked with.
const POKED: [i32; 11] = [
    4118, 4119, 4200, 5451, 5452, 5453, 6000, 7269, 7270, 7271, 9000,
];

/// [`ASKED`], row for row.
#[test]
fn a_third_party_is_chosen_as_the_original_chose_it() {
    let rows: Vec<&str> = ASKED.split_whitespace().collect();
    assert_eq!(rows.len(), 240);
    for row in rows {
        let digit = |i: usize| row.as_bytes()[i] as char;
        let got = asked_on(Rivals::default(), &|s: &mut Sim| {
            (s.leaders.score[6].score, s.leaders.score[7].score) = (3635, 4119);
            s.leaders.defeated[1] = true;
            for (i, k) in [0, 2, 3, 4, 5].into_iter().enumerate() {
                s.leaders.score[k].score = POKED[digit(i).to_digit(16).unwrap() as usize];
                let bits = digit(6 + i).to_digit(8).unwrap();
                s.set_diplo(6, k as crate::Player, i32::from(bits & 1 == 0));
                s.set_diplo(7, k as crate::Player, i32::from(bits & 2 == 0));
                s.cities.nation[k].human = bits & 4 != 0;
            }
        });
        assert_eq!(got, digit(12).to_digit(8).map(|k| k as usize), "{row}");
    }
}

/// **The two passes of row 2056's 23,112**, seat 6 asking and seat 7, whose
/// pass the commit forces, answering on the same tick: every word the
/// original wrote. Then the answers it gave with the state changed between
/// the two (`pass-1242/runner-1/cells.py`, R1 to R7), as `(6 and 7, 7 and 0,
/// 6 and 0, agendas[6][7], hired against 0)`.
#[test]
fn the_ally_asked_answers_on_the_same_tick() {
    let play = |between: &dyn Fn(&mut Sim)| {
        let mut sim = eight();
        sim.leaders.score[0].score = 154;
        sim.set_diplo(6, 0, 0);
        sim.leaders.treaties[6][7] = 1;
        sim.leaders.treaties[7][6] = 1;
        sim.leaders.agendas[7][6] = 8;
        let seed = sim.rng.seed;
        sim.diplomacy(6);
        assert_eq!(sim.leaders.tribute[7].dip[6].treaty, 2, "asked");
        assert_eq!(sim.leaders.agendas[7][6], 0xc, "forced");
        between(&mut sim);
        sim.diplomacy(7);
        assert_eq!(sim.rng.seed, seed, "no draw");
        sim
    };
    let said = |s: &Sim| {
        let hired = s.leaders.declare[6].hire_stamp[0] != 0;
        assert!(!s.any_proposals(6, 7) && !s.any_proposals(7, 6), "cleared");
        (
            s.diplos(6, 7),
            s.diplos(7, 0),
            s.diplos(6, 0),
            s.leaders.agendas[6][7],
            hired,
        )
    };
    let sim = play(&|_| ());
    assert_eq!(said(&sim), (2, 0, 0, 0x4c, true));
    assert_eq!((sim.diplos(7, 6), sim.diplos(0, 7)), (2, 0));
    assert_eq!(sim.leaders.agendas[7][6], 8);
    assert_eq!(sim.ai.ai[7].got_diplo_message, 23_112);
    for (p, ally) in [(6, 7), (7, 6)] {
        let d = &sim.leaders.declare[p];
        assert_eq!((d.hire_stamp[0], d.hire_who[0]), (23_112, ally));
    }

    let after = |between: &dyn Fn(&mut Sim)| said(&play(between));
    let refused = (1, 1, 0, 0x48, false);
    assert_eq!(after(&|s| s.set_diplo(7, 5, 2)), refused, "an ally of 7's");
    let clock = |s: &mut Sim| s.ai.ai[3].popwin_timer = 5;
    let raced = |s: &mut Sim| {
        clock(s);
        s.ai.lobby.victory = 0;
    };
    assert_eq!(after(&raced), refused, "a clock runs");
    let allied = (2, 0, 0, 0x4c, true);
    assert_eq!(after(&clock), allied, "at another `VICTORY`");
    // A yes that makes no alliance: an ally of 6's, and a fallen one of 7's
    // that the attack names.
    assert_eq!(after(&|s| s.set_diplo(6, 5, 2)), (1, 1, 0, 0x4c, false));
    let fallen = |s: &mut Sim| {
        s.set_diplo(7, 0, 2);
        s.leaders.defeated[0] = true;
    };
    assert_eq!(after(&fallen), (1, 2, 0, 0x4c, false));
    assert_eq!(after(&|s| s.set_diplo(7, 0, 0)), allied, "at war already");
    assert_eq!(after(&|s| s.set_diplo(6, 0, 1)), allied, "both declare");
    let rushed = |s: &mut Sim| s.ai.lobby.rush_rules = 7;
    assert_eq!(after(&rushed), (2, 1, 0, 0x4c, false), "no war, no hire");
}
