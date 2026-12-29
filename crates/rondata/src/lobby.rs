//! **The lobby's choices** (item 4184; `docs/LOBBY.md`): what a person sets
//! before a game starts, the events that set it, and the `GAMEINFO` block
//! those choices print — the block `GameInfo::log_data@005d6040` writes at
//! the head of every dump, and the one the built start reads its lobby
//! from ([`crate::diff::from_lobby`], `docs/START.md` §2).
//!
//! The page a person sees is the client's (`client::lobby`), a plain page
//! and not the original's interface (DECISIONS 128 §6). This is its model,
//! kept beside the walk it feeds so that the counter — the lobbies on disk
//! whose block the page's events reproduce, field for field — runs where
//! the dumps are read.
//!
//! Nothing here comes from the install at compile time: the names the page
//! shows are `rules.xml`'s categories and the nations' own files, read by
//! [`Roster::read`] from the install a person points the client at.

use std::io::BufRead;
use std::path::Path;

/// **The thirty settings** `GameInfo::log_data` prints after the version,
/// in its order: `gameinfo_strings`
/// (`_dynamic_initializer_for__gameinfo_strings__@00405400`), each one
/// `uchar` of `GameInfo +0x18` (`GameInfo_u_24_s_0` in the type stream).
pub const SETTINGS: [&str; 30] = [
    "TEAM_STYLE",
    "MAP_STYLE",
    "MAP_SIZE",
    "PLAYERS",
    "MAX_OBSERVERS",
    "GAME_SPEED",
    "GAME_RULES",
    "DIFFICULTY",
    "STARTING_TOWN",
    "STARTING_RESOURCES",
    "STARTING_RESOURCES2",
    "TECH_COST",
    "REVEAL_MAP",
    "POP_LIMIT",
    "RUSH_RULES",
    "CANNON_TIMES",
    "STARTING_TECHNOLOGY",
    "STARTING_TECHNOLOGY2",
    "ENDING_TECHNOLOGY",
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

/// **The `rules.xml` category each setting's byte indexes**, by name: the
/// list the page offers for it, its title and its entries' names. The pairing
/// is this item's reading of the two name lists side by side (`MAP_SIZE`
/// and `mapsizes`, `STARTING_RESOURCES2` and the `defenderresources`
/// "Defender Bonus:"), not a reading of the original's lobby code; that the
/// byte is the entry's index is confirmed where a consumer reads it
/// (`world_extent`'s `mapsizes`, `Loaded::starting_resources`) and assumed
/// elsewhere (`docs/LOBBY.md` §4).
pub const CATEGORY: [Option<&str>; 30] = [
    Some("gamestyles"),
    Some("mapstyles"),
    Some("mapsizes"),
    Some("numberofplayers"),
    Some("maxobservers"),
    Some("gamespeeds"),
    Some("gamerules"),
    Some("difficulties"),
    Some("startingtowns"),
    Some("startingresources"),
    Some("defenderresources"),
    Some("techcosts"),
    Some("revealmaps"),
    Some("poplimits"),
    Some("rushrules"),
    Some("cannontimes"),
    Some("startingtechs"),
    Some("defendertechs"),
    Some("endingtechs"),
    Some("eliminations"),
    Some("victories"),
    Some("wonderwins"),
    Some("scores"),
    Some("popwins"),
    Some("timelimits"),
    Some("chairs"),
    Some("econwins"),
    None,
    None,
    Some("mods"),
];

/// `PLAYERS`' place in [`SETTINGS`]: the page derives it — the seats less
/// one — and offers no event for it.
pub const PLAYERS: usize = 3;

/// `STARTING_TECHNOLOGY`'s and `ENDING_TECHNOLOGY`'s places in [`SETTINGS`]:
/// the two rows the page ties (`Choices::apply`, `docs/LOBBY.md` §2.1).
pub const STARTING_TECHNOLOGY: usize = 16;
pub const ENDING_TECHNOLOGY: usize = 18;

/// `startingtechs`' ninth and tenth entries, which the original's page
/// names by number: All Technologies and Random Age.
pub const ALL_TECHNOLOGIES: u8 = 8;
/// (`_ENTRY`: the sim's roll holds `RANDOM_AGE`, the same 9 as the value the
/// game reads, and a public name is defined once: the structure pin.)
pub const RANDOM_AGE_ENTRY: u8 = 9;

/// `endingtechs`' eighth entry, Early Info Age: `SetupWin::setup_game`
/// stores it as the Information age with `flags` bit 31, which this page
/// does not hold yet, so the entry is refused (`docs/LOBBY.md` §6).
pub const EARLY_INFO_AGE: u8 = 7;

/// The settings the page prints at the value every lobby on disk holds
/// and offers no event for: `SCENARIO_TYPE`, `SCRIPT_TYPE` and `MODS` —
/// scenarios and mods are cut from v1 (`CLAUDE.md`).
pub const NOT_OFFERED: [usize; 3] = [27, 28, 29];

/// The executable's build, as the block's first two lines print it on
/// every dump on disk (`Version::get_string`, `GameInfo::version`).
pub const VERSION_STRING: &str = "00.2024.06.2000";
pub const VERSION: u32 = 111_935_788;

/// `GameInfo::checksum_window_size` on every dump on disk.
pub const CHECKSUM_WINDOW_SIZE: i32 = 256;

/// `GameInfo::player` is `Player[8]`.
pub const MAX_SEATS: usize = 8;

/// A seat's `team` when it has none, on every seat on disk:
/// `LeaderData::get_team`'s "no team", the simulation's own constant.
pub use sim::mapgen::map_east_west::NO_TEAM;

/// The name a person's seat is added with: the profile name on 156 of the
/// 161 lobbies on disk (`Player 1` on the other five, run53's among them).
pub const PERSON: &str = "Player";

/// **What the page cannot set**, each field the block prints that no event
/// writes, and why. The block prints each at the value every lobby on disk
/// holds, so a lobby that held another would part on it and be counted
/// out; none does.
pub const NOT_SET: &[(&str, &str)] = &[
    ("(Version: …)", "the executable's build string"),
    ("(int) version", "the executable's build number"),
    (
        "PLAYERS",
        "derived: the seats less one (1 on every two-seat lobby on disk, 2 on the four three-seat ones)",
    ),
    ("SCENARIO_TYPE", "scenarios are cut from v1"),
    ("SCRIPT_TYPE", "scenarios are cut from v1"),
    ("MODS", "mods are cut from v1"),
    ("checksum_deep", "the engine's, not a lobby's"),
    ("checksum_window_size", "the engine's, not a lobby's"),
    ("checksum_failure_threshold", "the engine's, not a lobby's"),
    (
        "PLAYER flags",
        "derived from the seat's kind: 7 a person, 1 the computer; what bit 0x2 means is not established",
    ),
    ("PLAYER who", "the seat's place"),
    ("PLAYER play", "the seat's place"),
    ("PLAYER pauses", "a count the game keeps, 0 at the start"),
    (
        "PLAYER diff",
        "2 on every seat on disk whatever DIFFICULTY says; its writer is not read",
    ),
    (
        "PLAYER pop_cap_frame",
        "a frame the game keeps, 0 at the start",
    ),
    (
        "PLAYER synced_*",
        "the ten counters the game keeps of a person's play, 0 at the start",
    ),
    (
        "a random nation",
        "the block prints a nation, and whether it prints the drawn one is not established",
    ),
    (
        "an open, closed or observing seat",
        "no lobby on disk has one; MAX_OBSERVERS is offered, an observer seat is not",
    ),
];

/// One seat: a person or the computer, its nation, team, handicap and the
/// name its row ends on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Seat {
    pub human: bool,
    /// The nation: `rules.xml`'s `TRIBES` record, as `PLAYER tribe`.
    pub tribe: u8,
    pub team: i32,
    pub handicap: i32,
    pub name: String,
}

/// **The start's choices**: what the page holds, and all the block prints
/// that a person can set.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Choices {
    /// [`SETTINGS`]' bytes; `PLAYERS`' is derived and this copy unread.
    pub settings: [u8; 30],
    pub seed: u32,
    /// `GameInfo::flags`: `rules.xml`'s `gameinfo_flags`, a bit an entry.
    pub flags: u32,
    pub seats: Vec<Seat>,
}

/// **One event of the page**: each is one thing a person does on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A setting's entry: its place in [`SETTINGS`] and the entry's index.
    Set {
        setting: usize,
        value: u8,
    },
    /// The game's seed, typed.
    Seed(u32),
    /// One of `gameinfo_flags`' entries, on or off.
    Flag {
        bit: u8,
        on: bool,
    },
    /// A seat at the end: the computer, the first nation, its first leader.
    AddSeat,
    /// The last seat, taken away.
    RemoveSeat,
    Kind {
        seat: usize,
        human: bool,
    },
    /// A nation; a computer's seat takes the nation's first leader's name.
    Nation {
        seat: usize,
        tribe: u8,
    },
    /// One of the seat's nation's leaders, by its place in the nation's file.
    Leader {
        seat: usize,
        index: usize,
    },
    /// A name, typed.
    Name {
        seat: usize,
        name: String,
    },
    Team {
        seat: usize,
        team: i32,
    },
    /// The `handicaps` entry's index.
    Handicap {
        seat: usize,
        handicap: i32,
    },
}

