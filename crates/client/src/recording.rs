//! A recording of the orders accepted by the window's turn pump, and the
//! saved game it is (item 5318, `docs/CLIENT_INPUT.md` §46, `docs/PLAY.md`
//! P25): a save is the recording so far, a load replays it to its last
//! frame.
use rondata::commands::Command;
use rondata::lobby::Choices;
use rondata::recgame::{self, Order, RecGame};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Resolve the existing parent, including symlinks, before comparing two new files.
fn destination(path: &Path) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .ok_or_else(|| format!("missing file name: {}", path.display()))?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = parent
        .canonicalize()
        .map_err(|e| format!("{}: {e}", parent.display()))?;
    Ok(dir.join(name))
}

pub fn check_paths(path: &Path, trace: &Path) -> Result<(), String> {
    if path.try_exists().map_err(|e| e.to_string())? || destination(path)? == destination(trace)? {
        return Err(format!(
            "choose an unused recording path distinct from the trace: {}",
            path.display()
        ));
    }
    Ok(())
}

/// The bytes a turn's package holds: `CommandPackage::add_command@0094bae0`
/// refuses `0x200 < size + param_2`.
const PACKAGE: usize = 0x200;

pub struct Recording {
    /// `--record`'s file, written when the game ends; `None` for a game
    /// recorded only so the menu can save it.
    path: Option<PathBuf>,
    header: Arc<RecGame>,
    leader: Command,
    orders: Vec<Order>,
    paused: bool,
}

/// The game so far, closed on frame `last`: what a file of it holds, apart
/// from the recording, which goes on (item 5500: `kept` writes one on a
/// thread of its own).
pub struct Snapshot {
    header: Arc<RecGame>,
    leader: Command,
    /// The orders stepped before `last`.
    orders: Vec<Order>,
    pub last: i64,
}

impl Snapshot {
    /// The `.rcx` file's bytes.
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        let last = i32::try_from(self.last).map_err(|e| e.to_string())?;
        let mut header = (*self.header).clone();
        header.packages = recgame::minted_packages(self.leader.clone(), &self.orders, last)?;
        Ok(recgame::write_gz(&header))
    }
}

impl Recording {
    /// Open a recording of the page's game. The header is the install's
    /// (item 4834, `docs/RECGAME.md` §16.8): every section a donor once
    /// lent is built from `install` in the page's lobby, and no `.rcx` is
    /// read.
    pub fn open(
        path: &Path,
        choices: &Choices,
        install: &Path,
        leader: Command,
    ) -> Result<Self, String> {
        if path.try_exists().map_err(|e| e.to_string())? {
            return Err(format!("{} already exists", path.display()));
        }
        let mut r = Self::begin(choices, install, leader)?;
        r.path = Some(path.to_owned());
        Ok(r)
    }

    /// A recording with no file of its own: every window game is one, so
    /// the menu's SAVE GAME has its orders (item 5318).
    pub fn begin(choices: &Choices, install: &Path, leader: Command) -> Result<Self, String> {
        if !choices.seats.first().is_some_and(|seat| seat.human) {
            return Err("the window records the human in slot 0".into());
        }
        let inst = rondata::Install::new(install);
        let loaded = rondata::load::load(&inst).map_err(|e| e.to_string())?;
        let lobby = choices.lobby();
        let (info, players) = lobby.borrowed();
        let header = recgame::from_install(&info, &players, &inst, &loaded, Vec::new())?;
        Ok(Self {
            path: None,
            header: Arc::new(header),
            leader,
            orders: Vec::new(),
            paused: false,
        })
    }

