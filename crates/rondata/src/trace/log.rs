//! **A trace log's bytes, and the lister of what each reader takes from
//! them** (item 5033; DECISIONS 173 §5).
//!
//! A `rontrace.log` holds three things a test reads: the checksum hook's
//! **sums** (`checksums`: the fifteen lines and their total a state, with
//! the `FRAME` and `INFO` records that vouch for the take), the **draws**
//! (`Trace::parse` and `card::draws`: every generator step, proxied call
//! and card record), the **function list** (`Trace::first_entry`: each
//! function's first entry) and the **setup path** (`mapgen`'s streaming
//! readers: the draws before the first `FRAME`, never the rest). A held-out row's pin reads only the sums, a
//! few kilobytes, from a log of 100 to 700 MB.
//!
//! Every parser of a log takes a [`Log`], never bare bytes, so the
//! compiler holds every reader to one door: [`Log::read`] keeps the path a
//! log was read from, and each parser writes the lister's row for it
//! ([`Log::took`]). A row is `kind`, the log's path and the test, path and
//! test in hex, in `<RON_FIXTURE_AUDIT_DIR>/<pid>.logs` beside the fixture
//! audit's requests (the gate globs only `*.tsv`). The rows are written at
//! run time, not under `cfg(test)`, so a reader in another crate's tests
//! (the client's card readers) lists too. `tools/trace/sums.py` reads
//! them.
//!
//! **A sums file** (`<log>.sums`, `tools/trace/sums.py`) is the log in its
//! own format with only the records the sums take: the header, every
//! `FRAME` (2), `INFO` (5) and checksum (13) record, in order. Its header's
//! last word is [`SUMS`]. `testenv::experiment` hands one out only once the
//! log has gone cold. A draws or function reader handed one refuses it
//! (`Trace::parse` and `card::draws` panic): it holds no draw, and a test
//! that read none would pass on nothing.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A sums file's header word 7: `SUMS`, little-endian.
pub const SUMS: u32 = 0x534d_5553;

/// A sums file's header word 6 when it keeps **the head** (item 5048):
/// every record before the first `FRAME`, whole, which is the setup path
/// `mapgen`'s streaming readers take. `HEAD`, little-endian.
pub const HEAD: u32 = 0x4441_4548;

/// A trace log's bytes and the path they came from.
#[derive(Clone, Debug)]
pub struct Log {
    bytes: Vec<u8>,
    path: Option<PathBuf>,
}

