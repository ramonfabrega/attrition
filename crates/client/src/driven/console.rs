//! **F42: the console window's own keys** (item 5467,
//! `docs/CLIENT_INPUT.md` §102). `tools/recomp/console_keys.py` types each
//! row's keys into the original's `ConsoleWin` on run1164's packet, every
//! arm of `ConsoleWin::on_key_click@007d5fb0` run (the string pool's
//! `malloc`, the clipboard and `parse_cmd` included), and reads the entry
//! line and `Window::key_capture` after. Ours stands each row on the `~`
//! console's line.
use super::*;

/// The run's rows (`~/ron-data/console-keys/run1164-5495.tsv`, item 5495's
/// fifty-two, item 5467's 38 among them), its ten columns
/// in its own words, ` ; ` between them: the row, its keys (a `+` joins a
/// held modifier to its key), then [`COLUMNS`]. `text` is the console's
/// entry line, `lines` the text list's length, `history` the history from
/// its head, `at` the node it stands on, `previous` the global, `clip` the
/// clipboard, `calls` what the window called out to, `capture`
/// `Window::key_capture` (`0` released).
const ORIGINAL_CONSOLE_KEYS: &str = r"type ; a b ; 'ab' ; 1 ; - ; - ; '' ; - ; - ; console
shift_letter ; shift+a ; 'A' ; 1 ; - ; - ; '' ; - ; - ; console
back ; a b back ; 'a' ; 1 ; - ; - ; '' ; - ; - ; console
back_empty ; back ; '' ; 1 ; - ; - ; '' ; - ; - ; console
shift_back ; a b shift+back ; 'ab' ; 1 ; - ; - ; '' ; - ; fwd(10008) ; console
enter_empty ; enter ; '' ; 1 ; - ; - ; '' ; - ; - ; console
enter ; a i enter ; '' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') ; console
enter_unknown ; z z enter ; '' ; 4 ; |zz ; 0 ; '' ; - ; - ; console
enter_upper ; A I enter ; '' ; 2 ; |AI ; 0 ; 'AI' ; - ; run(12,'') ; console
enter_arg ; a i space o n enter ; '' ; 2 ; |ai on ; 0 ; 'ai on' ; - ; run(12,'on') ; console
enter_spaced ; space a i enter ; '' ; 2 ; |ai ; 0 ; 'ai' ; - ; fwd(20) run(12,'') ; console
enter_query ; ? z z enter ; '' ; 2 ; |?zz ; 0 ; '?zz' ; - ; run(0,'z') ; console
shift_enter ; a i shift+enter ; 'ai' ; 1 ; - ; - ; '' ; - ; fwd(1000d) ; console
up ; a i enter up ; 'ai' ; 2 ; |ai ; 1 ; 'ai' ; - ; run(12,'') ; console
up_up ; a i enter up up ; '' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') ; console
up_three ; a i enter z z enter up up up ; '' ; 5 ; |zz|ai ; 0 ; 'ai' ; - ; run(12,'') ; console
up_over_typed ; a i enter b up ; 'ai' ; 2 ; |ai ; 1 ; 'ai' ; - ; run(12,'') ; console
down ; a i enter z z enter down ; 'ai' ; 5 ; |zz|ai ; 2 ; 'ai' ; - ; run(12,'') ; console
up_down ; a i enter z z enter up up down ; 'zz' ; 5 ; |zz|ai ; 1 ; 'ai' ; - ; run(12,'') ; console
up_empty ; up ; '' ; 1 ; - ; - ; '' ; - ; - ; console
down_empty ; down ; '' ; 1 ; - ; - ; '' ; - ; - ; console
up_enter ; a i enter up enter ; '' ; 3 ; |ai|ai ; 0 ; 'ai' ; - ; run(12,'') run(12,'') ; console
shift_up ; a i enter shift+up ; '' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') fwd(10026) ; console
f2 ; a i enter f2 ; 'ai' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') ; console
f2_unknown ; a i enter z z enter f2 ; 'ai' ; 5 ; |zz|ai ; 0 ; 'ai' ; - ; run(12,'') ; console
f2_over_typed ; a i enter b f2 ; 'ai' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') ; console
ctrl_f2 ; a i enter ctrl+f2 ; '' ; 2 ; |ai ; 0 ; 'ai' ; - ; run(12,'') fwd(20071) ; console
copy ; a b c ctrl+c ; 'abc' ; 1 ; - ; - ; '' ; 'abc' ; - ; console
cut ; a b c ctrl+x ; '' ; 1 ; - ; - ; '' ; 'abc' ; - ; console
paste ; a ctrl+v ; 'axy' ; 1 ; - ; - ; '' ; 'xy' ; - ; console
paste_empty ; a ctrl+v ; 'a' ; 1 ; - ; - ; '' ; - ; - ; console
ctrl_other ; a ctrl+a ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(20041) ; console
alt_letter ; a alt+b ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(40042) ; console
space_empty ; space ; '' ; 1 ; - ; - ; '' ; - ; fwd(20) ; console
space ; a space ; 'a ' ; 1 ; - ; - ; '' ; - ; - ; console
forwarded ; a f1 f10 right left home end delete tab ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(70) fwd(79) fwd(27) fwd(25) fwd(24) fwd(23) fwd(2e) fwd(9) ; console
escape ; a b escape ; 'ab' ; 1 ; - ; - ; '' ; - ; hide ; 0
f2_first ; f2 ; '' ; 1 ; - ; - ; '' ; - ; - ; console
f2_word ; a i enter W A R space x enter f2 ; 'WAR x' ; 3 ; |WAR x|ai ; 0 ; 'WAR x' ; - ; run(12,'') run(46,'x') ; console
f2_claimed ; a i enter w i r e f r a m e enter f2 ; 'ai' ; 3 ; |wireframe|ai ; 0 ; 'ai' ; - ; run(12,'') ; console
ctrl_back ; a b ctrl+back ; 'ab\x7f' ; 1 ; - ; - ; '' ; - ; - ; console
ctrl_back_empty ; ctrl+back ; '\x7f' ; 1 ; - ; - ; '' ; - ; - ; console
f1 ; a f1 ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(70) ; console
shift_f1 ; a shift+f1 ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(10070) ; console
alt_f1 ; a alt+f1 ; 'a' ; 1 ; - ; - ; '' ; - ; fwd(40070) ; console
tilde ; a ~ ; 'a' ; 1 ; - ; - ; '' ; - ; hide click(60,c0) ; 0
shift_tilde ; a shift+~ ; 'a' ; 1 ; - ; - ; '' ; - ; hide click(7e,100c0) ; 0
ctrl_tilde ; a ctrl+~ ; 'a' ; 1 ; - ; - ; '' ; - ; - ; console
ctrl_digit ; a ctrl+1 ; 'a' ; 1 ; - ; - ; '' ; - ; - ; console
alt_f1_through ; a alt+f1 ; 'a' ; 1 ; - ; - ; '' ; - ; keymap(4) ; console
alt_f1_cheat_through ; a alt+f1 ; 'a' ; 1 ; - ; - ; '' ; - ; keymap(4) hide ; 0
history_cap ; w 0 0 enter w 0 1 enter w 0 2 enter w 0 3 enter w 0 4 enter w 0 5 enter w 0 6 enter w 0 7 enter w 0 8 enter w 0 9 enter w 1 0 enter w 1 1 enter w 1 2 enter w 1 3 enter w 1 4 enter w 1 5 enter w 1 6 enter w 1 7 enter w 1 8 enter w 1 9 enter w 2 0 enter w 2 1 enter up ; 'w21' ; 33 ; |w21|w20|w19|w18|w17|w16|w15|w14|w13|w12|w11|w10|w09|w08|w07|w06|w05|w04|w03 ; 1 ; '' ; - ; - ; console";

