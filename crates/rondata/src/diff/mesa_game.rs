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

/// **The game's score on state, as found** (item 4905): `None` until the
/// original has played the file. Pinned once and never re-pinned in place;
/// a fix moves [`MESA_MOVED`].
///
/// run1915, as found 2026-11-30 on `f743ba38b`'s tree: 3 lines whole
/// (walls, ammo, deaths); units 13,232 of 24,001, first 13232; builds
/// 13,232, first 13232; groups 15,772, first 15772; guys 13,234, first
/// 13234; leaders 15,776, first 15776; cities 15,976, first 15976; items
/// 19,303, first 16538; goods 22,297, first 17696; world 13,258, first
/// 13254. The game's first parting on state is 13232, units and builds,
/// beside 15754 by draws (item 3943). Our walk holds no `game_over`.
#[cfg(test)]
pub(crate) const MESA_FOUND: Option<crate::diff::held_out::Score> =
    Some(crate::diff::held_out::Score {
        states: 24001,
        agreed: [
            13232, 13232, 24001, 24001, 24001, 15772, 13234, 15776, 15976, 19303, 22297, 13258,
        ],
        first: &[
            ("units", (13232, Some(3625317356), 2667574251)),
            ("builds", (13232, Some(2590257120), 2533634016)),
            ("groups", (15772, Some(1601277856), 955224023)),
            ("guys", (13234, Some(4287177057), 1492721250)),
            ("leaders", (15776, Some(2674934619), 359416409)),
            ("cities", (15976, Some(938678216), 945887180)),
            ("items", (16538, Some(2157321772), 2168856110)),
            ("goods", (17696, Some(173430555), 179197725)),
            ("world", (13254, Some(567683973), 1305750363)),
        ],
        over: None,
    });

