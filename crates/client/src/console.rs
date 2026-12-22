//! **The console window's own keys** (item 5470, `docs/CLIENT_INPUT.md`
//! §104; F42). Ours' `ConsoleWin`: what `ConsoleWin::on_key_click
//! @007d5fb0` does with a key on the `~` console's entry line, arm by arm,
//! built against the 38 rows `tools/recomp/console_keys.py` ran on
//! run1164's packet (§102.2) and pinned in `driven::console`.
//!
//! The window holds what outlives one entry line: the history (a circular
//! list, `ConsoleWin::history`), `previous` (the last line `parse_cmd`
//! matched, the global at `0xe801bc`) and ours' clipboard. The line itself
//! stays [`crate::input::Input::line`], so the chat line, the rename box
//! and the console share one entry line as before.

/// The history's nodes: `ConsLinkList::ConsLinkList@007e60d0` sets
/// `max_lines` 20, and `ConsLinkList::add@007e6040` drops the oldest past
/// it, so the list keeps its empty head and the 19 newest (§102.1, the
/// run's `history_cap` row).
pub const HISTORY_NODES: usize = 20;

/// The words ours' console runs (§28): `parse_cmd`'s `commands` holds 102
/// on the packet, and a line whose first token matches one of them, without
/// case, is `previous`. Ours runs `ai` alone, so ours' `previous` can hold
/// only `ai` lines and `?` lines (§102.4).
pub const WORDS: [&str; 1] = ["ai"];

/// The modifier bits `SysMessageHandler::OnKey` ORs into the virtual key
/// (§98.1 row 12), as [`crate::wholekey::whole`] writes them.
const ALT: i32 = 0x40000;

/// `VK_F2`: the arms at and under it test the key whole, so a modifier
/// sends it past them (the run's `shift_up` and `ctrl_f2` rows).
const VK_F2: i32 = 0x71;
const CTRL_C: i32 = 0x20043;
const CTRL_V: i32 = 0x20056;
const CTRL_X: i32 = 0x20058;
/// `~` (`VK_OEM_3`), bare or shifted: `on_key_click` swallows it, and
/// `ConsoleWin::on_key_down@007d5f50` hides the window (§98.1 row 11).
const TILDE: i32 = 0xc0;

/// What a key did to the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The key was the window's: the line is as the arm left it.
    Kept,
    /// Enter on a line that is not empty: the line is in the history, and
    /// the caller runs it (`parse_cmd`) and opens a new empty entry line
    /// under it. The console stays open.
    Entered,
    /// Escape: the window's own `hide` (vtable `+0x1c`), the capture
    /// released.
    Hide,
    /// The key is not the window's: `MiscAccess::console->on_key_down`
    /// (slot `+0x11c`), ours' game keys.
    Forward,
}

/// Ours' `ConsoleWin`: the history, `previous` and the clipboard.
#[derive(Clone, Debug)]
pub struct ConsoleWin {
    /// The history's nodes, the head first, then the newest to the
    /// oldest. Empty until the first Enter, as `history` is.
    history: Vec<String>,
    /// The node the history stands on (`history`'s current).
    at: usize,
    /// `previous`: the last line `parse_cmd` matched.
    pub previous: String,
    /// The clipboard ctrl C, X and V reach ([`Clipboard`]).
    pub clipboard: Clipboard,
    /// What the window called out to, in `console_keys.py`'s words: the
    /// run's `calls` column (`driven::console`).
    #[cfg(test)]
    pub calls: Vec<String>,
}

/// **Ours, not the original's** (§104.3): the clipboard's mechanism. The
/// original's ctrl C, X and V are `Clipboard::copy@00a426b0` and
/// `Clipboard::paste@00a42590`, the system's `CF_UNICODETEXT` (a paste
/// takes `CF_OEMTEXT` when there is no Unicode text, and nothing when
/// there is neither), the text whole. Ours reaches the system's through
/// `pbcopy` and `pbpaste` on macOS, and keeps its own text elsewhere and
/// under test, so no test touches the person's clipboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Clipboard {
    /// The window's own text.
    Own(String),
    /// The system's (macOS).
    System,
}

impl Clipboard {
    /// The window's own under test and off macOS, else the system's.
    pub fn for_app() -> Self {
        if cfg!(all(target_os = "macos", not(test))) {
            Clipboard::System
        } else {
            Clipboard::Own(String::new())
        }
    }

    fn copy(&mut self, text: &str) {
        match self {
            Clipboard::Own(s) => *s = text.to_string(),
            Clipboard::System => {
                use std::io::Write;
                let child = std::process::Command::new("pbcopy")
                    .env("LANG", "en_US.UTF-8")
                    .stdin(std::process::Stdio::piped())
                    .spawn();
                if let Ok(mut child) = child {
                    if let Some(mut stdin) = child.stdin.take() {
                        let _ = stdin.write_all(text.as_bytes());
                    }
                    let _ = child.wait();
                }
            }
        }
    }

