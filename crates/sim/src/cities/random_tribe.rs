//! `Game::init_tribes@0058a600` — **a random seat's nation, rolled and
//! marked** (item 4894, `docs/CHECKSUM.md` §23.16).
//!
//! `init_rules_and_teams` calls it once, on `game_random` freshly seeded
//! from `info.seed` (ch64's setup trace: `f-1 14 game seed 00003039 = 7235
//! Game::init_tribes+0x387`, the first draw on that stream).
//! `Setup::build_game` re-seeds the stream next, so nothing at frame 0
//! observes the draws; what survives is the rolled tribe, written back to
//! `info.player[].tribe` (`:229`–`:252`, which is why `GAMEINFO` prints it),
//! and `leader_flags & 0x10` (`:44`), the mark `Leader::random_personality`
//! reads (a marked leader is no rival) and the checksum's leaders line folds.
//!
//! The loop (`:39`–`:256`), over the eight leader slots in order:
//!
//! - a slot not active (`leader_flags & 1`) or of tribe `<= 0x17` is left;
//! - otherwise `leader_flags |= 0x10`, then by `tribe - 25`: **the default
//!   arm** (24, or past 28) is `Random::get(0, 0xffff) % 0x18`; arms 0–3
//!   (tribes 25–28) draw from a group table and set one of `0x20000000`,
//!   `0x40000000`, `0x80000000` or `leader_flags2 | 0x400` — **not built**:
//!   no lobby on disk plays one, and [`roll`] refuses it;
//! - the roll is re-drawn while another active `0x10` slot (one rolled
//!   before it) holds the same tribe — at most 999 re-draws, none when the
//!   game has more than 24 nations (`:213`–`:224`).

use crate::combat::Rng;

/// The tribes a default-arm roll lands in: `% 0x18`.
pub const ROLLED: i32 = 0x18;

/// `0x17 < tribe`: the seat asks for a roll.
pub const fn is_random(tribe: i64) -> bool {
    tribe > 0x17
}

/// One seat after the roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    /// The tribe `info.player[].tribe` carries after `init_tribes`.
    pub tribe: i64,
    /// `leader_flags & 0x10`.
    pub random: bool,
}

/// What [`roll`] refuses: a group arm (tribes 25–28), by slot and tribe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupArm {
    pub slot: usize,
    pub tribe: i64,
}

/// `Game::init_tribes` over `seats` (slot order; `None` an inactive slot),
/// on a stream seeded by `seed`, the game holding `nations` tribes. Returns
/// each slot's tribe and mark, and how many draws the stream took.
pub fn roll(
    seed: u32,
    seats: &[Option<i64>],
    nations: usize,
) -> Result<(Vec<Option<Seat>>, u32), GroupArm> {
    let mut rng = Rng::new(seed);
    let mut draws = 0u32;
    let mut out: Vec<Option<Seat>> = seats
        .iter()
        .map(|s| {
            s.map(|tribe| Seat {
                tribe,
                random: false,
            })
        })
        .collect();
    for slot in 0..out.len() {
        let Some(seat) = out[slot] else { continue };
        if !is_random(seat.tribe) {
            continue;
        }
        if (25..=28).contains(&seat.tribe) {
            return Err(GroupArm {
                slot,
                tribe: seat.tribe,
            });
        }
        let mut tries = 0;
        let tribe = loop {
            let t = i64::from(rng.roll() % ROLLED);
            draws += 1;
            if nations > ROLLED as usize {
                break t;
            }
            tries += 1;
            let taken = out
                .iter()
                .enumerate()
                .any(|(k, s)| k != slot && s.is_some_and(|s| s.random && s.tribe == t));
            if !taken || tries > 999 {
                break t;
            }
        };
        out[slot] = Some(Seat {
            tribe,
            random: true,
        });
    }
    Ok((out, draws))
}

#[cfg(test)]
mod tests {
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

    /// The re-draw: a second random seat landing on the first's tribe
    /// draws again; a fixed seat's tribe is no bar.
    #[test]
    fn a_second_random_seat_redraws_a_taken_tribe() {
        // Find a seed whose first two rolls land on the same tribe.
        let seed = (0u32..)
            .find(|&s| {
                let mut r = Rng::new(s);
                r.roll() % ROLLED == r.roll() % ROLLED
            })
            .unwrap();
        let (seats, draws) = roll(seed, &[Some(24), Some(24)], 24).unwrap();
        assert!(draws >= 3, "the second seat re-draws: {draws}");
        let (a, b) = (seats[0].unwrap(), seats[1].unwrap());
        assert_ne!(a.tribe, b.tribe);
        // More than 24 nations: no re-draw.
        let (seats, draws) = roll(seed, &[Some(24), Some(24)], 25).unwrap();
        assert_eq!(draws, 2);
        assert_eq!(seats[0].unwrap().tribe, seats[1].unwrap().tribe);
        // A fixed seat holding the rolled tribe does not bar it.
        let t = i64::from(Rng::new(seed).roll() % ROLLED);
        let (seats, draws) = roll(seed, &[Some(t), Some(24)], 24).unwrap();
        assert_eq!((seats[1].unwrap().tribe, draws), (t, 1));
    }

    #[test]
    fn a_group_arm_is_refused() {
        assert_eq!(
            roll(1, &[None, Some(26)], 24),
            Err(GroupArm { slot: 1, tribe: 26 })
        );
    }
}
