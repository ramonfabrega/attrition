//! Reads Rise of Nations' shipped data tables out of an installed copy.
//!
//! Nothing from the game lives in this repository and nothing ever will. This
//! crate takes a path to the user's own install and reads from it, which is
//! both the legal line and the reason the tools have to be careful about where
//! they look.
//!
//! # What the data actually is
//!
//! Six ordered tables and a pool of global constants, all of them C arrays
//! serialised to XML by an editor in 2002. The engine parses them
//! **positionally** — see [`table`] and `docs/FORMATS.md` — so a record's
//! index is its type id and element names are documentation.
//!
//! The shipped `.dtd` files are stale XMLSpy output and describe neither the
//! current structure nor the current ordering. They are not used here.
//!
//! # Example
//!
//! ```no_run
//! use rondata::Install;
//!
//! let install = Install::new("/path/to/Rise of Nations");
//! let rules = install.rules()?;
//! println!("{} constants, {} nations", rules.constants.len(), rules.tribes.len());
//! # Ok::<(), rondata::Error>(())
//! ```

pub mod artdata;
pub mod balance;
pub mod blind;
pub mod capture;
pub mod census;
pub mod checksum;
pub mod commands;
pub mod corpus;
pub mod cursors;
pub mod debug_view;
pub mod diff;
pub mod dump;
pub mod free;
pub mod gamelog;
pub mod golden;
pub mod help;
pub mod input;
pub mod ledger;
pub mod load;
pub mod lobby;
pub mod mapgen;
pub mod mountains;
pub mod pdb;
pub mod pe;
pub mod prefs;
pub mod recgame;
pub mod rules_section;
pub mod scalar;
pub mod script;
pub mod stores;
pub mod table;
pub mod trace;
pub mod tuning;
pub mod typesdump;
pub mod walk;

// The harness read against the simulation: a field [`diff`] compares that
// nothing in `crates/sim` ever writes is a row that passes vacuously.
#[cfg(test)]
mod writers;

use std::path::{Path, PathBuf};

pub use scalar::{Cost, Range, Resource, Scalar};
pub use table::{Error, Field, Record, Table};
pub use tuning::{Drift, drift};

/// A path to the user's installed copy of the game.
#[derive(Clone, Debug)]
pub struct Install {
    root: PathBuf,
}

/// The tables that live in `rules.xml`.
///
/// One file, several unrelated arrays, because in 2002 that was one header.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    /// Global tuning. 723 slots in the shipped file, of which the stale DTD
    /// describes 156 — and five names appear twice.
    pub constants: Table,
    /// Technology bonuses, each carrying one prerequisite.
    pub tech_bonuses: Table,
    /// Unit formations: line, wedge, column, and the rest.
    pub formations: Table,
    /// Gatherable land types, each with the resources it makes.
    pub lands: Table,
    /// The 24 nations, as pointers to per-nation files.
    pub tribes: Table,
    /// Setup enumerations, keyed by the `id` attribute of their parent —
    /// `mapstyles`, `victories`, `poplimits`, and so on.
    pub categories: Vec<(String, Table)>,
}

/// One nation, as its own file under `tribes/` states it — the half of
/// `Tribe` that is not in `rules.xml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TribeDef {
    /// `<TRIBE name>`: the display name `ScenarioFuncSet::find_nation`
    /// answers and the scripts compare.
    pub name: String,
    /// `<UNIT_CONTINENT>`, `Tribe +0x68` — which of the six unit art
    /// styles this nation's units are drawn in, and one of the four
    /// coordinates `GraphicPieces::get_unit_gpiece` sums
    /// (`sim::units::anim::PIECES_PER_STYLE`).
    pub unit_continent: i32,
    /// `<BUILD_CONTINENT>`, `Tribe +0x64` — the nation's building art
    /// style, which `get_unit_gpiece` also reads for an unpacked merchant
    /// (`sim::tech::Tribe::build_continent`; item 3369).
    pub build_continent: i32,
    /// `<BACKUP_BUILD_CONTINENT>`, `Tribe +0x60` — the style
    /// `GraphicPieces::get_build_gpiece@0090bce0` walks second, where the
    /// nation's own has no `<BUILD>` for a type (item 4035).
    pub backup_build_continent: i32,
    /// `<CITIES>`'s `<CITY>` texts, in file order and trimmed: the list
    /// `City::generate_name@00735c90` names a founded city from
    /// (`docs/LEADERS.md` §1.2). `Some(empty)` for a file with no
    /// `<CITIES>` (the original's "Couldn't Find Cities List" arm, which
    /// names the city after the tribe); `None` for a file not read.
    pub cities: Option<Vec<String>>,
}

