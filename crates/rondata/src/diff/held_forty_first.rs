//! **Parity held out, forty-first: no ally's sight, team style 7, a person's
//! orders at difficulty 3 and up, and World Government held, on eight
//! declared lobbies** (item 5622; `docs/RECGAME.md` §248).
//!
//! The rule is the fortieth's ([`held_orders`](super::held_orders), 24 kinds
//! and the break a lobby may set), whole and unchanged. What is new is the
//! lobbies': no declared game before these played `REVEAL_MAP` 0, `TEAM_STYLE`
//! 7, a person's orders at `DIFFICULTY` 3 or more, or a World Government
//! gained to an effect (DECISIONS 213 §4). **Computers research it
//! themselves** from `STARTING_TECHNOLOGY` 8 on `STARTING_RESOURCES` 8, and the
//! building human queues it too, so the rule gives no order for it.
//!
//! **Ours is known to be wrong on some of this**, and what each row is
//! expected to part on is `docs/RECGAME.md` §248.3's.
//!
//! **Declared with its mint** (DECISIONS 197 §4), and taken by a pass: lobby
//! `k` is row [`LIMIT_ROW0`]` + k`, run `run2954` plus `k`. Each file is played
//! back in ours to [`FORTY_FIRST_PREDICTED`], and each kind by the arm it
//! enters ([`FORTY_FIRST_ARMS`]).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::BREAK_ROW0;
use super::held_fortieth::LobbyPage;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two or more: rows 2040 and 2041
/// `REVEAL_MAP` 0, 2042 and 2043 `TEAM_STYLE` 7 without and with a seat on no
/// team, 2044, 2045 and 2047 `DIFFICULTY` 3 to 5, and 2044, 2046 and 2047 a
/// World Government gained. `WONDERWIN` 12 and `POPWIN` 12 are "No Wonder
/// Victory" and "No Territory Victory", read under `VICTORY` 0: they keep a
/// game going past its first holder. `breaks` is set on one lobby alone.
pub(crate) const FORTY_FIRST_PAGES: [LobbyPage; 8] = [
    // New World, at peace beyond the pair.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("REVEAL_MAP", 0),
            ("MAP_STYLE", 16),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: None,
    },
    // African Watering Hole, the ally broken with.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("REVEAL_MAP", 0),
            ("MAP_STYLE", 11),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 1, 0, 2, 2, 1],
        breaks: Some(7),
    },
    // East Indies, every seat on a team.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 7),
            ("MAP_STYLE", 18),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 0, 2, 3, 3, 2],
        breaks: None,
    },
    // Mediterranean, seats 4 and 5 on none.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 7),
            ("MAP_STYLE", 12),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 8, 8, 2, 2],
        breaks: None,
    },
    // Warring States, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 3),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 0, 0, 0, 0, 1, 1, 1],
        breaks: None,
    },
    // British Isles.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 22),
            ("DIFFICULTY", 5),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 4),
        ],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
        breaks: None,
    },
    // Colonial Powers, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 17),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 0, 1],
        breaks: None,
    },
    // Himalayas, the wonder victory on.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 9),
            ("DIFFICULTY", 4),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
        ],
        teams: &[0, 0, 0, 0, 0, 1, 1, 1],
        breaks: None,
    },
];

/// **A lobby's row is `LIMIT_ROW0 + k`**, `k` its place in
/// [`FORTY_FIRST_PAGES`]: the eight after the fortieth's block at
/// [`BREAK_ROW0`]. The row names a game's file (`item5622-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const LIMIT_ROW0: usize = BREAK_ROW0 + 8;

/// **The forty-first's rows**: [`LIMIT_ROW0`] plus each lobby's place.
pub(crate) const FORTY_FIRST_ROWS: [usize; 8] = [2040, 2041, 2042, 2043, 2044, 2045, 2046, 2047];

/// The forty-first battery's label.
pub(crate) const FORTY_FIRST_LABEL: &str = "Parity held out, forty-first";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTY_FIRST_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_FIRST_SIDES: [(&str, i32); 8] = [("", 0); 8];

/// The forty-first's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_FIRST_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_FIRST_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTY_FIRST_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [(-1, 0, 0, -1, -1); 8];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_FIRST_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_FIRST_ARMS: [Arms; 8] = [&[]; 8];

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_FIRST_MLRS: [&[i32]; 8] = [&[]; 8];

/// The packages our stream cannot act on, by kind, a row: none at the mint,
/// whose walk is the file's; a rule that moves a walk leaves some.
#[cfg(test)]
const FORTY_FIRST_SKIPS: [&[(&str, usize)]; 8] = [&[]; 8];

