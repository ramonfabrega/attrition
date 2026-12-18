//! **Parity held out, thirty-third** (item 5362; DECISIONS 197 §3, §4;
//! `docs/RECGAME.md` §189): a start sweep, then residue 9.
//!
//! The thirty-second parted 3 of 8, the row rule's last sixteen 6 of 16:
//! the same rate. Two of its three partings were on state 0, each on a
//! setting no game had held, and a take of 255 states found each in 40 s
//! (runs 2535, 2536). A game of 24,000 states is not what finds a start
//! that parts. So the thirty-third opens on **every rule lobby no battery
//! has declared at the Huge size, each seated on the Huge map with eight
//! seats and taken to state 254** with no order but the leader's: its line
//! is the lobbies whole there, and each parting is an item.
//!
//! The first act is the lister ([`tests::the_thirty_third_s_sweep_is_every_lobby_not_yet_at_the_huge_size`]):
//! item 5317's table over all 32 batteries, with each setting's parting
//! rate beside its coverage, and each candidate asked of the recipe
//! ([`building_rule`](super::held_out::building_rule)) before it is pinned
//! (items 5317 and 5350 each asked for one). A sweep file holds no human's
//! orders, so a lobby the recipe refuses is swept all the same; the refusal
//! is what residue 9's eight must pass over.

/// **The sweep's rows**: every rule lobby no battery has declared at the
/// Huge size, the thirty-second's eight counted (item 5362's lister), in
/// row order.
pub(crate) const SWEEP_ROWS: [usize; 41] = [
    2, 4, 7, 9, 22, 29, 34, 39, 42, 44, 47, 49, 54, 59, 62, 64, 67, 69, 74, 79, 82, 84, 87, 89, 94,
    99, 102, 104, 107, 109, 119, 122, 124, 127, 129, 134, 139, 144, 147, 149, 154,
];

/// **The sweep's files close on state 254**: 255 states, 0 to 254, the
/// pass's take of rows 19 and 160 (runs 2535, 2536).
#[cfg(test)]
pub(crate) const SWEEP_LAST: i32 = 254;

/// **The sweep's first run**: row `SWEEP_ROWS[k]` is taken as run
/// `sweep_run(k)` (runs 2539 on are item 5362's).
#[cfg(test)]
pub(crate) const SWEEP_RUN0: usize = 2539;

/// **A row retaken under another run**: row 67's first take, run2555,
/// faulted in Wine 965 times before frame 0 and its receipt refused it
/// (parked 5362a); run2580 took it again whole.
#[cfg(test)]
pub(crate) const SWEEP_RETAKEN: [(usize, usize); 1] = [(67, 2580)];

/// Row `k`'s run.
#[cfg(test)]
pub(crate) fn sweep_run(k: usize) -> usize {
    SWEEP_RETAKEN
        .iter()
        .find(|(row, _)| *row == SWEEP_ROWS[k])
        .map_or(SWEEP_RUN0 + k, |(_, run)| *run)
}