/// The second column a later fix moves; `None` while the found one stands.
///
/// **Item 4912: 3 → 11 of 12 lines whole, the first parting 13232 →
/// 16957, leaders alone.** The tile pick's weight cap asks
/// `MiningList::mtn`, never the camp's type: on 13232 the Lakota Citizen
/// `1/38` at the cliff-fed Mine `1/2016` (`mtn` −1, `cliff` 10) scans its
/// 50 tiles at `dist_mod` 10 and lays `tile.x` 159, theirs, where the cap
/// of 3 laid 160 (`docs/AI.md` §401.6). Leaders 15,776 → 23,512 agreeing.
///
/// **Item 4916: 11 → 12 of 12 lines whole, all 24,001 states; the game
/// agrees end to end.** `Unit::close@0060ee50:142`-`155`'s Lakota arm
/// carries no decoy test: on 16956 the General's decoy Light Horse `1/67`
/// (TI 209, a Stable type) closes on its age through `Sim::close_decoy`,
/// and leader 1's `leader_flags` byte 3 is theirs' 2 (`0x2000000`, the
/// ledger's `dirty`) on 16957 where ours read 0 (`docs/AI.md` §401.7).
/// Leaders 23,512 → 24,001 agreeing; the parting at 16957 (ours
/// 1458582545, theirs 1002648595) is gone.
#[cfg(test)]
pub(crate) const MESA_MOVED: Option<crate::diff::held_out::Score> =
    Some(crate::diff::held_out::Score {
        states: 24001,
        agreed: [
            24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
        ],
        first: &[],
        over: None,
    });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_out::tests::{in_flight, paths};
    use crate::diff::held_out::{FOURTH, First, HELD_OUT_FOURTH, held_verdict};

    fn home() -> std::path::PathBuf {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
    }

    /// The Mesa file and the run's take, each asked of the fixture audit.
    fn mesa_paths() -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        let rcx = crate::testenv::experiment(&home().join("ron-golden/recordings"), MESA.file);
        let run = home().join(format!("ron-golden/run{}", MESA.run));
        let map = std::fs::read_dir(&run)
            .ok()
            .and_then(|d| {
                d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
                })
            })
            .unwrap_or_else(|| run.join("map-0"));
        (rcx, crate::testenv::experiment(&map, "rontrace.log"))
    }

    /// Row 115's file re-closed on `frames`: its frame-0 package kept, no
    /// order, the closing package moved. Refuses a row file that carries an
    /// order or does not close on the battery's 6,000.
    fn reclosed(row: &crate::recgame::RecGame, frames: i32) -> crate::recgame::RecGame {
        assert_eq!(row.packages.len(), 2, "row 115's file is order-free");
        let last = row.packages.last().unwrap();
        assert_eq!((last.frame, last.data.len()), (FOURTH.frames, 0));
        let leader = crate::commands::decode(&row.packages[0].data).expect("frame 0")[0].clone();
        let mut rec = row.clone();
        rec.packages = crate::recgame::no_input_packages(leader, frames);
        rec
    }

    /// **The Mesa file is minted** (item 4905): opt-in by
    /// `RON_MESA_OUT=<dir>`. Row 115's file (`item4510-row115-6000.rcx`),
    /// its header checked against the declaration, re-closed on
    /// [`MESA`]`.frames` with no order, written to `<dir>/`[`MESA`]`.file`,
    /// never over a file.
    #[test]
    fn the_mesa_file_is_minted() {
        let Some(out) = std::env::var_os("RON_MESA_OUT") else {
            eprintln!("skipping: RON_MESA_OUT names no directory");
            return;
        };
        let (k, held) = row();
        let (Some(rcx), _) = paths(&FOURTH, k) else {
            panic!("row {}'s file is missing", held.row);
        };
        let row = crate::recgame::read(&rcx.to_string_lossy()).expect("row 115's file");
        assert_eq!(i64::from(row.seed), MESA.seed);
        let rec = reclosed(&row, MESA.frames);
        let path = std::path::Path::new(&out).join(MESA.file);
        let mut f = std::fs::File::create_new(&path).expect("an unused path");
        std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
        eprintln!("wrote {}", path.display());
    }

    /// **The Mesa file is row 115's, re-closed** (item 4905): header, slots,
    /// rules and frame-0 package equal to the row's file, and its packages
    /// that file's re-closed on 24,000, nothing else. Seen red with the
    /// closing frame bent to 23,999.
    #[test]
    fn the_mesa_file_is_row_115_s_reclosed_on_24000() {
        let (k, _) = row();
        let (Some(mesa), _) = mesa_paths() else {
            eprintln!("skipping: {} is not minted", MESA.file);
            return;
        };
        let (Some(rcx), _) = paths(&FOURTH, k) else {
            eprintln!("skipping: row 115's file is missing");
            return;
        };
        let row = crate::recgame::read(&rcx.to_string_lossy()).expect("row 115's file");
        let rec = crate::recgame::read(&mesa.to_string_lossy()).expect("the Mesa file");
        assert_eq!(
            crate::recgame::write(&rec),
            crate::recgame::write(&reclosed(&row, MESA.frames))
        );
    }

    /// **The Mesa game scores as pinned** (item 4905): the original's sums
    /// of the file (run1915), scored by `checksum::playback` on every state
    /// to the take's last, against [`MESA_MOVED`] where a fix has moved it,
    /// else [`MESA_FOUND`]; held as a battery's row is (`held_verdict`).
    #[test]
    fn the_mesa_game_scores_as_pinned() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), Some(take)) = mesa_paths() else {
            eprintln!("skipping: no {} or no run{} take", MESA.file, MESA.run);
            return;
        };
        if MESA_FOUND.is_none() && in_flight(&take) {
            eprintln!("skipping: run{} has no receipt, a take in flight", MESA.run);
            return;
        }
        let score = crate::checksum::playback::compare_until(inst.root(), &rcx, &take, None)
            .expect("the Mesa game scores");
        let first: Vec<First> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|f| (l.0, f)))
            .collect();
        eprintln!(
            "MESA run{}: states {} agreed {:?} first {first:?} over {:?}",
            MESA.run, score.states, score.agreed, score.over
        );
        for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
            if let Some(d) = d {
                eprintln!("  {}: {d}", line.0);
            }
        }
        let want = MESA_MOVED
            .or(MESA_FOUND)
            .unwrap_or_else(|| panic!("run{} is taken and MESA_FOUND is unpinned", MESA.run));
        let got = (score.states, score.agreed, first, score.over);
        let (fails, drift) = held_verdict(&want, &got);
        for d in &drift {
            eprintln!("MESA DRIFT run{}: {d} (printed, not held)", MESA.run);
        }
        assert!(fails.is_empty(), "{}; got {got:?}", fails.join("; "));
    }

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
