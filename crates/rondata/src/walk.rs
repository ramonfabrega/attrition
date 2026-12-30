//! **One walk a game** (item 5767; `docs/TEST_PERFORMANCE.md`, "One walk a
//! game"): a recorded game is stood up once and ticked to its end with every
//! [`Rider`] on it, and leaves one row of plain text. A test reads rows
//! (`reader`); the walker holds no pin, so that a pin's change leaves its
//! executable where it was.
//!
//! An [`Ask`] says what is walked, as text. A row's head names what made it: the
//! walker's executable, the install, the recording, the take and the ask. A
//! reader makes the same head off the files in front of it and refuses any row
//! that has another. The last line of a row walked to its end is [`WHOLE`]; a
//! game whose walk fails has a `red` line in its place, and the others go on. A red
//! the play made is the walk's answer; any other is [`PASSING`], and no reader keeps
//! it.

pub(crate) mod arms;
mod end;
pub(crate) mod gates;
mod orders;
#[cfg(test)]
pub(crate) mod reader;
mod sums;
#[cfg(test)]
mod writes;

use crate::diff::Built;
use crate::input::{Applied, Stream};
use crate::recgame::Order;
use std::cell::Cell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// **What the walker is built from beside its sources**, read here and used nowhere so
/// that rustc names them in its dep-info: Cargo then builds the walker again when one
/// changes, and a reader finds a walker older than one stale (`reader::newer`; item
/// 5777). Were they in `newer` alone, a manifest that changed in a comment would be
/// newer than a walker Cargo sees no reason to build.
const _: [&str; 8] = [
    include_str!("../../../Cargo.lock"),
    include_str!("../../../Cargo.toml"),
    include_str!("../../../rust-toolchain.toml"),
    include_str!("../../../.cargo/config.toml"),
    include_str!("../../fixed/Cargo.toml"),
    include_str!("../../render/Cargo.toml"),
    include_str!("../../sim/Cargo.toml"),
    include_str!("../Cargo.toml"),
];

/// The last line of a row walked to its end.
pub const WHOLE: &str = "whole";
/// What a red line opens with where the play did not make it: a walk past its limit,
/// tables that did not open, a file that changed under the walk. Its cause may have
/// passed, so whoever comes next walks the game again (item 5777).
pub const PASSING: &str = "red ahead of an answer: ";
/// The riders, by their sections' names, in a row's order.
pub const RIDERS: [&str; 5] = ["sums", "end", "arms", "gates", "orders"];

/// Those that ride where an ask names kinds, and nowhere else.
pub const TERMS: [&str; 3] = ["arms", "gates", "orders"];

/// What a battery's readers ask beside what every row holds ([`Ask::also`]): the
/// Disbands pressed at a city and the garrisons, of the orders; the computers'
/// turns on slot 0 and the presses the original may refuse, of the gates; and the
/// forty-sixth's three shapes of an order, a Disband of an Airbase (in `disband`'s
/// place), a `move_to` with its `disembark` byte and a `come_out`.
pub const ALSO: [&str; 7] = [
    "raze", "garrison", "turn", "press", "airbase", "landed", "come_out",
];

/// The state a rider is shown, ahead of its frame's packages.
struct At<'a> {
    frame: i32,
    built: &'a Built,
    stream: &'a Stream,
    /// The frame's packages, and the place of the first in the file.
    sent: &'a [Order],
    first: usize,
    /// Whether ours is over on this state.
    over: bool,
    /// The recording's closing frame.
    closing: i32,
    /// The last frame of the arms, the gates and the orders ([`Ask::to`]).
    to: i32,
}

/// What a frame's packages did.
struct Sent<'a> {
    frame: i32,
    sent: &'a [Order],
}

/// One question asked of a walk as it goes. A rider reads; it never writes the
/// walk's state.
trait Rider {
    /// Its section's name.
    fn name(&self) -> &'static str;
    /// The state ahead of a frame's packages; false once it asks no more, and it
    /// is shown nothing after.
    fn state(&mut self, at: &At) -> bool;
    /// What those packages did, ahead of the tick.
    fn applied(&mut self, _: &Sent, _: &Applied) {}
    fn lines(&self) -> Vec<String>;
    /// What its parts have cost, by name.
    fn spent(&self) -> Vec<(&'static str, Duration)> {
        Vec::new()
    }
}