/// One `rules.xml` category: its `id`, its `title` and its entries' names
/// (an entry with no `name` is named by its `DATA`, as `mapsizes`' are).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub title: String,
    pub names: Vec<String>,
}

/// One nation: its file's `<TRIBE name>` and its `<LEADER>`s in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nation {
    pub name: String,
    pub leaders: Vec<String>,
}

/// **The install's lists the page offers**: every category, and the
/// nations in `rules.xml`'s `TRIBES` order (the index `PLAYER tribe` is).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roster {
    pub categories: Vec<Category>,
    pub nations: Vec<Nation>,
}

#[cfg(any(test, feature = "test-load-memo"))]
static ROSTER_MEMO: std::sync::Mutex<Option<(std::path::PathBuf, Roster)>> =
    std::sync::Mutex::new(None);

impl Roster {
    /// Read from the install at `root`: `Data/rules.xml` and `tribes/`.
    pub fn read(root: &Path) -> Result<Roster, String> {
        #[cfg(any(test, feature = "test-load-memo"))]
        if crate::load::memo_serves(root) {
            let key = crate::load::memo_canonical(root);
            let kept = ROSTER_MEMO
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((k, r)) = kept.as_ref()
                && *k == key
            {
                return Ok(r.clone());
            }
        }
        let roster = Self::read_fresh(root)?;
        #[cfg(any(test, feature = "test-load-memo"))]
        if crate::load::memo_serves(root) {
            *ROSTER_MEMO
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((crate::load::memo_canonical(root), roster.clone()));
        }
        Ok(roster)
    }

    fn read_fresh(root: &Path) -> Result<Roster, String> {
        let path = root.join("Data/rules.xml");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let doc =
            roxmltree::Document::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut categories = Vec::new();
        for c in doc.descendants().filter(|n| n.has_tag_name("CATEGORIES")) {
            let names = c
                .children()
                .filter(|n| n.has_tag_name("CATEGORY"))
                .map(|n| match n.attribute("name") {
                    Some(name) => display(name),
                    None => n
                        .children()
                        .filter(|d| d.has_tag_name("DATA"))
                        .filter_map(|d| d.text())
                        .map(str::trim)
                        .collect::<Vec<_>>()
                        .join(" "),
                })
                .collect();
            categories.push(Category {
                id: c.attribute("id").unwrap_or_default().to_string(),
                title: c.attribute("title").unwrap_or_default().trim().to_string(),
                names,
            });
        }
        let tribes = doc
            .descendants()
            .find(|n| n.has_tag_name("TRIBES"))
            .ok_or("rules.xml has no TRIBES")?;
        let mut nations = Vec::new();
        for t in tribes.children().filter(|n| n.has_tag_name("TRIBE")) {
            let file = t
                .children()
                .find(|n| n.has_tag_name("FILE"))
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let path = root.join("tribes").join(&file);
            let nation = std::fs::read_to_string(&path).ok().and_then(|text| {
                let doc = roxmltree::Document::parse(&text).ok()?;
                let r = doc.root_element();
                Some(Nation {
                    name: r.attribute("name").unwrap_or_default().to_string(),
                    leaders: r
                        .descendants()
                        .filter(|n| n.has_tag_name("LEADER"))
                        .filter_map(|n| n.text())
                        .map(|s| s.trim().to_string())
                        .collect(),
                })
            });
            nations.push(nation.unwrap_or(Nation {
                name: file,
                leaders: Vec::new(),
            }));
        }
        Ok(Roster {
            categories,
            nations,
        })
    }

    /// The category of that `id`.
    pub fn category(&self, id: &str) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// The entries setting `setting` offers: its category's count, 0 when
    /// the page offers none.
    pub fn entries(&self, setting: usize) -> usize {
        if setting == PLAYERS || NOT_OFFERED.contains(&setting) {
            return 0;
        }
        CATEGORY
            .get(setting)
            .copied()
            .flatten()
            .and_then(|id| self.category(id))
            .map_or(0, |c| c.names.len())
    }

    /// `gameinfo_flags`' entries, one bit each, by position (the comment
    /// in the shipped file is not an entry; `docs/FORMATS.md`).
    pub fn flags(&self) -> &[String] {
        self.category("gameinfo_flags")
            .map_or(&[][..], |c| c.names.as_slice())
    }
}

/// A category entry's name as the page shows it: the `#ICONnn` prefix the
/// original draws an icon from is dropped.
fn display(name: &str) -> String {
    let s = name.trim();
    let s = s
        .strip_prefix("#ICON")
        .map(|r| r.trim_start_matches(|c: char| c.is_ascii_digit()))
        .unwrap_or(s);
    s.to_string()
}

impl Choices {
    /// No seat and every row on its first entry: the page's events build a
    /// lobby from here. Every byte is 0 but `ENDING_TECHNOLOGY`'s, whose
    /// first entry the block prints as 1 ([`entry`](Self::entry)).
    pub fn blank() -> Choices {
        let mut settings = [0; 30];
        settings[ENDING_TECHNOLOGY] = 1;
        Choices {
            settings,
            seed: 0,
            flags: 0,
            seats: Vec::new(),
        }
    }

    /// **The harness lobby** (run9, run53: seed 12345, Great Lakes, Small,
    /// a person's Nubians against the computer's British): the page's
    /// opening, so that the client's start is the one every walk is proved
    /// on (`docs/START.md` §7.4). It is [`harness_events`] on
    /// [`blank`](Self::blank).
    pub fn harness(roster: &Roster) -> Result<Choices, String> {
        let mut c = Choices::blank();
        for e in harness_events() {
            c.apply(&e, roster)?;
        }
        Ok(c)
    }

    /// **The entry a setting's row stands on.** A row's byte is its entry's
    /// index on every row but `ENDING_TECHNOLOGY`'s, whose byte is the index
    /// plus one (`SetupWin::setup_game@005b3860`): `endingtechs` opens on
    /// the Classical age, and the block's 1 is Classical.
    pub fn entry(&self, setting: usize) -> u8 {
        if setting == ENDING_TECHNOLOGY {
            self.settings[setting].saturating_sub(1)
        } else {
            self.settings[setting]
        }
    }

    /// One event. A value the page cannot hold is refused, and the
    /// choices are left as they were.
    pub fn apply(&mut self, e: &Event, roster: &Roster) -> Result<(), String> {
        let seat_of = |seats: &[Seat], s: usize| -> Result<(), String> {
            (s < seats.len())
                .then_some(())
                .ok_or(format!("no seat {s}"))
        };
        match e {
            Event::Set { setting, value } => {
                let n = roster.entries(*setting);
                if n == 0 {
                    return Err(format!(
                        "the page offers no {}",
                        SETTINGS.get(*setting).unwrap_or(&"?")
                    ));
                }
                if usize::from(*value) >= n {
                    return Err(format!(
                        "{} has {n} entries, not {value}",
                        SETTINGS[*setting]
                    ));
                }
                // **The two age rows** (`docs/LOBBY.md` §2.1). The end age's
                // byte is its entry's index plus one
                // (`SetupWin::setup_game@005b3860`), and the original's page
                // never holds an end age under the start age
                // (`SetupWin::process_combo_change@005b94a0`): a start past
                // the end takes the end up to it, All Technologies sets the
                // Information age, and an end under the start takes the
                // start down to it. A Random start moves nothing and is
                // moved by nothing.
                match *setting {
                    ENDING_TECHNOLOGY => {
                        if *value == EARLY_INFO_AGE {
                            return Err(
                                "ENDING_TECHNOLOGY's Early Info Age is flags bit 31, which the page does not hold"
                                    .into(),
                            );
                        }
                        let end = *value + 1;
                        let start = self.settings[STARTING_TECHNOLOGY];
                        self.settings[ENDING_TECHNOLOGY] = end;
                        if start > end
                            && start != RANDOM_AGE_ENTRY
                            && (start, end) != (ALL_TECHNOLOGIES, 7)
                        {
                            self.settings[STARTING_TECHNOLOGY] = end;
                        }
                    }
                    STARTING_TECHNOLOGY => {
                        let start = *value;
                        self.settings[STARTING_TECHNOLOGY] = start;
                        if start == ALL_TECHNOLOGIES {
                            self.settings[ENDING_TECHNOLOGY] = 7;
                        } else if start != RANDOM_AGE_ENTRY
                            && start > self.settings[ENDING_TECHNOLOGY]
                        {
                            self.settings[ENDING_TECHNOLOGY] = start;
                        }
                    }
                    _ => self.settings[*setting] = *value,
                }
            }
            Event::Seed(s) => self.seed = *s,
            Event::Flag { bit, on } => {
                if usize::from(*bit) >= roster.flags().len() {
                    return Err(format!(
                        "gameinfo_flags has {} entries, not bit {bit}",
                        roster.flags().len()
                    ));
                }
                if *on {
                    self.flags |= 1 << bit;
                } else {
                    self.flags &= !(1 << bit);
                }
            }
            Event::AddSeat => {
                if self.seats.len() >= MAX_SEATS {
                    return Err(format!("{MAX_SEATS} seats at most"));
                }
                let name = roster
                    .nations
                    .first()
                    .and_then(|n| n.leaders.first())
                    .cloned()
                    .unwrap_or_else(|| PERSON.to_string());
                self.seats.push(Seat {
                    human: false,
                    tribe: 0,
                    team: NO_TEAM,
                    handicap: 0,
                    name,
                });
            }
            Event::RemoveSeat => {
                self.seats.pop().ok_or("no seat to remove")?;
            }
            Event::Kind { seat, human } => {
                seat_of(&self.seats, *seat)?;
                self.seats[*seat].human = *human;
            }
            Event::Nation { seat, tribe } => {
                seat_of(&self.seats, *seat)?;
                let n = roster
                    .nations
                    .get(usize::from(*tribe))
                    .ok_or(format!("{} nations, not {tribe}", roster.nations.len()))?;
                let s = &mut self.seats[*seat];
                s.tribe = *tribe;
                if let (false, Some(l)) = (s.human, n.leaders.first()) {
                    s.name = l.clone();
                }
            }
            Event::Leader { seat, index } => {
                seat_of(&self.seats, *seat)?;
                let s = &mut self.seats[*seat];
                let l = roster
                    .nations
                    .get(usize::from(s.tribe))
                    .and_then(|n| n.leaders.get(*index))
                    .ok_or(format!("no leader {index} of nation {}", s.tribe))?;
                s.name = l.clone();
            }
            Event::Name { seat, name } => {
                seat_of(&self.seats, *seat)?;
                if !printable(name) {
                    return Err(format!("{name:?} is not a name the block can print"));
                }
                self.seats[*seat].name = name.clone();
            }
            Event::Team { seat, team } => {
                seat_of(&self.seats, *seat)?;
                if !(0..=NO_TEAM).contains(team) {
                    return Err(format!("team {team}: 0 to {NO_TEAM}, {NO_TEAM} none"));
                }
                self.seats[*seat].team = *team;
            }
            Event::Handicap { seat, handicap } => {
                seat_of(&self.seats, *seat)?;
                let n = roster.category("handicaps").map_or(0, |c| c.names.len()) as i32;
                if !(0..n).contains(handicap) {
                    return Err(format!("handicaps has {n} entries, not {handicap}"));
                }
                self.seats[*seat].handicap = *handicap;
            }
        }
        Ok(())
    }