    fn paste(&self) -> String {
        match self {
            Clipboard::Own(s) => s.clone(),
            Clipboard::System => std::process::Command::new("pbpaste")
                .env("LANG", "en_US.UTF-8")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default(),
        }
    }
}

impl Default for ConsoleWin {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsoleWin {
    pub fn new() -> Self {
        Self::with(Clipboard::Own(String::new()))
    }

    /// A window on the given clipboard.
    pub fn with(clipboard: Clipboard) -> Self {
        Self {
            history: Vec::new(),
            at: 0,
            previous: String::new(),
            clipboard,
            #[cfg(test)]
            calls: Vec::new(),
        }
    }

    /// **`ConsoleWin::on_key_click@007d5fb0`**: the character `ch` the key
    /// types (0 for none) and the virtual key `key` with its modifier
    /// bits, on the entry `line`.
    pub fn key(&mut self, line: &mut String, ch: u32, key: i32) -> Outcome {
        #[cfg(test)]
        let entered = line.clone();
        let outcome = self.answer(line, ch, key);
        #[cfg(test)]
        match outcome {
            Outcome::Kept => {}
            Outcome::Entered => {
                if let Some((index, arg)) = command(&entered) {
                    self.calls.push(format!("run({index},'{arg}')"));
                }
            }
            Outcome::Hide => self.calls.push("hide".into()),
            Outcome::Forward => self.calls.push(format!("fwd({key:x})")),
        }
        outcome
    }

    fn answer(&mut self, line: &mut String, ch: u32, key: i32) -> Outcome {
        if key > VK_F2 {
            match key {
                CTRL_C => {
                    self.clipboard.copy(line);
                    return Outcome::Kept;
                }
                // `~` is swallowed here; `on_key_down` hides the window
                // before the character arrives (ours: the caller's arm).
                TILDE | 0x100c0 => return Outcome::Kept,
                CTRL_V => {
                    line.push_str(&self.clipboard.paste());
                    return Outcome::Kept;
                }
                CTRL_X => {
                    self.clipboard.copy(line);
                    line.clear();
                    return Outcome::Kept;
                }
                _ => return Self::typed(line, ch, key),
            }
        }
        match key {
            // F2: the line becomes `previous`.
            VK_F2 => *line = self.previous.clone(),
            // Backspace: the last character off; nothing on an empty line.
            0x08 => {
                line.pop();
            }
            0x0d => {
                // Enter on an empty line does nothing at all.
                if line.is_empty() {
                    return Outcome::Kept;
                }
                self.enter(line);
                return Outcome::Entered;
            }
            0x1b => return Outcome::Hide,
            // Up: `next` along the history, wrapping to the head.
            0x26 => {
                if !self.history.is_empty() {
                    self.at = (self.at + 1) % self.history.len();
                    *line = self.history[self.at].clone();
                }
            }
            // Down: `prev`, wrapping from the head to the oldest.
            0x28 => {
                if !self.history.is_empty() {
                    let n = self.history.len();
                    self.at = (self.at + n - 1) % n;
                    *line = self.history[self.at].clone();
                }
            }
            _ => return Self::typed(line, ch, key),
        }
        Outcome::Kept
    }

    /// The default arm: a character. Space on an empty line, a control
    /// character and alt with any character are forwarded; any other
    /// character is appended, with no limit on the line's length.
    fn typed(line: &mut String, ch: u32, key: i32) -> Outcome {
        if ch == 0x20 {
            if line.is_empty() {
                return Outcome::Forward;
            }
        } else if ch < 0x20 {
            return Outcome::Forward;
        }
        if key & ALT != 0 {
            return Outcome::Forward;
        }
        match char::from_u32(ch) {
            Some(c) => {
                line.push(c);
                Outcome::Kept
            }
            None => Outcome::Forward,
        }
    }

    /// Enter's arm: the line stored into the history's head node (a first
    /// node made when the history is empty), a new empty head added, the
    /// oldest dropped past [`HISTORY_NODES`], the history standing on the
    /// new head; then `parse_cmd`'s write of `previous`.
    fn enter(&mut self, line: &str) {
        if self.history.is_empty() {
            self.history.push(String::new());
        }
        self.history[0] = line.to_string();
        self.history.insert(0, String::new());
        self.history.truncate(HISTORY_NODES);
        self.at = 0;
        if command(line).is_some() {
            self.previous = line.to_string();
        }
    }

    /// The history's nodes, the head first (for the tests).
    #[cfg(test)]
    pub fn nodes(&self) -> &[String] {
        &self.history
    }

