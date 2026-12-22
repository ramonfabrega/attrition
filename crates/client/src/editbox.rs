//! **The chat line's edit box** (item 5496, `docs/CLIENT_INPUT.md` §109.7):
//! what `EditBox::on_key_click@00531970` does with a key the chat box hands
//! it, arm by arm, against the rows `tools/recomp/chat_release.py` ran on
//! run1164's packet (`driven::chat`). The line stays
//! [`crate::input::Input::line`].

use crate::console::Clipboard;
use crate::wholekey::{CTRL, SHIFT};

/// `caret_position` (`+0x2f0`) and `selected_position` (`+0x2e4`), the
/// selection's other end: equal when nothing is selected. Both count
/// characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caret {
    pub at: usize,
    pub from: usize,
}

impl Caret {
    fn both(at: usize) -> Self {
        Self { at, from: at }
    }

    /// The caret held inside a line of `len` characters.
    pub fn within(self, len: usize) -> Self {
        Self {
            at: self.at.min(len),
            from: self.from.min(len),
        }
    }

    /// The selection's two ends in order.
    pub fn span(self) -> (usize, usize) {
        (self.at.min(self.from), self.at.max(self.from))
    }
}

const CTRL_A: i32 = CTRL | 0x41;
const CTRL_C: i32 = CTRL | 0x43;
const CTRL_V: i32 = CTRL | 0x56;
const CTRL_X: i32 = CTRL | 0x58;

/// The character `ch` (0 for none) and the whole virtual key `vk` on `line`,
/// at most `limit` characters long. The original beeps on the arms that
/// leave the line and the caret alone; ours is silent.
pub fn key(
    line: &mut String,
    caret: &mut Caret,
    limit: usize,
    ch: u32,
    vk: i32,
    clipboard: &mut Clipboard,
) {
    let mut text: Vec<char> = line.chars().collect();
    let len = text.len();
    *caret = caret.within(len);
    let (lo, hi) = caret.span();
    let at = caret.at;
    // `mode`: alt is no part of it.
    let (shift, ctrl) = (vk & SHIFT != 0, vk & CTRL != 0);
    match vk {
        0x09 => return,
        CTRL_A => *caret = Caret { at: len, from: 0 },
        CTRL_C | CTRL_X => {
            if lo != hi {
                clipboard.copy(&text[lo..hi].iter().collect::<String>());
                if vk == CTRL_X {
                    text.drain(lo..hi);
                    *caret = Caret::both(lo);
                }
            }
        }
        CTRL_V => {
            text.drain(lo..hi);
            let room = limit.saturating_sub(text.len());
            let pasted: Vec<char> = clipboard.paste().chars().take(room).collect();
            *caret = Caret::both(lo + pasted.len());
            text.splice(lo..lo, pasted);
        }
        _ => match vk & 0xffff {
            // Backspace and Delete, neither with shift nor ctrl.
            0x08 | 0x2e if shift || ctrl => return,
            0x08 | 0x2e if lo != hi => {
                text.drain(lo..hi);
                *caret = Caret::both(lo);
            }
            0x08 => {
                if at > 0 {
                    text.remove(at - 1);
                    *caret = Caret::both(at - 1);
                }
            }
            0x2e => {
                if at < len {
                    text.remove(at);
                }
            }
            // End and Home.
            k @ (0x23 | 0x24) => {
                caret.at = if k == 0x23 { len } else { 0 };
                if !shift {
                    caret.from = caret.at;
                }
            }
            // Left. The original's arm is the keypad's 4 too (`0x64`), and
            // Right's its 6: dead, since neither key arrives as itself
            // ([`crate::wholekey::folded`]).
            0x25 => {
                if at > 0 {
                    caret.at = if ctrl && text[at - 1] != ' ' {
                        // `String::find_index_reverse` counts its start from
                        // the text's end, so the walk back begins `len - at`
                        // in: the space found can stand past the caret.
                        let start = (len - at).min(len - 1);
                        text[..=start].iter().rposition(|&c| c == ' ').unwrap_or(0)
                    } else {
                        at - 1
                    };
                }
                if !shift {
                    caret.from = caret.at;
                }
            }
            // Right: at the end nothing moves, a selection kept.
            0x27 => {
                if at == len {
                    return;
                }
                caret.at = if ctrl && text[at] != ' ' {
                    let space = text[at..].iter().position(|&c| c == ' ');
                    space.map_or(len, |i| at + i + 1)
                } else {
                    at + 1
                };
                if !shift {
                    caret.from = caret.at;
                }
            }
            _ => {
                let Some(c) = char::from_u32(ch).filter(|&c| c >= ' ') else {
                    return;
                };
                if len >= limit && lo == hi {
                    return;
                }
                // Over a selection of two or more made backwards the
                // original takes one character past it (the packet's
                // `edit_shift_home_type`).
                let over = usize::from(caret.at < caret.from && hi - lo > 1);
                text.splice(lo..(hi + over).min(len), [c]);
                *caret = Caret::both(lo + 1);
            }
        },
    }
    *line = text.into_iter().collect();
}