/// A rider on its walk.
struct Riding<'a> {
    rider: Box<dyn Rider + 'a>,
    /// The state it asked no more on, and the height reads off a corner that is
    /// not known to be the original's single up to there: what `Built`'s own drop
    /// answers for in a test, and outside one nothing does (`docs/COMBAT.md`
    /// §46.3).
    bound: Option<(i32, u32)>,
    spent: Duration,
}

/// What a walk leaves: its row, and what each rider cost, never in the row.
pub struct Walked {
    pub row: String,
    pub spent: Vec<(String, Duration)>,
}

/// What one game's walk is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The row's file name.
    pub name: String,
    pub recording: PathBuf,
    /// The original's own sums; none, and the row has no `sums`.
    pub take: Option<PathBuf>,
    /// The last state compared, where the original closed the game ahead of the
    /// recording's closing package.
    pub last: Option<i32>,
    /// The last frame the arms, the gates and the orders are read on, ticked: the
    /// frame ours is said to end on, or none and it is the recording's close. **It
    /// holds whatever ours does after** (DECISIONS 224 §2), so that a game that ends
    /// on another frame is the end's red and no arm's.
    pub to: Option<i32>,
    /// The states each line of the sums is compared on.
    pub stride: Stride,
    /// The kinds whose arms are read (`arms::key`). **With none the row has no arms,
    /// no gates and no orders** ([`TERMS`]): they are what a battery of kinds is read
    /// for, and the gates look for the eight seats its lobbies have.
    pub kinds: Vec<String>,
    /// Of [`ALSO`], the words this row holds: a game's row has no line that no
    /// reader of its battery asks for.
    pub also: Vec<String>,
}

/// **Which states a line of the sums is compared on: one of two, and there is no
/// third** (DECISIONS 225 §5). A width of 100,000 was once a legal ask, and left two
/// states a line for a green reader (item 5776).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stride {
    /// Every state on every line.
    #[default]
    Dense,
    /// A landing's, [`LANDING`].
    Landing,
}

/// **A landing's stride**: every so many-th state on these lines, with the first and
/// the last, and every state on the rest. The units and the guys are one pass, so
/// naming one of them alone would save nothing.
pub const LANDING: (i32, [&str; 5]) = (16, ["units", "guys", "world", "leaders", "builds"]);

impl Stride {
    /// `line`'s states' distance.
    fn of(self, line: &str) -> i32 {
        match self {
            Stride::Landing if LANDING.1.contains(&line) => LANDING.0,
            _ => 1,
        }
    }

    /// The stride as an ask and `RON_WALK_STRIDE` write it.
    fn text(self) -> String {
        match self {
            Stride::Dense => "1".to_owned(),
            Stride::Landing => format!("{} on {}", LANDING.0, LANDING.1.join(", ")),
        }
    }

    fn parse(text: &str) -> Result<Stride, String> {
        let both = [Stride::Dense, Stride::Landing];
        both.into_iter().find(|s| s.text() == text).ok_or_else(|| {
            let [dense, landing] = both.map(Stride::text);
            format!("a stride of `{text}`: a walk is dense, `{dense}`, or a landing's, `{landing}`")
        })
    }
}

impl Ask {
    /// Whether the rider `name` is on this walk, so its section in the row.
    fn rides(&self, name: &str) -> bool {
        match name {
            "sums" => self.take.is_some(),
            _ => !(self.kinds.is_empty() && TERMS.contains(&name)),
        }
    }

    /// The ask as its file holds it.
    pub fn text(&self) -> String {
        let take = self.take.as_ref().map(|t| t.display().to_string());
        let frame = |f: Option<i32>| f.map_or_else(|| "the close".to_owned(), |f| f.to_string());
        format!(
            "recording {}\ntake {}\nlast {}\nto {}\nstride {}\nkinds {}\nalso {}\n",
            self.recording.display(),
            take.as_deref().unwrap_or("none"),
            frame(self.last),
            frame(self.to),
            self.stride.text(),
            self.kinds.join(", "),
            self.also.join(", ")
        )
    }

