use super::*;
use crate::world::{Cell, Terrain, World};

/// A two-player sim on a 60×60 map, row 0 a sea and the rest one land
/// region (the territory arm's `land_size` counts regions from 1).
fn sim() -> Sim {
    let mut w = World::new(60, 60);
    let sea = w.add_region(Terrain::Sea);
    let land = w.add_region(Terrain::Land);
    for y in 0..60 {
        for x in 0..60 {
            w.set_region(Cell::new(x, y), if y == 0 { sea } else { land });
        }
    }
    Sim::new(crate::Tuning::RON, w, 2)
}

/// `Leader::init`'s image: `defeated_by` −1, every other leaf 0.
#[test]
fn the_init_image_is_minus_one_and_zeros() {
    let s = sim();
    let v: Vec<i64> = ENDGAME_LEAVES
        .iter()
        .map(|k| s.leader_endgame_leaf(1, k).unwrap())
        .collect();
    assert_eq!(v, [-1, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.leader_endgame_leaf(1, "frame_battle"), None);
}

/// The scaling every `Game::*_timer` shares: `(35 + xs·t) / 70`, at least
/// 1, and 0 for a constant below 1. A 60-wide map's wonder clock is 3857
/// frames, its territory clock and its capital countdown 3086.
#[test]
fn the_timers_scale_by_the_map_s_width_over_the_standard_size() {
    assert_eq!(scaled_timer(4500, 60), 3857);
    assert_eq!(scaled_timer(3600, 60), 3086);
    assert_eq!(scaled_timer(3600, 70), 3600);
    assert_eq!(scaled_timer(0, 60), 0);
    assert_eq!(scaled_timer(1, 1), 1, "never below one");
    let s = sim();
    assert_eq!((s.wonder_timer(), s.popwin_timer()), (3857, 3086));
}

/// **§10.2 step 1**: the captor stamp runs ahead of the defeated guard. A
/// resign stamps the frame and type 6 with no captor; a later conquest
/// re-stamps and records the captor while `defeated_by` is −1, but the
/// type stays write-once; once a captor is recorded nothing re-stamps.
#[test]
fn the_captor_stamp_runs_before_the_guard_and_the_type_is_write_once() {
    let mut s = sim();
    s.frame = 5000;
    s.resign(0);
    let e = s.leader_endgame(0);
    assert_eq!(
        (e.defeated_by, e.defeat_stamp, e.defeat_type),
        (-1, 5000, DEFEAT_RESIGN)
    );
    s.frame = 5638;
    s.defeat(0, DEFEAT_CONQUEST, Some(1), false);
    let e = s.leader_endgame(0);
    assert_eq!(
        (e.defeated_by, e.defeat_stamp, e.defeat_type),
        (1, 5638, DEFEAT_RESIGN),
        "run609's closing record: type 6, stamp and captor of the later call"
    );
    s.frame = 6000;
    s.defeat(0, DEFEAT_CASCADE, None, false);
    assert_eq!(s.leader_endgame(0).defeat_stamp, 5638, "a captor stops it");
}

/// **The conquest's stamp**: a leader defeated by its captor on the
/// frame its last city falls (run1200: `defeated_by 1`, `defeat_stamp
/// 5639`, `defeat_type 0`).
#[test]
fn a_conquest_records_the_captor_and_the_frame() {
    let mut s = sim();
    s.frame = 5639;
    s.defeat(0, DEFEAT_CONQUEST, Some(1), false);
    let e = s.leader_endgame(0);
    assert_eq!((e.defeated_by, e.defeat_stamp, e.defeat_type), (1, 5639, 0));
    assert!(s.leaders.defeated[0]);
}

/// **The cascade**: a winner's unallied rival is defeated, type 5, with
/// no captor, on the winner's frame (run600's 17380: slot 1
/// `victory_type` 2, slot 0 `defeat_type` 5, `defeat_stamp` 17380,
/// `defeated_by` −1). A second victory changes nothing.
#[test]
fn a_territory_victory_defeats_the_unallied_rival_by_the_cascade() {
    let mut s = sim();
    s.frame = 17_380;
    s.victory(1, VICTORY_TERRITORY, false);
    let (w, l) = (s.leader_endgame(1), s.leader_endgame(0));
    assert_eq!((w.won, w.victory_type), (true, 2));
    assert_eq!(
        (l.defeated_by, l.defeat_stamp, l.defeat_type, l.victory_type),
        (-1, 17_380, DEFEAT_CASCADE, 0)
    );
    s.victory(1, VICTORY_WONDER, false);
    assert_eq!(s.leader_endgame(1).victory_type, 2);
}

/// **An ally wins with the winner**, and is not defeated.
#[test]
fn an_ally_wins_beside_the_winner() {
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
    s.leaders.allied[1][2] = true;
    s.leaders.allied[2][1] = true;
    s.frame = 900;
    s.victory(1, VICTORY_TERRITORY, false);
    assert_eq!(s.leader_endgame(2).victory_type, 2);
    assert!(s.leader_endgame(2).won);
    assert!(!s.leaders.defeated[2]);
    assert_eq!(s.leader_endgame(0).defeat_type, DEFEAT_CASCADE);
}

/// **The territory expiry**: a running clock wins once
/// `popwin_timer() − (frame − stamp)` is below one, not before.
#[test]
fn the_territory_clock_wins_when_it_runs_out() {
    let mut s = sim();
    let land = s.land_size();
    s.economy.holdings[1].territory = land * 70 / 100 + 1;
    s.frame = 1000;
    s.process_victory_territory();
    assert_eq!(s.ai.ai[1].popwin_stamp, 1000);
    s.frame = 1000 + 3085;
    s.process_victory_territory();
    assert!(!s.leader_endgame(1).won, "one frame left");
    s.frame = 1000 + 3086;
    s.process_victory_territory();
    assert_eq!(s.leader_endgame(1).victory_type, VICTORY_TERRITORY);
    assert_eq!(s.leader_endgame(0).defeat_stamp, 4086);
}

/// **The wonder arm's clock**: with no wonder leader every clock is off;
/// a stop banks the run as a debt, which the pay-back returns one frame in
/// five while stopped.
#[test]
fn the_wonder_clock_banks_a_stop_and_pays_it_back() {
    let mut s = sim();
    s.leaders.endgame[1].wonderwin_timer = 1;
    s.leaders.endgame[1].wonderwin_stamp = 5037;
    s.frame = 5100;
    s.process_victory_wonder();
    let e = s.leader_endgame(1);
    assert_eq!(
        (e.wonderwin_timer, e.wonderwin_stamp),
        (0, -63),
        "no wonder leader"
    );
    s.frame = 5105;
    s.refresh_wonder_timer(1);
    assert_eq!(s.leader_endgame(1).wonderwin_stamp, -62);
    s.frame = 5106;
    s.refresh_wonder_timer(1);
    assert_eq!(s.leader_endgame(1).wonderwin_stamp, -62);
}

/// Slot 0 the one human, the rest computers (`Nation::default` seats a
/// human in every slot).
fn one_human(s: &mut Sim) {
    for (j, n) in s.cities.nation.iter_mut().enumerate() {
        n.human = j == 0;
    }
}

/// **The quit decides the game** (item 4189, run667's 17379): the human's
/// resign reaches `Game::check_victory`, which with no human alive gives the
/// last computer `victory(0)` and ends the game; the territory clock that
/// runs out on the same frame then finds the winner already won.
#[test]
fn a_quit_gives_the_last_computer_the_conquest_and_bars_the_territory() {
    let mut s = sim();
    one_human(&mut s);
    let land = s.land_size();
    s.economy.holdings[1].territory = land * 70 / 100 + 1;
    s.frame = 14_293;
    s.process_victory_territory();
    s.frame = 14_293 + 3086;
    s.resign(0);
    let (w, l) = (s.leader_endgame(1), s.leader_endgame(0));
    assert_eq!((w.won, w.victory_type), (true, VICTORY_CONQUEST));
    assert_eq!((l.defeat_type, l.defeat_stamp), (DEFEAT_RESIGN, 17_379));
    assert!(s.game_over() && s.leaders.victory_checked);
    s.process_victory_territory();
    assert_eq!(
        s.leader_endgame(1).victory_type,
        VICTORY_CONQUEST,
        "the territory arm's victory(2) meets the won flag"
    );
    assert_eq!(s.leader_endgame(0).defeat_type, DEFEAT_RESIGN, "no cascade");
}

/// **No winner, and no answer while a human lives**: a computer's defeat
/// beside a live human asks `check_victory`, which declines (the human is
/// not allied with the rest); once the human is gone, two unallied
/// computers end the game with no winner.
#[test]
fn a_live_human_defers_the_check_and_unallied_survivors_end_it_unwon() {
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
    one_human(&mut s);
    s.frame = 100;
    s.defeat(2, DEFEAT_CONQUEST, Some(1), false);
    assert!(!s.leaders.victory_checked && !s.game_over());
    assert!(!s.leader_endgame(1).won);
    let mut t = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
    one_human(&mut t);
    t.frame = 200;
    t.resign(0);
    assert!(t.leaders.victory_checked && t.game_over());
    assert!(!t.leader_endgame(1).won && !t.leader_endgame(2).won);
}

/// **The world's end** (item 5249, `docs/RECGAME.md` §128; run2428's 7474,
/// row 93): once `Nukes::armageddon` reaches `get_armageddon()`,
/// `GameDaemon::process_victory`'s head runs `Game::defeat_all`. Every seat
/// is defeated by type 8, and the first defeat's `check_victory`, past its
/// latch, declares no winner: with the human gone first, the last computer
/// would otherwise take the conquest. Every seat's score is zeroed but
/// `score_units_2`. One short of the count, nothing happens.
#[test]
fn armageddon_defeats_every_seat_by_type_eight_and_nobody_wins() {
    let mut s = sim();
    one_human(&mut s);
    let a = s.get_armageddon();
    s.combat.nukes.armageddon = a - 1;
    s.frame = 7473;
    s.process_victory_armageddon();
    assert!(!s.game_over() && !s.leaders.defeated[0] && !s.leaders.defeated[1]);
    s.combat.nukes.armageddon = a;
    s.leaders.score[1].score = 900;
    s.leaders.score[1].combat = 40;
    s.leaders.score[1].units_2 = 77;
    s.frame = 7474;
    s.process_victory_armageddon();
    assert!(s.game_over() && s.leaders.victory_checked);
    for j in 0..2u8 {
        let e = s.leader_endgame(j);
        assert!(s.leaders.defeated[usize::from(j)], "seat {j} defeated");
        assert_eq!(
            (e.won, e.defeat_type, e.defeat_stamp, e.defeated_by),
            (false, DEFEAT_ARMAGEDDON, 7474, -1),
            "seat {j}"
        );
    }
    let sc = s.leader_score(1);
    assert_eq!((sc.score, sc.combat, sc.units_2), (0, 0, 77));
}

/// Four seats, scored `[700, 999, 300, 500]`, under `VICTORY` 3 to 1000.
fn four_scored() -> Sim {
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 4);
    s.frame = 5316;
    s.ai.lobby.victory = 3;
    s.ai.lobby.score_goal = Some(1000);
    for (i, v) in [700, 999, 300, 500].into_iter().enumerate() {
        s.leaders.score[i].score = v;
    }
    s
}

