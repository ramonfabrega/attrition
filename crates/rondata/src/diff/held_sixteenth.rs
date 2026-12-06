//! **Parity held out, sixteenth** (item 5080; DECISIONS 176 §3): residue
//! 7's rows on the Standard map with four seats, two teams of two. Every
//! held-out row before it, and every game on disk, is `MAP_SIZE 2`, 60 by
//! 60, three seats at most. One row is declared first, before any file:
//! row 127, the first of residue 7's three rows that start in age 0 and
//! run every age whose start this crate builds on the Standard size (row
//! 7's map chain refuses there, [`row_7_s_great_lakes_on_the_standard_map_is_refused_by_the_troughs`]).

use super::held_out::{
    Builds, FIFTEENTH_FRAMES, FIFTEENTH_ROUND_LAST, HeldOut, Kinded, Ordering, Scripted,
};
use crate::lobby::Event;

/// What the sixteenth does on the client's page after a row's own events
/// (`lobby::events_for`): the map size set, two computers added with their
/// nations, and each of the four seats on one of two teams.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Fours {
    /// The `mapsizes` entry (`MAP_SIZE`): 3, "Standard (4-player)", 70.
    pub size: u8,
    /// The two added computers' nations (`PLAYER tribe`).
    pub tribes: [u8; 2],
    /// Each seat's team, by place.
    pub teams: [i32; 4],
}

impl Fours {
    /// The page's events after a lobby of `seats` seats: the size first,
    /// as a person sets it before seating, then the seats, then the teams.
    pub(crate) fn events(&self, seats: usize) -> Vec<Event> {
        let setting = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .expect("MAP_SIZE is a setting");
        let mut e = vec![Event::Set {
            setting,
            value: self.size,
        }];
        for (i, &tribe) in self.tribes.iter().enumerate() {
            e.push(Event::AddSeat);
            e.push(Event::Nation {
                seat: seats + i,
                tribe,
            });
        }
        for (seat, &team) in self.teams.iter().enumerate() {
            e.push(Event::Team { seat, team });
        }
        e
    }
}

/// **The sixteenth's row** (item 5080): row 127 of `lobbies_on_disk`,
/// East Indies at `DIFFICULTY` 3, ages 0 to 7, the human (tribe 4) against
/// one computer (tribe 12).
pub(crate) const SIXTEENTH_ROW: usize = 127;

/// **The sixteenth's additions**: the Standard map; Americans (20) and
/// Indians (21) added, neither seated on the row; the human and the first
/// added computer team 0, the row's computer and the second team 1.
pub(crate) const SIXTEENTH_FOURS: Fours = Fours {
    size: 3,
    tribes: [20, 21],
    teams: [0, 1, 0, 1],
};

/// The item whose recording this is (`item5080-row127-24000.rcx`).
pub(crate) const SIXTEENTH_ITEM: u32 = 5080;

/// The run the original plays it as.
pub(crate) const SIXTEENTH_RUN: usize = 2079;

/// **The sixteenth's recording closes on frame 24,000**, as the fifteenth's.
pub(crate) const SIXTEENTH_FRAMES: i32 = FIFTEENTH_FRAMES;

/// The sixteenth's last round's frame, the fifteenth's: thirty-nine rounds.
pub(crate) const SIXTEENTH_ROUND_LAST: i32 = FIFTEENTH_ROUND_LAST;

/// **The sixteenth row, as declared** (item 5080, before any file): row
/// 127 of `lobbies_on_disk` with [`SIXTEENTH_FOURS`] on the page. It is
/// played to [`SIXTEENTH_FRAMES`] with [`SIXTEENTH_HUMAN`]
/// ([`building_orders`](super::held_out::building_orders)) as
/// `run2079`.
pub(crate) const HELD_OUT_SIXTEENTH: HeldOut = HeldOut {
    row: 127,
    capture: "gamelog-run643-eastindies-german-diff3-24k-trace.txt",
    info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
    players: &[
        "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
        "flags 1; tribe 12; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
        "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
        "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
    ],
    digest: 0x16aa5dbfd5308d67,
};

