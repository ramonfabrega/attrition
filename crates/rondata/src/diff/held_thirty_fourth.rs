//! **Parity held out, thirty-fourth** (item 5383; DECISIONS 198 §4;
//! `docs/RECGAME.md` §196): a sweep of the setting values no declared game
//! holds, then the lister's eight.
//!
//! The thirty-third's start sweep took every rule lobby no battery had
//! declared at the Huge size to state 254, and found the one start that
//! placed nothing (row 22, map 19) in 40 s a take. Its lobbies were whole
//! lobbies, so a value they never hold was never asked. The thirty-fourth
//! opens on **every value the page offers that no declared game holds**,
//! one lobby a value: the start sweep's row 9 (whole there) on the Huge map
//! with eight seats and that one value set, taken to state 254 with no order
//! but the leader's. Its line is the lobbies whole there, and each parting
//! is an item.
//!
//! The values are those of the lister's dimensions (item 5317's: the map,
//! both ages, the difficulty, each rule key the page offers, the human's
//! nation and a computer's), each over the entries the install's
//! `rules.xml` offers ([`Roster::entries`](crate::lobby::Roster::entries))
//! or its nations. A computer's nation takes the first added seat. A
//! human's nation takes a rule lobby on disk whose human seat holds it: the
//! client sets no human's tribe (its `--seat` adds a computer), so a nation
//! no captured page gives the human is left out and said.