    /// **Each slot's name in the game these choices open** (item 5545,
    /// `docs/CLIENT_INPUT.md` §117.6): `LeaderData::get_name@006daa70` over
    /// the eight slots. A person's is the name typed; a computer's is
    /// `Player::generate_name@006ee3c0`'s, whatever name its row holds here:
    /// of its nation's leaders, the one at the seed and the count of
    /// computers of that nation seated ahead, modulo their count. A slot no
    /// seat holds answers player 0's.
    pub fn names(&self, roster: &Roster) -> Vec<String> {
        let of = |who: usize, s: &Seat| {
            let ahead = &self.seats[..who];
            let before = ahead.iter().filter(|p| !p.human && p.tribe == s.tribe);
            let nation = roster.nations.get(usize::from(s.tribe));
            match nation.map(|n| n.leaders.as_slice()) {
                Some(l) if !s.human && !l.is_empty() => {
                    l[(self.seed as usize + before.count()) % l.len()].clone()
                }
                _ => s.name.clone(),
            }
        };
        let mut names: Vec<String> = self
            .seats
            .iter()
            .enumerate()
            .map(|(w, s)| of(w, s))
            .collect();
        let first = names.first().cloned().unwrap_or_default();
        names.resize(names.len().max(8), first);
        names
    }

    /// `PLAYERS` as the block prints it: the seats less one.
    pub fn players(&self) -> u8 {
        self.seats.len().saturating_sub(1) as u8
    }

    /// **The `GAME INFO` block** these choices print, in
    /// `GameInfo::log_data`'s order and the dump's indentation: the
    /// version, the thirty settings, the seed, the three checksum fields,
    /// the flags, and a `PLAYER` row a seat (`Player::log_data@006ee720`,
    /// which prints a seat only when its `flags & 1`).
    pub fn block(&self) -> String {
        let mut out = String::from("BEGIN GAME INFO\n BEGIN GAMEINFO\n");
        let mut line = |indent: usize, s: String| {
            out.push_str(&" ".repeat(indent));
            out.push_str(&s);
            out.push('\n');
        };
        line(2, format!("(Version: {VERSION_STRING})"));
        line(2, format!("(int) version {VERSION}"));
        for (i, k) in SETTINGS.iter().enumerate() {
            let v = if i == PLAYERS {
                self.players()
            } else {
                self.settings[i]
            };
            line(2, format!("{k} {v}"));
        }
        line(2, format!("(int)seed {}", self.seed));
        line(2, "checksum_deep 0".into());
        line(2, format!("checksum_window_size {CHECKSUM_WINDOW_SIZE}"));
        line(2, "checksum_failure_threshold 0".into());
        line(2, format!("flags {}", self.flags));
        for (who, s) in self.seats.iter().enumerate() {
            line(2, "BEGIN PLAYER".into());
            line(3, format!("flags {}", if s.human { 7 } else { 1 }));
            line(3, format!("tribe {}", s.tribe));
            line(3, format!("who {who}"));
            line(3, format!("team {}", s.team));
            line(3, format!("handicap {}", s.handicap));
            line(3, format!("play {who}"));
            line(3, "pauses 0".into());
            line(3, "diff 2".into());
            line(3, "pop_cap_frame 0".into());
            for k in SYNCED {
                line(3, format!("{k} 0"));
            }
            line(3, s.name.clone());
        }
        out
    }

    /// The `GAMEINFO` block's lines as [`block`](Self::block) writes them,
    /// indentation off: the text side of the counter, read by no parser.
    pub fn lines(&self) -> Vec<String> {
        self.block()
            .lines()
            .skip(2)
            .map(|l| l.trim_start_matches(' ').to_string())
            .collect()
    }

    /// The block, parsed as the dump's is.
    pub fn lobby(&self) -> Lobby {
        Lobby::parse(&self.block()).expect("the page's block parses")
    }
}

/// The ten counters `Player::log_data` prints after `pop_cap_frame`.
pub(crate) const SYNCED: [&str; 10] = [
    "synced_used_zoom_control",
    "synced_frames_zoomed_in",
    "synced_frames_zoomed_out",
    "synced_clicks",
    "synced_hotkeys",
    "synced_minimap_clicks",
    "synced_mainmap_clicks",
    "synced_cheated",
    "synced_control_groups_formed",
    "synced_control_groups_activated",
];

/// The fields a `PLAYER` row prints ahead of its name.
const ROW_KEYS: [&str; 9] = [
    "flags",
    "tribe",
    "who",
    "team",
    "handicap",
    "play",
    "pauses",
    "diff",
    "pop_cap_frame",
];

/// A name the block can print as its row's last line and read back: one
/// line, not empty, not led by a space, and not a key the row prints.
fn printable(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && !name.contains("  ")
        && name
            .chars()
            .all(|c| c != '\n' && c != '\r' && !c.is_control())
        && !name.starts_with("BEGIN")
        && !name.starts_with("END")
        && !ROW_KEYS.contains(&name.split(' ').next().unwrap_or(""))
        && !name.starts_with("synced_")
}

/// The harness lobby's events, in the page's order: every setting, the
/// seed, then the two seats — the person's typed name is run53's own,
/// `Player 1`.
pub fn harness_events() -> Vec<Event> {
    let values: [u8; 30] = [
        1, 14, 2, 0, 0, 2, 1, 0, 2, 1, 1, 3, 1, 5, 0, 0, 0, 1, 6, 1, 0, 5, 4, 8, 1, 3, 2, 0, 0, 0,
    ];
    let mut e: Vec<Event> = (0..30)
        .filter(|&i| i != PLAYERS && !NOT_OFFERED.contains(&i))
        .map(|i| Event::Set {
            setting: i,
            value: values[i],
        })
        .collect();
    e.push(Event::Seed(12345));
    e.extend([
        Event::AddSeat,
        Event::Kind {
            seat: 0,
            human: true,
        },
        Event::Nation { seat: 0, tribe: 4 },
        Event::Name {
            seat: 0,
            name: "Player 1".into(),
        },
        Event::AddSeat,
        Event::Nation { seat: 1, tribe: 11 },
        // `tribes/british.xml`'s fifth leader, the name run53's computer
        // prints.
        Event::Leader { seat: 1, index: 4 },
    ]);
    e
}

/// One block's fields, borrowed.
pub type Fields<'a> = Vec<(&'a str, &'a str)>;

/// **A lobby as its block prints it**: the `GAMEINFO` fields and each
/// `PLAYER` row's, in file order, as [`crate::gamelog::Log`] parses them —
/// `Initial::game_info` and `Initial::players`. Two lobbies are one when
/// both lists are equal: `same_lobby`'s key, and the rows besides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lobby {
    pub info: Vec<(String, String)>,
    pub players: Vec<Vec<(String, String)>>,
}