/// **The sixteenth's human**, as [`building_rule`](super::held_out::building_rule)
/// reads it off the start this crate builds from [`HELD_OUT_SIXTEENTH`]'s
/// block: §9's orders, the square, the kinds' objects, and a building, a
/// train and a research a round to [`SIXTEENTH_ROUND_LAST`].
pub(crate) const SIXTEENTH_HUMAN: Builds = Builds {
    kinded: Kinded {
        ordering: Ordering {
            first: Scripted {
                scout: 0,
                scout_to: sim::Pos { x: 45624, y: 18072 },
                capital: 2000,
                builder: 4,
                farm_at: sim::Pos { x: 48480, y: 18336 },
            },
            square: [
                sim::Pos { x: 45624, y: 20472 },
                sim::Pos { x: 48024, y: 20472 },
                sim::Pos { x: 48024, y: 18072 },
                sim::Pos { x: 45624, y: 18072 },
            ],
        },
        crew: &[1, 2, 3, 5],
        camp: Some(2001),
        capital_uid: 0,
        seats: 4,
    },
    places: &[
        Some((414, sim::Pos { x: 45216, y: 22560 })),
        Some((417, sim::Pos { x: 47520, y: 19296 })),
        Some((418, sim::Pos { x: 47520, y: 18336 })),
        Some((419, sim::Pos { x: 48480, y: 17376 })),
        Some((420, sim::Pos { x: 49440, y: 17952 })),
        Some((423, sim::Pos { x: 47136, y: 20256 })),
        Some((424, sim::Pos { x: 49824, y: 20640 })),
        Some((425, sim::Pos { x: 48864, y: 21408 })),
        Some((425, sim::Pos { x: 50592, y: 18720 })),
        Some((437, sim::Pos { x: 46560, y: 18144 })),
        Some((437, sim::Pos { x: 47328, y: 21216 })),
        Some((437, sim::Pos { x: 46176, y: 19680 })),
        Some((437, sim::Pos { x: 50784, y: 19680 })),
        Some((438, sim::Pos { x: 50400, y: 17760 })),
        Some((522, sim::Pos { x: 49440, y: 16992 })),
        Some((526, sim::Pos { x: 49824, y: 21792 })),
        Some((527, sim::Pos { x: 48480, y: 22368 })),
        Some((531, sim::Pos { x: 49824, y: 23904 })),
        Some((531, sim::Pos { x: 50784, y: 23712 })),
        Some((531, sim::Pos { x: 45792, y: 23520 })),
        Some((531, sim::Pos { x: 47328, y: 22752 })),
        Some((534, sim::Pos { x: 49440, y: 22752 })),
        Some((534, sim::Pos { x: 44640, y: 18912 })),
        Some((531, sim::Pos { x: 46368, y: 22560 })),
        Some((531, sim::Pos { x: 48672, y: 23712 })),
        Some((534, sim::Pos { x: 44832, y: 23520 })),
        Some((414, sim::Pos { x: 43872, y: 23904 })),
        Some((417, sim::Pos { x: 45600, y: 18144 })),
        Some((417, sim::Pos { x: 50400, y: 16800 })),
        Some((417, sim::Pos { x: 48864, y: 16032 })),
        Some((418, sim::Pos { x: 46176, y: 17184 })),
        Some((418, sim::Pos { x: 49824, y: 15840 })),
        Some((418, sim::Pos { x: 48480, y: 15072 })),
        Some((418, sim::Pos { x: 47712, y: 23712 })),
        Some((418, sim::Pos { x: 50016, y: 14880 })),
        Some((418, sim::Pos { x: 46752, y: 23712 })),
        Some((419, sim::Pos { x: 45216, y: 16800 })),
        Some((419, sim::Pos { x: 44448, y: 21408 })),
        Some((419, sim::Pos { x: 45024, y: 15840 })),
    ],
    trains: &[
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
        Some((2006, 61)),
        Some((2006, 59)),
    ],
    researches: &[
        Some((2005, 551)),
        Some((2005, 552)),
        Some((2005, 544)),
        Some((2005, 553)),
        Some((2005, 554)),
        Some((2005, 555)),
        Some((2005, 556)),
        Some((2005, 545)),
        Some((2005, 557)),
        Some((2005, 558)),
        Some((2005, 559)),
        Some((2005, 560)),
        Some((2005, 546)),
        Some((2005, 561)),
        Some((2005, 562)),
        Some((2005, 563)),
        Some((2005, 564)),
        Some((2005, 547)),
        Some((2005, 565)),
        Some((2005, 566)),
        Some((2005, 567)),
        Some((2005, 568)),
        Some((2005, 548)),
        Some((2005, 569)),
        Some((2005, 570)),
        Some((2005, 571)),
        Some((2005, 572)),
        Some((2005, 549)),
        Some((2005, 573)),
        Some((2005, 574)),
        Some((2005, 575)),
        Some((2005, 576)),
        Some((2005, 550)),
        Some((2005, 577)),
        Some((2005, 578)),
        Some((2005, 579)),
        Some((2005, 580)),
        Some((2005, 581)),
        Some((2005, 582)),
    ],
};

