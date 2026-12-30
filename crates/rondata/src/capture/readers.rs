//! **Every reader of a path under this crate, held to a reason** (item
//! 5097). A dump past 2^31 bytes is kept in pieces (`tools/trace/split.py
//! --dumps`, item 5034), and a reader that opens a dump's path itself reads
//! the first piece, a gigabyte, as the whole dump without a word: at the
//! pass of 2026-12-06 `diff::transfer`'s `extract` did, and its leaf test
//! read 470,512 pairs against 481,848 (DECISIONS 177 §9). A dump's bytes go
//! through [`crate::capture::open`], [`crate::capture::read_bytes`] or
//! [`crate::capture::read_string`], which open the pieces as one file.
//!
//! So every other `File::open`, `fs::read` and `fs::read_to_string` in the
//! crate's source, tests included, is counted here by file and named for
//! what it opens. A new open in any file moves its count and fails the
//! lister with the site printed: an open of a dump moves to the door, and
//! any other names its reason here. A comment line is not counted.

/// The install's own files: XML, art, the executable, its PDB and linker
/// map, the AI's scripts. Never a dump.
const INSTALL: &str = "the install's files";
/// The install's files, and two trace logs (`setup_draws`, `make_draws`)
/// read to their first frame; `split.py` never splits a trace log.
const INSTALL_TRACE: &str = "the install's files and a trace log's head";
/// This repository's own text: the crate's sources, `docs/`, the queue,
/// the RUNS ledger, `tools/gamelog/golden/*.cmd` scripts.
const OURS: &str = "this repository's own text";
/// A lab experiment's table, a packet's `values.tsv` or `stream.tsv`, a
/// JSON report, a take's `receipt.json`. Never a dump.
const TABLE: &str = "a lab table, a packet's print or a receipt";
/// A take's `receipt.json`, the queue, and the crate's own source.
const RECEIPT_QUEUE: &str = "a take's receipt, the queue and our source";
/// The coverage scripts under `tools/gamelog/coverage/` and the install's
/// `sound.xml`; the take's own dump goes through the door.
const SCRIPTS: &str = "a coverage script and the install's sound table";
/// A cache or sidecar this crate wrote: the frame index, the persisted
/// observations, the oracle's generation, `diff::transfer`'s records.
const CACHE: &str = "a cache this crate wrote";
/// A file a test wrote for itself, in a temp directory.
const SCRATCH: &str = "a test's own temp file";
/// A recorded game (`.rcx`, `.rpl`): the original's recording, not its dump.
const RECORDING: &str = "a recorded game";
/// A `.rcap` archive's codec and its tests; `split.py` splits no archive.
const ARCHIVE: &str = "a .rcap archive";
/// A step R record's pieces (`trace::ranges::Pieces`, the door's own
/// reader) and a trace log, which `split.py` never splits.
const TRACE: &str = "a step R record's pieces or a trace log";
/// `llvm-pdbutil`'s type stream dump, which is not the game's.
const TYPES: &str = "a PDB types dump";
/// The Ghidra decompile export's text (`~/ghidra-projects/decomp/funcs/`),
/// which is not the game's and never a dump.
const EXPORT: &str = "the decompile export's text";
/// The door itself: `Source::open`'s plain arm.
const DOOR: &str = "the door";
/// This lister: its patterns, its scan of the sources, and its scratch
/// test's raw read of a first piece.
const LISTER: &str = "this lister";

/// What a widening of this run registered, by `diff::coverage_rows`.
const WINDOW: &str = "a row this run's own tests left";

/// The walker's executable and the recording it digests, whole; the take goes
/// through the door.
const WALKED: &str = "the walker, a recording and the install, for their digests";

