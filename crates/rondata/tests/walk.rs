//! The walker as a program. That this file stands is also what has `cargo test`
//! build `target/<profile>/walk`, whose rows the library's tests read.

use rondata::walk::{Ask, Stride};

/// **A game whose walk fails is its own red row and does not end the others**: two
/// asks of recordings that do not read, one thread, two rows and exit 0.
#[test]
fn a_game_that_fails_is_its_own_red_row() {
    let dir = std::env::temp_dir().join(format!("walk-5767-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("install")).expect("a directory");
    let mut line = std::process::Command::new(env!("CARGO_BIN_EXE_walk"));
    line.arg("--install").arg(dir.join("install"));
    line.arg("--out").arg(&dir);
    for name in ["a", "b"] {
        let rcx = dir.join(format!("{name}.rcx"));
        std::fs::write(&rcx, b"no recording").expect("a file");
        let ask = Ask {
            name: name.to_owned(),
            recording: rcx,
            take: None,
            last: None,
            to: None,
            stride: Stride::dense(),
            kinds: Vec::new(),
            also: Vec::new(),
        };
        let path = dir.join(format!("{name}.ask"));
        std::fs::write(&path, ask.text()).expect("an ask");
        line.arg(path);
    }
    let out = line.output().expect("the walker runs");
    let row = |name: &str| std::fs::read_to_string(dir.join(format!("{name}.row")));
    let rows = [row("a"), row("b")];
    std::fs::remove_dir_all(&dir).expect("removed");
    assert!(out.status.success(), "{out:?}");
    for row in rows {
        let row = row.expect("a row");
        let last = row.lines().last().expect("a last line");
        assert!(row.starts_with("walker "), "{row}");
        assert!(last.starts_with("red "), "{row}");
    }
}
