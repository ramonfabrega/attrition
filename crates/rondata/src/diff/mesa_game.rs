//! **The Mesa game on state** (item 4905; DECISIONS 61, 167 §3;
//! `docs/AI.md` §401).
//!
//! The draws battery's ninth game (`battery::BATTERY`'s
//! `SouthwestMesaLakotaTier2`) is the human idle against the Lakota at
//! difficulty 2 on Southwest Mesa, seed 12345, the one map style that lays
//! cliffs. It parts on frame 15754 of 24,000 by draws (item 3943, parked
//! 3943a), and no take of it holds sums. This module declares it on the
//! twelve state checksums: the lobby, its seed and its frames, the file the
//! original plays and the run that takes its sums, before any file exists.
//!
//! **The lobby is the fourth battery's row 115** (`HELD_OUT_FOURTH[5]`,
//! run1525b's `GAMEINFO`), whose client-recorded file the original played
//! idle to 6,000 under the sums hook (run1765) and which agrees on all
//! twelve lines on all 6,001 states. The Mesa game is that file with its
//! closing package moved from 6,000 to 24,000 and nothing else: the header,
//! the donor's sections and the frame-0 `leader_options` are the row's,
//! and no order is added. So its first 6,001 states are run1765's, and what
//! it adds is the 18,000 frames no take on state has reached.

/// The declared game.
#[cfg(test)]
pub(crate) struct Declared {
    /// The lobby: the fourth battery's row whose file this one re-closes.
    pub row: usize,
    /// `battery::BATTERY`'s name for the same lobby, scored on draws.
    pub draws: &'static str,
    /// `(int)seed` of the lobby's `GAMEINFO`.
    pub seed: i64,
    /// The file's closing frame: the draws battery's long, to 24,000.
    pub frames: i32,
    /// The file under `~/ron-golden/recordings/`.
    pub file: &'static str,
    /// The run whose `rontrace.log` holds the original's sums of the file.
    pub run: usize,
}

/// **The declaration** (item 4905, before any file): row 115's lobby, seed
/// 12345, 24,000 frames, minted order-free to
/// `item4905-mesa-24000.rcx` and played by the original as run1915 under
/// `RON_CHECKSUMS`.
#[cfg(test)]
pub(crate) const MESA: Declared = Declared {
    row: 115,
    draws: "SouthwestMesaLakotaTier2",
    seed: 12345,
    frames: 24000,
    file: "item4905-mesa-24000.rcx",
    run: 1915,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_out::{FOURTH, HELD_OUT_FOURTH};

    /// The fourth battery's row the declaration re-closes.
    fn row() -> (usize, &'static crate::diff::held_out::HeldOut) {
        HELD_OUT_FOURTH
            .iter()
            .enumerate()
            .find(|(_, h)| h.row == MESA.row)
            .expect("the declared row is the fourth battery's")
    }

    /// **The declaration is the draws battery's ninth game** (item 4905):
    /// row 115's `GAMEINFO` is map style 10, difficulty 2 and the declared
    /// seed, its computer seat is tribe 19, and the draws battery's
    /// `SouthwestMesaLakotaTier2` is the same map, tribe and difficulty,
    /// started from the same capture, its long 24,000 frames, the file's
    /// closing frame. Seen red with the seed bent by one.
    #[test]
    fn the_mesa_game_is_the_draws_battery_s_ninth_and_row_115_s_lobby() {
        let (_, held) = row();
        let info: Vec<(&str, &str)> = held
            .info
            .split("; ")
            .filter_map(|kv| kv.rsplit_once(' '))
            .collect();
        let get = |k: &str| {
            info.iter()
                .find(|(key, _)| *key == k)
                .map(|(_, v)| v.parse::<i64>().expect("an integer"))
                .unwrap_or_else(|| panic!("row {}'s {k}", held.row))
        };
        let lobby = crate::diff::battery::BATTERY
            .iter()
            .find(|l| l.name == MESA.draws)
            .expect("the draws battery's ninth");
        assert_eq!(get("(int)seed"), MESA.seed);
        assert_eq!(get("MAP_STYLE"), i64::from(lobby.map_style));
        assert_eq!(get("DIFFICULTY"), i64::from(lobby.difficulty));
        assert_eq!(held.players.len(), 2, "the human and one computer");
        assert!(
            held.players[1].contains(&format!("; tribe {}; ", lobby.ai_tribe)),
            "{}",
            held.players[1]
        );
        assert_eq!(held.capture, lobby.start);
        assert_eq!(i64::from(MESA.frames), lobby.length);
        assert_eq!(FOURTH.frames, 6000, "the row's file closes on 6,000");
    }
}