impl Install {
    /// Points at an install root — the directory holding `riseofnations.exe`.
    pub fn new(root: impl AsRef<Path>) -> Install {
        Install {
            root: root.as_ref().to_path_buf(),
        }
    }

    /// The install root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether this looks like a Rise of Nations install rather than an
    /// arbitrary directory.
    pub fn looks_valid(&self) -> bool {
        self.root.join("Data/rules.xml").is_file()
    }

    /// The path to the matched private debug symbols, if the depot shipped
    /// them. Extended Edition does; see `docs/FORMATS.md`.
    pub fn pdb(&self) -> Option<PathBuf> {
        let p = self.root.join("sbl/rise.pdb");
        p.is_file().then_some(p)
    }

    pub(crate) fn data(&self, file: &str) -> PathBuf {
        self.root.join("Data").join(file)
    }

    /// Reads and parses `rules.xml`.
    pub fn rules(&self) -> Result<Rules, Error> {
        let path = self.data("rules.xml");
        let text = read(&path)?;
        let doc = parse(&path, &text)?;
        let root = doc.root_element();

        let mut rules = Rules::default();
        for node in root.children().filter(|n| n.is_element()) {
            let name = node.tag_name().name();
            let of = |n: roxmltree::Node<'_, '_>| Table {
                name: name.to_string(),
                records: n
                    .children()
                    .filter(|c| c.is_element())
                    .map(table::record_from)
                    .collect(),
            };
            match name {
                // CONSTANTS' children are leaves, not records: each is one
                // slot. Wrapping each as a record keeps indexing uniform.
                "CONSTANTS" => {
                    rules.constants = Table {
                        name: name.to_string(),
                        records: node
                            .children()
                            .filter(|c| c.is_element())
                            .map(|c| Record {
                                tag: c.tag_name().name().to_string(),
                                fields: vec![table::field_from(c)],
                                attrs: Vec::new(),
                            })
                            .collect(),
                    }
                }
                "TECHBONUSES" => rules.tech_bonuses = of(node),
                "FORMATIONS" => rules.formations = of(node),
                "LANDS" => rules.lands = of(node),
                "TRIBES" => rules.tribes = of(node),
                // TRIBES_TRIAL_VERSION is the 18-nation demo roster. Ignored.
                "CATEGORIES" => {
                    let id = node.attribute("id").unwrap_or_default().to_string();
                    rules.categories.push((id, of(node)));
                }
                _ => {}
            }
        }

        if rules.constants.is_empty() {
            return Err(Error::Missing {
                path: path.display().to_string(),
                what: "CONSTANTS".into(),
            });
        }
        Ok(rules)
    }

