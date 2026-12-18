//! **Parity held out, thirty-second** (item 5317; DECISIONS 196 §4, 166
//! §4, 188 §3 to §5, 189 §1): the first battery chosen by what no game has
//! covered rather than by the row rule's next residue.
//!
//! Ramon asked whether batteries can be made more concise. The last two
//! took sixteen games by the row rule and six parted as found; ten came
//! whole, and a game whole on arrival confirms and finds nothing. So this
//! battery opens on a lister ([`tests::the_thirty_second_s_eight_are_the_least_covered_settings`]):
//! every game the 31 batteries declared, counted by its lobby's settings,
//! beside the 161 rule lobbies no battery has played at the Huge size; the
//! eight it takes are the rows whose settings the games so far cover
//! least, and the row rule's residue 14 breaks a tie (`docs/RECGAME.md`
//! §170).

/// **The eight, in the order the lister chose them** (item 5317's first
/// act): greedily, each the rule lobby not yet played at the Huge size
/// whose rarest settings the Huge games so far (and the rows chosen before
/// it) cover least, ties to residue 14 and then to the row's order. Row
/// 119 holds `STARTING_TOWN` 3 and map 22, row 160 `REVEAL_MAP` 3, row 19
/// map 15 and row 22 map 19, none of which any game has held; row 14
/// holds map 6, which no Huge game has; rows 24, 159 and 114 hold the
/// computers' nations the Huge games hold least.
#[cfg(test)]
pub(crate) const THIRTY_SECOND_CHOSEN: [usize; 8] = [119, 160, 19, 22, 14, 24, 159, 114];