impl Lobby {
    /// From a text holding a `GAME INFO` block.
    pub fn parse(text: &str) -> Option<Lobby> {
        let log = crate::gamelog::Log::parse(text);
        let gi = log.root("GAME INFO")?.kid("GAMEINFO")?;
        let own = |f: Vec<(&str, &str)>| -> Vec<(String, String)> {
            f.into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        Some(Lobby {
            info: own(gi.fields().to_vec()),
            players: gi
                .kids("PLAYER")
                .map(|p| own(p.fields().to_vec()))
                .collect(),
        })
    }

    /// The `GAMEINFO` field `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.info
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The fields as [`crate::diff::from_lobby`] takes them.
    pub fn borrowed(&self) -> (Fields<'_>, Vec<Fields<'_>>) {
        fn b(f: &[(String, String)]) -> Vec<(&str, &str)> {
            f.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
        }
        (b(&self.info), self.players.iter().map(|p| b(p)).collect())
    }

    /// Every field where `self` and `other` part, as `record field: ours
    /// theirs` (`—` where a side has none): `GAMEINFO` first, then
    /// `PLAYER n`.
    pub fn partings(&self, other: &Lobby) -> Vec<String> {
        let mut out = Vec::new();
        let mut list = |rec: &str, a: &[(String, String)], b: &[(String, String)]| {
            for i in 0..a.len().max(b.len()) {
                let (x, y) = (a.get(i), b.get(i));
                if x != y {
                    let side = |f: Option<&(String, String)>| {
                        f.map_or("—".to_string(), |(k, v)| format!("{k} {v}"))
                    };
                    out.push(format!("{rec}: ours {} theirs {}", side(x), side(y)));
                }
            }
        };
        list("GAMEINFO", &self.info, &other.info);
        for i in 0..self.players.len().max(other.players.len()) {
            let none = Vec::new();
            list(
                &format!("PLAYER {i}"),
                self.players.get(i).unwrap_or(&none),
                other.players.get(i).unwrap_or(&none),
            );
        }
        out
    }
}

/// **The page's events for a lobby**: what a person does on the page to
/// set `lobby`'s choices, from [`Choices::blank`] — each offered setting,
/// the seed, each flag, then each seat: added, its kind, nation, team,
/// handicap and name (a nation's leader by its place when the name is one,
/// else typed). A field the page cannot set emits nothing; the block then
/// prints its own value, and a lobby that holds another parts on it.
pub fn events_for(lobby: &Lobby, roster: &Roster) -> Vec<Event> {
    let mut e = Vec::new();
    for (i, k) in SETTINGS.iter().enumerate() {
        if i == PLAYERS || NOT_OFFERED.contains(&i) {
            continue;
        }
        let Some(value) = lobby.get(k).and_then(|v| v.trim().parse::<u8>().ok()) else {
            continue;
        };
        // The end age's entry is its byte less one (`Choices::entry`); a
        // block that prints 0 names no entry and parts.
        let value = if i == ENDING_TECHNOLOGY {
            match value.checked_sub(1) {
                Some(v) => v,
                None => continue,
            }
        } else {
            value
        };
        e.push(Event::Set { setting: i, value });
    }
    if let Some(s) = lobby.get("(int)seed").and_then(|v| v.trim().parse().ok()) {
        e.push(Event::Seed(s));
    }
    let flags: u32 = lobby
        .get("flags")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    for bit in 0..32u8 {
        if flags & (1 << bit) != 0 {
            e.push(Event::Flag { bit, on: true });
        }
    }
    for (seat, row) in lobby.players.iter().enumerate() {
        let int = |key: &str| -> Option<i64> {
            row.iter()
                .find(|(k, _)| k == key)
                .and_then(|(_, v)| v.trim().parse().ok())
        };
        e.push(Event::AddSeat);
        let human = int("flags").is_some_and(|f| f & 4 != 0);
        e.push(Event::Kind { seat, human });
        let tribe = int("tribe").unwrap_or(0) as u8;
        e.push(Event::Nation { seat, tribe });
        if let Some(team) = int("team") {
            e.push(Event::Team {
                seat,
                team: team as i32,
            });
        }
        if let Some(handicap) = int("handicap") {
            e.push(Event::Handicap {
                seat,
                handicap: handicap as i32,
            });
        }
        // The name is the row's last line, which the parser splits at its
        // first space into a key and a value.
        if let Some((k, v)) = row.last().filter(|(k, _)| !ROW_KEYS.contains(&k.as_str())) {
            let name = if v.is_empty() {
                k.clone()
            } else {
                format!("{k} {v}")
            };
            let leaders = roster
                .nations
                .get(usize::from(tribe))
                .map_or(&[][..], |n| n.leaders.as_slice());
            match leaders.iter().position(|l| *l == name) {
                Some(index) if !human => e.push(Event::Leader { seat, index }),
                _ => e.push(Event::Name { seat, name }),
            }
        }
    }
    e
}

pub mod rule;
pub mod standard;

/// The kids of `GAME` that mark a start dump (`tools/start_lobbies.py`):
/// `GameLog::begin_game`'s records ahead of the first frame.
const START_KIDS: [&str; 4] = [
    "BEGIN WORLD",
    "BEGIN UNITDATA",
    "BEGIN BUILDDATA",
    "BEGIN FULL DUMP",
];

/// One lobby on disk: the `GAME INFO` block's text and every capture that
/// opens on it, by file name.
#[derive(Clone, Debug)]
pub struct OnDisk {
    pub block: String,
    /// The `GAMEINFO` block's lines, indentation off, as the scan read
    /// them: no parser between the file and these.
    pub lines: Vec<String>,
    pub captures: Vec<String>,
}

/// **The lobbies the batteries' rules enumerate**: the 161 of
/// [`rule::NAMES`], each read from its own file, in that order (the pass
/// of 2026-12-07, `docs/DECISIONS.md` entry 178 §2; item 5099 computed it
/// from the listing less the by-size dumps). A held-out row is an index
/// into this list and the sets are declared before their takes, so
/// nothing filed later enters it or moves a row. `Start:` and the
/// `Lobby:` counts keep [`lobbies_on_disk`]'s whole list.
pub fn rule_lobbies(dir: &Path) -> std::io::Result<Vec<OnDisk>> {
    rule_lobbies_of(dir, &rule::NAMES)
}

/// [`rule_lobbies`] over `names`: each file's own head, in the order
/// given, its name the lobby's one capture. A name that is gone, or is no
/// start dump, is an error that says which.
pub fn rule_lobbies_of(dir: &Path, names: &[&str]) -> std::io::Result<Vec<OnDisk>> {
    names
        .iter()
        .map(|name| {
            let path = dir.join(name);
            let said =
                |kind, why: String| std::io::Error::new(kind, format!("{}: {why}", path.display()));
            let (block, key) = head(&path)
                .map_err(|e| said(e.kind(), e.to_string()))?
                .ok_or_else(|| {
                    said(
                        std::io::ErrorKind::InvalidData,
                        "a rule's lobby, and no start dump".to_string(),
                    )
                })?;
            Ok(OnDisk {
                block,
                lines: key.split('\n').map(str::to_string).collect(),
                captures: vec![(*name).to_string()],
            })
        })
        .collect()
}

/// **[`rule_lobbies`]' count**, frozen: the 161 lobbies every battery's
/// rule was declared over (item 5099), the length of [`rule::NAMES`].
pub const RULE_LOBBIES: usize = rule::NAMES.len();

/// **The lobbies on disk with a `[Start Game]` dump**
/// (`tools/start_lobbies.py`'s scan, `docs/START.md` §5): every
/// `gamelog-*.txt` under `dir` whose `GAME` carries start records ahead of
/// its first frame, grouped by its `GAMEINFO` block's text, in the order of
/// each group's first capture. Each file is read only to that point.
///
/// Only the captures `ledger` puts in the corpus are read
/// ([`crate::corpus`]): a test pins this count, so a capture another
/// worktree filed and the tree's `docs/RUNS.md` does not head is skipped
/// and named, never counted (the pass of 2026-11-13).
pub fn lobbies_on_disk(dir: &Path, ledger: &crate::corpus::Ledger) -> std::io::Result<Vec<OnDisk>> {
    let names = crate::corpus::listed(dir, ledger, crate::corpus::is_gamelog)?.kept;
    let mut out: Vec<OnDisk> = Vec::new();
    let mut key_at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for name in names {
        let Some((block, key)) = head(&dir.join(&name))? else {
            continue;
        };
        match key_at.get(&key) {
            Some(&i) => out[i].captures.push(name),
            None => {
                key_at.insert(key.clone(), out.len());
                out.push(OnDisk {
                    block,
                    lines: key.split('\n').map(str::to_string).collect(),
                    captures: vec![name],
                });
            }
        }
    }
    Ok(out)
}

/// A capture's `GAME INFO` block and its `GAMEINFO` key, when it is a
/// start dump: the text from `BEGIN GAME INFO` to `BEGIN GAME`, and the
/// `GAMEINFO` block's lines with their indentation off.
fn head(path: &Path) -> std::io::Result<Option<(String, String)>> {
    let mut r = std::io::BufReader::new(crate::capture::open(path)?);
    let mut raw = Vec::new();
    let (mut block, mut key) = (String::new(), Vec::<String>::new());
    let (mut in_root, mut info_depth, mut in_game) = (false, None::<usize>, false);
    loop {
        raw.clear();
        if r.read_until(b'\n', &mut raw)? == 0 {
            return Ok(None);
        }
        let line: String = raw
            .iter()
            .map(|&b| b as char)
            .collect::<String>()
            .trim_end_matches(['\r', '\n'])
            .to_string();
        let body = line.trim_start_matches(' ');
        let indent = line.len() - body.len();
        if body.starts_with("BEGIN FRAME") {
            return Ok(None);
        }
        if in_game {
            if indent >= 1 && START_KIDS.contains(&body) {
                return Ok((!key.is_empty()).then(|| (block, key.join("\n"))));
            }
            continue;
        }
        if line == "BEGIN GAME" {
            in_game = true;
            in_root = false;
            continue;
        }
        if line == "BEGIN GAME INFO" {
            in_root = true;
        } else if indent == 0 {
            in_root = false;
        }
        if !in_root {
            continue;
        }
        block.push_str(&line);
        block.push('\n');
        match info_depth {
            Some(d) if indent > d => key.push(body.to_string()),
            Some(_) => info_depth = None,
            None => {}
        }
        if body == "BEGIN GAMEINFO" && key.is_empty() {
            info_depth = Some(indent);
        }
    }
}

/// **The lobby page's counter** (item 4184, `docs/LOBBY.md` §5): the
/// lobbies on disk with a `[Start Game]` dump whose `GAMEINFO` block the
/// page's events ([`events_for`] on [`Choices::blank`]) reproduce field for
/// field — `GAMEINFO`'s and every `PLAYER` row's — of
/// [`crate::diff::START_LOBBIES`]. The harness lobby is first, and its
/// start built from the page is the built one
/// (`tests::the_page_s_harness_lobby_builds_the_built_start`). 163 at item
/// 5099: run2113's and run2114's lobbies, the client's own drafts; 164 at
/// item 5107 (run2219).
pub const LOBBY_PAGE: usize = 161 + 3;

/// **The page's starts** (item 4215, `docs/LOBBY.md` §5): the lobbies on
/// disk whose start built from the page's choices
/// ([`crate::free::FreeRunner::from_choices`]) is the lobby's built start
/// ([`crate::free::FreeRunner::from_lobby`] on its capture), whole, on
/// frame 0 and again after [`LOBBY_WALK`] frames, of
/// [`crate::diff::START_LOBBIES`]. 163 at item 5099 (run2113, run2114);
/// 164 at item 5107 (run2219).
pub const LOBBY_STARTS: usize = 161 + 3;

/// The frames [`LOBBY_STARTS`] walks each start before comparing again.
pub const LOBBY_WALK: usize = 600;

/// **The page's starts from the install alone** (item 4780,
/// `docs/START.md` §5): the lobbies on disk whose page choices the client
/// opens (`World::open_game` of `Game::Page`, the window's Start) and
/// walks [`LOBBY_WALK`] frames with its logs directory empty, of
/// [`crate::diff::START_LOBBIES`]. Counted by the client crate's
/// `lobby::tests::every_lobby_starts_from_the_install_alone`; 0 -> 161 at
/// item 4780; 163 at item 5099 (run2113, run2114); 164 at item 5107
/// (run2219).
pub const LOBBY_FROM_INSTALL: usize = 161 + 3;

/// **The map scripts a whole game is walked on** (item 4799,
/// `docs/START.md` §5): the fifteen styles the `Mapgen:` line composes,
/// by `MAP_STYLE` — Great Lakes, East Indies, Great Sahara, Southwest
/// Mesa, Old World, Amazon Basin, Himalayas, African Watering Hole,
/// Mediterranean, Australian Outback, New World, Colonial Powers, East
/// Meets West, Sea Power, Nile Delta. British Isles (22) and Warring
/// States (15), the mask ports, are not on the line.
pub const WHOLE_GAME_STYLES: [i32; 15] = [14, 18, 7, 10, 6, 8, 9, 11, 12, 13, 16, 17, 19, 20, 21];

/// The frames a whole game is walked: the long captures' 24,000, past
/// which no recorded game of the corpus runs (`Endpoint 24001`).
pub const WHOLE_GAME_WALK: usize = 24_000;

/// **A whole game from the page, on each map** (item 4799, `docs/START.md`
/// §5): of [`WHOLE_GAME_STYLES`], the maps whose first lobby on disk the
/// client opens from its page choices (`World::open_game` of `Game::Page`,
/// the logs directory empty) and walks [`WHOLE_GAME_WALK`] frames, or to
/// the game's end, with no panic. Counted by the client crate's
/// `lobby::tests::a_whole_game_from_the_page_on_each_map`; 0 -> 15 at item
/// 4799.
pub const LOBBY_WHOLE_GAMES: usize = 15;

/// **The walks that end, and on what frame** (item 4799), `(MAP_STYLE,
/// frame)`: every map of [`LOBBY_WHOLE_GAMES`] whose walk stops on
/// `Sim::game_over` before [`WHOLE_GAME_WALK`]. Great Sahara's lobby (run1000,
/// `GreatSaharaGermanTier3`) ends on 19,484, the frame the original's own
/// game of that lobby closes after (`gamelog-run1000b-…-24k-trace.txt`: its
/// last `BEGIN FRAME 19484`, then `GameInfo closing`).
pub const WHOLE_GAME_ENDS: [(i32, i64); 1] = [(7, 19_484)];

#[cfg(test)]
mod tests {
    use super::*;