    /// The two things a nation's own file says that the tree needs, in
    /// `rules.tribes` order: each `TRIBE` record's `FILE` under `tribes/`,
    /// whose root is `<TRIBE name="…">` and whose `<UNIT_CONTINENT>` is the
    /// art style `GraphicPieces::get_unit_gpiece` places a unit by
    /// (`docs/ANIM.md` §3.4). A file that cannot be read gives an empty
    /// name and style 0 rather than an error — the roster's *order* is what
    /// the tree needs, and the name is only for the scripts' `find_nation`.
    pub fn tribe_defs(&self, rules: &Rules) -> Result<Vec<TribeDef>, Error> {
        let mut out = Vec::with_capacity(rules.tribes.len());
        for r in &rules.tribes.records {
            let file = r.text("FILE").unwrap_or("").trim();
            let path = self.root.join("tribes").join(file.to_ascii_lowercase());
            let def = read(&path)
                .ok()
                .and_then(|text| {
                    let doc = parse(&path, &text).ok()?;
                    let root = doc.root_element();
                    let name = root.attribute("name").unwrap_or_default().to_string();
                    // `<UNIT_CONTINENT>0 European</UNIT_CONTINENT>`: the
                    // number is the value and the word beside it is the
                    // designers' own note, which the loader's `atoi` stops
                    // at.
                    let number = |tag: &str| {
                        root.descendants()
                            .find(|n| n.has_tag_name(tag))
                            .and_then(|n| n.text())
                            .and_then(|t| t.split_whitespace().next())
                            .and_then(|t| t.parse().ok())
                            .unwrap_or(0)
                    };
                    let cities = root
                        .descendants()
                        .find(|n| n.has_tag_name("CITIES"))
                        .map(|list| {
                            list.children()
                                .filter(|n| n.has_tag_name("CITY"))
                                // `XMLElement::get_text@00a271b0` reads
                                // MSXML's `text` (vtable `+0x68`), which
                                // strips the ends: `<CITY>Huaraz  </CITY>`
                                // is `Huaraz` on every packet (item 4418).
                                .map(|n| n.text().unwrap_or_default().trim().to_string())
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(TribeDef {
                        name,
                        cities: Some(cities),
                        unit_continent: number("UNIT_CONTINENT"),
                        build_continent: number("BUILD_CONTINENT"),
                        backup_build_continent: number("BACKUP_BUILD_CONTINENT"),
                    })
                })
                .unwrap_or_default();
            out.push(def);
        }
        Ok(out)
    }

    /// Reads `unitrules.xml`. 364 records in the shipped file, of which many
    /// are per-nation art variants of the same unit selected by `TRIBE_MASK`.
    pub fn units(&self) -> Result<Table, Error> {
        self.records("unitrules.xml", "UNIT")
    }

    /// Reads `buildingrules.xml`.
    pub fn buildings(&self) -> Result<Table, Error> {
        self.records("buildingrules.xml", "BUILDING")
    }

    /// Reads `techrules.xml`.
    pub fn techs(&self) -> Result<Table, Error> {
        self.records("techrules.xml", "TECH")
    }

    /// Reads `craftrules.xml` — the 55 spell types, `TypeIndex`
    /// `0x275..0x2ab`. The simulation has no spells; the table is read for
    /// two things its `FROM`/`FROM2` columns decide at load, both in
    /// `docs/DATALAYER.md`: which unit types are casters (`unit_flags2 & 2`)
    /// and which building is a craft's home (`build_flags & 0x20000000`),
    /// plus each craft's `PREQ0`, which `compute_ai_values` counts.
    pub fn crafts(&self) -> Result<Table, Error> {
        self.records("craftrules.xml", "CRAFT")
    }

    /// Reads `resourcerules.xml`. The first six records are the basic goods in
    /// the engine's own order; the other forty-four are the rare resources.
    ///
    /// This one file wraps its records in a `RESOURCES` element rather than
    /// hanging them off the root the way the other tables do — the same
    /// inconsistency `rules.xml` has, and the reason [`Install::records`] takes
    /// the container to look inside.
    pub fn resources(&self) -> Result<Table, Error> {
        self.records_in("resourcerules.xml", Some("RESOURCES"), "RESOURCE")
    }

    /// Reads a flat table of same-named records from a data file.
    ///
    /// `COMMENTS` elements are skipped: they are a designer's header, and
    /// counting one as a record would shift every type id by one.
    fn records(&self, file: &str, tag: &str) -> Result<Table, Error> {
        self.records_in(file, None, tag)
    }

    /// `alternatenames.xml`: eight names of each of the Library's 28
    /// technologies, by the age a game starts at (item 5753).
    pub fn alternate_names(&self) -> Result<Table, Error> {
        self.records_in("alternatenames.xml", Some("ALTERNATENAMES"), "EPOCHTYPE")
    }

    /// [`Install::records`], optionally descending through one wrapper element
    /// first.
    fn records_in(&self, file: &str, container: Option<&str>, tag: &str) -> Result<Table, Error> {
        let path = self.data(file);
        let text = read(&path)?;
        let doc = parse(&path, &text)?;
        let root = doc.root_element();
        let parent = match container {
            None => Some(root),
            Some(c) => root
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == c),
        };
        let records: Vec<Record> = parent
            .into_iter()
            .flat_map(|p| p.children())
            .filter(|n| n.is_element() && n.tag_name().name() == tag)
            .map(table::record_from)
            .collect();
        if records.is_empty() {
            return Err(Error::Missing {
                path: path.display().to_string(),
                what: tag.to_string(),
            });
        }
        Ok(Table {
            name: tag.to_string(),
            records,
        })
    }
}

impl Rules {
    /// A named constant's scalar, by first occurrence.
    ///
    /// Names are labels, not keys — five are duplicated in the shipped file.
    /// This is the convenient path; anything load-bearing should go by index
    /// and check [`Table::duplicate_tags`] first.
    pub fn constant(&self, name: &str) -> Option<Scalar> {
        let rec = self.constants.records.iter().find(|r| r.tag == name)?;
        Scalar::parse(rec.fields.first()?.scalar_text()?)
    }

