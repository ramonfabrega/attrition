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
//! game whose walk fails has a `red` line in its place, and the others go on.

pub(crate) mod arms;
mod end;
pub(crate) mod gates;
mod orders;
#[cfg(test)]
pub(crate) mod reader;
mod sums;

use crate::diff::Built;
use crate::input::{Applied, Stream};
use crate::recgame::Order;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The last line of a row walked to its end.
pub const WHOLE: &str = "whole";
/// The riders, by their sections' names, in a row's order.
pub const RIDERS: [&str; 5] = ["sums", "end", "arms", "gates", "orders"];

/// Those that ride where an ask names kinds, and nowhere else.
pub const TERMS: [&str; 3] = ["arms", "gates", "orders"];

/// What a battery's readers ask beside what every row holds ([`Ask::also`]): the
/// Disbands pressed at a city and the garrisons, of the orders; the computers'
/// turns on slot 0 and the presses the original may refuse, of the gates.
pub const ALSO: [&str; 4] = ["raze", "garrison", "turn", "press"];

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
pub const OPENED: [(&str, &[&str]); 7] = [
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
pub const ASKED: (&str, &[&str]) = ("art", &["*.bh3"]);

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

/// The walker's executable and what a walk opens of the install, each by its digest.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    walker: u64,
    install: u64,
}

impl Front {
    /// The install's is of each [`held`] file's name and bytes, whatever its time, and
    /// of nothing else there.
    pub fn of(walker: &Path, install: &Path) -> Result<Front, String> {
        let mut found = String::new();
        for (name, bytes) in held(install) {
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
        })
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

/// `ask`'s row: its head, then a section a rider, those of `without` left out.
/// **A walk that panics is its own row's red line**, and the caller goes on to
/// the next game.
pub fn row(
    front: &Front,
    tables: &dyn Fn() -> Result<std::sync::Arc<Tables>, String>,
    ask: &Ask,
    without: &[String],
) -> Walked {
    let walked = caught(|| walk(&*tables()?, ask, without));
    let (body, spent) = match walked {
        Ok(walked) => walked,
        Err(why) => {
            return Walked {
                row: red(front, ask, &why),
                spent: Vec::new(),
            };
        }
    };
    let row = match front.head(ask) {
        Ok(head) => format!("{head}{body}{WHOLE}\n"),
        Err(why) => red(front, ask, &why),
    };
    Walked { row, spent }
}

/// The row of a walk that came to nothing.
pub fn red(front: &Front, ask: &Ask, why: &str) -> String {
    // With no head to make there is no file to read, and no reader takes the row.
    let head = front.head(ask).unwrap_or_else(|_| ask.text());
    format!("{head}red {}\n", why.replace('\n', "; "))
}

/// `f`, a panic of its own made its error.
fn caught<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|why| {
        let text = why.downcast_ref::<String>().map(String::as_str);
        let text = text.or_else(|| why.downcast_ref::<&str>().copied());
        Err(format!("the walk panicked: {}", text.unwrap_or("no words")))
    })
}

/// A row's sections, and the riders' costs.
type Body = (String, Vec<(String, Duration)>);

fn walk(tables: &Tables, ask: &Ask, without: &[String]) -> Result<Body, String> {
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
        assert!(says("*_disp_*.tga", "h1_disp_0.tga") && !says("*_disp_*.tga", "h1_dis.tga"));
        assert!(says("rules.xml", "rules.xml") && !says("rules.xml", "rules.xml.10"));
    }

    #[test]
    fn a_walk_s_panic_is_its_error() {
        let out: Result<(), _> = caught(|| panic!("frame {}", 7));
        assert_eq!(out, Err("the walk panicked: frame 7".to_owned()));
        assert_eq!(caught(|| Ok(1)), Ok(1));
    }
}