fn ally(s: &mut Sim, a: usize, b: usize) {
    s.leaders.allied[a][b] = true;
    s.leaders.allied[b][a] = true;
}

/// **The score goal's arm** (item 5484, `docs/RECGAME.md` §209;
/// `0x73199e` is `cmp best, goal; jl`): nothing one short of the goal, the
/// win on the goal itself, type 4, and the rest defeated by the cascade.
#[test]
fn the_score_goal_is_won_on_the_goal_and_not_one_short() {
    let mut s = four_scored();
    s.process_victory_score();
    assert!(!s.leader_endgame(1).won, "999 of 1000");
    s.leaders.score[1].score = 1000;
    s.process_victory_score();
    let e = s.leader_endgame(1);
    assert_eq!((e.won, e.victory_type), (true, VICTORY_SCORE));
    assert_eq!(s.leader_endgame(0).defeat_type, DEFEAT_CASCADE);
    assert!(s.game_over());
}

/// The arm is `VICTORY` 3's alone, reads a goal a lobby gave it, keeps the
/// lowest slot on a tie (`0x731979`'s `jle`) and passes over a defeated
/// leader (`& 3 == 3`), whatever its score.
#[test]
fn the_score_goal_s_gate_its_tie_and_its_live_slots() {
    let mut s = four_scored();
    s.leaders.score[1].score = 2000;
    s.ai.lobby.victory = 0;
    s.process_victory_score();
    s.ai.lobby.victory = 3;
    s.ai.lobby.score_goal = None;
    s.process_victory_score();
    assert!(!s.game_over(), "another VICTORY, then no goal");
    s.ai.lobby.score_goal = Some(1000);
    s.leaders.defeated[1] = true;
    s.process_victory_score();
    assert!(!s.game_over(), "a defeated leader's 2000");
    s.leaders.score[2].score = 1500;
    s.leaders.score[3].score = 1500;
    s.process_victory_score();
    assert!(s.leader_endgame(2).won && !s.leader_endgame(3).won);
}

