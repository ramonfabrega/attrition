//! **The standard rules' reset**: the head of
//! `Game::init_rules_and_teams@00589bb0` (item 5386, `docs/START.md` §9).
//!
//! When `game_rules` is 0 the function rewrites settings 9 to 29, all but
//! 15 (`CANNON_TIMES`), to `GameInfo::default_setting@005d7200`'s answers,
//! then sets `wonderwin` from the team style: 6 under styles 4, 7 and 10,
//! 7 under 5, 8 under 6, else 5. It runs before the function's first draw,
//! so a page that asks a random age, a "Random" resources row or a spread
//! under the standard rules draws nothing for them. (A game whose
//! `semaphore[1] & 2` is set keeps settings 5 and 12 as well; that bit is
//! not a lobby field, and this is the other arm.)
//!
//! Held by the survey's ten takes of a `GAME_RULES 0` page (2026-12-18):
//! the `GAMEINFO` the original prints after the start, all thirty settings
//! of each.

use super::SETTINGS;

/// `GameInfo::default_setting`'s answer for each of the thirty settings,
/// in [`SETTINGS`]' order (the emulated original's, item 2644).
pub const DEFAULT_SETTING: [i64; 30] = [
    1, 14, 2, 1, 0, 2, 0, 0, 2, 1, 1, 3, 1, 5, 0, 0, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0,
];

const TEAM_STYLE: usize = 0;
const GAME_RULES: usize = 6;
const CANNON_TIMES: usize = 15;
const WONDERWIN: usize = 21;

/// The settings as the game holds them once the head of
/// `init_rules_and_teams` has run. Any rules but the standard are left.
pub fn after_rules(settings: [i64; 30]) -> [i64; 30] {
    let mut s = settings;
    if s[GAME_RULES] != 0 {
        return s;
    }
    for k in 9..30 {
        if k != CANNON_TIMES {
            s[k] = DEFAULT_SETTING[k];
        }
    }
    s[WONDERWIN] = match s[TEAM_STYLE] {
        4 | 7 | 10 => 6,
        5 => 7,
        6 => 8,
        _ => 5,
    };
    s
}

