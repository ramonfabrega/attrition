//! **How a test reads a walk.** [`rows`] hands over each game's row and refuses
//! one that another walker, install, recording, take or ask made. It never takes
//! a row on trust and never plays a game itself.
//!
//! The walker is `target/<profile>/walk`, beside the test's own executable, and it
//! must be no older than any source it was built from, by Cargo's own dep-info:
//! `cargo test --lib` builds the tests and not the walker, and a row off a walker
//! of yesterday's rules would be green on today's.
//!
//! Rows stand in `target/<profile>/walks`. Tests run in processes of their own
//! (`tools/isolated_tests.py`), so the first to ask for a game has it walked, under
//! a lock of the game's name, and the rest read it: readers that start together
//! each take a game nobody holds and then wait for the others'. With
//! `RON_WALK_ROWS=<dir>` the rows are a step's before the tests, and one that is
//! missing or stale is red: nothing is walked.

use super::{Ask, Front, WHOLE};
use crate::diff::held_out::Battery;
use std::fs::File;
use std::path::{Path, PathBuf};

/// One game's row, by section.
#[derive(Debug)]
pub(crate) struct Row {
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

    /// `text` as a row, if `head` is what made it and its walk came to its end.
    fn parse(text: &str, head: &str) -> Result<Row, String> {
        let Some(body) = text.strip_prefix(head) else {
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
            let sums = rider == "sums" && head.contains("\ntake none\n");
            if !sums && !body.lines().any(|l| l == format!("[{rider}]")) {
                return Err(format!("a row with no [{rider}]"));
            }
        }
        Ok(Row { lines })
    }

    fn read(dir: &Path, ask: &Ask, head: &str) -> Result<Row, String> {
        let path = dir.join(format!("{}.row", ask.name));
        let text = std::fs::read_to_string(&path);
        let text = text.map_err(|e| format!("no row at {}: {e}", path.display()))?;
        Row::parse(&text, head)
    }
}

/// What to say of a walker that cannot be asked.
const BUILD: &str = "build it: zsh tools/check.sh build --release -p rondata --bin walk";

/// The first source `dep_info` names that is newer than `walker`, or gone.
fn newer(walker: &Path, dep_info: &str) -> Option<String> {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let built = changed(walker);
    let line = dep_info.lines().next().unwrap_or_default();
    let sources = line.split_once(": ").map_or("", |l| l.1);
    // A space inside a path is written `\ `.
    let sources = sources.replace("\\ ", "\0");
    let mut sources = sources.split(' ').map(|s| s.replace('\0', " "));
    let old = |s: &String| changed(Path::new(s)).is_none_or(|at| Some(at) > built);
    match line.is_empty() {
        true => Some("its dep-info, which is empty".to_owned()),
        false => sources.find(old),
    }
}

/// The walker of this tree's sources.
fn walker() -> Result<PathBuf, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = me.parent().and_then(Path::parent);
    let walker = dir.ok_or("the test has no target directory")?.join("walk");
    let deps = std::fs::read_to_string(walker.with_extension("d"));
    let deps = deps.map_err(|e| format!("no walker at {}: {e}; {BUILD}", walker.display()))?;
    match newer(&walker, &deps) {
        Some(source) => Err(format!("the walker is older than {source}; {BUILD}")),
        None => Ok(walker),
    }
}

/// Has the walker leave `ask`'s row in `dir`.
fn walk(walker: &Path, install: &Path, dir: &Path, ask: &Ask) -> Result<(), String> {
    let path = dir.join(format!("{}.ask", ask.name));
    super::leave(&path, &ask.text())?;
    let mut line = std::process::Command::new(walker);
    line.arg("--install").arg(install).arg("--out").arg(dir);
    let done = line.arg(&path).output().map_err(|e| e.to_string())?;
    eprint!("WALKED {}", String::from_utf8_lossy(&done.stdout));
    match done.status.success() {
        true => Ok(()),
        false => Err(format!(
            "the walker: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr)
        )),
    }
}

/// Each ask's row, or why this tree has none.
pub(crate) fn rows(asks: &[Ask]) -> Vec<Result<Row, String>> {
    let given = std::env::var_os("RON_WALK_ROWS").map(PathBuf::from);
    rows_in(asks, given).unwrap_or_else(|why| asks.iter().map(|_| Err(why.clone())).collect())
}

fn rows_in(asks: &[Ask], given: Option<PathBuf>) -> Result<Vec<Result<Row, String>>, String> {
    let install = crate::testenv::install_root().ok_or("no install")?;
    let install = PathBuf::from(install);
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
        // A red row of this head is the walk's answer: again would say it again.
        Err(why) if !why.starts_with("red ") => None,
        row => Some(row),
    };
    let made = |i: usize| {
        stands(i).unwrap_or_else(|| {
            walk(&walker, &install, &dir, &asks[i])?;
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

/// What a walk is asked of battery `b`'s game `k`; `None` where this machine has
/// no recording of it. Of the pins it takes the last state alone.
pub(crate) fn ask(b: &Battery, k: usize, kinds: &[&str]) -> Option<Ask> {
    let (recording, take) = crate::diff::held_out::tests::paths(b, k);
    let closed = |t: &PathBuf| crate::diff::held_out::tests::closed_on(t);
    let last = match &b.scores[k] {
        Some(pin) => pin.last,
        None => take.as_ref().and_then(closed),
    };
    Some(Ask {
        name: format!("row{:04}-run{}", b.table[k].row, b.run_of(k)),
        recording: recording?,
        take,
        last,
        kinds: kinds.iter().map(|k| (*k).to_owned()).collect(),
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
        let red = a_row().replace(WHOLE, "red the walk panicked: x");
        assert_eq!(refused(&red, HEAD), "red the walk panicked: x");
    }

    /// **A walker older than a source of its own is refused**, and so is one whose
    /// source is gone; a source it does not name says nothing of it.
    #[test]
    fn a_walker_older_than_its_source_is_refused() {
        let dir = std::env::temp_dir().join(format!("walker-5767-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        let at = |name: &str, seconds: u64| {
            let path = dir.join(name);
            let file = File::create(&path).expect("a file");
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
            file.set_modified(when).expect("its time");
            path.display().to_string()
        };
        let (walker, old, new) = (at("walk", 10), at("a b.rs", 9), at("new.rs", 11));
        let line = |s: &str| format!("{walker}: {}\n", s.replace("a b", "a\\ b"));
        let of = |s: &str| newer(Path::new(&walker), &line(s));
        let got = (
            of(&old),
            of(&format!("{old} {new}")),
            of(&format!("{old} /gone.rs")),
            newer(Path::new(&walker), "").is_some(),
        );
        std::fs::remove_dir_all(&dir).expect("removed");
        let want = (None, Some(new), Some("/gone.rs".to_owned()), true);
        assert_eq!(got, want);
    }
}
