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

/// **The command table's words** (item 5495, §104.5): `ConsoleWin::init_cmds
/// @007e1340` fills `commands`' 102 entries, each `ConsCmd`'s first string
/// `int_str_array`'s at this slot. The slots are the function's own offsets
/// over 0x14; the words are the install's ([`words`]), and equal the 102 the
/// packet holds. Entry 0 is `?`'s, matched on the line's first character.
const WORD_SLOTS: [usize; 102] = [
    487, 1633, 6, 1636, 1637, 1640, 1125, 1642, 201, 1645, 1647, 1651, 1649, 1653, 1655, 1657,
    1659, 1778, 1661, 1663, 1665, 1667, 1669, 1671, 1673, 1675, 1677, 1679, 1681, 1683, 1685, 1687,
    1689, 1691, 1695, 1697, 1699, 1701, 1703, 7614, 1705, 1707, 1709, 1711, 834, 833, 836, 1716,
    1718, 1720, 1722, 1724, 899, 1727, 1729, 100, 1732, 1734, 1736, 1738, 1740, 1742, 1166, 1745,
    1747, 1749, 1751, 1001, 1754, 1756, 1758, 758, 1761, 1763, 1767, 1769, 1771, 1773, 252, 1776,
    1780, 1782, 1784, 1786, 1788, 1790, 1765, 1792, 1794, 1796, 1798, 1800, 1802, 1804, 1806, 1808,
    1810, 1812, 816, 1815, 1817, 1819,
];

/// The table's words, read from the install's `internal_strings.xml`; empty
/// where the install has none.
pub fn words(install: &std::path::Path) -> Vec<String> {
    let strings = rondata::help::internal_strings(install).unwrap_or_default();
    WORD_SLOTS
        .iter()
        .map_while(|&s| strings.get(s).cloned())
        .collect()
}

/// The modifier bits `SysMessageHandler::OnKey` ORs into the virtual key
/// (§98.1 row 12), as [`crate::wholekey::whole`] writes them.
const ALT: i32 = 0x40000;

/// `VK_F2`: the arms at and under it test the key whole, so a modifier
/// sends it past them (the run's `shift_up` and `ctrl_f2` rows).
const VK_F2: i32 = 0x71;
const CTRL_C: i32 = 0x20043;
const CTRL_V: i32 = 0x20056;
const CTRL_X: i32 = 0x20058;
/// `~` (`VK_OEM_3`), bare or shifted: `ConsoleWin::on_key_down@007d5f50`
/// hides the window (§98.1 row 11).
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
    /// Escape and `~`: the window's own `hide` (vtable `+0x1c`), the capture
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
    /// The command table's words ([`words`]).
    words: Vec<String>,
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

    pub fn copy(&mut self, text: &str) {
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

    pub fn paste(&self) -> String {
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

impl ConsoleWin {
    /// A window on the given clipboard, over the table's words.
    pub fn new(clipboard: Clipboard, words: Vec<String>) -> Self {
        Self {
            history: Vec::new(),
            at: 0,
            previous: String::new(),
            words,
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
                if let Some((index, arg)) = self.command(&entered) {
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
                // `on_key_down@007d5f50` hides the window before the
                // character arrives. Its two other keys, F1 and alt F1,
                // never reach it: a key with no character is
                // `on_key_click`'s first (§104.5, run).
                TILDE | 0x100c0 => return Outcome::Hide,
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
        if self.command(line).is_some() {
            self.previous = line.to_string();
        }
    }

    /// **`ConsoleWin::parse_cmd@007d6470`'s match**, which writes
    /// `previous` (:69, :109): entry 0 for a line whose first character is
    /// `?`, else the first entry past it that the line's first token equals
    /// without case. The entry's index, and the line past the word's length
    /// and one more, as `run_cmd` is handed them. The two parsers
    /// `parse_cmd` asks first (`command_objects`) take three words, none of
    /// them the table's, so they decide no write (§104.5).
    pub fn command(&self, line: &str) -> Option<(usize, String)> {
        let index = if line.starts_with('?') {
            0
        } else {
            let token = line.split(' ').find(|w| !w.is_empty())?;
            let mut table = self.words.iter().skip(1);
            1 + table.position(|c| c.eq_ignore_ascii_case(token))?
        };
        let past = self.words.get(index).map_or(1, |w| w.chars().count());
        Some((index, line.chars().skip(past + 1).collect()))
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

/// Backspace's character, and under ctrl: `WM_CHAR` hands `0x7f`, which the
/// default arm appends (Windows' own, a reading; the append was run).
pub const fn back(ctrl: bool) -> u32 {
    if ctrl { 0x7f } else { 0x08 }
}

/// The character a press types, as the window's `WM_CHAR` would carry it:
/// Space, Enter, Backspace, Tab and Escape their control codes; a
/// character key its first character, or under ctrl a letter's control
/// code (ctrl A is 1; `[`, `\\` and `]` the three after ctrl Z's) and else
/// none; any other key none (0). ctrl Backspace's is `0x7f` ([`back`]).
pub fn char_of(named: Option<u32>, text: Option<char>, ctrl: bool) -> u32 {
    if let Some(c) = named {
        return c;
    }
    match text {
        Some(c) if ctrl => {
            if c.is_ascii_alphabetic() || matches!(c, '['..=']') {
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

    fn win() -> ConsoleWin {
        let words = ["?", "cls", "ai", "war"].map(String::from).to_vec();
        ConsoleWin::new(Clipboard::Own(String::new()), words)
    }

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
        let mut c = win();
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
        let mut c = win();
        assert_eq!(c.command("AI on"), Some((2, "on".into())));
        assert_eq!(c.command("?zz"), Some((0, "z".into())));
        assert_eq!(c.command(" ?"), None);
        assert_eq!(c.command("zz"), None);
        assert_eq!(c.command(""), None);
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
        let mut c = win();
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
        let mut c = win();
        let mut line = String::new();
        let long: String = std::iter::repeat_n('a', crate::input::CHAT_LIMIT + 5).collect();
        type_line(&mut c, &mut line, &long);
        assert_eq!(line, long);
    }
}
