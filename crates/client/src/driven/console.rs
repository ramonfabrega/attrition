//! **F42: the console window's own keys** (item 5467,
//! `docs/CLIENT_INPUT.md` §102). `tools/recomp/console_keys.py` types each
//! row's keys into the original's `ConsoleWin` on run1164's packet, every
//! arm of `ConsoleWin::on_key_click@007d5fb0` run (the string pool's
//! `malloc`, the clipboard and `parse_cmd` included), and reads the entry
//! line and `Window::key_capture` after. Ours stands each row on the `~`
//! console's line.
use super::*;

/// The run's rows (`~/ron-data/console-keys/run1164.tsv`): the row, its keys
/// (a `+` joins a held modifier to its key), and the console's entry line
/// after, `None` where the capture is released. `history_cap` is
/// [`history_cap`]'s.
const ORIGINAL_CONSOLE_KEYS: [(&str, &str, Option<&str>); 37] = [
    ("type", "a b", Some("ab")),
    ("shift_letter", "shift+a", Some("A")),
    ("back", "a b back", Some("a")),
    ("back_empty", "back", Some("")),
    ("shift_back", "a b shift+back", Some("ab")),
    ("enter_empty", "enter", Some("")),
    ("enter", "a i enter", Some("")),
    ("enter_unknown", "z z enter", Some("")),
    ("enter_upper", "A I enter", Some("")),
    ("enter_arg", "a i space o n enter", Some("")),
    ("enter_spaced", "space a i enter", Some("")),
    ("enter_query", "? z z enter", Some("")),
    ("shift_enter", "a i shift+enter", Some("ai")),
    ("up", "a i enter up", Some("ai")),
    ("up_up", "a i enter up up", Some("")),
    ("up_three", "a i enter z z enter up up up", Some("")),
    ("up_over_typed", "a i enter b up", Some("ai")),
    ("down", "a i enter z z enter down", Some("ai")),
    ("up_down", "a i enter z z enter up up down", Some("zz")),
    ("up_empty", "up", Some("")),
    ("down_empty", "down", Some("")),
    ("up_enter", "a i enter up enter", Some("")),
    ("shift_up", "a i enter shift+up", Some("")),
    ("f2", "a i enter f2", Some("ai")),
    ("f2_unknown", "a i enter z z enter f2", Some("ai")),
    ("f2_over_typed", "a i enter b f2", Some("ai")),
    ("ctrl_f2", "a i enter ctrl+f2", Some("")),
    ("copy", "a b c ctrl+c", Some("abc")),
    ("cut", "a b c ctrl+x", Some("")),
    ("paste", "a ctrl+v", Some("axy")),
    ("paste_empty", "a ctrl+v", Some("a")),
    ("ctrl_other", "a ctrl+a", Some("a")),
    ("alt_letter", "a alt+b", Some("a")),
    ("space_empty", "space", Some("")),
    ("space", "a space", Some("a ")),
    (
        "forwarded",
        "a f1 f10 right left home end delete tab",
        Some("a"),
    ),
    ("escape", "a b escape", None),
];

/// The run's last row: twenty-two words entered (`w00` to `w21`), then Up.
/// The history keeps twenty nodes, its empty head and the nineteen newest
/// (`ConsLinkList::ConsLinkList@007e60d0` sets `max_lines` 20), and Up
/// steps from the head to the newest.
fn history_cap() -> String {
    let mut keys: Vec<String> = Vec::new();
    for i in 0..22 {
        keys.extend(format!("w{i:02}").chars().map(String::from));
        keys.push("enter".into());
    }
    keys.push("up".into());
    keys.join(" ")
}

/// **Ours as found** (item 5467's first act: 29 rows): the rows whose
/// line or capture parts from the original's. Item 5470 built every arm
/// (`crate::console`, §104) and took all 29 off at once; the list is
/// empty, F42's comparison whole.
const PARTING_AS_FOUND: [&str; 0] = [];

