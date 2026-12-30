//! **No rider asks the sim a question that writes** (item 5777, DECISIONS 225's
//! A9). A rider is shown a `&Sim`, and that is not enough: `Movement::coll_copies`
//! is the pathfinder's own state in a cell, and a probe behind `&self` puts a copy in
//! it that the next search reads. One rider that asked for a nearby spot would move
//! the play every other rider of the walk is reading.
//!
//! The scan goes by name: a function writes where its body borrows the cell, or calls
//! one that does and takes no `&mut` to the sim. **Nothing of this crate but its tests
//! and the golden captures' scripts calls one**, which holds the riders and whatever they come to call.

use crate::writers::{blank_tests, close_brace, ident_at, ident_before, is_ident, sim_files};
use std::collections::BTreeSet;
use std::path::Path;

/// The cells the sim's own structs hold, each `file: field`. The world's two are
/// memos keyed by all they read, and a read of them moves nothing; a new one is ruled
/// here first.
const CELLS: [&str; 3] = [
    "movement.rs: coll_copies",
    "world.rs: SlopeMemo",
    "world.rs: slots",
];

/// How many functions of the sim write it so: one more, and its callers here are read
/// for it by the same scan.
const WRITERS: usize = 26;

/// `text` without its tests and its comments, which name what they do not call.
fn code(text: String) -> Vec<u8> {
    let mut bytes = text.into_bytes();
    blank_tests(&mut bytes);
    let text = String::from_utf8(bytes).expect("a source is text");
    let bare = |l: &str| l.split("//").next().unwrap_or_default().to_owned() + "\n";
    text.lines().map(bare).collect::<String>().into_bytes()
}

/// Each function of `src` with a body: its name, what stands between that and the
/// body, and the body.
fn functions(src: &[u8]) -> Vec<(String, String, Vec<u8>)> {
    let mut out = Vec::new();
    for i in 0..src.len() {
        if !src[i..].starts_with(b"fn ") || (i > 0 && is_ident(src[i - 1])) {
            continue;
        }
        let (name, from) = ident_at(src, i + 3);
        // `[u16; 16]` has the one `;` a signature may hold.
        let mut square = 0;
        let end = src[from..].iter().position(|b| {
            square += i32::from(*b == b'[') - i32::from(*b == b']');
            *b == b'{' || (*b == b';' && square == 0)
        });
        let Some(open) = end.map(|n| from + n).filter(|at| src[*at] == b'{') else {
            continue;
        };
        let says = String::from_utf8_lossy(&src[from..open]).into_owned();
        out.push((
            name.to_owned(),
            says,
            src[open..=close_brace(src, open)].to_vec(),
        ));
    }
    out
}

/// The names `body` calls.
fn calls(body: &[u8]) -> BTreeSet<&str> {
    let at = (1..body.len()).filter(|i| body[*i] == b'(' && is_ident(body[i - 1]));
    at.map(|i| ident_before(body, i)).collect()
}

/// The functions of `sources` that write the cell behind a shared reference.
fn writers(sources: &[Vec<u8>]) -> BTreeSet<String> {
    let all: Vec<_> = sources.iter().flat_map(|s| functions(s)).collect();
    // One that takes the sim to itself is no rider's to call.
    let shared = |says: &str| !says.contains("&mut self") && !says.contains("&mut Sim");
    let all: Vec<_> = all.iter().filter(|(_, says, _)| shared(says)).collect();
    let mut found = BTreeSet::new();
    loop {
        let before = found.len();
        for (name, _, body) in &all {
            let own = String::from_utf8_lossy(body).contains("coll_copies.borrow_mut()");
            if own || calls(body).iter().any(|c| found.contains(*c)) {
                found.insert(name.clone());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

fn of_the_sim() -> Vec<(String, Vec<u8>)> {
    let own = sim_files().into_iter().filter(|(_, tests)| !tests);
    own.map(|(path, _)| {
        let text = std::fs::read_to_string(&path).expect("a source");
        let name = path.file_name().expect("a name").to_string_lossy();
        (name.into_owned(), code(text))
    })
    .collect()
}

/// This crate's own sources beside the walk's readers and the tests.
fn of_this_crate(dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).expect("a directory") {
        let path = entry.expect("an entry").path();
        let name = path.to_string_lossy().into_owned();
        if path.is_dir() {
            of_this_crate(&path, out);
        } else if name.ends_with(".rs")
            && !name.ends_with("tests.rs")
            // The golden captures' scripts, on sims they build themselves.
            && !name.ends_with("/src/golden.rs")
        {
            out.push((
                name,
                code(std::fs::read_to_string(&path).expect("a source")),
            ));
        }
    }
}

/// What `rider` calls of `writers`.
fn asked<'a>(rider: &[u8], writers: &'a BTreeSet<String>) -> Vec<&'a str> {
    let own = calls(rider);
    let own = writers.iter().filter(|w| own.contains(w.as_str()));
    own.map(String::as_str).collect()
}

#[test]
fn no_rider_asks_the_sim_what_writes() {
    let sim = of_the_sim();
    let mut here = Vec::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    of_this_crate(&src, &mut here);
    let of_sim: Vec<_> = sim.iter().map(|s| s.1.clone()).collect();
    let in_sim = writers(&of_sim);
    // The scan is of the right code: the probe, what asks it and what asks those.
    for name in ["probe_slots", "find_collision", "find_nearby_spot"] {
        assert!(in_sim.contains(name), "{name} is not among {in_sim:?}");
    }
    assert_eq!(in_sim.len(), WRITERS, "{in_sim:?}");

    let calling = here.iter().flat_map(|(file, text)| {
        let own = functions(text).into_iter();
        let own = own.map(|(name, _, body)| (name, asked(&body, &in_sim).join(", ")));
        let own = own.filter(|(_, found)| !found.is_empty());
        own.map(move |(name, found)| format!("{file}: {name} calls {found}"))
    });
    let calling: Vec<String> = calling.collect();
    assert_eq!(calling, Vec::<String>::new());
    // The riders are among what was read, and one that asks is seen.
    for rider in super::RIDERS {
        let name = format!("/src/walk/{rider}.rs");
        let (_, text) = here
            .iter()
            .find(|h| h.0.ends_with(&name))
            .expect("a rider's");
        let more = [text, &b"at.built.sim.find_nearby_spot(p);"[..]].concat();
        assert_eq!(asked(&more, &in_sim), ["find_nearby_spot"]);
    }
}

/// **The cell the guard goes by is the only one** that is not a memo.
#[test]
fn the_sim_holds_no_cell_that_is_not_ruled() {
    let mut found = BTreeSet::new();
    for (name, text) in of_the_sim() {
        let text = String::from_utf8(text).expect("text");
        for line in text.lines().map(str::trim) {
            let kinds = ["Cell<", "Mutex<", "RwLock<", "OnceLock<", "Atomic"];
            let held = kinds.iter().any(|k| line.contains(k));
            let words = line
                .trim_start_matches("pub ")
                .trim_start_matches("struct ");
            let (field, _) = ident_at(words.as_bytes(), 0);
            // A static is no part of a sim, and a constructor's line declares nothing.
            if held && !["static", "use", "let", "fn"].contains(&field) {
                found.insert(format!("{name}: {field}"));
            }
        }
    }
    assert_eq!(found, CELLS.map(str::to_owned).into());
}