    fn roster() -> Option<Roster> {
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return None;
        };
        Some(Roster::read(Path::new(&root)).expect("the install's roster"))
    }

    /// A start dump's head as [`head`] reads one, its `GAMEINFO` the one
    /// line `key`.
    fn start_dump(dir: &Path, name: &str, key: &str) {
        let text = format!(
            "BEGIN GAME INFO\n  BEGIN GAMEINFO\n    {key}\n  END GAMEINFO\nEND GAME INFO\nBEGIN GAME\n  BEGIN WORLD\n"
        );
        std::fs::write(dir.join(name), text).expect("a scratch dump");
    }

    /// **A dump filed later moves no row of a rule** (the pass of
    /// 2026-12-07, `docs/DECISIONS.md` entry 178 §2). Two lobbies stand;
    /// then three dumps are filed that each sort ahead of them: a new
    /// lobby under the by-size name, a new lobby under another name, and a
    /// second capture of the first lobby. The listing less the by-size
    /// dumps, item 5099's mend, puts the stranger in row 0; the named list
    /// reads what it read.
    #[test]
    fn a_dump_filed_later_moves_no_row_of_a_rule() {
        let dir = std::env::temp_dir().join(format!(
            "attrition-rule-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).expect("a temp directory");
        let names = ["gamelog-run316-a.txt", "gamelog-run347-b.txt"];
        start_dump(&dir, names[0], "MAP_STYLE 1");
        start_dump(&dir, names[1], "MAP_STYLE 2");
        let ledger = crate::corpus::Ledger::parse("");
        let keys =
            |l: Vec<OnDisk>| -> Vec<String> { l.iter().map(|l| l.lines.join("|")).collect() };
        let less_by_size = |dir: &Path| -> Vec<String> {
            keys(
                lobbies_on_disk(dir, &ledger)
                    .expect("the listing")
                    .into_iter()
                    .filter(|l| !l.captures.iter().all(|c| c.contains("-bysize-")))
                    .collect(),
            )
        };
        let before = keys(rule_lobbies_of(&dir, &names).expect("two start dumps"));
        assert_eq!(before, ["MAP_STYLE 1", "MAP_STYLE 2"]);
        assert_eq!(
            less_by_size(&dir),
            before,
            "the two agree before anything is filed"
        );

        start_dump(&dir, "gamelog-run1500-bysize-c.txt", "MAP_STYLE 3");
        start_dump(&dir, "gamelog-run1501-another-kind.txt", "MAP_STYLE 4");
        start_dump(&dir, "gamelog-run1502-a-again.txt", "MAP_STYLE 1");
        assert_eq!(
            less_by_size(&dir),
            ["MAP_STYLE 4", "MAP_STYLE 1", "MAP_STYLE 2"],
            "the listing shifts on a start dump of any other name"
        );
        let after = rule_lobbies_of(&dir, &names).expect("the same two");
        assert_eq!(after[0].captures, [names[0]]);
        assert_eq!(keys(after), before, "the named list does not");
        let gone = rule_lobbies_of(&dir, &["gamelog-run9-gone.txt"]).expect_err("no such file");
        assert!(gone.to_string().contains("gamelog-run9-gone.txt"), "{gone}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **The rule's names are start dumps of as many lobbies**, each in
    /// this tree's corpus under its own name, in the listing's order by
    /// name: the order the rows were declared in. Every lane gate runs it
    /// (`tools/release_gate.py`, `LANE_PINS`).
    #[test]
    fn the_rule_s_names_are_start_dumps_of_as_many_lobbies() {
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let lobbies = rule_lobbies(&dir).expect("every name a start dump on disk");
        assert_eq!(lobbies.len(), RULE_LOBBIES);
        assert_eq!(RULE_LOBBIES, 161, "the rows are of 161");
        let distinct: std::collections::BTreeSet<&Vec<String>> =
            lobbies.iter().map(|l| &l.lines).collect();
        assert_eq!(distinct.len(), RULE_LOBBIES, "two names of one lobby");
        assert!(rule::NAMES.is_sorted(), "the listing's order, by name");
        let listing = lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree()).expect("the logs");
        for l in &lobbies {
            assert!(
                listing
                    .iter()
                    .any(|o| o.lines == l.lines && o.captures.contains(&l.captures[0])),
                "{}: not in this tree's corpus under its lobby",
                l.captures[0]
            );
        }
    }

    /// **The counter**: every lobby on disk, set on a blank page by the
    /// events a person makes, printed and parsed as the dump's block is,
    /// against that block field for field. The harness lobby first.
    #[test]
    fn the_page_sets_every_lobby_on_disk() {
        let Some(roster) = roster() else { return };
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let lobbies = lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree()).expect("the logs");
        assert_eq!(
            lobbies.len(),
            crate::diff::START_LOBBIES,
            "tools/start_lobbies.py's count. A start dump this tree heads is a new lobby, and these \
             move with it: diff::START_LOBBIES and START_BUILT, lobby::LOBBY_PAGE, LOBBY_STARTS and \
             LOBBY_FROM_INSTALL, client::opening::CAPITAL_IN_FRAME, and diff::transfer's pairs with \
             any dump that prints the leaders record. The batteries' rows read lobby::rule::NAMES \
             and do not move"
        );
        let harness = lobbies
            .iter()
            .position(|l| l.captures.iter().any(|c| c == crate::script::LOBBY_DUMP))
            .expect("the harness lobby is on disk");
        let mut order: Vec<usize> = vec![harness];
        order.extend((0..lobbies.len()).filter(|&i| i != harness));
        let (mut set, mut parted, mut opening) = (0, Vec::new(), false);
        for (n, &i) in order.iter().enumerate() {
            let theirs = Lobby::parse(&lobbies[i].block).expect("the dump's block parses");
            let mut ours = Choices::blank();
            let refused: Vec<String> = events_for(&theirs, &roster)
                .iter()
                .filter_map(|e| ours.apply(e, &roster).err())
                .collect();
            let mut p = ours.lobby().partings(&theirs);
            let text = ours.lines();
            if text != lobbies[i].lines {
                let at = (0..text.len().max(lobbies[i].lines.len()))
                    .find(|&k| text.get(k) != lobbies[i].lines.get(k))
                    .unwrap();
                p.push(format!(
                    "text line {at}: ours {:?} theirs {:?}",
                    text.get(at),
                    lobbies[i].lines.get(at)
                ));
            }
            if n == 0 {
                let fields = theirs.info.len() + theirs.players.iter().map(Vec::len).sum::<usize>();
                println!(
                    "the parser reads {fields} fields of the block's {} lines (less {} `BEGIN PLAYER`); \
                     first fields {:?}",
                    lobbies[i].lines.len(),
                    theirs.players.len(),
                    &theirs.info[..3]
                );
            }
            if n == 0 {
                opening = Choices::harness(&roster).ok() == Some(ours.clone());
            }
            if p.is_empty() && refused.is_empty() {
                set += 1;
            } else {
                parted.push(format!(
                    "{}: refused {refused:?}; {}",
                    lobbies[i].captures[0],
                    p.join("; ")
                ));
            }
        }
        for p in &parted {
            println!("parted: {p}");
        }
        println!("the page sets {set} of {} lobbies", lobbies.len());
        assert!(opening, "the harness lobby's events are the page's opening");
        assert!(parted.is_empty() || !parted[0].contains(crate::script::LOBBY_DUMP));
        assert_eq!(set, LOBBY_PAGE, "LOBBY_PAGE; parted: {parted:#?}");
    }

    /// **The names of every capture on disk** (item 5545): each `GAME INFO`
    /// block's `PLAYER` rows end on the name the game gave the seat, and
    /// [`Choices::names`] gives the same from the choices with every
    /// computer's own name struck out. Every capture that prints the block
    /// is read, not the start dumps alone: those hold no seat that is not
    /// its nation's first, which one of the rule's two terms is about.
    #[test]
    fn the_names_of_every_capture_on_disk() {
        use std::io::Read;
        let Some(roster) = roster() else { return };
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let ledger = crate::corpus::Ledger::of_tree();
        let files =
            crate::corpus::listed(&dir, ledger, crate::corpus::is_gamelog).expect("the logs");
        let (mut computers, mut later, mut parted) = (0, 0, Vec::new());
        let mut seeds = std::collections::BTreeSet::new();
        let mut blocks = std::collections::BTreeSet::new();
        let mut read = 0;
        for name in &files.kept {
            // The block is the file's head, some 6 KB for eight seats.
            let mut raw = Vec::new();
            let file = crate::capture::open(dir.join(name)).expect("a capture");
            file.take(1 << 16).read_to_end(&mut raw).expect("a head");
            let text: String = raw
                .iter()
                .filter(|&&b| b != b'\r')
                .map(|&b| b as char)
                .collect();
            let Some((_, rest)) = text.split_once("BEGIN GAME INFO\n") else {
                continue;
            };
            let Some((block, _)) = rest.split_once("\nBEGIN GAME\n") else {
                continue;
            };
            read += 1;
            if !blocks.insert(block.to_string()) {
                continue;
            }
            let Some(theirs) = Lobby::parse(&format!("BEGIN GAME INFO\n{block}\n")) else {
                panic!("{name}: a block that does not parse");
            };
            let mut c = Choices::blank();
            for e in events_for(&theirs, &roster) {
                let _ = c.apply(&e, &roster);
            }
            // The rows' own, before they are struck: what the dump printed.
            let printed: Vec<String> = c.seats.iter().map(|s| s.name.clone()).collect();
            for s in c.seats.iter_mut().filter(|s| !s.human) {
                s.name = "struck".into();
            }
            let ours = c.names(&roster);
            assert_eq!(ours.len(), 8);
            for (who, s) in c.seats.iter().enumerate() {
                if !s.human {
                    computers += 1;
                    seeds.insert(c.seed);
                    let same = |p: &&Seat| !p.human && p.tribe == s.tribe;
                    later += usize::from(c.seats[..who].iter().any(|p| same(&p)));
                }
                if ours[who] != printed[who] {
                    parted.push(format!(
                        "{} seat {who}: ours {} theirs {}",
                        name, ours[who], printed[who]
                    ));
                }
            }
            assert!(ours[c.seats.len()..].iter().all(|n| *n == ours[0]));
        }
        println!(
            "{read} captures of {} blocks, {computers} computers' seats, {later} not their nation's first, seeds {seeds:?}",
            blocks.len()
        );
        assert!(parted.is_empty(), "{parted:#?}");
        // The rule's two terms are each asked by some row.
        assert!(later > 0 && seeds.len() >= 3, "{later} {seeds:?}");
    }

    /// **The comparison can fail**: one event bent — the computer's nation
    /// on the harness lobby — and the block parts on that row's `tribe`
    /// and its name, and nothing else.
    #[test]
    fn a_bent_event_parts_the_lobby() {
        let Some(roster) = roster() else { return };
        let want = Choices::harness(&roster).unwrap().lobby();
        let mut c = Choices::blank();
        for e in harness_events() {
            let e = match e {
                Event::Nation { seat: 1, .. } => Event::Nation { seat: 1, tribe: 10 },
                Event::Leader { seat: 1, index } => Event::Leader {
                    seat: 1,
                    index: index % 2,
                },
                e => e,
            };
            c.apply(&e, &roster).unwrap();
        }
        let p = c.lobby().partings(&want);
        assert_eq!(p.len(), 2, "{p:#?}");
        assert!(
            p[0].starts_with("PLAYER 1: ours tribe 10 theirs tribe 11"),
            "{p:#?}"
        );
        // And a typed seed alone parts on the seed.
        let mut c = Choices::harness(&roster).unwrap();
        c.apply(&Event::Seed(12346), &roster).unwrap();
        assert_eq!(
            c.lobby().partings(&want),
            ["GAMEINFO: ours (int)seed 12346 theirs (int)seed 12345"]
        );
    }

    /// **The harness lobby's start, built from the page, is the built
    /// start**: the page's opening through [`crate::free::FreeRunner::from_choices`]
    /// against [`crate::free::FreeRunner::from_lobby`] on run53's own block
    /// — the start `START_WALKED` walks 24,000 of 24,000 frames from — the
    /// whole `Sim` compared by its `{:?}` print, and both stepped 40 frames
    /// (the first frame the walk once parted on, `docs/START.md` §7.2).
    /// Bent once: a typed seed one off builds another start.
    #[test]
    fn the_page_s_harness_lobby_builds_the_built_start() {
        let Some(roster) = roster() else { return };
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(dump) = crate::testenv::dump(crate::script::LOBBY_DUMP) else {
            eprintln!(
                "skipping: no {} (set RON_GAMELOG_DIR)",
                crate::script::LOBBY_DUMP
            );
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let tuning = sim::Tuning::RON;
        let page = Choices::harness(&roster).unwrap();
        let (mut ours, notes) = crate::free::FreeRunner::from_choices(&loaded, &page, tuning);
        let mut theirs =
            crate::free::FreeRunner::from_lobby(&loaded, Path::new(&dump), tuning).unwrap();
        println!("the walk's notes: {notes:?}");
        let print = |r: &crate::free::FreeRunner| format!("{:?}", r.sim());
        assert!(
            print(&ours) == print(&theirs),
            "the page's start parts from run53's"
        );
        for _ in 0..40 {
            ours.step();
            theirs.step();
        }
        assert!(print(&ours) == print(&theirs), "frame 40 parts");
        let mut bent = page.clone();
        bent.apply(&Event::Seed(12346), &roster).unwrap();
        let (bent, _) = crate::free::FreeRunner::from_choices(&loaded, &bent, tuning);
        let fresh = crate::free::FreeRunner::from_lobby(&loaded, Path::new(&dump), tuning).unwrap();
        assert!(
            print(&bent) != print(&fresh),
            "a bent seed builds the same start"
        );
    }

    /// **The page starts every lobby on disk** (item 4215, `docs/LOBBY.md`
    /// §5): each lobby set on a blank page by [`events_for`], started
    /// through [`crate::free::FreeRunner::from_choices`], against
    /// [`crate::free::FreeRunner::from_lobby`] on the lobby's first
    /// capture — the built start the start track scores — the whole `Sim`
    /// compared by its `{:?}` print on frame 0, then both walked
    /// [`LOBBY_WALK`] frames and compared again. `RON_LOBBY_ONLY=<name>`
    /// takes the lobbies whose first capture's name holds it.
    #[test]
    fn the_page_starts_every_lobby_on_disk() {
        let Some(roster) = roster() else { return };
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let tuning = sim::Tuning::RON;
        let lobbies = lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree()).expect("the logs");
        assert_eq!(lobbies.len(), crate::diff::START_LOBBIES);
        let only = std::env::var("RON_LOBBY_ONLY").ok();
        let first_line = |a: &str, b: &str| -> String {
            let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
            let k = (0..a.len().max(b.len()))
                .find(|&k| a.get(k) != b.get(k))
                .unwrap_or(0);
            format!("line {k}: ours {:?} theirs {:?}", a.get(k), b.get(k))
        };
        let selected: Vec<&_> = lobbies
            .iter()
            .filter(|l| only.as_deref().is_none_or(|o| l.captures[0].contains(o)))
            .collect();
        let tried = selected.len();
        let workers = std::env::var("RON_TEST_CPU")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&n| n >= 1)
            .unwrap_or(1)
            .min(tried.max(1));
        struct LobbyOutcome {
            started: bool,
            ground: bool,
            seed: bool,
            msg: String,
        }
        let next_idx = std::sync::atomic::AtomicUsize::new(0);
        let slots: Vec<std::sync::Mutex<Option<LobbyOutcome>>> =
            (0..tried).map(|_| std::sync::Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            let slots_ref = &slots;
            let next_ref = &next_idx;
            let selected_ref = &selected;
            let loaded_ref = &loaded;
            let roster_ref = &roster;
            let inst_ref = &inst;
            let dir_ref = &dir;
            let mut handles = Vec::with_capacity(workers);
            for _ in 0..workers {
                handles.push(scope.spawn(move || {
                    use std::fmt::Write;
                    let mut buf_a = String::new();
                    let mut buf_b = String::new();
                    loop {
                        let idx = next_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if idx >= selected_ref.len() {
                            break;
                        }
                        let l = selected_ref[idx];
                        let name = &l.captures[0];
                        let t0 = std::time::Instant::now();
                        let theirs_block = Lobby::parse(&l.block).expect("the dump's block parses");
                        let mut page = Choices::blank();
                        for e in events_for(&theirs_block, roster_ref) {
                            page.apply(&e, roster_ref).expect("the page takes the lobby");
                        }
                        let (mut ours, notes) =
                            crate::free::FreeRunner::from_choices(loaded_ref, &page, tuning);
                        let mut theirs = crate::free::FreeRunner::from_lobby(
                            loaded_ref,
                            &dir_ref.join(name),
                            tuning,
                        )
                        .unwrap();
                        let style = theirs_block.get("MAP_STYLE").unwrap_or("?").to_string();
                        // The ground the client draws (`FreeRunner::ground`) against
                        // the dump's: `WORLD seed`, and the tileset `init_map_data`'s
                        // draw left, stepped back from the `map.cpp` 7805 word where
                        // the capture prints one.
                        let world_seed: Option<i64> =
                            crate::capture::indexed::IndexedCapture::open(dir_ref.join(name))
                                .unwrap()
                                .with_replay_initial(|init| {
                                    init.world
                                        .iter()
                                        .find(|(k, _)| *k == "seed")
                                        .and_then(|(_, v)| v.trim().parse().ok())
                                })
                                .unwrap();
                        let word_7805 = crate::mapgen::start_head(&dir_ref.join(name))
                            .unwrap()
                            .and_then(|h| {
                                crate::mapgen::start_grid(&h)
                                    .at("map.cpp", 7805)
                                    .map(|r| r.2)
                            });
                        let file = theirs_block
                            .get("MAP_STYLE")
                            .and_then(|v| v.trim().parse().ok())
                            .and_then(crate::mapgen::lakes::Style::of)
                            .expect("a composed style")
                            .file();
                        let chances = crate::mapgen::tile_chances(inst_ref.root(), file).unwrap();
                        let tileset = match &chances[..] {
                            [(only, _)] => Some(only.clone()),
                            _ => word_7805.and_then(|w| crate::mapgen::tileset_before(&chances, w)),
                        };
                        let ground = ours.ground().map(|(t, s)| (t.to_string(), s));
                        let outcome = if world_seed.is_some_and(|w| {
                            ground.as_ref().map(|g| i64::from(g.1)) != Some(w)
                        }) || ground.is_none()
                            || tileset
                                .as_ref()
                                .is_some_and(|t| Some(t) != ground.as_ref().map(|g| &g.0))
                            || ours.ground() != theirs.ground()
                        {
                            LobbyOutcome {
                                started: false,
                                ground: false,
                                seed: false,
                                msg: format!(
                                    "{name} (style {style}): the ground ours {ground:?} theirs seed {world_seed:?} tileset {tileset:?}"
                                ),
                            }
                        } else {
                            buf_a.clear();
                            buf_b.clear();
                            let _ = write!(&mut buf_a, "{:?}", ours.sim());
                            let _ = write!(&mut buf_b, "{:?}", theirs.sim());
                            if buf_a != buf_b {
                                LobbyOutcome {
                                    started: false,
                                    ground: tileset.is_some(),
                                    seed: world_seed.is_some(),
                                    msg: format!(
                                        "{name} (style {style}): frame 0 {}",
                                        first_line(&buf_a, &buf_b)
                                    ),
                                }
                            } else {
                                let mut at = None;
                                for f in 1..=LOBBY_WALK {
                                    ours.step();
                                    theirs.step();
                                    if f == LOBBY_WALK {
                                        buf_a.clear();
                                        buf_b.clear();
                                        let _ = write!(&mut buf_a, "{:?}", ours.sim());
                                        let _ = write!(&mut buf_b, "{:?}", theirs.sim());
                                        if buf_a != buf_b {
                                            at = Some(first_line(&buf_a, &buf_b));
                                        }
                                    }
                                }
                                match at {
                                    Some(p) => LobbyOutcome {
                                        started: false,
                                        ground: tileset.is_some(),
                                        seed: world_seed.is_some(),
                                        msg: format!(
                                            "{name} (style {style}): frame {LOBBY_WALK} {p}"
                                        ),
                                    },
                                    None => LobbyOutcome {
                                        started: true,
                                        ground: tileset.is_some(),
                                        seed: world_seed.is_some(),
                                        msg: format!(
                                            "started: {name} (style {style}) in {:.1} s; notes {notes:?}",
                                            t0.elapsed().as_secs_f64()
                                        ),
                                    },
                                }
                            }
                        };
                        *slots_ref[idx].lock().unwrap() = Some(outcome);
                    }
                }));
            }
            for h in handles {
                h.join().unwrap();
            }
        });
        let outcomes: Vec<Option<LobbyOutcome>> =
            slots.into_iter().map(|m| m.into_inner().unwrap()).collect();
        let (mut started, mut parted) = (0, Vec::new());
        let (mut grounds, mut seeds) = (0, 0);
        for outcome in outcomes.into_iter().flatten() {
            grounds += usize::from(outcome.ground);
            seeds += usize::from(outcome.seed);
            if outcome.started {
                started += 1;
                println!("{}", outcome.msg);
            } else {
                parted.push(outcome.msg);
            }
        }
        for p in &parted {
            println!("parted: {p}");
        }
        println!(
            "the page starts {started} of {tried} lobbies; the ground's seed dump-backed on \
             {seeds}, its tileset on {grounds}"
        );
        if only.is_none() {
            assert_eq!(started, LOBBY_STARTS, "LOBBY_STARTS; parted: {parted:#?}");
        }
    }