/// **`get_team_score`**: a leader's own score while no two seats share a
/// lobby team 0 to 3, allies or not; once two do, the mean over its allies
/// in play, truncated, a defeated one counted.
#[test]
fn a_team_s_score_is_its_mean_only_in_a_team_game() {
    let mut s = four_scored();
    ally(&mut s, 0, 1);
    s.leaders.team = vec![8, 8, 8, 8];
    assert!(!s.is_team_game(), "two seats on no team");
    assert_eq!(s.team_score(0), 700, "an ally in a game without teams");
    s.leaders.team = vec![0, 0, 1, 2];
    assert!(s.is_team_game());
    assert_eq!((s.team_score(0), s.team_score(1)), (849, 849));
    assert_eq!(s.team_score(2), 300);
    // Team style 7: a seat on team 8 is nobody's teammate, allied or not.
    ally(&mut s, 2, 3);
    assert_eq!(s.team_score(2), 400);
    s.leaders.team[3] = 8;
    s.ai.lobby.team_style = 7;
    assert_eq!((s.team_score(2), s.team_score(0)), (300, 849));
    s.leaders.defeated[1] = true;
    assert_eq!(s.team_score(0), 849, "a defeated teammate counts");
    s.leaders.allied[1][0] = false;
    assert_eq!(s.team_score(0), 700, "in play a team is its alliance");
}