/// **The forty-first's rows, as declared** (item 5622, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=41`.
pub(crate) const HELD_OUT_FORTY_FIRST: [HeldOut; 8] = [HeldOut {
    row: 0,
    capture: "",
    info: "",
    players: &[],
    digest: 0,
}; 8];

/// **The building human each start gives**, printed with the table.
pub(crate) const FORTY_FIRST_HUMANS: &[Builds] = &[];

/// **The alliance each file ends by an order**, as `(frame, whom)`: the
/// one `declare` with `treaty` 1.
#[cfg(test)]
const FORTY_FIRST_BREAKS: [Option<(i32, i32)>; 8] = [None; 8];

/// **The wars of the forty-first**, row for row with [`FORTY_FIRST_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_FIRST_WARS: [Option<(usize, u64)>; 8] = [None; 8];

/// **The forty-first's pins**, row for row with [`FORTY_FIRST_ROWS`]:
/// as found by the pass of 2026-12-24. The `// runNNNN:
/// row R` line over each entry is what `pin_found.py` and `repin_held.py` key
/// on.
pub(crate) const FORTY_FIRST_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2954: row 2040
    None, // run2955: row 2041
    None, // run2956: row 2042
    None, // run2957: row 2043
    None, // run2958: row 2044
    None, // run2959: row 2045
    None, // run2960: row 2046
    None, // run2961: row 2047
    None,
];

/// **The forty-first's line**: the games whole of those taken, and the games
/// taken, from [`FORTY_FIRST_SCORES`] alone (DECISIONS 184 §4).
pub(crate) const FORTY_FIRST_LINE: (usize, usize) = super::held_out::line_of(&FORTY_FIRST_SCORES);

