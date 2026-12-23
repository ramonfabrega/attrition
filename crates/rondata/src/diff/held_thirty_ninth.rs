//! **Parity held out, thirty-ninth: the human who gives every order, on
//! eight declared lobbies** (item 5531; `docs/RECGAME.md` §223).
//!
//! The rule is [`held_orders`](super::held_orders)' whole, 24 kinds, which was
//! read on one draft's lobby alone. Each lobby here is the sweep's base page
//! on the Huge map with eight seats, moved to a `TEAM_STYLE` that lets a
//! person change sides (0, 8 or 11), with a map, an age and teams of its own.
//! The three styles are one game in ours, so 8 and 11 differ from 0 by the
//! row's map, age and teams alone: what they part in the original is the
//! takes' to say.
//!
//! **Declared with its mint** (DECISIONS 197 §4): lobby `k` is row
//! [`ORDER_ROW0`]` + k`, run `run2890` plus `k`, each reserved until the pass
//! takes it (DECISIONS 210 §4). Each file is played back in ours to
//! [`THIRTY_NINTH_PREDICTED`], and each kind by the arm it enters
//! ([`THIRTY_NINTH_ARMS`]).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
use super::held_thirty_eighth::PAGE_ROW0;

/// One lobby: what it moves off the recipe (the sweep's base row, the Huge
/// map, eight seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OrderPage {
    /// Each a dropdown's entry, as the client's `--set` takes it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order.
    pub(crate) teams: &'static [i32],
}

/// **The lobbies chosen.** Three ages with an Airbase in reach, three seas
/// (`sea_map` 3: rows 2025, 2029 and 2031), each start with an ally and
/// nobody at war. Each walked by the rule in ours before the mint.
pub(crate) const THIRTY_NINTH_PAGES: [OrderPage; 8] = [
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 14),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 18),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 9),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 12),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 0, 0, 1, 1, 0],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 2),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 22),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 3),
        ],
        teams: &[0, 1, 0, 1, 0, 1, 0, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 16),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 0, 1, 1, 0, 0, 1, 1],
    },
];

/// **A lobby's row is `ORDER_ROW0 + k`**, `k` its place in
/// [`THIRTY_NINTH_PAGES`]: the eight after the thirty-eighth's block at
/// [`PAGE_ROW0`]. The row names a game's file (`item5531-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const ORDER_ROW0: usize = PAGE_ROW0 + 8;

/// **The thirty-ninth's rows**: [`ORDER_ROW0`] plus each lobby's place.
pub(crate) const THIRTY_NINTH_ROWS: [usize; 8] = [2024, 2025, 2026, 2027, 2028, 2029, 2030, 2031];

/// The thirty-ninth battery's label.
pub(crate) const THIRTY_NINTH_LABEL: &str = "Parity held out, thirty-ninth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90, and
/// the New World's own, 100 by 100.
const THIRTY_NINTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 100];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`, 3 on a sea.
const THIRTY_NINTH_SIDES: [(&str, i32); 8] = [
    ("apppppp", 1),
    ("pappppp", 3),
    ("aaapppp", 0),
    ("ppaappa", 1),
    ("apppppp", 0),
    ("pappppp", 3),
    ("papapap", 0),
    ("appaapp", 3),
];

/// The thirty-ninth's recordings close on frame 24,000, as the thirty-eighth's.
pub(crate) const THIRTY_NINTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const THIRTY_NINTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction.
pub(crate) const THIRTY_NINTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [(0, 0, 0, 0, 0); 8];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`THIRTY_NINTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const THIRTY_NINTH_ARMS: [Arms; 8] = [&[]; 8];