/// **`get_economic`**: whole goods, each `/ 16`, over five — Knowledge
/// passed over, an unavailable good a zero that still counts — rounded up.
#[test]
fn a_leader_s_income_is_five_goods_mean_rounded_up() {
    let mut s = four_scored();
    // Food, Timber, Wealth, Knowledge, Metal, Oil, in sixteenths.
    s.economy.ledgers[0].income = [1615, 1600, 1600, 99_999, 1600, 16];
    s.economy.holdings[0].available = [true; 6];
    // 100 + 100 + 100 + 100 + 1 = 401, over 5, up.
    assert_eq!(s.team_income(0), 81);
    s.economy.holdings[0].available[5] = false;
    assert_eq!(s.team_income(0), 80, "no Oil: 400 over 5 still");
}

/// **The income goal's arm** (`0x731f61`): under `VICTORY` 8 alone, on the
/// goal and not one short, type 5. `get_team_economic` asks no team bit, so
/// an ally counts in a game without teams, and the pair wins together.
#[test]
fn the_income_goal_is_won_on_the_goal_and_an_ally_s_income_counts() {
    let mut s = four_scored();
    s.ai.lobby.victory = 8;
    s.ai.lobby.score_goal = None;
    s.ai.lobby.income_goal = Some(100);
    let flat = |s: &mut Sim, i: usize, goods: i32| {
        s.economy.holdings[i].available = [true; 6];
        s.economy.ledgers[i].income = [goods * 16; 6];
    };
    for i in 0..4 {
        flat(&mut s, i, 10);
    }
    flat(&mut s, 2, 99);
    s.process_victory_income();
    assert!(!s.game_over(), "99 of 100");
    flat(&mut s, 2, 100);
    s.ai.lobby.victory = 3;
    s.process_victory_income();
    assert!(!s.game_over(), "another VICTORY");
    s.ai.lobby.victory = 8;
    ally(&mut s, 1, 2);
    s.leaders.team = vec![8, 8, 8, 8];
    assert_eq!(s.team_income(2), 55);
    s.process_victory_income();
    assert!(!s.game_over(), "the ally's 10 brings the mean to 55");
    flat(&mut s, 1, 100);
    s.process_victory_income();
    let e = s.leader_endgame(1);
    assert_eq!((e.won, e.victory_type), (true, VICTORY_INCOME));
    assert!(s.leader_endgame(2).won, "the ally wins with it");
    assert!(s.leaders.defeated[0] && s.leaders.defeated[3]);
}

/// Three seats under `VICTORY` 4 and a 15-minute limit, each on its own
/// `teams` entry, scored `scores`; teammates (0 to 3) are allied both ways.
fn limited(teams: [i32; 3], scores: [i32; 3]) -> Sim {
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
    s.ai.lobby.victory = 4;
    s.ai.lobby.time_limit = Some(15);
    s.leaders.team = teams.to_vec();
    for a in 0..3 {
        s.leaders.score[a].score = scores[a];
        for b in 0..3 {
            s.leaders.allied[a][b] = a != b && teams[a] < 4 && teams[a] == teams[b];
        }
    }
    s
}