    /// The ask `text` holds, for the row `name`.
    pub fn parse(name: &str, text: &str) -> Result<Ask, String> {
        let field = |key: &str| {
            let of = |l: &str| Some(l.strip_prefix(key)?.strip_prefix(' ')?.to_owned());
            let found = text.lines().find_map(of);
            found.ok_or_else(|| format!("{name}: the ask has no `{key}`"))
        };
        let frame = |key: &str| match field(key)?.as_str() {
            "the close" => Ok(None),
            f => f
                .parse()
                .map(Some)
                .map_err(|e| format!("{name}: {key} {f}: {e}")),
        };
        let (last, to) = (frame("last")?, frame("to")?);
        let list = |key: &str| -> Result<Vec<String>, String> {
            let all = field(key)?;
            let all = all.split(", ").filter(|k| !k.is_empty());
            Ok(all.map(str::to_owned).collect())
        };
        let also = list("also")?;
        if let Some(other) = also.iter().find(|w| !ALSO.contains(&w.as_str())) {
            return Err(format!("{name}: no rider holds a {other}"));
        }
        Ok(Ask {
            name: name.to_owned(),
            recording: field("recording")?.into(),
            take: Some(field("take")?).filter(|t| t != "none").map(Into::into),
            last,
            to,
            stride: Stride::parse(&field("stride")?).map_err(|e| format!("{name}: {e}"))?,
            kinds: list("kinds")?,
            also,
        })
    }
}

/// A 64-bit FNV-1a over eight bytes at a time: a file's name for what it holds,
/// against accident and no adversary.
fn digest(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64 ^ bytes.len() as u64;
    for word in bytes.chunks(8) {
        let mut w = [0; 8];
        w[..word.len()].copy_from_slice(word);
        h = (h ^ u64::from_le_bytes(w)).wrapping_mul(0x0000_0100_0000_01b3);
        h ^= h >> 29;
    }
    h
}

fn digest_file(path: &Path) -> Result<u64, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(digest(&bytes))
}

/// **What a walk opens of the install, and so what its rows are kept under**: by
/// directory, the names in it, `*` for any run of characters and in no letter case,
/// for the shipped files' differ from the XML's own. A file a walk opens that this
/// does not name is red at the gate, by `docs/audit/reads/bin-walk.tsv`, whose rows
/// of the install are these (`the_reads_list_is_what_the_head_holds`).
const OPENED: [(&str, &[&str]); 7] = [
    ("", &["masks.txt"]),
    (
        "Data",
        &[
            "anim_graphics.xml",
            "balance.xml",
            "building_graphics.xml",
            "buildingrules.xml",
            "cliffs.xml",
            "craftrules.xml",
            "effects_graphics.xml",
            "resourcerules.xml",
            "rules.xml",
            "techrules.xml",
            "tilesets.xml",
            "unit_graphics.xml",
            "unitrules.xml",
        ],
    ),
    ("ai/scripts", &["*.bhs"]),
    ("art", &["*.bha", "*_disp_*.tga"]),
    ("mapstyles", &["*.xml"]),
    ("terrain art/cliffs", &["*.tga"]),
    ("tribes", &["*.xml"]),
];

/// What a walk asks only whether it is there (`BuildLook::new`, a building's
/// `zbuffer`): held by name.
const ASKED: (&str, &[&str]) = ("art", &["*.bh3"]);

/// Whether `name` is one `pattern` says, both in lower case.
fn says(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let Some(last) = parts.next_back() else {
        return rest.is_empty();
    };
    for part in parts {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

/// The files of `install` that [`OPENED`] and [`ASKED`] name, in order, each with
/// whether its bytes are held. One named whole that is not there is among them.
fn held(install: &Path) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let opened = OPENED.iter().map(|(dir, names)| (*dir, *names, true));
    for (dir, names, bytes) in opened.chain([(ASKED.0, ASKED.1, false)]) {
        let at = |name: &str| match dir {
            "" => name.to_owned(),
            dir => format!("{dir}/{name}"),
        };
        // The root is not listed: what a game leaves there is no walk's.
        let there = if dir.is_empty() {
            None
        } else {
            std::fs::read_dir(install.join(dir)).ok()
        };
        let there: Vec<String> = there
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        for pattern in names {
            let own = |n: &&String| says(pattern, &n.to_lowercase());
            let found: Vec<&String> = there.iter().filter(own).collect();
            if found.is_empty() && !pattern.contains('*') {
                out.push((at(pattern), bytes));
            }
            out.extend(found.into_iter().map(|n| (at(n), bytes)));
        }
    }
    out.sort_unstable();
    out
}

/// Which files stand at `paths`: each one's place on its disk, length and time of
/// change, which no tool puts back as it does the time of writing.
fn stamp<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let mut found = String::new();
    for path in paths {
        let of = std::fs::metadata(path);
        let of = of.map(|m| (m.dev(), m.ino(), m.len(), m.ctime(), m.ctime_nsec()));
        writeln!(found, "{of:?}").expect("a string");
    }
    digest(found.as_bytes())
}

