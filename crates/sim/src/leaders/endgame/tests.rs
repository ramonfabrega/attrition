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
    s.defeat(0, DEFEAT_CONQUEST, Some(1));
    let e = s.leader_endgame(0);
    assert_eq!(
        (e.defeated_by, e.defeat_stamp, e.defeat_type),
        (1, 5638, DEFEAT_RESIGN),
        "run609's closing record: type 6, stamp and captor of the later call"
    );
    s.frame = 6000;
    s.defeat(0, DEFEAT_CASCADE, None);
    assert_eq!(s.leader_endgame(0).defeat_stamp, 5638, "a captor stops it");
}

/// **The conquest's stamp**: a leader defeated by its captor on the
/// frame its last city falls (run1200: `defeated_by 1`, `defeat_stamp
/// 5639`, `defeat_type 0`).
#[test]
fn a_conquest_records_the_captor_and_the_frame() {
    let mut s = sim();
    s.frame = 5639;
    s.defeat(0, DEFEAT_CONQUEST, Some(1));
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
    s.victory(1, VICTORY_TERRITORY);
    let (w, l) = (s.leader_endgame(1), s.leader_endgame(0));
    assert_eq!((w.won, w.victory_type), (true, 2));
    assert_eq!(
        (l.defeated_by, l.defeat_stamp, l.defeat_type, l.victory_type),
        (-1, 17_380, DEFEAT_CASCADE, 0)
    );
    s.victory(1, VICTORY_WONDER);
    assert_eq!(s.leader_endgame(1).victory_type, 2);
}

/// **An ally wins with the winner**, and is not defeated.
#[test]
fn an_ally_wins_beside_the_winner() {
    let mut s = Sim::new(crate::Tuning::RON, World::new(60, 60), 3);
    s.leaders.allied[1][2] = true;
    s.leaders.allied[2][1] = true;
    s.frame = 900;
    s.victory(1, VICTORY_TERRITORY);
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
    s.defeat(2, DEFEAT_CONQUEST, Some(1));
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