/// The winners after one ask of the time arm on `frame`.
fn winners(s: &mut Sim, frame: i64) -> Vec<usize> {
    s.frame = frame;
    s.process_victory_time();
    (0..3).filter(|&j| s.leaders.endgame[j].won).collect()
}

/// **The limit falls on the frame `tick` reaches it** (item 5485,
/// `docs/RECGAME.md` §210; run2842 and run2843 close on 13,500): 15 minutes
/// are 900 ticks of 15 frames. The best score wins with no threshold, by
/// `victory_type` 6, and the rest fall to the cascade. No other `VICTORY`
/// reads the clock.
#[test]
fn the_time_limit_gives_the_best_score_the_game_on_its_frame() {
    let mut s = limited([8, 8, 8], [40, 90, 70]);
    assert!(winners(&mut s, 13_499).is_empty(), "tick 899");
    assert_eq!(winners(&mut s, 13_500), [1]);
    assert_eq!(s.leader_endgame(1).victory_type, VICTORY_TIME);
    assert_eq!(s.leader_endgame(0).defeat_type, DEFEAT_CASCADE);
    assert_eq!(s.leader_endgame(2).defeat_stamp, 13_500);
    let mut s = limited([8, 8, 8], [40, 90, 70]);
    s.ai.lobby.victory = 0;
    assert!(winners(&mut s, 20_000).is_empty());
}

/// **The first of a tie, slot 0 when nobody scored, and never a defeated
/// seat** (`:549`–`:566`: `best < score` from 0, over `flags & 3 == 3`).
#[test]
fn the_time_limit_keeps_the_first_of_a_tie_and_skips_the_defeated() {
    assert_eq!(winners(&mut limited([8; 3], [40, 90, 90]), 13_500), [1]);
    assert_eq!(winners(&mut limited([8; 3], [0, 0, -5]), 13_500), [0]);
    let mut s = limited([8; 3], [40, 90, 70]);
    s.leaders.defeated[1] = true;
    assert_eq!(winners(&mut s, 13_500), [2]);
}

/// **A team's score is its mean, a defeated member in it** (`006d6520`):
/// the pair of 90 and 10 reads 50 and loses to the lone 60, which its best
/// member beats; with no pair on a team the scores stand alone. The
/// winner's team wins with it.
#[test]
fn the_time_limit_compares_the_teams_means() {
    let mut s = limited([0, 1, 0], [90, 60, 10]);
    assert!(s.is_team_game());
    let of = |s: &Sim| (0..3).map(|j| s.team_score(j)).collect::<Vec<_>>();
    assert_eq!(of(&s), [50, 60, 50]);
    s.leaders.defeated[2] = true;
    assert_eq!(of(&s), [50, 60, 50], "the defeated member still counts");
    assert_eq!(winners(&mut s, 13_500), [1]);
    let alone = limited([0, 1, 2], [90, 60, 10]);
    assert!(!alone.is_team_game());
    assert_eq!(of(&alone), [90, 60, 10]);
    let mut pair = limited([1, 1, 0], [90, 60, 10]);
    assert_eq!(winners(&mut pair, 13_500), [0, 1], "an ally wins beside it");
}

/// **Under `GAME_RULES` 8 the defenders win at the limit, whatever the
/// scores** (`:536`–`:547`; run2843): the first live seat whose `get_team`
/// is 0. With no defender living nobody wins and the game plays on.
#[test]
fn the_barbarians_time_limit_gives_team_zero_the_game() {
    let mut s = limited([1, 0, 1], [90, 1, 90]);
    s.ai.lobby.game_rules = 8;
    assert!(winners(&mut s, 13_499).is_empty());
    assert_eq!(winners(&mut s, 13_500), [1]);
    assert_eq!(s.leader_endgame(1).victory_type, VICTORY_TIME);
    let mut s = limited([1, 0, 1], [90, 1, 90]);
    s.ai.lobby.game_rules = 8;
    s.leaders.defeated[1] = true;
    assert!(winners(&mut s, 13_500).is_empty());
    assert!(!s.leaders.defeated[0]);
    // The first defender alone, where the two are no longer allied.
    let mut s = limited([0, 1, 0], [1, 90, 90]);
    s.ai.lobby.game_rules = 8;
    s.leaders.allied[0][2] = false;
    assert_eq!(winners(&mut s, 13_500), [0]);
    // A fallen defender is passed over for the one still standing.
    let mut s = limited([0, 1, 0], [90, 90, 1]);
    s.ai.lobby.game_rules = 8;
    s.leaders.defeated[0] = true;
    assert_eq!(winners(&mut s, 13_500), [2]);
}