/// **The thirty-second's rows**: [`THIRTY_SECOND_CHOSEN`] in row order.
#[cfg(test)]
pub(crate) const THIRTY_SECOND_ROWS: [usize; 8] = [14, 19, 22, 24, 114, 119, 159, 160];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::{BATTERIES, Battery};
    use std::collections::{BTreeMap, BTreeSet};

    /// The `GAMEINFO` keys the lister reads as **the rules**: every key of
    /// the block a lobby can set that is neither the map, the ages, the
    /// difficulty nor the seats, and that is not the recipe's own
    /// (`MAP_SIZE`, `TEAM_STYLE`, `PLAYERS`) or the run's (`seed`, the
    /// checksum keys, `flags`).
    const RULES: [&str; 22] = [
        "GAME_SPEED",
        "GAME_RULES",
        "STARTING_TOWN",
        "STARTING_RESOURCES",
        "STARTING_RESOURCES2",
        "TECH_COST",
        "REVEAL_MAP",
        "POP_LIMIT",
        "RUSH_RULES",
        "CANNON_TIMES",
        "STARTING_TECHNOLOGY2",
        "ELIMINATION",
        "VICTORY",
        "WONDERWIN",
        "SCORE_GOAL",
        "POPWIN",
        "TIME_LIMIT",
        "CHAIRS",
        "ECONWIN",
        "SCENARIO_TYPE",
        "SCRIPT_TYPE",
        "MODS",
    ];

    /// One setting a game holds: its dimension and its value.
    type Setting = (String, String);

    /// A lobby read as the lister reads it: the `GAMEINFO` keys, and each
    /// seat's keys.
    struct Read {
        info: BTreeMap<String, String>,
        seats: Vec<BTreeMap<String, String>>,
    }

    fn pairs<'a>(parts: impl Iterator<Item = &'a str>) -> BTreeMap<String, String> {
        parts
            .filter_map(|p| {
                let p = p.trim();
                let p = p.strip_prefix("(int)").unwrap_or(p);
                let (k, v) = p.split_once(' ')?;
                Some((k.to_string(), v.to_string()))
            })
            .collect()
    }

    /// A declared game's lobby: [`HeldOut`](super::super::held_out::HeldOut)'s
    /// two written-out columns.
    fn read_declared(info: &str, players: &[&str]) -> Read {
        Read {
            info: pairs(info.split("; ")),
            seats: players.iter().map(|p| pairs(p.split("; "))).collect(),
        }
    }

    /// A rule lobby on disk: its `GAMEINFO` lines, a seat opening at each
    /// `BEGIN PLAYER`.
    fn read_on_disk(lines: &[String]) -> Read {
        let (mut info, mut seats) = (Vec::new(), Vec::<Vec<&str>>::new());
        for l in lines {
            if l == "BEGIN PLAYER" {
                seats.push(Vec::new());
            } else if let Some(s) = seats.last_mut() {
                s.push(l);
            } else {
                info.push(l.as_str());
            }
        }
        Read {
            info: pairs(info.into_iter()),
            seats: seats.into_iter().map(|s| pairs(s.into_iter())).collect(),
        }
    }

    /// **A game's settings**, one a dimension and value: the map
    /// (`MAP_STYLE`), the ages (`STARTING_TECHNOLOGY`, `ENDING_TECHNOLOGY`),
    /// the difficulty (`DIFFICULTY`), each of [`RULES`], the human's nation
    /// (the seat whose `flags` is 7) and each computer's nation, once a
    /// nation however many seats hold it.
    fn settings(r: &Read) -> BTreeSet<Setting> {
        let mut out = BTreeSet::new();
        let mut put = |dim: &str, v: &str| out.insert((dim.to_string(), v.to_string()));
        for (dim, key) in [
            ("map", "MAP_STYLE"),
            ("start age", "STARTING_TECHNOLOGY"),
            ("end age", "ENDING_TECHNOLOGY"),
            ("difficulty", "DIFFICULTY"),
        ] {
            put(dim, r.info.get(key).map_or("-", String::as_str));
        }
        for key in RULES {
            put(key, r.info.get(key).map_or("-", String::as_str));
        }
        for s in &r.seats {
            let tribe = s.get("tribe").map_or("-", String::as_str);
            let dim = if s.get("flags").is_some_and(|f| f == "7") {
                "human"
            } else {
                "computer"
            };
            put(dim, tribe);
        }
        out
    }

    /// One declared game, as the lister counts it.
    struct Game {
        row: usize,
        huge: bool,
        /// Taken and scored: whether its first parting stood as found.
        parted: Option<bool>,
        settings: BTreeSet<Setting>,
    }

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

    /// **A candidate's settings at the Huge size**: its own lobby's, with
    /// the six nations item 5100's Huge additions seat
    /// ([`ADDED_TRIBES`](super::super::start::by_size::ADDED_TRIBES)) as
    /// computers. A row with three seats of its own takes five of them and
    /// a row with two all six; the sixth, tribe 7, is held by every Huge
    /// game whatever the row, so the lister counts all six.
    fn at_huge(r: &Read) -> BTreeSet<Setting> {
        let mut s = settings(r);
        for t in super::super::start::by_size::ADDED_TRIBES {
            s.insert(("computer".to_string(), t.to_string()));
        }
        s
    }

    /// The count of games holding each setting.
    fn counts<'a>(sets: impl Iterator<Item = &'a BTreeSet<Setting>>) -> BTreeMap<Setting, usize> {
        let mut c = BTreeMap::new();
        for s in sets {
            for x in s {
                *c.entry(x.clone()).or_insert(0) += 1;
            }
        }
        c
    }

    /// **A candidate's key**: its settings' Huge counts ascending, then
    /// their counts over every game ascending, then whether its row is the
    /// row rule's residue 14 (first if it is), then its row. The least key
    /// is the least covered.
    fn key(
        row: usize,
        s: &BTreeSet<Setting>,
        huge: &BTreeMap<Setting, usize>,
        all: &BTreeMap<Setting, usize>,
    ) -> (Vec<usize>, Vec<usize>, bool, usize) {
        let mut h: Vec<usize> = s
            .iter()
            .map(|x| huge.get(x).copied().unwrap_or(0))
            .collect();
        let mut a: Vec<usize> = s.iter().map(|x| all.get(x).copied().unwrap_or(0)).collect();
        h.sort_unstable();
        a.sort_unstable();
        (h, a, row % 20 != 14, row)
    }

    /// **The lister** (item 5317's first act; DECISIONS 196 §4): what the
    /// 248 declared games cover, by setting, and the eight rule lobbies the
    /// thirty-second takes.
    ///
    /// Its print is the table: each setting any game or candidate holds,
    /// with the games that hold it at every size, at the Huge size, and of
    /// those taken how many parted as found; then the candidates in the
    /// order they were chosen, each with its settings no Huge game holds.
    /// The games are [`BATTERIES`]' declared tables, so the count needs no
    /// file; the candidates are the rule lobbies on disk
    /// ([`crate::lobby::rule_lobbies`]) no battery has declared at
    /// `MAP_SIZE` 5, and without the logs the test says so and passes.
    ///
    /// **Not counted: the functions the games' traces enter.** No held-out
    /// take carried a coverage trace (each is `RON_CHECKSUMS` alone,
    /// `docs/RUNS.md`), and a row's first capture at `cover=1` is the
    /// original's first 37 frames of its lobby on the small map, which is
    /// the map's generation and not the game. The lister counts the
    /// lobbies.
    #[test]
    fn the_thirty_second_s_eight_are_the_least_covered_settings() {
        let games = games();
        assert_eq!(games.len(), 8 * BATTERIES.len(), "eight a battery");
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let lobbies = crate::lobby::rule_lobbies(&dir).expect("the rule lobbies");
        assert_eq!(lobbies.len(), crate::lobby::RULE_LOBBIES);

        let played_huge: BTreeSet<usize> = games.iter().filter(|g| g.huge).map(|g| g.row).collect();
        let played: BTreeSet<usize> = games.iter().map(|g| g.row).collect();
        let candidates: Vec<(usize, BTreeSet<Setting>)> = lobbies
            .iter()
            .enumerate()
            .filter(|(row, _)| !played_huge.contains(row))
            .map(|(row, l)| (row, at_huge(&read_on_disk(&l.lines))))
            .collect();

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
        let cand = counts(candidates.iter().map(|(_, s)| s));

        let mut lines = vec![format!(
            "The lister: {} games declared ({} at the Huge size, rows {}), {} rule lobbies, \
             {} never declared, {} candidates not yet at the Huge size",
            games.len(),
            games.iter().filter(|g| g.huge).count(),
            played_huge.len(),
            lobbies.len(),
            lobbies.len() - played.len(),
            candidates.len()
        )];
        lines.push(String::new());
        lines.push(format!(
            "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>10} |",
            "setting", "value", "games", "huge", "parted/taken", "candidates"
        ));
        let keys: BTreeSet<&Setting> = all.keys().chain(cand.keys()).collect();
        let mut by_dim: BTreeMap<&str, Vec<&Setting>> = BTreeMap::new();
        for k in &keys {
            by_dim.entry(k.0.as_str()).or_default().push(k);
        }
        for (dim, ks) in &by_dim {
            // A rule every game and every candidate holds at one value says
            // nothing: it is named once, below the table.
            if ks.len() == 1 && RULES.contains(dim) {
                continue;
            }
            for k in ks {
                let (p, t) = parted.get(*k).copied().unwrap_or((0, 0));
                lines.push(format!(
                    "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>10} |",
                    dim,
                    k.1,
                    all.get(*k).copied().unwrap_or(0),
                    huge.get(*k).copied().unwrap_or(0),
                    format!("{p}/{t}"),
                    cand.get(*k).copied().unwrap_or(0),
                ));
            }
        }
        let fixed: Vec<&str> = by_dim
            .iter()
            .filter(|(d, ks)| ks.len() == 1 && RULES.contains(d))
            .map(|(d, _)| *d)
            .collect();
        lines.push(format!(
            "one value in every game and candidate: {}",
            fixed.join(", ")
        ));

        // The greedy pick: each round the least key, its settings then
        // counted as a Huge game's.
        let (mut huge_now, mut all_now) = (huge.clone(), all.clone());
        let mut left = candidates.clone();
        let mut chosen = Vec::new();
        lines.push(String::new());
        lines.push("The eight, in the order chosen (a setting no Huge game holds, then its count over every game):".into());
        for n in 0..8 {
            let (i, _) = left
                .iter()
                .enumerate()
                .min_by_key(|(_, (row, s))| key(*row, s, &huge_now, &all_now))
                .expect("a candidate");
            let (row, s) = left.remove(i);
            let new: Vec<String> = s
                .iter()
                .filter(|x| huge_now.get(*x).copied().unwrap_or(0) == 0)
                .map(|x| format!("{} {} ({})", x.0, x.1, all_now.get(x).copied().unwrap_or(0)))
                .collect();
            let (h, a, _, _) = key(row, &s, &huge_now, &all_now);
            lines.push(format!(
                "{}. row {row:>3} (residue {:>2}{}): {} | rarest Huge {:?}, every game {:?}",
                n + 1,
                row % 20,
                if played.contains(&row) {
                    ""
                } else {
                    ", never declared"
                },
                if new.is_empty() {
                    "-".to_string()
                } else {
                    new.join(", ")
                },
                &h[..h.len().min(4)],
                &a[..a.len().min(4)],
            ));
            for x in &s {
                *huge_now.entry(x.clone()).or_insert(0) += 1;
                *all_now.entry(x.clone()).or_insert(0) += 1;
            }
            chosen.push(row);
        }
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(
            chosen,
            THIRTY_SECOND_CHOSEN.to_vec(),
            "the eight the lister chooses\n{print}"
        );
        let mut sorted = chosen;
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            THIRTY_SECOND_ROWS.to_vec(),
            "the rows, in row order"
        );
    }
}
