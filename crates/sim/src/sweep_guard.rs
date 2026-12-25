//! A sweep's own writes, each beside the port's function that makes it.
//!
//! An emulated sweep (`sweep.rs`) compares byte windows: the original's,
//! after the emulator ran it, and ours, after the sweep's closure ran the
//! port. The closure lays the port's answer back into the windows, so every
//! write it makes is the sweep's code standing on our side of the
//! comparison, and nothing said whether the port makes the same one. Item
//! 5628 found the cost: `action_eject_all`'s closure wrote the group's
//! `form` itself, 1,500 rows were green, and the port never wrote it.
//!
//! So a write to a window is annotated, on its line or just above it:
//!
//! ```text
//! // port: SimGate::set_target: +0x30 +0x34
//! // port: order::new_move_order, order::fill_move_order: +0x4 +0x8 -- why
//! // port: none: +0xdc -- why the port has no such write
//! // port: stub: +0x28 -- the emulated stub's write, laid on our side too
//! ```
//!
//! The offsets are the ones the *run* of adjoining writes under the comment
//! makes, so a write added to an annotated run is red until its own port
//! function is read. A named function is `Type::name` (an `impl` of `Type`)
//! or `module::name` (a file of that name), outside `sweep/` and the tests,
//! and **its body is not empty**: a view's method the port answers with `{}`
//! holds nothing (`SimAttack::mark_build` is one). A write nobody has
//! matched is a row of [`UNREAD`].
//!
//! What this cannot see: whether the named function makes *that* write (a
//! person read it once, and a later edit of the port is not re-read); an
//! answer the view computes, or a log line it pushes, where the port
//! computes another; an offset read under a name the port answers with
//! another field (item 5629), which `tools/sweep_standins.py` lists; the
//! standalone sweeps under `crates/sim/tests/sweep/`.
//!
//! `tools/sweep_standins.py` holds the same scanner in Python, and
//! `tools/test_sweep_standins.py` holds the two to one [`UNREAD`].

use crate::no_float::{code_only, source_files};

/// The runs nobody has matched to a write of the port: `(file, the run's
/// offsets, how many such runs, what is known)`. It may only shrink: a row whose run is gone or
/// annotated is red. Each is a finding for a person, not a pass.
const UNREAD: &[(&str, &str, usize, &str)] = &[
    (
        "ammo_do_damage.rs",
        "+at",
        1,
        "a counter a player at `c4+0x7fc`, under a semaphore bit; no writer of ours found",
    ),
    (
        "ammo_do_damage.rs",
        "+0x48 +0x4c",
        1,
        "the splash walk writes each object to the round's pair; `Sim::land` does not",
    ),
    (
        "army_do_transporting.rs",
        "+0x34 +0x20 +0x30",
        1,
        "`TransSim::target_city` sets the target and not the army's `city` (`+0x20`)",
    ),
    (
        "coll_block_set.rs",
        "+0x8",
        1,
        "a clear of a clean block writes state 2; `CollGrid::blocks` is a bool",
    ),
    (
        "group_action_attack.rs",
        "+0x60 +0x7c +0x81",
        1,
        "`SimAttack::mark_build` is empty; `Sim::order_building_attack` has no caller",
    ),
    (
        "group_action_attack.rs",
        "+0xc +0x8 +0x10 +0x3c",
        1,
        "`SimAttack::strafe_retarget` is empty; `group_action_flight` re-points a strafe",
    ),
    (
        "group_action_attack_spy.rs",
        "+0x60 +0x7c +0x81",
        1,
        "as `group_action_attack.rs`",
    ),
    (
        "group_action_attack_spy.rs",
        "+0xc +0x8 +0x10 +0x3c",
        1,
        "as `group_action_attack.rs`",
    ),
    (
        "group_target_opportunity.rs",
        "+0x38",
        3,
        "three arms copy the original's own answer (`after_m`): skipped rows, held by nothing",
    ),
    (
        "objects_data_find_building_at.rs",
        "+0x200",
        2,
        "`find_who`, and the walk that writes it, are the sweep's own",
    ),
    (
        "objects_find_collision.rs",
        "+0x200 +0x1fc",
        1,
        "`find_who` and `find_dist` reset; whether a later reader sees them is not read",
    ),
    (
        "objects_find_ordered_collision.rs",
        "+0x200 +0x1fc",
        1,
        "as `objects_find_collision.rs`",
    ),
    (
        "spell_type_cast_ambush.rs",
        "+at +at+4 +at+8 +0x8",
        1,
        "`SimAmbush::push_active_spell` drops the entry's `start` (`+4`)",
    ),
    (
        "spell_type_cast_march.rs",
        "+at +at+4 +at+8 +0x8",
        1,
        "`Sim::cast_march` holds no `start` (`+4`)",
    ),
    (
        "unit_add_air_attack_ground_order.rs",
        "+0x68 +0xc0",
        1,
        "the path is emptied; the `0x4000000` clear is a SEAM, though `explore_queued` is that bit",
    ),
    (
        "unit_add_air_patrol_order.rs",
        "+0x68 +0xc0",
        1,
        "as `unit_add_air_attack_ground_order.rs`",
    ),
    (
        "unit_add_strafe_order.rs",
        "+0x68 +0xc0",
        1,
        "as `unit_add_air_attack_ground_order.rs`",
    ),
    (
        "unit_explore_goody.rs",
        "+0x2c",
        1,
        "the `-3` repair of the cell's chain is the sweep's own",
    ),
    (
        "unit_explore_goody.rs",
        "+cell+8 +cell+10",
        1,
        "the `-3` repair of the cell's chain is the sweep's own",
    ),
];

