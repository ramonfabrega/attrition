//! The working agreement's paperwork rules, enforced rather than trusted.
//!
//! `docs/QUEUE.md` says of itself that it *subtracts*: a finished entry
//! leaves for the journal, the handoff is rewritten from scratch and is
//! about twenty lines. Within two days of writing that it was 409 lines,
//! its struck entries had grown paragraphs, and the handoff was seventy
//! lines — because nothing failed when they did. `no_float.rs` is the
//! precedent: a rule that is only prose is a rule a tired afternoon
//! defeats. So this module reads the documents and fails.
//!
//! Three rules, each of which was made to fail before it was landed
//! (2026-08-27):
//!
//! - **The queue deletes; it does not strike.** A finished item's story is
//!   in `docs/JOURNAL.md` under its number; the queue keeps nothing of it,
//!   not even a struck line. The file is bounded, and its handoff section
//!   is bounded harder.
//! - **`CLAUDE.md` carries rules, not findings.** A blind reader inherits
//!   it, so an address or a section number in it contaminates the reading.
//! - **Every `name@00xxxxxx` a specification cites is that function.**
//!   Added 2026-08-31 (queue item 89b, item 72's manual sweep made a
//!   check): the address is looked up in the decompile export's
//!   `INDEX.tsv` and the exported name must end with the cited one — the
//!   class where a name sits on a different function's address has cost a
//!   wrong conclusion more than once ("36 twice over"). Skips loudly on a
//!   machine without the export; `JOURNAL.md` and `docs/audit/` are not
//!   read, because both tell stories *about* wrong citations.
//! - **A section over the ceiling may not grow.** The specifications are
//!   the handoff between sessions, and the unit a session reads is the
//!   `## ` section, not the file. Every section is held under
//!   [`SECTION_CEILING`]; the ones already over it are pinned at their size
//!   in [`OVER`] and may only shrink — the way to add a correction to one is
//!   to split it, or to move its story out to the journal first. When one
//!   drops under the ceiling, delete its row. (Until 2026-08-30 the unit was
//!   the file, at 60 KB; the journal entry of that day says why it moved.)

use std::path::PathBuf;

fn docs() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs"))
}

fn read(name: &str) -> String {
    let path = docs().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// **A guard that reads a set by path says it read the set** (Loop 4041,
/// the seventy-sixth pass). `rondata`'s golden-window guard read
/// `golden.rs` alone after `e8404b99e` moved the walks into
/// `golden/cases_*.rs`, found none of its 130 rows, and passed for three
/// weeks; every guard here that walks a directory passed the same way on
/// an emptied or renamed one, because "no violation found" and "nothing
/// read" print the same green. Each now asserts its set against a floor
/// about a tenth under the day's count (2026-11-09, beside each const) —
/// a count the set only grows past, since journals and pass records are
/// never deleted. Made to fail first with `docs/journal/` emptied, on
/// which `a_journal_carries_no_tool_call_markup` passed. The inventory is
/// `docs/audit/2026-11-09-guard-of-guards.md`.
fn read_enough(what: &str, read: usize, floor: usize) {
    assert!(
        read >= floor,
        "{what}: read {read}, under the floor of {floor} — the set moved, was renamed or \
         emptied, and this guard is checking nothing (Loop 4041)"
    );
}

/// `docs/journal/*-item-*.md` — 1,367 of 1,391 journal files on 2026-11-09.
const JOURNALS_AT_LEAST: usize = 1250;
/// The `.md` files directly under `docs/` but `JOURNAL.md` — 48.
const SPECIFICATIONS_AT_LEAST: usize = 40;
/// Every `.rs` under `crates/` — 2,072.
const CRATE_SOURCES_AT_LEAST: usize = 1800;
/// The shell scripts under `tools/` that open with a shebang — 44.
const TOOL_SCRIPTS_AT_LEAST: usize = 35;
/// The text files `no_conflict_marker_survives_in_the_tree` reads — 4,938.
const TREE_TEXT_FILES_AT_LEAST: usize = 4000;

/// The most **open items** the queue may book, and the lines one may take.
///
/// This replaced a whole-file line count on 2026-09-07 (item 262, decided
/// with Ramon and lore). The line count was measured across 221 sessions
/// and cost **43 fitting episodes and 117 USD of list price** since
/// 08-25 — 22 of the 43 needed two or more guard runs, so the fitting loop
/// was the cost rather than the edit, and the "count the lines before
/// writing" rule of `d03c279` had not ended it.
///
/// The reason it is replaced rather than raised is **not** the money. A
/// global line count is satisfied by compressing *any* item, so its remedy
/// is a retelling of entries the author has no reason to have read, and
/// every one of those edits is a chance to drop somebody else's finding.
/// That is not hypothetical: `8b37e5f` was a post-crash rewrite under this
/// exact pressure, and items 232, 233 and 234 went out with the
/// compression unlanded and unnoticed for a day
/// (`docs/audit/queue-ledger.md`). A per-item cap localises the edit to
/// the item being added, by the person who knows what is safe to cut.
///
/// Fifteen items stood on the day this landed, the longest at seven lines.
const OPEN_ITEMS: usize = 18;
const ITEM_LINES: usize = 8;

/// The handoff section, in lines including blanks. The file says "about
/// twenty"; this is the tolerance. 33 since the pass of 2026-11-19,
/// second (`docs/DECISIONS.md` entry 145 §1): the scoreboard took one
/// parsed line, `Parity held out:`, and both blanks round the opener are
/// read by `tools/handover.py`. 35 since the pass of 2026-11-20, second
/// (entry 147 §5, §8): the headline's own `Parity:` line, parsed, and the
/// blank before the opener, which the tranche before had spent on a line.
/// 36 since item 4527 (2026-11-22): the fifth battery's parsed line,
/// `Parity held out, fifth:`, which entry 150 §3 has the driver write.
/// 32 since the pass of 2026-12-13 (entry 186 §6), **with the held-out
/// batteries' own lines outside the count** ([`BATTERY_LINE`]): each open
/// battery writes one, a declaration adds one and a close removes one, so
/// the count moved with the batteries and not with what the bound is for,
/// which is prose. The tranche of 2026-12-13 stood at 36 of 36 with three
/// batteries open and a fourth declared for the next. The section's bytes
/// stay under the ceiling every section has. 33 since the pass of
/// 2026-12-16 (entry 189 §4): the client's track took a line of its own,
/// `Play:`, the first new scoreboard line since the bound was set. 34
/// since the pass of 2026-12-19 (entry 200 §2): `Value sweep:`, parsed,
/// the line the thirty-fourth's sweep items count against.
const HANDOFF_LINES: usize = 34;

/// A held-out battery's scoreboard line: `Parity held out, closed: …` and
/// one `Parity held out, <ordinal>: …` an open battery. Parsed by
/// `rondata::diff::held_out`'s guards, and not counted by
/// [`the_handoff_is_short`].
const BATTERY_LINE: &str = "Parity held out, ";

/// The queue's **non-item mass**, pinned by section at its size on
/// 2026-09-07 and may only shrink.
///
/// An item cap bounds items and nothing else, and the queue is not only
/// items: the preamble, the standing paragraphs inside "The queue", and the
/// maintenance notes all grew under the old line count without ever being
/// an item. So each section carries the same may-only-shrink pin the
/// specifications use ([`OVER`]) — the mechanism this project already
/// trusts — in lines rather than bytes, because lines are what a queue
/// section costs a reader. Lower a pin whenever a section comes in under
/// it; that is the only direction it moves.
///
/// "Where things stand" is absent on purpose: [`HANDOFF_LINES`] is its
/// bound and two caps on one section is the double-binding that made the
/// old fitting loop.
/// The sizes are **non-item lines**: an item's own lines are bounded by
/// [`ITEM_LINES`] and are subtracted here, so booking one costs a section
/// nothing. "The queue"'s 35 is its heading, its opening instruction, the
/// widening ledger and the `(242)` cluster.
const QUEUE_SECTIONS: &[(&str, usize)] = &[
    ("", 12),
    ("The queue", 8),
    // Lowered from 34 on 2026-12-18 (the night row `night-docs`): four bullets
    // that `docs/LOOP.md` and `docs/METHOD.md` already say left for
    // `docs/audit/2026-11-09-loop-retired-clauses.md`.
    ("How to maintain this file", 21),
];

/// The same sections' non-item mass **in bytes**, a ceiling and no floor
/// (the night of 2026-12-18, `docs/DECISIONS.md` entry 199 §2).
///
/// [`QUEUE_SECTIONS`] counts lines, and a line has no length: "The queue"
/// stood at its eight lines from 2026-11-14 to 2026-12-18 while one of them,
/// the lanes line, grew to 8,791 bytes, a clause a ruling, and the handoff's
/// dated line to 4,579. A line pin cannot refuse that; this one does. Each
/// ceiling is the section's size on 2026-12-18 after the night's cut, with
/// room for a pass to write its own state: a rule goes in `docs/LOOP.md`,
/// never on the end of a queue line. "Where things stand" is measured by
/// its first line alone, the dated paragraph: the lines under it are the
/// scoreboard's, which guards parse and landings lengthen.
const QUEUE_SECTION_BYTES: &[(&str, usize)] = &[
    ("Where things stand", 3_500),
    ("The queue", 2_500),
    ("Direct branch handoff", 2_500),
    ("How to maintain this file", 2_500),
];

/// Which of the queue's lines belong to an item: its numbered opening line
/// to the blank line that ends it, that blank included.
fn queue_item_lines(lines: &[&str]) -> Vec<bool> {
    let mut item_line = vec![false; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        let opens = (i == 0 || lines[i - 1].trim().is_empty())
            && lines[i]
                .split_once(". ")
                .and_then(|(n, _)| n.parse::<u32>().ok())
                .is_some();
        if opens {
            while i < lines.len() && !lines[i].trim().is_empty() {
                item_line[i] = true;
                i += 1;
            }
            // The blank line that separates it from the next entry belongs
            // to the item too. Without this an item still costs its
            // section one line, which is a fitting loop with a slower fuse.
            if i < lines.len() {
                item_line[i] = true;
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    item_line
}

/// Every section of [`QUEUE_SECTION_BYTES`] that is over its ceiling, as
/// the sentence the guard prints. Empty on a queue that fits.
fn queue_byte_overruns(q: &str) -> Vec<String> {
    let lines: Vec<&str> = q.lines().collect();
    let item_line = queue_item_lines(&lines);
    let mut have: Vec<(String, usize)> = Vec::new();
    let mut first = false;
    for (i, line) in lines.iter().enumerate() {
        if let Some(h) = line.strip_prefix("## ") {
            have.push((h.to_string(), 0));
            first = true;
            continue;
        }
        let Some((heading, bytes)) = have.last_mut() else {
            continue;
        };
        if heading == "Where things stand" {
            if first {
                *bytes = line.len();
            }
        } else if !item_line[i] {
            *bytes += line.len() + 1;
        }
        first = false;
    }
    let mut over = Vec::new();
    for (heading, ceiling) in QUEUE_SECTION_BYTES {
        let Some((_, bytes)) = have.iter().find(|(h, _)| h == heading) else {
            over.push(format!(
                "docs/QUEUE.md has no section {heading:?}; QUEUE_SECTION_BYTES names it"
            ));
            continue;
        };
        if bytes > ceiling {
            over.push(format!(
                "docs/QUEUE.md's {heading:?} holds {bytes} bytes outside its items against a \
                 ceiling of {ceiling}. A standing rule is `docs/LOOP.md`'s and a settled \
                 branch's paragraph `docs/audit/`'s: move what is not state, and never raise \
                 the ceiling to fit a clause"
            ));
        }
    }
    over
}

/// Bytes, per `## ` section. The unit is the section because that is what
/// a session reads: an item names §6.4 and §4, never the file. A whole-file
/// ceiling (60 KB, 2026-08-27 to 08-30) taxed whoever added a finding to
/// any section of a large file, and what got cut under a 254-byte margin
/// was whatever the session personally needed least — once, nearly the
/// evidence (`docs/JOURNAL.md`, 2026-08-30, "what the byte pins are actually
/// doing"). Sixteen thousand is a section a session reads whole before
/// starting; the text before the first `## ` counts as a section too.
const SECTION_CEILING: usize = 16_000;

/// The sections over the ceiling on 2026-08-30, pinned at that day's size by
/// file and heading. Each may only shrink; a row whose section drops under
/// the ceiling, or whose heading is renamed, must be deleted. `JOURNAL.md`
/// is not measured: it is the append-only chronicle and is meant to grow.
/// A section that wants to grow past its pin splits — a `## ` heading is
/// the split, and it costs nothing a reader needs.
///
/// **The pass of 2026-11-14 split seven rows away** (proposal G1 of
/// `docs/audit/2026-11-14-docs-compaction.md`): `AI.md` §2, §15 and §99,
/// `CITIES.md` §3, `GROUPS.md` §6 and `ORDERS.md` §4 and §5 were built of
/// numbered `### N.M` parts, and promoting each to `## N.M` is the split
/// this comment asks for — no number moved, since [`sections_of`] reads a
/// number at any heading level. The same move took 39 more sections at
/// 15,000 bytes or more off the ceiling before they reached it.
const OVER: &[(&str, &str, usize)] = &[
    // Lowered by the tenth pass (2026-09-22) when struck text stopped
    // counting (parked 480): a section's pin is its live bytes now. Its
    // seven `### ` parts carry no number, so G1 left it whole.
    (
        "DATALAYER.md",
        "2. The loader — the tables into the sim's types",
        20_130,
    ),
    // Promoted out of §6 by G1 at its size then. Its `#### ` parts carry
    // no number and 27 citations name §6.4 whole, so it is pinned rather
    // than split at a seam a citation would have to guess.
    ("GROUPS.md", "6.4 The slot table", 16_103),
];

/// `(heading, bytes)` for every `## ` section of a document, the preamble
/// first under an empty heading. A section's bytes run from its heading
/// line to the next `## ` line, newlines included.
fn sections(text: &str) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = vec![(String::new(), 0)];
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            out.push((h.to_string(), 0));
        }
        out.last_mut().expect("preamble").1 += line.len() + 1;
    }
    // **Struck text is not live text** (parked 480, the tenth pass). The
    // ceiling measures what a reader has to read as a claim, and a
    // `~~…~~` span is the opposite of one: it is how this repo keeps a
    // wrong claim from being read as a live one, and the smallest honest
    // amendment there is. Item 475 owed §4.4 a 158-byte strike and paid
    // for it by reflowing an unrelated list, because the guard rationed a
    // correction like an addition. So a struck span's bytes are not
    // counted, its markers are, and a section at its pin gains exactly
    // the room it strikes.
    // A span is credited to the section its opening marker falls in;
    // `bounds[k]` is where section `k + 1` begins.
    let mut bounds: Vec<usize> = Vec::new();
    let mut pos = 0usize;
    for line in text.lines() {
        if line.starts_with("## ") {
            bounds.push(pos);
        }
        pos += line.len() + 1;
    }
    // A `~~~` is a code fence, not a marker; a span never crosses a
    // heading — an unpaired marker would otherwise strike the rest of
    // the file. **The pair is made within the section** (parked 1357):
    // an opener the next section's marker closed credited most of
    // `AI.md`'s `## 99.` as struck, so a marker in a later section than
    // the open one is a fresh opener, and the unpaired one strikes
    // nothing.
    let bytes = text.as_bytes();
    let fence =
        |i: usize| (i > 0 && bytes[i - 1] == b'~') || bytes.get(i + 2).is_some_and(|&c| c == b'~');
    let mut open: Option<usize> = None;
    for (i, _) in text.match_indices("~~") {
        if fence(i) {
            continue;
        }
        match open.take() {
            None => open = Some(i + 2),
            Some(start) => {
                let sec = bounds.partition_point(|&b| b <= start);
                if bounds.partition_point(|&b| b <= i) != sec {
                    open = Some(i + 2);
                    continue;
                }
                out[sec].1 -= i.saturating_sub(start);
            }
        }
    }
    out
}

/// The strike rule above, made to fail first: a section at its pin that
/// strikes a claim comes in *under* the pin, and a strike in one section
/// is never credited to another.
#[test]
fn struck_text_is_not_counted_against_a_section() {
    let live = "## A\n\nthe claim stands here\n\n## B\n\nanother\n";
    let struck = "## A\n\n~~the claim stands here~~ **struck**\n\n## B\n\nanother\n";
    let a = sections(live);
    let b = sections(struck);
    assert_eq!(a[1].0, "A");
    assert_eq!(
        b[1].1,
        a[1].1 + 4 + " **struck**".len() - "the claim stands here".len()
    );
    assert_eq!(b[2].1, a[2].1, "section B is untouched by A's strike");
    let multi = "## A\n\n~~one\nline two~~\n\n## B\n\n~~x~~\n";
    let m = sections(multi);
    assert_eq!(m[1].1, "## A\n\n~~\n\n".len() + "~~".len());
    assert_eq!(m[2].1, "## B\n\n~~~~\n".len());
    // Parked 1357 (the twenty-first tranche): an unpaired marker in one
    // section was closed by the next section's opener, so the pairing
    // credited most of `AI.md`'s `## 99.` as struck — 49,913 bytes on
    // disk read 6,374 by the guard, and one lane's red on that section
    // and another's green were both measurements of the pairing. A
    // marker is paired within its section or not at all: the unpaired
    // one counts as live text, and the next section's strikes are its
    // own.
    let unpaired = "## A\n\n~~never closed\nmore live text\n\n## B\n\n~~x~~ live\n";
    let u = sections(unpaired);
    assert_eq!(
        u[1].1,
        "## A\n\n~~never closed\nmore live text\n\n".len(),
        "an unpaired marker strikes nothing"
    );
    assert_eq!(
        u[2].1,
        "## B\n\n~~~~ live\n".len(),
        "the next section's pair is its own"
    );
}

#[test]
fn the_queue_deletes_rather_than_strikes() {
    let q = read("QUEUE.md");
    let struck: Vec<usize> = q
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("~~"))
        .map(|(i, _)| i + 1)
        .collect();
    assert!(
        struck.is_empty(),
        "docs/QUEUE.md strikes entries at lines {struck:?}; delete them — the story is the journal's"
    );
}