/// The walker's executable and what a walk opens of the install, each by its digest,
/// and which files those were.
#[derive(Clone, Debug)]
pub struct Front {
    walker: u64,
    install: u64,
    files: Vec<PathBuf>,
    stamp: u64,
}

impl Front {
    /// The install's is of each [`held`] file's name and bytes, whatever its time, and
    /// of nothing else there.
    pub fn of(walker: &Path, install: &Path) -> Result<Front, String> {
        let mut found = String::new();
        let held = held(install);
        // A directory too, for the file that comes to it.
        let listed = OPENED
            .iter()
            .filter(|(_, names)| names.iter().any(|n| n.contains('*')));
        let mut files: Vec<PathBuf> = listed.map(|(dir, _)| install.join(dir)).collect();
        files.extend(held.iter().map(|(name, _)| install.join(name)));
        files.push(walker.to_path_buf());
        // Ahead of the first read, so that a file replaced behind it shows.
        let stamp = stamp(&files);
        for (name, bytes) in held {
            let said = if bytes {
                match std::fs::read(install.join(&name)) {
                    Ok(bytes) => format!("{:016x}", digest(&bytes)),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => "absent".to_owned(),
                    Err(e) => return Err(format!("{name}: {e}")),
                }
            } else {
                "there".to_owned()
            };
            writeln!(found, "{name} {said}").expect("a string");
        }
        Ok(Front {
            walker: digest_file(walker)?,
            install: digest(found.as_bytes()),
            files,
            stamp,
        })
    }

    /// Whether the walker and the install are still the files this was made of.
    fn stands(&self) -> bool {
        stamp(&self.files) == self.stamp
    }

    /// Whether `text` is `ask`'s row, whole and of the files as they stand, so that a
    /// walk would say it again. A red one does not stand: its cause may have passed.
    pub fn keeps(&self, ask: &Ask, text: &str) -> bool {
        let head = self.head(ask);
        let body = head.ok().and_then(|head| answer(text, &head));
        body.is_some_and(|(body, _)| body.lines().last() == Some(WHOLE))
    }

    /// The head of `ask`'s row, off the files as they stand.
    fn head(&self, ask: &Ask) -> Result<String, String> {
        let take = match &ask.take {
            Some(take) => {
                let bytes = crate::capture::read_bytes(take);
                let bytes = bytes.map_err(|e| format!("{}: {e}", take.display()))?;
                format!("{:016x}", digest(&bytes))
            }
            None => "none".to_owned(),
        };
        Ok(format!(
            "walker {:016x}\ninstall {:016x}\nrecording-digest {:016x}\ntake-digest {take}\n{}",
            self.walker,
            self.install,
            digest_file(&ask.recording)?,
            ask.text()
        ))
    }
}

/// What `text` answers the ask of `head` with: the row's body, and whether it is a
/// dense walk's where a landing's was asked. **A dense row answers a landing's ask,
/// on the states that asks for** ([`reader::Row::parse`]), **and no sampled one
/// answers a dense ask** (DECISIONS 224 §6).
fn answer<'a>(text: &'a str, head: &str) -> Option<(&'a str, bool)> {
    if let Some(body) = text.strip_prefix(head) {
        return Some((body, false));
    }
    let line = |stride: Stride| format!("\nstride {}\n", stride.text());
    let dense = head.replace(&line(Stride::Landing), &line(Stride::Dense));
    (dense != head)
        .then(|| text.strip_prefix(&dense))?
        .map(|body| (body, true))
}