/// **The sweep's values**, in the lister's order (its dimensions as
/// [`super::held_thirty_second`]'s `settings` names them, each value
/// ascending): every value the page offers that none of the 264 games the
/// 33 batteries declare holds, less [`VALUE_LEFT_OUT`]. The setting's
/// `--set` name, or `human`/`computer` for a nation.
pub(crate) const VALUE_SWEEP: [(&str, u8); 148] = [
    ("MAP_STYLE", 0),
    ("MAP_STYLE", 1),
    ("MAP_STYLE", 2),
    ("MAP_STYLE", 3),
    ("MAP_STYLE", 4),
    ("MAP_STYLE", 5),
    ("MAP_STYLE", 19),
    ("STARTING_TECHNOLOGY", 9),
    ("ENDING_TECHNOLOGY", 8),
    ("GAME_SPEED", 0),
    ("GAME_SPEED", 1),
    ("GAME_SPEED", 3),
    ("GAME_SPEED", 4),
    ("GAME_RULES", 2),
    ("GAME_RULES", 3),
    ("GAME_RULES", 4),
    ("GAME_RULES", 5),
    ("GAME_RULES", 6),
    ("GAME_RULES", 7),
    ("GAME_RULES", 8),
    ("GAME_RULES", 9),
    ("GAME_RULES", 11),
    ("STARTING_TOWN", 0),
    ("STARTING_TOWN", 1),
    ("STARTING_TOWN", 3),
    ("STARTING_RESOURCES", 0),
    ("STARTING_RESOURCES", 2),
    ("STARTING_RESOURCES", 3),
    ("STARTING_RESOURCES", 4),
    ("STARTING_RESOURCES", 5),
    ("STARTING_RESOURCES", 6),
    ("STARTING_RESOURCES", 8),
    ("STARTING_RESOURCES", 9),
    ("STARTING_RESOURCES", 10),
    ("STARTING_RESOURCES", 11),
    ("STARTING_RESOURCES", 12),
    ("STARTING_RESOURCES2", 0),
    ("STARTING_RESOURCES2", 2),
    ("STARTING_RESOURCES2", 3),
    ("STARTING_RESOURCES2", 4),
    ("TECH_COST", 0),
    ("TECH_COST", 1),
    ("TECH_COST", 2),
    ("TECH_COST", 4),
    ("TECH_COST", 5),
    ("TECH_COST", 6),
    ("TECH_COST", 7),
    ("TECH_COST", 8),
    ("REVEAL_MAP", 0),
    ("REVEAL_MAP", 2),
    ("POP_LIMIT", 0),
    ("POP_LIMIT", 1),
    ("POP_LIMIT", 2),
    ("POP_LIMIT", 3),
    ("POP_LIMIT", 4),
    ("RUSH_RULES", 1),
    ("RUSH_RULES", 2),
    ("RUSH_RULES", 3),
    ("RUSH_RULES", 4),
    ("RUSH_RULES", 5),
    ("RUSH_RULES", 6),
    ("RUSH_RULES", 7),
    ("RUSH_RULES", 8),
    ("RUSH_RULES", 9),
    ("RUSH_RULES", 11),
    ("RUSH_RULES", 12),
    ("RUSH_RULES", 13),
    ("RUSH_RULES", 14),
    ("CANNON_TIMES", 1),
    ("CANNON_TIMES", 2),
    ("CANNON_TIMES", 3),
    ("CANNON_TIMES", 4),
    ("STARTING_TECHNOLOGY2", 0),
    ("STARTING_TECHNOLOGY2", 2),
    ("STARTING_TECHNOLOGY2", 3),
    ("STARTING_TECHNOLOGY2", 4),
    ("ELIMINATION", 0),
    ("ELIMINATION", 2),
    ("ELIMINATION", 3),
    ("VICTORY", 1),
    ("VICTORY", 2),
    ("VICTORY", 3),
    ("VICTORY", 4),
    ("VICTORY", 5),
    ("VICTORY", 6),
    ("VICTORY", 7),
    ("VICTORY", 8),
    ("VICTORY", 9),
    ("VICTORY", 10),
    ("WONDERWIN", 0),
    ("WONDERWIN", 1),
    ("WONDERWIN", 2),
    ("WONDERWIN", 3),
    ("WONDERWIN", 4),
    ("WONDERWIN", 6),
    ("WONDERWIN", 7),
    ("WONDERWIN", 8),
    ("WONDERWIN", 9),
    ("WONDERWIN", 10),
    ("WONDERWIN", 11),
    ("WONDERWIN", 12),
    ("SCORE_GOAL", 0),
    ("SCORE_GOAL", 1),
    ("SCORE_GOAL", 2),
    ("SCORE_GOAL", 3),
    ("SCORE_GOAL", 5),
    ("SCORE_GOAL", 6),
    ("SCORE_GOAL", 7),
    ("SCORE_GOAL", 8),
    ("SCORE_GOAL", 9),
    ("SCORE_GOAL", 10),
    ("SCORE_GOAL", 11),
    ("POPWIN", 0),
    ("POPWIN", 1),
    ("POPWIN", 2),
    ("POPWIN", 3),
    ("POPWIN", 4),
    ("POPWIN", 5),
    ("POPWIN", 6),
    ("POPWIN", 7),
    ("POPWIN", 9),
    ("POPWIN", 10),
    ("POPWIN", 11),
    ("POPWIN", 12),
    ("TIME_LIMIT", 0),
    ("TIME_LIMIT", 2),
    ("TIME_LIMIT", 3),
    ("TIME_LIMIT", 4),
    ("TIME_LIMIT", 5),
    ("TIME_LIMIT", 6),
    ("TIME_LIMIT", 7),
    ("TIME_LIMIT", 8),
    ("CHAIRS", 0),
    ("CHAIRS", 1),
    ("CHAIRS", 2),
    ("CHAIRS", 4),
    ("CHAIRS", 5),
    ("CHAIRS", 6),
    ("CHAIRS", 7),
    ("ECONWIN", 0),
    ("ECONWIN", 1),
    ("ECONWIN", 3),
    ("ECONWIN", 4),
    ("ECONWIN", 5),
    ("ECONWIN", 6),
    ("ECONWIN", 7),
    ("ECONWIN", 8),
    ("computer", 4),
];