/// `(number, lines)` for every open item the queue books. An item opens a
/// paragraph — `N. **The claim**` after a blank line — and runs to the next
/// blank line. The blank line is what keeps prose out: the queue wraps, so
/// a sentence ending in a number leaves a bare `307.` at the head of the
/// next line and nothing else tells the two apart. The same reading as
/// `tools/queueledger.py`'s.
fn open_items(text: &str) -> Vec<(u32, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let opens = (i == 0 || lines[i - 1].trim().is_empty())
            && lines[i]
                .split_once(". ")
                .and_then(|(n, _)| n.parse::<u32>().ok())
                .is_some();
        if opens {
            let n: u32 = lines[i]
                .split_once(". ")
                .expect("checked")
                .0
                .parse()
                .expect("checked");
            let mut len = 0;
            while i + len < lines.len() && !lines[i + len].trim().is_empty() {
                len += 1;
            }
            out.push((n, len));
            i += len;
        } else {
            i += 1;
        }
    }
    out
}

/// `(number, text)` for every open item, by the same reading as [`open_items`].
fn open_item_texts(text: &str) -> Vec<(u32, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    for (n, len) in open_items(text) {
        while i < lines.len()
            && !((i == 0 || lines[i - 1].trim().is_empty())
                && lines[i].starts_with(&format!("{n}. ")))
        {
            i += 1;
        }
        out.push((n, lines[i..i + len].join("\n")));
        i += len;
    }
    out
}