/// **`get_team` of a seat on no team** (`006ec040`): 8 in a game with
/// teams, so it is no defender though it is slot 0; in a game with none,
/// the lowest leader it is allied with, itself among them.
#[test]
fn a_seat_on_no_team_reads_its_own_slot_only_where_nobody_has_one() {
    let of = |s: &Sim| (0..3).map(|j| s.get_team(j)).collect::<Vec<_>>();
    assert_eq!(of(&limited([8, 1, 1], [0; 3])), [8, 1, 1]);
    let mut s = limited([8, 8, 8], [0; 3]);
    assert_eq!(of(&s), [0, 1, 2]);
    s.leaders.allied[1][2] = true;
    s.leaders.allied[2][1] = true;
    assert_eq!(of(&s), [0, 1, 2], "frame 0 asks the lobby's teams");
    s.frame = 1;
    assert_eq!(of(&s), [0, 1, 1]);
}

/// **The custom scenario's limit is refused** (item 5487): a setting that
/// names no row ends nothing, however late.
#[test]
fn a_custom_time_limit_ends_nothing_here() {
    let mut s = limited([8; 3], [40, 90, 70]);
    s.ai.lobby.time_limit = None;
    assert!(winners(&mut s, 1_000_000).is_empty());
}

/// Seats under `VICTORY` 5 and 2-minute rounds, each on its `teams` entry,
/// scored `scores`; teammates (0 to 3) are allied. No human is seated.
fn seated(teams: &[i32], scores: &[i32]) -> Sim {
    let n = teams.len();
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), n);
    s.ai.lobby.victory = 5;
    s.ai.lobby.chairs = Some(2);
    s.leaders.team = teams.to_vec();
    for a in 0..n {
        s.cities.nation[a].human = false;
        s.leaders.score[a].score = scores[a];
        for b in 0..n {
            s.leaders.allied[a][b] = a != b && teams[a] < 4 && teams[a] == teams[b];
        }
    }
    s
}

/// Who a chairs' round defeats by its own type on `frame`.
fn stood(s: &mut Sim, frame: i64) -> Vec<usize> {
    s.frame = frame;
    s.process_victory_chairs();
    (0..s.leaders.endgame.len())
        .filter(|&j| {
            let e = &s.leaders.endgame[j];
            s.leaders.defeated[j]
                && (e.defeat_type, e.defeat_stamp, e.defeated_by) == (DEFEAT_CHAIRS, frame, -1)
        })
        .collect()
}

/// **A round falls on `minutes × 900` frames** (item 5486,
/// `docs/RECGAME.md` §211; run2844 and run2845 close on 1,800), under
/// `VICTORY` 5 alone and never on frame 0, and the next one as long after.
#[test]
fn a_chairs_round_defeats_the_lowest_score_on_its_frame() {
    let mut s = seated(&[8; 4], &[40, 10, 70, 20]);
    assert!(stood(&mut s, 1799).is_empty());
    assert_eq!(stood(&mut s, 1800), [1]);
    assert!(stood(&mut s, 3599).is_empty());
    assert_eq!(stood(&mut s, 3600), [3]);
    let mut s = seated(&[8; 4], &[40, 10, 70, 20]);
    s.ai.lobby.chairs = Some(0);
    assert!(stood(&mut s, 0).is_empty(), "frame 0");
    assert_eq!(stood(&mut s, 1), [1]);
    let mut s = seated(&[8; 4], &[40, 10, 70, 20]);
    s.ai.lobby.victory = 0;
    assert!(stood(&mut s, 1800).is_empty(), "another VICTORY");
}

/// **Every defeat restarts the round** (`Leader::defeat@006ecb00:68`),
/// whatever its type; a call on a leader already defeated does not.
#[test]
fn a_defeat_restarts_the_chairs_round() {
    let mut s = seated(&[8; 4], &[40, 10, 70, 20]);
    s.frame = 1000;
    s.defeat(0, DEFEAT_CONQUEST, None, false);
    s.frame = 1500;
    s.defeat(0, DEFEAT_CONQUEST, None, false);
    assert!(stood(&mut s, 1800).is_empty());
    assert!(stood(&mut s, 2799).is_empty());
    assert_eq!(stood(&mut s, 2800), [1]);
}