/// The run's columns after the row and its keys, the eight the original
/// answers.
const COLUMNS: [&str; 8] = [
    "text", "lines", "history", "at", "previous", "clip", "calls", "capture",
];

/// **The cells no side can compare**, said rather than skipped, by the
/// column and the original's cell (`*` for every cell). The text list's
/// length: ours has no reply lines (§102.4), so no field to read. The game
/// console's half of a key, which is not the window's: the character after
/// `~`'s hide, and `exec_keymap`'s entry (the `capture` column judges it).
const UNREAD: [(&str, &str); 5] = [
    ("lines", "*"),
    ("calls", "hide click(60,c0)"),
    ("calls", "hide click(7e,100c0)"),
    ("calls", "keymap(4)"),
    ("calls", "keymap(4) hide"),
];

/// **What parts, held both ways** (item 5495): the row and its columns. A
/// hidden console's line is kept in the original, and `show` opens a new
/// empty one under it (§102.1 row 5), where ours drops it: no key shows it.
/// The first act found sixteen more, the matched word's index in `calls`.
const PARTING: &[(&str, &str)] = &[
    ("escape", "text"),
    ("tilde", "text"),
    ("shift_tilde", "text"),
    ("alt_f1_cheat_through", "text"),
];

/// The modifiers as the window delivers them.
fn mods(d: &mut Driver, ctrl: bool, alt: bool, shift: bool) {
    let mut m = winit::keyboard::ModifiersState::empty();
    m.set(winit::keyboard::ModifiersState::CONTROL, ctrl);
    m.set(winit::keyboard::ModifiersState::ALT, alt);
    m.set(winit::keyboard::ModifiersState::SHIFT, shift);
    d.app.deliver(crate::Delivered::Modifiers(m));
}