    /// The `entry0`..`entryN` values of an array-valued constant.
    pub fn constant_entries(&self, name: &str) -> Option<Vec<Scalar>> {
        let rec = self.constants.records.iter().find(|r| r.tag == name)?;
        Some(
            rec.fields
                .first()?
                .entries()
                .into_iter()
                .filter_map(Scalar::parse)
                .collect(),
        )
    }

    /// The nation keys, in engine order. Index is the bit position used by
    /// `TRIBE_MASK`, counting from the *right* of the mask string.
    pub fn tribe_keys(&self) -> Vec<String> {
        self.tribes
            .records
            .iter()
            .filter_map(|r| r.text("KEY").map(str::to_string))
            .collect()
    }
}

/// Decodes a `TRIBE_MASK`: a binary string, most-significant bit first, in
/// which bit *i* selects tribe *i*.
///
/// The ordering is the surprising part and it is settled by evidence rather
/// than convention — `Samurai` resolves to japanese and `Cossack` to russians
/// only under this reading; taking the string left to right yields turks and
/// french. See `docs/FORMATS.md`.
pub fn tribe_mask(mask: &str) -> Vec<usize> {
    let m = mask.trim();
    let n = m.len();
    m.char_indices()
        .filter(|(_, c)| *c == '1')
        .map(|(i, _)| n - 1 - i)
        .collect()
}

pub(crate) fn read(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).or_else(|e| {
        // Some shipped files carry stray non-UTF-8 bytes in designer comments.
        // Losing a character of commentary is fine; failing to load is not.
        std::fs::read(path)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|_| Error::Io {
                path: path.display().to_string(),
                source: e,
            })
    })
}

pub(crate) fn parse<'a>(path: &Path, text: &'a str) -> Result<roxmltree::Document<'a>, Error> {
    roxmltree::Document::parse(text).map_err(|source| Error::Xml {
        path: path.display().to_string(),
        source,
    })
}

