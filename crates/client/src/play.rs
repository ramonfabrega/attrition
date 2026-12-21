//! The play list's pin: `docs/PLAY.md`'s rows, of which a test holds some.
//!
//! The client's other lines count stills and bytes; this one counts what the
//! window does under a hand (`docs/PLAY.md` §1, `docs/DECISIONS.md` entry
//! 189 §4). A row is held when its test has been seen red on the fault the
//! row names, so the count moves only with a landing that says how.

#[cfg(test)]
pub mod keys;

/// `(held, rows)` of `docs/PLAY.md` §2, and the queue's `Play:` line.
pub const PLAY_ROWS: (usize, usize) = (30, 31);

/// One row of the table: its number, its state and the test that holds it.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub number: usize,
    pub held: bool,
    pub test: String,
}

/// The rows of a play list's text, in the table's order. A line is a row
/// when its first cell is `P<n>`; its last two cells are the state and the
/// test, the test in backticks. Anything else in a state cell is an error.
pub fn rows(text: &str) -> Result<Vec<Row>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // `| P1 | what | source | state | test |` splits into seven.
        if cells.len() != 7 || !cells[1].starts_with('P') {
            continue;
        }
        let Ok(number) = cells[1][1..].parse::<usize>() else {
            continue;
        };
        let held = match cells[4] {
            "held" => true,
            "open" => false,
            other => {
                return Err(format!(
                    "P{number}: state `{other}` is neither held nor open"
                ));
            }
        };
        let test = cells[5].trim_matches('`').to_string();
        if held && test.is_empty() {
            return Err(format!("P{number}: held, and names no test"));
        }
        if !held && !test.is_empty() {
            return Err(format!("P{number}: open, and names a test"));
        }
        out.push(Row { number, held, test });
    }
    for (i, row) in out.iter().enumerate() {
        if row.number != i + 1 {
            return Err(format!(
                "row {} is numbered P{}: rows are added to, never renumbered",
                i + 1,
                row.number
            ));
        }
    }
    Ok(out)
}

/// The queue's `Play:` line as `(held, rows)`.
pub fn queue_line(queue: &str) -> Option<(usize, usize)> {
    let line = queue.lines().find(|l| l.starts_with("Play: "))?;
    let mut words = line["Play: ".len()..].split_whitespace();
    let held = words.next()?.parse().ok()?;
    if words.next()? != "of" {
        return None;
    }
    Some((held, words.next()?.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Every `fn <name>(` in the client's sources and integration tests.
    fn declared(name: &str) -> bool {
        fn walk(dir: &Path, needle: &str) -> bool {
            std::fs::read_dir(dir).is_ok_and(|entries| {
                entries.flatten().any(|e| {
                    let path = e.path();
                    if path.is_dir() {
                        walk(&path, needle)
                    } else {
                        path.extension().is_some_and(|x| x == "rs")
                            && std::fs::read_to_string(&path).is_ok_and(|s| s.contains(needle))
                    }
                })
            })
        }
        // `src` and `tests`: P29's test starts the built bundle, so it is
        // an integration test, the binary's path its own (item 5463).
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        ["src", "tests"]
            .iter()
            .any(|d| walk(&crate_dir.join(d), &format!("fn {name}(")))
    }

    /// **The play list is as pinned**: `docs/PLAY.md`'s table and the pin
    /// say one count, and every held row names a test the crate declares.
    /// The queue's line is [`the_handoff_s_play_line_is_the_pin`].
    #[test]
    fn the_play_list_is_as_pinned() {
        let text = std::fs::read_to_string(repo().join("docs/PLAY.md")).expect("docs/PLAY.md");
        let rows = rows(&text).expect("the table parses");
        let held = rows.iter().filter(|r| r.held).count();
        assert_eq!(
            (held, rows.len()),
            PLAY_ROWS,
            "docs/PLAY.md against play::PLAY_ROWS"
        );
        for row in rows.iter().filter(|r| r.held) {
            assert!(
                declared(&row.test),
                "P{} is held by `{}`, which no file under crates/client/src or tests declares",
                row.number,
                row.test
            );
        }
    }

    /// **The queue's `Play:` line is the pin**: the driver's half of the
    /// count, split from [`the_play_list_is_as_pinned`] (the worker's) so a
    /// lane that holds a row gates green on its own lines and leaves this
    /// one to the booking (item 5463; item 5312's For the Loop).
    #[test]
    fn the_handoff_s_play_line_is_the_pin() {
        let queue = std::fs::read_to_string(repo().join("docs/QUEUE.md")).expect("docs/QUEUE.md");
        assert_eq!(
            queue_line(&queue),
            Some(PLAY_ROWS),
            "the queue's `Play:` line against play::PLAY_ROWS"
        );
    }

    /// P21's cell: the `K of M answered` its row of the table states.
    fn keys_cell(text: &str) -> Option<(usize, usize)> {
        let row = text.lines().find(|l| l.starts_with("| P21 |"))?;
        let head = row.split(" answered").next()?;
        let mut words = head.split_whitespace().rev();
        let m = words.next()?.parse().ok()?;
        (words.next()? == "of").then_some(())?;
        Some((words.next()?.parse().ok()?, m))
    }

    /// **P21's cell is the pin** (the pass of 2026-12-18, second; DECISIONS
    /// 198 §5): `docs/PLAY.md` states the keys answered, and four landings
    /// moved [`keys::ORIGINAL_KEYS`] from 185 to 269 with the cell left at
    /// 185, each journal saying the driver moves it.
    #[test]
    fn the_play_list_s_keys_cell_is_the_pin() {
        let text = std::fs::read_to_string(repo().join("docs/PLAY.md")).expect("docs/PLAY.md");
        assert_eq!(
            keys_cell(&text),
            Some(super::keys::ORIGINAL_KEYS),
            "docs/PLAY.md's P21 cell against play::keys::ORIGINAL_KEYS"
        );
        assert_eq!(
            keys_cell("| P21 | The keys: 7 of 9 answered (`t`); more | O | open | |"),
            Some((7, 9))
        );
        assert_eq!(keys_cell("| P21 | The keys answered | O | open | |"), None);
    }

    /// The reader refuses what the rule refuses: a held row with no test, an
    /// open row with one, a state that is neither, and a renumbered table.
    #[test]
    fn a_row_out_of_the_rule_is_named() {
        let ok = "| P1 | a | R1 | held | `t` |\n| P2 | b | N | open | |\n";
        assert_eq!(
            rows(ok).unwrap(),
            [
                Row {
                    number: 1,
                    held: true,
                    test: "t".into()
                },
                Row {
                    number: 2,
                    held: false,
                    test: String::new()
                },
            ]
        );
        assert!(
            rows("| P1 | a | R1 | held | |\n")
                .unwrap_err()
                .contains("names no test")
        );
        assert!(
            rows("| P1 | a | R1 | open | `t` |\n")
                .unwrap_err()
                .contains("names a test")
        );
        assert!(
            rows("| P1 | a | R1 | done | `t` |\n")
                .unwrap_err()
                .contains("neither")
        );
        assert!(
            rows("| P2 | a | R1 | open | |\n")
                .unwrap_err()
                .contains("never renumbered")
        );
        assert!(!declared("no_such_test_in_the_client_crate_at_all"));
        assert_eq!(
            queue_line("Hud: x\nPlay: 3 of 26 rows held by a test\n"),
            Some((3, 26))
        );
        assert_eq!(queue_line("Play: three of 26\n"), None);
    }
}

#[cfg(test)]
mod fidelity;