    /// The node the history stands on, `None` with no history.
    #[cfg(test)]
    pub fn at(&self) -> Option<usize> {
        (!self.history.is_empty()).then_some(self.at)
    }
}

/// **`ConsoleWin::parse_cmd@007d6470`'s match**, which writes `previous`: a
/// line whose first character is `?` (:69), or whose first token equals one
/// of the words without case (:109). The word's index and the line past the
/// word's length and one more, as `run_cmd` is handed them.
pub fn command(line: &str) -> Option<(usize, String)> {
    let index = if line.starts_with('?') {
        0
    } else {
        let token = line.split(' ').find(|w| !w.is_empty())?;
        WORDS.iter().position(|c| c.eq_ignore_ascii_case(token))?
    };
    let past = if line.starts_with('?') {
        1
    } else {
        WORDS[index].len()
    };
    Some((index, line.chars().skip(past + 1).collect()))
}

/// The character a press types, as the window's `WM_CHAR` would carry it:
/// Space, Enter, Backspace, Tab and Escape their control codes; a
/// character key its first character, or under ctrl a letter's control
/// code (ctrl A is 1) and else none; any other key none (0).
pub fn char_of(named: Option<u32>, text: Option<char>, ctrl: bool) -> u32 {
    if let Some(c) = named {
        return c;
    }
    match text {
        Some(c) if ctrl => {
            if c.is_ascii_alphabetic() {
                u32::from(c.to_ascii_uppercase()) & 0x1f
            } else {
                0
            }
        }
        Some(c) => u32::from(c),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_line(c: &mut ConsoleWin, line: &mut String, s: &str) {
        for ch in s.chars() {
            let vk = i32::from(ch.to_ascii_uppercase() as u8);
            assert_eq!(c.key(line, u32::from(ch), vk), Outcome::Kept);
        }
    }

    fn enter(c: &mut ConsoleWin, line: &mut String, s: &str) {
        type_line(c, line, s);
        assert_eq!(c.key(line, 0x0d, 0x0d), Outcome::Entered);
        line.clear();
    }

    /// The run's `history_cap` row, walked the other way: twenty-two
    /// words, and Down from the head wraps to the oldest node kept, `w03`,
    /// the nineteenth newest (§102.1). Red with the cap off (`w00`).
    #[test]
    fn the_history_keeps_its_head_and_the_nineteen_newest() {
        let mut c = ConsoleWin::new();
        let mut line = String::new();
        for i in 0..22 {
            enter(&mut c, &mut line, &format!("w{i:02}"));
        }
        assert_eq!(c.nodes().len(), HISTORY_NODES);
        assert_eq!(c.key(&mut line, 0, 0x28), Outcome::Kept);
        assert_eq!(line, "w03");
        assert_eq!(c.key(&mut line, 0, 0x26), Outcome::Kept);
        assert_eq!(line, "");
        assert_eq!(c.key(&mut line, 0, 0x26), Outcome::Kept);
        assert_eq!(line, "w21");
    }

    /// `parse_cmd`'s two writes: a `?` line and a matched word, without
    /// case and kept whole; an unknown word leaves `previous`.
    #[test]
    fn previous_is_the_last_matched_line() {
        assert!(command("ai").is_some());
        assert!(command("AI on").is_some());
        assert!(command("?zz").is_some());
        assert!(command("zz").is_none());
        assert!(command("").is_none());
        let mut c = ConsoleWin::new();
        let mut line = String::new();
        enter(&mut c, &mut line, "Ai on");
        enter(&mut c, &mut line, "zz");
        assert_eq!(c.key(&mut line, 0, VK_F2), Outcome::Kept);
        assert_eq!(line, "Ai on");
    }

    /// Ours' clipboard: ctrl C copies, ctrl X copies and empties, ctrl V
    /// appends.
    #[test]
    fn the_clipboard_is_the_window_s_own() {
        let mut c = ConsoleWin::new();
        let mut line = String::from("ab");
        assert_eq!(c.key(&mut line, 3, CTRL_C), Outcome::Kept);
        assert_eq!(line, "ab");
        assert_eq!(c.clipboard.paste(), "ab");
        assert_eq!(c.key(&mut line, 0x18, CTRL_X), Outcome::Kept);
        assert_eq!(line, "");
        assert_eq!(c.clipboard.paste(), "ab");
        assert_eq!(c.key(&mut line, 0x16, CTRL_V), Outcome::Kept);
        assert_eq!(c.key(&mut line, 0x16, CTRL_V), Outcome::Kept);
        assert_eq!(line, "abab");
    }

    /// The line has no limit (row 1): ours' chat limit is not the
    /// console's.
    #[test]
    fn the_console_s_line_has_no_limit() {
        let mut c = ConsoleWin::new();
        let mut line = String::new();
        let long: String = std::iter::repeat_n('a', crate::input::CHAT_LIMIT + 5).collect();
        type_line(&mut c, &mut line, &long);
        assert_eq!(line, long);
    }
}