/// What an install-gated test needs to find: the game, and the kept dumps.
///
/// Both live outside the repo (`CLAUDE.md`: nothing from the install enters
/// it), so a machine without them **skips, and says so** — a test that can
/// evaporate is how a stale assertion stayed green for a day
/// (`docs/DATALAYER.md`). From a worktree `../../game` does not exist; set
/// `RON_INSTALL`, or the data layer is untested.
#[cfg(test)]
pub(crate) mod testenv {
    mod fixture_audit;
    pub(crate) use fixture_audit::{Shared, Tape, replay, set_row, set_rows, taped_requests};
    pub(crate) mod source;
    /// The install's root: `$RON_INSTALL`, else the checkout's `game/`, else
    /// — from a worktree under `.claude/worktrees/<name>/` — the main
    /// checkout's `game/`, three directories up. The last is what stops
    /// every worktree session typing the variable by hand (2,147 times in
    /// 120 sessions, by the transcripts, before 2026-09-01).
    pub(crate) fn install_root() -> Option<String> {
        if let Ok(r) = std::env::var("RON_INSTALL") {
            return Some(r);
        }
        let here = env!("CARGO_MANIFEST_DIR");
        [
            format!("{here}/../../game"),
            format!("{here}/../../../../../game"),
        ]
        .into_iter()
        .find(|g| std::path::Path::new(g).join("riseofnations.exe").is_file())
    }

    /// The install, if this machine has one (see [`install_root`]).
    pub(crate) fn install() -> Option<crate::Install> {
        let i = crate::Install::new(install_root()?);
        i.looks_valid().then_some(i)
    }

    /// One of the kept dumps, if this machine has it: `$RON_GAMELOG_DIR`, or
    /// the bottle's `Logs\` — the same default `tools/gamelog/` uses.
    ///
    /// **An archive's trace log goes through the same door as a take's**
    /// (item 5048): `rontrace-<run>.log` is handed out as its sums file
    /// once it has gone cold, or under `RON_LOG_SUMS` ([`summed`]), and the
    /// audit's row names what was handed out.
    pub(crate) fn dump(name: &str) -> Option<String> {
        let path = summed(
            std::path::Path::new(&dump_dir()).join(name),
            std::env::var_os("RON_LOG_SUMS").is_some(),
        );
        let shown = path
            .file_name()
            .map_or_else(|| name.to_owned(), |f| f.to_string_lossy().into_owned());
        checked_fixture(
            &shown,
            path.is_file().then(|| path.to_string_lossy().into_owned()),
        )
    }

    /// A kept experiment file outside Logs, reported to the same fixture audit.
    ///
    /// **A step R record is handed out as its slice** when one stands
    /// beside it (`<record>.slice`, `tools/trace/slice.py`; item 5036): every
    /// header and the sets the tests read, so the record itself can go cold
    /// (`tools/trace/freeze.py`). The audit's row names the slice. With
    /// `RON_RANGES_WHOLE` set the record is asked as before: the run that
    /// lists a new set for a re-slice.
    ///
    /// **A trace log gone cold is handed out as its sums file**
    /// (`<log>.sums`, `tools/trace/sums.py`; item 5033): the checksum
    /// hook's records alone. While the log stands it is handed out itself,
    /// so a sums file written at filing never reaches a draws reader; once
    /// the log is frozen (`tools/trace/freeze.py`) a draws or function
    /// reader handed the sums panics (`trace::Log::took`) and names the
    /// thaw. `RON_LOG_SUMS` hands out the sums while the log stands: the
    /// run that proves them before a freeze.
    pub(crate) fn experiment(dir: &std::path::Path, name: &str) -> Option<std::path::PathBuf> {
        let path = sliced(
            dir.join(name),
            std::env::var_os("RON_RANGES_WHOLE").is_some(),
        );
        let path = summed(path, std::env::var_os("RON_LOG_SUMS").is_some());
        let found = checked_fixture(
            &path.to_string_lossy(),
            path.is_file().then(|| path.clone()),
        )?;
        ASKED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(found.clone());
        Some(found)
    }

    /// `path`, or the slice standing beside it when `path` is a step R
    /// record and the record is not asked `whole` (item 5036).
    fn sliced(path: std::path::PathBuf, whole: bool) -> std::path::PathBuf {
        if whole || path.file_name().is_none_or(|f| f != "rontrace.ranges") {
            return path;
        }
        let mut slice = path.clone().into_os_string();
        slice.push(".slice");
        let slice = std::path::PathBuf::from(slice);
        if slice.is_file() { slice } else { path }
    }

