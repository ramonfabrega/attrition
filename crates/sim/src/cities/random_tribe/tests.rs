use super::*;

/// ch64's roll: seed 12345, one draw of 7235, `7235 % 24 = 11`, the
/// tribe `GAMEINFO` prints for who 1 (`f-1 14 game seed 00003039 = 7235
/// Game::init_tribes+0x387`).
#[test]
fn ch64_s_seat_rolls_tribe_11() {
    assert_eq!(Rng::new(12345).roll(), 7235);
    let (seats, draws) = roll(12345, &[Some(4), Some(24)], 24).unwrap();
    assert_eq!(draws, 1);
    assert_eq!(
        seats,
        vec![
            Some(Seat {
                tribe: 4,
                random: false
            }),
            Some(Seat {
                tribe: 11,
                random: true
            }),
        ]
    );
}

/// **The re-draw is never reached with eight seats.** A roll reads only
/// the stream's low 16 bits, whose LCG is closed mod 2^16, so the 65,536
/// low words are every stream: on each, eight random seats take eight draws
/// and eight distinct tribes (the low three bits of consecutive words run
/// through all eight residues). A fixed seat's tribe is no bar either way.
#[test]
fn eight_random_seats_never_redraw() {
    let eight = [Some(24); 8];
    for seed in 0u32..0x10000 {
        let (seats, draws) = roll(seed, &eight, 24).unwrap();
        assert_eq!(draws, 8, "seed {seed:#x}");
        let mut t: Vec<i64> = seats.iter().map(|s| s.unwrap().tribe).collect();
        t.sort_unstable();
        t.dedup();
        assert_eq!(t.len(), 8, "seed {seed:#x}");
    }
    let first = i64::from(Rng::new(7).roll() % ROLLED);
    let (seats, draws) = roll(7, &[Some(first), Some(24)], 24).unwrap();
    assert_eq!((seats[1].unwrap().tribe, draws), (first, 1));
}

#[test]
fn a_group_arm_is_refused() {
    assert_eq!(
        roll(1, &[None, Some(26)], 24),
        Err(GroupArm { slot: 1, tribe: 26 })
    );
}
