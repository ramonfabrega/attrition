//! **How a test reads a walk.** [`rows`] hands over each game's row and refuses
//! one that another walker, install, recording, take or ask made. It never takes
//! a row on trust and never plays a game itself.
//!
//! The walker is `target/<profile>/walk`, beside the test's own executable, and it
//! must be no older than any source it was built from, by rustc's own dep-info:
//! `cargo test --lib` builds the tests and not the walker, and a row off a walker
//! of yesterday's rules would be green on today's.
//!
//! Rows stand in `target/<profile>/walks`. Tests run in processes of their own
//! (`tools/isolated_tests.py`), so the first to ask for a game has it walked, under
//! a lock of the game's name, and the rest read it: readers that start together
//! each take a game nobody holds and then wait for the others'. With
//! `RON_WALK_ROWS=<dir>` the rows are a step's before the tests, and one that is
//! missing or stale is red: nothing is walked.

use super::{Ask, Front, PASSING, Stride, WHOLE};
use crate::diff::held_out::Battery;
use std::fs::File;
use std::path::{Path, PathBuf};

/// One game's row, by section.
#[derive(Debug)]
pub(crate) struct Row {
    /// The ask's, off the head its reader made.
    stride: Stride,
    lines: Vec<(String, Vec<String>)>,
}

impl Row {
    /// The fields behind `word` of each line of `section` it opens, in order.
    pub(crate) fn all(&self, section: &str, word: &str) -> Vec<Vec<&str>> {
        let of = |(at, line): &&(String, Vec<String>)| at == section && line[0] == word;
        let lines = self.lines.iter().filter(of);
        lines
            .map(|(_, line)| line[1..].iter().map(String::as_str).collect())
            .collect()
    }

    /// Whether `section`'s rider came to its bound on state `to`, with no height
    /// read off a corner that is not known (`testkit::GROUND_INEXACT` pins no
    /// held-out walk above 0); a fault where it did not.
    pub(crate) fn bounded(&self, section: &str, to: i32) -> Option<String> {
        let got = self.all(section, "bound");
        let want = [[to.to_string(), "0".to_owned()]];
        (got != want).then(|| format!("[{section}] is bound on {got:?}, not {want:?}"))
    }

    /// How ours ends the game.
    pub(crate) fn ended(&self) -> Ended {
        let (won, fell) = (self.all("end", "won"), self.all("end", "fell"));
        let mask = |of: &[Vec<&str>]| {
            let slots = of.iter().filter_map(|l| 1u8.checked_shl(number(l[0])));
            slots.fold(0, |m, slot| m | slot)
        };
        let how = |of: &[Vec<&str>]| of.first().map_or(-1, |l| number(l[1]));
        let falls = fell.iter();
        Ended {
            over: self.all("end", "over")[0][0].parse().ok(),
            won: mask(&won),
            defeated: mask(&fell),
            victory_type: how(&won),
            defeat_type: how(&fell),
            fell: falls
                .map(|l| (number(l[0]), number(l[1]), number(l[2])))
                .collect(),
            armed: fell.iter().any(|l| l[3] == "an army"),
        }
    }

    /// The sums as a score, over every state: **a row with a line compared on some
    /// states alone answers no reader of this one.**
    pub(crate) fn score(&self) -> Result<crate::diff::held_out::Got, String> {
        let names = crate::checksum::CHECKSUM_LINES[..12].iter().map(|l| l.0);
        let states = self.all("sums", "states");
        let states = states.first().ok_or("no sums: its take is gone")?;
        let states: u32 = number(states[0]);
        let lines = self.all("sums", "line");
        let (mut agreed, mut first) = ([0; 12], Vec::new());
        if !names.clone().eq(lines.iter().map(|l| l[0])) {
            return Err(format!("the sums' lines are {lines:?}"));
        }
        let apart = self.all("sums", "apart");
        for ((l, a), name) in lines.iter().zip(&mut agreed).zip(names) {
            if l[1] != "1" || l[2] != states.to_string() {
                let (every, compared) = (l[1], l[2]);
                return Err(format!(
                    "{name} is compared on {compared} states of {states}, every {every}"
                ));
            }
            *a = number(l[3]);
            if let [f, ours, theirs] = l[4..] {
                let ours = (ours != "unemitted").then(|| number(ours));
                first.push((name, (number(f), ours, number(theirs))));
            }
            // Its runs apart begin on its first parting and count to the rest.
            let runs = apart.iter().filter(|r| r[0] == name);
            let runs: Vec<(i64, i64)> = runs.map(|r| (number(r[1]), number(r[2]))).collect();
            let n: i64 = runs.iter().map(|r| r.1 - r.0 + 1).sum();
            let from = runs.first().map(|r| r.0.to_string());
            if n + i64::from(*a) != i64::from(states) || from.as_deref() != l.get(4).copied() {
                return Err(format!(
                    "{name} is apart on {runs:?}, and its line says {l:?}"
                ));
            }
        }
        // Over in ours on a state the score compares.
        let over = self.all("end", "over");
        let over = over.first().and_then(|l| l[0].parse().ok());
        let over = over.filter(|&o: &i32| o < states as i32);
        Ok((states, agreed, first, over))
    }