/// Indexed names of a sweep that are no window. `sweep_standins.py` holds
/// the same list.
const NOT_WINDOWS: &[&str] = &[
    "log", "lg", "tok", "turn", "n", "cur", "held", "heights", "out",
];

/// One write: its span in the text and its offset as the annotations spell it.
struct Write {
    start: usize,
    end: usize,
    off: String,
}

fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The index of the bracket that closes the one at `at`.
fn closing(code: &[u8], at: usize) -> usize {
    let (open, close) = match code[at] {
        b'(' => (b'(', b')'),
        b'[' => (b'[', b']'),
        _ => (b'{', b'}'),
    };
    let mut depth = 0;
    for (i, &c) in code.iter().enumerate().skip(at) {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
    }
    code.len() - 1
}

fn args(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0, 0);
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out.retain(|a| !a.trim().is_empty());
    out
}

/// A literal in hex, a range by its start, anything else as the sweep's own
/// words without spaces or casts.
fn offset(expr: &str) -> String {
    let expr = expr.split("..").next().unwrap_or("").trim();
    let mut words = expr.split_whitespace();
    let mut said = String::new();
    while let Some(w) = words.next() {
        if w == "as" {
            // The cast's type, and whatever is written against it.
            let ty = words.next().unwrap_or("");
            said.push_str(ty.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_'));
        } else {
            said.push_str(w);
        }
    }
    let digits = said.trim_end_matches("usize").replace('_', "");
    let lit = match digits.strip_prefix("0x") {
        Some(h) => u64::from_str_radix(h, 16).ok(),
        None if digits.is_empty() => Some(0),
        None => digits.parse().ok(),
    };
    lit.map_or(format!("+{said}"), |v| format!("+{v:#x}"))
}

/// Whether an indexed place is a byte window: its root is no known other
/// thing, and no field of a port's struct is on its path.
fn window(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('.').collect();
    if parts[0] == "self" || (parts[0] == "w" && parts.len() > 1 && "pcm".contains(parts[1])) {
        parts.remove(0);
    }
    parts.len() == 1
        && !NOT_WINDOWS.contains(&parts[0])
        && parts[0].bytes().any(|c| c.is_ascii_lowercase())
}

fn is_writer(name: &str) -> bool {
    name == "wr"
        || matches!(name, "w8" | "w16" | "w32" | "w64")
        || name
            .strip_prefix("wr")
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()))
}