/// **The values the sweep leaves out, each with its reason**: `GAME_RULES`
/// 10 (Scenario) stalls the original before frame 0 (the night survey's
/// s029 and s114, `tools/survey.py`'s `STALLS`), and a human's nation no
/// rule lobby on disk seats as the human.
pub(crate) const VALUE_LEFT_OUT: [(&str, u8, &str); 23] = [
    ("GAME_RULES", 10, "stalls the original before frame 0"),
    ("human", 0, "no rule lobby on disk seats it as the human"),
    ("human", 1, "no rule lobby on disk seats it as the human"),
    ("human", 2, "no rule lobby on disk seats it as the human"),
    ("human", 3, "no rule lobby on disk seats it as the human"),
    ("human", 5, "no rule lobby on disk seats it as the human"),
    ("human", 6, "no rule lobby on disk seats it as the human"),
    ("human", 7, "no rule lobby on disk seats it as the human"),
    ("human", 8, "no rule lobby on disk seats it as the human"),
    ("human", 9, "no rule lobby on disk seats it as the human"),
    ("human", 10, "no rule lobby on disk seats it as the human"),
    ("human", 12, "no rule lobby on disk seats it as the human"),
    ("human", 13, "no rule lobby on disk seats it as the human"),
    ("human", 14, "no rule lobby on disk seats it as the human"),
    ("human", 15, "no rule lobby on disk seats it as the human"),
    ("human", 16, "no rule lobby on disk seats it as the human"),
    ("human", 17, "no rule lobby on disk seats it as the human"),
    ("human", 18, "no rule lobby on disk seats it as the human"),
    ("human", 19, "no rule lobby on disk seats it as the human"),
    ("human", 20, "no rule lobby on disk seats it as the human"),
    ("human", 21, "no rule lobby on disk seats it as the human"),
    ("human", 22, "no rule lobby on disk seats it as the human"),
    ("human", 23, "no rule lobby on disk seats it as the human"),
];

/// **The base page**: the start sweep's row 9 (`gamelog-run1012`, Great
/// Lakes, Dutch, `DIFFICULTY` 4), whole through state 254 (run2542).
pub(crate) const VALUE_BASE_ROW: usize = 9;

/// **The sweep's files close on state 254**, as the start sweep's.
#[cfg(test)]
pub(crate) const VALUE_LAST: i32 = 254;

/// **The sweep's first run**: value `k` is taken as run
/// `value_run(k)` (runs 2603 on are item 5383's, granted by the driver).
#[cfg(test)]
pub(crate) const VALUE_RUN0: usize = 2603;

/// **A value retaken under another run** (`(k, run)`).
#[cfg(test)]
pub(crate) const VALUE_RETAKEN: [(usize, usize); 0] = [];

/// Value `k`'s run.
#[cfg(test)]
pub(crate) fn value_run(k: usize) -> usize {
    VALUE_RETAKEN
        .iter()
        .find(|(v, _)| *v == k)
        .map_or(VALUE_RUN0 + k, |(_, run)| *run)
}