/// `(file under src/, raw opens, what they open)`.
const READERS: &[(&str, usize, &str)] = &[
    ("artdata.rs", 16, INSTALL),
    ("bin/rondata.rs", 3, INSTALL),
    ("bin/walk.rs", 2, OURS),
    ("blind.rs", 2, OURS),
    ("capture/archive.rs", 10, ARCHIVE),
    ("capture/indexed.rs", 2, CACHE),
    ("capture/indexed/observations/persistent.rs", 2, CACHE),
    ("capture/readers.rs", 5, LISTER),
    ("capture/source.rs", 1, DOOR),
    ("census.rs", 1, OURS),
    ("checksum/tests.rs", 1, TABLE),
    ("corpus.rs", 1, OURS),
    ("debug_view.rs", 2, SCRATCH),
    ("diff/audit.rs", 2, OURS),
    ("diff/build.rs", 1, TABLE),
    ("diff/checksum_frames.rs", 1, TABLE),
    ("diff/checksum_frames/record.rs", 1, TABLE),
    ("diff/checksum_lines.rs", 1, TABLE),
    ("diff/checksum_lines/candidates.rs", 2, TABLE),
    ("diff/checksum_lines/deaths.rs", 3, TABLE),
    ("diff/checksum_lines/packets.rs", 2, TABLE),
    ("diff/checksum_lines/packets/city_names.rs", 1, TABLE),
    ("diff/coverage.rs", 1, OURS),
    ("diff/coverage_pair.rs", 1, TABLE),
    ("diff/coverage_rows.rs", 1, WINDOW),
    ("diff/diplomacy_take.rs", 3, SCRIPTS),
    ("diff/endpoint.rs", 1, OURS),
    ("diff/floors.rs", 25, OURS),
    ("diff/game_end.rs", 2, RECEIPT_QUEUE),
    ("diff/golden/cases_setup.rs", 1, INSTALL),
    ("diff/handlers.rs", 1, TABLE),
    ("diff/held_all.rs", 1, OURS),
    ("diff/held_leaves.rs", 1, OURS),
    ("diff/held_out.rs", 6, RECEIPT_QUEUE),
    ("diff/held_thirty_third.rs", 1, OURS),
    ("diff/held_thirty_fourth.rs", 1, OURS),
    ("diff/held_thirty_seventh.rs", 3, EXPORT),
    ("diff/held_thirty_sixth.rs", 1, EXPORT),
    ("diff/oracle.rs", 2, CACHE),
    ("diff/oracle/gc.rs", 1, SCRATCH),
    ("diff/pivot_tables.rs", 1, TABLE),
    ("diff/recording_orders.rs", 2, RECORDING),
    ("diff/sample.rs", 1, OURS),
    ("diff/second.rs", 1, TABLE),
    ("diff/slots.rs", 1, OURS),
    ("diff/start.rs", 1, INSTALL),
    ("diff/transfer.rs", 1, CACHE),
    ("diff/walk_coverage.rs", 1, TABLE),
    ("free/ages.rs", 1, INSTALL),
    ("golden.rs", 2, OURS),
    ("lib.rs", 2, INSTALL),
    ("load.rs", 1, INSTALL),
    ("lobby.rs", 2, INSTALL),
    ("mapgen.rs", 18, INSTALL_TRACE),
    ("mountains.rs", 3, INSTALL),
    ("pdb.rs", 1, INSTALL),
    ("pe.rs", 1, INSTALL),
    ("recgame.rs", 1, RECORDING),
    ("rules_section.rs", 2, INSTALL),
    ("rules_section/levels.rs", 1, TABLE),
    ("stores.rs", 1, INSTALL),
    ("testenv/fixture_audit.rs", 1, SCRATCH),
    ("testenv/source.rs", 2, OURS),
    ("trace.rs", 2, OURS),
    ("trace/log.rs", 2, TRACE),
    ("trace/ranges.rs", 3, TRACE),
    ("typesdump.rs", 1, TYPES),
    ("walk.rs", 2, WALKED),
    ("walk/reader.rs", 3, OURS),
    ("walk/writes.rs", 2, OURS),
    ("writers.rs", 8, OURS),
];

const OPENS: [&str; 3] = ["File::open(", "fs::read(", "fs::read_to_string("];

/// Every raw open in the crate's source, as `(file, line, text)`.
fn sites() -> Vec<(String, usize, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![root.clone()];
    let mut out = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&path).expect("read");
            for (n, line) in text.lines().enumerate() {
                if line.trim_start().starts_with("//") {
                    continue;
                }
                for open in OPENS {
                    for _ in line.matches(open) {
                        out.push((rel.clone(), n + 1, line.trim().to_owned()));
                    }
                }
            }
        }
    }
    out.sort();
    out
}

/// The lister: every file's raw opens are the count `READERS` names, and
/// no file opens a path that `READERS` does not name.
#[test]
fn every_reader_of_a_path_opens_a_dump_through_the_door_or_names_its_reason() {
    let sites = sites();
    let mut wrong = Vec::new();
    let mut files: Vec<&str> = sites.iter().map(|(f, _, _)| f.as_str()).collect();
    files.dedup();
    for file in &files {
        let here: Vec<_> = sites.iter().filter(|(f, _, _)| f == file).collect();
        match READERS.iter().find(|(f, _, _)| f == file) {
            Some((_, n, _)) if *n == here.len() => {}
            listed => {
                wrong.push(format!(
                    "{file}: {} raw opens, listed {}:\n{}",
                    here.len(),
                    listed.map_or_else(
                        || "nowhere".to_owned(),
                        |(_, n, why)| format!("{n} ({why})")
                    ),
                    here.iter()
                        .map(|(_, n, l)| format!("    {file}:{n}  {l}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                ));
            }
        }
    }
    for (file, _, _) in READERS {
        if !files.contains(file) {
            wrong.push(format!("{file}: listed, and opens nothing now"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a raw open of a path that is not held to a reason: a dump's goes through \
         `crate::capture::open`/`read_bytes`/`read_string` (its pieces), anything \
         else names its reason in `capture::readers::READERS`\n{}",
        wrong.join("\n")
    );
}

/// The door reads a dump in pieces whole, and a raw open of its path reads
/// the first piece only: the fault the lister holds out, shown once.
#[test]
fn the_door_reads_every_piece_and_a_raw_open_reads_the_first() {
    let dir = std::env::temp_dir().join(format!("readers-5097-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("gamelog-x.txt");
    std::fs::write(&path, b"BEGIN GAME\n").unwrap();
    std::fs::write(dir.join("gamelog-x.txt.1"), b" BEGIN FRAME 1\n").unwrap();
    std::fs::write(dir.join("gamelog-x.txt.2"), b"  value 1\n").unwrap();
    let whole = "BEGIN GAME\n BEGIN FRAME 1\n  value 1\n";
    assert_eq!(super::read_string(&path).unwrap(), whole);
    assert_eq!(super::read_bytes(&path).unwrap(), whole.as_bytes());
    assert_eq!(
        super::open(&path).unwrap().len().unwrap(),
        whole.len() as u64
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "BEGIN GAME\n");
    let _ = std::fs::remove_dir_all(&dir);
}