/// **Each row's score as found**, row for row with [`SWEEP_ROWS`]: the
/// lines that part, each with its first parting state, or `whole` through
/// state 254; `None` where the row has no take.
#[cfg(test)]
pub(crate) const SWEEP_FOUND: [Option<&str>; 41] = [
    Some("whole"), // row 2, run2539
    Some("whole"), // row 4, run2540
    Some("whole"), // row 7, run2541
    Some("whole"), // row 9, run2542
    Some("units 0, builds 0, groups 1, guys 0, leaders 0, cities 0, items 0, goods 0, world 0"), // row 22, run2543
    Some("whole"), // row 29, run2544
    Some("whole"), // row 34, run2545
    Some("whole"), // row 39, run2546
    Some("whole"), // row 42, run2547
    Some("whole"), // row 44, run2548
    Some("whole"), // row 47, run2549
    Some("whole"), // row 49, run2550
    Some("whole"), // row 54, run2551
    Some("whole"), // row 59, run2552
    Some("whole"), // row 62, run2553
    Some("whole"), // row 64, run2554
    Some("whole"), // row 67, run2580
    Some("whole"), // row 69, run2556
    Some("whole"), // row 74, run2557
    Some("whole"), // row 79, run2558
    Some("whole"), // row 82, run2559
    Some("whole"), // row 84, run2560
    Some("whole"), // row 87, run2561
    Some("whole"), // row 89, run2562
    Some("whole"), // row 94, run2563
    Some("whole"), // row 99, run2564
    Some("whole"), // row 102, run2565
    Some("whole"), // row 104, run2566
    Some("whole"), // row 107, run2567
    Some("whole"), // row 109, run2568
    Some("whole"), // row 119, run2569
    Some("whole"), // row 122, run2570
    Some("whole"), // row 124, run2571
    Some("whole"), // row 127, run2572
    Some("whole"), // row 129, run2573
    Some("whole"), // row 134, run2574
    Some("whole"), // row 139, run2575
    Some("whole"), // row 144, run2576
    Some("whole"), // row 147, run2577
    Some("whole"), // row 149, run2578
    Some("whole"), // row 154, run2579
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::{BATTERIES, Battery};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_second::THIRTY_SECOND_EIGHTS;
    use crate::diff::held_thirty_second::tests::{
        RULES, Setting, at_huge, counts, read_declared, read_on_disk, settings,
    };
    use std::collections::{BTreeMap, BTreeSet};

    /// The last round [`building_rule`](super::super::held_out::building_rule)
    /// plans to, the thirty-second's: the recipe asked of a candidate is the
    /// one its battery would play.
    const ROUND_LAST: i32 = crate::diff::held_thirty_second::THIRTY_SECOND_ROUND_LAST;

    /// **A row's seats as its lobby stands**, before the Huge additions:
    /// the first half of [`seated_page`](super::super::held_sixteenth::seated_page).
    fn own_seats(d: &Desk, row: usize) -> Result<usize, String> {
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[row].block).ok_or("the row's block")?;
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster)?;
        }
        Ok(c.seats.len())
    }

    /// One declared game: its row, whether at the Huge size, whether it
    /// parted as found (taken and scored), and its settings.
    struct Game {
        row: usize,
        huge: bool,
        parted: Option<bool>,
        settings: BTreeSet<Setting>,
    }

    /// Every game the 32 batteries declare, the thirty-second's eight
    /// among them.
    fn games() -> Vec<Game> {
        let mut out = Vec::new();
        for b in BATTERIES {
            let b: &Battery = b;
            for (k, h) in b.table.iter().enumerate() {
                let r = read_declared(h.info, h.players);
                out.push(Game {
                    row: h.row,
                    huge: r.info.get("MAP_SIZE").is_some_and(|s| s == "5"),
                    parted: b.scores[k].as_ref().map(|p| !p.found.first.is_empty()),
                    settings: settings(&r),
                });
            }
        }
        out
    }

    /// **The lister** (item 5362's first act; DECISIONS 197 §3): the
    /// coverage table of item 5317's lister over all 32 batteries, each
    /// setting's parting rate beside it, then every candidate (a rule lobby
    /// no battery has declared at the Huge size) seated there with eight
    /// seats and asked of the recipe. Each candidate's line names its own
    /// seats, the settings no Huge game holds, its settings' highest parting
    /// rate, and the recipe's answer.
    ///
    /// The pin is [`SWEEP_ROWS`] (every candidate: the sweep holds no
    /// human's orders, so a refusal does not keep a lobby out of it) and
    /// [`SWEEP_REFUSED`], what residue 9's declaration must pass over.
    #[test]
    fn the_thirty_third_s_sweep_is_every_lobby_not_yet_at_the_huge_size() {
        let games = games();
        assert_eq!(games.len(), 8 * BATTERIES.len(), "eight a battery");
        assert_eq!(BATTERIES.len(), 32, "the thirty-two declared");
        let Some(d) = desk() else { return };

        let played_huge: BTreeSet<usize> = games.iter().filter(|g| g.huge).map(|g| g.row).collect();
        let played: BTreeSet<usize> = games.iter().map(|g| g.row).collect();
        let all = counts(games.iter().map(|g| &g.settings));
        let huge = counts(games.iter().filter(|g| g.huge).map(|g| &g.settings));
        let mut parted: BTreeMap<Setting, (usize, usize)> = BTreeMap::new();
        for g in &games {
            if let Some(p) = g.parted {
                for s in &g.settings {
                    let e = parted.entry(s.clone()).or_insert((0, 0));
                    e.0 += usize::from(p);
                    e.1 += 1;
                }
            }
        }
        let candidates: Vec<(usize, BTreeSet<Setting>)> = d
            .lobbies
            .iter()
            .enumerate()
            .filter(|(row, _)| !played_huge.contains(row))
            .map(|(row, l)| (row, at_huge(&read_on_disk(&l.lines))))
            .collect();
        let cand = counts(candidates.iter().map(|(_, s)| s));

        let mut lines = vec![format!(
            "The lister: {} games declared ({} at the Huge size, {} rows), {} rule lobbies, \
             {} never declared, {} candidates not yet at the Huge size",
            games.len(),
            games.iter().filter(|g| g.huge).count(),
            played_huge.len(),
            d.lobbies.len(),
            d.lobbies.len() - played.len(),
            candidates.len()
        )];
        lines.push(String::new());
        lines.push(format!(
            "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>6} | {:>10} |",
            "setting", "value", "games", "huge", "parted/taken", "rate", "candidates"
        ));
        let keys: BTreeSet<&Setting> = all.keys().chain(cand.keys()).collect();
        let mut by_dim: BTreeMap<&str, Vec<&Setting>> = BTreeMap::new();
        for k in &keys {
            by_dim.entry(k.0.as_str()).or_default().push(k);
        }
        let rate = |k: &Setting| -> Option<(usize, usize)> {
            parted.get(k).copied().filter(|&(_, t)| t > 0)
        };
        for (dim, ks) in &by_dim {
            if ks.len() == 1 && RULES.contains(dim) {
                continue;
            }
            for k in ks {
                let (p, t) = rate(k).unwrap_or((0, 0));
                lines.push(format!(
                    "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>5}% | {:>10} |",
                    dim,
                    k.1,
                    all.get(*k).copied().unwrap_or(0),
                    huge.get(*k).copied().unwrap_or(0),
                    format!("{p}/{t}"),
                    (100 * p).checked_div(t).unwrap_or(0),
                    cand.get(*k).copied().unwrap_or(0),
                ));
            }
        }

        // Each candidate, seated and asked of the recipe.
        lines.push(String::new());
        lines.push(
            "The candidates (row, own seats, settings no Huge game holds, its settings' highest \
             parting rate of those taken five times or more, the recipe):"
                .into(),
        );
        let mut rows = Vec::new();
        let mut refused = Vec::new();
        let mut seats_print = Vec::new();
        for (row, s) in &candidates {
            let own = own_seats(&d, *row).unwrap_or_else(|why| panic!("row {row}: {why}"));
            let c = crate::diff::held_sixteenth::seated_page(
                &d.roster,
                &d.lobbies,
                *row,
                &THIRTY_SECOND_EIGHTS,
                own,
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let (b, _) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (90, 90),
                "row {row}: the Huge map's extent"
            );
            let recipe = super::super::held_out::building_rule(&b, ROUND_LAST);
            let new: Vec<String> = s
                .iter()
                .filter(|x| huge.get(*x).copied().unwrap_or(0) == 0)
                .map(|x| format!("{} {}", x.0, x.1))
                .collect();
            let top = s
                .iter()
                .filter(|x| !(RULES.contains(&x.0.as_str()) && by_dim[x.0.as_str()].len() == 1))
                .filter_map(|x| rate(x).filter(|&(_, t)| t >= 5).map(|r| (r, x)))
                .max_by_key(|((p, t), _)| (100 * p / t, *t))
                .map_or("-".to_string(), |((p, t), x)| {
                    format!("{} {} {p}/{t}", x.0, x.1)
                });
            lines.push(format!(
                "row {row:>3} ({}, own {own}): new {} | top {top} | {}",
                d.lobbies[*row].captures[0],
                if new.is_empty() {
                    "-".to_string()
                } else {
                    new.join(", ")
                },
                match &recipe {
                    Ok(_) => "seats a human".to_string(),
                    Err(why) => format!("refused: {why}"),
                }
            ));
            let tribes: Vec<String> = THIRTY_SECOND_EIGHTS
                .tribes
                .iter()
                .skip(own.saturating_sub(2))
                .map(|t| format!("--seat {t}"))
                .collect();
            seats_print.push(format!(
                "SWEEP {row:03} {} {}",
                d.lobbies[*row].captures[0],
                tribes.join(" ")
            ));
            if let Err(why) = recipe {
                refused.push((*row, why));
            }
            rows.push(*row);
        }
        lines.extend(seats_print);
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(rows, SWEEP_ROWS.to_vec(), "the sweep's rows\n{print}");
        let want: Vec<(usize, String)> = SWEEP_REFUSED
            .iter()
            .map(|(r, w)| (*r, w.to_string()))
            .collect();
        assert_eq!(refused, want, "the recipe's refusals\n{print}");
    }

    /// **The lobbies the recipe refuses at the Huge size** (the lister's
    /// print): residue 9's declaration passes over any of its rows here.
    const SWEEP_REFUSED: [(usize, &str); 2] = [
        (22, "slot 0 has no unit 0"),
        (119, "no clear Farm site near the capital"),
    ];

    /// Row `row`'s sweep file's name under `~/ron-golden/recordings`.
    fn file_name(row: usize) -> String {
        format!("item5362-row{row:03}-start{SWEEP_LAST}.rcx")
    }

    /// **The sweep's files are minted** from the client's idle drafts
    /// (opt-in by `RON_SWEEP_DRAFTS=<dir>` and `RON_SWEEP_OUT=<dir>`; a
    /// draft is `row<NNN>.rcx`, the client's `--record --headless
    /// --page-of <capture> --set MAP_SIZE=5` with the lister's `--seat`s
    /// and four teams of two): each keeps the draft's start and its frame-0
    /// leader package, and closes on [`SWEEP_LAST`] with no order between.
    #[test]
    fn the_sweep_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SWEEP_DRAFTS"),
            std::env::var_os("RON_SWEEP_OUT"),
        ) else {
            eprintln!("skipping: RON_SWEEP_DRAFTS and RON_SWEEP_OUT name nothing");
            return;
        };
        for row in SWEEP_ROWS {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &[], SWEEP_LAST).expect("the mint");
            let path = std::path::Path::new(&out).join(file_name(row));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// Where row `k`'s file and take sit.
    fn sweep_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let rcx = crate::testenv::experiment(
            &home.join("ron-golden/recordings"),
            &file_name(SWEEP_ROWS[k]),
        );
        let run = home.join(format!("ron-golden/run{}", sweep_run(k)));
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

    /// A score as [`SWEEP_FOUND`] writes it.
    fn found(score: &crate::checksum::playback::Score) -> String {
        let parts: Vec<String> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|(state, _, _)| format!("{} {state}", l.0)))
            .collect();
        if parts.is_empty() {
            "whole".to_string()
        } else {
            parts.join(", ")
        }
    }

    /// **The sweep scores as found**: each taken row's file against its
    /// run's take, every state to [`SWEEP_LAST`], by
    /// `checksum::playback`'s twelve lines. A take with no pin is red and
    /// prints the pin; a row with no take or file skips and says so.
    /// `RON_SWEEP_ROWS=<row,row>` scores those rows alone.
    #[test]
    fn the_sweep_scores_as_found() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let only: Option<Vec<usize>> = std::env::var("RON_SWEEP_ROWS")
            .ok()
            .map(|v| v.split(',').filter_map(|r| r.trim().parse().ok()).collect());
        let mut wrong = Vec::new();
        for (k, &row) in SWEEP_ROWS.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&row)) {
                continue;
            }
            let (Some(rcx), Some(take)) = sweep_paths(k) else {
                eprintln!(
                    "skipping: row {row} has no file or no run{} take",
                    sweep_run(k)
                );
                continue;
            };
            let score = match crate::checksum::playback::compare_until(
                inst.root(),
                &rcx,
                &take,
                Some(SWEEP_LAST),
            ) {
                Ok(s) => s,
                Err(e) => {
                    wrong.push(format!("row {row} run{}: not scored: {e}", sweep_run(k)));
                    continue;
                }
            };
            let got = found(&score);
            eprintln!(
                "SWEEP row {row} run{}: states {} {got}",
                sweep_run(k),
                score.states
            );
            if score.states != (SWEEP_LAST + 1) as u32 {
                wrong.push(format!("row {row}: {} states, not 255", score.states));
            }
            if SWEEP_FOUND[k] != Some(got.as_str()) {
                wrong.push(format!(
                    "row {row}: SWEEP_FOUND[{k}] = Some({got:?}), pinned {:?}",
                    SWEEP_FOUND[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The sweep's line, from its pins alone**: the rows whole through
    /// state 254 of those taken.
    #[test]
    fn the_sweep_line_reads_as_pinned() {
        let taken = SWEEP_FOUND.iter().flatten().count();
        let whole = SWEEP_FOUND
            .iter()
            .flatten()
            .filter(|f| **f == "whole")
            .count();
        eprintln!(
            "Start sweep: {whole} of {taken} lobbies whole to state {SWEEP_LAST} · {taken} of {} taken",
            SWEEP_ROWS.len()
        );
        assert!(whole <= taken && taken <= SWEEP_ROWS.len());
    }
}
