//! **The twins** (item 5473; DECISIONS 205 §3): a declared game whose take
//! equals an earlier declared game's on every frame is that game played
//! again, and the headline counts it once.
//!
//! A take's digest is SHA-256 over its checksum sets, frame by frame in
//! order and each frame's sets in the order written: the frame as an `i32`,
//! then each set's twelve state lines, a count byte before them (`12`), and
//! `0xff` closing the frame, the three lines that are not state (`rules`,
//! `scenario_data`, `script_run_time`) never. `tools/twins.py` computes the
//! same digest and prints every equal group; `tools/pin_found.py` refuses
//! to pin a row whose take equals an earlier declared game's unless
//! [`TWINS`] names it. [`a_declared_take_equal_to_an_earlier_one_is_a_named_twin`]
//! holds the list against the takes on disk.
//!
//! A twin's row is still a test: its lobby is its own, and ours plays it
//! from its own file (entry 205 §3). What it is not is a second game of the
//! original's, so `Parity:` says how many distinct games the declared rows
//! are ([`games`]).

/// One twin: the later take (`row`, `run`), the earliest take of its group
/// (`of_row`, `of_run`), the frames each holds and their common digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Twin {
    pub row: usize,
    pub run: usize,
    pub of_row: usize,
    pub of_run: usize,
    pub frames: usize,
    pub digest: &'static str,
}

/// **The twins, by the later run.** Found by `tools/twins.py` on 282 takes
/// (the 280 declared rows, the sample run1662 and the Mesa game run1915),
/// 278 distinct, on 2026-12-21.
///
/// - **Row 118 (run2452, the twenty-sixth) is row 90 (run2351, the
///   twentieth)**, on all 24,001 frames. The two lobbies differ in one
///   word, the human seat's name (`Player` in row 90's source capture,
///   `Player 1` in row 118's), which the recording does not keep: the two
///   files, `item5145-row090-24000.rcx` and `item5241-row118-24000.rcx`,
///   are one file (SHA-256 `a8baa757…19d7a6`, both receipts). Both
///   batteries are closed; neither found column is re-pinned for it
///   (entry 144 §2).
/// - **Rows 1021, 1111 and 1112 (run2825, run2830, run2831, the
///   thirty-fifth) are row 9 (run2582, the thirty-third)**, on all 17,053
///   frames: the files differ and the takes do not. Of the values they
///   set, only `SCORE_GOAL` 11 goes unread under the page's `VICTORY` 0
///   (the score arm's alone, entry 205 §2). `GAME_RULES` 11 is read
///   whatever the `VICTORY` (`LeaderData::type_eligible@006dbd10:95`,
///   `:217`, which bars the nuclear types; `Leader::init@006e3930:503`),
///   and `POPWIN` 0 by the territory arm
///   (`GameDaemon::process_victory:254`); nothing either decides reaches a
///   state line in this game (item 5489; `docs/RECGAME.md` §208).
/// - **Row 2006 (run2847, the thirty-sixth) is row 9 too**, on all 17,053
///   frames (the pass of 2026-12-21, second; `tools/twins.py` on 290
///   takes, 285 distinct). Its page sets `VICTORY` 7 with `POPWIN` at
///   entry 0, 30 % of the land, and the original reads both
///   (`GameDaemon::process_victory`'s territory arm); no team holds 30 %
///   before the human's defeat closes the game on 17,052, so the arm
///   never fires and the game is row 9's (entry 206 §4).
pub(crate) const TWINS: &[Twin] = &[
    Twin {
        row: 118,
        run: 2452,
        of_row: 90,
        of_run: 2351,
        frames: 24001,
        digest: "64d2b219216bc4a0749813eed0bb362dd8081a4d658a5c5fa5a182e2a4e96ceb",
    },
    Twin {
        row: 1021,
        run: 2825,
        of_row: 9,
        of_run: 2582,
        frames: 17053,
        digest: "eef92fe77f74a4793a574867fb7d46aa10ca4becfda511e828558601173bfd66",
    },
    Twin {
        row: 1111,
        run: 2830,
        of_row: 9,
        of_run: 2582,
        frames: 17053,
        digest: "eef92fe77f74a4793a574867fb7d46aa10ca4becfda511e828558601173bfd66",
    },
    Twin {
        row: 1112,
        run: 2831,
        of_row: 9,
        of_run: 2582,
        frames: 17053,
        digest: "eef92fe77f74a4793a574867fb7d46aa10ca4becfda511e828558601173bfd66",
    },
    Twin {
        row: 2006,
        run: 2847,
        of_row: 9,
        of_run: 2582,
        frames: 17053,
        digest: "eef92fe77f74a4793a574867fb7d46aa10ca4becfda511e828558601173bfd66",
    },
];