/// Every write to a window in `code` (comments and strings blanked), in
/// order: a `wr…(window, offset, value)`, a view's own `self.w32(address,
/// value)`, an indexed place assigned, or a slice filled or copied into.
fn writes(code: &str) -> Vec<Write> {
    let b = code.as_bytes();
    let blank = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !(b[i].is_ascii_alphabetic() || b[i] == b'_')
            || (i > 0 && (word(b[i - 1]) || b[i - 1] == b'.'))
        {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len()
            && (word(b[i]) || (b[i] == b'.' && b.get(i + 1).is_some_and(|&c| c != b'.')))
        {
            i += 1;
        }
        let path = &code[start..i];
        let name = path.strip_prefix("self.").unwrap_or(path);
        // The writers' own bodies are not writes of a sweep's.
        let before = code[..start].trim_end();
        let helper = is_writer(path)
            && (before.ends_with("fn") || (before.ends_with("let") && !path.starts_with("w8")));
        if helper {
            i = closing(b, i + code[i..].find('{').unwrap_or(0)) + 1;
            continue;
        }
        if is_writer(name) && b.get(i) == Some(&b'(') {
            let end = closing(b, i);
            let a = args(&code[i + 1..end]);
            let off = match (path != name, a.len()) {
                (true, 2) => Some(a[0]),
                (_, n) if n >= 3 => Some(a[1]),
                _ => None,
            };
            if let Some(off) = off {
                let off = offset(off);
                out.push(Write { start, end, off });
            }
            i += 1;
            continue;
        }
        // `f.copy_from_slice(`: the whole of a slice.
        for m in [".copy_from_slice", ".fill"] {
            if let Some(place) = path.strip_suffix(m)
                && b.get(i) == Some(&b'(')
                && window(place)
            {
                let (end, off) = (closing(b, i), "+0x0".into());
                out.push(Write { start, end, off });
            }
        }
        // An indexed place: `p[k][4..6]`, `self.win(w)[o]`.
        let mut j = i;
        if b.get(j) == Some(&b'(') {
            j = closing(b, j) + 1;
        }
        let mut last = None;
        while b.get(j) == Some(&b'[') {
            let end = closing(b, j);
            last = Some((j + 1, end));
            j = end + 1;
        }
        let Some((from, to)) = last.filter(|_| window(path)) else {
            continue;
        };
        let off = offset(&code[from..to]);
        let at = blank(j);
        let rest = &code[at..];
        if let Some(m) = [".copy_from_slice(", ".fill("]
            .iter()
            .find(|m| rest.starts_with(**m))
        {
            let end = closing(b, at + m.len() - 1);
            out.push(Write { start, end, off });
            i = at + m.len();
            continue;
        }
        let op = ["<<", ">>", "+", "-", "|", "&", "^", "*"]
            .iter()
            .find(|o| rest.starts_with(**o))
            .map_or(0, |o| o.len());
        let eq = &rest[op..];
        let value = eq.get(1..).unwrap_or("").trim_start();
        if eq.starts_with('=')
            && !eq.starts_with("==")
            && !eq.starts_with("=>")
            // A string is blanked to nothing by `code_only`.
            && ![";", "format!", "Some("]
                .iter()
                .any(|s| value.starts_with(s))
        {
            let end = at + rest.find(';').unwrap_or(0);
            out.push(Write { start, end, off });
            i = at + op + 1;
        }
    }
    out
}

/// The writes, adjoining ones together: a run is what a comment annotates.
fn runs(code: &str) -> Vec<Vec<Write>> {
    let mut out: Vec<Vec<Write>> = Vec::new();
    for w in writes(code) {
        let joins = out.last().and_then(|r| r.last()).is_some_and(|p| {
            code.get(p.end + 1..w.start)
                .is_some_and(|s| s.chars().all(|c| c.is_whitespace() || ";)".contains(c)))
        });
        if joins {
            out.last_mut().expect("a run").push(w);
        } else {
            out.push(vec![w]);
        }
    }
    out
}

/// A run's offsets, each once, as an annotation lists them.
fn offsets(run: &[Write]) -> String {
    let mut said: Vec<&str> = Vec::new();
    for w in run {
        if !said.contains(&w.off.as_str()) {
            said.push(&w.off);
        }
    }
    said.join(" ")
}

/// A `// port:` comment: who, the offsets, and why.
#[derive(Debug, PartialEq)]
struct Note {
    who: Vec<String>,
    offsets: String,
    why: String,
}