/// **A capture booked on a map cites the window the disk already holds**
/// (parked 575, the twelfth pass). "Grep the disk before booking a
/// capture" was prose, and the eleventh pass — the one that wrote the
/// clause — booked 573 with "no capture on disk reaches it" while run99's
/// stanza spanned the frame and its dump sat in the Logs directory. So
/// the ledger is read: every stanza in `tools/gamelog/captures.txt` with
/// a `frame_window:` (or the older `window:`) is a window on its
/// `mapstyle:`, and an open queue item that books a capture on a map —
/// the word "capture" and the map's name — names every such window that
/// spans the item's frame, which is its first number of four digits. An
/// item that names the window and books the capture anyway is saying what
/// the disk could not answer, which is the rule; one that does not name
/// it has not looked. Made to fail first on 571 with its `run136` spelled
/// apart.
#[test]
fn a_capture_booked_on_a_map_cites_the_window_the_disk_holds() {
    let q = read("QUEUE.md");
    let path = docs().join("../tools/gamelog/captures.txt");
    let ledger =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut windows: Vec<(u32, u32, i64, i64)> = Vec::new();
    let (mut run, mut map, mut win) = (None, None, None);
    for line in ledger.lines().chain(std::iter::once("")) {
        if line.trim().is_empty() {
            if let (Some(r), Some(m), Some((lo, hi))) = (run, map, win) {
                windows.push((r, m, lo, hi));
            }
            (run, map, win) = (None, None, None);
            continue;
        }
        if let Some(v) = line.strip_prefix("run:") {
            run = v.trim().parse().ok();
        } else if let Some(v) = line.strip_prefix("mapstyle:") {
            map = v.trim().parse().ok();
        } else if let Some(v) = line
            .strip_prefix("frame_window:")
            .or_else(|| line.strip_prefix("window:"))
        {
            let mut it = v.split_whitespace().filter_map(|x| x.parse::<i64>().ok());
            if let (Some(lo), Some(hi)) = (it.next(), it.next()) {
                win = Some((lo, hi));
            }
        }
    }
    assert!(
        windows.len() >= 40,
        "captures.txt parsed {} windowed stanzas; the ledger's form changed and this \
         guard is checking nothing",
        windows.len()
    );
    let mut bad = Vec::new();
    for (n, text) in open_item_texts(&q) {
        // A golden chapter's captures are `golden_capture.sh`'s and its
        // ledger is `docs/GOLDEN.md` §14, not this file.
        if !books_a_capture(&text) {
            continue;
        }
        // The third scored map first (DECISIONS 54): its item names the
        // other two only to say what it is not.
        let map = if text.contains("Great Sahara") {
            7
        } else if text.contains("East Indies") {
            18
        } else if text.contains("Great Lakes") {
            14
        } else if text.contains("Southwest Mesa") {
            // The fourth map chain's first capture (item 3869, the
            // sixty-sixth pass): style 10, run1118's.
            10
        } else {
            // 571 as first written: a squad, a block, a capture — and no map,
            // so nothing could check the ledger against it.
            bad.push(format!("item {n} books a capture and names no map"));
            continue;
        };
        let Some(frame) = booked_frame(&text) else {
            continue;
        };
        for (r, m, lo, hi) in &windows {
            if *m == map && (*lo..*hi).contains(&frame) && !text.contains(&format!("run{r}")) {
                bad.push(format!(
                    "item {n} books a capture at {frame} and does not cite run{r} \
                     ({lo}..{hi}), which tools/gamelog/captures.txt says spans it"
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a booking cites what the disk could not answer (CLAUDE.md): {bad:#?}"
    );
}

/// Whether an open item books a capture: the word `capture` outside
/// backticks. A function's name is not a booking — 3357 (`Build::
/// check_capture@006276a0`, a sweep item) was refused for naming no map —
/// and neither is a flag (`--kind sweep`); a golden chapter's captures are
/// `golden_capture.sh`'s and its ledger is `docs/GOLDEN.md` §14, not
/// `captures.txt`.
fn books_a_capture(item: &str) -> bool {
    let mut prose = String::with_capacity(item.len());
    let mut inside = false;
    for c in item.chars() {
        if c == '`' {
            inside = !inside;
        } else if !inside {
            prose.push(c);
        }
    }
    prose.contains("capture") && !prose.to_lowercase().contains("chapter")
}

#[test]
fn a_function_s_name_in_backticks_is_not_a_capture_booking() {
    assert!(!books_a_capture(
        "3379. The seat's next batch: `Build::check_capture@006276a0` built against the crate"
    ));
    assert!(!books_a_capture("a batch run `--kind sweep`, `--no-widen`"));
    assert!(books_a_capture(
        "3378. The Germans at Great Sahara: a Great Sahara capture at detail (run 1003)"
    ));
    assert!(!books_a_capture(
        "the next chapter's capture on the golden lane"
    ));
}

/// The frame an open item books: the number after its first `frame`, else
/// its first number of four digits or more — **after the item's own
/// number**. Until the eighteenth pass the guard above took the first
/// number past 999 anywhere in the item, and from item 1000 on that was
/// the item's number: every booking's frame read as `1061` or `1050`, and
/// the ledger's windows were checked against a frame nobody booked
/// (parked 1006, "the guards' own parsers want the same check").
fn booked_frame(item: &str) -> Option<i64> {
    let numbers = |t: &str| -> Vec<i64> {
        t.split(|c: char| !c.is_ascii_digit())
            .filter_map(|d| d.parse().ok())
            .collect()
    };
    let body = item.split_once(". ").map_or(item, |(_, rest)| rest);
    if let Some((_, after)) = body.split_once("frame ") {
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == ',')
            .filter(char::is_ascii_digit)
            .collect();
        if let Ok(f) = digits.parse::<i64>() {
            return Some(f);
        }
    }
    numbers(body).into_iter().find(|&f| f >= 1000)
}

#[test]
fn an_item_s_frame_is_not_its_number() {
    assert_eq!(
        booked_frame("1061. **Great Lakes' second word: frame 4924, ours 8 draws** (1052)."),
        Some(4924)
    );
    assert_eq!(
        booked_frame("1050. **Chapter thirty-five** (1048; parked 1051): frame 2,701, the round"),
        Some(2701)
    );
    assert_eq!(
        booked_frame("571. **A squad on block 10899**, a capture"),
        Some(10899)
    );
    assert_eq!(
        booked_frame("1066. **A third map**, no number past it"),
        None
    );
}

/// The queue books a bounded number of open items, each of a bounded size.
///
/// **This is the whole budget** — there is no line count on the file any
/// more (see [`OPEN_ITEMS`]). The two failures it can report are the two
/// remedies that are actually local: an item over its lines is shortened by
/// whoever is touching it, and a queue over its items has one to finish or
/// park. A parked one's finding is written in a journal file
/// (`docs/DECISIONS.md` entry 125); there is no parked file to move it to.
#[test]
fn the_queue_caps_items_not_lines() {
    let items = open_items(&read("QUEUE.md"));
    let long: Vec<String> = items
        .iter()
        .filter(|(_, len)| *len > ITEM_LINES)
        .map(|(n, len)| format!("{n} ({len} lines)"))
        .collect();
    assert!(
        long.is_empty(),
        "docs/QUEUE.md items are over {ITEM_LINES} lines: {}. Shorten the item you are \
         touching — do not compress the rest of the file to make room (item 262)",
        long.join(", ")
    );
    assert!(
        items.len() <= OPEN_ITEMS,
        "docs/QUEUE.md books {} open items; the cap is {OPEN_ITEMS}. Finish one, or park \
         one: its finding goes in a journal file, and the item is deleted here",
        items.len()
    );
}

/// Every pinned queue section is at or under its pin, and a section that
/// has come in under it says so rather than banking the slack.
#[test]
fn a_queue_section_may_only_shrink() {
    let q = read("QUEUE.md");
    // **The item lines do not count.** If they did, booking an ordinary
    // item would push its section past the pin and send the author off to
    // compress the rest of the file — the fitting loop item 262 removed,
    // rebuilt one level down. It was rebuilt, briefly, and the fixture
    // that was meant to prove the item cap caught it. So a section is
    // measured by what is *not* an item: prose, standing paragraphs, the
    // maintenance notes. Items are bounded by their own cap and by nothing
    // else.
    let lines: Vec<&str> = q.lines().collect();
    let item_line = queue_item_lines(&lines);
    let mut have: Vec<(String, usize)> = vec![(String::new(), 0)];
    for (i, line) in lines.iter().enumerate() {
        if let Some(h) = line.strip_prefix("## ") {
            have.push((h.to_string(), 0));
        }
        if !item_line[i] {
            have.last_mut().expect("preamble").1 += 1;
        }
    }
    for (heading, pin) in QUEUE_SECTIONS {
        let (_, size) = have.iter().find(|(h, _)| h == heading).unwrap_or_else(|| {
            panic!("docs/QUEUE.md has no section {heading:?}; QUEUE_SECTIONS names it")
        });
        let label = if heading.is_empty() {
            "the preamble"
        } else {
            heading
        };
        assert!(
            size <= pin,
            "docs/QUEUE.md's {label} is {size} lines against its pin of {pin}. \
             The pin only falls: shorten this section rather than another (item 262)"
        );
        assert!(
            *size + 4 > *pin,
            "docs/QUEUE.md's {label} is {size} lines, well under its pin of {pin}; \
             lower the pin in QUEUE_SECTIONS to bank the shrink"
        );
    }
}

/// A queue section's lines have a length too: each section's non-item bytes
/// are under [`QUEUE_SECTION_BYTES`].
#[test]
fn a_queue_section_is_bounded_in_bytes() {
    let over = queue_byte_overruns(&read("QUEUE.md"));
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// The byte ceiling can fail: the queue as it stands with the lanes line
/// at the length it had on 2026-12-18 (8,791 bytes) is refused on "The
/// queue" and on nothing else, and so is a dated line at its 4,579.
#[test]
fn a_queue_line_grown_to_its_old_length_is_refused() {
    let q = read("QUEUE.md");
    let grow = |marker: &str, to: usize| -> String {
        let mut out = String::new();
        let mut done = false;
        for line in q.lines() {
            out.push_str(line);
            if !done && line.starts_with(marker) {
                out.push_str(&"x".repeat(to.saturating_sub(line.len())));
                done = true;
            }
            out.push('\n');
        }
        assert!(done, "docs/QUEUE.md has no line that starts {marker:?}");
        out
    };
    let lanes = queue_byte_overruns(&grow("**The lanes**", 8_791));
    assert_eq!(lanes.len(), 1, "{lanes:?}");
    assert!(lanes[0].contains("\"The queue\""), "{lanes:?}");
    let dated = queue_byte_overruns(&grow("*20", 4_579));
    assert_eq!(dated.len(), 1, "{dated:?}");
    assert!(dated[0].contains("\"Where things stand\""), "{dated:?}");
    // An item's own bytes are its cap's, never its section's. The item is
    // whichever stands first: one named by its number left the queue at
    // its landing and took this test red with it (5381, 2026-12-19).
    let first = q
        .lines()
        .find_map(|l| {
            let (n, _) = l.split_once(". ")?;
            (n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{n}. "))
        })
        .expect("docs/QUEUE.md holds an item");
    let item = queue_byte_overruns(&grow(&first, 8_791));
    assert!(item.is_empty(), "{item:?}");
}

#[test]
fn the_handoff_is_short() {
    let q = read("QUEUE.md");
    let mut in_section = false;
    let mut counted: Vec<&str> = Vec::new();
    for line in q.lines() {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            in_section = line.starts_with("## Where things stand");
            continue;
        }
        if in_section && !line.starts_with(BATTERY_LINE) {
            counted.push(line);
        }
    }
    let n = counted.len();
    assert!(
        n > 0,
        "docs/QUEUE.md has no '## Where things stand' section"
    );
    // The span is named so trimming is not guess-and-retry (parked 374):
    // every line from the heading to the next `## `, blank lines included.
    assert!(
        n <= HANDOFF_LINES,
        "the handoff is {n} lines; the bound is {HANDOFF_LINES}. Counted: every line \
         after `## Where things stand` up to the next `## `, blanks included, \
         but the batteries' own (`Parity held out, …`) — \
         from {:?} to {:?}. It is rewritten from scratch, not appended to; the \
         literal phrases `Scoreboard:`, `Long captures:`, `Golden:` and `Endpoint ` \
         are read by other guards and stay",
        counted.iter().find(|l| !l.trim().is_empty()).unwrap_or(&""),
        counted
            .iter()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or(&"")
    );
}

/// **The queue's preamble names its bounds as the guard holds them** (the
/// pass of 2026-11-22; `docs/DECISIONS.md` entry 151 §4). The file says of
/// itself "bounds it by items (N at M lines, the handoff K)", and that
/// sentence read 33 while [`HANDOFF_LINES`] went 33, 35 and 36: three
/// widenings, each a constant and a comment here, none the queue's own
/// words. A number in a rule names its source, and this is the source.
#[test]
fn the_queue_names_the_bounds_the_guard_holds() {
    let q = read("QUEUE.md");
    let said = q
        .split("it by items (")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .expect("docs/QUEUE.md's preamble says `it by items (N at M lines, the handoff K)`");
    let want = format!("{OPEN_ITEMS} at {ITEM_LINES} lines, the handoff {HANDOFF_LINES}");
    assert_eq!(
        said, want,
        "docs/QUEUE.md's preamble names its bounds as ({said}); docs_guard holds ({want}). \
         The constants are the pass's to move, and the sentence moves with them"
    );
}

/// The states of `docs/CLIENT_INPUT.md` §145.5's table, as its cells spell them.
const AREA_STATES: [&str; 4] = [
    "drawn",
    "**not drawn**",
    "**not drawn**, takes the mouse",
    "**not drawn**, acts",
];

/// §145.5's rows by their state, [`AREA_STATES`]' order. An unnumbered, a
/// skipped or an unknown state is an error, so no row leaves the count unseen.
fn area_states(client_input: &str) -> Result<[usize; 4], String> {
    let section = client_input
        .split("\n### 145.5 ")
        .nth(1)
        .ok_or("no section 145.5")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    let mut counts = [0; 4];
    let rows = section
        .lines()
        .skip_while(|l| !l.starts_with("| # | area |"))
        .skip(2)
        .take_while(|l| l.starts_with('|'));
    for (n, row) in (1..).zip(rows) {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() != 6 || cells[1] != n.to_string() {
            return Err(format!("expected area {n} in four cells: {row}"));
        }
        // An area is the original's. Row 11 read "the options' cells ours
        // lays" until 2026-12-27: drawn by its own name, with the Senate's,
        // the towers' and the forts' cells live there and laid by nothing
        // here (`docs/DECISIONS.md` entry 217).
        if cells[2]
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == "ours")
        {
            return Err(format!(
                "area {n} is named for what ours lays, so it cannot be undrawn; name the original's: {row}"
            ));
        }
        let state = AREA_STATES
            .iter()
            .position(|s| *s == cells[3])
            .ok_or_else(|| format!("unknown state in {row}"))?;
        counts[state] += 1;
    }
    Ok(counts)
}

/// Every `N of M live areas of the strip and the bar are drawn; A takes the
/// mouse unseen and B act unseen` of a text, its bold marks and line breaks
/// aside: `[N, M, A, B]`.
fn area_sentences(text: &str) -> Vec<[usize; 4]> {
    let flat = text.replace("**", "");
    let words: Vec<&str> = flat.split_whitespace().collect();
    let form = "_ of _ live areas of the strip and the bar are drawn; \
                _ takes the mouse unseen and _ act unseen";
    let form: Vec<&str> = form.split_whitespace().collect();
    words
        .windows(form.len())
        .filter_map(|w| {
            let mut said = Vec::new();
            for (word, want) in w.iter().zip(&form) {
                if *want == "_" {
                    said.push(word.trim_start_matches('(').parse().ok()?);
                } else if word.trim_end_matches(['.', ',', ';', ')']) != want.trim_end_matches(';')
                {
                    return None;
                }
            }
            said.try_into().ok()
        })
        .collect()
}

/// **The live areas' sentence is the table's** (the pass of 2026-12-25). The
/// count of the strip's and the bar's areas stood in four documents and no
/// pin held it: the handoff read `2 take the mouse unseen and 1 acts unseen`
/// beside `30 of 31` through three landings, where one area at most could be
/// unseen. `docs/CLIENT_INPUT.md` §145.5's table is its one home now;
/// `docs/TRACKS.md` and the queue's handoff each say it once, in the one form
/// [`area_sentences`] reads. A row that changes state moves the two with it.
#[test]
fn the_areas_sentence_is_the_table_s() {
    let [drawn, unseen, takes, acts] = area_states(&read("CLIENT_INPUT.md")).unwrap();
    let live = drawn + unseen + takes + acts;
    assert!(live >= 32, "section 145.5's table reads {live} areas");
    let want = [drawn, live, takes, acts];
    let wrong: Vec<String> = ["TRACKS.md", "QUEUE.md"]
        .into_iter()
        .map(|name| (name, area_sentences(&read(name))))
        .filter(|(_, said)| said[..] != [want])
        .map(|(name, said)| format!("docs/{name} says {said:?}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "docs/CLIENT_INPUT.md section 145.5 counts {want:?} (drawn, live, takes the mouse unseen, acts \
         unseen), and each of the two says once: `{drawn} of {live} live areas of the strip and the \
         bar are drawn; {takes} takes the mouse unseen and {acts} act unseen`: {wrong:?}"
    );
}

/// The reader can fail: a state changed, a number skipped, a state it does
/// not know; and the sentence is read across a line break, never in part.
#[test]
fn an_area_s_row_changed_moves_the_count() {
    let table = |rows: &str| {
        format!(
            "x\n### 145.5 Coverage\n\n| # | area | ours | by |\n|---|---|---|---|\n{rows}\n\n## 146. y\n"
        )
    };
    let of = |rows: &str| area_states(&table(rows));
    assert_eq!(
        of("| 1 | a | drawn | |\n| 2 | b | **not drawn**, takes the mouse | |"),
        Ok([1, 0, 1, 0])
    );
    assert_eq!(
        of("| 1 | a | **not drawn** | |\n| 2 | b | **not drawn**, acts | |"),
        Ok([0, 1, 0, 1])
    );
    assert!(of("| 1 | a | drawn | |\n| 3 | b | drawn | |").is_err());
    assert!(of("| 1 | a | half drawn | |").is_err());
    // A row named for what ours lays is refused by its name alone.
    let named = of("| 1 | the options' cells ours lays | drawn | |");
    assert!(named.unwrap_err().contains("named for what ours lays"));
    assert_eq!(
        of("| 1 | the trainers' colours | drawn | ours is one |"),
        Ok([1, 0, 0, 0])
    );
    assert_eq!(
        area_sentences(
            "**The client: 30 of 32 live areas of the strip\nand the bar are drawn**; 1 takes the \
             mouse unseen and 0 act unseen."
        ),
        [[30, 32, 1, 0]]
    );
    assert!(
        area_sentences("27 of 31 live areas of the strip and the bar are drawn, two more")
            .is_empty()
    );
}

/// **The opener is a paragraph of its own** (the pass of 2026-11-20,
/// second; `docs/DECISIONS.md` entry 147 §8). `tools/handover.py wake`
/// reads the queue's `**Opener:` paragraph by its blank lines and refuses
/// a queue that holds none. The tranche of 2026-11-20 took a second parsed
/// line under a bound of 33 and paid for it with the blank above the
/// opener: no guard read it, and a wake armed on that queue would have
/// spawned nothing.
#[test]
fn the_opener_is_a_paragraph_of_its_own() {
    let q = read("QUEUE.md");
    let lines: Vec<&str> = q.lines().collect();
    let at: Vec<usize> = (0..lines.len())
        .filter(|&k| lines[k].starts_with("**Opener:"))
        .collect();
    assert_eq!(
        at.len(),
        1,
        "docs/QUEUE.md holds {} lines starting `**Opener:`; the handoff ends on exactly one",
        at.len()
    );
    let k = at[0];
    let blank = |j: Option<&&str>| j.is_some_and(|l| l.trim().is_empty());
    assert!(
        k > 0 && blank(lines.get(k - 1)) && blank(lines.get(k + 1)),
        "docs/QUEUE.md's opener (line {}) has a blank line above and below it: \
         `tools/handover.py wake` reads it as a paragraph and spawns nothing without them",
        k + 1
    );
}

/// **An item number is minted once, and in its file's form** (parked 461,
/// the eighth pass). Item 457 parked two real findings as `308.` and
/// `309.` — both numbers already taken, one by a landed item with a journal
/// entry, one by a live parked entry three hundred lines up the same file
/// — and nothing fired: `tools/queueledger.py` asks whether a number was
/// ever booked, not whether it is booked twice, and the counting guards
/// key on the parked file's `(N) **` form, which a queue-form `N. **`
/// entry is invisible to. So this collects every open item across the
/// queue (`N. **`, paragraph-initial), the parked file (`(N) **`,
/// line-initial) and the journal directory (`<date>-item-N.md`), and
/// fails on a number that is live twice, on a landed number standing as a
/// live entry, and on an entry written in the other file's form.
///
/// **Its first run found three**: `306.` and `307.` standing in the
/// parked file's older backlog in the queue's form, and `(423)` live in
/// the parked file a week after item 423 landed with a journal entry.
///
/// Since 2026-11-12 there is no parked file (`docs/DECISIONS.md` entry
/// 125): the queue and the journal directory are what this reads.
#[test]
fn an_item_number_is_minted_once_and_in_its_file_s_form() {
    use std::collections::BTreeMap;
    let queue = read("QUEUE.md");
    let mut where_live: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut wrong_form: Vec<String> = Vec::new();
    for (n, _) in open_items(&queue) {
        where_live
            .entry(n)
            .or_default()
            .push("docs/QUEUE.md".into());
    }
    for (i, l) in queue.lines().enumerate() {
        if let Some(rest) = l.strip_prefix('(')
            && let Some((n, _)) = rest.split_once(") **")
            && n.parse::<u32>().is_ok()
        {
            wrong_form.push(format!(
                "docs/QUEUE.md:{}: `({n}) **` was the parked file's form; the queue books `{n}. **`",
                i + 1
            ));
        }
    }
    let mut landed: BTreeMap<u32, String> = BTreeMap::new();
    for entry in std::fs::read_dir(docs().join("journal")).expect("docs/journal") {
        let name = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if let Some(stem) = name.strip_suffix(".md")
            && let Some((_, n)) = stem.rsplit_once("-item-")
            && let Ok(n) = n.parse::<u32>()
        {
            landed.insert(n, format!("docs/journal/{name}"));
        }
    }
    read_enough(
        "docs/journal/ (the landed items)",
        landed.len(),
        JOURNALS_AT_LEAST,
    );
    let twice: Vec<String> = where_live
        .iter()
        .filter(|(_, at)| at.len() > 1)
        .map(|(n, at)| format!("{n} is live at {}", at.join(" and ")))
        .collect();
    let landed_and_live: Vec<String> = where_live
        .iter()
        .filter_map(|(n, at)| {
            landed.get(n).map(|j| {
                format!(
                    "{n} landed ({j}) and still stands live at {}",
                    at.join(", ")
                )
            })
        })
        .collect();
    assert!(
        twice.is_empty() && landed_and_live.is_empty() && wrong_form.is_empty(),
        "an item number is minted once, by the commander, in its file's form.\n\
         live twice: {twice:#?}\nlanded and still live: {landed_and_live:#?}\n\
         wrong form: {wrong_form:#?}\n\
         A worker never mints a number (CLAUDE.md); a landed item is deleted from the \
         queue; the next free number is one past the highest anywhere"
    );
}

/// **No `docs/RUNS.md` section heading stands twice** (parked 428, the
/// eighth pass). Two lanes appending a capture each conflicted at the
/// file's end on 2026-09-19 with their run numbers properly reserved,
/// because the append *point* is the same line for both. `.gitattributes`
/// now merges the file with the `union` driver, which keeps both appended
/// sections instead of refusing — and whose one failure mode, a hunk
/// applied twice, is a heading that appears twice. This is the check
/// behind that driver; a duplicated heading is a merge to redo by hand.
#[test]
fn no_runs_section_heading_stands_twice() {
    let runs = read("RUNS.md");
    let mut seen: std::collections::BTreeMap<&str, Vec<usize>> = Default::default();
    for (i, l) in runs.lines().enumerate() {
        if l.starts_with("## ") {
            seen.entry(l).or_default().push(i + 1);
        }
    }
    let twice: Vec<String> = seen
        .iter()
        .filter(|(_, at)| at.len() > 1)
        .map(|(h, at)| format!("{h:?} at lines {at:?}"))
        .collect();
    assert!(
        twice.is_empty(),
        "docs/RUNS.md carries a section heading twice — the union merge applied a hunk \
         on both sides, or a section was pasted twice: {twice:#?}"
    );
    let attrs = std::fs::read_to_string(docs().join("../.gitattributes")).unwrap_or_default();
    assert!(
        attrs
            .lines()
            .any(|l| l.split_whitespace().collect::<Vec<_>>() == ["docs/RUNS.md", "merge=union"]),
        ".gitattributes no longer merges docs/RUNS.md with the union driver; two lanes' \
         captures will conflict at the append point again (parked 428)"
    );
}

/// A document's numbered headings that stand twice, as `"<number> at lines
/// [..]"`. A heading's number is what follows its `#`s when it opens with a
/// digit or `§`: `### 196.1 The human's…` is `196.1`, `## 8. Roads` is `8`.
fn numbers_twice(text: &str) -> Vec<String> {
    let mut seen: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
    let mut fenced = false;
    for (i, l) in text.lines().enumerate() {
        if l.starts_with("```") || l.starts_with("~~~") {
            fenced = !fenced;
        }
        if fenced || !l.starts_with("##") {
            continue;
        }
        let rest = l
            .trim_start_matches('#')
            .trim_start()
            .trim_start_matches('§');
        let number: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let number = number.trim_end_matches('.');
        if number.is_empty() || !number.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        seen.entry(number.to_string()).or_default().push(i + 1);
    }
    seen.iter()
        .filter(|(_, at)| at.len() > 1)
        .map(|(n, at)| format!("{n} at lines {at:?}"))
        .collect()
}

/// The seven numbers that stood twice when the guard was written (the pass
/// of 2026-12-20), by document. Each is two sections the code may cite by
/// one number; a row leaves when its pair is renumbered, and none is added.
const NUMBERED_TWICE: &[(&str, &str)] = &[
    ("AI.md", "84.6"),
    ("ANIM.md", "4.6"),
    ("ARMY.md", "16"),
    ("GOLDEN.md", "14"),
    ("LEADERS.md", "17.4"),
    ("ORDERS.md", "5.10"),
    ("ROADS.md", "8"),
];

/// **A specification numbers a section once**: its section numbers are an
/// API the code cites (`CLAUDE.md`, the file table). Two lanes each added a
/// `### 196.1` to `docs/RECGAME.md` in the tranche of 2026-12-19 (items
/// 5402 and 5406), git merged both without a word, and
/// `rondata::diff::game_end` cited "§196.1" meaning the second (the pass of
/// 2026-12-20, reader B's F3). Seen red on the document as merged.
#[test]
fn no_specification_numbers_a_section_twice() {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("a docs entry").path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".md")
            || ["RUNS.md", "JOURNAL.md", "QUEUE.md", "DECISIONS.md"].contains(&name.as_str())
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a specification");
        for twice in numbers_twice(&text) {
            let number = twice.split(' ').next().unwrap();
            if !NUMBERED_TWICE.contains(&(name.as_str(), number)) {
                found.push(format!("docs/{name}: §{twice}"));
            }
        }
    }
    found.sort();
    assert!(
        found.is_empty(),
        "a section number stands twice; the lane that landed second renumbers its section          and every citation of it: {found:#?}"
    );
    for (name, number) in NUMBERED_TWICE {
        assert!(
            numbers_twice(&read(name))
                .iter()
                .any(|t| t.split(' ').next() == Some(number)),
            "docs/{name} no longer numbers §{number} twice: delete its row of NUMBERED_TWICE"
        );
    }
}

#[test]
fn a_number_under_two_headings_is_named_and_a_fenced_one_is_not() {
    let text = "## 196. A\n### 196.1 one\n### 196.1 two\n```\n## 7. in a fence\n## 7. again\n```\n## Unnumbered\n## Unnumbered\n";
    assert_eq!(numbers_twice(text), ["196.1 at lines [2, 3]"]);
}

/// The `## runN` sections of a runs ledger whose code fences do not close
/// before the next heading (parked 1353, the twenty-first tranche): the
/// union merge folds two sections whose commands end in the same lines —
/// run523's and run529's did — into one block, and the fold leaves a
/// fence open across the heading. A fence is a line that opens with
/// three backticks or tildes; the count is per section and must be even.
fn unclosed_fences(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut heading = String::new();
    let mut open = false;
    let mut at = 0usize;
    for (i, line) in text.lines().enumerate() {
        if let Some(h) = line.strip_prefix("## ") {
            if open {
                out.push((heading.clone(), at));
            }
            heading = h.to_string();
            open = false;
            continue;
        }
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            open = !open;
            at = i + 1;
        }
    }
    if open {
        out.push((heading, at));
    }
    out
}

/// The fence rule, made to fail first on the fold's own shape: two
/// sections whose fences balance pass, and a fold that leaves one open
/// names the section and the line of the fence left open.
#[test]
fn a_fence_left_open_across_a_heading_is_named() {
    let clean = "## run1\n\n```\ncmd\n```\n\n## run2\n\n```sh\ncmd\n```\n";
    assert_eq!(unclosed_fences(clean), vec![]);
    let folded = "## run1\n\n```\ncmd\n\n## run2\n\n```\ncmd\n```\n";
    assert_eq!(unclosed_fences(folded), vec![("run1".to_string(), 3)]);
    let tail = "## run3\n\n~~~\ncmd\n";
    assert_eq!(unclosed_fences(tail), vec![("run3".to_string(), 3)]);
}

/// **Every `docs/RUNS.md` section closes its fences** (parked 1353): the
/// live ledger, read whole.
#[test]
fn every_runs_section_closes_its_fences() {
    let open = unclosed_fences(&read("RUNS.md"));
    assert!(
        open.is_empty(),
        "docs/RUNS.md leaves a code fence open across a heading — the union merge folded \
         two sections, or a fence was dropped: {open:?}"
    );
}

#[test]
fn claude_md_carries_no_findings() {
    let text = std::fs::read_to_string(docs().join("../CLAUDE.md")).expect("CLAUDE.md");
    let bad: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            // A function address, an offset, or a section citation is a
            // finding; a blind reader must not inherit one.
            let hex = l.match_indices("0x").any(|(i, _)| {
                l[i + 2..]
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit())
                    .count()
                    >= 4
            });
            // `§` followed by a digit is a citation; the bare sign is prose.
            let cite = l.match_indices('§').any(|(i, _)| {
                l[i + '§'.len_utf8()..]
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit())
            });
            hex || l.contains("@00") || cite
        })
        .map(|(i, l)| (i + 1, l))
        .collect();
    assert!(
        bad.is_empty(),
        "CLAUDE.md names findings a reader is meant to re-derive: {bad:#?}"
    );
}