    /// The first state a line of the sums parts on, none where they are whole.
    /// **A row with no sums has no answer**: its take is gone, which is not whole. Nor
    /// has a sampled one, whose first apart is up to a stride late.
    pub(crate) fn parting(&self) -> Result<Option<i32>, String> {
        let lines = self.all("sums", "line");
        if lines.is_empty() {
            return Err("no sums: its take is gone".to_owned());
        }
        if !self.dense() {
            return Err("its sums are sampled: a parting is a dense row's".to_owned());
        }
        Ok(lines.iter().filter_map(|l| Some(number(l.get(4)?))).min())
    }

    /// Whether every line of the sums was asked on every state: [`Self::score`] and
    /// [`Self::sampled`] each hold the lines to it.
    pub(crate) fn dense(&self) -> bool {
        self.stride == Stride::Dense
    }

    /// What sums compared on some states alone say against `want`, a fault a line:
    /// **each line on the states the ask's stride gives it**, never on those its own
    /// `every` does.
    /// **They hold a whole pin and no other**: a line that parts has its first parting
    /// between two of them, so an open row is walked dense (DECISIONS 224 §6). What
    /// parts and heals between two is not seen.
    pub(crate) fn sampled(&self, want: &crate::diff::held_out::Score) -> Vec<String> {
        if !want.first.is_empty() || want.agreed != [want.states; 12] {
            return vec!["its pin parts: an open row is walked dense".to_owned()];
        }
        let states = self.all("sums", "states");
        if states != [[want.states.to_string()]] {
            return vec![format!("states {} -> {states:?}", want.states)];
        }
        let lines = self.all("sums", "line");
        let names = crate::checksum::CHECKSUM_LINES[..12].iter().map(|l| l.0);
        if !names.eq(lines.iter().map(|l| l[0])) {
            return vec![format!("the sums' lines are {lines:?}")];
        }
        let mut wrong = Vec::new();
        for l in &lines {
            // Every `every`-th state from the first, and the last.
            let (last, every) = (want.states - 1, self.stride.of(l[0]).unsigned_abs());
            let due = last / every + 1 + u32::from(last % every != 0);
            if l[1..] != [every, due, due].map(|n| n.to_string()) {
                wrong.push(format!("{l:?}, not whole on {due} states, every {every}"));
            }
        }
        wrong
    }

    /// **This row with one field another**, for the first and the last line of
    /// each word of each section: the line's `(section, word)`, the field's place
    /// behind the word, and the row. A number is one more, a word another.
    pub(crate) fn perturbed(&self) -> Vec<((String, String), usize, Row)> {
        let mut out = Vec::new();
        for (i, (at, line)) in self.lines.iter().enumerate() {
            let same = |(a, l): &(String, Vec<String>)| a == at && l[0] == line[0];
            let ends = self.lines[..i].iter().any(same) && self.lines[i + 1..].iter().any(same);
            if ends {
                continue;
            }
            for f in 1..line.len() {
                let other = match (line[f].parse::<i64>(), line[f].as_str()) {
                    (Ok(n), _) => (n + 1).to_string(),
                    (_, "never") => "9".to_owned(),
                    (_, word) => format!("no {word}"),
                };
                let mut lines = self.lines.clone();
                lines[i].1[f] = other;
                let stride = self.stride;
                out.push(((at.clone(), line[0].clone()), f, Row { stride, lines }));
            }
        }
        out
    }

    /// **This row with one line of `section` left out**, the first and the last of each
    /// word: the word, and the row.
    pub(crate) fn without_a_line(&self, section: &str) -> Vec<(String, Row)> {
        let mut out = Vec::new();
        for (i, (at, line)) in self.lines.iter().enumerate() {
            let same = |(a, l): &(String, Vec<String>)| a == at && l[0] == line[0];
            let ends = self.lines[..i].iter().any(same) && self.lines[i + 1..].iter().any(same);
            if at != section || ends {
                continue;
            }
            let (stride, mut lines) = (self.stride, self.lines.clone());
            lines.remove(i);
            out.push((line[0].clone(), Row { stride, lines }));
        }
        out
    }