    /// Whether `name` is a trace log's: a take's `rontrace.log`, or the
    /// archive's `rontrace-<run>.log` (`tools/gamelog/filerun.py`).
    pub(crate) fn is_trace_log(name: &str) -> bool {
        name == "rontrace.log" || (name.starts_with("rontrace-") && name.ends_with(".log"))
    }

    /// `path`, or the sums file standing beside it when `path` is a trace
    /// log that does not stand, or the run `asks` the sums (item 5033).
    /// **Every name of a log has its own `<name>.sums` beside it**, one
    /// file hard-linked under each (item 5048, `tools/trace/sums.py`), so
    /// the archive's name needs no map to its take's.
    fn summed(path: std::path::PathBuf, asks: bool) -> std::path::PathBuf {
        let log = path
            .file_name()
            .and_then(|f| f.to_str())
            .is_some_and(is_trace_log);
        if !log || (path.is_file() && !asks) {
            return path;
        }
        let mut sums = path.clone().into_os_string();
        sums.push(".sums");
        let sums = std::path::PathBuf::from(sums);
        if sums.is_file() { sums } else { path }
    }

    /// The door hands out a standing log itself, its sums file once the log
    /// is gone or the run asks the sums, and the log's name where no sums
    /// file stands (item 5033).
    #[test]
    fn a_cold_trace_log_is_handed_out_as_its_sums() {
        let dir = std::env::temp_dir().join(format!("door-5033-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("rontrace.log");
        let sums = dir.join("rontrace.log.sums");
        let other = dir.join("rontrace.ranges");
        std::fs::write(&log, b"").unwrap();
        std::fs::write(&other, b"").unwrap();
        assert_eq!(summed(log.clone(), true), log, "no sums file stands");
        std::fs::write(&sums, b"").unwrap();
        std::fs::write(dir.join("rontrace.ranges.sums"), b"").unwrap();
        let hot = (
            summed(log.clone(), false),
            summed(log.clone(), true),
            summed(other.clone(), true),
        );
        std::fs::remove_file(&log).unwrap();
        let cold = summed(log.clone(), false);
        // The archive's name for a filed take (item 5048).
        let filed = dir.join("rontrace-run1.log");
        let filed_sums = dir.join("rontrace-run1.log.sums");
        let other_filed = dir.join("rontrace-run1.ranges");
        std::fs::write(&filed_sums, b"").unwrap();
        std::fs::write(dir.join("rontrace-run1.ranges.sums"), b"").unwrap();
        let archive = (
            summed(filed.clone(), false),
            summed(other_filed.clone(), false),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(hot, (log, sums.clone(), other));
        assert_eq!(cold, sums, "the log went cold");
        assert_eq!(
            archive,
            (filed_sums, other_filed),
            "the archive's name is handed out as its own sums file"
        );
    }

    /// The door hands out a record's slice where one stands, the record
    /// where none does or the run asks it whole, and any other file as
    /// named (item 5036).
    #[test]
    fn a_ranges_record_is_handed_out_as_its_slice() {
        let dir = std::env::temp_dir().join(format!("door-5036-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let record = dir.join("rontrace.ranges");
        let slice = dir.join("rontrace.ranges.slice");
        let other = dir.join("rontrace.log");
        for p in [&record, &other] {
            std::fs::write(p, b"").unwrap();
        }
        assert_eq!(sliced(record.clone(), false), record, "no slice stands");
        std::fs::write(&slice, b"").unwrap();
        let other_slice = dir.join("rontrace.log.slice");
        std::fs::write(&other_slice, b"").unwrap();
        let got = (
            sliced(record.clone(), false),
            sliced(record.clone(), true),
            sliced(other.clone(), false),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got, (slice, record, other));
    }

    /// Every path [`experiment`] has handed out in this process.
    static ASKED: std::sync::Mutex<std::collections::BTreeSet<std::path::PathBuf>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());

    /// **Whether a test reached `path` through the fixture audit** (item
    /// 5032; DECISIONS 174 §2): [`experiment`] handed it out, or it is a
    /// file a test authored under the temporary directory. A ranges record
    /// opened by a path of its own is a reader the audit cannot see, and
    /// the record would read as unread and go cold under it; the record's
    /// reader asks this before it opens one.
    pub(crate) fn asked(path: &std::path::Path) -> bool {
        path.starts_with(std::env::temp_dir())
            || ASKED
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains(path)
    }

    fn checked_fixture<P>(name: &str, path: Option<P>) -> Option<P> {
        fixture_audit::record(name, path.is_some());
        let path = path?;
        assert!(
            !cfg!(debug_assertions) || std::env::var_os("RON_DIFF_DEBUG").is_some(),
            "the diff suite runs in release: `cargo test -p rondata --release` \
             (the same tests took 4,101 s unoptimised against 322 s, item 293). \
             To step through one test in this profile, set RON_DIFF_DEBUG=1."
        );
        Some(path)
    }

    /// Where a kept dump is, with no row in the fixture audit and no door:
    /// for a key over a walk's inputs, which asks whether two walks read
    /// the same files and requests nothing of them. Anything that reads a
    /// dump asks [`dump`].
    pub(crate) fn locate(name: &str) -> Option<String> {
        dump_path(name)
    }

    /// The kept dumps' directory, if this machine has it (as [`dump`]).
    pub(crate) fn gamelog_dir() -> Option<std::path::PathBuf> {
        let dir = std::env::var("RON_GAMELOG_DIR").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{home}/ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs")
        });
        let dir = std::path::PathBuf::from(dir);
        dir.is_dir().then_some(dir)
    }

    fn dump_dir() -> String {
        std::env::var("RON_GAMELOG_DIR").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{home}/ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs")
        })
    }