/// **`CLAUDE.md` stays under its ceiling** (the seventy-sixth pass, DECISIONS
/// 116). Every worker, every subagent and every blind reader inherits that
/// file whole, and it grew by a clause a scar for eleven weeks: 36,627 bytes
/// on 2026-11-09, 19,763 of them a working agreement whose residue-chase
/// rules a render or start lane never uses. The pass moved the method to
/// `docs/METHOD.md`, which the brief kinds that need it name, and this is
/// what keeps it moved: a clause that wants in says what it replaces. Made
/// to fail first on the file as it stood, against a first ceiling of 24,000
/// (`CLAUDE.md is 36627 bytes, over its ceiling of 24000`); the split
/// reached 25,599 bytes and the ceiling is pinned just above that.
#[test]
fn claude_md_stays_under_its_ceiling() {
    const CEILING: usize = 26_000;
    let bytes = std::fs::read(docs().join("../CLAUDE.md"))
        .expect("CLAUDE.md")
        .len();
    assert!(
        bytes <= CEILING,
        "CLAUDE.md is {bytes} bytes, over its ceiling of {CEILING}: every session inherits it \
         whole. Move method to docs/METHOD.md and loop mechanics to docs/LOOP.md, or cut a \
         clause whose reason no longer holds"
    );
}

/// **No conflict marker survives anywhere in the tree** (parked 420, the
/// seventh pass). One stray `=======` at `tools/gamelog/captures.txt:3387`,
/// left by merge `9ae8070` with neither `<<<<<<<` nor `>>>>>>>` beside it,
/// made `runqueue.sh` refuse the whole file with `unknown key '======='`
/// for an unknown number of days — every stanza after run107's was
/// unreachable by the capture driver, and a lane looking for a booked
/// capture would have read it as never booked (item 414 deleted it). Text
/// files under `docs/`, `tools/`, `crates/` and the root, by extension;
/// made to fail first on a fixture line in `tools/gamelog/captures.txt`.
#[test]
fn no_conflict_marker_survives_in_the_tree() {
    const TEXT: &[&str] = &[
        "md", "rs", "py", "sh", "txt", "toml", "cmd", "ini", "c", "h", "json", "yml", "yaml",
    ];
    fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("entry").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() {
                if !matches!(name, "target" | ".git" | "node_modules" | "__pycache__") {
                    walk(&path, out);
                }
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| TEXT.contains(&e))
            {
                out.push(path);
            }
        }
    }
    let root = docs().join("..");
    let mut files = Vec::new();
    for top in ["docs", "tools", "crates"] {
        walk(&root.join(top), &mut files);
    }
    for entry in std::fs::read_dir(&root).expect("repo root") {
        let path = entry.expect("entry").path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| TEXT.contains(&e))
        {
            files.push(path);
        }
    }
    read_enough(
        "the tree's text files (docs/, tools/, crates/, the root)",
        files.len(),
        TREE_TEXT_FILES_AT_LEAST,
    );
    let mut bad = Vec::new();
    for path in &files {
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let text = String::from_utf8_lossy(&bytes);
        for (i, l) in text.lines().enumerate() {
            if l.starts_with("<<<<<<< ")
                || l == "======="
                || l.starts_with(">>>>>>> ")
                || l == "|||||||"
            {
                bad.push(format!(
                    "{}:{}: {l}",
                    path.strip_prefix(&root).unwrap_or(path).display(),
                    i + 1
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "conflict markers survive in the tree; a driver that reads the file refuses it whole: {bad:#?}"
    );
}

/// `Class<T,U>::method` → `Class::method`: the export prints template
/// arguments, the documents cite without them.
fn strip_templates(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in name.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Every `name@00xxxxxx` in a document, as `(line, name, address)`. The
/// name is the run of identifier characters (plus `:` and `~`) before the
/// `@`; a citation wrapped across a line break yields the suffix that
/// survived, which the ends-with match accepts. **A break after the `@`
/// is joined** (parked 835, the sixteenth pass): `name@` ending a line
/// and `00xxxxxx` opening the next were invisible here and to
/// `tools/census.py` — 49 citations across `docs/` when the pass counted,
/// each unchecked against the index and each counted as two functions.
fn cites(text: &str) -> Vec<(usize, String, u32)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        for (at, _) in line.match_indices('@') {
            let mut hex: String = line[at + 1..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            if hex.is_empty() && line[at + 1..].trim().is_empty() {
                hex = lines
                    .get(i + 1)
                    .map(|next| {
                        next.trim_start()
                            .chars()
                            .take_while(|c| c.is_ascii_hexdigit())
                            .collect()
                    })
                    .unwrap_or_default();
            }
            if hex.len() != 8 || !hex.starts_with("00") {
                continue;
            }
            let mut start = at;
            while start > 0 {
                let c = bytes[start - 1] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == ':' || c == '~' {
                    start -= 1;
                } else {
                    break;
                }
            }
            let name = line[start..at].trim_start_matches(':').to_string();
            let addr = u32::from_str_radix(&hex, 16).expect("hex");
            out.push((i + 1, name, addr));
        }
    }
    out
}

#[test]
fn every_cited_address_names_its_function() {
    let home = std::env::var("HOME").unwrap_or_default();
    let index_path = format!("{home}/ghidra-projects/decomp/INDEX.tsv");
    let Ok(index) = std::fs::read_to_string(&index_path) else {
        eprintln!("skipping: no {index_path} (the Ghidra export is not on this machine)");
        return;
    };
    let mut funcs = std::collections::BTreeMap::new();
    let mut last = 0u32;
    for line in index.lines() {
        let mut it = line.split('\t');
        let (Some(addr), Some(name)) = (it.next(), it.next()) else {
            continue;
        };
        let Ok(addr) = u32::from_str_radix(addr, 16) else {
            continue;
        };
        funcs.insert(addr, strip_templates(name).to_lowercase());
        last = last.max(addr);
    }
    let mut failures = Vec::new();
    let (mut documents, mut checked) = (0, 0);
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("entry").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".md") || name == "JOURNAL.md" {
            continue;
        }
        documents += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        for (line, cited, addr) in cites(&text) {
            checked += 1;
            let c = cited.to_lowercase();
            match funcs.get(&addr) {
                // An empty name is a cite whose name sits behind an
                // argument list or a line wrap: the address half still
                // checks. Either side may be the more qualified — the
                // documents cite `add` for `LinkListBase<…>::add`, and
                // `OrdersMemManager::get_new_order` where the export
                // holds the bare global.
                Some(f) if c.is_empty() || f.ends_with(&c) || c.ends_with(f.as_str()) => {}
                Some(f) => failures.push(format!(
                    "docs/{name}:{line}: `{cited}@{addr:08x}` — the export names {addr:08x} `{f}`"
                )),
                // Past the last function it is data, which a function
                // index cannot check (the four `PATHDATA` tables live
                // there); inside the range an unknown address is a typo.
                None if addr > last => {}
                None => failures.push(format!(
                    "docs/{name}:{line}: `{cited}@{addr:08x}` — no function in the export starts there"
                )),
            }
        }
    }
    read_enough("docs/*.md", documents, SPECIFICATIONS_AT_LEAST);
    // 6,735 citations on 2026-11-09.
    read_enough("the documents' `name@address` citations", checked, 6000);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A section number at the head of `text`: `23`, `4.4`, `14a`, `70.6`.
fn section_number(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    loop {
        let mut digits = String::new();
        while let Some(c) = chars.peek().copied().filter(char::is_ascii_digit) {
            digits.push(c);
            chars.next();
        }
        if digits.is_empty() {
            break;
        }
        out.push_str(&digits);
        if let Some(c) = chars.peek().copied().filter(char::is_ascii_lowercase) {
            // `14a` is a section; `4th` and `3rd` are not, and neither is
            // a number run into a word.
            let mut rest = chars.clone();
            rest.next();
            if !rest.peek().is_some_and(|n| n.is_ascii_alphanumeric()) {
                out.push(c);
                chars.next();
            }
        }
        let mut rest = chars.clone();
        if rest.next() == Some('.') && rest.peek().is_some_and(char::is_ascii_digit) {
            out.push('.');
            chars.next();
        } else {
            break;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The numbered sections a document holds: a heading that opens with a
/// number, and a paragraph that opens with one in bold (`**70.6**`), which
/// is how the longer sections number their parts.
fn sections_of(text: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for line in text.lines() {
        let body = if line.starts_with('#') {
            line.trim_start_matches('#')
        } else if line.starts_with("**") {
            line
        } else {
            continue;
        };
        let body =
            body.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '~' | '*' | '§'));
        if let Some(n) = section_number(body) {
            out.insert(n);
        }
    }
    out
}

/// `(document, section)` for every `DOC §N` or `` `docs/DOC.md` §N `` on a
/// line. The name and the sign share a line or the citation is not read.
fn section_cites(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (at, sign) in line.match_indices('§') {
        let Some(section) = section_number(line[at + sign.len()..].trim_start()) else {
            continue;
        };
        let before = line[..at].trim_end().trim_end_matches('`');
        let before = before.strip_suffix(".md").unwrap_or(before);
        let name: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_uppercase() || *c == '_')
            .collect::<Vec<char>>()
            .into_iter()
            .rev()
            .collect();
        if name.len() >= 2 {
            out.push((name, section));
        }
    }
    out
}

/// The sections the code cites and the documents do not hold, pinned on
/// the day the guard landed: thirteen, at thirty-five sites. Each is a
/// comment pointing at a section that was renumbered, never numbered
/// (`docs/TECH.md` has no numbered section at all) or never written. A row
/// is deleted when its citation is mended; a new one fails.
const NO_SUCH_SECTION: &[(&str, &str)] = &[
    ("AI", "2.5.1"),
    ("ANIM", "4.1"),
    ("ANIM", "4.3"),
    ("ANIM", "4.4"),
    ("ARMY", "15.8"),
    ("ARMY", "15.9"),
    ("ARMY", "16.3"),
    ("CARAVAN", "3.1"),
    ("COMBAT", "12.5"),
    ("COMBAT", "7.12"),
    ("PATHFINDER", "18.6"),
    ("TECH", "13"),
    ("TECH", "7"),
];

/// **A section the code cites is one the document holds** (parked 1013,
/// the eighteenth pass). A specification's section numbers are an API the
/// code cites (`CLAUDE.md`), and nothing checked the call: `do_move`'s
/// comment named an arm under a section this crate's code did not carry,
/// and measured whole the crates cite 3,330 sections of which thirteen do
/// not exist. What a comment *says* of a section stays a reading; that the
/// section is there is this.
#[test]
fn a_section_the_code_cites_is_one_the_document_holds() {
    assert_eq!(
        section_cites("// the margin (`docs/ORDERS.md` §4.4 step 4), and COMBAT §70.6; §9 alone"),
        vec![
            ("ORDERS".to_string(), "4.4".to_string()),
            ("COMBAT".to_string(), "70.6".to_string()),
        ]
    );
    let held = sections_of(
        "## 4. The draw\n### 4.4 The arms\n**70.6** A part.\n## Coverage\n## 14a. More\n",
    );
    assert_eq!(
        held.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["14a", "4", "4.4", "70.6"]
    );

    let mut held = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("entry").path();
        if let Some(stem) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".md"))
        {
            held.insert(
                stem.to_string(),
                sections_of(&std::fs::read_to_string(&path).expect("read")),
            );
        }
    }
    read_enough("docs/*.md", held.len(), SPECIFICATIONS_AT_LEAST);
    let mut missing: std::collections::BTreeMap<(String, String), String> =
        std::collections::BTreeMap::new();
    let mut stack = vec![docs().join("..").join("crates")];
    let mut sources = 0;
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("crates/") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs")
                && path.file_name().is_some_and(|n| n != "docs_guard.rs")
            {
                sources += 1;
                let text = std::fs::read_to_string(&path).expect("read");
                for (i, line) in text.lines().enumerate() {
                    for (doc, section) in section_cites(line) {
                        if held.get(&doc).is_some_and(|h| !h.contains(&section)) {
                            missing
                                .entry((doc, section))
                                .or_insert_with(|| format!("{}:{}", path.display(), i + 1));
                        }
                    }
                }
            }
        }
    }
    read_enough("crates/**/*.rs", sources, CRATE_SOURCES_AT_LEAST);
    let pinned = |d: &str, s: &str| NO_SUCH_SECTION.iter().any(|(pd, ps)| *pd == d && *ps == s);
    let new: Vec<String> = missing
        .iter()
        .filter(|((d, s), _)| !pinned(d, s))
        .map(|((d, s), at)| format!("docs/{d}.md has no §{s}, cited first at {at}"))
        .collect();
    let mended: Vec<String> = NO_SUCH_SECTION
        .iter()
        .filter(|(d, s)| !missing.contains_key(&(d.to_string(), s.to_string())))
        .map(|(d, s)| format!("{d} §{s} is cited nowhere or exists now; delete its row"))
        .collect();
    assert!(
        new.is_empty() && mended.is_empty(),
        "a section the code cites is one the document holds (parked 1013):\n{}\n{}",
        new.join("\n"),
        mended.join("\n")
    );
}