/// **The thirty-ninth's rows, as declared** (item 5531, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=39`.
pub(crate) const HELD_OUT_THIRTY_NINTH: [HeldOut; 8] = [
    HeldOut {
        row: 2024,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2025,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2026,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2027,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2028,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2029,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2030,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
    HeldOut {
        row: 2031,
        capture: "",
        info: "",
        players: &[],
        digest: 0,
    },
];

/// **The building human each start gives**, printed with the table.
pub(crate) const THIRTY_NINTH_HUMANS: &[Builds] = &[];

/// **The wars of the thirty-ninth**, row for row with [`THIRTY_NINTH_ROWS`]:
/// the packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const THIRTY_NINTH_WARS: [Option<(usize, u64)>; 8] = [None; 8];

/// **The thirty-ninth's pins**, row for row with [`THIRTY_NINTH_ROWS`]:
/// `None` while a row is untaken (the takes are the pass's). The `// runNNNN:
/// row R` line over each entry is what `pin_found.py` and `repin_held.py` key
/// on.
pub(crate) const THIRTY_NINTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2890: row 2024
    None, // run2891: row 2025
    None, // run2892: row 2026
    None, // run2893: row 2027
    None, // run2894: row 2028
    None, // run2895: row 2029
    None, // run2896: row 2030
    None, // run2897: row 2031
    None,
];

/// **The thirty-ninth's line**: the games whole of those taken, and the games
/// taken, from [`THIRTY_NINTH_SCORES`] alone (DECISIONS 184 §4).
pub(crate) const THIRTY_NINTH_LINE: (usize, usize) = super::held_out::line_of(&THIRTY_NINTH_SCORES);