    /// Apply an input event: the order it makes, less the commands its
    /// turn's package had no room for ([`Self::accept`]). The input keeps
    /// what the event did to it, as the original's callers read no answer; a
    /// pause that did not fit pauses nothing.
    pub fn event(
        &mut self,
        input: &mut crate::input::Input,
        size: (i32, i32),
        frame: i32,
        ev: crate::input::Event,
        view: &crate::input::View,
    ) -> Option<Order> {
        let order = crate::hud::event(input, size, frame, ev, view)?;
        let pauses = |o: &Order| o.2.iter().any(|c| matches!(c, Command::Pause { .. }));
        let paused = pauses(&order);
        let taken = self.accept(&order, input.paused);
        if paused && !taken.as_ref().is_some_and(pauses) {
            input.paused = self.paused;
        }
        taken
    }

    /// An order the window minted outside the input layer (the diplomacy
    /// screen's, item 5333), taken into the turn's package as an input
    /// event's is: what of it went in.
    pub fn order(&mut self, order: &Order, paused: bool) -> Option<Order> {
        self.accept(order, paused)
    }

    /// **An order into its turn's package, command by command**
    /// (`CommandPackage::add_command@0094bae0`, item 5625,
    /// `docs/CLIENT_INPUT.md` §140.5): one that would pass [`PACKAGE`] bytes
    /// is dropped in silence, and those after it are still tried. **A `group`
    /// takes the commands it stands before with it** (item 5636, §143): the
    /// original's every order of a selection is `if (add_group(..))
    /// add_command(..)`, so the command is not offered without it, and here
    /// it would go to the group before. The answer is what went in, `None`
    /// for nothing.
    ///
    /// Events between ticks share the turn's package. While the game is
    /// paused, each subsequent turn can carry another package at that frame.
    fn accept(&mut self, order: &Order, paused_after: bool) -> Option<Order> {
        let size = |cmds: &[Command]| rondata::commands::encode(cmds).len();
        let previous = self
            .orders
            .last_mut()
            .filter(|p| !self.paused && p.0 == order.0 && p.1 == order.1);
        let mut standing = previous.as_ref().map_or(0, |p| size(&p.2));
        let mut taken = order.clone();
        let mut grouped = true;
        taken.2.retain(|c| {
            let is_group = matches!(c, Command::Group { .. });
            let with = standing + size(std::slice::from_ref(c));
            let fits = with <= PACKAGE && (is_group || grouped);
            if is_group {
                grouped = fits;
            }
            if fits {
                standing = with;
            }
            fits
        });
        if taken.2.is_empty() {
            return None;
        }
        if let Some(p) = previous {
            p.2.extend_from_slice(&taken.2);
        } else {
            self.orders.push(taken.clone());
        }
        let is_pause = |c: &Command| matches!(c, Command::Pause { .. });
        if taken.2.iter().any(is_pause) || !order.2.iter().any(is_pause) {
            self.paused = paused_after;
        }
        Some(taken)
    }

    /// `--record`'s file, when the recording has one.
    #[cfg(test)]
    pub fn file(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn pending(&self, frame: i64) -> bool {
        self.orders.last().is_some_and(|o| i64::from(o.0) == frame)
    }

    /// The orders stepped before `last`: a close while paused saves the
    /// completed walk, and inputs waiting on the unstepped frame have never
    /// been applied by FreeRunner.
    fn stepped(&self, last: i64) -> Vec<Order> {
        self.orders
            .iter()
            .filter(|order| i64::from(order.0) < last)
            .cloned()
            .collect()
    }

    /// The game so far, closed on frame `last`.
    pub fn snapshot(&self, last: i64) -> Snapshot {
        Snapshot {
            header: Arc::clone(&self.header),
            leader: self.leader.clone(),
            orders: self.stepped(last),
            last,
        }
    }

    /// The file the recording is on frame `last`, the recording untouched:
    /// the game goes on after a save.
    #[cfg(test)]
    fn finish(&self, last: i64) -> Result<Vec<u8>, String> {
        self.snapshot(last).bytes()
    }

    /// The game so far written to `path`, a file that must not exist, and
    /// the recording kept for the rest of the game: the menu's SAVE GAME.
    /// Answers the input packages written.
    pub fn save_to(&self, path: &Path, last: i64) -> Result<usize, String> {
        let game = self.snapshot(last);
        write_new(path, &game.bytes()?)?;
        Ok(game.orders.len())
    }

    /// `--record`'s file written at the game's end; a recording with no
    /// file of its own writes nothing.
    pub fn save(self, last: i64) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let n = self.save_to(path, last)?;
        println!(
            "recorded {n} input packages through frame {last}: {}",
            path.display()
        );
        Ok(())
    }
}