/// **The sixteenth's pin** (run2079, as found 2026-12-06): the original
/// closed the game on 14885 (`ended_early`), so 14,886 states; the start
/// holds on state 0 and ten lines are whole; leaders 14,837 and world
/// 14,880, each first parting on state 384.
pub(crate) const SIXTEENTH_SCORE: Option<super::held_out::FirstScore> =
    Some(super::held_out::FirstScore {
        last: Some(14885),
        found: super::held_out::Score {
            states: 14886,
            agreed: [
                14886, 14886, 14886, 14886, 14886, 14886, 14886, 14837, 14886, 14886, 14886, 14880,
            ],
            first: &[
                ("leaders", (384, Some(3095086625), 4245439894)),
                ("world", (384, Some(2950465754), 986026937)),
            ],
            over: None,
        },
        moved: None,
    });

/// Where the row's file and take sit: `item5080-row127-24000.rcx` under
/// `~/ron-golden/recordings/`, and `run2079`'s `map-*/rontrace.log`, each
/// asked of the fixture audit.
fn paths() -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let rcx = crate::testenv::experiment(
        &home.join("ron-golden/recordings"),
        &format!("item{SIXTEENTH_ITEM}-row{SIXTEENTH_ROW:03}-{SIXTEENTH_FRAMES}.rcx"),
    );
    let run = home.join(format!("ron-golden/run{SIXTEENTH_RUN}"));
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