fn note(text: &str) -> Option<Note> {
    let rest = &text[text.find("port: ")? + 6..];
    let (head, why) = rest.split_once(" -- ").unwrap_or((rest, ""));
    let (who, offs) = head.split_once(": +")?;
    let who: Vec<String> = who.split(", ").map(str::to_string).collect();
    let plain = |w: &String| !w.is_empty() && w.bytes().all(|c| word(c) || c == b':');
    let offsets = format!("+{}", offs.trim_end());
    (who.iter().all(plain) && offsets.split(' ').all(|o| o.starts_with('+'))).then(|| Note {
        who,
        offsets,
        why: why.trim().to_string(),
    })
}

/// The note on the run's first line, or in the comment block just above it.
fn note_of(text: &str, at: usize) -> Option<Note> {
    let line = text[..at].matches('\n').count();
    let raw: Vec<&str> = text.split('\n').collect();
    if let Some((_, tail)) = raw[line].split_once("// port: ") {
        return note(&format!("port: {tail}"));
    }
    let mut block: Vec<&str> = raw[..line]
        .iter()
        .rev()
        .map(|l| l.trim())
        .take_while(|l| l.starts_with("//"))
        .map(|l| l.trim_start_matches('/').trim())
        .collect();
    block.reverse();
    note(&block.join(" "))
}

/// Whether `code` defines `fn name` with a body that is not empty, in
/// `code[from..to]`.
fn defines(code: &str, name: &str, from: usize, to: usize) -> bool {
    let sign = format!("fn {name}");
    code[from..to].match_indices(&sign).any(|(k, _)| {
        let after = from + k + sign.len();
        if code.as_bytes().get(after).is_some_and(|&c| word(c)) {
            return false;
        }
        // Its body, past a `;` inside an array type; a `;` first is a
        // trait's own line.
        let mut depth = 0;
        for (i, c) in code[after..to].char_indices() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                ';' if depth == 0 => return false,
                '{' if depth == 0 => {
                    let open = after + i;
                    return !code[open + 1..closing(code.as_bytes(), open)]
                        .trim()
                        .is_empty();
                }
                _ => {}
            }
        }
        false
    })
}

/// Whether the port has `owner::name`: a method in an `impl` of a type, or
/// a function of a file of that name.
fn port_has(port: &[(String, String)], path: &str) -> bool {
    let Some((owner, name)) = path.rsplit_once("::") else {
        return false;
    };
    if owner.bytes().next().is_some_and(|c| c.is_ascii_lowercase()) {
        return port.iter().any(|(rel, code)| {
            rel.rsplit('/').next() == Some(&format!("{owner}.rs"))
                && defines(code, name, 0, code.len())
        });
    }
    port.iter().any(|(_, code)| {
        code.match_indices("impl").any(|(k, _)| {
            let line = code[..k].rfind('\n').map_or(0, |n| n + 1);
            let Some(open) = code[k..].find('{').map(|n| k + n) else {
                return false;
            };
            let head = &code[k..open];
            let ty = head.rsplit_once(" for ").map_or(head, |(_, t)| t);
            code[line..k].trim().is_empty()
                && ty
                    .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .any(|w| w == owner)
                && defines(code, name, open, closing(code.as_bytes(), open))
        })
    })
}

/// What is wrong with one sweep file's writes, and its unannotated runs as
/// `(line, offsets)`.
fn check(text: &str, port: &[(String, String)]) -> (usize, Vec<String>, Vec<(usize, String)>) {
    let code = code_only(text);
    let (mut wrong, mut bare) = (Vec::new(), Vec::new());
    let all = runs(&code);
    for run in &all {
        let line = text[..run[0].start].matches('\n').count() + 1;
        let made = offsets(run);
        let Some(n) = note_of(text, run[0].start) else {
            bare.push((line, made));
            continue;
        };
        if n.offsets != made {
            wrong.push(format!(
                "{line}: the run writes {made} and its note says {}",
                n.offsets
            ));
        }
        for w in &n.who {
            if w == "none" || w == "stub" {
                if n.why.is_empty() {
                    wrong.push(format!("{line}: `{w}` says no reason after ` -- `"));
                }
            } else if !port_has(port, w) {
                wrong.push(format!(
                    "{line}: `{w}` is no function of the port with a body"
                ));
            }
        }
    }
    (all.len(), wrong, bare)
}