    /// **A dense walk's row as a landing's ask has it**: each of [`super::LANDING`]'s
    /// lines on the states that ask compares, its first parting the first of those
    /// inside one of its runs apart. A parting between two of them is not in it, as it
    /// is not in a landing's own row. Its runs go, and so do a parting's two values
    /// (`?`) where the dense row's first is another state's.
    fn into_a_landing_s(mut self) -> Row {
        self.stride = Stride::Landing;
        let states = self.all("sums", "states");
        let Some(states) = states.first().map(|s| number::<i32>(s[0])) else {
            return self;
        };
        let apart = self.all("sums", "apart").into_iter();
        let runs: Vec<(String, i32, i32)> = apart
            .map(|r| (r[0].to_owned(), number(r[1]), number(r[2])))
            .collect();
        let sampled = |name: &str| self.stride.of(name) != 1;
        let mut lines = std::mem::take(&mut self.lines);
        lines.retain(|(at, l)| !(at == "sums" && l[0] == "apart" && sampled(&l[1])));
        for (_, l) in lines
            .iter_mut()
            .filter(|(at, l)| at == "sums" && l[0] == "line" && sampled(&l[1]))
        {
            let every = self.stride.of(&l[1]);
            let due: Vec<i32> = (0..states)
                .filter(|s| s % every == 0 || *s == states - 1)
                .collect();
            let off = |s: &&i32| {
                let own = runs.iter().filter(|r| r.0 == l[1]);
                own.into_iter().any(|r| (r.1..=r.2).contains(*s))
            };
            let off: Vec<i32> = due.iter().filter(off).copied().collect();
            let count = [every.to_string(), due.len().to_string()];
            let mut now = vec![l[0].clone(), l[1].clone()];
            now.extend(count);
            now.push((due.len() - off.len()).to_string());
            if let Some(first) = off.first().map(ToString::to_string) {
                let same = l.get(5) == Some(&first);
                let values = if same {
                    l[6..].to_vec()
                } else {
                    vec!["?".to_owned(); 2]
                };
                now.push(first);
                now.extend(values);
            }
            *l = now;
        }
        self.lines = lines;
        self
    }

    /// `text` as a row, if `head` is what made it and its walk came to its end; or
    /// a dense walk's where `head` asks a landing's (`walk::answer`).
    pub(crate) fn parse(text: &str, head: &str) -> Result<Row, String> {
        let Some((body, from_dense)) = super::answer(text, head) else {
            let other = head.lines().zip(text.lines()).find(|(a, b)| a != b);
            return Err(match other {
                Some((want, got)) => format!("a stale row: `{got}`, and here it is `{want}`"),
                None => "a stale row: its head is cut short".to_owned(),
            });
        };
        match body.lines().last() {
            Some(WHOLE) => {}
            Some(red) if red.starts_with("red ") => return Err(red.to_owned()),
            _ => return Err("a row cut short".to_owned()),
        }
        let (mut at, mut lines) = (String::new(), Vec::new());
        for line in body.lines().filter(|l| *l != WHOLE) {
            match line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                Some(section) => section.clone_into(&mut at),
                None => lines.push((
                    at.clone(),
                    line.splitn(8, " | ").map(str::to_owned).collect(),
                )),
            }
        }
        for rider in super::RIDERS {
            // As `Ask::rides` has it, by the head's own words.
            let none = head.contains(match rider {
                "sums" => "\ntake none\n",
                _ if super::TERMS.contains(&rider) => "\nkinds \n",
                _ => "\0",
            });
            if !none && !body.lines().any(|l| l == format!("[{rider}]")) {
                return Err(format!("a row with no [{rider}]"));
            }
        }
        let stride = head.lines().find_map(|l| l.strip_prefix("stride "));
        let stride = stride.map_or(Ok(Stride::Dense), Stride::parse)?;
        let row = Row { stride, lines };
        Ok(if from_dense {
            row.into_a_landing_s()
        } else {
            row
        })
    }

    fn read(dir: &Path, ask: &Ask, head: &str) -> Result<Row, String> {
        let path = dir.join(format!("{}.row", ask.name));
        let text = std::fs::read_to_string(&path);
        let text = text.map_err(|e| format!("no row at {}: {e}", path.display()))?;
        Row::parse(&text, head)
    }
}

/// A game's end in ours, as `game_end`'s walk has it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    /// The first state ours is over on, looked for to 64 frames past the
    /// recording's close.
    pub(crate) over: Option<i32>,
    pub(crate) won: u8,
    pub(crate) defeated: u8,
    /// The lowest winner's and the lowest loser's, −1 with none.
    pub(crate) victory_type: i32,
    pub(crate) defeat_type: i32,
    /// Each defeated slot, its `defeat_type` and `defeated_by`.
    pub(crate) fell: Vec<(usize, i32, i32)>,
    /// Whether a defeated seat holds an army.
    pub(crate) armed: bool,
}

/// A row's field as a number.
pub(crate) fn number<T: std::str::FromStr>(field: &str) -> T {
    let n = field.parse();
    n.unwrap_or_else(|_| panic!("{field}: not the number it stands for"))
}

/// What to say of a walker that cannot be asked.
const BUILD: &str = "build it: zsh tools/check.sh build --release -p rondata --bin walk";

/// The crates the walker is linked from, as `crates/` names them.
const CRATES: [&str; 4] = ["fixed", "render", "rondata", "sim"];