/// This crate's own type, which a booking may name a method of
/// (`Sim::follower_attack_hand_off`, item 4771's): the export has no class
/// called `Sim`, so the name cannot be a misspelt row of its index.
const OUR_TYPE: &str = "Sim";

/// Every qualified function name in `text` — `Class::method`, with or
/// without a `+0x..` site or an `@address` after it — that `known` does not
/// hold. A name is qualified or it is not read: a bare `come_out` is as
/// likely a field as a function.
fn unknown_functions(text: &str, known: &std::collections::BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    for (at, _) in text.match_indices("::") {
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let mut start = at;
        while start > 0 && ident(b[start - 1]) {
            start -= 1;
        }
        let mut end = at + 2;
        while end < b.len() && ident(b[end]) {
            end += 1;
        }
        // A class is capitalised and a method is not; `rondata::diff` and
        // `sim::collide` are this crate's paths and are neither.
        let (class, method) = (&text[start..at], &text[at + 2..end]);
        if class.is_empty()
            || method.is_empty()
            || !class.as_bytes()[0].is_ascii_uppercase()
            || !method.as_bytes()[0].is_ascii_lowercase()
            || (start > 0 && b[start - 1] == b':')
        {
            continue;
        }
        // Ours, never the original's: the test below holds the export to
        // having no class of the name.
        if class == OUR_TYPE {
            continue;
        }
        let name = format!("{class}::{method}");
        if !known.contains(&name.to_lowercase()) && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// **A function a booking names is one the export holds** (parked 1010,
/// the eighteenth pass). Item 976's queue line named `issue_launch_flight`
/// from a parked row's wording; the export holds no such function, and the
/// worker's first hour was finding which one was meant. The address guard
/// above checks a name against its address; a booking names a function
/// with a site and no address, so its names are checked against the index
/// whole. Made to fail first on a line that names one the index lacks.
#[test]
fn a_function_a_booking_names_is_in_the_export() {
    let fixture: std::collections::BTreeSet<String> =
        ["group::action_launch_flight", "guy::set_anim"]
            .iter()
            .map(|s| s.to_string())
            .collect();
    assert_eq!(
        unknown_functions(
            "ours `Guy::set_anim+0xf2f`, theirs `CommandManager::issue_launch_flight`, \
             pinned in `rondata::diff` and `Group::action_launch_flight@0070d830`",
            &fixture
        ),
        vec!["CommandManager::issue_launch_flight".to_string()]
    );
    // The tranche of 2026-11-27, second: a booking named ours,
    // `Sim::follower_attack_hand_off`, and a joint gate's guard read it as
    // the original's. `Sim` is this crate's type and no class of the export.
    assert_eq!(
        unknown_functions("ours `Sim::follower_attack_hand_off`", &fixture),
        Vec::<String>::new()
    );
    let home = std::env::var("HOME").unwrap_or_default();
    let index_path = format!("{home}/ghidra-projects/decomp/INDEX.tsv");
    let Ok(index) = std::fs::read_to_string(&index_path) else {
        eprintln!("skipping: no {index_path} (the Ghidra export is not on this machine)");
        return;
    };
    let known: std::collections::BTreeSet<String> = index
        .lines()
        .filter_map(|l| l.split('\t').nth(1))
        .map(|n| strip_templates(n).to_lowercase())
        .collect();
    let ours = format!("{}::", OUR_TYPE.to_lowercase());
    assert!(
        !known.iter().any(|n| n.starts_with(&ours)),
        "the export holds a class named `{OUR_TYPE}`: the exemption is no longer safe"
    );
    let queue = read("QUEUE.md");
    let mut failures = Vec::new();
    for (n, text) in open_item_texts(&queue) {
        for name in unknown_functions(&text, &known) {
            failures.push(format!(
                "item {n} names `{name}`, which the export does not hold"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "a booking names a function by its `INDEX.tsv` row (parked 1010):\n{}",
        failures.join("\n")
    );
}

/// How many of `rondata::blind::RESIDUE`'s rows say "no reference in the
/// executable" — the dead list's length, pinned so a new row is a decision.
/// **148** with item 3505's `Special::walk_data` (inlined into
/// `Specials::walk_data`; no top-level document cites it).
/// **149** with item 3861's `StormOut::registration` (the storm's one
/// registration with the parameter window; cited only under `docs/audit/`
/// and `docs/journal/`).
/// **150** with the sixty-sixth pass's scan of the tranche's new open rows:
/// `TerrainOut::generate_transitions@00861960`, cited by `docs/MAPGEN.md`
/// §19 (item 3864's cite) — the byte before it is the preceding function's
/// own `ret`, so no fall-through (DECISIONS 106 §3).
/// **151** with item 3887's `UnitData::uber_size@0060a800` (`docs/AI.md` §383.4;
/// the `+0x308` read is inlined at every use, the address nowhere in the image).
/// **152** with the sixty-seventh pass's scan of all 27 open rows:
/// `World::set_orig_coast@006b1b80`, cited by `docs/MAPGEN.md` §21 (item 3889's
/// cite) — no call and no vtable slot; the one four-byte match of its RVA is the
/// rel32 of `AmmoOut::draw`'s call at 0x67b5ab, which the scan excludes
/// (DECISIONS 107 §3).
/// **153** with item 3909's `Army::find_waiting_unit@006fa090` (`docs/AI.md` §393.2;
/// no call, no jump, no pointer to it).
/// **154** with item 4127's `TileSet::get_supertile_texture@0087a770`, cited by
/// that item's journal alone as the getter nothing calls (no document under
/// `docs/*.md` cites it, so `DEAD_CITED` takes no row).
/// **155** with item 4661's `TileSet::get_road_texture@008780e0`, inlined into
/// `RoadsOut::render`; `docs/RENDERER.md` §6.2 names it without an address, so
/// `DEAD_CITED` takes no row.
const UNREFERENCED: usize = 148 + 1 + 1 + 1 + 1 + 1 + 1 + 1;

/// What `docs/EMULATOR.md` §4 enumerates as dead and the residue table does
/// not hold as unreferenced, each for a reason the table's own rows give.
const EMULATOR_ONLY: &[u32] = &[];

/// The documents that a dead-listed address may be cited from, pinned
/// (parked 321, ruled by the sixth pass 2026-09-19). `docs/EMULATOR.md` §4
/// lists the functions the executable never reaches — no call, no jump, no
/// embedded address — so a specification citing one by address cites code
/// the game does not run, and its claim rests on whatever else backs it. The
/// rows here are the citations standing on the day the guard landed; each
/// is owed a reconciliation (the parked file names them), a row is deleted
/// when its citation goes, and a new one fails.
///
/// **Sixteen more on 2026-09-27** (parked 952, the seventeenth pass), the
/// guard's first run against `rondata::blind::RESIDUE`: what the documents
/// cite of the twelve functions item 940's scan added to §4's fifteen, and
/// of `Caravan::process`, unreferenced once `.reloc` stopped counting
/// (parked 967). Each is a claim about the live inlined copy or about
/// nothing, and parked 970 owes the reading that says which.
const DEAD_CITED: &[(&str, u32)] = &[
    // The forty-eighth pass's three (DECISIONS 87): the readings read each
    // dead and said so in the citing document — `Game::is_no_rush` (AI
    // §218, §296), `LeaderData::get_econ_mod` (NATIONS §9.1), `Wonder::init`
    // (TECH, what is not established) — and each row is the claim that the
    // game never runs it.
    ("AI.md", 0x005946c0),
    // The forty-ninth pass's two (parked 3421a, DECISIONS 88): `Unit::think_hero`
    // and `Unit::think_supply`, cited by AI §296 as `NEVER` rows; each is dead
    // in the image and its body is inlined in `Unit::think`'s tail.
    ("AI.md", 0x005f4720),
    ("AI.md", 0x005f4730),
    ("RUNS.md", 0x005f4730),
    // The fiftieth pass's one (Loop 3465, DECISIONS 89): the scan over the
    // 192 open blind rows found 115 dead, and `Wonder::close` is the only
    // one a top-level document cites — TECH's reading already says nothing
    // falls through into it; the live copy is `Wonders::close_wonder`.
    ("TECH.md", 0x0073c5d0),
    // Item 3887's one: `UnitData::uber_size`, cited by AI §383.4 as the
    // out-of-line copy no instruction refers to — the claim is that the game
    // never runs it, and `heal.rs`'s `+0x308` SEAM reads the inlined copies.
    ("AI.md", 0x0060a800),
    ("AI.md", 0x006b46b0),
    ("ARMY.md", 0x006ec170),
    ("CARAVAN.md", 0x0073e000),
    ("CITIES.md", 0x0062d430),
    ("COLLISION.md", 0x006b88b0),
    ("COMBAT.md", 0x00633390),
    ("COMBAT.md", 0x006b88b0),
    ("COMBAT.md", 0x006ec170),
    ("COMBAT.md", 0x0092fc50),
    ("DANGER.md", 0x006b22e0),
    ("ECONOMY.md", 0x006b88b0),
    ("ECONOMY.md", 0x006d6e80),
    ("NATIONS.md", 0x006d6660),
    ("GROUPS.md", 0x00683730),
    ("GROUPS.md", 0x006ec170),
    ("GROUPS.md", 0x007137f0),
    ("GROUPS.md", 0x00713bb0),
    ("INPUT.md", 0x005930c0),
    ("MAPGEN.md", 0x00861960),
    // The sixty-seventh pass's one (DECISIONS 107 §3): `World::set_orig_coast`,
    // cited by MAPGEN §21 as the row item 3889's take left unentered, read
    // dead by the scan.
    ("MAPGEN.md", 0x006b1b80),
    ("MOVEMENT.md", 0x00a469f0),
    ("ORDERS.md", 0x00622ce0),
    ("ORDERS.md", 0x00683730),
    ("ORDERS.md", 0x006ec170),
    ("ORDERS.md", 0x0073e000),
    ("PATHFINDER.md", 0x00688310),
    ("ROADS.md", 0x006b4230),
    ("RUNS.md", 0x005930c0),
    ("RUNS.md", 0x00688310),
    ("RUNS.md", 0x006d6740),
    ("RUNS.md", 0x0092fc50),
    ("TECH.md", 0x0073c5e0),
    ("TRANSPORT.md", 0x0065cfd0),
    ("TRANSPORT.md", 0x006d5230),
    // Item 3909's one (`docs/AI.md` §393.2): `Army::find_waiting_unit`, ruled
    // `RESIDUE` with no reference in the image; ARMY §15's cite is struck
    // through to it.
    ("AI.md", 0x006fa090),
    ("ARMY.md", 0x006fa090),
];

/// The rows of `rondata::blind::RESIDUE` that say "no reference in the
/// executable", read from the source: `sim` takes no dependency on the
/// data crate, and the table is the list item 940's byte scan made
/// (`Pe::references`, re-scanned against the install by that crate's own
/// test). A row is `( 0x00aa_bbbb, "reason …", )` with the reason a string
/// literal that may continue over lines.
fn unreferenced_in_the_image() -> std::collections::BTreeMap<u32, String> {
    let path = docs().join("../crates/rondata/src/blind.rs");
    let text = std::fs::read_to_string(&path).expect("crates/rondata/src/blind.rs");
    let start = text
        .find("pub const RESIDUE")
        .expect("rondata::blind::RESIDUE");
    let end = text[start..].find("\n];").expect("RESIDUE's end") + start;
    let mut dead = std::collections::BTreeMap::new();
    for row in text[start..end].split("\n    (\n").skip(1) {
        let addr = row
            .trim_start()
            .strip_prefix("0x")
            .and_then(|r| r.split(',').next())
            .and_then(|h| u32::from_str_radix(&h.replace('_', ""), 16).ok())
            .expect("a RESIDUE row opens with its address");
        let reason: String = row
            .split('"')
            .nth(1)
            .expect("a RESIDUE row carries its reason")
            .split("\\\n")
            .map(str::trim_start)
            .collect();
        if reason.contains("no reference in the executable") {
            let name = reason.split(':').next().unwrap_or("").to_string();
            dead.insert(addr, name);
        }
    }
    dead
}

/// **A dead-listed function is cited only where pinned.** ~~The dead list is
/// read from `docs/EMULATOR.md` §4's own `name@00xxxxxx` citations~~ The
/// dead list is `rondata::blind::RESIDUE`'s "no reference" rows since the
/// seventeenth pass (parked 952): item 940's scan found twelve more than
/// §4's fifteen, and a guard reading §4's prose let a document cite any of
/// the twelve. §4's own enumeration is held to the table, so the two cannot
/// drift apart.
#[test]
fn a_dead_listed_address_is_cited_only_where_pinned() {
    let dead = unreferenced_in_the_image();
    assert_eq!(
        dead.len(),
        UNREFERENCED,
        "rondata::blind::RESIDUE has {} rows that say \"no reference in the executable\", \
         not {UNREFERENCED}; re-pin, and pin what cites the new ones",
        dead.len()
    );
    // The enumeration runs from "are dead." to "which is data."; the
    // sentence after it names the *live* inlined copies, which are not dead.
    let emu = read("EMULATOR.md");
    let start = emu
        .find("are dead.**")
        .expect("docs/EMULATOR.md §4's `**15 are dead.**` bullet");
    let end = emu[start..]
        .find("which is data")
        .expect("the dead list ends at `which is data`")
        + start;
    let strays: Vec<String> = cites(&emu[start..end])
        .into_iter()
        .filter(|(_, _, addr)| !dead.contains_key(addr) && !EMULATOR_ONLY.contains(addr))
        .map(|(_, name, addr)| format!("{name}@{addr:08x}"))
        .collect();
    assert!(
        strays.is_empty(),
        "docs/EMULATOR.md §4 calls these dead and rondata::blind::RESIDUE has no \
         \"no reference\" row for them: {strays:?}"
    );
    let mut found = Vec::new();
    let mut documents = 0;
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("entry").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        documents += name.ends_with(".md") as usize;
        // The census ranks the blind list, the dead among it: its citations
        // are the list itself, as §4's are.
        if !name.ends_with(".md")
            || matches!(
                name,
                "JOURNAL.md" | "EMULATOR.md" | "PARKED.md" | "CENSUS.md"
            )
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read");
        for (line, cited, addr) in cites(&text) {
            if dead.contains_key(&addr) {
                found.push((name.to_string(), addr, line, cited));
            }
        }
    }
    read_enough("docs/*.md", documents, SPECIFICATIONS_AT_LEAST);
    let mut new = Vec::new();
    for (name, addr, line, cited) in &found {
        if !DEAD_CITED.iter().any(|(n, a)| n == name && a == addr) {
            new.push(format!(
                "docs/{name}:{line}: `{cited}@{addr:08x}` has no reference in the executable \
                 (rondata::blind::RESIDUE) — the game never runs it; say what backs the claim, \
                 or pin the row in DEAD_CITED"
            ));
        }
    }
    let mut gone = Vec::new();
    for (name, addr) in DEAD_CITED {
        if !found.iter().any(|(n, a, _, _)| n == name && a == addr) {
            gone.push(format!(
                "docs/{name} no longer cites {addr:08x}; delete its DEAD_CITED row to bank it"
            ));
        }
    }
    assert!(
        new.is_empty() && gone.is_empty(),
        "{}\n{}",
        new.join("\n"),
        gone.join("\n")
    );
}

/// The short hex constants each specification names that no crate carries,
/// pinned by file (parked 356, ruled by the sixth pass 2026-09-19). A
/// document is written from the original and the code from the document,
/// and nothing checked the second step: `docs/COMBAT.md` carried the melee
/// reach `0xf6` for a month while every melee unit fought at `0x66`, and
/// `docs/CITIES.md` §3.6 named a cell flag `crates/sim` never wrote. The
/// count is the day's; a file may only shrink, and a file that grows names
/// a constant read but not built — build it, spell an offset `+0x..`, or
/// raise the pin on purpose with the reason beside it.
///
/// **Re-pinned 2026-09-25, the fifteenth pass (parked 802)**: the code
/// side is comment-blind now — a comment counts only for the `+0x..`
/// offset spelling — and accepts the decimal spelling of a value past a
/// byte. 72 → 104: the 35 that arrived are constants a comment alone
/// carried, and three (CITIES, TRANSPORT) were banked by the decimal, listed in `docs/audit/2026-09-25-fable-pass-15.md` and parked
/// as one ordinary item to build or to name.
///
/// **Re-pinned 2026-09-26, the sixteenth pass (parked 820)**: the decimal
/// spelling counts from `crates/sim` alone. Four landings of the tranche
/// had moved these pins on harness integers — a floor tuple, two pinned
/// widening rows, a standing count — with nothing built or unbuilt, and
/// measured whole the harness was banking **39** constants: 27 by
/// `rondata/src/diff` (pins and comparator tables) and 5 by the data layer
/// (`306`, `620`, `787`, `1023`, `7680`), none a mechanic carried. 100 →
/// 139; the arrivals are on the same ordinary item as 802's (809).
///
/// **Item 890 banked two**: ECONOMY 14 → 13 and PRODUCTION 10 → 9, the
/// Supercollider's `0x21d`, which `get_cost`'s space-race arm now carries
/// (`Sim::wonder_ramp_count`).
///
/// **Item 928 banked one**: ARMY 10 → 9, `0x55555555`, the neutral bias
/// `come_out`'s gather block passes `find_nearby_spot`, which `crate::cities::rally`
/// now carries.
/// **Item 947 moved one, and it is not a build**: GOLDEN 4 → 3, `11520`,
/// chapter thirty-two's P1 x, which the item's unit tests in `crate::air`
/// use as a fixture point.
///
/// **Re-pinned 2026-09-28, the eighteenth pass (parked 975)**: the decimal
/// spelling counts from the simulation's production code, never from a
/// `#[cfg(test)]` item or a file `lib.rs` mounts under one. Measured
/// whole, test fixtures were banking **17** constants across nine
/// documents — AI 4, TECH 3, CITIES, ECONOMY and GOLDEN 2 each, ATTRITION,
/// COSTS, ORDERS and PRODUCTION 1 each — none a mechanism carried. 135 →
/// 152; the arrivals are listed in `docs/audit/2026-09-28-fable-pass-18.md`
/// and parked with 802's and 820's.
/// **Item 1112 banked one**: CITIES 9 → 8, `0x20b`, `AIRDEFENSE`, which
/// `crate::air` carries beside `LOOKOUT`, `OBSERVATIONPOST`, `RADAR` and
/// `SAM` (the anti-air building's cycle, `docs/COMBAT.md` §84).
/// **Item 1115 banked one**: PATHFINDER 1 → 0, `0x8c`, `avoid_sea`, which
/// `crate::movement::roads`' shore surcharge now cites; the row is gone.
/// **Item 1147 raised two, and it is not a build**: AI 35 → 37 and ECONOMY
/// 15 → 17, `0x6da6` and `0x6dce`, the `rare` and `rare_conquest` bytes
/// `Leader::calc_pop_cap`'s listing tests for Peacocks (`006dc656`). They
/// are `LeaderData` field offsets, quoted as the listing prints them, and
/// this crate keeps the masks as `Ledger::rare`, not at an offset;
/// `economy::PEACOCKS` is the bit they carry.
///
/// **Item 1111 banked six, one each**: AI 37 → 36, COSTS, GOLDEN and
/// GROUPS 5 → 4, PRODUCTION 10 → 9, TECH 16 → 15 — the Militia line's and
/// the Citizen's `TypeIndex`es `crate::spells::cast` names (`docs/GOLDEN.md` §48).
///
/// **Item 1163 raised two, and it is not a build**: AI 36 → 38, `0x6da4`
/// and `0x6dcc`, the `rare` and `rare_conquest` bytes `get_cost`'s research
/// arm tests for Wine (`00664edd`), quoted as the listing prints them, as
/// item 1147's two were; `economy::WINE` is the bit they carry. **Item
/// 1189 banked them** (38 → 36): `economy::SPICE` quotes the same two
/// bytes for `Caravan::trade_value`'s Spice test, and is built.
///
/// **Item 1479 banked two** (AI 32 → 30): `0x261` and `0x263`, `CARPENTRY`
/// and `PAPERMILL`, are the French Carpentry block's range in
/// `rondata::load` (`docs/AI.md` §123).
///
/// **Item 3683 lowered one, and it is not a build**: ORDERS 7 → 6,
/// `0x481`, the chase move's `vector_dist` gate, read as built from the
/// decimal `1153` in piece 190's `pivot::NODES` row (`py: -1153`, the
/// `MARK4`'s turret) — 813's collision again, now in production code.
///
/// **Item 3690 lowered one, and it is not a build either**: ECONOMY 9 →
/// 8, `0x2bf` (Agriculture's tech index), read as built from the decimal
/// `703` in piece 167's `BAYS` row (`right: -703`, the Greyhound).
///
/// **The fifty-ninth pass closed the collision** (Loop 3687): the decimal
/// spelling is read from a named constant's own line and from nothing
/// else ([`named_constant_lines`]), and the pins rose by ten — seven of
/// them rows that had banked a constant by coincidence (`0x481`, `0x2bf`,
/// `0x2c1` a pivot row's `705`, `0x3001` a bay row's `12289`, `0x216f` a
/// bay row's `8559`, `0x3e70` a speed table's `15984`, `0x420` a
/// caravan's `1056`) and three honest inline spellings a later item may
/// name as constants to bank again (`0x2710` `ai_build.rs`'s `10000`,
/// `0x31f` `gaia.rs`'s `799`, `0x384` `target_score.rs`'s `900`).
///
/// **Item 3886 pinned MAPGEN at 4**: `0x1c0`, `0x801`, `0xe07` and `0xfc0`
/// are `TerrainOut::check_for_diagonal@008595f0`'s block and fill words and
/// the caller's 0x1c0 test (`docs/MAPGEN.md` §20, "The arm's body"), read
/// off a reading item that builds no arm; `tools/gamelog/plant.py` models
/// them, and a port of the transitions banks them — **banked by item
/// 4134** (`crates/client/src/patch.rs`, the checks), the row deleted.
///
/// **Item 4807 banked AI.md's `0x31f`** (14 → 13): `TECHBONUSES` row 115,
/// `REPUBLIC_3`, the bonus `rondata::rules_section::GOVERNMENT_BONUSES`
/// names and `bonuses` builds for the window's recording (`docs/RECGAME.md`
/// §16.2), equal on every finished recording on disk.
///
/// **`ids::name::ASKED` lowered two** (the pass of 2026-12-24). AI 10 → 9
/// is honest: `0x26a`, Institutional Research, ends the knowledge line of
/// `research_techs`. TECH 3 → 2 is not a build: `0x26d` there is the
/// government pair's `((t − 0x26f) ^ 1) + 0x26d`, read as built from Cold
/// Casting's index.
const UNBUILT: &[(&str, usize)] = &[
    ("AI.md", 9),
    ("ANIM.md", 2),
    ("ARMY.md", 5),
    ("ATTRITION.md", 1),
    ("CITIES.md", 3),
    ("COMBAT.md", 1),
    ("ECONOMY.md", 10),
    // Item 4594 banked one (GOLDEN 4 -> 3): `0x1e00`, `Build::process`'s
    // repair recruit's reach, is `cities::site_recruit::CITY_REPAIR_RANGE`.
    // Item 5674 banked one here and one in PRODUCTION (3 -> 2, 2 -> 1):
    // `0x1088`, an Airbase's `build_masks` with its repeat on, which
    // `a_hangar_s_word_keeps_0x8_with_its_repeat_off` pins.
    ("GOLDEN.md", 2),
    ("GOODY.md", 4),
    ("GROUPS.md", 2),
    // Item 4152 (a reader row): the spec writes the type indices, offsets,
    // the 64536 battle sentinel and a decrypt key its builders will need.
    // Item 4177 banked one (12 -> 11): the battle sentinel, built as
    // `leaders::rates::BATTLE_SENTINEL` (`0xfc18`). Item 5313 banked one
    // (10 -> 9): `+0x6c18`, the leader's `tech` bits, which
    // `Sim::university_cycle_weight` reads for `count_queue`'s mode 2.
    ("LEADERS.md", 8),
    ("MERCHANT.md", 2),
    ("ORDERS.md", 5),
    ("PRODUCTION.md", 1),
    ("ROADS.md", 1),
    ("SCOUT.md", 1),
    ("TECH.md", 2),
    ("TRANSPORT.md", 3),
];

/// Which documents the constant check reads: the specifications, not the
/// ledgers, runbooks, format notes or chronicles, whose hex is addresses,
/// record bytes and stories.
fn is_specification(name: &str) -> bool {
    name.ends_with(".md")
        && !matches!(
            name,
            "JOURNAL.md"
                | "QUEUE.md"
                | "PARKED.md"
                | "DECISIONS.md"
                | "RUNS.md"
                | "ORACLE.md"
                | "CENSUS.md"
                | "EMULATOR.md"
                | "FORMATS.md"
                | "DEBUG_VIEWER.md"
                | "RECGAME.md"
                | "COMMANDS.md"
                | "SYNC.md"
        )
}

/// Every `0x` constant of two to four hex digits in a line that is not an
/// address suffix (`@`, `+`, `-` before it) — the shape of a flag, a reach,
/// a mask or a tuning value, as the specifications write them.
fn short_constants(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    for (at, _) in text.match_indices("0x") {
        let before = if at == 0 { b' ' } else { b[at - 1] };
        if before.is_ascii_alphanumeric() || matches!(before, b'_' | b'@' | b'+' | b'-') {
            continue;
        }
        let hex: String = text[at + 2..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        let after = text[at + 2 + hex.len()..].chars().next().unwrap_or(' ');
        if (2..=4).contains(&hex.len()) && !(after.is_ascii_alphanumeric() || after == '_') {
            out.push(hex.to_lowercase());
        }
    }
    out
}

/// A source file less its comments, its strings and its `#[cfg(test)]`
/// items: what the simulation is built from, as `no_float` reads it.
fn production_code(raw: &str) -> String {
    crate::no_float::without_test_modules(&crate::no_float::code_only(raw))
}

/// The lines of `code` that open a named constant — `const`, `static`,
/// with or without `pub`/`pub(crate)` — and nothing else: the one place a
/// decimal spelling names the constant it is, where a table row's or an
/// expression's integer is a coordinate, a frame or a coincidence (Loop
/// 3687). A constant whose table spans lines keeps only its opening line.
fn named_constant_lines(code: &str) -> String {
    let mut out = String::new();
    for line in code.lines() {
        let t = line.trim_start();
        let t = t
            .strip_prefix("pub(crate) ")
            .or_else(|| t.strip_prefix("pub(super) "))
            .or_else(|| t.strip_prefix("pub "))
            .unwrap_or(t);
        if t.starts_with("const ") || t.starts_with("static ") {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The files the module tree mounts only under `#[cfg(test)]`, as paths
/// under `src`: read from `lib.rs` down through every nested `mod.rs` and
/// `#[path]` (`crate::no_float::module_tree`), so a test file a structure
/// landing moves into a directory stays a test file (item 4008; it read
/// `lib.rs`'s `#[cfg(test)]`-then-`mod x;` line pairs, by file name, and
/// missed the three `#[path]` mounts).
fn test_only_files(src: &std::path::Path) -> std::collections::BTreeSet<PathBuf> {
    crate::no_float::module_tree(src)
        .into_iter()
        .filter(|(_, test)| *test)
        .map(|(rel, _)| src.join(rel))
        .collect()
}

/// **A test's fixture banks no constant** (parked 975). Made to fail
/// first on the reading that took the decimal from every line of `sim`.
#[test]
fn the_decimal_spelling_is_read_from_production_code() {
    let file = "pub const REACH: i32 = 640;\nfn f() -> i32 { 3 } // 11520 in a comment\n\
                #[cfg(test)]\nmod tests {\n    #[test]\n    fn t() { let x = 11520; assert_eq!(x, 11520); }\n}\n\
                pub const AFTER: i32 = 4096;\n";
    let code = production_code(file);
    assert!(code.contains("640") && code.contains("4096"));
    assert!(
        !code.contains("11520"),
        "a fixture's number read as the simulation's: {code}"
    );
    let lib = "mod a;\n#[cfg(test)]\n#[path = \"harness_tests.rs\"]\nmod tests;\n\
               #[cfg(test)]\nmod no_float;\npub mod b;\nfn f() {}\n";
    let decls: Vec<(String, bool, Option<String>)> = crate::no_float::mod_decls(lib)
        .into_iter()
        .map(|d| (d.name, d.test, d.path))
        .collect();
    assert_eq!(
        decls,
        vec![
            ("a".to_string(), false, None),
            (
                "tests".to_string(),
                true,
                Some("harness_tests.rs".to_string())
            ),
            ("no_float".to_string(), true, None),
            ("b".to_string(), false, None),
        ]
    );
}

/// **A table row's integer banks no constant** (Loop 3687, the fifty-ninth
/// pass): `0x481` fell 7 → 6 on a pivot row's `-1153` and `0x2bf` 9 → 8 on
/// a bay row's `-703`, 813's collision now in production code. Made to
/// fail first on the reading that took the decimal from every production
/// line.
#[test]
fn the_decimal_spelling_is_read_from_a_named_constant_s_line() {
    let code = "pub const REACH: i32 = 640;\npub(crate) static MASK: u32 = 4096;\n\
                fn f(d: i32) -> bool { d > 1153 }\n\
                const NODES: &[(i32, i32)] = &[\n    (703, -1153),\n];\n";
    let consts = named_constant_lines(code);
    assert!(
        consts.contains("640") && consts.contains("4096"),
        "{consts}"
    );
    assert!(
        !consts.contains("1153") && !consts.contains("703"),
        "a row's or an expression's integer read as a named constant: {consts}"
    );
}

/// **A constant a specification names is in the code, or pinned as not.**
#[test]
fn a_constant_a_document_names_is_built_or_pinned() {
    let crates = docs().join("..").join("crates");
    let sim = crates.join("sim");
    let mut code = String::new();
    // The simulation's own source alone, for the decimal spelling: the
    // harness's numbers are frames, floors and counts, and four landings
    // of one tranche moved `UNBUILT` on them with nothing built or unbuilt
    // — 803's floor `(434, 438)` spelt `0x1b6`, 813's pinned rows `1206`
    // and `1153` spelt `0x4b6` and `0x481`, 824 undid both by closing the
    // chapter, 870 moved three files (parked 820, the sixteenth pass).
    //
    // **And never from a test** (parked 975, the eighteenth pass): item
    // 947's fixture put a plane at x `11520`, GOLDEN's `0x2d00` read as
    // built, and the pin fell 4 → 3 on a number no mechanism carries. The
    // decimal spelling is read from the simulation's production code —
    // `#[cfg(test)]` items and the files `lib.rs` mounts under one are out.
    let mut sim_code = String::new();
    let test_files = test_only_files(&sim.join("src"));
    // The sweep by its module, never its directory's name (Loop 4044):
    // the set's size is asserted where it is built.
    let sweep = crate::no_float::sweep_files();
    let in_sweep = |path: &std::path::Path| {
        path.strip_prefix(&sim)
            .is_ok_and(|rel| sweep.contains(&rel.to_string_lossy().replace('\\', "/")))
    };
    let mut stack = vec![crates];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("crates/") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs")
                // The sweep's tests (item 1619) run the original under the
                // emulator on chosen inputs: their literals are rows, not
                // a mechanic built (ten of them banked 12 constants).
                // Ratified by the twenty-seventh pass (parked 1624) as a
                // directory skip, not a `#[cfg(test)]` one: the hex
                // spelling is read from every test on purpose, because
                // the harness's pins are tests, and "or pinned" is them.
                // Read off the module tree since Loop 4044: a skip keyed on
                // the `sweep` component would read the module file as
                // production the day it left the directory, as 4032's did.
                && !in_sweep(&path)
            {
                // Code, and of a comment only the offset spelling (`+0x7c`,
                // `-0x10`) this guard's contract names: a bare `0x..` in
                // prose counted as building the constant (parked 802, the
                // fifteenth pass), and that path would bank one nobody
                // built. Stripping comments whole was measured first: it
                // raised the pin from 72 constants to ~260, because the
                // honest offset comments are most of what the pin holds.
                let mut file_code = String::new();
                for line in std::fs::read_to_string(&path).expect("read").lines() {
                    let (code_only, comment) = line.split_once("//").unwrap_or((line, ""));
                    file_code.push_str(&code_only.to_lowercase());
                    for word in comment.split(|c: char| {
                        !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_'))
                    }) {
                        if word.starts_with("+0x") || word.starts_with("-0x") {
                            file_code.push(' ');
                            file_code.push_str(&word[1..].to_lowercase());
                        }
                    }
                    file_code.push('\n');
                }
                let mounted_for_tests = test_files.contains(&path);
                if path.starts_with(&sim) && !mounted_for_tests {
                    let raw = std::fs::read_to_string(&path).expect("read");
                    sim_code.push_str(&named_constant_lines(&production_code(&raw)).to_lowercase());
                    sim_code.push('\n');
                }
                code.push_str(&file_code);
            }
        }
    }
    let built = |hex: &str| {
        let trimmed = hex.trim_start_matches('0');
        // The decimal spelling too, for a value past a byte: a type index
        // the document writes `0x1a1` is `417` in a table here, and the
        // hex forms alone read it as unbuilt. Below 0x100 the decimal is
        // any small number and is not accepted — and it is accepted from
        // `crates/sim` alone, never from the harness, whose integers are
        // frames and floors (parked 820) — **and from a named constant's
        // own line alone** (Loop 3687, the fifty-ninth pass): a table
        // row's integer banked `0x481` from a pivot row's `-1153` (3683)
        // and `0x2bf` from a bay row's `-703` (3690), 813's collision in
        // production code, so a decimal inside a row or an expression
        // builds nothing here.
        let decimal = u32::from_str_radix(hex, 16)
            .ok()
            .filter(|v| *v >= 0x100)
            .map(|v| v.to_string())
            .unwrap_or_default();
        // A whole token: neither byte beside it is a digit or an identifier.
        let whole = |hay: &str, f: &str| {
            f.len() > 2
                && hay.match_indices(f).any(|(i, _)| {
                    let next = hay.as_bytes().get(i + f.len()).copied().unwrap_or(b' ');
                    let prev = if i == 0 { b' ' } else { hay.as_bytes()[i - 1] };
                    !(next.is_ascii_alphanumeric() || next == b'_')
                        && !(prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'.')
                })
        };
        [
            format!("0x{hex}"),
            format!("0x{hex:0>4}"),
            format!("0x{trimmed}"),
        ]
        .iter()
        .any(|f| whole(&code, f))
            || whole(&sim_code, &decimal)
    };
    let mut per_file: Vec<(String, Vec<String>)> = Vec::new();
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("entry").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !is_specification(name) {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read");
        let mut missing: Vec<String> = short_constants(&text)
            .into_iter()
            .filter(|h| !built(h))
            .map(|h| format!("0x{h}"))
            .collect();
        missing.sort();
        missing.dedup();
        if !missing.is_empty() {
            per_file.push((name.to_string(), missing));
        }
    }
    per_file.sort();
    let mut failures = Vec::new();
    for (name, missing) in &per_file {
        let pin = UNBUILT
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, c)| *c)
            .unwrap_or(0);
        if missing.len() > pin {
            failures.push(format!(
                "docs/{name} names {} constants no crate carries, pinned at {pin}: {}",
                missing.len(),
                missing.join(" ")
            ));
        } else if missing.len() < pin {
            failures.push(format!(
                "docs/{name} is down to {} unbuilt constants from a pin of {pin}; lower the pin in UNBUILT to bank it",
                missing.len()
            ));
        }
    }
    for (name, pin) in UNBUILT {
        if *pin > 0 && !per_file.iter().any(|(n, _)| n == name) {
            failures.push(format!(
                "docs/{name} has no unbuilt constants; delete its UNBUILT row"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_section_over_the_ceiling_may_not_grow() {
    let mut failures = Vec::new();
    let mut seen = Vec::new();
    let mut documents = 0;
    for entry in std::fs::read_dir(docs()).expect("docs/") {
        let path = entry.expect("entry").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".md") || name == "JOURNAL.md" {
            continue;
        }
        documents += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        for (heading, size) in sections(&text) {
            let pin = OVER
                .iter()
                .find(|(n, h, _)| *n == name && *h == heading)
                .map(|&(_, _, pinned)| pinned);
            if pin.is_some() {
                seen.push((name.to_string(), heading.clone()));
            }
            let bound = pin.unwrap_or(SECTION_CEILING);
            let label = if heading.is_empty() {
                "the preamble".to_string()
            } else {
                format!("`## {heading}`")
            };
            if size > bound {
                failures.push(format!(
                    "docs/{name} {label}: {size} bytes, bound {bound} — split the section, or move its story to the journal"
                ));
            } else if let Some(pinned) = pin {
                if size <= SECTION_CEILING {
                    failures.push(format!(
                        "docs/{name} {label} is under the ceiling now ({size} ≤ {SECTION_CEILING}); delete its row from OVER"
                    ));
                } else if size < pinned {
                    // Fine — but say so, so the next session lowers the pin.
                    eprintln!("docs/{name} {label} shrank to {size}; lower its pin from {pinned}");
                }
            }
        }
    }
    read_enough("docs/*.md", documents, SPECIFICATIONS_AT_LEAST);
    for (name, heading, _) in OVER {
        if !seen.iter().any(|(n, h)| n == name && h == heading) {
            failures.push(format!(
                "docs/{name} has no `## {heading}` — the pinned section was renamed or removed; fix the row"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The rules track has a slot that is never empty (DECISIONS 41). The
/// handoff carries a `Golden:` line beside `Scoreboard:` and `Long
/// captures:` — `none pinned` with the takes-chain until the first chapter
/// pins, then `w<frame>` — so the golden record cannot fall out of the
/// handoff the way the second map's capture once fell out of the queue.
#[test]
fn the_handoff_carries_the_golden_line() {
    let q = read("QUEUE.md");
    let line = q
        .lines()
        .find(|l| l.starts_with("Golden:"))
        .expect("docs/QUEUE.md's handoff has no `Golden:` line; write `Golden: none pinned · <takes-chain>` or `Golden: w<frame> of <length> · …`");
    let rest = line.trim_start_matches("Golden:").trim();
    let pinned = rest.split_whitespace().any(|w| {
        w.strip_prefix('w')
            .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
    });
    // Three forms: before the first chapter pins, with an open word, and
    // with every pinned word closed (parked 638, the thirteenth pass —
    // the third form borrowed `none pinned` for an item, which reads as
    // the opposite of what it meant). `rondata::diff::floors` reads the
    // parts against the constants; this only asks that the slot is filled.
    assert!(
        pinned || rest.starts_with("none pinned") || rest.starts_with("every chapter closed"),
        "the `Golden:` line is {rest:?}; it says `none pinned`, names a word `w<frame>`, \
         or leads with `every chapter closed`. This asks only that the slot is filled: \
         the parts are read against the pinned words by \
         `rondata::diff::floors::tests::the_handoff_s_golden_line_is_the_pinned_word`, \
         which `tools/guard.sh` runs for the commander (Loop 2799)"
    );
}

/// `docs/DECISIONS.md` is a ledger nobody reads whole, and an amended entry
/// does not say so at its own heading; its index does (DECISIONS 41). Every
/// `## N.` entry has an index row `- N <status> — <title>`, and no row names
/// an entry that does not exist.
#[test]
fn every_decision_has_an_index_row() {
    let d = std::fs::read_to_string(docs().join("DECISIONS.md")).expect("docs/DECISIONS.md");
    let entries: Vec<u32> = d
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .filter_map(|h| h.split_once(". ").and_then(|(n, _)| n.parse().ok()))
        .collect();
    assert!(
        !entries.is_empty(),
        "docs/DECISIONS.md has no `## N.` entries"
    );
    let mut in_index = false;
    let mut rows = Vec::new();
    for l in d.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            in_index = h.starts_with("Index");
            continue;
        }
        if !in_index {
            continue;
        }
        if let Some(r) = l.strip_prefix("- ") {
            let (n, rest) = r.split_once(' ').unwrap_or((r, ""));
            let n: u32 = n
                .parse()
                .unwrap_or_else(|_| panic!("index row {l:?} does not start with an entry number"));
            let status = rest.split(" — ").next().unwrap_or("");
            let ok = status == "standing"
                || status == "amended in place"
                || status.starts_with("amended by ")
                || status.starts_with("extended by ")
                || status.starts_with("superseded by ");
            assert!(
                ok,
                "index row {l:?}: the status is {status:?}, not one of standing / amended in place / amended by N / extended by N / superseded by N"
            );
            rows.push(n);
        }
    }
    assert!(
        !rows.is_empty(),
        "docs/DECISIONS.md has no `## Index` section with `- N` rows"
    );
    let missing: Vec<u32> = entries
        .iter()
        .copied()
        .filter(|n| !rows.contains(n))
        .collect();
    let extra: Vec<u32> = rows
        .iter()
        .copied()
        .filter(|n| !entries.contains(n))
        .collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "docs/DECISIONS.md's index and its entries disagree: entries with no row {missing:?}, rows with no entry {extra:?}"
    );
}

/// **A script with a shebang under `tools/` is executable** (parked 756,
/// the fifteenth pass). `tools/gamelog/waitrun.sh` was committed `100644`,
/// so the invocation `CLAUDE.md` spells — the bare path — exited 126 at
/// once, and a backgrounded wait on a running capture reported "completed"
/// in seconds (parked 751); four workers found it and each wrote `zsh …`
/// in front. The mode bit is git's to keep and this is what keeps it: the
/// first run failed on seven scripts.
#[test]
fn every_shell_script_under_tools_is_executable() {
    use std::os::unix::fs::PermissionsExt;
    let tools = docs().join("..").join("tools");
    let mut stack = vec![tools];
    let mut bad = Vec::new();
    let mut scripts = 0;
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("tools/") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "sh") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if !text.starts_with("#!") {
                continue;
            }
            scripts += 1;
            let mode = std::fs::metadata(&path).expect("stat").permissions().mode();
            if mode & 0o111 == 0 {
                bad.push(path.display().to_string());
            }
        }
    }
    read_enough(
        "tools/**/*.sh with a shebang",
        scripts,
        TOOL_SCRIPTS_AT_LEAST,
    );
    bad.sort();
    assert!(
        bad.is_empty(),
        "scripts with a shebang and no execute bit (`chmod +x`, and git keeps it): {bad:#?}"
    );
}

/// **A journal carries no tool-call markup outside a fence** (parked 841,
/// the sixteenth pass): 837's arrived with two stray tags (`</content>`,
/// `</invoke>`) that no guard caught, and the commander removed them at
/// the merge. Inside a code fence anything goes; outside one, the
/// harness's own tag names are a transcript leaking into the record.
#[test]
fn a_journal_carries_no_tool_call_markup() {
    const TAGS: &[&str] = &[
        "<invoke",
        "</invoke>",
        "<parameter",
        "</parameter>",
        "<function_calls>",
        "</function_calls>",
        "<content>",
        "</content>",
        "<antml",
    ];
    let mut found = Vec::new();
    let mut journals = 0;
    for entry in std::fs::read_dir(docs().join("journal")).expect("docs/journal/") {
        let path = entry.expect("entry").path();
        if !path.extension().is_some_and(|e| e == "md") {
            continue;
        }
        journals += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        let mut fenced = false;
        for (i, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            if let Some(tag) = TAGS.iter().find(|t| line.contains(*t)) {
                let name = path.file_name().unwrap().to_string_lossy().to_string();
                found.push(format!("{name}:{}: {tag}", i + 1));
            }
        }
    }
    read_enough("docs/journal/*.md", journals, JOURNALS_AT_LEAST);
    assert!(
        found.is_empty(),
        "tool-call markup outside a fence in docs/journal/ — a transcript leaked into \
         the record; delete it:\n{}",
        found.join("\n")
    );
}

/// **A worker's journal quotes its lane gate** (the forty-third pass):
/// the frame's landing row asks for `Lane verdict:`, `Gate steps:` and
/// `Gate minutes:` in the journal (969, 3224), and in the forty-third
/// tranche the four Opus journals quoted them and none of the sixteen
/// Sonnet ones did — so the pass that was to read the lane gates' minutes
/// by step off the journals could read four. A rule that is only prose is
/// broken within the week; this is the row with teeth, from the first
/// item booked after that pass.
const JOURNAL_QUOTES_THE_GATE_FROM: u32 = 3265;

/// The first item whose lane journal quotes a verdict a gate prints (the
/// pass of 2026-11-25, DECISIONS 157 §4). The guard below is satisfied by
/// the two words anywhere, and item 4650's journal carried them in "The
/// gate has no `Lane verdict:` line for this branch": its lane's gate had
/// stopped at the guard step twice on the queue's own lines, the lane ran
/// its filters by hand and landed, and the booking gate went red on two
/// client pins no gate had run.
const JOURNAL_QUOTES_A_PRINTED_VERDICT_FROM: u32 = 4672;

/// What `tools/release_gate.py` prints as a lane's verdict (`LANE_GREEN`
/// and `lane_verdict`'s two sentences), and a builder's sentence, whose
/// gate is the booking gate.
const PRINTED_VERDICTS: [&str; 4] = [
    "Lane verdict: green, nothing red",
    "Lane verdict: red only on the commander's lines",
    "Lane verdict: red on the worker's own",
    "Lane verdict: none of its own (a builder runs no lane gate",
];

/// Whether a journal written on a lane's branch quotes a verdict a gate
/// printed. A journal that names no lane branch is not a lane's.
fn a_lane_s_journal_quotes_a_printed_verdict(text: &str) -> bool {
    !text.contains("worktree-att-") || PRINTED_VERDICTS.iter().any(|v| text.contains(v))
}

#[test]
fn a_sentence_that_says_there_is_no_verdict_is_not_a_quote() {
    let lane = "Worker lane, branch `worktree-att-4650`.\n";
    let none = "The gate has no `Lane verdict:` line for this branch.";
    assert!(!a_lane_s_journal_quotes_a_printed_verdict(&format!(
        "{lane}{none}"
    )));
    for verdict in PRINTED_VERDICTS {
        assert!(a_lane_s_journal_quotes_a_printed_verdict(&format!(
            "{lane}- {verdict} (1): x"
        )));
    }
    // A direct branch's journal names no lane and words its own line.
    assert!(a_lane_s_journal_quotes_a_printed_verdict(
        "Lane verdict: direct Codex branch, no lane gate"
    ));
    // Item 4650's own journal is the case, and it stands before the mark.
    let journal = docs().join("journal/2026-11-25-item-4650.md");
    let text = std::fs::read_to_string(journal).expect("item 4650's journal");
    assert!(!a_lane_s_journal_quotes_a_printed_verdict(&text));
}

#[test]
fn a_journal_quotes_its_lane_verdict_and_gate_minutes() {
    let mut silent = Vec::new();
    let mut quoting = 0;
    for entry in std::fs::read_dir(docs().join("journal")).expect("docs/journal/") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let Some((_, rest)) = name.split_once("-item-") else {
            continue;
        };
        let Some(item) = rest.strip_suffix(".md").and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        if item < JOURNAL_QUOTES_THE_GATE_FROM {
            continue;
        }
        quoting += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        let missing: Vec<&str> = ["Lane verdict:", "Gate minutes:"]
            .into_iter()
            .filter(|k| !text.contains(k))
            .collect();
        if !missing.is_empty() {
            silent.push(format!("{name}: no {}", missing.join(", no ")));
        }
        if item >= JOURNAL_QUOTES_A_PRINTED_VERDICT_FROM
            && !a_lane_s_journal_quotes_a_printed_verdict(&text)
        {
            silent.push(format!(
                "{name}: no verdict a gate printed (a gate that stops at the guard has run \
                 none of the lane's pins: `ccc update`, gate again; DECISIONS 157 §4)"
            ));
        }
    }
    // 575 journals from item 3265 on, 2026-11-09.
    read_enough("docs/journal/ from item 3265", quoting, 500);
    assert!(
        silent.is_empty(),
        "a worker's journal quotes its lane gate's `Lane verdict:` and `Gate minutes:` lines \
         (tools/brief/frame.md, landing; 969, 3224) — the pass reads the lane gates' minutes by \
         step off the journals, and in the forty-third tranche only the four Opus journals carried \
         them:\n{}",
        silent.join("\n")
    );
}

/// What a `SEAM` says when it cites the disk for an absence.
const SEAM_ABSENCES: &[&str] = &[
    "no capture",
    "no dump ",
    "no run ",
    "no trace ",
    "never captured",
    "never reached",
    "never entered",
    "never executed",
    "not on disk",
];

/// The `SEAM`s in one source text that claim an absence on the disk and
/// name no scan, as `(line, the seam's opening words)`. A comment block is
/// read whole and split on the word, so a block of several seams is
/// several. A seam names its scan with `scan:` and the command in
/// backticks.
fn unscanned_seams(text: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].trim_start().starts_with("//") {
            i += 1;
            continue;
        }
        let from = i;
        let mut block = String::new();
        while i < lines.len() && lines[i].trim_start().starts_with("//") {
            let l = lines[i].trim_start().trim_start_matches(['/', '!']).trim();
            block.push_str(l);
            block.push(' ');
            i += 1;
        }
        let mut rest = block.as_str();
        while let Some(at) = rest.find("SEAM") {
            let seam = &rest[at..];
            let end = seam[4..].find("SEAM").map_or(seam.len(), |e| e + 4);
            let one = &seam[..end];
            let low = one.to_lowercase();
            if SEAM_ABSENCES.iter().any(|a| low.contains(a)) && !low.contains("scan: `") {
                out.push((from + 1, one.chars().take(90).collect()));
            }
            rest = &seam[end..];
        }
    }
    out
}

/// `(file, citation)` — every citation of `crates/sim/src/` in the tree that
/// names nothing, on the day of the pin. **Exact, and it may only shrink.**
/// At item 4008 these were the twelve journals that cite sweeps item 3731
/// folded into `tools/emu/sweep_obj.py`'s row table: dated history, not
/// typos, and a journal is its worker's alone (`docs/COMMANDS.md`'s one
/// such citation, a specification's, was amended instead).
const CITATIONS_NAMING_NOTHING: &[(&str, &str)] = &[
    (
        "docs/journal/2026-10-14-item-2379.md",
        "crates/sim/src/sweep/command_manager_issue_*.rs",
    ),
    (
        "docs/journal/2026-10-14-item-2395.md",
        "crates/sim/src/sweep/command_manager_issue_{scramble,stop_spell,mp_log,cheat_view_all,spline,ping}.rs",
    ),
    (
        "docs/journal/2026-10-14-item-2464.md",
        "crates/sim/src/sweep/command_manager_issue_*.rs",
    ),
    (
        "docs/journal/2026-10-15-item-2469.md",
        "crates/sim/src/sweep/command_manager_issue_*.rs",
    ),
    (
        "docs/journal/2026-10-17-item-2953.md",
        "crates/sim/src/sweep/command_package_process_{clear_all,clear_tributes,demand_tribute,propose_attack,city_gather,transport,set_transport,patrol,attack_ground,eject_all}.rs",
    ),
    (
        "docs/journal/2026-10-17-item-2959.md",
        "crates/sim/src/sweep/command_package_process_{reject,come_out,cannon_time,begin,queue_up,form,gather_point,repair,garrison,gather}.rs",
    ),
    (
        "docs/journal/2026-10-17-item-2990.md",
        "crates/sim/src/sweep/command_package_process_{board_ship,siege_attack,swarm_around,attack,launch_patrol,flight,mp_log,build,move_near,chat_set}.rs",
    ),
    (
        "docs/journal/2026-10-17-item-3014.md",
        "crates/sim/src/sweep/command_package_process_{cheat_ai_speed_increase,ping,trade,cheat_init_unit,quit,speed_set,console_cmd,hotkey,turn_data}.rs",
    ),
    (
        "docs/journal/2026-10-17-item-3030.md",
        "crates/sim/src/sweep/command_package_process_rename_city.rs",
    ),
    (
        "docs/journal/2026-10-17-item-3058.md",
        "crates/sim/src/sweep/turn_control_end_cannon_time.rs",
    ),
    (
        "docs/journal/2026-10-20-item-3396.md",
        "crates/sim/src/sweep/command_manager_start.rs",
    ),
    (
        "docs/journal/2026-10-21-item-3403.md",
        "crates/sim/src/sweep/{command_package_process,command_package_process_default_arm}.rs",
    ),
];

/// **Every `crates/sim/src/…` path the tree cites names a file** (item
/// 4008, `docs/STRUCTURE.md` §5, move 1): `docs/` cites the simulation's
/// source by path about three thousand times, and the structure track
/// moves every one of those files. `tools/paths.py --check` lists each
/// citation that resolves to nothing — in `docs/`, `crates/` and
/// `CLAUDE.md`, globs and brace lists spelt out — and `tools/paths.py move
/// OLD NEW` is how a landing that moves a file takes its citations along.
/// Made to fail first in a scratch copy of the tree with `air.rs` renamed.
#[test]
fn every_cited_sim_path_names_a_file() {
    let root = docs().join("..");
    let out = std::process::Command::new("python3")
        .arg(root.join("tools/paths.py"))
        .arg("--check")
        .output()
        .expect("python3 runs tools/paths.py");
    let text = String::from_utf8_lossy(&out.stdout);
    let found: std::collections::BTreeSet<(String, String)> = text
        .lines()
        .filter_map(|l| {
            let (file, rest) = l.split_once(':')?;
            let (_, cite) = rest.split_once(": ")?;
            Some((file.to_string(), cite.to_string()))
        })
        .collect();
    assert!(
        out.status.success() || !found.is_empty(),
        "tools/paths.py --check failed without a citation: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let pinned: std::collections::BTreeSet<(String, String)> = CITATIONS_NAMING_NOTHING
        .iter()
        .map(|(f, c)| (f.to_string(), c.to_string()))
        .collect();
    let new: Vec<String> = text
        .lines()
        .filter(|l| {
            l.split_once(':')
                .and_then(|(f, r)| r.split_once(": ").map(|(_, c)| (f, c)))
                .is_some_and(|(f, c)| !pinned.contains(&(f.to_string(), c.to_string())))
        })
        .map(str::to_string)
        .collect();
    let mended: Vec<String> = pinned
        .difference(&found)
        .map(|(f, c)| format!("{f}: {c}"))
        .collect();
    assert!(
        new.is_empty(),
        "citations of crates/sim/src/ that name nothing — a moved file's \
         citations move with it (`python3 tools/paths.py move OLD NEW`):\n  {}",
        new.join("\n  ")
    );
    assert!(
        mended.is_empty(),
        "these resolve now or are gone; delete their CITATIONS_NAMING_NOTHING rows:\n  {}",
        mended.join("\n  ")
    );
}

/// `(file, seams)` — every `SEAM` that says no capture holds
/// its arm and names no scan that looked, on the day of the pin. **Exact,
/// and it may only fall**: a seam that gains its scan, or is built, lowers
/// its row. The forty-nine are parked as item 1135, to be scanned against
/// an archive that has grown a war and a second pair since most were
/// written.
const UNSCANNED_SEAMS: &[(&str, usize)] = &[
    ("crates/rondata/src/artdata.rs", 1),
    ("crates/rondata/src/golden.rs", 1),
    ("crates/rondata/src/input.rs", 1),
    ("crates/sim/src/ai/ai_census.rs", 1),
    ("crates/sim/src/air.rs", 1),
    ("crates/sim/src/spells/cast.rs", 1),
    ("crates/sim/src/movement/collide.rs", 1),
    ("crates/sim/src/combat/fight/acquire.rs", 1),
    ("crates/sim/src/combat/fight/attack_step.rs", 1),
    ("crates/sim/src/combat/fight/target_valid.rs", 1),
    ("crates/sim/src/groups/group/pool.rs", 2),
    ("crates/sim/src/cities/queue.rs", 1),
    ("crates/sim/src/orders/think.rs", 3),
    ("crates/sim/src/cities/rally.rs", 2),
];

/// **A `SEAM` that says "no capture has X" names the scan that found
/// none** (parked 1132, the nineteenth pass). `form.rs` called the object
/// number "not a quantity the simulation can reproduce" and `orders.rs`
/// said "no capture has a packed type"; both were read as reasons, neither
/// was checked against the disk once run404 existed, and one scan of every
/// `GUY` type for the flag would have named two mechanisms an item
/// earlier (item 1113). An absence is true of the archive on the day it
/// was looked for, and the archive grows at every landing: a seam that
/// carries `scan:` and its command can be run again by the next capture,
/// and one that does not is a standing instruction not to look.
///
/// Made to fail first on an empty pin, which listed the forty-nine.
#[test]
fn a_seam_that_cites_the_disk_names_its_scan() {
    let sample = "    // SEAM: the merchant arm, which no capture on\n    \
                  // disk reaches.\n    let x = 1;\n    \
                  /// SEAM: `has_general` doubles it; no capture has a general\n    \
                  /// (scan: `grep -lac GENERAL gamelog-run*.txt`, none of 303).\n    \
                  /// SEAM: the carrier arm, unread.\n";
    assert_eq!(
        unscanned_seams(sample),
        vec![(
            1,
            "SEAM: the merchant arm, which no capture on disk reaches. ".to_string()
        )]
    );
    fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let root = docs().join("../crates");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    read_enough("crates/**/*.rs", files.len(), CRATE_SOURCES_AT_LEAST);
    let mut per_file: Vec<(String, Vec<(usize, String)>)> = Vec::new();
    for path in &files {
        // The repository path, `crates/sim/src/…`, so `tools/paths.py`
        // rewrites a row when its file moves (item 4008).
        let name = format!(
            "crates/{}",
            path.strip_prefix(&root).unwrap_or(path).to_string_lossy()
        );
        // This file quotes the phrases it looks for.
        if name.ends_with("docs_guard.rs") {
            continue;
        }
        let found = unscanned_seams(&std::fs::read_to_string(path).expect("read"));
        if !found.is_empty() {
            per_file.push((name, found));
        }
    }
    let mut failures = Vec::new();
    for (name, found) in &per_file {
        let pin = UNSCANNED_SEAMS
            .iter()
            .find(|(n, _)| n == name)
            .map_or(0, |(_, c)| *c);
        if found.len() > pin {
            failures.push(format!(
                "{name} holds {} seams that cite the disk and name no scan, pinned at \
                 {pin} — write `scan: ` and the command in backticks, with what it found and \
                 over how many dumps:\n{}",
                found.len(),
                found
                    .iter()
                    .map(|(l, s)| format!("    {l}: {s}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        } else if found.len() < pin {
            failures.push(format!(
                "{name} is down to {} unscanned seams from a pin of {pin}; lower the \
                 pin in UNSCANNED_SEAMS to bank it",
                found.len()
            ));
        }
    }
    for (name, pin) in UNSCANNED_SEAMS {
        if *pin > 0 && !per_file.iter().any(|(n, _)| n == name) {
            failures.push(format!(
                "{name} has no unscanned seam; delete its UNSCANNED_SEAMS row"
            ));
        }
    }
    if !failures.is_empty() {
        eprintln!("the pin as measured, in source form:");
        for (name, found) in &per_file {
            eprintln!("    ({name:?}, {}),", found.len());
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **A track's stub pool holds two unassigned sections** (parked 1718 and
/// 1741, the twenty-ninth pass). A booking that appends the next stub at
/// a document's end lands it on the line after the stub a live lane is
/// rewriting, and git reads two adjacent hunks as one conflict: seven of
/// the twenty-ninth tranche's twenty-four merges backed out, three on
/// `docs/AI.md` alone, each a round trip for the lane. So the pool is
/// landed ahead — `## N. Reserved for the next item on the <track>
/// track` — and a booking assigns the lowest one by number in the
/// queue's own words, editing the document not at all; the lane renames
/// it. A refill lands when two remain, so it appends past two stubs no
/// lane holds. Failed first on 2026-10-13 with every stub assigned.
/// **`docs/RECGAME.md` joined on 2026-12-12** (DECISIONS 184 §5): the
/// rows' lanes each appended a section at its end, and three merges of
/// twenty conflicted there (items 5197, 5215 and 5217) with the numbers
/// reserved by message. Seen red on the file before its stubs landed.
/// **`docs/CLIENT_INPUT.md` joined on 2026-12-17** (DECISIONS 192 §3):
/// items 5307 and 5308 each appended a §41 at its end, 5308's merge
/// conflicted there, and so did 5309's on §43 against 5310's §44, the
/// numbers again reserved by message. Seen red on the file before its
/// stubs landed.
#[test]
fn a_track_s_stub_pool_holds_two_unassigned_sections() {
    for (name, track) in [
        ("AI.md", "AI"),
        ("GOLDEN.md", "rules"),
        ("RECGAME.md", "parity"),
        ("CLIENT_INPUT.md", "client"),
    ] {
        let text = read(name);
        let mark = format!("Reserved for the next item on the {track} track");
        let free: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("## ") && l.contains(&mark))
            .collect();
        assert!(
            free.len() >= 2,
            "docs/{name} holds {} unassigned stub(s), fewer than two; append `## N. {mark}` \
             sections past the last stub a live lane holds (parked 1741)",
            free.len()
        );
    }
}