/// One of the run's key names as winit delivers it, with its modifiers.
pub(super) fn press(d: &mut Driver, name: &str) {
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
    // A keypad digit: its character, and the key it is.
    let pad: Option<u8> = key.strip_prefix("pad").and_then(|n| n.parse().ok());
    let k = match key.strip_prefix("pad").unwrap_or(key) {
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
    match pad {
        Some(digit) => {
            for down in [true, false] {
                d.app.deliver(crate::Delivered::Key {
                    key: k.clone(),
                    bare: char::from_digit(u32::from(digit), 10),
                    pad,
                    down,
                });
            }
        }
        None => d.key(k),
    }
    mods(d, false, false, false);
}

/// **The console window's keys, row by row** (item 5467, §102.2), over
/// every column the run holds (item 5495, §104.5): each row typed into ours'
/// `~` line from the same start (the line open and empty, nothing selected).
/// Each starts on a fresh window, as the run's undo log restores the packet;
/// the original's `paste` row starts on a clipboard holding `xy`, and ours'
/// on its own clipboard holding the same (§104.3).
#[test]
fn the_console_window_s_keys_row_by_row() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let words = crate::console::words(&d.app.args.install);
    assert_eq!(words.len(), 102, "the command table");
    let mut parted: Vec<(String, String)> = Vec::new();
    let (mut rows, mut unread, mut shown) = (0, 0, Vec::new());
    for row in ORIGINAL_CONSOLE_KEYS.lines() {
        let cells: Vec<&str> = row.split(" ; ").collect();
        let [row, keys, theirs @ ..] = cells.as_slice() else {
            panic!("a row of no keys: {row}");
        };
        assert_eq!(theirs.len(), COLUMNS.len(), "{row}");
        rows += 1;
        d.app.input.menu = false;
        d.app.input.renaming = None;
        d.app.input.selection.clear();
        d.app.input.line = Some(String::new());
        d.app.input.console = true;
        d.app.input.under = None;
        d.app.args.cheat_keys = row.contains("cheat");
        let clip = if *row == "paste" { "xy" } else { "" };
        d.app.console_win = crate::console::ConsoleWin::new(
            crate::console::Clipboard::Own(clip.into()),
            words.clone(),
        );
        for k in keys.split_whitespace() {
            press(&mut d, k);
        }
        let open = d.app.input.console && d.app.input.line.is_some();
        let win = &d.app.console_win;
        let or_none = |s: String| if s.is_empty() { "-".into() } else { s };
        let quoted = |s: &str| format!("'{}'", s.replace('\x7f', "\\x7f"));
        let clip = match &win.clipboard {
            crate::console::Clipboard::Own(s) if s.is_empty() => "-".into(),
            crate::console::Clipboard::Own(s) => quoted(s),
            crate::console::Clipboard::System => panic!("a test on the system's clipboard"),
        };
        // In `COLUMNS`' order; `lines` has no field of ours.
        let ours: [Option<String>; 8] = [
            Some(match &d.app.input.line {
                Some(line) if open => quoted(line),
                _ => "-".into(),
            }),
            None,
            Some(or_none(win.nodes().join("|"))),
            Some(win.at().map_or("-".into(), |at| at.to_string())),
            Some(quoted(&win.previous)),
            Some(clip),
            Some(or_none(win.calls.join(" "))),
            Some(if open { "console" } else { "0" }.into()),
        ];
        let mut parts = Vec::new();
        for ((column, theirs), ours) in COLUMNS.iter().zip(theirs).zip(ours) {
            let no_side = UNREAD
                .iter()
                .any(|(c, cell)| c == column && (*cell == "*" || cell == theirs));
            assert!(no_side || ours.is_some(), "{column} is not said unread");
            if no_side {
                unread += 1;
            } else if ours.as_deref() != Some(*theirs) {
                parts.push(*column);
                shown.push(format!("{row}.{column}: {theirs} against {ours:?}"));
            }
        }
        if !parts.is_empty() {
            parted.push((row.to_string(), parts.join(" ")));
        }
        d.app.input.line = None;
        d.app.input.console = false;
    }
    println!("{rows} rows, {unread} cells unread\n{}", shown.join("\n"));
    let parted: Vec<(&str, &str)> = parted.iter().map(|(r, c)| (&**r, &**c)).collect();
    assert_eq!(parted, PARTING, "{}", shown.join("\n"));
}

/// **A line a forwarded key opens stands under the console's** (item 5495,
/// A-16): shift Enter is forwarded and opens the chat box, whose modal holds
/// the mouse, while the capture keeps the keys; the console hidden, the keys
/// are the box's. Red on the base: the box was dropped.
#[test]
fn a_line_a_forwarded_key_opens_stands_under_the_console() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.app.input.line = Some(String::new());
    d.app.input.console = true;
    for k in ["a", "shift+enter", "b"] {
        press(&mut d, k);
    }
    assert_eq!(
        d.app.input.line.as_deref(),
        Some("ab"),
        "the console's keys"
    );
    assert_eq!(d.app.input.under, Some((String::new(), None)), "the box");
    assert!(matches!(d.app.modal(), Some(crate::Modal::Chat)));
    press(&mut d, "escape");
    press(&mut d, "h");
    assert!(!d.app.input.console);
    assert_eq!(d.app.input.line.as_deref(), Some("h"), "the box's keys");
    press(&mut d, "escape");
    assert_eq!(d.app.input.line, None);
    assert!(d.app.modal().is_none());
}