/// [`after_rules`] over a `GAMEINFO` block's keyed fields: the block with
/// its settings rewritten, or `None` when the rules are not the standard
/// (or are not named) and nothing moves. A setting the block does not name
/// reads as its default.
pub fn reset_info(info: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
    let read = |key: &str| -> Option<i64> {
        info.iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    if read(SETTINGS[GAME_RULES]) != Some(0) {
        return None;
    }
    let mut page = DEFAULT_SETTING;
    for (k, name) in SETTINGS.iter().enumerate() {
        if let Some(v) = read(name) {
            page[k] = v;
        }
    }
    let held = after_rules(page);
    let mut out: Vec<(String, String)> = info
        .iter()
        .map(|(k, v)| match SETTINGS.iter().position(|name| name == k) {
            Some(i) if held[i] != page[i] => (k.to_string(), held[i].to_string()),
            _ => (k.to_string(), v.to_string()),
        })
        .collect();
    for (i, name) in SETTINGS.iter().enumerate() {
        if held[i] != page[i] && !info.iter().any(|(k, _)| k == name) {
            out.push((name.to_string(), held[i].to_string()));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One take of a `GAME_RULES 0` page: its id, the page's thirty
    /// settings, and the thirty the original's `GAMEINFO` prints after the
    /// start.
    type Take = (&'static str, [i64; 30], [i64; 30]);

    #[rustfmt::skip]
    const TAKES: [Take; 10] = [
        (
            "s023",
            [6, 7, 0, 4, 0, 3, 0, 1, 3, 10, 4, 4, 0, 5, 3, 0, 2, 0, 2, 0, 2, 5, 0, 8, 6, 4, 5, 0, 0, 0],
            [6, 7, 0, 4, 0, 3, 0, 1, 3, 1, 1, 3, 1, 5, 0, 0, 0, 1, 7, 1, 0, 8, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s053",
            [9, 18, 3, 2, 0, 4, 0, 3, 2, 1, 0, 7, 3, 0, 2, 2, 2, 0, 0, 2, 0, 7, 4, 6, 1, 7, 4, 0, 0, 0],
            [9, 18, 3, 2, 0, 4, 0, 3, 2, 1, 1, 3, 1, 5, 0, 2, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s089",
            [13, 19, 6, 5, 0, 2, 0, 4, 0, 2, 1, 4, 0, 4, 1, 2, 7, 0, 7, 2, 1, 7, 11, 5, 3, 0, 4, 0, 0, 0],
            [13, 19, 6, 5, 0, 2, 0, 4, 0, 1, 1, 3, 1, 5, 0, 2, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s118",
            [5, 7, 1, 4, 0, 3, 0, 0, 0, 1, 1, 4, 3, 4, 9, 4, 7, 2, 4, 3, 8, 9, 4, 0, 0, 7, 6, 0, 0, 0],
            [5, 7, 1, 4, 0, 3, 0, 0, 0, 1, 1, 3, 1, 5, 0, 4, 0, 1, 7, 1, 0, 7, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s139",
            [10, 15, 4, 5, 0, 2, 0, 2, 2, 9, 4, 0, 1, 1, 8, 2, 3, 1, 6, 2, 4, 10, 11, 12, 3, 7, 4, 0, 0, 0],
            [10, 15, 4, 5, 0, 2, 0, 2, 2, 1, 1, 3, 1, 5, 0, 2, 0, 1, 7, 1, 0, 6, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s167",
            [4, 19, 2, 3, 0, 1, 0, 1, 1, 0, 1, 0, 2, 3, 13, 4, 3, 4, 6, 3, 2, 1, 6, 3, 2, 2, 6, 0, 0, 0],
            [4, 19, 2, 3, 0, 1, 0, 1, 1, 1, 1, 3, 1, 5, 0, 4, 0, 1, 7, 1, 0, 6, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s181",
            [1, 3, 4, 5, 0, 0, 0, 5, 1, 12, 4, 2, 0, 0, 2, 0, 5, 2, 7, 0, 4, 2, 10, 2, 7, 2, 0, 0, 0, 0],
            [1, 3, 4, 5, 0, 0, 0, 5, 1, 1, 1, 3, 1, 5, 0, 0, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s220",
            [12, 2, 6, 3, 0, 3, 0, 4, 2, 6, 1, 3, 1, 2, 10, 3, 5, 1, 5, 0, 3, 3, 10, 4, 8, 2, 6, 0, 0, 0],
            [12, 2, 6, 3, 0, 3, 0, 4, 2, 1, 1, 3, 1, 5, 0, 3, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s256",
            [5, 21, 0, 7, 0, 0, 0, 3, 0, 11, 0, 7, 2, 4, 11, 0, 2, 3, 3, 1, 1, 8, 0, 9, 1, 7, 3, 0, 0, 0],
            [5, 21, 0, 7, 0, 0, 0, 3, 0, 1, 1, 3, 1, 5, 0, 0, 0, 1, 7, 1, 0, 7, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
        (
            "s403",
            [3, 13, 1, 6, 0, 0, 0, 5, 3, 6, 1, 2, 0, 4, 8, 2, 0, 1, 2, 0, 0, 5, 1, 11, 4, 7, 1, 0, 0, 0],
            [3, 13, 1, 6, 0, 0, 0, 5, 3, 1, 1, 3, 1, 5, 0, 2, 0, 1, 7, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0],
        ),
    ];

    /// The original's printed settings, take by take, all thirty.
    #[test]
    fn every_take_of_the_standard_rules_prints_the_reset_page() {
        for (id, page, printed) in TAKES {
            assert_eq!(page[GAME_RULES], 0, "{id}");
            let held = after_rules(page);
            for k in 0..30 {
                assert_eq!(held[k], printed[k], "{id}: {}", SETTINGS[k]);
            }
        }
        // The table holds what the rule turns on: a page whose cannon
        // times are not the default's and are kept, and each wonder arm.
        assert!(
            TAKES
                .iter()
                .any(|t| t.1[CANNON_TIMES] != DEFAULT_SETTING[CANNON_TIMES])
        );
        for wonder in [5, 6, 7, 8] {
            assert!(TAKES.iter().any(|t| t.2[WONDERWIN] == wonder), "{wonder}");
        }
    }

    /// Any other rules leave the page as it is.
    #[test]
    fn rules_that_are_not_the_standard_keep_the_page() {
        let mut page = TAKES[0].1;
        for rules in 1..12 {
            page[GAME_RULES] = rules;
            assert_eq!(after_rules(page), page);
        }
    }

    /// The keyed form rewrites the settings in place, keeps every other
    /// field, and says nothing moved under other rules.
    #[test]
    fn the_keyed_block_is_rewritten_in_place() {
        let (_, page, printed) = TAKES[1];
        let mut info: Vec<(String, String)> = vec![("(int)seed".into(), "12345".into())];
        for (k, name) in SETTINGS.iter().enumerate() {
            info.push((name.to_string(), page[k].to_string()));
        }
        let refs: Vec<(&str, &str)> = info.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let out = reset_info(&refs).expect("the standard rules");
        assert_eq!(out.len(), info.len());
        assert_eq!(out[0], ("(int)seed".to_string(), "12345".to_string()));
        for (k, name) in SETTINGS.iter().enumerate() {
            assert_eq!(out[k + 1], (name.to_string(), printed[k].to_string()));
        }
        let mut other = info.clone();
        other[GAME_RULES + 1].1 = "1".into();
        let refs: Vec<(&str, &str)> = other
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert!(reset_info(&refs).is_none());
    }
}