/// **The thirty-ninth battery**, a `Battery` from its declaration. Row `k` is
/// `run2890 + k`, each reserved until the pass takes it (DECISIONS 191 §1).
pub(crate) const THIRTY_NINTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_NINTH_LABEL,
    item: 5531,
    run: 2890,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_NINTH,
    scores: &THIRTY_NINTH_SCORES,
    scores_name: "THIRTY_NINTH_SCORES",
    line: THIRTY_NINTH_LINE,
    frames: THIRTY_NINTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_seventh::tests::eight_at_a_time;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::Choices;
    use crate::recgame::{Order, RecGame};

    /// The rule's 24 kinds, in its order.
    fn kinds() -> Vec<&'static str> {
        KINDS.into_iter().chain(SIX).collect()
    }

    /// Lobby `k`'s additions: the eighteenth's size (Huge) and six nations,
    /// and its own teams.
    fn fours(k: usize) -> Fours {
        Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: THIRTY_NINTH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = THIRTY_NINTH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        page_with(d, 0, &sets, &fours(k))
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = THIRTY_NINTH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`THIRTY_NINTH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The thirty-ninth declaration** (item 5531, before any file): each row
    /// is [`ORDER_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`THIRTY_NINTH_EXTENTS`]' square with [`THIRTY_NINTH_SIDES`]; and the
    /// building human is [`THIRTY_NINTH_HUMANS`]'. `RON_HELD_OUT_PRINT=39`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_ninth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| ORDER_ROW0 + k).collect();
        assert_eq!(rows, THIRTY_NINTH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != THIRTY_NINTH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "39");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in THIRTY_NINTH_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in THIRTY_NINTH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
                assert!(
                    format!("; {info}").contains(&format!("; {key} {v}; ")),
                    "row {row}: {key} {v}: {info}"
                );
            }
            assert!(
                earlier().all(|h| h.info != info),
                "row {row}: an earlier declared game's settings"
            );
            assert!(
                !lines.contains(&(info.clone(), players.clone())),
                "row {row}: another lobby's twin"
            );
            lines.push((info.clone(), players.clone()));
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_NINTH_EXTENTS[k], THIRTY_NINTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                b.sim.leaders.team[..8],
                *THIRTY_NINTH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                THIRTY_NINTH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let got = building_rule(&b, THIRTY_NINTH_ROUND_LAST)
                .unwrap_or_else(|why| panic!("row {row}: {why}"));
            let capture = d.lobbies[VALUE_BASE_ROW].captures[0].as_str();
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {capture:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    players
                        .iter()
                        .map(|p| format!("            {p:?},\n"))
                        .collect::<String>()
                ));
                humans.push(format!(
                    "    {},",
                    crate::diff::held_out::as_rust(&format!("{got:?}"))
                ));
                continue;
            }
            let want = &HELD_OUT_THIRTY_NINTH[k];
            assert_eq!(
                (row, capture, info.as_str(), players, digest),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby, seated"
            );
            assert_eq!(
                Some(&got),
                THIRTY_NINTH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_NINTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_NINTH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(
            &THIRTY_NINTH_HUMANS[k],
            THIRTY_NINTH_ROUND_LAST,
            Toggle::Pair,
        )
    }

    /// The packages of `orders` beyond the building human's.
    fn war_of(k: usize, orders: &[Order]) -> Vec<Order> {
        let base = building_part(k);
        let war = orders.iter().filter(|o| !base.contains(o));
        war.cloned().collect()
    }

    /// Row `k`'s recording's name.
    fn battery_file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_NINTH_FRAMES}.rcx",
            THIRTY_NINTH.item_of(k),
            THIRTY_NINTH_ROWS[k]
        )
    }

    /// **The thirty-ninth's files are minted**: opt-in by
    /// `RON_THIRTY_NINTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_THIRTY_NINTH_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`THIRTY_NINTH_FRAMES`]. Never over a file.
    #[test]
    fn the_thirty_ninth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_NINTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_NINTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_NINTH_DRAFTS and RON_THIRTY_NINTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        eight_at_a_time(&rows, |&k| {
            let row = THIRTY_NINTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &THIRTY_NINTH_HUMANS[k];
            assert_eq!(
                building_rule(&start, THIRTY_NINTH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                THIRTY_NINTH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(&loaded, &rec, human, THIRTY_NINTH_ROUND_LAST).orders;
            orders.retain(|o| o.0 <= THIRTY_NINTH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_NINTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        });
    }

    /// Row `k`'s file; `None` where this machine has none.
    fn file(k: usize) -> Option<RecGame> {
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&THIRTY_NINTH, k) else {
            eprintln!("skipping: no {}", battery_file_name(k));
            return None;
        };
        Some(crate::recgame::read(&rcx.to_string_lossy()).expect("the file"))
    }

    /// `rec`'s packages between its frame-0 order and its close.
    fn orders_in(rec: &RecGame) -> Vec<Order> {
        rec.packages[1..rec.packages.len() - 1]
            .iter()
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect()
    }

    /// **The thirty-ninth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`THIRTY_NINTH_WARS`] pins it, and the closing one.
    #[test]
    fn the_thirty_ninth_s_files_carry_the_declared_lobby_and_orders() {
        const KEYS: [&str; 6] = ["flags", "tribe", "who", "team", "handicap", "play"];
        let slots = |rec: &RecGame| -> Vec<[i64; 6]> {
            let active = rec.slots.iter().filter(|s| s.active());
            active
                .map(|s| {
                    [
                        i64::from(s.flags),
                        i64::from(s.tribe),
                        i64::from(s.who),
                        i64::from(s.team),
                        i64::from(s.handicap),
                        i64::from(s.play),
                    ]
                })
                .collect()
        };
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        let recordings = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        for (k, held) in HELD_OUT_THIRTY_NINTH.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            let declared = held.players.iter();
            let want: Vec<[i64; 6]> = declared.map(|p| KEYS.map(|key| field(p, key))).collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            let name = format!("item5383-v{SWEEP_PLACE:03}-start254.rcx");
            let sweep = crate::testenv::experiment(&recordings, &name)
                .unwrap_or_else(|| panic!("row {row}: no {name}"));
            let sweep = crate::recgame::read(&sweep.to_string_lossy()).expect("the sweep file");
            let mut options = sweep.options;
            for (key, v) in moved(k) {
                options[key] = v;
            }
            let mut seats = slots(&sweep);
            for (seat, team) in seats.iter_mut().zip(fours(k).teams) {
                seat[3] = i64::from(*team);
            }
            assert_eq!(
                (&rec.options, slots(&rec)),
                (&options, seats),
                "row {row}: {name}'s page with only the named settings and the teams moved"
            );
            let orders = orders_in(&rec);
            let war = war_of(k, &orders);
            let mut rest = orders.clone();
            rest.retain(|o| !war.contains(o));
            assert_eq!(
                rest,
                building_part(k),
                "row {row}: the building human's orders"
            );
            assert!(
                war.iter().all(|o| o.1 == 0),
                "row {row}: the war is slot 0's"
            );
            assert_eq!(
                Some((war.len(), war_digest(&war))),
                THIRTY_NINTH_WARS[k],
                "row {row}: the war the mint walked"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_NINTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`THIRTY_NINTH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)).
    #[test]
    fn the_thirty_ninth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let ends = eight_at_a_time(&rows, |&k| {
            crate::diff::game_end::tests::walk(&loaded, &THIRTY_NINTH, k, THIRTY_NINTH_FRAMES)
        });
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let Some(e) = e else { continue };
            let last = e.over.map_or(-1, |o| o - 1);
            let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
            println!("END {k} {got:?}");
            if got != THIRTY_NINTH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    THIRTY_NINTH_ROWS[k], THIRTY_NINTH_PREDICTED[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The arms by which an order changed nothing.
    const IDLE: [&str; 5] = [
        "no plane ready",
        "nobody ordered",
        "nobody sent",
        "refused",
        "nobody inside",
    ];

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`THIRTY_NINTH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one of the 24 acts on three files or more, and
    /// the stream delivers each. **The item's count is here**: the handlers a
    /// scored game enters ([`ENTERED`](crate::diff::handlers::ENTERED)) and
    /// these files' own, of the original's 83.
    #[test]
    fn the_thirty_ninth_s_files_enter_each_kind_by_its_arm() {
        use crate::diff::handlers::{ENTERED, NEVER};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let got = eight_at_a_time(&rows, |&k| {
            let rec = file(k)?;
            let last = Some(THIRTY_NINTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(THIRTY_NINTH_FRAMES);
            let mut orders = orders_in(&rec);
            orders.retain(|o| o.0 <= last);
            Some(effects(&inst, &loaded, &rec, &orders, &kinds(), last, false).0)
        });
        if got.iter().any(Option::is_none) {
            return;
        }
        let got: Vec<_> = got.into_iter().flatten().collect();
        let (mut wrong, mut acts) = (Vec::new(), std::collections::BTreeMap::new());
        for (k, effects) in got.iter().enumerate() {
            let row = THIRTY_NINTH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if e.skipped > 0 {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            if have != THIRTY_NINTH_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            if n < 3 {
                wrong.push(format!("{kind} acts on {n} files"));
            }
        }
        let mut entered: std::collections::BTreeSet<String> =
            ENTERED.iter().map(|e| e.0.to_string()).collect();
        let scored = entered.len();
        entered.extend(acts.keys().map(|k| format!("process_{k}")));
        let known = |h: &String| NEVER.contains(&h.as_str()) || ENTERED.iter().any(|e| e.0 == h);
        if let Some(h) = entered.iter().find(|h| !known(h)) {
            wrong.push(format!("{h} is no handler of the original's"));
        }
        let of = (scored, entered.len(), ENTERED.len() + NEVER.len());
        println!("HANDLERS {of:?}");
        if of != (32, 56, 83) {
            wrong.push(format!("the handlers entered: {of:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The files' packages hold no `resign`, whose arm is another battery's,
    /// and no `declare` on an ally: an alliance ended by an order is reached
    /// by no row.
    #[test]
    fn the_thirty_ninth_s_files_end_no_alliance() {
        for k in 0..8 {
            let Some(rec) = file(k) else { continue };
            let bad = orders_in(&rec).into_iter().find(|o| {
                let resigns = |c: &Command| matches!(c, Command::Resign { .. });
                o.2.iter().any(resigns)
            });
            assert_eq!(bad, None, "row {}", THIRTY_NINTH_ROWS[k]);
            let ended = THIRTY_NINTH_ARMS[k]
                .iter()
                .any(|a| a.1.iter().any(|x| x.0 == "an alliance ended"));
            assert!(!ended, "row {}", THIRTY_NINTH_ROWS[k]);
        }
    }

    /// **The thirty-ninth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2024: TEAM_STYLE 0, Great Lakes.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2024() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[0]);
    }

    /// Row 2025 (TEAM_STYLE 8, East Indies) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2025() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[1]);
    }

    /// Row 2026 (TEAM_STYLE 11, Himalayas) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2026() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[2]);
    }

    /// Row 2027 (TEAM_STYLE 0, Mediterranean) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2027() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[3]);
    }

    /// Row 2028 (TEAM_STYLE 8, Southwest Mesa) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2028() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[4]);
    }

    /// Row 2029 (TEAM_STYLE 11, British Isles) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2029() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[5]);
    }

    /// Row 2030 (TEAM_STYLE 0, Old World) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2030() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[6]);
    }

    /// Row 2031 (TEAM_STYLE 11, New World) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2031() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[7]);
    }

    /// **The thirty-ninth's line, from its pins alone.**
    #[test]
    fn the_thirty_ninth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_NINTH);
    }
}
