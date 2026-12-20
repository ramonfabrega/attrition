use super::*;

/// An active row with no flag the count reads.
fn row(who: usize, team: i32) -> Option<Row> {
    Some(Row {
        who,
        team,
        flags: 1,
    })
}

fn seats(teams: &[i32]) -> Vec<Option<Row>> {
    teams.iter().enumerate().map(|(w, &t)| row(w, t)).collect()
}

/// The deal as the lobbies on disk run it: one row a leader, the human in
/// slot 0, `PLAYERS + 1` the leaders named.
fn deal(rng: &mut Rng, slots: &[Option<Row>], team_style: i32) -> Dealt {
    let mut whos: Vec<usize> = slots.iter().flatten().map(|r| r.who).collect();
    whos.dedup();
    let lobby = Lobby {
        team_style,
        nations: whos.len() as i32,
        console: 0,
    };
    init_teams(rng, slots, lobby)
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
    let slots = vec![row(0, 0), None, row(1, 1), row(2, 5), row(2, 5)];
    let d = deal(&mut Rng::new(12345), &slots, 1);
    assert_eq!(d.teams[1], None);
    assert_eq!(d.teams[3], d.teams[4]);
    assert!(matches!(d.teams[3], Some(0 | 1)));
}

/// **The row the count reads** (`init_teams@0058ae70` :123-:129): for each
/// leader, the first active slot naming it whose `flags & 0x50` is clear,
/// else the last slot naming it. Leader 2's first row is flagged and asks
/// to be dealt; its second, unflagged, sits on team 2, so nothing is dealt.
/// With both flagged the last row counts, and it asks.
#[test]
fn the_count_reads_a_leaders_first_unflagged_row() {
    let flagged = |team, flags| {
        Some(Row {
            who: 2,
            team,
            flags,
        })
    };
    let lobby = Lobby {
        team_style: 1,
        nations: 3,
        console: 0,
    };
    let slots = [row(0, 0), row(1, 1), flagged(5, 0x11), flagged(2, 1)];
    let mut rng = Rng::new(12345);
    let d = init_teams(&mut rng, &slots, lobby);
    assert_eq!(d.draws, 0, "the counted row is on team 2: no seat asks");
    assert_eq!(d.teams, [0, 1, 5, 2].map(Some).to_vec());
    assert_eq!(rng, Rng::new(12345));
    let slots = [row(0, 0), row(1, 1), flagged(2, 0x41), flagged(5, 0x11)];
    let d = init_teams(&mut Rng::new(12345), &slots, lobby);
    assert!(
        d.draws > 0,
        "both flagged: the last row counts, and it asks"
    );
    assert_eq!(
        d.teams[2], d.teams[3],
        "the deal writes every row of the leader"
    );
    assert_ne!(d.teams[3], Some(DEALT));
}

/// **The count of nations is `info.players + 1`**, not the rows'
/// (`init_rules_and_teams@00589bb0` :172-:174, read by `init_teams`' size
/// and teams wanted). Under team style 4 (a size of 2), two seated teams
/// and one dealt seat want two teams of three nations and three of six:
/// with three wanted the candidate is `r % 3`, `7235 % 3 = 2`, one draw;
/// with two it is `r & 3`, drawn again on the empty teams 3 and 2.
#[test]
fn the_teams_wanted_read_the_lobbys_players_not_its_rows() {
    let slots = seats(&[0, 1, 5]);
    let six = Lobby {
        team_style: 4,
        nations: 6,
        console: 0,
    };
    let d = init_teams(&mut Rng::new(12345), &slots, six);
    assert_eq!((d.draws, d.teams[2]), (1, Some(2)));
    let three = Lobby { nations: 3, ..six };
    let d = init_teams(&mut Rng::new(12345), &slots, three);
    assert!(d.draws > 1);
    assert!(matches!(d.teams[2], Some(0 | 1)));
}

/// **Team style 3** (`init_teams@0058ae70` :130-:135): ahead of the count,
/// each leader's counted row takes `team = slot != console->play`, the
/// human's row 0 and every other 1, whatever the lobby asked; a seat on
/// team 5 is so never dealt.
///
/// The survey's ten style-3 lobbies (item 5414): each draft's `PLAYER`
/// teams as the client wrote them (`~/ron-survey/1223/drafts/<id>.rcx`),
/// and the original's `GAMEINFO` at the start of its take
/// (`takes/<id>/map-*/gamelog_p.txt`), the human in slot 0. Six asked
/// otherwise than the original kept.
#[test]
fn team_style_three_is_the_console_against_the_rest() {
    let lobby = |console| Lobby {
        team_style: 3,
        nations: 8,
        console,
    };
    // Each lobby's asked teams, then the teams its take's `GAMEINFO`
    // printed (item 5432, the pass's F5: the prints as literals, not the
    // rule).
    let survey: [(&str, &[i32], &[i32]); 10] = [
        ("s024", &[0, 1], &[0, 1]),
        ("s037", &[0, 1, 2, 3, 4, 5, 6, 7], &[0, 1, 1, 1, 1, 1, 1, 1]),
        ("s062", &[0, 1, 0], &[0, 1, 1]),
        ("s095", &[0, 1, 0, 1, 2, 3, 2, 3], &[0, 1, 1, 1, 1, 1, 1, 1]),
        ("s157", &[0, 1], &[0, 1]),
        ("s173", &[0, 1], &[0, 1]),
        ("s209", &[0, 1, 0], &[0, 1, 1]),
        ("s243", &[0, 1, 0, 1, 0, 1], &[0, 1, 1, 1, 1, 1]),
        ("s403", &[0, 1, 0, 1, 2, 3, 2], &[0, 1, 1, 1, 1, 1, 1]),
        ("s659", &[0, 1], &[0, 1]),
    ];
    for (id, asked, printed) in survey {
        let printed: Vec<Option<i32>> = printed.iter().copied().map(Some).collect();
        let mut rng = Rng::new(12345);
        let nations = Lobby {
            nations: asked.len() as i32,
            ..lobby(0)
        };
        let d = init_teams(&mut rng, &seats(asked), nations);
        assert_eq!((d.draws, &d.teams), (0, &printed), "{id}");
        assert_eq!(rng, Rng::new(12345), "{id}");
    }
    let d = init_teams(&mut Rng::new(1), &seats(&[0; 8]), lobby(2));
    assert_eq!(d.teams, [1, 1, 0, 1, 1, 1, 1, 1].map(Some).to_vec());
    // Only the counted row is written: leader 1's flagged first row keeps
    // its team.
    let slots = [
        row(0, 2),
        Some(Row {
            who: 1,
            team: 3,
            flags: 0x11,
        }),
        row(1, 2),
    ];
    let d = init_teams(
        &mut Rng::new(1),
        &slots,
        Lobby {
            nations: 2,
            ..lobby(0)
        },
    );
    assert_eq!(d.teams, [0, 3, 1].map(Some).to_vec());
}