/// The port's own code: every file that is neither a test nor a sweep.
fn port() -> Vec<(String, String)> {
    source_files()
        .into_iter()
        .filter(|(rel, test, _)| !test && !rel.starts_with("sweep"))
        .map(|(rel, _, text)| (rel, code_only(&text)))
        .collect()
}

#[test]
fn a_sweeps_own_write_names_the_ports() {
    let port = port();
    let (mut read, mut wrong) = (0, Vec::new());
    let mut met = vec![0; UNREAD.len()];
    for (rel, _, text) in source_files() {
        let Some(file) = rel.strip_prefix("sweep/").filter(|f| *f != "support.rs") else {
            continue;
        };
        let (n, bad, bare) = check(&text, &port);
        read += n;
        wrong.extend(bad.into_iter().map(|b| format!("sweep/{file}:{b}")));
        for (line, made) in bare {
            match UNREAD
                .iter()
                .position(|(f, o, _, _)| *f == file && *o == made)
            {
                Some(k) => met[k] += 1,
                None => wrong.push(format!(
                    "sweep/{file}:{line}: writes {made} on our side of the comparison and no \
                     `// port: Type::name: {made}` says which function of the port makes it"
                )),
            }
        }
    }
    for (k, (file, offs, times, _)) in UNREAD.iter().enumerate() {
        if met[k] != *times {
            wrong.push(format!(
                "UNREAD says {times} unannotated run(s) of {offs} in `{file}`, and {} stand",
                met[k]
            ));
        }
    }
    // 185 runs on 2026-12-24; a renamed directory would read none.
    assert!(read >= 165, "only {read} runs of writes read under sweep/");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The guard fails on what it is for, on made text.
#[test]
fn a_made_sweep_is_red_where_it_should_be() {
    let port = vec![(
        "groups/view.rs".to_string(),
        "impl Asks for SimAsks<'_> {\n fn hold(&mut self) { self.x = 1; }\n fn idle(&mut self) {}\n}\n\
         fn step(a: [u8; 2]) -> u8 { a[0] }\n"
            .to_string(),
    )];
    let at = |text: &str| {
        let (n, wrong, bare) = check(text, &port);
        (n, wrong.len(), bare)
    };
    // Item 5628's own: a write no comment names.
    assert_eq!(
        at("if own {\n    wr(m, 0x10, -1);\n}"),
        (1, 0, vec![(2, "+0x10".to_string())])
    );
    let ok =
        "// port: SimAsks::hold: +0x10 +0x14\nwr(m, 0x10, -1);\nm[0x14..0x18].copy_from_slice(&v);";
    assert_eq!(at(ok), (1, 0, vec![]));
    assert_eq!(
        at(&ok.replace("SimAsks::hold", "view::step")),
        (1, 0, vec![])
    );
    // A method that is not there, and one the port answers with `{}`.
    assert_eq!(at(&ok.replace("::hold", "::gone")), (1, 1, vec![]));
    assert_eq!(at(&ok.replace("::hold", "::idle")), (1, 1, vec![]));
    // A write added under a note that does not list it.
    assert_eq!(at(&format!("{ok}\nm[0x20] |= 4;")), (1, 1, vec![]));
    // No reason given.
    assert_eq!(at(&ok.replace("SimAsks::hold", "none")), (1, 1, vec![]));
    let why = ok
        .replace("SimAsks::hold", "stub")
        .replace("+0x14\n", "+0x14 -- why\n");
    assert_eq!(at(&why), (1, 0, vec![]));
    // What is no write of a window: a log, a port's field, a comparison, the
    // helper itself.
    let none = "self.log[k] = v; w.good[1] = 2; a.b[2] = 3; if m[4] == 5 {} \
                fn wr(m: &mut [u8], o: usize, v: i32) { m[o..o + 4].copy_from_slice(&v); }";
    assert_eq!(at(none), (0, 0, vec![]));
    let casts = "wr(&mut p[1], 8 * n as usize + 4, x); self.w32(node + 4, 0);";
    assert_eq!(at(casts).2, vec![(1, "+8*n+4 +node+4".to_string())]);
}