/// **A tie at the bottom spares both**, and the round is spent all the
/// same (`0x731ec0`–`0x731ecf`).
#[test]
fn a_tie_at_the_bottom_spares_the_round() {
    let mut s = seated(&[8; 4], &[40, 10, 70, 10]);
    assert!(stood(&mut s, 1800).is_empty());
    s.leaders.score[3].score = 11;
    assert!(stood(&mut s, 1801).is_empty(), "the round is spent");
    assert_eq!(stood(&mut s, 3600), [1]);
    // A tie over a lower score already met is no tie.
    assert_eq!(stood(&mut seated(&[8; 4], &[5, 10, 70, 10]), 1800), [0]);
}

/// **A tie broken by a later, lower score defeats the later one.**
#[test]
fn a_tie_broken_by_a_later_lower_score_defeats_it() {
    let mut s = seated(&[8; 4], &[10, 10, 70, 9]);
    assert_eq!(stood(&mut s, 1800), [3]);
}

/// **A lone live seat is the lowest**, and a defeated one's score is not
/// read.
#[test]
fn a_lone_seat_is_the_last_chair() {
    let mut s = seated(&[8; 3], &[40, 10, 10]);
    s.leaders.defeated = vec![false, true, true];
    assert_eq!(stood(&mut s, 1800), [0]);
}

/// **One seat a team while every team keeps two** (`:631`, `:664`–`:702`;
/// run2844), the lowest of each by its own score, a team tied at its bottom
/// spared. The first round leaves teams of one, so the second takes one
/// seat of all. `team_style` 0, 8 and 11 takes the seat way from the first.
#[test]
fn a_chairs_round_takes_one_of_each_team_of_two() {
    let teams = [0, 1, 0, 1, 2, 2];
    let scores = [50, 60, 40, 10, 30, 30];
    let mut s = seated(&teams, &scores);
    s.ai.lobby.team_style = 1;
    assert_eq!(stood(&mut s, 1800), [2, 3]);
    assert_eq!(
        stood(&mut s, 3600),
        Vec::<usize>::new(),
        "4 and 5 tie at 30"
    );
    s.leaders.score[5].score = 31;
    assert_eq!(stood(&mut s, 5400), [4]);
    for style in [0, 8, 11] {
        let mut s = seated(&teams, &scores);
        s.ai.lobby.team_style = style;
        assert_eq!(stood(&mut s, 1800), [3], "team_style {style}");
    }
}

/// **One team of a single seat sends the round the seat way** (run2845: a
/// dealt pair beside three singles), and so does a lobby with no seat on a
/// team; a team nobody was seated on is not counted.
#[test]
fn a_team_of_one_sends_the_round_the_seat_way() {
    let mut s = seated(&[0, 0, 1, 8], &[50, 40, 60, 10]);
    s.ai.lobby.team_style = 1;
    assert_eq!(stood(&mut s, 1800), [3]);
    // No two on a team: slot 0 on none reads team 0 beside slot 1, and the
    // round is the seat way all the same.
    let mut s = seated(&[8, 0, 8], &[20, 30, 10]);
    s.ai.lobby.team_style = 1;
    assert_eq!((s.get_team(0), s.get_team(1)), (0, 0));
    assert_eq!(stood(&mut s, 1800), [2]);
    // Team 3's pair alone, beside a seat on none, which is on no team's
    // walk.
    let mut s = seated(&[3, 8, 3], &[50, 10, 40]);
    s.ai.lobby.team_style = 1;
    assert_eq!(stood(&mut s, 1800), [2]);
}

/// **The defeat that decides the game does not stop the teams after it**
/// (run2844): the one human falls first, `Game::check_victory` ends the
/// game with no winner, and teams 1 and 2 still lose their lowest.
#[test]
fn the_teams_after_the_deciding_defeat_still_lose_a_seat() {
    let mut s = seated(&[0, 1, 0, 1, 2, 2], &[10, 60, 40, 20, 30, 35]);
    s.ai.lobby.team_style = 1;
    s.cities.nation[0].human = true;
    assert_eq!(stood(&mut s, 1800), [0, 3, 4]);
    assert!(s.game_over());
    assert!((0..6).all(|j| !s.leaders.endgame[j].won));
}