/// The install's tables, read once for every game of a run.
pub struct Tables {
    loaded: crate::load::Loaded,
    look: crate::artdata::BuildLook,
    tribes: Vec<crate::TribeDef>,
}

impl Tables {
    pub fn load(install: &Path) -> Result<Tables, String> {
        let install = crate::Install::new(install);
        let loaded = crate::load::load(&install).map_err(|e| e.to_string())?;
        let look = crate::artdata::BuildLook::new(&install).with_types(&loaded.build_types);
        let rules = install.rules().map_err(|e| e.to_string())?;
        let tribes = install.tribe_defs(&rules).map_err(|e| e.to_string())?;
        Ok(Tables {
            loaded,
            look,
            tribes,
        })
    }
}

/// Why a walk came to nothing.
#[derive(Debug, PartialEq, Eq)]
enum Red {
    /// The play panicked, and would again.
    Play(String),
    /// Anything ahead of the play or outside it ([`PASSING`]).
    Passing(String),
}

impl From<String> for Red {
    fn from(why: String) -> Red {
        Red::Passing(why)
    }
}

impl From<&str> for Red {
    fn from(why: &str) -> Red {
        why.to_owned().into()
    }
}

/// `ask`'s row: its head, then a section a rider, those of `without` left out.
/// **A walk that panics is its own row's red line**, and the caller goes on to
/// the next game. **The head is made ahead of the walk, of the files the walk then
/// reads**, and a file of them that is another when it ends is red.
pub fn row(
    front: &Front,
    tables: &dyn Fn() -> Result<std::sync::Arc<Tables>, String>,
    ask: &Ask,
    without: &[String],
) -> Walked {
    let files = || stamp([&ask.recording].into_iter().chain(&ask.take));
    let before = files();
    // With no head to make there is no file to read, and no reader takes the row.
    let head = front.head(ask);
    let playing = Cell::new(false);
    let walked = head.clone().map_err(Red::from).and_then(|_| {
        let walked = caught(&playing, || walk(&*tables()?, ask, without, &playing));
        // Whatever it came to: a file half replaced can fail a play too.
        match files() == before && front.stands() {
            true => walked,
            false => Err("a file it read changed under the walk".into()),
        }
    });
    let head = head.unwrap_or_else(|_| ask.text());
    match walked {
        Ok((body, spent)) => Walked {
            row: format!("{head}{body}{WHOLE}\n"),
            spent,
        },
        Err(why) => Walked {
            row: format!("{head}{}\n", line(&why)),
            spent: Vec::new(),
        },
    }
}

/// The row of a walk that is let go, for `why`.
pub fn let_go(front: &Front, ask: &Ask, why: &str) -> String {
    let head = front.head(ask).unwrap_or_else(|_| ask.text());
    format!("{head}{}\n", line(&why.into()))
}

/// A red row's last line.
fn line(why: &Red) -> String {
    let (opens, why) = match why {
        Red::Play(why) => ("red ", why),
        Red::Passing(why) => (PASSING, why),
    };
    format!("{opens}{}", why.replace('\n', "; "))
}

/// `f`, a panic of its own made its error: the play's once `f` is `playing`.
fn caught<T>(playing: &Cell<bool>, f: impl FnOnce() -> Result<T, Red>) -> Result<T, Red> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|why| {
        let text = why.downcast_ref::<String>().map(String::as_str);
        let text = text.or_else(|| why.downcast_ref::<&str>().copied());
        let why = format!("the walk panicked: {}", text.unwrap_or("no words"));
        Err(match playing.get() {
            true => Red::Play(why),
            false => Red::Passing(why),
        })
    })
}

/// A row's sections, and the riders' costs.
type Body = (String, Vec<(String, Duration)>);