impl std::ops::Deref for Log {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Log {
    /// The log at `path`, read whole. The lister's rows name `path`.
    ///
    /// **A log gone cold is read as its sums file** (item 5051): where
    /// `path` does not stand and `<path>.sums` does, the sums file is read
    /// and the rows name it. A reader that opens a log by a path of its own
    /// (the client's, `adler_solve`'s take) is then served as the door's
    /// readers are: a sums reader reads on, and a draws or function reader
    /// panics in [`Log::took`] naming the thaw, where it would have read a
    /// missing file as a skip and passed on nothing.
    pub fn read(path: &Path) -> std::io::Result<Log> {
        let mut sums = path.as_os_str().to_owned();
        sums.push(".sums");
        let sums = PathBuf::from(sums);
        // The log first, and its sums file only when the log is not there:
        // one open decides, so a log that goes cold between a look and a
        // read is still served. A booking gate freezes its landings' takes
        // beside the lanes that are out (`docs/DECISIONS.md` entry 186 §2).
        // One open site for both, so the lister of raw opens counts it once
        // (`capture::readers`). The error a caller sees is the log's own.
        let mut missing = None;
        for from in [path, sums.as_path()] {
            match std::fs::read(from) {
                Ok(bytes) => {
                    return Ok(Log {
                        bytes,
                        path: Some(from.to_path_buf()),
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && missing.is_none() => {
                    missing = Some(e);
                }
                Err(e) => return Err(missing.unwrap_or(e)),
            }
        }
        Err(missing.expect("the log's own error, kept when its sums file is missing too"))
    }

    /// Bytes no file holds: a test's own log, or a cut of one. Writes no
    /// lister row.
    pub fn authored(bytes: Vec<u8>) -> Log {
        Log { bytes, path: None }
    }

    /// The path the log was read from, if it was read.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Whether this is a sums file: header word 7 is [`SUMS`].
    pub fn is_sums(&self) -> bool {
        self.word(7) == Some(SUMS)
    }

    /// Whether this is a sums file that keeps the head: word 6 is
    /// [`HEAD`] as well (item 5048).
    pub fn has_head(&self) -> bool {
        self.is_sums() && self.word(6) == Some(HEAD)
    }

    fn word(&self, i: usize) -> Option<u32> {
        self.bytes
            .get(4 * i..4 * i + 4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
    }

    /// **A reader took `kind` from this log**: `sums`, `draws`,
    /// `functions` or `setup`. Writes the lister's row; a draws or function
    /// reader on a sums file panics, naming the log to ask whole, and so
    /// does a setup reader on one that does not keep the head (item 5048).
    pub fn took(&self, kind: &str) {
        let served = kind == "sums" || (kind == "setup" && self.has_head());
        if !served && self.is_sums() {
            panic!(
                "{}: a sums file holds no {kind}; this reader needs the log whole \
                 (thaw it, tools/trace/freeze.py --thaw, or unset RON_LOG_SUMS; item 5033)",
                self.path
                    .as_deref()
                    .unwrap_or(Path::new("<authored>"))
                    .display()
            );
        }
        if let Some(path) = &self.path {
            row(kind, path);
        }
    }
}

/// **A reader that streams a log by its path** (`mapgen::setup_draws`,
/// `mapgen::make_draws`: the setup path's first records, never the whole
/// file) took `kind` from it: the same row and refusal as [`Log::took`],
/// from the header it read.
pub(crate) fn streamed(kind: &str, path: &Path, header: &[u8; 32]) {
    Log {
        bytes: header.to_vec(),
        path: Some(path.to_path_buf()),
    }
    .took(kind);
}

fn hex(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

fn line(kind: &str, path: &Path, test: &str) -> String {
    format!("{kind}\t{}\t{}\n", hex(&path.to_string_lossy()), hex(test))
}

thread_local! {
    /// The rows this thread made, kept in place of the file while a test
    /// of the lister turns it on ([`rows`]).
    static ROWS: std::cell::RefCell<Option<Vec<String>>> =
        const { std::cell::RefCell::new(None) };
}

/// `body`'s value, and the lister rows this thread made while it ran,
/// written nowhere (a test of the lister itself).
pub fn rows<T>(body: impl FnOnce() -> T) -> (T, Vec<String>) {
    ROWS.with(|rows| *rows.borrow_mut() = Some(Vec::new()));
    let value = body();
    let rows = ROWS.with(|rows| rows.borrow_mut().take().unwrap_or_default());
    (value, rows)
}

/// Writes one lister row (`Trace::first_entry`'s `functions`).
pub(crate) fn row(kind: &str, path: &Path) {
    let test = std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_owned();
    let line = line(kind, path, &test);
    let captured = ROWS.with(|rows| {
        rows.borrow_mut()
            .as_mut()
            .map(|rows| rows.push(line.clone()))
            .is_some()
    });
    if captured || path.starts_with(std::env::temp_dir()) {
        return;
    }
    let Some(directory) = std::env::var_os("RON_FIXTURE_AUDIT_DIR") else {
        return;
    };
    static SEEN: Mutex<std::collections::BTreeSet<String>> =
        Mutex::new(std::collections::BTreeSet::new());
    if !SEEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(line.clone())
    {
        return;
    }
    let file = Path::new(&directory).join(format!("{}.logs", std::process::id()));
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .expect("cannot persist the trace logs' lister rows");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(records: &[[u32; 8]], sums: bool) -> Vec<u8> {
        let head = [
            super::super::MAGIC,
            2,
            0x40_0000,
            0,
            0,
            0,
            0,
            if sums { SUMS } else { 0 },
        ];
        std::iter::once(&head)
            .chain(records)
            .flat_map(|r| r.iter().flat_map(|w| w.to_le_bytes()))
            .collect()
    }

    /// A row is kind, path and test, in hex.
    #[test]
    fn a_lister_row_is_kind_path_and_test() {
        assert_eq!(line("sums", Path::new("/a/l"), "t"), "sums\t2f612f6c\t74\n");
    }

    /// **Each parser writes its own kind for a log read from a file, and
    /// none for an authored one** (item 5033). A mutation that drops a
    /// parser's `took` turns this red.
    #[test]
    fn each_reader_writes_what_it_takes() {
        let path = PathBuf::from(format!(
            "/nonexistent-5033-{}/rontrace.log",
            std::process::id()
        ));
        let read = Log {
            bytes: log(&[[2, 0, 0, 0, 0, 0, 0, 0], [5, 7, 0, 0, 0, 0, 0, 0]], false),
            path: Some(path.clone()),
        };
        let ((), got) = rows(|| {
            let _ = super::super::checksums::sets(&read);
            let t = super::super::Trace::parse(&read).unwrap();
            let _ = t.first_entry(0x40_1000);
            let _ = super::super::card::draws(&read);
            let _ = super::super::checksums::sets(&Log::authored(read.bytes.clone()));
        });
        let me = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_owned();
        let want: Vec<String> = ["sums", "draws", "functions", "draws"]
            .iter()
            .map(|k| line(k, &path, &me))
            .collect();
        assert_eq!(got, want);
    }

    /// **Every reader that streams a log by its path names what it takes**
    /// (item 5033): a file outside `trace` that checks a log's `RONT`
    /// header itself calls [`streamed`] or [`Log::took`] as often, so a new
    /// reader of a log's bytes cannot read a log the lister never sees.
    /// Seen red by deleting one of `mapgen`'s two calls. **The header in
    /// every spelling** (item 5051): `blind::entered` checked it as
    /// `0x544E_4F52`, which this guard did not count, and the blind list's
    /// traces went cold under it. A spelling inside a test's authored
    /// bytes is not a reader: a comparison is counted (`!=` or `==` before
    /// the header), and the file's `#[cfg(test)]` tail is not read.
    #[test]
    fn every_streaming_reader_writes_its_row() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut stack = vec![crates];
        let mut off = Vec::new();
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    if !p.ends_with("target") && !p.ends_with("trace") {
                        stack.push(p);
                    }
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let whole = std::fs::read_to_string(&p).unwrap();
                    let src = whole.split("#[cfg(test)]").next().unwrap_or_default();
                    let checks = [
                        "b\"RONT\"",
                        "0x544E_4F52",
                        "0x544e_4f52",
                        "0x544E4F52",
                        "0x544e4f52",
                    ]
                    .iter()
                    .flat_map(|s| [format!("!= {s}"), format!("== {s}")])
                    .map(|s| src.matches(&s).count())
                    .sum::<usize>();
                    let rows =
                        src.matches("log::streamed(").count() + src.matches(".took(\"").count();
                    if checks > rows {
                        off.push(format!(
                            "{}: {checks} header checks, {rows} rows",
                            p.display()
                        ));
                    }
                }
            }
        }
        assert!(
            off.is_empty(),
            "a streaming log reader writes no lister row: {off:?}"
        );
    }

    /// **A sums file serves the sums and refuses a draws reader** (item
    /// 5033): it holds no draw, and a test handed one would pass on nothing.
    #[test]
    fn a_sums_file_refuses_a_draws_reader() {
        let sums = Log::authored(log(&[[2, 0, 0, 0, 0, 0, 0, 0]], true));
        assert!(sums.is_sums());
        assert!(super::super::checksums::sets(&sums).is_empty());
        let draws = std::panic::catch_unwind(|| super::super::Trace::parse(&sums));
        let card = std::panic::catch_unwind(|| super::super::card::draws(&sums));
        assert!(
            draws.is_err() && card.is_err(),
            "a draws reader took a sums file"
        );
        assert!(!Log::authored(log(&[], false)).is_sums());
    }

    /// **A log gone cold is read as its sums file** (item 5051): a reader by
    /// a path of its own is served as the door's readers are, and a draws
    /// reader is refused loudly rather than skipping on a missing file.
    #[test]
    fn a_cold_log_read_by_its_path_is_its_sums_file() {
        let dir = std::env::temp_dir().join(format!("read-5051-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rontrace-run1.log");
        let sums = dir.join("rontrace-run1.log.sums");
        std::fs::write(&path, log(&[], false)).unwrap();
        std::fs::write(&sums, log(&[[2, 0, 0, 0, 0, 0, 0, 0]], true)).unwrap();
        let hot = Log::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let cold = Log::read(&path).unwrap();
        std::fs::remove_file(&sums).unwrap();
        let gone = Log::read(&path);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!hot.is_sums() && hot.path() == Some(path.as_path()));
        assert!(cold.is_sums() && cold.path() == Some(sums.as_path()));
        assert!(std::panic::catch_unwind(|| cold.took("draws")).is_err());
        assert!(gone.is_err(), "no log and no sums file is a missing file");
    }

    /// **A setup reader takes a sums file that keeps the head and refuses
    /// one that does not** (item 5048): the sums-only form holds no draw
    /// before the first `FRAME`, and `setup_draws` would read an empty
    /// setup path from it and pass on nothing.
    #[test]
    fn a_setup_reader_takes_the_head_and_refuses_the_sums_alone() {
        let mut head = log(&[[2, 0, 0, 0, 0, 0, 0, 0]], true);
        head[24..28].copy_from_slice(&HEAD.to_le_bytes());
        let head = Log {
            bytes: head,
            path: Some(PathBuf::from("/nonexistent-5048/rontrace-run1.log.sums")),
        };
        let bare = Log::authored(log(&[[2, 0, 0, 0, 0, 0, 0, 0]], true));
        assert!(head.has_head() && !bare.has_head());
        let ((), got) = rows(|| head.took("setup"));
        assert_eq!(got.len(), 1, "the setup row is written");
        assert!(std::panic::catch_unwind(|| bare.took("setup")).is_err());
        assert!(std::panic::catch_unwind(|| head.took("draws")).is_err());
        assert!(!Log::authored(log(&[], false)).has_head());
    }
}