/// **`LeaderData::get_team@006ec040` from frame 0, off one field** (item
/// 5510, 5485a and 5489a): beside two teamed seats a seat on none reads 8, not
/// its slot, so slot 0 is no defender; in a game with no teams it reads its
/// slot. [`Sim::set_team`] writes the field every reader asks.
#[test]
fn a_seat_on_no_team_beside_a_team_is_no_defender() {
    let open = |teams: [i32; 3]| {
        let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
        s.ai.lobby.game_rules = 8;
        s.ai.lobby.starting_technology2 = 1;
        s.sync_setup_from_lobby();
        for (w, &t) in teams.iter().enumerate() {
            s.set_team(w as Player, 1, t);
        }
        let ages: Vec<i32> = s
            .tech
            .iter()
            .map(|p| s.tables.tech_tree.starting_age(&s.tables.setup, p))
            .collect();
        ((0..3).map(|w| s.get_team(w)).collect::<Vec<_>>(), ages)
    };
    assert_eq!(open([8, 1, 1]), (vec![8, 1, 1], vec![0, 0, 0]));
    assert_eq!(open([8, 8, 8]), (vec![0, 1, 2], vec![1, 0, 0]));
    assert_eq!(open([0, 0, 1]), (vec![0, 0, 1], vec![1, 1, 0]));
    assert_eq!(open([1, 8, 0]), (vec![1, 1, 0], vec![0, 0, 1]));
}

/// The lobby's `VICTORY` 9 is what arms the Tech Race, outside Conquer the
/// World (`Leader::gain_tech@006dcb60:1242`).
#[test]
fn the_lobby_s_victory_nine_arms_the_tech_race() {
    let armed = |victory: i32, conquest: bool| {
        let mut s = sim();
        s.ai.lobby.victory = victory;
        s.ai.lobby.conquest = conquest;
        s.sync_setup_from_lobby();
        s.tables.setup.tech_race
    };
    assert_eq!(
        [armed(9, false), armed(9, true), armed(0, false)],
        [true, false, false]
    );
}

impl Sim {
    /// The final World Government on its role, held by nobody (item 5600).
    pub(crate) fn lay_world_government(&mut self) -> crate::tech::TypeId {
        let mut tree = self.tables.tech_tree.clone();
        let gg = tree.types.len();
        tree.types.push(crate::tech::TypeDef::new(
            "World Government",
            crate::tech::Kind::Final,
        ));
        tree.roles.global_government_preq = Some(gg);
        self.set_tech_tree(tree);
        for p in &mut self.tech {
            p.tech.resize(gg + 1, false);
        }
        gg
    }
}

/// **World Government wins a clock's victory at once** (item 5600): under
/// `VICTORY` 0 the territory's holder starts a clock, and with the bonus held
/// by it or a mutual ally it wins on the frame it holds the land.
///
/// Each winner is marked `leader_flags2 & 0x100` where the side holds the
/// bonus, whatever `VICTORY` is, and a loser only 2 (item 5615; the original
/// run on run2906, `VICTORY` 0 and 7).
#[test]
fn world_government_ends_the_territory_race_at_once() {
    let ends = |victory: i32, holder: Option<usize>, allied: bool| {
        let mut s = sim();
        let gg = s.lay_world_government();
        let land = s.land_size();
        s.economy.holdings[1].territory = land * 70 / 100 + 1;
        s.leaders.allied[0][1] = allied;
        s.leaders.allied[1][0] = allied;
        if let Some(h) = holder {
            s.tech[h].tech[gg] = true;
        }
        s.frame = 1000;
        s.ai.lobby.victory = victory;
        s.process_victory_territory();
        let f2 = |who| s.leader_flag_words(who).1.unwrap();
        (s.leader_endgame(1).won, f2(1), f2(0))
    };
    assert_eq!(ends(0, None, false), (false, 0, 0), "a clock");
    assert_eq!(ends(0, Some(1), false), (true, 0x100, 2), "its own");
    assert_eq!(ends(0, Some(0), false), (false, 0, 0), "a stranger's");
    assert_eq!(ends(0, Some(0), true), (true, 0x100, 0x100), "an ally's");
    assert_eq!(ends(7, None, false), (true, 0, 2), "7, nobody's");
    assert_eq!(ends(7, Some(0), false), (true, 0, 2), "7, a stranger's");
    assert_eq!(ends(7, Some(0), true), (true, 0x100, 0x100), "7, an ally's");
}