/// `bytes` published at `path` whole or not at all: a temporary file,
/// synced, then hard-linked, which refuses a path that exists.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{}.partial", std::process::id()));
    let temp = PathBuf::from(name);
    let mut file =
        std::fs::File::create_new(&temp).map_err(|e| format!("{}: {e}", temp.display()))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| format!("writing {}: {e}", temp.display()))?;
    drop(file);
    std::fs::hard_link(&temp, path).map_err(|e| {
        format!(
            "publishing {}: {e}. Completed recording kept at {}",
            path.display(),
            temp.display()
        )
    })?;
    std::fs::remove_file(&temp).map_err(|e| {
        format!(
            "saved {}, temporary link {}: {e}",
            path.display(),
            temp.display()
        )
    })
}

/// Where the menu saves and loads (ours, not the original's: §46.2):
/// `$RON_SAVES_DIR`, else `~/Library/Application Support/attrition/saves`.
pub fn saves_dir() -> PathBuf {
    std::env::var_os("RON_SAVES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").unwrap_or_default();
            Path::new(&home).join("Library/Application Support/attrition/saves")
        })
}

/// The saves in `dir`, `game-NNNN.rcx`, by number.
fn saves(dir: &Path) -> Vec<(u32, PathBuf)> {
    let mut out: Vec<(u32, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let n = name
                .strip_prefix("game-")?
                .strip_suffix(".rcx")?
                .parse()
                .ok()?;
            Some((n, e.path()))
        })
        .collect();
    out.sort();
    out
}

/// The next save's file in `dir`: one past the highest number there.
pub fn next_save(dir: &Path) -> PathBuf {
    let n = saves(dir).last().map_or(1, |(n, _)| n + 1);
    dir.join(format!("game-{n:04}.rcx"))
}

/// The newest save in `dir`, the menu's LOAD GAME.
pub fn newest_save(dir: &Path) -> Option<PathBuf> {
    saves(dir).pop().map(|(_, p)| p)
}

/// **The start's choices a file's header holds**: the header read back as
/// a `GAMEINFO` block (`diff::sample::header_lobby`), less the slots'
/// `synced_*` counters, and the page's events for it from a blank page.
/// The header keeps no leader names (`recgame::from_lobby`: each slot is
/// `Player n`), and the start reads none.
pub fn choices_of(rec: &RecGame, roster: &rondata::lobby::Roster) -> Result<Choices, String> {
    let (info, players) = rondata::diff::sample::header_lobby(rec);
    let players = players
        .into_iter()
        .map(|row| {
            row.into_iter()
                .filter(|(k, _)| !k.starts_with("synced_"))
                .collect()
        })
        .collect();
    let lobby = rondata::lobby::Lobby { info, players };
    let mut choices = Choices::blank();
    for e in rondata::lobby::events_for(&lobby, roster) {
        choices.apply(&e, roster)?;
    }
    // The page ties its two age rows (`docs/LOBBY.md` §2.1): a header whose
    // end age is under its start age is no lobby the page holds, and the
    // page's events for it would hand back another one in silence.
    let page = choices.lobby();
    for k in ["STARTING_TECHNOLOGY", "ENDING_TECHNOLOGY"] {
        let (file, ours) = (lobby.get(k).map(str::trim), page.get(k).map(str::trim));
        if file != ours {
            return Err(format!(
                "the file's header holds {k} {}, where the page's age rows hold {}",
                file.unwrap_or("nothing"),
                ours.unwrap_or("nothing")
            ));
        }
    }
    Ok(choices)
}