fn walk(tables: &Tables, ask: &Ask, without: &[String], playing: &Cell<bool>) -> Result<Body, Red> {
    let rec = crate::recgame::read(&ask.recording.to_string_lossy()).map_err(|e| e.to_string())?;
    let closing = rec.packages.last();
    let closing = closing.filter(|p| p.data.is_empty() && p.frame > 0);
    let closing = closing.ok_or("missing the recording's closing package")?;
    let closing = closing.frame;
    let to = ask.to.unwrap_or(closing);
    if !rec.truncated.is_empty() {
        return Err("truncated recording".into());
    }
    let sent = |p: &crate::recgame::Package| {
        let cmds = crate::commands::decode(&p.data);
        let cmds = cmds.map_err(|e| format!("frame {}: {e:?}", p.frame))?;
        Ok((p.frame, p.play, cmds))
    };
    let sent: Result<Vec<Order>, String> = rec.packages.iter().map(sent).collect();
    let sent = sent?;

    let mut riders: Vec<Box<dyn Rider + '_>> = Vec::new();
    let asked = |name: &str| ask.rides(name) && !without.iter().any(|w| w == name);
    if let Some(take) = ask.take.as_ref().filter(|_| asked("sums")) {
        let last = ask.last.map_or(closing, |l| l.min(closing));
        riders.push(Box::new(sums::Sums::of(tables, take, last, ask.stride)?));
    }
    if asked("end") {
        riders.push(Box::new(end::End::default()));
    }
    if asked("arms") {
        riders.push(Box::new(arms::Arms::of(&ask.kinds)));
    }
    if asked("gates") {
        riders.push(Box::new(gates::Gates::of(&ask.also)));
    }
    if asked("orders") {
        riders.push(Box::new(orders::Orders::of(&ask.also)));
    }

    let mut built = crate::checksum::playback::recording_start(&tables.loaded, &rec);
    let mut stream = Stream::pump(&rec);
    let mut riders: Vec<Riding> = riders
        .into_iter()
        .map(|rider| Riding {
            rider,
            bound: None,
            spent: Duration::ZERO,
        })
        .collect();
    let mut first = 0;
    playing.set(true);
    for frame in 0.. {
        let here = sent[first..].iter().take_while(|o| o.0 == frame).count();
        let here = &sent[first..first + here];
        let at = At {
            frame,
            built: &built,
            stream: &stream,
            sent: here,
            first,
            over: built.sim.game_over(),
            closing,
            to,
        };
        for r in riders.iter_mut().filter(|r| r.bound.is_none()) {
            let since = Instant::now();
            if !r.rider.state(&at) {
                r.bound = Some((frame, built.sim.trace.ground_inexact));
            }
            r.spent += since.elapsed();
        }
        if riders.iter().all(|r| r.bound.is_some()) {
            break;
        }
        let done = stream.apply(frame, &mut built);
        let did = Sent { frame, sent: here };
        for r in riders.iter_mut().filter(|r| r.bound.is_none()) {
            r.rider.applied(&did, &done);
        }
        built.sim.command().tick();
        first += here.len();
    }
    let (mut out, mut spent) = (String::new(), Vec::new());
    for r in &riders {
        let name = r.rider.name();
        writeln!(out, "[{name}]").expect("a string");
        for line in r.rider.lines() {
            writeln!(out, "{line}").expect("a string");
        }
        let (frame, ground) = r.bound.expect("every rider came to its bound");
        writeln!(out, "bound | {frame} | {ground}").expect("a string");
        spent.push((name.to_owned(), r.spent));
        let parts = r.rider.spent().into_iter();
        spent.extend(parts.map(|(part, d)| (format!("{name}.{part}"), d)));
    }
    Ok((out, spent))
}