/// **Each value's score as found**, row for row with [`VALUE_SWEEP`]: the
/// lines that part, each with its first parting state, `whole` through
/// state 254, or `draft refused: <words>` where our client refused the
/// lobby; `None` where the value has no take.
#[cfg(test)]
pub(crate) const VALUE_FOUND: [Option<&str>; 148] = [
    None, // 000: MAP_STYLE 0
    None, // 001: MAP_STYLE 1
    None, // 002: MAP_STYLE 2
    None, // 003: MAP_STYLE 3
    None, // 004: MAP_STYLE 4
    None, // 005: MAP_STYLE 5
    None, // 006: MAP_STYLE 19
    None, // 007: STARTING_TECHNOLOGY 9
    // 008: ENDING_TECHNOLOGY 8, Early Info Age
    Some(
        "draft refused: ENDING_TECHNOLOGY's Early Info Age is flags bit 31, which the page does not hold",
    ),
    None, // 009: GAME_SPEED 0
    None, // 010: GAME_SPEED 1
    None, // 011: GAME_SPEED 3
    None, // 012: GAME_SPEED 4
    None, // 013: GAME_RULES 2
    None, // 014: GAME_RULES 3
    None, // 015: GAME_RULES 4
    None, // 016: GAME_RULES 5
    None, // 017: GAME_RULES 6
    None, // 018: GAME_RULES 7
    None, // 019: GAME_RULES 8
    None, // 020: GAME_RULES 9
    None, // 021: GAME_RULES 11
    None, // 022: STARTING_TOWN 0
    None, // 023: STARTING_TOWN 1
    None, // 024: STARTING_TOWN 3
    None, // 025: STARTING_RESOURCES 0
    None, // 026: STARTING_RESOURCES 2
    None, // 027: STARTING_RESOURCES 3
    None, // 028: STARTING_RESOURCES 4
    None, // 029: STARTING_RESOURCES 5
    None, // 030: STARTING_RESOURCES 6
    None, // 031: STARTING_RESOURCES 8
    None, // 032: STARTING_RESOURCES 9
    None, // 033: STARTING_RESOURCES 10
    None, // 034: STARTING_RESOURCES 11
    None, // 035: STARTING_RESOURCES 12
    None, // 036: STARTING_RESOURCES2 0
    None, // 037: STARTING_RESOURCES2 2
    None, // 038: STARTING_RESOURCES2 3
    None, // 039: STARTING_RESOURCES2 4
    None, // 040: TECH_COST 0
    None, // 041: TECH_COST 1
    None, // 042: TECH_COST 2
    None, // 043: TECH_COST 4
    None, // 044: TECH_COST 5
    None, // 045: TECH_COST 6
    None, // 046: TECH_COST 7
    None, // 047: TECH_COST 8
    None, // 048: REVEAL_MAP 0
    None, // 049: REVEAL_MAP 2
    None, // 050: POP_LIMIT 0
    None, // 051: POP_LIMIT 1
    None, // 052: POP_LIMIT 2
    None, // 053: POP_LIMIT 3
    None, // 054: POP_LIMIT 4
    None, // 055: RUSH_RULES 1
    None, // 056: RUSH_RULES 2
    None, // 057: RUSH_RULES 3
    None, // 058: RUSH_RULES 4
    None, // 059: RUSH_RULES 5
    None, // 060: RUSH_RULES 6
    None, // 061: RUSH_RULES 7
    None, // 062: RUSH_RULES 8
    None, // 063: RUSH_RULES 9
    None, // 064: RUSH_RULES 11
    None, // 065: RUSH_RULES 12
    None, // 066: RUSH_RULES 13
    None, // 067: RUSH_RULES 14
    None, // 068: CANNON_TIMES 1
    None, // 069: CANNON_TIMES 2
    None, // 070: CANNON_TIMES 3
    None, // 071: CANNON_TIMES 4
    None, // 072: STARTING_TECHNOLOGY2 0
    None, // 073: STARTING_TECHNOLOGY2 2
    None, // 074: STARTING_TECHNOLOGY2 3
    None, // 075: STARTING_TECHNOLOGY2 4
    None, // 076: ELIMINATION 0
    None, // 077: ELIMINATION 2
    None, // 078: ELIMINATION 3
    None, // 079: VICTORY 1
    None, // 080: VICTORY 2
    None, // 081: VICTORY 3
    None, // 082: VICTORY 4
    None, // 083: VICTORY 5
    None, // 084: VICTORY 6
    None, // 085: VICTORY 7
    None, // 086: VICTORY 8
    None, // 087: VICTORY 9
    None, // 088: VICTORY 10
    None, // 089: WONDERWIN 0
    None, // 090: WONDERWIN 1
    None, // 091: WONDERWIN 2
    None, // 092: WONDERWIN 3
    None, // 093: WONDERWIN 4
    None, // 094: WONDERWIN 6
    None, // 095: WONDERWIN 7
    None, // 096: WONDERWIN 8
    None, // 097: WONDERWIN 9
    None, // 098: WONDERWIN 10
    None, // 099: WONDERWIN 11
    None, // 100: WONDERWIN 12
    None, // 101: SCORE_GOAL 0
    None, // 102: SCORE_GOAL 1
    None, // 103: SCORE_GOAL 2
    None, // 104: SCORE_GOAL 3
    None, // 105: SCORE_GOAL 5
    None, // 106: SCORE_GOAL 6
    None, // 107: SCORE_GOAL 7
    None, // 108: SCORE_GOAL 8
    None, // 109: SCORE_GOAL 9
    None, // 110: SCORE_GOAL 10
    None, // 111: SCORE_GOAL 11
    None, // 112: POPWIN 0
    None, // 113: POPWIN 1
    None, // 114: POPWIN 2
    None, // 115: POPWIN 3
    None, // 116: POPWIN 4
    None, // 117: POPWIN 5
    None, // 118: POPWIN 6
    None, // 119: POPWIN 7
    None, // 120: POPWIN 9
    None, // 121: POPWIN 10
    None, // 122: POPWIN 11
    None, // 123: POPWIN 12
    None, // 124: TIME_LIMIT 0
    None, // 125: TIME_LIMIT 2
    None, // 126: TIME_LIMIT 3
    None, // 127: TIME_LIMIT 4
    None, // 128: TIME_LIMIT 5
    None, // 129: TIME_LIMIT 6
    None, // 130: TIME_LIMIT 7
    None, // 131: TIME_LIMIT 8
    None, // 132: CHAIRS 0
    None, // 133: CHAIRS 1
    None, // 134: CHAIRS 2
    None, // 135: CHAIRS 4
    None, // 136: CHAIRS 5
    None, // 137: CHAIRS 6
    None, // 138: CHAIRS 7
    None, // 139: ECONWIN 0
    None, // 140: ECONWIN 1
    None, // 141: ECONWIN 3
    None, // 142: ECONWIN 4
    None, // 143: ECONWIN 5
    None, // 144: ECONWIN 6
    None, // 145: ECONWIN 7
    None, // 146: ECONWIN 8
    None, // 147: computer 4
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_thirty_second::THIRTY_SECOND_EIGHTS;
    use crate::diff::held_thirty_second::tests::{
        RULES, Setting, counts, read_declared, read_on_disk, settings,
    };
    use std::collections::BTreeSet;

    /// The lister's dimensions with a `--set` name: its own four, then
    /// [`RULES`].
    fn dims() -> Vec<(&'static str, &'static str)> {
        let mut out = vec![
            ("map", "MAP_STYLE"),
            ("start age", "STARTING_TECHNOLOGY"),
            ("end age", "ENDING_TECHNOLOGY"),
            ("difficulty", "DIFFICULTY"),
        ];
        out.extend(RULES.iter().map(|k| (*k, *k)));
        out
    }

    /// A row's seats as its lobby stands, before the Huge additions.
    fn own_seats(d: &Desk, row: usize) -> usize {
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[row].block).expect("the row's block");
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster).expect("the row's events");
        }
        c.seats.len()
    }

    /// The added seats' `--seat` arguments on row `row`'s page, the
    /// thirty-third's sweep's: the thirty-second's six, less one a seat of
    /// the row's own past two; `first` replaces the first added nation.
    fn seat_args(d: &Desk, row: usize, first: Option<u8>) -> Vec<String> {
        let own = own_seats(d, row);
        THIRTY_SECOND_EIGHTS
            .tribes
            .iter()
            .skip(own.saturating_sub(2))
            .enumerate()
            .map(|(i, t)| match (i, first) {
                (0, Some(f)) => format!("--seat {f}"),
                _ => format!("--seat {t}"),
            })
            .collect()
    }

    /// The human's nation on row `row`'s page (the seat whose `flags` is 7).
    fn human_of(d: &Desk, row: usize) -> Option<String> {
        read_on_disk(&d.lobbies[row].lines)
            .seats
            .iter()
            .find(|s| s.get("flags").is_some_and(|f| f == "7"))
            .and_then(|s| s.get("tribe").cloned())
    }

    /// **The lister** (item 5383's first act; DECISIONS 198 §4): every value
    /// the page offers on each of the lister's dimensions, counted over the
    /// 264 games the 33 batteries declare; those no game holds are the
    /// sweep. Each value's line is its page and its client arguments
    /// (`VALUE <k> <capture> <args>`), the print `drafts.sh` reads.
    #[test]
    fn the_thirty_fourth_s_sweep_is_every_value_no_game_holds() {
        let mut games: Vec<BTreeSet<Setting>> = Vec::new();
        for b in BATTERIES {
            for h in b.table {
                games.push(settings(&read_declared(h.info, h.players)));
            }
        }
        assert_eq!(BATTERIES.len(), 33, "the thirty-three declared batteries");
        assert_eq!(games.len(), 264, "eight a battery");
        let all = counts(games.iter());
        let Some(d) = desk() else { return };
        let base = &d.lobbies[VALUE_BASE_ROW].captures[0];

        let mut values: Vec<(String, u8)> = Vec::new();
        let mut left: Vec<(String, u8, String)> = Vec::new();
        let mut lines = vec![format!(
            "The value lister: {} games declared over {} batteries; the base page row {} ({base})",
            games.len(),
            BATTERIES.len(),
            VALUE_BASE_ROW
        )];
        let mut drafts = Vec::new();
        // A block's byte is the entry's index on every row but the end
        // age's, whose byte is the index plus one (`Choices::entry`): its
        // bytes are 1 to the entries' count, and its `--set` the byte less one.
        let unheld = |dim: &str, n: usize| -> Vec<u8> {
            let lo = usize::from(dim == "end age");
            (lo..n + lo)
                .filter(|v| {
                    all.get(&(dim.to_string(), v.to_string()))
                        .copied()
                        .unwrap_or(0)
                        == 0
                })
                .map(|v| u8::try_from(v).expect("an entry"))
                .collect()
        };
        for (dim, key) in dims() {
            let Some(setting) = crate::lobby::SETTINGS.iter().position(|k| *k == key) else {
                continue;
            };
            let n = d.roster.entries(setting);
            if n == 0 {
                lines.push(format!("{dim}: the page offers no entry"));
                continue;
            }
            let none = unheld(dim, n);
            lines.push(format!(
                "{dim} ({key}, {n} entries): no game holds {none:?}"
            ));
            for v in none {
                if key == "GAME_RULES" && v == 10 {
                    left.push((key.into(), v, "stalls the original before frame 0".into()));
                    continue;
                }
                // The value first: a `GAME_RULES` preset rewrites the
                // page's later rows, and the Huge size must stand after it.
                let entry = if key == "ENDING_TECHNOLOGY" { v - 1 } else { v };
                let mut args = vec![
                    format!("--set {key}={entry}"),
                    "--set MAP_SIZE=5".to_string(),
                ];
                args.extend(seat_args(&d, VALUE_BASE_ROW, None));
                drafts.push(format!(
                    "VALUE {:03} {base} {}",
                    values.len(),
                    args.join(" ")
                ));
                values.push((key.into(), v));
            }
        }
        let nations = d.roster.nations.len();
        for v in unheld("computer", nations) {
            let mut args = vec!["--set MAP_SIZE=5".to_string()];
            args.extend(seat_args(&d, VALUE_BASE_ROW, Some(v)));
            drafts.push(format!(
                "VALUE {:03} {base} {}",
                values.len(),
                args.join(" ")
            ));
            values.push(("computer".into(), v));
        }
        lines.push(format!(
            "computer ({nations} nations): no game holds {:?}",
            unheld("computer", nations)
        ));
        let humans = unheld("human", nations);
        lines.push(format!(
            "human ({nations} nations): no game holds {humans:?}"
        ));
        for v in humans {
            let page = (0..d.lobbies.len()).find(|&r| human_of(&d, r) == Some(v.to_string()));
            let Some(row) = page else {
                left.push((
                    "human".into(),
                    v,
                    "no rule lobby on disk seats it as the human".into(),
                ));
                continue;
            };
            let mut args = vec!["--set MAP_SIZE=5".to_string()];
            args.extend(seat_args(&d, row, None));
            drafts.push(format!(
                "VALUE {:03} {} {}",
                values.len(),
                d.lobbies[row].captures[0],
                args.join(" ")
            ));
            values.push(("human".into(), v));
        }
        lines.push(format!(
            "{} values swept, {} left out",
            values.len(),
            left.len()
        ));
        lines.extend(drafts);
        let print = lines.join("\n");
        println!("{print}");
        let want: Vec<(String, u8)> = VALUE_SWEEP
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        let want_left: Vec<(String, u8, String)> = VALUE_LEFT_OUT
            .iter()
            .map(|(k, v, w)| (k.to_string(), *v, w.to_string()))
            .collect();
        if std::env::var_os("RON_VALUE_PRINT").is_some() {
            println!("VALUES {values:?}\nLEFT {left:?}");
        }
        assert_eq!(values, want, "the sweep's values\n{print}");
        assert_eq!(left, want_left, "the values left out\n{print}");
    }

    /// Value `k`'s sweep file's name under `~/ron-golden/recordings`.
    fn file_name(k: usize) -> String {
        format!("item5383-v{k:03}-start{VALUE_LAST}.rcx")
    }

    /// **The sweep's files are minted** from the client's idle drafts
    /// (opt-in by `RON_SWEEP_DRAFTS=<dir>` and `RON_SWEEP_OUT=<dir>`; a
    /// draft is `v<NNN>.rcx`, the lister's line): each keeps the draft's
    /// start and its frame-0 leader package, and closes on [`VALUE_LAST`]
    /// with no order between.
    #[test]
    fn the_value_sweep_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SWEEP_DRAFTS"),
            std::env::var_os("RON_SWEEP_OUT"),
        ) else {
            eprintln!("skipping: RON_SWEEP_DRAFTS and RON_SWEEP_OUT name nothing");
            return;
        };
        for k in 0..VALUE_SWEEP.len() {
            let draft = std::path::Path::new(&drafts).join(format!("v{k:03}.rcx"));
            if !draft.is_file() {
                eprintln!("value {k}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &[], VALUE_LAST).expect("the mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **Each value's file carries its value**: the Huge size and eight
    /// seats, the swept row at its value (a computer's nation on an active
    /// seat), and every other row of the page at the base file's value
    /// (value 0's), but under a `GAME_RULES` preset, which rewrites the
    /// rows after it. A page that dropped a `--set` would sweep the base
    /// again under the value's name.
    #[test]
    fn the_value_sweep_s_files_carry_their_value() {
        let at = |name: &str| {
            crate::lobby::SETTINGS
                .iter()
                .position(|s| *s == name)
                .unwrap()
        };
        let read = |k: usize| {
            let (rcx, _) = value_paths(k);
            rcx.map(|p| crate::recgame::read(&p.to_string_lossy()).expect("the file"))
        };
        let Some(base) = read(0) else {
            eprintln!("skipping: no {}", file_name(0));
            return;
        };
        let (style, size) = (at("MAP_STYLE"), at("MAP_SIZE"));
        let mut wrong = Vec::new();
        for (k, (key, v)) in VALUE_SWEEP.iter().enumerate() {
            let Some(rec) = read(k) else {
                eprintln!("skipping: no {}", file_name(k));
                continue;
            };
            if (
                rec.options[size],
                rec.options[crate::recgame::PLAYERS_OPTION],
            ) != (5, 7)
            {
                wrong.push(format!("value {k}: not the Huge map with eight seats"));
            }
            let swept = match *key {
                "computer" | "human" => {
                    if !rec
                        .slots
                        .iter()
                        .any(|s| s.active() && i32::from(s.tribe) == i32::from(*v))
                    {
                        wrong.push(format!("value {k}: no seat of nation {v}"));
                    }
                    None
                }
                _ => {
                    let s = at(key);
                    if i32::from(rec.options[s]) != i32::from(*v) {
                        wrong.push(format!(
                            "value {k}: {key} reads {}, not {v}",
                            rec.options[s]
                        ));
                    }
                    Some(s)
                }
            };
            if *key == "GAME_RULES" {
                continue;
            }
            for s in 0..crate::lobby::SETTINGS.len().min(rec.options.len()) {
                // Value 0 is map 0: the base's map is not the base page's,
                // and each map value is held by its own check above.
                let want = base.options[s];
                if Some(s) != swept && s != style && rec.options[s] != want {
                    wrong.push(format!(
                        "value {k} ({key} {v}): {} reads {}, the base {want}",
                        crate::lobby::SETTINGS[s],
                        rec.options[s]
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Where value `k`'s file and take sit.
    fn value_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let rcx = crate::testenv::experiment(&home.join("ron-golden/recordings"), &file_name(k));
        let run = home.join(format!("ron-golden/run{}", value_run(k)));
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

    /// A score as [`VALUE_FOUND`] writes it.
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

    /// **The value sweep scores as found**: each taken value's file against
    /// its run's take, every state to [`VALUE_LAST`], by
    /// `checksum::playback`'s twelve lines. A take with no pin is red and
    /// prints the pin; a value with no take or file skips and says so; a
    /// value pinned `draft refused` is never scored. `RON_SWEEP_VALUES=<k,k>`
    /// scores those alone.
    #[test]
    fn the_value_sweep_scores_as_found() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let only: Option<Vec<usize>> = std::env::var("RON_SWEEP_VALUES")
            .ok()
            .map(|v| v.split(',').filter_map(|r| r.trim().parse().ok()).collect());
        let mut wrong = Vec::new();
        for (k, (key, v)) in VALUE_SWEEP.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&k)) {
                continue;
            }
            if VALUE_FOUND[k].is_some_and(|f| f.starts_with("draft refused")) {
                continue;
            }
            let (Some(rcx), Some(take)) = value_paths(k) else {
                eprintln!(
                    "skipping: value {k} ({key} {v}) has no file or no run{} take",
                    value_run(k)
                );
                continue;
            };
            let score = match crate::checksum::playback::compare_until(
                inst.root(),
                &rcx,
                &take,
                Some(VALUE_LAST),
            ) {
                Ok(s) => s,
                Err(e) => {
                    wrong.push(format!("value {k} run{}: not scored: {e}", value_run(k)));
                    continue;
                }
            };
            let got = found(&score);
            eprintln!(
                "VALUE {k} {key} {v} run{}: states {} {got}",
                value_run(k),
                score.states
            );
            if score.states != (VALUE_LAST + 1) as u32 {
                wrong.push(format!("value {k}: {} states, not 255", score.states));
            }
            if VALUE_FOUND[k] != Some(got.as_str()) {
                wrong.push(format!(
                    "value {k} ({key} {v}): VALUE_FOUND[{k}] = Some({got:?}), pinned {:?}",
                    VALUE_FOUND[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The sweep's line, from its pins alone**: the lobbies whole through
    /// state 254 of those taken; a refused draft is no take.
    #[test]
    fn the_value_sweep_line_reads_as_pinned() {
        let taken = VALUE_FOUND
            .iter()
            .flatten()
            .filter(|f| !f.starts_with("draft refused"))
            .count();
        let whole = VALUE_FOUND
            .iter()
            .flatten()
            .filter(|f| **f == "whole")
            .count();
        let refused = VALUE_FOUND
            .iter()
            .flatten()
            .filter(|f| f.starts_with("draft refused"))
            .count();
        eprintln!(
            "Value sweep: {whole} of {taken} lobbies whole to state {VALUE_LAST} · {taken} of {} \
             taken, {refused} refused by our draft, {} left out",
            VALUE_SWEEP.len(),
            VALUE_LEFT_OUT.len()
        );
        assert_eq!(VALUE_FOUND.len(), VALUE_SWEEP.len());
        assert!(whole <= taken && taken + refused <= VALUE_SWEEP.len());
    }
}