/// A game loaded: its world on the file's last frame, its choices, and a
/// recording holding every order the file did.
pub struct Loaded {
    pub world: crate::world::World,
    pub choices: Choices,
    pub recording: Recording,
}

/// A file opened at its start: the world on frame 0 with every package of
/// the file handed to the turn pump, none of them stepped yet.
struct Opened {
    world: crate::world::World,
    choices: Choices,
    /// The file less its packages.
    header: RecGame,
    leader: Command,
    /// Every order after frame 0's `leader_options`.
    orders: Vec<Order>,
    /// The closing package's frame.
    last: i64,
}

/// The file's header as the page's choices, the world opened on them, and
/// frame 0's `leader_options` and every order after it issued as the turn
/// pump takes a package.
fn open_at_start(rec: RecGame, shown: &str, install: &Path, logs: &Path) -> Result<Opened, String> {
    let roster = rondata::lobby::Roster::read(install)?;
    let choices = choices_of(&rec, &roster)?;
    let mut world = crate::world::World::open_game(
        install,
        logs,
        crate::world::Game::Page(Box::new(choices.clone())),
    )?;
    let last = rec
        .packages
        .last()
        .map(|p| i64::from(p.frame))
        .ok_or_else(|| format!("{shown}: no packages"))?;
    let mut leader = None;
    let mut orders = Vec::new();
    for p in &rec.packages {
        let cmds = rondata::commands::decode(&p.data).map_err(|e| format!("{shown}: {e:?}"))?;
        if cmds.is_empty() {
            continue;
        }
        let order = (p.frame, p.play, cmds);
        world.runner.issue(&order);
        match (&leader, order.0) {
            (None, 0) => leader = order.2.first().cloned(),
            _ => orders.push(order),
        }
    }
    let leader = leader.ok_or_else(|| format!("{shown}: no frame-0 leader_options"))?;
    let mut header = rec;
    header.packages.clear();
    Ok(Opened {
        world,
        choices,
        header,
        leader,
        orders,
        last,
    })
}

/// **A saved game loaded** (`docs/CLIENT_INPUT.md` §46.2): the file opened
/// at its start and the world run to the file's closing package. The
/// recording keeps the file's header and orders, so the game saved again
/// writes the same file through this frame.
pub fn load(path: &Path, install: &Path, logs: &Path) -> Result<Loaded, String> {
    let shown = path.display().to_string();
    let rec = recgame::read(&shown).map_err(|e| e.to_string())?;
    let mut o = open_at_start(rec, &shown, install, logs)?;
    o.world.run_to(o.last);
    Ok(Loaded {
        world: o.world,
        choices: o.choices,
        recording: Recording {
            path: None,
            header: Arc::new(o.header),
            leader: o.leader,
            orders: o.orders,
            paused: false,
        },
    })
}

/// **A playback standing on the window** (item 5524, `docs/CLIENT_INPUT.md`
/// §142): the file, kept so the button can play it again, and the frame of
/// its closing package, the last one whose turn the file has.
pub struct Playback {
    pub file: Arc<Vec<u8>>,
    pub last: i64,
}

/// A recording's bytes opened to be watched: its world on frame 0, its
/// packages waiting in the pump, and nothing recording it.
pub fn play_back(
    file: Arc<Vec<u8>>,
    install: &Path,
    logs: &Path,
) -> Result<(crate::world::World, Choices, Playback), String> {
    let shown = "the game just played";
    let rec = recgame::read_bytes(&file, shown).map_err(|e| e.to_string())?;
    let o = open_at_start(rec, shown, install, logs)?;
    let last = o.last;
    Ok((o.world, o.choices, Playback { file, last }))
}

#[cfg(test)]
mod tests;