    fn dump_path(name: &str) -> Option<String> {
        let path = format!("{}/{name}", dump_dir());
        std::path::Path::new(&path).is_file().then_some(path)
    }

    /// The diff suite runs in release, and this is the door that says so.
    /// A kept dump is only ever reached from a test, and every such test
    /// is the gate's: 245 of them took 4,101 s unoptimised against 322 s
    /// in release for the same work (item 293), a shape one worker fell
    /// into by running the literal `cargo test`. A debug run that reaches
    /// a dump on a machine that has one fails here, in a second, naming
    /// the command — unless `RON_DIFF_DEBUG` is set, which is how one test
    /// is stepped through in this profile on purpose. A machine without
    /// dumps is untouched: its tests skip before they get here.
    #[test]
    fn a_debug_run_that_reaches_a_kept_dump_refuses() {
        if !cfg!(debug_assertions) || std::env::var_os("RON_DIFF_DEBUG").is_some() {
            return;
        }
        if dump_path("gamelog-run11-checksum.txt").is_none() {
            return;
        }
        let r = std::panic::catch_unwind(|| dump("gamelog-run11-checksum.txt"));
        assert!(
            r.is_err(),
            "a debug test reached a kept dump and was let through"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tribe_mask_is_msb_first() {
        // 24 nations; koreans are index 16. CITIZENSKOREAN's mask has its only
        // set bit at string position 7, which is bit 16 counting from the right.
        let m = "000000010000000000000000";
        assert_eq!(tribe_mask(m), vec![16]);

        // And the base CITIZENS record is its exact complement.
        let base = "111111101111111111111111";
        let mut bits = tribe_mask(base);
        bits.sort_unstable();
        assert_eq!(bits.len(), 23);
        assert!(!bits.contains(&16));
    }

    #[test]
    fn tribe_mask_handles_all_and_none() {
        assert_eq!(tribe_mask(&"0".repeat(24)), Vec::<usize>::new());
        assert_eq!(tribe_mask(&"1".repeat(24)).len(), 24);
    }
}
