//! **What the window delivers** (item 5389, `docs/CLIENT_INPUT.md` §78): an
//! event with its fields taken off, winit's or a drive's, and what is done
//! with it.

use super::*;

/// The keypad's `.` in [`Delivered::Key`]'s `pad`, past its ten digits.
pub(crate) const PAD_POINT: u8 = 10;

/// The keypad's digit of a physical key, whatever NumLock makes of it, or
/// its `.` ([`PAD_POINT`]).
pub(crate) fn pad_digit(key: winit::keyboard::PhysicalKey) -> Option<u8> {
    use winit::keyboard::{KeyCode::*, PhysicalKey};
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    [
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadDecimal,
    ]
    .iter()
    .position(|c| *c == code)
    .map(|d| d as u8)
}

/// **What the window delivers, as the client reads it** (item 5389,
/// `docs/CLIENT_INPUT.md` §78): a winit event with its fields taken off.
/// `window_event` makes one and a drive's line makes one, and
/// [`App::deliver`] is all either does with it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Delivered {
    Resized(u32, u32),
    Focused(bool),
    CursorEntered,
    CursorLeft,
    Wheel(MouseScrollDelta),
    /// `key` as winit names it under the modifiers held, `bare` its
    /// character without them (`key_without_modifiers`), `pad` its digit
    /// when the key is one of the keypad's ten, [`PAD_POINT`] its `.`.
    Key {
        key: Key,
        bare: Option<char>,
        pad: Option<u8>,
        down: bool,
    },
    Modifiers(winit::keyboard::ModifiersState),
    /// The cursor's position in the window's pixels.
    Moved(f64, f64),
    Mouse(MouseButton, bool),
    /// A present is due: the clock's half of it ([`App::tick`]); the
    /// window draws after, a drive at its next still.
    Redraw,
}

impl App {
    /// **The window's event, taken** (item 5389): every arm `window_event`
    /// had but the three that need the event loop (the close, the
    /// pointer's image, the present's surface).
    pub(crate) fn deliver(&mut self, ev: Delivered) {
        self.read_reveal();
        match ev {
            Delivered::Resized(w, h) => match &self.window {
                Some((_, surface, gpu)) => self.configure(surface, gpu, (w, h)),
                None => {
                    if let Some(b) = &mut self.bare {
                        b.size = (w as i32, h as i32);
                    }
                }
            },
            Delivered::Focused(focused) => {
                self.feel.set_focused(focused);
                self.middle_held &= focused;
                // `SysMessageHandler::OnActivate@00549b30` calls
                // `release_internal_capture` (parked 5511b, a reading): a
                // button held as the window loses the focus never clicks.
                if !focused {
                    self.internal_capture = None;
                    self.input.pressed = None;
                }
            }
            Delivered::CursorEntered => self.feel.cursor_inside = true,
            Delivered::CursorLeft => self.feel.cursor_inside = false,
            Delivered::Wheel(delta) => {
                let height = self.size().map(|(_, h)| h);
                if let Some(page) = &mut self.page {
                    // The page's list (item 5389, §78.6): a line of the
                    // wheel is a row, a pixel delta a row each text line
                    // of it; away from the person is up the list.
                    let rows = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 18.0,
                    };
                    let by = -rows.round() as i32;
                    if let Some(h) = height.filter(|_| by != 0) {
                        page.scroll(lobby::room(h), by);
                    }
                } else {
                    self.on_wheel(match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => {
                            pos.y as f32 / playfeel::ZOOM_PIXEL_DIVISOR
                        }
                    });
                }
            }
            Delivered::Key {
                key,
                bare,
                pad,
                down,
            } => {
                // The one place a keypad key is told from its twin (item
                // 5525): past here it is the digit's or the `.` key.
                self.bare_key = match (&key, pad) {
                    (Key::Character(_), Some(pad)) => Some(wholekey::folded(pad)),
                    _ => bare,
                };
                if let Some(digit) = pad {
                    self.hold_pad(digit, down);
                }
                self.on_key(&key, down);
            }
            Delivered::Modifiers(m) => {
                self.ctrl = m.control_key();
                // The modifiers each issuer reads at the press (item 4293,
                // `docs/CLIENT_INPUT.md` §33).
                self.input.mods = input::Mods {
                    shift: m.shift_key(),
                    ctrl: m.control_key(),
                    alt: m.alt_key(),
                };
            }
            Delivered::Moved(x, y) => self.on_moved((x as i32, y as i32)),
            Delivered::Mouse(button, down) => self.on_mouse(button, down),
            Delivered::Redraw => {
                let now = self.now_ms();
                self.tick(now);
            }
        }
    }
}