/// The sources of `krate`'s library, off the newest dep-info of one in `deps`.
/// rustc writes `<krate>-<hash>.d` beside each output, and a test's own, which
/// lists the pins, is of no `.rlib`. Paths stand from the workspace's root.
fn sources(deps: &Path, krate: &str) -> Result<Vec<String>, String> {
    let list = std::fs::read_dir(deps).map_err(|e| format!("{}: {e}", deps.display()))?;
    let rlib = |path: PathBuf| {
        let name = path.file_name()?.to_str()?;
        let hash = name.strip_suffix(".d")?.strip_prefix(krate)?;
        let hash = hash.strip_prefix('-')?;
        let text = std::fs::read_to_string(&path).ok()?;
        let of = format!("lib{krate}-{hash}.rlib: ");
        let line = text.lines().find_map(|l| Some(l.split_once(&of)?.1))?;
        let since = path.metadata().and_then(|m| m.modified()).ok()?;
        Some((since, line.to_owned()))
    };
    let newest = list.flatten().filter_map(|e| rlib(e.path())).max();
    let (_, line) = newest.ok_or_else(|| format!("no library of {krate}'s; {BUILD}"))?;
    // A space inside a path is written `\\ `.
    let line = line.replace("\\ ", "\0");
    Ok(line.split(' ').map(|s| s.replace('\0', " ")).collect())
}

/// The first of `sources` that is newer than `walker`. One that is gone is no
/// source now: whatever named it changed too.
fn newer(walker: &Path, root: &Path, mut sources: impl Iterator<Item = String>) -> Option<String> {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let built = changed(walker);
    sources.find(|s| changed(&root.join(s)).is_some_and(|at| Some(at) > built))
}

/// The walker of this tree's sources.
fn walker() -> Result<PathBuf, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let deps = me.parent().ok_or("the test has no directory")?;
    let walker = deps.with_file_name("walk");
    if !walker.is_file() {
        return Err(format!("no walker at {}; {BUILD}", walker.display()));
    }
    let of: Result<Vec<_>, _> = CRATES.iter().map(|c| sources(deps, c)).collect();
    let own = "crates/rondata/src/bin/walk.rs".to_owned();
    let all = of?.into_iter().flatten().chain([own]);
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    match newer(&walker, root, all) {
        Some(source) => Err(format!("the walker is older than {source}; {BUILD}")),
        None => Ok(walker),
    }
}

/// What a walker is given of its caller's environment, by name: `tools/walks.py`'s
/// list, and the two its recorder comes in by. **None of these is in a head and none
/// changes a row.** The walker reads four others, which it is no longer handed:
/// `RON_DEBUG_MAKE`, `RON_DEBUG_MEET` and `RON_PROBE_4899` print a line and no more, and
/// `RON_LOAD_MEMO` reads the same tables again or panics (item 5777).
const ENVIRONMENT: [&str; 10] = [
    "PATH",
    "HOME",
    "TMPDIR",
    "USER",
    "LANG",
    "RON_INSTALL",
    "RON_FIXTURE_AUDIT_DIR",
    "RON_NO_ADMISSION",
    "DYLD_INSERT_LIBRARIES",
    "ATTRITION_READS_TO",
];

/// Has the walker leave `ask`'s row in `dir`; none, where the walker or the install is
/// no more what `front` was made of. A walker replaced between its start and its own
/// digest says the new one's name over the old one's row, and only its caller sees it.
fn walk(walker: &Path, install: &Path, dir: &Path, ask: &Ask, front: &Front) -> Result<(), String> {
    let path = dir.join(format!("{}.ask", ask.name));
    super::leave(&path, &ask.text())?;
    let mut line = std::process::Command::new(walker);
    line.env_clear();
    line.envs(
        ENVIRONMENT
            .iter()
            .filter_map(|k| Some((k, std::env::var_os(k)?))),
    );
    // Apple's allocator holds freed blocks by the gigabyte (`tools/test_runtime.py`).
    line.env("MallocLargeCache", "0");
    line.arg("--install").arg(install).arg("--out").arg(dir);
    let done = line.arg(&path).output().map_err(|e| e.to_string())?;
    eprint!("WALKED {}", String::from_utf8_lossy(&done.stdout));
    if !front.stands() {
        let _ = std::fs::remove_file(dir.join(format!("{}.row", ask.name)));
        return Err("the walker or the install changed under the walk".to_owned());
    }
    match done.status.success() {
        true => Ok(()),
        false => Err(format!(
            "the walker: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr)
        )),
    }
}

/// Whether a row refused for `why` is a walk's answer all the same, so that another
/// walk would say it again: the play's own red, and none of a passing cause.
fn answers(why: &str) -> bool {
    why.starts_with("red ") && !why.starts_with(PASSING)
}

/// Each ask's row, or why this tree has none.
pub(crate) fn rows(asks: &[Ask]) -> Vec<Result<Row, String>> {
    let given = std::env::var_os("RON_WALK_ROWS").map(PathBuf::from);
    rows_in(asks, given).unwrap_or_else(|why| asks.iter().map(|_| Err(why.clone())).collect())
}