/// Leaves `text` at `path` whole or not at all.
pub fn leave(path: &Path, text: &str) -> Result<(), String> {
    let part = path.with_extension(format!("part{}", std::process::id()));
    let put = std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, path));
    put.map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ask_reads_back_as_it_was_written() {
        let mut ask = Ask {
            name: "a".into(),
            recording: "/a b/c.rcx".into(),
            take: Some("/d/rontrace.log".into()),
            last: Some(12),
            to: Some(11),
            stride: Stride::Landing,
            kinds: vec!["halt".into(), "patrol at the end".into()],
            also: vec!["raze".into(), "turn".into()],
        };
        assert_eq!(Ask::parse("a", &ask.text()), Ok(ask.clone()));
        (ask.take, ask.last, ask.to) = (None, None, None);
        ask.stride = Stride::Dense;
        assert!(Ask::parse("a", &ask.text().replace("raze", "razed")).is_err());
        ask.kinds.clear();
        ask.also.clear();
        assert_eq!(Ask::parse("a", &ask.text()), Ok(ask));
        assert!(Ask::parse("a", "recording /a\n").is_err());
    }

    /// **Two strides are legal**: another width, another line, a line fewer and every
    /// line at once are each none, and a landing's names five lines of the sums.
    #[test]
    fn a_stride_is_dense_or_a_landing_s() {
        for stride in [Stride::Dense, Stride::Landing] {
            assert_eq!(Stride::parse(&stride.text()), Ok(stride));
        }
        let twelve = crate::checksum::CHECKSUM_LINES[..12].iter().map(|l| l.0);
        let twelve: Vec<_> = twelve.collect();
        assert!(LANDING.1.iter().all(|l| twelve.contains(l)));
        let landing = Stride::Landing.text();
        for other in [
            String::new(),
            "16".to_owned(),
            landing.replace("16", "17"),
            landing.replace("builds", "walls"),
            landing.replace(", builds", ""),
            format!("100000 on {}", twelve.join(", ")),
        ] {
            let why = Stride::parse(&other).expect_err("no stride");
            assert!(why.contains(&landing), "{why}");
        }
    }

    /// **The install is in a head by the bytes a walk opens** (item 5777): a rewrite of
    /// the same length with its time put back is another install, and so is a script
    /// or a `zbuffer` that comes or goes; a file no walk opens is none of its business,
    /// in the root and beside those that are, and nor is a time.
    #[test]
    fn a_head_holds_what_a_walk_opens_of_the_install_and_nothing_else() {
        let dir = std::env::temp_dir().join(format!("install-5777-{}", std::process::id()));
        for (sub, _) in OPENED {
            std::fs::create_dir_all(dir.join(sub)).expect("a directory");
        }
        let put = |name: &str, text: &str| {
            let path = dir.join(name);
            std::fs::write(&path, text).expect("a file");
            let when = std::time::UNIX_EPOCH + Duration::from_secs(1000);
            let file = std::fs::File::options().write(true).open(path);
            file.and_then(|f| f.set_modified(when)).expect("its time");
        };
        let me = std::env::current_exe().expect("a file");
        let now = || Front::of(&me, &dir).expect("a front").install;
        put("Data/balance.xml", "Citizen=\"100\"");
        put("art/Bird_Flap.BHa", "a");
        let mut last = now();
        for (what, name, text, moves) in [
            (
                "a digit, its time put back",
                "Data/balance.xml",
                "Citizen=\"900\"",
                true,
            ),
            (
                "the same again",
                "Data/balance.xml",
                "Citizen=\"900\"",
                false,
            ),
            ("an animation, by any case", "art/Bird_Flap.BHa", "b", true),
            ("a file that was not there", "masks.txt", "", true),
            ("a script more", "ai/scripts/new.bhs", "", true),
            ("a zbuffer more", "art/fort_0i.BH3", "a", true),
            (
                "its bytes, which no walk reads",
                "art/fort_0i.BH3",
                "b",
                false,
            ),
            (
                "a later game's file",
                "riseofnations_trace.dxvk-cache",
                "x",
                false,
            ),
            ("a table no walk opens", "Data/credits.xml", "x", false),
        ] {
            put(name, text);
            let next = now();
            assert_eq!(next != last, moves, "{what}: {name}");
            last = next;
        }
        std::fs::remove_dir_all(&dir).expect("removed");
    }

    /// **The list of a walk's reads is what its head holds**: `bin-walk.tsv`'s rows of
    /// the install are [`OPENED`]'s and [`ASKED`]'s, so a file a walk comes to open is
    /// red at the gate until it is here, and then every row is another's.
    #[test]
    fn the_reads_list_is_what_the_head_holds() {
        let text = include_str!("../../../docs/audit/reads/bin-walk.tsv");
        let rows = text.lines().filter_map(|l| l.strip_prefix("install\t"));
        let rows: std::collections::BTreeSet<String> = rows.map(str::to_lowercase).collect();
        let mut want = std::collections::BTreeSet::new();
        for (dir, names) in OPENED.into_iter().chain([ASKED]) {
            for name in names {
                // The list's patterns know the case, so each letter is both.
                let both = |c: char| match (name.contains('*'), c.is_ascii_alphabetic()) {
                    (true, true) => format!("[{c}{c}]"),
                    _ => c.to_string(),
                };
                let name: String = name.chars().map(both).collect();
                let at = if dir.is_empty() {
                    name
                } else {
                    format!("{dir}/{name}")
                };
                want.insert(at.to_lowercase());
            }
            if !dir.is_empty() {
                want.insert(dir.to_lowercase());
            }
        }
        assert_eq!(rows, want);
        // And of every other root: a file of the archive a walk may open is in the
        // head by its bytes, so a new row here is a new word of the head or a red.
        let others = |role: &str| -> Vec<&str> {
            let of = text.lines().filter_map(|l| l.split_once('\t'));
            of.filter(|(r, _)| *r == role).map(|(_, p)| p).collect()
        };
        let roles = text.lines().filter(|l| !l.starts_with('#'));
        let roles = roles.filter_map(|l| l.split('\t').next());
        let roles: std::collections::BTreeSet<&str> = roles.collect();
        let known = ["above", "env", "install", "ron-golden", "target"];
        assert_eq!(roles, known.into());
        assert_eq!(others("above"), ["."]);
        assert_eq!(others("target"), ["release/walk", "release/walks*/*"]);
        assert_eq!(
            others("ron-golden"),
            [
                "*/*/rontrace.log",
                "*/*/rontrace.log.1\tasked",
                "*/*/rontrace.log.sums",
                "*/*/rontrace.log.sums.1\tasked",
                "recordings/*.rcx",
            ],
            "a walk opens the recording and one take's checksum lines"
        );
        assert!(says("*_disp_*.tga", "h1_disp_0.tga") && !says("*_disp_*.tga", "h1_dis.tga"));
        assert!(says("rules.xml", "rules.xml") && !says("rules.xml", "rules.xml.10"));
    }

    #[test]
    fn a_walk_s_panic_is_its_error() {
        let playing = Cell::new(false);
        let panics = |on: bool| {
            caught::<()>(&playing, || {
                playing.set(on);
                panic!("frame {}", 7)
            })
        };
        // Ahead of the play a panic is the host's as likely as not: no file left to open.
        let words = "the walk panicked: frame 7".to_owned();
        assert_eq!(panics(false), Err(Red::Passing(words.clone())));
        assert_eq!(panics(true), Err(Red::Play(words)));
        assert_eq!(caught(&playing, || Ok(1)), Ok(1));
    }

    /// **A file that is another when its walk ends leaves no answer** (item 5777): the
    /// recording rewritten at its length with its time put back, or a table of the
    /// install, while the tables load. The head is of the files ahead of the walk.
    #[test]
    fn a_file_changed_under_its_walk_is_a_passing_red() {
        let dir = std::env::temp_dir().join(format!("under-5777-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Data")).expect("a directory");
        let (rcx, table) = (dir.join("a.rcx"), dir.join("Data/balance.xml"));
        let put = |path: &Path, text: &str| {
            let was = std::fs::metadata(path).and_then(|m| m.modified());
            std::fs::write(path, text).expect("a file");
            if let Ok(was) = was {
                let file = std::fs::File::options().write(true).open(path);
                file.and_then(|f| f.set_modified(was)).expect("its time");
            }
        };
        let ask = Ask {
            name: "a".into(),
            recording: rcx.clone(),
            take: None,
            last: None,
            to: None,
            stride: Stride::Dense,
            kinds: Vec::new(),
            also: Vec::new(),
        };
        let me = std::env::current_exe().expect("a file");
        for changed in [None, Some(&rcx), Some(&table)] {
            put(&rcx, "one");
            put(&table, "one");
            let front = Front::of(&me, &dir).expect("a front");
            let head = front.head(&ask).expect("a head");
            let tables = || {
                if let Some(path) = changed {
                    put(path, "two");
                }
                Err("no table opens".to_owned())
            };
            let text = row(&front, &tables, &ask, &[]).row;
            let why = match changed {
                None => "no table opens",
                Some(_) => "a file it read changed under the walk",
            };
            assert_eq!(text, format!("{head}{PASSING}{why}\n"), "{changed:?}");
        }
        std::fs::remove_dir_all(&dir).expect("removed");
    }
}