    /// **The starts' comparison can fail** (item 4215): East Indies'
    /// first lobby set on the page, then one choice bent — the seed one on,
    /// and the difficulty — and each bent page's start compared with the
    /// built start as [`the_page_starts_every_lobby_on_disk`] compares it,
    /// on frame 0 and after [`LOBBY_WALK`] frames.
    #[test]
    fn a_bent_page_parts_the_east_indies_start() {
        let Some(roster) = roster() else { return };
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let tuning = sim::Tuning::RON;
        let lobbies = lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree()).expect("the logs");
        let l = lobbies
            .iter()
            .find(|l| {
                Lobby::parse(&l.block).and_then(|b| b.get("MAP_STYLE").map(str::to_string))
                    == Some("18".into())
            })
            .expect("an East Indies lobby on disk");
        let block = Lobby::parse(&l.block).unwrap();
        let mut page = Choices::blank();
        for e in events_for(&block, &roster) {
            page.apply(&e, &roster).unwrap();
        }
        let print = |r: &crate::free::FreeRunner| format!("{:?}", r.sim());
        let parts = |page: &Choices| -> (bool, bool) {
            let (mut ours, _) = crate::free::FreeRunner::from_choices(&loaded, page, tuning);
            let mut theirs =
                crate::free::FreeRunner::from_lobby(&loaded, &dir.join(&l.captures[0]), tuning)
                    .unwrap();
            let zero = print(&ours) != print(&theirs);
            for _ in 0..LOBBY_WALK {
                ours.step();
                theirs.step();
            }
            (zero, print(&ours) != print(&theirs))
        };
        assert_eq!(parts(&page), (false, false), "{}", l.captures[0]);
        let seed: u32 = block.get("(int)seed").unwrap().trim().parse().unwrap();
        let mut bent = page.clone();
        bent.apply(&Event::Seed(seed.wrapping_add(1)), &roster)
            .unwrap();
        assert_eq!(parts(&bent), (true, true), "the seed one on");
        let difficulty: u8 = block.get("DIFFICULTY").unwrap().trim().parse().unwrap();
        let setting = SETTINGS.iter().position(|s| *s == "DIFFICULTY").unwrap();
        let mut bent = page.clone();
        bent.apply(
            &Event::Set {
                setting,
                value: (difficulty + 1) % 6,
            },
            &roster,
        )
        .unwrap();
        assert_eq!(parts(&bent), (true, true), "the difficulty one on");
    }

    /// The page refuses what it cannot hold, and leaves the choices.
    #[test]
    fn the_page_refuses_what_it_cannot_hold() {
        let Some(roster) = roster() else { return };
        let mut c = Choices::harness(&roster).unwrap();
        let before = c.clone();
        let n = roster.entries(1);
        assert!(n > 14, "mapstyles has Great Lakes");
        for bad in [
            Event::Set {
                setting: 1,
                value: n as u8,
            },
            Event::Set {
                setting: PLAYERS,
                value: 1,
            },
            Event::Set {
                setting: 27,
                value: 0,
            },
            Event::Nation { seat: 2, tribe: 0 },
            Event::Nation {
                seat: 0,
                tribe: roster.nations.len() as u8,
            },
            Event::Name {
                seat: 0,
                name: "tribe 3".into(),
            },
            Event::Name {
                seat: 0,
                name: String::new(),
            },
            Event::Team { seat: 0, team: 9 },
            Event::Flag { bit: 31, on: true },
        ] {
            assert!(c.apply(&bad, &roster).is_err(), "{bad:?} was let through");
        }
        assert_eq!(c, before);
        for _ in 2..MAX_SEATS {
            c.apply(&Event::AddSeat, &roster).unwrap();
        }
        assert!(c.apply(&Event::AddSeat, &roster).is_err());
        assert_eq!(c.lobby().get("PLAYERS"), Some("7"));
    }

    /// **The two age rows are tied as the original's page ties them**
    /// (`docs/LOBBY.md` §2.1; item 5388, arm a). The survey's lobby s038
    /// presses the end age's third entry and then the start age's fourth,
    /// Gunpowder twice: the block reads `ENDING_TECHNOLOGY 3`, the entry's
    /// index plus one, never 2, on which `TypeData::get_preq`'s span is 0.
    /// Then every state the two rows' events reach from the harness lobby,
    /// each asserted to be one the original's page can hold: the end age 1
    /// to 7 and not under the start age, All Technologies with 7, or a
    /// Random start.
    #[test]
    fn the_age_rows_are_tied() {
        let Some(roster) = roster() else { return };
        let set = |c: &mut Choices, setting: usize, value: u8| {
            c.apply(&Event::Set { setting, value }, &roster)
        };
        let ages = |c: &Choices| {
            (
                c.settings[STARTING_TECHNOLOGY],
                c.settings[ENDING_TECHNOLOGY],
            )
        };
        let mut c = Choices::harness(&roster).unwrap();
        assert_eq!(
            ages(&c),
            (0, 7),
            "the harness lobby, Ancient to Information"
        );
        set(&mut c, ENDING_TECHNOLOGY, 2).unwrap();
        set(&mut c, STARTING_TECHNOLOGY, 3).unwrap();
        assert_eq!(ages(&c), (3, 3), "s038: Gunpowder to Gunpowder");
        let block = c.lobby();
        assert_eq!(block.get("STARTING_TECHNOLOGY"), Some("3"));
        assert_eq!(block.get("ENDING_TECHNOLOGY"), Some("3"));
        // The end combo's arm: an end age under the start pulls the start
        // down. The start combo's arm: a start past the end pushes it up.
        set(&mut c, ENDING_TECHNOLOGY, 1).unwrap();
        assert_eq!(ages(&c), (2, 2));
        set(&mut c, STARTING_TECHNOLOGY, 5).unwrap();
        assert_eq!(ages(&c), (5, 5));
        set(&mut c, ENDING_TECHNOLOGY, 6).unwrap();
        assert_eq!(ages(&c), (5, 7));
        // All Technologies sets the Information age; an end age under it
        // then takes the start with it.
        set(&mut c, STARTING_TECHNOLOGY, 8).unwrap();
        assert_eq!(ages(&c), (8, 7));
        set(&mut c, ENDING_TECHNOLOGY, 3).unwrap();
        assert_eq!(ages(&c), (4, 4));
        // A Random start moves nothing and is moved by nothing.
        set(&mut c, STARTING_TECHNOLOGY, 9).unwrap();
        assert_eq!(ages(&c), (9, 4));
        set(&mut c, ENDING_TECHNOLOGY, 0).unwrap();
        assert_eq!(ages(&c), (9, 1));
        // Early Info Age is refused and leaves the page.
        let before = c.clone();
        assert!(set(&mut c, ENDING_TECHNOLOGY, EARLY_INFO_AGE).is_err());
        assert_eq!(c, before);
        // Every state the two rows reach.
        let mut seen = std::collections::BTreeSet::new();
        let mut open = vec![Choices::harness(&roster).unwrap(), Choices::blank()];
        while let Some(c) = open.pop() {
            if !seen.insert(ages(&c)) {
                continue;
            }
            let (s, e) = ages(&c);
            assert!((1..=7).contains(&e), "the end age {e}");
            assert!(
                s <= e || (s, e) == (ALL_TECHNOLOGIES, 7) || s == RANDOM_AGE_ENTRY,
                "the page holds start {s} over end {e}"
            );
            assert_eq!(c.entry(ENDING_TECHNOLOGY), e - 1);
            for v in 0..roster.entries(STARTING_TECHNOLOGY) as u8 {
                let mut n = c.clone();
                set(&mut n, STARTING_TECHNOLOGY, v).unwrap();
                open.push(n);
            }
            for v in 0..EARLY_INFO_AGE {
                let mut n = c.clone();
                set(&mut n, ENDING_TECHNOLOGY, v).unwrap();
                open.push(n);
            }
        }
        // 35 pairs with the start at or under the end, All Technologies
        // with the Information age, and a Random start with each of seven.
        assert_eq!(seen.len(), 35 + 1 + 7, "{seen:?}");
        // A block's end age reads back as the entry that made it.
        for &(s, e) in &seen {
            let mut c = Choices::blank();
            set(&mut c, STARTING_TECHNOLOGY, s).unwrap();
            set(&mut c, ENDING_TECHNOLOGY, e - 1).unwrap();
            assert_eq!(ages(&c), (s, e));
            let mut again = Choices::blank();
            for ev in events_for(&c.lobby(), &roster) {
                again.apply(&ev, &roster).unwrap();
            }
            assert_eq!(ages(&again), (s, e), "the events for {s}, {e}");
        }
    }

    /// The roster reads the lists the page shows: the thirty settings'
    /// categories that it offers, and 24 nations each with a leader.
    #[test]
    fn the_roster_reads_every_offered_list() {
        let Some(roster) = roster() else { return };
        for (i, name) in SETTINGS.iter().enumerate() {
            let offered = i != PLAYERS && !NOT_OFFERED.contains(&i);
            assert_eq!(roster.entries(i) > 0, offered, "{name}");
        }
        assert_eq!(roster.nations.len(), 24);
        assert!(roster.nations.iter().all(|n| !n.leaders.is_empty()));
        assert_eq!(
            roster.category("mapstyles").unwrap().names[14],
            "Great Lakes"
        );
        assert_eq!(roster.category("mapsizes").unwrap().names.len(), 7);
    }
}