/// The row's block on the page after [`SIXTEENTH_FOURS`].
fn seated_page(
    roster: &crate::lobby::Roster,
    lobbies: &[crate::lobby::OnDisk],
    row: usize,
    fours: &Fours,
) -> Result<crate::lobby::Choices, String> {
    let lobby = crate::lobby::Lobby::parse(&lobbies[row].block).ok_or("the row's block")?;
    let mut c = crate::lobby::Choices::blank();
    for e in crate::lobby::events_for(&lobby, roster) {
        c.apply(&e, roster)?;
    }
    let partings = c.lobby().partings(&lobby);
    if !partings.is_empty() {
        return Err(format!("the page parts from the row: {partings:?}"));
    }
    if c.seats.len() != 2 {
        return Err(format!("{} seats as it stands, not two", c.seats.len()));
    }
    for e in fours.events(c.seats.len()) {
        c.apply(&e, roster).map_err(|why| format!("{e:?}: {why}"))?;
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Desk {
        roster: crate::lobby::Roster,
        lobbies: Vec<crate::lobby::OnDisk>,
        loaded: crate::load::Loaded,
    }

    fn desk() -> Option<Desk> {
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return None;
        };
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return None;
        };
        let roster = crate::lobby::Roster::read(inst.root()).expect("the roster");
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        assert_eq!(
            lobbies.len(),
            crate::diff::START_LOBBIES,
            "the rows are of 161"
        );
        let loaded = crate::load::load(&inst).unwrap();
        Some(Desk {
            roster,
            lobbies,
            loaded,
        })
    }

    fn built(d: &Desk, c: &crate::lobby::Choices) -> (crate::diff::Built, Vec<String>) {
        let page = c.lobby();
        let (info, players) = page.borrowed();
        let start = crate::diff::from_lobby(&d.loaded, &info, &players, sim::Tuning::RON);
        let notes = start.notes.clone();
        (crate::diff::built_from_lobby(&d.loaded, start).0, notes)
    }

    /// **The sixteenth declaration** (item 5080's first act, before any
    /// file): row 127 with [`SIXTEENTH_FOURS`] on the page holds
    /// `MAP_SIZE 3` and four seats on two teams of two; the start this
    /// crate builds from that block is 70 by 70 with four leaders; and the
    /// building human [`building_rule`](super::super::held_out::building_rule)
    /// reads off it is [`SIXTEENTH_HUMAN`]. `RON_HELD_OUT_PRINT=16` prints
    /// the table and the human as Rust.
    #[test]
    fn the_sixteenth_row_is_the_rule_s_on_the_standard_map_with_four_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "16");
        if print {
            for row in [27usize, 47, 67, 87, 107, 127, 147] {
                let c = match seated_page(&d.roster, &d.lobbies, row, &SIXTEENTH_FOURS) {
                    Ok(c) => c,
                    Err(why) => {
                        println!("// row {row}: refused on the page: {why}");
                        continue;
                    }
                };
                let (info, players, digest) = super::super::held_out::columns(&c.lines());
                let (b, notes) = built(&d, &c);
                println!(
                    "// row {row}: seats {} extent {:?} notes {}",
                    c.seats.len(),
                    (b.sim.world.width(), b.sim.world.height()),
                    notes.len()
                );
                println!("    HeldOut {{");
                println!("        row: {row},");
                println!("        capture: {:?},", d.lobbies[row].captures[0]);
                println!("        info: {info:?},");
                println!("        players: &[");
                for p in &players {
                    println!("            {p:?},");
                }
                println!("        ],");
                println!("        digest: {digest:#018x},");
                println!("    }},");
                match super::super::held_out::building_rule(&b, SIXTEENTH_ROUND_LAST) {
                    Ok(h) => println!(
                        "HUMAN {row} {}",
                        super::super::held_out::as_rust(&format!("{h:?}"))
                    ),
                    Err(why) => println!("// row {row}: the rule refused: {why}; notes {notes:?}"),
                }
            }
            return;
        }
        let row = SIXTEENTH_ROW;
        let c = seated_page(&d.roster, &d.lobbies, row, &SIXTEENTH_FOURS).expect("the page");
        assert_eq!(c.seats.len(), 4, "four seats");
        let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
        assert_eq!(teams, SIXTEENTH_FOURS.teams.to_vec(), "two teams of two");
        let (info, players, digest) = super::super::held_out::columns(&c.lines());
        assert!(info.contains("; MAP_SIZE 3; "), "the Standard map: {info}");
        let (b, notes) = built(&d, &c);
        assert_eq!(
            (b.sim.world.width(), b.sim.world.height()),
            (70, 70),
            "the Standard map's extent; notes {notes:?}"
        );
        let got = super::super::held_out::building_rule(&b, SIXTEENTH_ROUND_LAST);
        if print {
            println!("pub(crate) const HELD_OUT_SIXTEENTH: HeldOut = HeldOut {{");
            println!("    row: {row},");
            println!("    capture: {:?},", d.lobbies[row].captures[0]);
            println!("    info: {info:?},");
            println!("    players: &[");
            for p in &players {
                println!("        {p:?},");
            }
            println!("    ],");
            println!("    digest: {digest:#018x},");
            println!("}};");
            match &got {
                Ok(h) => println!(
                    "pub(crate) const SIXTEENTH_HUMAN: Builds = {};",
                    super::super::held_out::as_rust(&format!("{h:?}"))
                ),
                Err(why) => println!("// refused: {why}"),
            }
            return;
        }
        let want = &HELD_OUT_SIXTEENTH;
        assert_eq!(
            (
                d.lobbies[row].captures[0].as_str(),
                info.as_str(),
                players,
                digest
            ),
            (
                want.capture,
                want.info,
                want.players.iter().map(|s| s.to_string()).collect(),
                want.digest
            ),
            "row {row}: the lobby the rule named, seated"
        );
        assert_eq!(
            got,
            Ok(SIXTEENTH_HUMAN),
            "row {row}: the human the rule names"
        );
    }

    /// **Row 7, residue 7's first row that runs every age, is refused on
    /// the Standard map** (item 5080; parked 5080a): Great Lakes at 70 by
    /// 70 sends a river past a good, and `Terrain::move_goody@0084a3d0`'s
    /// arm is not built here, so the map chain refuses, no village is
    /// built and the rule finds no unit `0`. Turns red when the arm is
    /// built: the row is then the sixteenth's to declare.
    #[test]
    fn row_7_s_great_lakes_on_the_standard_map_is_refused_by_the_troughs() {
        let Some(d) = desk() else { return };
        let c = seated_page(&d.roster, &d.lobbies, 7, &SIXTEENTH_FOURS).expect("the page");
        let (b, notes) = built(&d, &c);
        assert!(
            notes
                .iter()
                .any(|n| n.contains("the chain refused") && n.contains("the troughs: Goody")),
            "{notes:?}"
        );
        assert_eq!(
            super::super::held_out::building_rule(&b, SIXTEENTH_ROUND_LAST),
            Err("slot 0 has no unit 0".to_string())
        );
    }

    /// **The sixteenth's file is minted** (item 5080): opt-in by
    /// `RON_SIXTEENTH_DRAFT=<file>`, the client's idle recording of the row
    /// (`client --record --headless --page-of <capture> --set MAP_SIZE=3
    /// --seat 20 --seat 21 --team 0=0 --team 1=1 --team 2=0 --team 3=1
    /// --frame 1`), and `RON_SIXTEENTH_OUT=<dir>`. The start built from the
    /// draft's header must give the rule [`SIXTEENTH_HUMAN`]; the packages
    /// are minted again with its orders to one round before
    /// [`SIXTEENTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_sixteenth_s_file_is_minted() {
        let (Some(draft), Some(out)) = (
            std::env::var_os("RON_SIXTEENTH_DRAFT"),
            std::env::var_os("RON_SIXTEENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_SIXTEENTH_DRAFT and RON_SIXTEENTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        assert_eq!(
            super::super::held_out::building_rule(&built, SIXTEENTH_ROUND_LAST),
            Ok(SIXTEENTH_HUMAN),
            "the draft's start"
        );
        let leader = crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
        let orders =
            super::super::held_out::building_orders(&SIXTEENTH_HUMAN, SIXTEENTH_ROUND_LAST);
        rec.packages = crate::recgame::minted_packages(leader, &orders, SIXTEENTH_FRAMES)
            .expect("the orders mint");
        let path = std::path::Path::new(&out).join(format!(
            "item{SIXTEENTH_ITEM}-row{SIXTEENTH_ROW:03}-{SIXTEENTH_FRAMES}.rcx"
        ));
        let mut f = std::fs::File::create_new(&path).expect("an unused path");
        std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
        eprintln!("wrote {}", path.display());
    }

    /// **The sixteenth's file carries the declared lobby and orders**
    /// (item 5080): `MAP_SIZE` 3 and `PLAYERS` 3 (the seats less one) in
    /// its option bytes, its four active slots the declaration's rows slot
    /// for slot, its packages the frame-0 order, [`SIXTEENTH_HUMAN`]'s
    /// orders, and the closing package on [`SIXTEENTH_FRAMES`].
    #[test]
    fn the_sixteenth_s_file_carries_the_declared_lobby_and_orders() {
        let (Some(rcx), _) = paths() else {
            eprintln!("skipping: no item5080 file");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        assert_eq!(
            (
                rec.options[size],
                rec.options[crate::recgame::PLAYERS_OPTION]
            ),
            (3, 3),
            "the Standard map, four seats"
        );
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        let active: Vec<_> = rec.slots.iter().filter(|s| s.active()).collect();
        assert_eq!(active.len(), HELD_OUT_SIXTEENTH.players.len(), "seats");
        for (slot, row) in active.iter().zip(HELD_OUT_SIXTEENTH.players) {
            let got = [
                i64::from(slot.flags),
                i64::from(slot.tribe),
                i64::from(slot.who),
                i64::from(slot.team),
                i64::from(slot.handicap),
                i64::from(slot.play),
            ];
            let want = ["flags", "tribe", "who", "team", "handicap", "play"].map(|k| field(row, k));
            assert_eq!(got, want, "{row}");
        }
        let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
            .iter()
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect();
        assert_eq!(
            orders,
            super::super::held_out::building_orders(&SIXTEENTH_HUMAN, SIXTEENTH_ROUND_LAST),
            "the orders"
        );
        let last = rec.packages.last().unwrap();
        assert_eq!(
            (last.frame, last.data.len()),
            (SIXTEENTH_FRAMES, 0),
            "the closing package"
        );
    }

    /// **The sixteenth's game scores as pinned** (item 5080): the file
    /// against `run2079`'s take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red.
    #[test]
    fn the_sixteenth_held_out_game_scores_as_pinned() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), Some(take)) = paths() else {
            eprintln!("skipping: no item5080 file or no run{SIXTEENTH_RUN} take");
            return;
        };
        let pin = &SIXTEENTH_SCORE;
        let until = pin.as_ref().and_then(|p| p.last);
        let score = crate::checksum::playback::compare_until(inst.root(), &rcx, &take, until)
            .expect("scored");
        let first: Vec<super::super::held_out::First> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|f| (l.0, f)))
            .collect();
        eprintln!(
            "HELD OUT row {SIXTEENTH_ROW} run{SIXTEENTH_RUN}: states {} agreed {:?} first {first:?} over {:?}",
            score.states, score.agreed, score.over
        );
        for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
            if let Some(d) = d {
                eprintln!("  {}: {d}", line.0);
            }
        }
        let pin = pin.as_ref().unwrap_or_else(|| {
            panic!("run{SIXTEENTH_RUN} is taken and SIXTEENTH_SCORE is unpinned")
        });
        let want = pin.moved.unwrap_or(pin.found);
        let got = (score.states, score.agreed, first, score.over);
        let (fails, drift) = super::super::held_out::held_verdict(&want, &got);
        for d in &drift {
            eprintln!("HELD OUT DRIFT row {SIXTEENTH_ROW}: {d} (printed, not held)");
        }
        assert!(fails.is_empty(), "{fails:#?}");
    }
}