/// The modifiers as the window delivers them.
fn mods(d: &mut Driver, ctrl: bool, alt: bool, shift: bool) {
    let mut m = winit::keyboard::ModifiersState::empty();
    m.set(winit::keyboard::ModifiersState::CONTROL, ctrl);
    m.set(winit::keyboard::ModifiersState::ALT, alt);
    m.set(winit::keyboard::ModifiersState::SHIFT, shift);
    d.app.deliver(crate::Delivered::Modifiers(m));
}

/// One of the run's key names as winit delivers it, with its modifiers.
fn press(d: &mut Driver, name: &str) {
    let (mut ctrl, mut alt, mut shift) = (false, false, false);
    let mut key = name;
    while let Some((m, rest)) = key.split_once('+') {
        match m {
            "shift" => shift = true,
            "ctrl" => ctrl = true,
            "alt" => alt = true,
            _ => panic!("modifier {m}"),
        }
        key = rest;
    }
    let k = match key {
        "space" => named(NamedKey::Space),
        "enter" => named(NamedKey::Enter),
        "back" => named(NamedKey::Backspace),
        "escape" => named(NamedKey::Escape),
        "tab" => named(NamedKey::Tab),
        "up" => named(NamedKey::ArrowUp),
        "down" => named(NamedKey::ArrowDown),
        "left" => named(NamedKey::ArrowLeft),
        "right" => named(NamedKey::ArrowRight),
        "home" => named(NamedKey::Home),
        "end" => named(NamedKey::End),
        "delete" => named(NamedKey::Delete),
        "f1" => named(NamedKey::F1),
        "f2" => named(NamedKey::F2),
        "f10" => named(NamedKey::F10),
        c if c.chars().count() == 1 => {
            let c = if shift {
                c.to_uppercase()
            } else {
                c.to_string()
            };
            ch(&c)
        }
        other => panic!("key {other}"),
    };
    mods(d, ctrl, alt, shift);
    d.key(k);
    mods(d, false, false, false);
}

/// **The console window's keys, row by row** (item 5467, §102.2): each of
/// the run's rows typed into ours' `~` line from the same start (the line
/// open and empty, nothing selected), and ours' line after compared with
/// the original's entry line, and ours' line open with the original's
/// capture. Each row starts on a fresh window, as the run's undo log
/// restores the packet; the original's `paste` row starts on a clipboard
/// holding `xy`, and ours' on its own clipboard holding the same (§104.3).
/// What ours cannot show here (what a forward does in the game, the reply
/// lines) is in the TSV and §102.1; the history's nodes and `previous` are
/// `console::tests`'. **Red first**: 29 of 38 rows parted, pinned as found
/// ([`PARTING_AS_FOUND`]); item 5470's arms took them all off (seen red:
/// none part against the pin's 29).
#[test]
fn the_console_window_s_keys_row_by_row() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let cap = history_cap();
    let rows = ORIGINAL_CONSOLE_KEYS
        .iter()
        .map(|&(row, keys, text)| (row, keys.to_string(), text))
        .chain([("history_cap", cap, Some("w21"))]);
    let mut parted = Vec::new();
    for (row, keys, text) in rows {
        d.app.input.menu = false;
        d.app.input.renaming = None;
        d.app.input.selection.clear();
        d.app.input.line = Some(String::new());
        d.app.input.console = true;
        // The run's undo log puts the packet back between rows: each row
        // starts on a fresh window, and `paste` on a clipboard holding
        // `xy` (ours' own clipboard, §104.3).
        d.app.console_win = crate::console::ConsoleWin::new();
        if row == "paste" {
            d.app.console_win.clipboard = crate::console::Clipboard::Own("xy".into());
        }
        for k in keys.split_whitespace() {
            press(&mut d, k);
        }
        let ours = (d.app.input.line.is_some() && d.app.input.console)
            .then(|| d.app.input.line.clone().unwrap_or_default());
        if ours.as_deref() != text {
            parted.push(row);
        }
        d.app.input.line = None;
        d.app.input.console = false;
    }
    assert_eq!(
        parted,
        PARTING_AS_FOUND,
        "{} of 38 rows part; {} as found",
        parted.len(),
        PARTING_AS_FOUND.len()
    );
}
