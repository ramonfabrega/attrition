//! **A window is replayed once, by its own widening, and the compared pin
//! reads what the instrument registered there** (item 5780, DECISIONS 226 §5).
//!
//! `coverage`'s walk replays 436 windows for what they register, and 434 of
//! them are replayed again by the widening that holds their values. So the two
//! functions every widening replays through ([`walked`]'s callers) record what
//! they register, and the widening's guard leaves it as a row when the test
//! comes to its end green ([`flush`]): the window by its replay's own
//! arguments, its blocks, the fields, the mask words' bits, the skipped keys.
//!
//! **Rows are of one run.** They are written only where `RON_WINDOW_ROWS`
//! names a directory, which `tools/isolated_tests.py` makes new for each run
//! of the library, and each is headed by the executable that wrote it. The
//! reader starts once no widening is left to run; it walks for itself the
//! windows with no row, and says which. A row that is there and is not whole,
//! not this executable's or not this window's is red: it is never walked round.
//! With no directory every window is walked, as `coverage`'s own test walks them.
//!
//! `RON_VERIFY_WINDOW_ROWS=1` has the reader walk every window besides, and
//! hold each row to what the walk of the same window registered.

use super::coverage::{Named, WINDOWS, Walk, coverage_walkers, judge, registered, walk_by_module};
use super::testkit::pins;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const ROWS: &str = "RON_WINDOW_ROWS";
/// A whole row's last line opens with it.
const WHOLE: &str = "whole";