fn rows_in(asks: &[Ask], given: Option<PathBuf>) -> Result<Vec<Result<Row, String>>, String> {
    let install = crate::testenv::install_root().ok_or("no install")?;
    let install = PathBuf::from(install);
    if !asks.is_empty() {
        say(stride(std::env::var("RON_WALK_STRIDE").ok().as_deref()));
    }
    let walker = walker()?;
    let front = Front::of(&walker, &install)?;
    let heads: Vec<_> = asks.iter().map(|a| front.head(a)).collect();
    let dir = given
        .clone()
        .unwrap_or_else(|| walker.with_file_name("walks"));
    let read = |i: usize| Row::read(&dir, &asks[i], heads[i].as_ref()?);
    let mut out: Vec<Option<Result<Row, String>>> = Vec::new();
    if given.is_some() {
        return Ok((0..asks.len())
            .map(|i| read(i).map_err(|e| format!("{e} (RON_WALK_ROWS)")))
            .collect());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let locks: Result<Vec<File>, _> = asks
        .iter()
        .map(|a| File::create(dir.join(format!("{}.lock", a.name))))
        .collect();
    let locks = locks.map_err(|e| e.to_string())?;
    let stands = |i: usize| match read(i) {
        Err(why) if !answers(&why) => None,
        row => Some(row),
    };
    let made = |i: usize| {
        stands(i).unwrap_or_else(|| {
            walk(&walker, &install, &dir, &asks[i], &front)?;
            read(i)
        })
    };
    // The games nobody holds first, then those another reader is having walked.
    out.resize_with(asks.len(), || None);
    for (i, lock) in locks.iter().enumerate() {
        out[i] = stands(i);
        if out[i].is_none() && lock.try_lock().is_ok() {
            out[i] = Some(made(i));
            lock.unlock().map_err(|e| e.to_string())?;
        }
    }
    let rest = out.into_iter().enumerate().map(|(i, row)| match row {
        Some(row) => Ok(row),
        None => {
            locks[i].lock().map_err(|e| e.to_string())?;
            let row = made(i);
            locks[i].unlock().map_err(|e| e.to_string())?;
            Ok(row)
        }
    });
    rest.collect()
}

/// The kinds a walk is asked the arms of, for every reader alike, so that a game
/// has one row: the rule's 24 and the purse's.
pub(crate) fn kinds() -> Vec<&'static str> {
    use crate::diff::held_orders::{KINDS, SIX};
    let new = KINDS.into_iter().chain(SIX);
    new.chain(["cheat_increase_buckets"]).collect()
}

/// The stride `said` names; a word that is none is red and never dense.
fn stride(said: Option<&str>) -> Stride {
    let of = |said| Stride::parse(said).unwrap_or_else(|why| panic!("RON_WALK_STRIDE: {why}"));
    said.map_or(Stride::Dense, of)
}

/// Prints the run's stride where a process reads rows, once.
fn say(stride: Stride) {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        aloud(&format!("WALK STRIDE {}", stride.text()));
    });
}

/// Says `line` **green or red**: past `eprintln!`, whose words the harness keeps from
/// a test that passes. To a gate it goes in a file of this process's own under
/// `RON_WALK_SAID` (`tools/walks.py`), since on the error stream it falls between
/// libtest's `test … ... ` and its `ok`, and the gate then reads no verdict there.
pub(crate) fn aloud(line: &str) {
    use std::io::Write;
    let line = format!("{line}\n");
    // Nobody to hear it is no fault of the rows'; a gate is red where none is heard.
    let _ = match std::env::var_os("RON_WALK_SAID") {
        Some(dir) => {
            let path = PathBuf::from(dir).join(format!("{}.said", std::process::id()));
            let file = File::options().append(true).create(true).open(path);
            file.and_then(|mut file| file.write_all(line.as_bytes()))
        }
        None => std::io::stderr().write_all(line.as_bytes()),
    };
}