/// `(games whole, games)` of the declared rows, `whole` of `of` by
/// [`crate::diff::held_out::whole_now`], with each [`TWINS`] group counted
/// once: whole when every row of it is. `row_whole(row, run)` answers a
/// declared row's wholeness; a twin whose rows it does not know counts as
/// a row that is not whole.
pub(crate) fn games(
    whole: usize,
    of: usize,
    twins: &[Twin],
    row_whole: impl Fn(usize, usize) -> bool,
) -> (usize, usize) {
    let mut roots: Vec<(usize, usize)> = twins.iter().map(|t| (t.of_row, t.of_run)).collect();
    roots.sort_unstable();
    roots.dedup();
    let mut games_whole = whole;
    for (row, run) in roots {
        let members: Vec<bool> = std::iter::once(row_whole(row, run))
            .chain(
                twins
                    .iter()
                    .filter(|t| (t.of_row, t.of_run) == (row, run))
                    .map(|t| row_whole(t.row, t.run)),
            )
            .collect();
        let counted = members.iter().filter(|w| **w).count();
        let group = usize::from(members.iter().all(|w| *w));
        games_whole -= counted - group;
    }
    (games_whole, of - twins.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_out::{Battery, folded, tests::paths};
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    /// A take's `(frames, digest)`, as `tools/twins.py` computes it.
    fn digest(log: &crate::trace::Log) -> (usize, String) {
        let mut frames: BTreeMap<i64, Vec<[u32; 12]>> = BTreeMap::new();
        for s in crate::trace::checksums::sets(log) {
            let mut w = [0u32; 12];
            w.copy_from_slice(&s.lines[..12]);
            frames.entry(s.frame).or_default().push(w);
        }
        let mut h = Sha256::new();
        for (f, sets) in &frames {
            h.update((*f as i32).to_le_bytes());
            for w in sets {
                h.update([12u8]);
                for x in w {
                    h.update(x.to_le_bytes());
                }
            }
            h.update([0xffu8]);
        }
        let d = h.finalize();
        (
            frames.len(),
            d.iter().map(|b| format!("{b:02x}")).collect::<String>(),
        )
    }

    /// The sums file beside a take the door hands out, so a log that still
    /// stands is not read whole for its checksum records.
    fn sums_of(take: &Path) -> PathBuf {
        if take.extension().is_some_and(|e| e == "sums") {
            return take.to_path_buf();
        }
        let mut s = take.as_os_str().to_owned();
        s.push(".sums");
        let s = PathBuf::from(s);
        if s.is_file() { s } else { take.to_path_buf() }
    }

    /// The headline's two games outside the batteries whose takes are run
    /// directories: the 2017 sample and the Mesa game.
    const OTHERS: [(&str, usize); 2] = [("SAMPLE", 1662), ("MESA", 1915)];

    fn other_take(run: usize) -> Option<PathBuf> {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let dir = home.join(format!("ron-golden/run{run}"));
        let map = std::fs::read_dir(&dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
            })?;
        crate::testenv::experiment(&map, "rontrace.log")
    }

    /// `[(label, row, run, take)]`: every taken row of the folded
    /// batteries, then the two others.
    fn takes() -> (Vec<(String, usize, usize, PathBuf)>, usize) {
        let mut out = Vec::new();
        let mut missing = 0;
        let folded: Vec<&Battery> = folded();
        for b in folded {
            for k in 0..b.table.len() {
                if b.scores[k].is_none() {
                    continue;
                }
                match paths(b, k).1 {
                    Some(t) => {
                        out.push((b.scores_name.to_string(), b.table[k].row, b.run_of(k), t))
                    }
                    None => missing += 1,
                }
            }
        }
        for (label, run) in OTHERS {
            match other_take(run) {
                Some(t) => out.push((label.to_string(), 0, run, t)),
                None => missing += 1,
            }
        }
        (out, missing)
    }

    /// The twins the takes show: each later take of an equal group against
    /// its earliest, by run.
    fn found(digested: &[(usize, usize, usize, String)]) -> Vec<Twin> {
        let mut by: BTreeMap<&str, Vec<(usize, usize, usize)>> = BTreeMap::new();
        for (row, run, frames, d) in digested {
            by.entry(d.as_str())
                .or_default()
                .push((*run, *row, *frames));
        }
        let mut out = Vec::new();
        for (d, mut members) in by {
            members.sort_unstable();
            let (of_run, of_row, _) = members[0];
            for &(run, row, frames) in &members[1..] {
                let digest = TWINS
                    .iter()
                    .find(|t| t.digest == d)
                    .map_or("an unnamed digest", |t| t.digest);
                out.push(Twin {
                    row,
                    run,
                    of_row,
                    of_run,
                    frames,
                    digest,
                });
            }
        }
        out.sort_by_key(|t| t.run);
        out
    }

    /// **A declared take equal to an earlier one is a named twin** (item
    /// 5473; DECISIONS 205 §3). Every taken row of the folded batteries,
    /// the sample and the Mesa game, digested off its sums file: the equal
    /// ones are exactly [`TWINS`], digest and frames as named. A twin a new
    /// battery's take makes turns this red until the constant names it; a
    /// named twin whose take is re-filed apart turns it red too. A machine
    /// without the archive says so and checks the twins among the takes it
    /// holds. Seen red with row 118's entry dropped from [`TWINS`].
    #[test]
    fn a_declared_take_equal_to_an_earlier_one_is_a_named_twin() {
        let (takes, missing) = takes();
        if takes.is_empty() {
            eprintln!("SKIP: no declared take on disk ({missing} owed or missing)");
            return;
        }
        let digested: Vec<(usize, usize, usize, String)> = takes
            .iter()
            .map(|(_, row, run, take)| {
                let log = crate::trace::Log::read(&sums_of(take))
                    .unwrap_or_else(|e| panic!("run{run}: {e}"));
                let (frames, d) = digest(&log);
                (*row, *run, frames, d)
            })
            .collect();
        let distinct = {
            let mut d: Vec<&str> = digested.iter().map(|x| x.3.as_str()).collect();
            d.sort_unstable();
            d.dedup();
            d.len()
        };
        eprintln!(
            "TWINS: {} takes ({missing} not on disk), {distinct} distinct",
            digested.len()
        );
        // The count's own oracle (item 5489): the games are the distinct
        // digests of the original's takes, whatever `games` subtracts.
        let held: std::collections::BTreeSet<usize> = digested.iter().map(|x| x.1).collect();
        let want: Vec<Twin> = TWINS
            .iter()
            .filter(|t| held.contains(&t.run) && held.contains(&t.of_run))
            .copied()
            .collect();
        assert_eq!(
            found(&digested),
            want,
            "the declared takes' equal groups against diff::twins::TWINS; \
             `python3 tools/twins.py` prints each and its digest"
        );
        assert_eq!(
            games(digested.len(), digested.len(), &want, |_, _| true),
            (distinct, distinct),
            "the takes' distinct digests against the count by games"
        );
    }

    /// **A twin group counts one game, whole when every row of it is**:
    /// three rows of which two are twins of the first count two games of
    /// three rows; the group is whole only when all three are, and a
    /// group with a parted twin counts its root as no whole game. Seen
    /// red with `games` answering `whole` unchanged.
    #[test]
    fn a_twin_group_counts_one_game_whole_when_every_row_is() {
        let t = |row, run| Twin {
            row,
            run,
            of_row: 9,
            of_run: 100,
            frames: 1,
            digest: "",
        };
        let twins = [t(21, 101), t(22, 102)];
        assert_eq!(games(4, 4, &twins, |_, _| true), (2, 2), "all whole");
        assert_eq!(
            games(3, 4, &twins, |row, _| row != 22),
            (1, 2),
            "a parted twin: the group is no whole game, the fourth row is"
        );
        assert_eq!(
            games(3, 4, &twins, |row, _| row != 9),
            (1, 2),
            "a parted root: likewise"
        );
        assert_eq!(games(5, 5, &[], |_, _| true), (5, 5), "no twins");
    }

    /// **Every named twin is a declared row of a folded battery**, its
    /// root too, with the root's run the lesser: a typo in the constant is
    /// red here without the archive.
    #[test]
    fn every_named_twin_is_a_declared_row() {
        let declared: Vec<(usize, usize)> = folded()
            .iter()
            .flat_map(|b| (0..b.table.len()).map(|k| (b.table[k].row, b.run_of(k))))
            .collect();
        for t in TWINS {
            assert!(
                declared.contains(&(t.row, t.run)),
                "{t:?}: the twin is declared"
            );
            assert!(
                declared.contains(&(t.of_row, t.of_run)),
                "{t:?}: its root is declared"
            );
            assert!(t.of_run < t.run, "{t:?}: the root is the earlier take");
            assert_eq!(t.digest.len(), 64, "{t:?}: a SHA-256 in hex");
        }
    }
}