/// **The forty-first battery**, a `Battery` from its declaration. Row `k` is
/// `run2954 + k`, each reserved until a pass takes it (DECISIONS 191 §1).
pub(crate) const FORTY_FIRST: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_FIRST_LABEL,
    item: 5622,
    run: 2954,
    runs: &[],
    items: &[],
    table: &HELD_OUT_FORTY_FIRST,
    scores: &FORTY_FIRST_SCORES,
    scores_name: "FORTY_FIRST_SCORES",
    line: FORTY_FIRST_LINE,
    frames: FORTY_FIRST_FRAMES,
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
    use crate::diff::held_thirty_ninth::tests::IDLE;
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
            teams: FORTY_FIRST_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_FIRST_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        page_with(d, 0, &sets, &fours(k))
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_FIRST_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_FIRST_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-first declaration** (item 5622, before any file): each row
    /// is [`LIMIT_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_FIRST_EXTENTS`]' square with [`FORTY_FIRST_SIDES`]; and the
    /// building human is [`FORTY_FIRST_HUMANS`]'. `RON_HELD_OUT_PRINT=41`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_first_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| LIMIT_ROW0 + k).collect();
        assert_eq!(rows, FORTY_FIRST_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_FIRST_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "41");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_FIRST_ROWS.iter().enumerate() {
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
            for &(key, v) in FORTY_FIRST_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                b.sim.leaders.team[..8],
                *FORTY_FIRST_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_FIRST_ROUND_LAST)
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
                println!(
                    "START {k} {} ({:?}, {}), notes {notes:?}",
                    b.sim.world.width(),
                    sides(&b.sim),
                    b.sim.world.sea_map()
                );
                continue;
            }
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (FORTY_FIRST_EXTENTS[k], FORTY_FIRST_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_FIRST_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_FIRST[k];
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
                FORTY_FIRST_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_FIRST: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_FIRST_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTY_FIRST_HUMANS[k], FORTY_FIRST_ROUND_LAST, Toggle::Pair)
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
            "item{}-row{:03}-{FORTY_FIRST_FRAMES}.rcx",
            FORTY_FIRST.item_of(k),
            FORTY_FIRST_ROWS[k]
        )
    }

    /// **The forty-first's files are minted**: opt-in by
    /// `RON_FORTY_FIRST_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTY_FIRST_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_FIRST_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_first_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_FIRST_DRAFTS"),
            std::env::var_os("RON_FORTY_FIRST_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_FIRST_DRAFTS and RON_FORTY_FIRST_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        // Four at a time, as the walks of a later gate.
        let only = std::env::var("RON_FORTY_FIRST_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_FIRST_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_FIRST_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_FIRST_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_FIRST_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_FIRST_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_FIRST_ROUND_LAST,
                FORTY_FIRST_PAGES[k].breaks,
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_FIRST_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_FIRST_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?}",
                    e.kind, e.first, e.skipped, e.arms
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_FIRST_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        };
        rows.chunks(4).for_each(|four| {
            eight_at_a_time(four, mint);
        });
    }

    /// Row `k`'s file; `None` where this machine has none.
    fn file(k: usize) -> Option<RecGame> {
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_FIRST, k) else {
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

    /// **The forty-first's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_FIRST_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_first_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTY_FIRST.iter().enumerate() {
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
                FORTY_FIRST_WARS[k],
                "row {row}: the war the mint walked"
            );
            let declares: Vec<(i32, i32, i32)> = war
                .iter()
                .flat_map(|o| o.2.iter().map(move |c| (o.0, c)))
                .filter_map(|(f, c)| match *c {
                    Command::Declare { whom, treaty, .. } => Some((f, whom, treaty)),
                    _ => None,
                })
                .collect();
            println!("DECLARES {k} {declares:?}");
            let ended: Vec<(i32, i32)> = declares
                .iter()
                .filter(|d| d.2 == 1)
                .map(|d| (d.0, d.1))
                .collect();
            assert_eq!(
                ended,
                Vec::from_iter(FORTY_FIRST_BREAKS[k]),
                "row {row}: the alliance the file ends"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTY_FIRST_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_FIRST_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)).
    #[test]
    fn the_forty_first_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_FIRST, k, FORTY_FIRST_FRAMES)
        };
        // Four at a time, as the arms' test.
        let fours = rows.chunks(4);
        let ends: Vec<_> = fours.flat_map(|c| eight_at_a_time(c, end)).collect();
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let Some(e) = e else { continue };
            let last = e.over.map_or(-1, |o| o - 1);
            let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
            println!("END {k} {got:?}");
            if got != FORTY_FIRST_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_FIRST_ROWS[k], FORTY_FIRST_PREDICTED[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_FIRST_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one of the 24 acts on three files or more, and
    /// the stream delivers each but [`FORTY_FIRST_SKIPS`]. **The item's count is here**: the handlers a
    /// scored game enters ([`ENTERED`](crate::diff::handlers::ENTERED)), that
    /// with these files' own, and the original's 83. The first two are one
    /// number since the eight were taken: the original enters all 24 too. The
    /// declaration read 32 for a base that was 50 (`docs/RECGAME.md` §223).
    #[test]
    fn the_forty_first_s_files_enter_each_kind_by_its_arm() {
        use crate::diff::handlers::{ENTERED, NEVER};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FIRST_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FIRST_FRAMES);
            let mut orders = orders_in(&rec);
            orders.retain(|o| o.0 <= last);
            Some(effects(&inst, &loaded, &rec, &orders, &kinds(), last, false).0)
        };
        // Four at a time: the heaviest walks of the module.
        let got: Vec<_> = rows
            .chunks(4)
            .flat_map(|four| eight_at_a_time(four, arms))
            .collect();
        if got.iter().any(Option::is_none) {
            return;
        }
        let got: Vec<_> = got.into_iter().flatten().collect();
        let (mut wrong, mut acts) = (Vec::new(), std::collections::BTreeMap::new());
        for (k, effects) in got.iter().enumerate() {
            let row = FORTY_FIRST_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_FIRST_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                let skips = FORTY_FIRST_SKIPS[k].iter().find(|s| s.0 == kind);
                if e.skipped != skips.map_or(0, |s| s.1) {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                if kind == "declare" || FORTY_FIRST_PAGES[k].breaks.is_some() {
                    let ended = |a: &&(&str, usize)| a.0 == "an alliance ended";
                    let n = e.arms.iter().find(ended).map_or(0, |a| a.1);
                    let want =
                        usize::from(kind == "declare" && FORTY_FIRST_PAGES[k].breaks.is_some());
                    if n != want {
                        wrong.push(format!("row {row}: {n} alliances ended by a {kind}"));
                    }
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            if have != FORTY_FIRST_ARMS[k] {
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
        if of != (56, 56, 83) {
            wrong.push(format!("the handlers entered: {of:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The forty-first's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2040: REVEAL_MAP 0, New World.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2040() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[0]);
    }

    /// Row 2041 (REVEAL_MAP 0, African Watering Hole) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2041() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[1]);
    }

    /// Row 2042 (TEAM_STYLE 7, East Indies) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2042() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[2]);
    }

    /// Row 2043 (TEAM_STYLE 7, Mediterranean) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2043() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[3]);
    }

    /// Row 2044 (DIFFICULTY 3 and World Government, Warring States) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2044() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[4]);
    }

    /// Row 2045 (DIFFICULTY 5, British Isles) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2045() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[5]);
    }

    /// Row 2046 (World Government, Colonial Powers) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2046() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[6]);
    }

    /// Row 2047 (DIFFICULTY 4 and World Government, Himalayas) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2047() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[7]);
    }

    /// **The forty-first's line, from its pins alone.**
    #[test]
    fn the_forty_first_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_FIRST);
    }
}