/// What a walk is asked of battery `b`'s game `k`; `None` where this machine has
/// no recording of it. Of the pins it takes the last state compared and `to`, the
/// frame ours is said to end on, none where it is not over: where a walk stops is part
/// of what made its row. The stride is the run's, `RON_WALK_STRIDE` as an ask writes
/// it, dense with none; **and dense whatever the run's where a sampled row could not
/// be judged** (DECISIONS 224 §6): a game whose pin parts, one with no pin, and one
/// whose pin the branch moves, which the gate names (`RON_WALK_DENSE`: runs with a
/// comma between, or `all`). One for every reader, as the ask is one.
pub(crate) fn ask(b: &Battery, k: usize, to: Option<i32>, kinds: &[&str]) -> Option<Ask> {
    let (recording, take) = crate::diff::held_out::tests::paths(b, k);
    let closed = |t: &PathBuf| crate::diff::held_out::tests::closed_on(t);
    let last = match &b.scores[k] {
        Some(pin) => pin.last,
        None => take.as_ref().and_then(closed),
    };
    let whole = |s: &crate::diff::held_out::Score| s.first.is_empty();
    let pin = b.scores[k].as_ref();
    let parts = !pin.is_some_and(|p| whole(&p.moved.unwrap_or(p.found)));
    let named = std::env::var("RON_WALK_DENSE").unwrap_or_default();
    let run = format!("run{}", b.run_of(k));
    let moved = named.split(',').any(|n| n == "all" || n == run);
    Some(Ask {
        name: format!("row{:04}-run{}", b.table[k].row, b.run_of(k)),
        recording: recording?,
        take,
        last,
        to,
        stride: if parts || moved {
            Stride::Dense
        } else {
            stride(std::env::var("RON_WALK_STRIDE").ok().as_deref())
        },
        kinds: kinds.iter().map(|k| (*k).to_owned()).collect(),
        also: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "walker 1\ntake none\n";

    fn a_row() -> String {
        format!("{HEAD}[end]\nover | 7\n[arms]\n[gates]\n[orders]\n{WHOLE}\n")
    }

    /// **A reader takes no row but its own**: of another walker, cut short, red,
    /// or with a rider left out.
    #[test]
    fn a_reader_refuses_every_row_but_its_own() {
        let row = Row::parse(&a_row(), HEAD).expect("its own");
        assert_eq!(row.all("end", "over"), [["7"]]);
        let refused = |text: &str, head: &str| Row::parse(text, head).expect_err("refused");
        let other = refused(&a_row(), "walker 2\ntake none\n");
        assert!(
            other.contains("stale") && other.contains("walker 2"),
            "{other}"
        );
        assert!(refused("walker 1\n", HEAD).contains("stale"));
        assert!(refused(&a_row().replace(WHOLE, ""), HEAD).contains("short"));
        assert!(refused(&a_row().replace("[gates]\n", ""), HEAD).contains("[gates]"));
        assert!(refused(&a_row(), "walker 1\n").contains("[sums]"));
        // One asked no kinds has no terms, and is no row of an ask with some.
        let bare = format!("{HEAD}kinds \n");
        let ended = format!("{bare}[end]\nover | 7\n{WHOLE}\n");
        assert!(Row::parse(&ended, &bare).is_ok());
        assert!(refused(&ended.replace("kinds \n", ""), HEAD).contains("[arms]"));
        assert!(refused(&ended.replace("[end]\n", ""), &bare).contains("[end]"));
        let red = a_row().replace(WHOLE, "red the walk panicked: x");
        assert_eq!(refused(&red, HEAD), "red the walk panicked: x");
        // The play's red stands, and one of the host's is walked again.
        assert!(answers(&refused(&red, HEAD)));
        let late = a_row().replace(WHOLE, &format!("{PASSING}the walk is past 900 s"));
        let late = refused(&late, HEAD);
        assert!(late.contains("past 900 s") && !answers(&late), "{late}");
        assert!(!answers(&other));
    }

    /// The gate's walker and a reader's are given one environment.
    #[test]
    fn a_walker_s_environment_is_the_gate_s() {
        let text = include_str!("../../../../tools/walks.py");
        let line = text.lines().find_map(|l| l.strip_prefix("ENVIRONMENT = ("));
        let line = line.expect("the gate's list").trim_end_matches(')');
        let theirs: Vec<_> = line.split(", ").map(|n| n.trim_matches('\'')).collect();
        assert_eq!(theirs, ENVIRONMENT[..ENVIRONMENT.len() - 2]);
    }

    /// **A dense reader refuses a row of every sixteenth state**, by its ask and,
    /// were the ask the same, by its lines; and a row whose runs apart do not count
    /// to its line's is no score.
    #[test]
    fn a_dense_reader_refuses_a_sparse_row() {
        let ask = |stride| Ask {
            name: "a".to_owned(),
            recording: std::env::current_exe().expect("a file"),
            take: None,
            last: Some(32),
            to: None,
            stride,
            kinds: Vec::new(),
            also: Vec::new(),
        };
        let front = Front {
            walker: 1,
            install: 2,
            files: Vec::new(),
            stamp: 0,
        };
        let (dense, sparse) = (ask(Stride::Dense), ask(Stride::Landing));
        let (dense, sparse) = (front.head(&dense), front.head(&sparse));
        let (dense, sparse) = (dense.expect("a head"), sparse.expect("a head"));
        let sums = |units: &str, more: &str| {
            let names = crate::checksum::CHECKSUM_LINES[1..12].iter();
            let rest: String = names
                .map(|l| format!("line | {} | 1 | 33 | 33\n", l.0))
                .collect();
            format!("[sums]\nstates | 33\nline | units | {units}\n{rest}{more}")
        };
        let row = |head: &str, sums: &str| {
            format!("{head}{sums}[end]\nover | never\n[arms]\n[gates]\n[orders]\n{WHOLE}\n")
        };
        let sixteenth = sums("16 | 3 | 3", "");
        let why = Row::parse(&row(&sparse, &sixteenth), &dense).expect_err("another ask's");
        assert!(why.contains("stale") && why.contains("stride 1`"), "{why}");
        let score = |sums: &str| {
            Row::parse(&row(&dense, sums), &dense)
                .expect("a row")
                .score()
        };
        let why = score(&sixteenth).expect_err("three states of 33");
        assert!(why.contains("units is compared on 3 states of 33"), "{why}");
        let (_, agreed, first, _) = score(&sums("1 | 33 | 33", "")).expect("whole");
        assert_eq!((agreed, first), ([33; 12], Vec::new()));
        // Apart on 4 to 6 and healed.
        let healed = sums("1 | 33 | 30 | 4 | 7 | 8", "apart | units | 4 | 6\n");
        let (_, agreed, first, _) = score(&healed).expect("a score");
        assert_eq!((agreed[0], first), (30, vec![("units", (4, Some(7), 8))]));
        // Where it parts, of a dense row with its sums and of no other.
        let parting = |row: &str, head: &str| Row::parse(row, head).expect("a row").parting();
        let whole = sums("1 | 33 | 33", "");
        assert_eq!(parting(&row(&dense, &whole), &dense), Ok(None));
        assert_eq!(parting(&row(&dense, &healed), &dense), Ok(Some(4)));
        assert!(parting(&row(&sparse, &whole), &sparse).is_err());
        assert!(parting(&row(&dense, ""), &dense).is_err());
        assert!(score(&healed.replace("| 4 | 6", "| 4 | 7")).is_err());
        assert!(score(&healed.replace("| 4 | 6", "| 5 | 7")).is_err());
    }

    /// **A dense row answers a landing's reader on the states that one asks for, and
    /// a dense reader on every state.** Apart on 3 to 5, off the sixteen: green to the
    /// first, red to the second. Apart on 15 to 17 as well: red to both. A landing's
    /// own row answers no dense reader.
    #[test]
    fn a_dense_row_answers_a_landing_s_reader() {
        use crate::diff::held_out::Score;
        let whole = Score {
            states: 34,
            agreed: [34; 12],
            first: &[],
            over: None,
        };
        let head = |stride: Stride| format!("{HEAD}stride {}\n", stride.text());
        let (dense, landing) = (head(Stride::Dense), head(Stride::Landing));
        let text = |head: &str, leaders: &str, more: &str| {
            let names = crate::checksum::CHECKSUM_LINES[..12].iter().map(|l| l.0);
            let sums: String = names
                .map(|l| match l {
                    "leaders" => format!("line | leaders | {leaders}\n"),
                    _ => format!("line | {l} | 1 | 34 | 34\n"),
                })
                .collect();
            let rest = "[end]\n[arms]\n[gates]\n[orders]\n";
            format!("{head}[sums]\nstates | 34\n{sums}{more}{rest}{WHOLE}\n")
        };
        let between = text(
            &dense,
            "1 | 34 | 31 | 3 | 7 | 8",
            "apart | leaders | 3 | 5\n",
        );
        let own = Row::parse(&between, &dense).expect("a dense reader's");
        let (_, agreed, first, _) = own.score().expect("a score");
        let all = agreed.iter().filter(|a| **a == 34).count();
        assert_eq!((all, first), (11, vec![("leaders", (3, Some(7), 8))]));
        let theirs = Row::parse(&between, &landing).expect("a landing's reader's");
        assert!(!theirs.dense() && theirs.parting().is_err());
        assert_eq!(theirs.sampled(&whole), Vec::<String>::new());
        assert_eq!(theirs.all("sums", "apart"), Vec::<Vec<&str>>::new());
        let on = text(
            &dense,
            "1 | 34 | 28 | 3 | 7 | 8",
            "apart | leaders | 3 | 5\napart | leaders | 15 | 17\n",
        );
        let theirs = Row::parse(&on, &landing).expect("a landing's reader's");
        assert_eq!(theirs.sampled(&whole).len(), 1);
        let line = theirs.all("sums", "line");
        let line = line.iter().find(|l| l[0] == "leaders").expect("the line");
        assert_eq!(line[..], ["leaders", "16", "4", "3", "16", "?", "?"]);
        let why = Row::parse(&between.replace(&dense, &landing), &dense);
        assert!(why.expect_err("a sampled row").contains("stale"));
    }

    /// **Sums compared on every sixteenth state hold a whole pin**: every line on
    /// the states the ask's stride names and agreeing on each, and no pin that parts.
    /// Of a row whose lines are all at one other stride, the walker's own fault, and of
    /// a dense ask's row that is sampled, each line is wrong.
    #[test]
    fn a_sparse_row_holds_a_whole_pin_and_no_other() {
        use crate::diff::held_out::Score;
        let whole = Score {
            states: 34,
            agreed: [34; 12],
            first: &[],
            over: None,
        };
        // 0, 16, 32 and the last, 33.
        let head = format!("{HEAD}stride {}\n", Stride::Landing.text());
        let of = |head: &str, line: &dyn Fn(&str) -> String| {
            let names = crate::checksum::CHECKSUM_LINES[..12].iter().map(|l| l.0);
            let sums: String = names
                .map(|l| format!("line | {l} | {}\n", line(l)))
                .collect();
            let rest = "[end]\n[arms]\n[gates]\n[orders]\n";
            let text = format!("{head}[sums]\nstates | 34\n{sums}{rest}{WHOLE}\n");
            Row::parse(&text, head).expect("a row")
        };
        let due = |l: &str| match Stride::Landing.of(l) {
            1 => "1 | 34 | 34".to_owned(),
            _ => "16 | 4 | 4".to_owned(),
        };
        let row = |units: &str, ammo: &str| {
            of(&head, &|l| match l {
                "units" => units.to_owned(),
                "ammo" => ammo.to_owned(),
                _ => due(l),
            })
        };
        let right = row("16 | 4 | 4", "1 | 34 | 34");
        assert!(!right.dense());
        assert_eq!(right.sampled(&whole), Vec::<String>::new());
        // `Stride::of` giving every line the five's, and a landing's walk left dense.
        let all = |line: &str| of(&head, &|_| line.to_owned()).sampled(&whole).len();
        assert_eq!((all("16 | 4 | 4"), all("1 | 34 | 34")), (7, 5));
        assert_eq!(all("100000 | 2 | 2"), 12);
        // A dense ask's row, sampled.
        let dense = of(&format!("{HEAD}stride 1\n"), &due);
        assert!(dense.dense() && dense.score().is_err());
        let short = Score {
            states: 33,
            agreed: [33; 12],
            ..whole
        };
        let open = Score {
            agreed: [4; 12],
            first: &[("units", (4, Some(1), 2))],
            ..whole
        };
        for (row, pin) in [
            (row("16 | 4 | 3 | 16 | 1 | 2", "1 | 34 | 34"), &whole),
            (row("16 | 3 | 3", "1 | 34 | 34"), &whole),
            (row("8 | 4 | 4", "1 | 34 | 34"), &whole),
            (row("16 | 4 | 4", "1 | 34 | 33 | 3 | 1 | 2"), &whole),
            (row("16 | 4 | 4", "1 | 34 | 34"), &short),
            (row("16 | 4 | 4", "1 | 34 | 34"), &open),
        ] {
            assert_eq!(row.sampled(pin).len(), 1, "{:?}", row.all("sums", "line"));
        }
        assert_eq!(stride(None), Stride::Dense);
        assert_eq!(stride(Some(&Stride::Landing.text())), Stride::Landing);
        assert!(std::panic::catch_unwind(|| stride(Some("16 on units"))).is_err());
    }

    /// **A walker older than a source of its own is refused**, and the sources are
    /// a library's own: not a test's of the same crate, nor an older library's.
    #[test]
    fn a_walker_older_than_its_source_is_refused() {
        let dir = std::env::temp_dir().join(format!("walker-5767-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        let at = |name: &str, seconds: u64, text: &str| {
            let path = dir.join(name);
            std::fs::write(&path, text).expect("a file");
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
            let file = File::options().write(true).open(&path).expect("the file");
            file.set_modified(when).expect("its time");
        };
        at("walk", 10, "");
        at("a b.rs", 9, "");
        at("pins.rs", 11, "");
        at("x-1.d", 1, "t/libx-1.rlib: gone.rs\n");
        at(
            "x-2.d",
            2,
            "t/x-2.d: a.rs\n\nt/libx-2.rlib: a\\ b.rs c.rs\n",
        );
        at("x-3.d", 3, "t/x-3: a\\ b.rs pins.rs\n");
        let of = sources(&dir, "x").expect("a library");
        let old = |of: &[&str]| {
            let of = of.iter().map(|s| (*s).to_owned());
            newer(&dir.join("walk"), &dir, of)
        };
        let got = (old(&["a b.rs", "c.rs"]), old(&["a b.rs", "pins.rs"]));
        let none = sources(&dir, "y").is_err();
        std::fs::remove_dir_all(&dir).expect("removed");
        assert_eq!(of, ["a b.rs", "c.rs"]);
        assert_eq!(got, (None, Some("pins.rs".to_owned())));
        assert!(none);
    }

    /// **What a build is made of beside its sources is among them** (item 5777): the lock,
    /// the pinned toolchain, Cargo's own settings, and each manifest from the root's to
    /// the four crates'. A profile or a dependency changed under `--lib` once left
    /// yesterday's walker standing.
    #[test]
    fn a_walker_s_sources_hold_its_build_s_own_files() {
        let me = std::env::current_exe().expect("a file");
        let own = sources(me.parent().expect("a directory"), "rondata").expect("the library's");
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let real = |p: &str| std::fs::canonicalize(root.join(p)).ok();
        let own: Vec<_> = own.iter().map(|s| real(s)).collect();
        let manifests = CRATES.map(|c| format!("crates/{c}/Cargo.toml"));
        let rest = [
            "Cargo.lock",
            "Cargo.toml",
            "rust-toolchain.toml",
            ".cargo/config.toml",
        ];
        for file in rest.into_iter().chain(manifests.iter().map(String::as_str)) {
            let file = real(file);
            assert!(
                file.is_some() && own.contains(&file),
                "{file:?} is no source"
            );
        }
    }

    /// [`CRATES`] is what `crates/rondata` reaches by path, itself among them.
    #[test]
    fn the_walker_s_crates_are_its_manifest_s() {
        let crates = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
        let mut found = vec!["rondata".to_owned()];
        let mut next = 0;
        while let Some(name) = found.get(next).cloned() {
            let text = std::fs::read_to_string(crates.join(&name).join("Cargo.toml"));
            let text = text.expect("a manifest");
            let own = text.split("[dev-dependencies]").next().unwrap_or_default();
            for part in own.split("path = \"../").skip(1) {
                let krate = part.split('"').next().expect("a name").to_owned();
                if !found.contains(&krate) {
                    found.push(krate);
                }
            }
            next += 1;
        }
        found.sort_unstable();
        assert_eq!(found, CRATES);
    }
}