thread_local! {
    /// What this thread's test has walked and not yet left.
    static PENDING: RefCell<Vec<(String, Walk)>> = const { RefCell::new(Vec::new()) };
    /// Set while a window is asked which replay it is: the replays' own words.
    static ASKED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

fn directory() -> Option<PathBuf> {
    std::env::var_os(ROWS).map(PathBuf::from)
}

/// A replay on its way in: `which` is all it was given, and `walk` plays it.
/// Its registrations are kept for [`flush`] where a widening's guard holds and
/// the run keeps rows; a window that is only asked which it is plays nothing.
pub(crate) fn walked<R>(
    which: impl FnOnce() -> String,
    blocks: impl FnOnce(&R) -> usize,
    walk: impl FnOnce() -> Option<R>,
) -> Option<R> {
    if ASKED.with(|asked| asked.borrow().is_some()) {
        let which = which();
        ASKED.with(|asked| asked.borrow_mut().as_mut().expect("asked").push(which));
        return None;
    }
    if directory().is_none() || !pins::held() {
        return walk();
    }
    let (out, seen) = registered(walk);
    if let Some(out) = &out {
        let blocks = blocks(out);
        PENDING.with(|p| p.borrow_mut().push((which(), Walk { blocks, ..seen })));
    }
    out
}

/// Drops what the thread's last test walked and did not leave.
pub(crate) fn clear() {
    PENDING.with(|p| p.borrow_mut().clear());
}

/// Leaves a row for each replay of a test that came to its end green. A second
/// test of the same window must have registered what the first did.
pub(crate) fn flush() {
    let pending = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let Some(dir) = directory().filter(|_| !pending.is_empty()) else {
        return;
    };
    let head = executable();
    for (which, walk) in pending {
        if let Some(stood) = read(&dir, &head, &which).unwrap_or_else(|why| panic!("{why}")) {
            let apart = apart(&stood, &walk);
            assert!(
                apart.is_empty(),
                "two tests of one window registered apart: {}\n  {}",
                which,
                apart.join("\n  ")
            );
        }
        crate::walk::leave(&path(&dir, &which), &text(&head, &which, &walk))
            .expect("a window's row");
    }
}

/// The executable this process runs, as `isolated_tests.binary_stamp` has it.
fn executable() -> String {
    use std::os::unix::fs::MetadataExt;
    let at = std::env::current_exe().expect("this test's executable");
    let m = std::fs::metadata(&at).expect("this test's executable");
    let (dev, ino, len) = (m.dev(), m.ino(), m.len());
    format!("{dev} {ino} {len} {}.{:09}", m.mtime(), m.mtime_nsec())
}

fn path(dir: &Path, which: &str) -> PathBuf {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    which.hash(&mut hasher);
    dir.join(format!("{:016x}.row", hasher.finish()))
}

fn text(head: &str, which: &str, walk: &Walk) -> String {
    let mut lines = vec![
        format!("executable\t{head}"),
        format!("window\t{which}"),
        format!("blocks\t{}", walk.blocks),
    ];
    lines.extend(walk.seen.iter().map(|f| format!("seen\t{f}")));
    let words = walk.masks.iter();
    lines.extend(words.map(|(w, (dump, read))| format!("mask\t{w}\t{dump:x}\t{read:x}")));
    lines.extend(
        walk.skipped
            .iter()
            .map(|(r, k)| format!("skipped\t{r}\t{k}")),
    );
    lines.push(format!("{WHOLE}\t{}", lines.len()));
    lines.join("\n") + "\n"
}

/// The row of `which`; none where nobody left one, and an error where what
/// stands there is no whole row of this executable's and this window's.
fn read(dir: &Path, head: &str, which: &str) -> Result<Option<Walk>, String> {
    let path = path(dir, which);
    match std::fs::read_to_string(&path) {
        Ok(text) => parse(&text, head, which)
            .map(Some)
            .map_err(|why| format!("{}: {why}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn parse(text: &str, head: &str, which: &str) -> Result<Walk, String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some((last, lines)) = lines.split_last() else {
        return Err("the row is empty".to_owned());
    };
    if *last != format!("{WHOLE}\t{}", lines.len()) || !text.ends_with('\n') {
        return Err(format!("the row is cut short at {last:?}"));
    }
    let mut walk = Walk::default();
    let mut heads = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let bits = |hex: &str| u64::from_str_radix(hex, 16).map_err(|e| format!("{line:?}: {e}"));
        match fields[..] {
            ["executable", of] if of != head => {
                return Err(format!("the row is of executable {of}, not {head}"));
            }
            ["window", of] if of != which => {
                return Err(format!("the row is of window {of}, not {which}"));
            }
            ["executable" | "window", _] => heads.push(fields[0]),
            ["blocks", n] => {
                heads.push(fields[0]);
                walk.blocks = n.parse().map_err(|e| format!("{line:?}: {e}"))?;
            }
            ["seen", field] => {
                walk.seen.insert(field.to_owned());
            }
            ["mask", word, dump, read] => {
                walk.masks
                    .insert(word.to_owned(), (bits(dump)?, bits(read)?));
            }
            ["skipped", record, key] => {
                walk.skipped.insert((record.to_owned(), key.to_owned()));
            }
            _ => return Err(format!("no line of a row: {line:?}")),
        }
    }
    if heads != ["executable", "window", "blocks"] {
        return Err(format!("the row is headed {heads:?}"));
    }
    if walk.blocks == 0 || walk.seen.is_empty() || walk.masks.is_empty() {
        return Err("the row registered nothing".to_owned());
    }
    Ok(walk)
}

/// Where `row` and `walk` part, a line each with both sides' values.
fn apart(row: &Walk, walk: &Walk) -> Vec<String> {
    let mut out = Vec::new();
    if row.blocks != walk.blocks {
        out.push(format!("blocks: row {}, walk {}", row.blocks, walk.blocks));
    }
    for f in row.seen.symmetric_difference(&walk.seen) {
        let side = if row.seen.contains(f) { "row" } else { "walk" };
        out.push(format!("{f}: compared in the {side} alone"));
    }
    let words: std::collections::BTreeSet<_> = row.masks.keys().chain(walk.masks.keys()).collect();
    for w in words {
        let (r, k) = (row.masks.get(w), walk.masks.get(w));
        if r != k {
            out.push(format!("{w}: (set, read) row {r:x?}, walk {k:x?}"));
        }
    }
    for (r, k) in row.skipped.symmetric_difference(&walk.skipped) {
        let of = (r.clone(), k.clone());
        let side = if row.skipped.contains(&of) {
            "row"
        } else {
            "walk"
        };
        out.push(format!("{r} {k}: skipped in the {side} alone"));
    }
    out
}

/// Which replay `window` is, asked of the window and played by nobody; none
/// where it does not come to one (its captures are not here).
fn asked(window: &Named) -> Option<String> {
    ASKED.with(|asked| *asked.borrow_mut() = Some(Vec::new()));
    let played = (window.walk)().is_some();
    let mut which = ASKED
        .with(|asked| asked.borrow_mut().take())
        .expect("asked");
    let name = window.function;
    assert!(
        !played,
        "{name} replays through no function that leaves rows"
    );
    assert!(which.len() < 2, "{name} is {} replays", which.len());
    which.pop()
}

/// Each of `windows`' registrations, by the row in `dir` or by a walk, and the
/// line that says which; every refusal at once where a row is no row.
fn taken(windows: &[Named], dir: Option<&Path>) -> Result<(Vec<Option<Walk>>, String), String> {
    let head = executable();
    let mut refused = Vec::new();
    let mut taken = Vec::new();
    for window in windows {
        let row = dir.map(|dir| asked(window).map_or(Ok(None), |which| read(dir, &head, &which)));
        taken.push(row.unwrap_or(Ok(None)).unwrap_or_else(|why| {
            refused.push(format!("{}: {why}", window.function));
            None
        }));
    }
    if !refused.is_empty() {
        let many = refused.len();
        return Err(format!("{many} rows refused:\n  {}", refused.join("\n  ")));
    }
    let bare: Vec<usize> = (0..windows.len()).filter(|&i| taken[i].is_none()).collect();
    let walking: Vec<&Named> = bare.iter().map(|&i| &windows[i]).collect();
    let started = std::time::Instant::now();
    for (&i, walk) in bare
        .iter()
        .zip(walk_by_module(&walking, coverage_walkers()))
    {
        taken[i] = walk;
    }
    let names: Vec<&str> = walking.iter().take(8).map(|w| w.function).collect();
    let said = format!(
        "Windows: {} of {} read off their widenings' rows, {} walked in {:.0} s, {} at once{}{}{}",
        windows.len() - bare.len(),
        windows.len(),
        bare.len(),
        started.elapsed().as_secs_f64(),
        coverage_walkers(),
        if bare.is_empty() { "" } else { ": " },
        names.join(", "),
        if bare.len() > names.len() {
            ", …"
        } else {
            ""
        },
    );
    Ok((taken, said))
}

/// [`super::coverage`]'s compared pin off the widenings' rows: the same judge.
#[test]
fn every_parsed_field_is_compared_by_a_widening_or_pinned() {
    let dir = directory();
    let (walks, said) = taken(WINDOWS, dir.as_deref()).unwrap_or_else(|why| panic!("{why}"));
    match &dir {
        // The runner says it after the test's own line, and never within it.
        Some(dir) => crate::walk::leave(&dir.join("said"), &format!("{said}\n")).expect("the word"),
        None => crate::walk::reader::aloud(&said),
    }
    if std::env::var_os("RON_VERIFY_WINDOW_ROWS").is_some() {
        let again = walk_by_module(&WINDOWS.iter().collect::<Vec<_>>(), coverage_walkers());
        let mut wrong = Vec::new();
        for ((window, row), walk) in WINDOWS.iter().zip(&walks).zip(&again) {
            let (row, walk) = (
                row.clone().unwrap_or_default(),
                walk.clone().unwrap_or_default(),
            );
            let lines = apart(&row, &walk);
            wrong.extend(lines.iter().map(|l| format!("{}: {l}", window.function)));
        }
        let many = WINDOWS.len();
        assert!(
            wrong.is_empty(),
            "rows apart from their walk:\n  {}",
            wrong.join("\n  ")
        );
        eprintln!("each of {many} windows' rows is what its walk registers");
    }
    judge(&walks);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_walk() -> Walk {
        Walk {
            blocks: 3,
            seen: ["Guy.pos".to_owned(), "UnitDump.who".to_owned()].into(),
            masks: [("UnitDump.unit_masks".to_owned(), (0xb, 0x3))].into(),
            skipped: [("LEADERDATA".to_owned(), "agendas[0]".to_owned())].into(),
        }
    }

    /// **A missing row is no row, and every other that is not its own is red.**
    #[test]
    fn a_reader_takes_a_whole_row_of_its_own_and_no_other() {
        let whole = text("1 2 3", "(a, b)", &a_walk());
        assert_eq!(parse(&whole, "1 2 3", "(a, b)"), Ok(a_walk()));
        let refused = |text: &str, head: &str, which: &str| parse(text, head, which).unwrap_err();
        assert!(refused("", "1 2 3", "(a, b)").contains("empty"));
        assert!(refused(&whole, "1 2 4", "(a, b)").contains("executable 1 2 3, not 1 2 4"));
        assert!(refused(&whole, "1 2 3", "(a, c)").contains("window (a, b), not (a, c)"));
        let cut = whole.replace("seen\tGuy.pos\n", "");
        assert!(refused(&cut, "1 2 3", "(a, b)").contains("cut short"));
        let half = &whole[..whole.len() - 1];
        assert!(refused(half, "1 2 3", "(a, b)").contains("cut short"));
        let bare = text("1 2 3", "(a, b)", &Walk::default());
        assert!(refused(&bare, "1 2 3", "(a, b)").contains("registered nothing"));
        let headless = whole.replace("blocks\t3", "seen\tGuy.x");
        assert!(refused(&headless, "1 2 3", "(a, b)").contains("headed"));
    }

    /// Both sides' values, at the record, the word and the key they part on.
    #[test]
    fn two_registrations_part_by_name() {
        let (row, mut walk) = (a_walk(), a_walk());
        assert!(apart(&row, &walk).is_empty());
        walk.blocks = 4;
        walk.seen.remove("Guy.pos");
        walk.masks
            .insert("UnitDump.unit_masks".to_owned(), (0xb, 0x1));
        walk.skipped.clear();
        assert_eq!(
            apart(&row, &walk),
            [
                "blocks: row 3, walk 4",
                "Guy.pos: compared in the row alone",
                "UnitDump.unit_masks: (set, read) row Some((b, 3)), walk Some((b, 1))",
                "LEADERDATA agendas[0]: skipped in the row alone",
            ]
        );
    }

    /// **Every window says which replay it is without a replay**, and no two of
    /// them are one: a row is one window's.
    #[test]
    fn every_window_is_a_replay_of_its_own() {
        let which: Vec<Option<String>> = WINDOWS.iter().map(asked).collect();
        if which.iter().any(Option::is_none) {
            eprintln!("skipping: the open words' captures are not all on disk");
            return;
        }
        let mut stood = std::collections::BTreeMap::new();
        for (window, which) in WINDOWS.iter().zip(which) {
            if let Some(other) = stood.insert(which, window.function) {
                panic!("{} and {other} are one replay", window.function);
            }
        }
    }
}
