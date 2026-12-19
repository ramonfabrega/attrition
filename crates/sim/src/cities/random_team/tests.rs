use super::*;

fn seats(teams: &[i32]) -> Vec<Option<(usize, i32)>> {
    teams
        .iter()
        .enumerate()
        .map(|(w, &t)| Some((w, t)))
        .collect()
}

/// **The survey's free-for-alls of six seats** (teams 0 to 5, seed 12345):
/// four teams of one are seated and two are wanted, so seat 5's team is one
/// draw, `7235 & 3 = 3` — the seat is seat 3's ally, and the take's cities
/// are dealt as a team game deals them (s019).
#[test]
fn a_sixth_seat_on_team_five_joins_one_of_the_four() {
    let mut rng = Rng::new(12345);
    let d = deal(&mut rng, &seats(&[0, 1, 2, 3, 4, 5]), 1);
    assert_eq!(d.draws, 1);
    assert_eq!(
        d.teams,
        [0, 1, 2, 3, 4, 3].map(Some).to_vec(),
        "team 4 is no team and stays"
    );
    assert_eq!(rng.roll(), 31442, "the tribes' roll is next");
    // Seats 6 and 7 hold no team either; the deal is the same.
    let d = deal(&mut Rng::new(12345), &seats(&[0, 1, 2, 3, 4, 5, 6, 7]), 1);
    assert_eq!((d.draws, d.teams[5]), (1, Some(3)));
}

/// No seat on team 5: nothing is drawn and nothing moves.
#[test]
fn a_lobby_with_no_dealt_seat_spends_nothing() {
    for teams in [&[0, 1, 2, 3, 4][..], &[0, 1, 0, 1], &[8, 8], &[4, 6, 7]] {
        let mut rng = Rng::new(12345);
        let d = deal(&mut rng, &seats(teams), 1);
        assert_eq!(d.draws, 0);
        assert_eq!(d.teams, teams.iter().map(|&t| Some(t)).collect::<Vec<_>>());
        assert_eq!(rng, Rng::new(12345));
    }
}

/// With fewer teams seated than wanted the candidate is `r % wanted`, and
/// a full team or a largest one is refused: four dealt seats and nobody
/// seated make two teams of two.
#[test]
fn four_dealt_seats_make_two_teams_of_two() {
    for seed in 0u32..2000 {
        let d = deal(&mut Rng::new(seed), &seats(&[5, 5, 5, 5]), 1);
        let mut n = [0; 4];
        for t in d.teams.iter().flatten() {
            n[*t as usize] += 1;
        }
        assert_eq!(n, [2, 2, 0, 0], "seed {seed}");
    }
}

/// One nation alone wants one team: team 0, with no draw.
#[test]
fn a_lone_dealt_seat_takes_team_zero_undrawn() {
    let mut rng = Rng::new(7);
    let d = deal(&mut rng, &seats(&[5]), 1);
    assert_eq!((d.draws, d.teams[0]), (0, Some(0)));
    assert_eq!(rng, Rng::new(7));
}

/// An inactive slot is skipped, and two rows of one leader take one deal.
#[test]
fn slots_are_rows_and_leaders_are_counted_once() {
    let slots = vec![Some((0, 0)), None, Some((1, 1)), Some((2, 5)), Some((2, 5))];
    let d = deal(&mut Rng::new(12345), &slots, 1);
    assert_eq!(d.teams[1], None);
    assert_eq!(d.teams[3], d.teams[4]);
    assert!(matches!(d.teams[3], Some(0 | 1)));
}
